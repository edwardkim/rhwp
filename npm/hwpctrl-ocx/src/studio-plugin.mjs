/**
 * rhwp-studio 플러그인 — HwpCtrl API 로 **studio 가 들고 있는 그 문서**를 조작한다.
 *
 * 이 파일은 `rhwp-studio` 를 import 하지 않는다. `host` 의 모양만 알고, 그래서 패키지는
 * studio 없이도 단독으로 배포·테스트된다(standalone 모드는 `index.mjs` 그대로다).
 *
 * 세 가지 계약이 여기서 지켜진다.
 *  1. **문서는 한 벌** — `host.borrowDocument()` 로 빌린 핸들을 그대로 쓴다. 복사도 재파싱도 없다.
 *  2. **뮤테이션은 트랜잭션 경유** — 배치 1건 = undo 1스텝 = 재조판 1회.
 *  3. **교체는 위임** — `Open`/`Clear` 는 host 를 태운다. 아니면 두 문서가 조용히 갈라진다.
 *
 * 계획: `mydocs/plans/rhwp_studio_hwpctrl_plugin_impl.md` §5
 */
import { createHwpCtrl, isRunMutating } from './index.mjs';
import { createAdoptDocument, isMutating } from './adapter.mjs';
import { listToStudio, studioToList, listDepth, caretToCursor, cursorToCaret } from './cursor-map.mjs';

const PLUGIN_ID = 'hwpctrl';

/** 외부 사전 조회 때는 보수적으로, 실행 직전에는 실제 선택 상태로 판단한다. */
function needsTransaction(method, args, ctrl) {
  if (method !== 'Run') return isMutating(method);
  return ctrl ? ctrl.runChangesDocument(args?.[0]) : isRunMutating(args?.[0]);
}

function callOn(ctrl, method, args) {
  const fn = ctrl[method];
  if (typeof fn !== 'function') {
    const error = new Error(`HwpCtrl 에 없는 메서드입니다: ${method}`);
    error.code = 'UNKNOWN_METHOD';
    throw error;
  }
  // JSON RPC는 함수 인자를 전달할 수 없으므로 동기 콜백의 판정을 반환한다.
  if (method === 'Run' && typeof args?.[1] !== 'function') {
    let result = false;
    ctrl.Run(args?.[0], (_sender, ok) => { result = ok; }, args?.[2]);
    return result;
  }
  return fn.apply(ctrl, args || []);
}

export const hwpctrlStudioPlugin = {
  id: PLUGIN_ID,
  apiVersion: 1,

  activate(host) {
    const lease = host.borrowDocument();

    const ctrl = createHwpCtrl({
      // wasm 네임스페이스는 주지 않는다 — 문서를 따로 만들 수 있는 길을 열지 않기 위해서다.
      // 이 모드에서 문서 생성은 전부 `adoptDocument` 위임으로만 일어난다.
      wasm: null,
      doc: lease ? lease.handle : null,
      adoptDocument: createAdoptDocument(host),
      onSave: (bytes, fileName) => ({ bytes, fileName }),
    });

    // 읽기·편집 RPC 사이에 사용자가 화면에서 실제로 이동하거나 편집한 경우에만
    // OCX 상태를 갱신한다. 스크립트가 방금 이동한 커서를 이전 화면 캐럿으로 되돌리지 않는다.
    let active = false;
    let editorDirty = true;
    let lastEditorState = null;
    const supportsSelectionSync = typeof host.getSelectionRange === 'function';
    host.events?.on('document-changed', () => {
      if (!active) {
        ctrl.invalidateStudioCaches();
        editorDirty = true;
      }
    });
    host.events?.on('cursor-format-changed', () => { if (!active) editorDirty = true; });
    host.onDocumentSwap((next) => {
      ctrl.setDocument?.(next.handle);
      editorDirty = true;
      lastEditorState = null;
    });

    const editorState = () => ({
      caret: host.getCaret(),
      range: host.getSelectionRange(),
      block: host.getCellBlockSelection?.() ?? null,
    });

    const syncFromEditor = () => {
      if (!supportsSelectionSync) return;
      const { caret, range, block } = editorState();
      const signature = JSON.stringify({ caret, range, block });
      if (!editorDirty && signature === lastEditorState) return;
      lastEditorState = signature;
      editorDirty = false;
      if (!caret) return;
      host.read((doc) => {
        const at = caretToCursor(doc, caret);
        if (!at) return;
        if (block) {
          const table = caretToCursor(doc, block.cell);
          if (table && ctrl.syncStudioCellBlock(table.list, block.anchor, block.focus, block.extended)) return;
        }
        const start = range && caretToCursor(doc, range.start);
        const end = range && caretToCursor(doc, range.end);
        ctrl.syncStudioSelection(at, start && end ? { start, end } : null);
      });
    };

    const withEditorSync = (fn) => {
      syncFromEditor();
      const before = ctrl.getStudioCellBlock();
      active = true;
      let succeeded = false;
      try {
        const result = fn();
        succeeded = true;
        return result;
      } finally {
        try {
          if (!succeeded) {
            ctrl.invalidateStudioCaches();
            editorDirty = true;
          }
          const after = ctrl.getStudioCellBlock();
          if (succeeded && typeof host.selectCellBlock === 'function' && JSON.stringify(before) !== JSON.stringify(after)) {
            const block = after && host.read((doc) => {
              const cell = listToStudio(JSON.parse(doc.getCursorModel()), after.focusList, 0);
              return cell && { cell: { ...cell, charOffset: 0 }, anchor: after.anchor, focus: after.focus, extended: after.extended };
            });
            const caret = !after ? host.read((doc) => cursorToCaret(doc, ctrl.GetPos())) : undefined;
            if (host.selectCellBlock(block ?? null, caret ?? undefined)) {
              lastEditorState = JSON.stringify(editorState());
              editorDirty = false;
            }
          }
        } finally { active = false; }
      }
    };

    /** 한 번의 호출. 읽기는 히스토리를 건드리지 않는다. */
    const invoke = (method, args) => {
      // 되돌리기는 studio 히스토리가 단일 진실이다 — 이 층의 자체 스냅샷을 쓰면 사용자가 보는
      // undo 스택과 두 갈래가 된다.
      if (method === 'Undo' || method === 'Redo') {
        editorDirty = true;
        ctrl.invalidateStudioCaches();
        return host.automation.execute(method === 'Undo' ? 'edit:undo' : 'edit:redo');
      }
      if (!needsTransaction(method, args, ctrl)) return host.read(() => callOn(ctrl, method, args));
      return host.transaction(`hwpctrl:${method}`, (tx) => {
        tx.deferPagination();
        const block = ctrl.getStudioCellBlock();
        const result = callOn(ctrl, method, args);
        if (block && !ctrl.getStudioCellBlock() && tx.setCaret) {
          const caret = cursorToCaret(tx.doc(), ctrl.GetPos());
          if (caret) tx.setCaret(caret);
        }
        return result;
      });
    };

    /**
     * 여러 호출을 한 트랜잭션으로. 100번 써도 undo 1스텝, 조판 1회다.
     * 읽기만 모인 배치는 트랜잭션 없이 지나간다.
     */
    const batch = (ops) => {
      const list = Array.isArray(ops) ? ops : [];
      // 앞선 선택·취소가 다음 Run의 실행 조건을 바꾼다. 순서대로 판정하고
      // 첫 편집부터 나머지를 한 트랜잭션에서 처리한다.
      const result = [];
      host.read(() => {
        for (const op of list) {
          if (needsTransaction(op.m, op.a, ctrl)) break;
          result.push(callOn(ctrl, op.m, op.a));
        }
      });
      if (result.length === list.length) return result;
      return host.transaction(`hwpctrl:batch(${list.length})`, (tx) => {
        tx.deferPagination();
        const block = ctrl.getStudioCellBlock();
        for (let i = result.length; i < list.length; i++) {
          result.push(callOn(ctrl, list[i].m, list[i].a));
        }
        if (block && !ctrl.getStudioCellBlock() && tx.setCaret) {
          const caret = cursorToCaret(tx.doc(), ctrl.GetPos());
          if (caret) tx.setCaret(caret);
        }
        return result;
      });
    };

    return {
      invoke: (method, args) => withEditorSync(() => invoke(method, args)),
      batch: (ops) => withEditorSync(() => batch(ops)),

      /** 현재 문서를 바이트로. 저장은 호스트(브리지)가 받아 내려받기를 처리한다. */
      exportBytes: (format) => host.read((doc) => {
        if (format === 'hwpx') return doc.exportHwpx();
        if (format === 'hml') return doc.exportHml();
        return doc.exportHwp();
      }),

      /**
       * undo 는 studio 히스토리를 쓴다.
       *
       * 이 층에도 자체 스냅샷 되돌리기가 있지만(standalone 용), plugin 모드에서 그것을 쓰면
       * 사용자가 보는 undo 스택과 두 갈래가 된다. 사용자 눈에 보이는 것 하나만 남긴다.
       */
      undo: () => host.automation.execute('edit:undo'),
      redo: () => host.automation.execute('edit:redo'),

      // ── 좌표 변환 (§9.D 실증 규칙) ────────────────────────
      toStudioPosition: (listId, cellParaIndex) =>
        host.read((doc) => listToStudio(JSON.parse(doc.getCursorModel()), listId, cellParaIndex)),
      toHwpList: (position) =>
        host.read((doc) => studioToList(JSON.parse(doc.getCursorModel()), position)),
      listDepthOf: (listId) =>
        host.read((doc) => listDepth(JSON.parse(doc.getCursorModel()), listId)),

      /**
       * 이 층의 커서를 **사용자 캐럿**으로 옮긴다.
       *
       * 이 층은 자체 커서(`GetPos`)를 들고 있어 사용자가 화면에서 캐럿을 옮겨도 따라가지 않는다.
       * 캐럿 자리에서 `CreateField`·`GetCurFieldName` 따위를 부르기 전에 한 번 부른다. 커서만
       * 옮기므로 트랜잭션도 undo 항목도 만들지 않는다. 캐럿이 머리말·꼬리말·각주·글상자처럼
       * 한글 좌표로 옮길 수 없는 곳이면 커서를 그대로 두고 `null` 을 준다.
       */
      syncCursorFromCaret: () => {
        const caret = typeof host.getCaret === 'function' ? host.getCaret() : null;
        if (!caret) return null;
        const at = host.read((doc) => caretToCursor(doc, caret));
        if (!at) return null;
        ctrl.SetPos(at.list, at.para, at.pos);
        return ctrl.GetPos();
      },

      /** 분류 확인용 — 어떤 이름이 트랜잭션을 타는지 밖에서 볼 수 있어야 한다. */
      isMutating: (method, args) => needsTransaction(method, args),
    };
  },
};

export default hwpctrlStudioPlugin;
