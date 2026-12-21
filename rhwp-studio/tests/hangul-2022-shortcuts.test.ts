import test from 'node:test';
import assert from 'node:assert/strict';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

import {
  resolveCellBlockLetterShortcut,
  CellBlockLetterImeGuard,
} from '../src/command/contextual-shortcut.ts';

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));

type KeyboardModule = typeof import('../src/engine/input-handler-keyboard.ts');

async function withKeyboardModule(run: (mod: KeyboardModule) => void | Promise<void>): Promise<void> {
  const vite = await createServer({
    root: rootDir,
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
  });
  try {
    const mod = await vite.ssrLoadModule('/src/engine/input-handler-keyboard.ts') as KeyboardModule;
    await run(mod);
  } finally {
    await vite.close();
  }
}

function makeEvent(input: Partial<KeyboardEvent>): KeyboardEvent & { defaultPrevented: boolean } {
  let prevented = false;
  return {
    key: input.key ?? '',
    code: input.code ?? '',
    ctrlKey: input.ctrlKey ?? false,
    metaKey: input.metaKey ?? false,
    shiftKey: input.shiftKey ?? false,
    altKey: input.altKey ?? false,
    isComposing: input.isComposing ?? false,
    keyCode: input.keyCode ?? 0,
    preventDefault() {
      prevented = true;
    },
    get defaultPrevented() {
      return prevented;
    },
  } as unknown as KeyboardEvent & { defaultPrevented: boolean };
}

function makeMockHandler(opts: {
  inCellSelectionMode?: boolean;
  inTableObjectSelection?: boolean;
  inPictureObjectSelection?: boolean;
  enabledCommands?: Set<string>;
} = {}) {
  const dispatched: string[] = [];
  let exitedCell = false;
  let exitedTable = false;
  let exitedPicture = false;
  const ih: any = {
    active: true,
    _pendingChordK: false,
    _pendingChordM: false,
    _pendingChordV: false,
    _pendingChordG: false,
    _pendingChordAt: 0,
    _cellBlockLetterImeGuard: new CellBlockLetterImeGuard(),
    textarea: { value: '', focus() {} },
    caret: { hide() {} },
    selectionRenderer: { clear() {} },
    cellSelectionRenderer: { clear() {} },
    pictureObjectRenderer: { clear() {} },
    eventBus: { emit() {} },
    updateCaret() {},
    updateSelection() {},
    updateCellSelection() {},
    exitPictureObjectSelectionIfNeeded() { exitedPicture = true; },
    handleCtrlKey(e: KeyboardEvent) {
      if ((e.key === 'k' || e.key === 'K' || e.key === 'ㅏ' || e.code === 'KeyK') && !e.shiftKey && !e.altKey) {
        e.preventDefault();
        ih._pendingChordK = true;
        ih._pendingChordAt = Date.now();
        return;
      }
      if ((e.key === 'm' || e.key === 'M' || e.key === 'ㅡ' || e.code === 'KeyM') && !e.shiftKey && !e.altKey) {
        e.preventDefault();
        ih._pendingChordM = true;
        ih._pendingChordAt = Date.now();
        return;
      }
      if ((e.key === 'g' || e.key === 'G' || e.key === 'ㅎ' || e.code === 'KeyG') && !e.shiftKey && !e.altKey) {
        e.preventDefault();
        ih._pendingChordG = true;
        ih._pendingChordAt = Date.now();
        return;
      }
    },
    cursor: {
      hasSelection: () => false,
      isInHeaderFooter: () => false,
      isInFootnote: () => false,
      isInPictureObjectSelection: () => opts.inPictureObjectSelection ?? false,
      isInTableObjectSelection: () => opts.inTableObjectSelection ?? false,
      isInBlockSelectionMode: () => false,
      isInCellSelectionMode: () => opts.inCellSelectionMode ?? false,
      isProtectedCellSelectionMode: () => false,
      isInCell: () => false,
      isInTextBox: () => false,
      nestingDepth: () => 0,
      exitCellSelectionMode() { exitedCell = true; },
      exitTableObjectSelection() { exitedTable = true; },
      getPosition: () => ({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }),
    },
    dispatcher: {
      isEnabled: (id: string) => opts.enabledCommands ? opts.enabledCommands.has(id) : true,
      dispatch(id: string) { dispatched.push(id); },
    },
  };
  return {
    ih,
    dispatched,
    get exitedCell() { return exitedCell; },
    get exitedTable() { return exitedTable; },
    get exitedPicture() { return exitedPicture; },
  };
}

test('미배선 chord 3건(K,E · M,K · M,F)과 신규 한컴 2022 chord(M,T/I/E) 및 Ctrl+G,P 두벌식 오타 수정을 고정한다', async () => {
  await withKeyboardModule(({ chordMapK, chordMapM, chordMapG, chordMapV }) => {
    assert.equal(chordMapK.e, 'insert:field');
    assert.equal(chordMapK['ㄷ'], 'insert:field');
    assert.equal(chordMapM.k, 'field:edit');
    assert.equal(chordMapM['ㅏ'], 'field:edit');
    assert.equal(chordMapM.f, 'table:formula');
    assert.equal(chordMapM['ㄹ'], 'table:formula');
    assert.equal(chordMapM.t, 'table:create');
    assert.equal(chordMapM['ㅅ'], 'table:create');
    assert.equal(chordMapM.i, 'insert:image');
    assert.equal(chordMapM['ㅑ'], 'insert:image');
    assert.equal(chordMapM.e, 'insert:endnote');
    assert.equal(chordMapM['ㄷ'], 'insert:endnote');
    // 두벌식 P 키는 'ㅔ'(종전 'ㅍ' 오타 수정)
    assert.equal(chordMapG.p, 'view:zoom-fit-page');
    assert.equal(chordMapG['ㅔ'], 'view:zoom-fit-page');
    assert.equal(chordMapG['ㅍ'], undefined);
    assert.equal(chordMapV.t, 'view:border-transparent');
  });
});

test('chord 대기 중 수정자 단독 키(Control)는 플래그를 소모하지 않고, 수정자 동반 2번째 키(Ctrl+S/F)·비활성 명령·Escape·blur·타임아웃은 안전하게 해제한다', async () => {
  await withKeyboardModule(({ onKeyDown, clearPendingChords, CHORD_TIMEOUT_MS }) => {
    const { ih, dispatched } = makeMockHandler({
      enabledCommands: new Set(['insert:field', 'insert:hyperlink', 'page:hide', 'file:save']),
    });

    // Ctrl+K → Control 단독 keydown → 무수정자 e → insert:field
    onKeyDown.call(ih, makeEvent({ key: 'k', code: 'KeyK', ctrlKey: true }));
    assert.equal(ih._pendingChordK, true);
    onKeyDown.call(ih, makeEvent({ key: 'Control', code: 'ControlLeft', ctrlKey: true }));
    assert.equal(ih._pendingChordK, true, '수정자 단독 keydown은 chord 대기를 유지해야 한다');
    const e2 = makeEvent({ key: 'e', code: 'KeyE' });
    onKeyDown.call(ih, e2);
    assert.equal(e2.defaultPrevented, true);
    assert.deepEqual(dispatched, ['insert:field']);

    // Ctrl+K → Ctrl을 유지한 채 H(기본 단축키 미충돌) → insert:hyperlink (브라우저 방문 기록 차단)
    onKeyDown.call(ih, makeEvent({ key: 'k', code: 'KeyK', ctrlKey: true }));
    const ctrlH = makeEvent({ key: 'h', code: 'KeyH', ctrlKey: true });
    onKeyDown.call(ih, ctrlH);
    assert.equal(ctrlH.defaultPrevented, true);
    assert.deepEqual(dispatched, ['insert:field', 'insert:hyperlink']);

    // Ctrl+M 직후 Ctrl+S(활성 기본 단축키 file:save)는 page:hide로 소비하지 않고 chord를 해제해 일반 Ctrl+S로 넘긴다
    onKeyDown.call(ih, makeEvent({ key: 'm', code: 'KeyM', ctrlKey: true }));
    const ctrlS = makeEvent({ key: 's', code: 'KeyS', ctrlKey: true });
    onKeyDown.call(ih, ctrlS);
    assert.equal(ih._pendingChordM, false);
    assert.deepEqual(dispatched, ['insert:field', 'insert:hyperlink']);

    // Ctrl+M 직후 비활성 명령(table:formula) 키는 소비하거나 실행하지 않는다
    onKeyDown.call(ih, makeEvent({ key: 'm', code: 'KeyM', ctrlKey: true }));
    const fKey = makeEvent({ key: 'f', code: 'KeyF' });
    onKeyDown.call(ih, fKey);
    assert.equal(fKey.defaultPrevented, false);
    assert.deepEqual(dispatched, ['insert:field', 'insert:hyperlink']);

    // Ctrl+M → Escape → 취소
    onKeyDown.call(ih, makeEvent({ key: 'm', code: 'KeyM', ctrlKey: true }));
    assert.equal(ih._pendingChordM, true);
    const esc = makeEvent({ key: 'Escape', code: 'Escape' });
    onKeyDown.call(ih, esc);
    assert.equal(esc.defaultPrevented, true);
    assert.equal(ih._pendingChordM, false);

    // Ctrl+G → blur(clearPendingChords) → 취소
    onKeyDown.call(ih, makeEvent({ key: 'g', code: 'KeyG', ctrlKey: true }));
    assert.equal(ih._pendingChordG, true);
    clearPendingChords(ih);
    assert.equal(ih._pendingChordG, false);

    // 타임아웃 만료 시 2번째 키를 chord로 소비하지 않는다
    onKeyDown.call(ih, makeEvent({ key: 'm', code: 'KeyM', ctrlKey: true }));
    ih._pendingChordAt = Date.now() - CHORD_TIMEOUT_MS - 10;
    onKeyDown.call(ih, makeEvent({ key: 's', code: 'KeyS' }));
    assert.deepEqual(dispatched, ['insert:field', 'insert:hyperlink']);
  });
});

test('한글 IME 조합(Process, keyCode=229)에서도 K/M/G/V 4개 chord가 물리 e.code로 동작하고 기존 조합 compositionend를 삼키지 않는다', async () => {
  await withKeyboardModule(({ onKeyDown }) => {
    const { ih, dispatched } = makeMockHandler();

    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyK', ctrlKey: true, isComposing: true, keyCode: 229 }));
    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyE', isComposing: true, keyCode: 229 }));
    assert.equal(
      ih._cellBlockLetterImeGuard.consume('compositionend', '가'),
      false,
      'chord 실행이 이전 조합 음절의 compositionend를 가로채면 안 된다',
    );

    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyT', isComposing: true, keyCode: 229 }));

    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyG', ctrlKey: true, isComposing: true, keyCode: 229 }));
    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyP', isComposing: true, keyCode: 229 }));

    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyV', altKey: true, isComposing: true, keyCode: 229 }));
    onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyT', isComposing: true, keyCode: 229 }));

    assert.deepEqual(dispatched, [
      'insert:field',
      'table:create',
      'view:zoom-fit-page',
      'view:border-transparent',
    ]);
  });
});

test('비-QWERTY(Colemak) 배열에서 chord 2번째 키는 e.key를 우선하고 미매핑 영문자는 물리 code로 오발동하지 않는다', async () => {
  await withKeyboardModule(({ onKeyDown }) => {
    const { ih, dispatched } = makeMockHandler();

    // Colemak Ctrl+M, F (key='f', code='KeyE') → table:formula (insert:endnote 아님)
    onKeyDown.call(ih, makeEvent({ key: 'm', code: 'KeyM', ctrlKey: true }));
    onKeyDown.call(ih, makeEvent({ key: 'f', code: 'KeyE' }));

    // Colemak Ctrl+M, R (key='r', code='KeyS') → 미매핑 (page:hide 오발동 금지)
    onKeyDown.call(ih, makeEvent({ key: 'm', code: 'KeyM', ctrlKey: true }));
    const evR = makeEvent({ key: 'r', code: 'KeyS' });
    onKeyDown.call(ih, evR);
    assert.equal(evR.defaultPrevented, false);

    assert.deepEqual(dispatched, ['table:formula']);
  });
});

test('F5 셀 블록에서 P는 셀 속성, H/W는 셀 높이·너비 균등화 명령으로 라우팅하고 IME 자모를 격리한다', () => {
  const ctx = { inCellSelectionMode: true };
  assert.deepEqual(resolveCellBlockLetterShortcut(makeEvent({ key: 'p', code: 'KeyP' }), ctx), {
    kind: 'dispatch', commandId: 'table:cell-props',
  });
  assert.deepEqual(resolveCellBlockLetterShortcut(makeEvent({ key: 'ㅔ', code: 'KeyP' }), ctx), {
    kind: 'dispatch', commandId: 'table:cell-props',
  });
  assert.deepEqual(resolveCellBlockLetterShortcut(makeEvent({ key: 'h', code: 'KeyH' }), ctx), {
    kind: 'dispatch', commandId: 'table:cell-height-equal',
  });
  assert.deepEqual(resolveCellBlockLetterShortcut(makeEvent({ key: 'w', code: 'KeyW' }), ctx), {
    kind: 'dispatch', commandId: 'table:cell-width-equal',
  });

  const guard = new CellBlockLetterImeGuard();
  assert.equal(guard.arm(makeEvent({ key: 'ㅔ', code: 'KeyP' })), true);
  assert.equal(guard.arm(makeEvent({ key: 'ㅗ', code: 'KeyH' })), true);
  assert.equal(guard.arm(makeEvent({ key: 'ㅈ', code: 'KeyW' })), true);
});

test('F5 셀 선택 · 표 개체 선택 · 그림 개체 선택 중 특수 빈칸 단축키는 선택을 풀거나 삽입하지 않는다', async () => {
  await withKeyboardModule(({ onKeyDown }) => {
    const spaceEvents = [
      () => makeEvent({ key: ' ', code: 'Space', altKey: true }),
      () => makeEvent({ key: ' ', code: 'Space', ctrlKey: true, altKey: true }),
      () => makeEvent({ key: ' ', code: 'Space', ctrlKey: true, shiftKey: true }),
    ];

    for (const mode of [
      { inCellSelectionMode: true },
      { inTableObjectSelection: true },
      { inPictureObjectSelection: true },
    ]) {
      const state = makeMockHandler({ ...mode, enabledCommands: new Set(['format:object-properties']) });
      for (const makeEv of spaceEvents) {
        const ev = makeEv();
        onKeyDown.call(state.ih, ev);
        assert.equal(ev.defaultPrevented, true);
      }
      assert.deepEqual(state.dispatched, []);
      assert.equal(state.exitedCell, false);
      assert.equal(state.exitedTable, false);
      assert.equal(state.exitedPicture, false);
    }

    // 표 개체 선택 중 P 키는 선택을 풀지 않고 개체 속성으로 진입한다.
    const tableObj = makeMockHandler({
      inTableObjectSelection: true,
      enabledCommands: new Set(['format:object-properties']),
    });
    const evP = makeEvent({ key: 'p', code: 'KeyP' });
    onKeyDown.call(tableObj.ih, evP);
    assert.equal(evP.defaultPrevented, true);
    assert.equal(tableObj.exitedTable, false);
    assert.deepEqual(tableObj.dispatched, ['format:object-properties']);
  });
});

test('[B1] IME 조합 중 Ctrl+Z 실행 시 조합을 먼저 확정해 인접 기존 텍스트를 삭제하지 않고 Undo/Redo 이력을 보존한다', async () => {
  const vite = await createServer({
    root: rootDir,
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
  });
  try {
    const [kb, textMod, historyMod, cmdMod] = await Promise.all([
      vite.ssrLoadModule('/src/engine/input-handler-keyboard.ts'),
      vite.ssrLoadModule('/src/engine/input-handler-text.ts'),
      vite.ssrLoadModule('/src/engine/history.ts'),
      vite.ssrLoadModule('/src/engine/command.ts'),
    ]) as [
      typeof import('../src/engine/input-handler-keyboard.ts'),
      typeof import('../src/engine/input-handler-text.ts'),
      typeof import('../src/engine/history.ts'),
      typeof import('../src/engine/command.ts'),
    ];

    let docText = 'B';
    let pos = { sectionIndex: 0, paragraphIndex: 0, charOffset: 0 };
    const history = new historyMod.CommandHistory();
    const replaceSlice = (off: number, del: number, ins: string) => {
      const chars = [...docText];
      chars.splice(off, del, ...[...ins]);
      docText = chars.join('');
    };
    const wasm: any = {
      getParagraphLength: () => [...docText].length,
      getLogicalLength: () => [...docText].length,
      getTextRange: (_s: number, _p: number, off: number, count: number) => [...docText].slice(off, off + count).join(''),
      insertText: (_s: number, _p: number, off: number, txt: string) => replaceSlice(off, 0, txt),
      insertTextLocal: (_s: number, _p: number, off: number, txt: string) => {
        replaceSlice(off, 0, txt);
        return { ok: true, usedLocal: true, affectedPageIndex: 0 };
      },
      deleteText: (_s: number, _p: number, off: number, count: number) => replaceSlice(off, count, ''),
      replaceBodyTextLocal: (_s: number, _p: number, off: number, del: number, ins: string) => {
        replaceSlice(off, del, ins);
        return { ok: true, flowChanged: false, affectedPageIndex: 0 };
      },
      snapshotCapacity: () => 100,
      hasBodyInlineCaretSlots: () => false,
      clearActiveField: () => {},
    };
    const ih: any = {
      active: true,
      insertMode: true,
      isComposing: false,
      compositionAnchor: null,
      compositionLength: 0,
      compositionBodyLogical: false,
      compositionAreaTextStart: null,
      _compositionCovered: '',
      _compositionFragment: null,
      _compositionOutsideField: false,
      _lastCompositionText: '',
      _lastComposedText: '',
      _earlyCommittedComposition: null,
      _isIOS: false,
      _pendingChordK: false,
      _pendingChordM: false,
      _pendingChordV: false,
      _pendingChordG: false,
      _pendingChordAt: 0,
      _cellBlockLetterImeGuard: new CellBlockLetterImeGuard(),
      textarea: { value: '', focus() {} },
      caret: { hide() {}, hideComposition() {} },
      selectionRenderer: { clear() {} },
      cellSelectionRenderer: { clear() {} },
      pictureObjectRenderer: { clear() {} },
      eventBus: { emit() {} },
      wasm,
      history,
      cursor: {
        hasSelection: () => false,
        isInHeaderFooter: () => false,
        isInFootnote: () => false,
        isInPictureObjectSelection: () => false,
        isInTableObjectSelection: () => false,
        isInBlockSelectionMode: () => false,
        isInCellSelectionMode: () => false,
        isProtectedCellSelectionMode: () => false,
        isInCell: () => false,
        isInTextBox: () => false,
        nestingDepth: () => 0,
        getPosition: () => ({ ...pos }),
        getRect: () => ({ pageIndex: 0 }),
        moveTo(next: any) { pos = { ...next }; },
      },
      canInsertTextInFormMode: () => true,
      canDeleteTextInFormMode: () => true,
      canDeleteSelectionInFormMode: () => true,
      getPendingCharShape: () => undefined,
      applyPendingCharShapeToRange: () => false,
      resetRawTextMutationEffects() {},
      consumeRawTextMutationBeforeCursor: () => false,
      prepareTextMutationBeforeCursor() {},
      afterEdit() {},
      afterTextInputEdit() {},
      updateCaret() {},
      updateSelection() {},
      updateCellSelection() {},
      getTextAt(p: any, count: number) { return textMod.getTextAt.call(ih, p, count); },
      replaceTextAtRaw(p: any, del: number, txt: string) { return textMod.replaceTextAtRaw.call(ih, p, del, txt); },
      insertTextAtRaw(p: any, txt: string) { return textMod.insertTextAtRaw.call(ih, p, txt); },
      finalizeCompositionBeforeCommand(opts?: { allowSyllableUpgrade?: boolean }) {
        return textMod.finalizeCompositionBeforeCommand.call(ih, opts);
      },
      executeOperation(op: any) {
        if (op.kind === 'record') history.recordWithoutExecute(op.command, wasm);
        else if (op.kind === 'command') pos = { ...history.execute(op.command, wasm) };
      },
      dispatcher: {
        isEnabled: (id: string) => id === 'edit:undo' ? history.canUndo() : id === 'edit:redo' ? history.canRedo() : true,
        dispatch(id: string) {
          if (id === 'edit:undo') {
            const next = history.undo(wasm);
            if (next) pos = { ...next };
          } else if (id === 'edit:redo') {
            const next = history.redo(wasm);
            if (next) pos = { ...next };
          }
        },
      },
    };

    // 1) 'B' 앞에 'X' 삽입 (1초 전 타임스탬프로 별도 이력 유지) → 'XB'
    ih.executeOperation({ kind: 'command', command: new cmdMod.InsertTextCommand({ ...pos }, 'X', Date.now() - 1000) });
    assert.equal(docText, 'XB');

    // 2) 오프셋 1에서 한글 '한' 조합 시작 → 'X한B'
    textMod.onCompositionStart.call(ih);
    ih.textarea.value = '한';
    textMod.onInput.call(ih, { inputType: 'insertCompositionText', isComposing: true, data: '한' } as InputEvent);
    assert.equal(docText, 'X한B');

    // 3) IME 조합 중 Process + Ctrl+KeyZ 실행 → '한' 확정 후 Undo되어 'XB'
    const evUndo = makeEvent({ key: 'Process', code: 'KeyZ', ctrlKey: true, isComposing: true, keyCode: 229 });
    kb.onKeyDown.call(ih, evUndo);
    assert.equal(evUndo.defaultPrevented, true);
    assert.equal(docText, 'XB');

    // 4) 뒤따르는 native compositionend + 유령 input이 'B'를 이력으로 잘못 기록하거나 재삽입하지 않아야 한다
    textMod.onCompositionEnd.call(ih, { data: '한' } as CompositionEvent);
    ih.textarea.value = '한';
    textMod.onInput.call(ih, { inputType: 'insertFromComposition', isComposing: false, data: '한' } as InputEvent);
    assert.equal(docText, 'XB');

    // 5) 추가 Undo 시 'X'만 되돌리고 기존 'B'는 보존, Redo 시 'XB'→'X한B' 복원
    ih.dispatcher.dispatch('edit:undo');
    assert.equal(docText, 'B', '기존 텍스트 B가 삭제되면 안 된다');
    assert.equal(history.canUndo(), false);
    ih.dispatcher.dispatch('edit:redo');
    assert.equal(docText, 'XB');
    ih.dispatcher.dispatch('edit:redo');
    assert.equal(docText, 'X한B');
  } finally {
    await vite.close();
  }
});

test('[B2] IME 조합 중 Ctrl+M,E 실행 시 본문 조합을 먼저 본문 이력으로 확정한 뒤 미주 모드로 진입한다', async () => {
  const vite = await createServer({
    root: rootDir,
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
  });
  try {
    const [kb, textMod, historyMod] = await Promise.all([
      vite.ssrLoadModule('/src/engine/input-handler-keyboard.ts'),
      vite.ssrLoadModule('/src/engine/input-handler-text.ts'),
      vite.ssrLoadModule('/src/engine/history.ts'),
    ]) as [
      typeof import('../src/engine/input-handler-keyboard.ts'),
      typeof import('../src/engine/input-handler-text.ts'),
      typeof import('../src/engine/history.ts'),
    ];

    let bodyText = '';
    let inEndnote = false;
    const recordedTypes: string[] = [];
    let pos = { sectionIndex: 0, paragraphIndex: 0, charOffset: 0 };
    const history = new historyMod.CommandHistory();
    const replaceBody = (off: number, del: number, ins: string) => {
      const chars = [...bodyText];
      chars.splice(off, del, ...[...ins]);
      bodyText = chars.join('');
    };
    const wasm: any = {
      getParagraphLength: () => [...bodyText].length,
      getLogicalLength: () => [...bodyText].length,
      getTextRange: (_s: number, _p: number, off: number, count: number) => [...bodyText].slice(off, off + count).join(''),
      insertText: (_s: number, _p: number, off: number, txt: string) => replaceBody(off, 0, txt),
      insertTextLocal: (_s: number, _p: number, off: number, txt: string) => {
        replaceBody(off, 0, txt);
        return { ok: true, usedLocal: true, affectedPageIndex: 0 };
      },
      deleteText: (_s: number, _p: number, off: number, count: number) => replaceBody(off, count, ''),
      replaceBodyTextLocal: (_s: number, _p: number, off: number, del: number, ins: string) => {
        replaceBody(off, del, ins);
        return { ok: true, flowChanged: false, affectedPageIndex: 0 };
      },
      insertTextInFootnote: () => { throw new Error('본문 조합이 미주 텍스트로 기록되면 안 된다'); },
      deleteTextInFootnote: () => { throw new Error('본문 조합이 미주 삭제로 기록되면 안 된다'); },
      snapshotCapacity: () => 100,
      hasBodyInlineCaretSlots: () => false,
      clearActiveField: () => {},
    };
    const ih: any = {
      active: true,
      insertMode: true,
      isComposing: false,
      compositionAnchor: null,
      compositionLength: 0,
      compositionBodyLogical: false,
      compositionAreaTextStart: null,
      _compositionCovered: '',
      _compositionFragment: null,
      _compositionOutsideField: false,
      _lastCompositionText: '',
      _lastComposedText: '',
      _earlyCommittedComposition: null,
      _isIOS: false,
      _pendingChordK: false,
      _pendingChordM: false,
      _pendingChordV: false,
      _pendingChordG: false,
      _pendingChordAt: 0,
      _cellBlockLetterImeGuard: new CellBlockLetterImeGuard(),
      textarea: { value: '', focus() {} },
      caret: { hide() {}, hideComposition() {} },
      selectionRenderer: { clear() {} },
      eventBus: { emit() {} },
      wasm,
      history,
      cursor: {
        hasSelection: () => false,
        isInHeaderFooter: () => false,
        isInFootnote: () => inEndnote,
        fnSectionIdx: 0,
        fnParaIdx: 0,
        fnControlIdx: 0,
        fnFootnoteIndex: 0,
        fnPageNum: 0,
        fnInnerParaIdx: 0,
        fnCharOffset: 2,
        isInPictureObjectSelection: () => false,
        isInTableObjectSelection: () => false,
        isInBlockSelectionMode: () => false,
        isInCellSelectionMode: () => false,
        isProtectedCellSelectionMode: () => false,
        isInCell: () => false,
        isInTextBox: () => false,
        nestingDepth: () => 0,
        getPosition: () => ({ ...pos }),
        getRect: () => ({ pageIndex: 0 }),
        moveTo(next: any) { pos = { ...next }; },
      },
      canInsertTextInFormMode: () => true,
      canDeleteTextInFormMode: () => true,
      canDeleteSelectionInFormMode: () => true,
      getPendingCharShape: () => undefined,
      applyPendingCharShapeToRange: () => false,
      resetRawTextMutationEffects() {},
      consumeRawTextMutationBeforeCursor: () => false,
      prepareTextMutationBeforeCursor() {},
      afterEdit() {},
      afterTextInputEdit() {},
      updateCaret() {},
      getTextAt(p: any, count: number) { return textMod.getTextAt.call(ih, p, count); },
      replaceTextAtRaw(p: any, del: number, txt: string) { return textMod.replaceTextAtRaw.call(ih, p, del, txt); },
      insertTextAtRaw(p: any, txt: string) { return textMod.insertTextAtRaw.call(ih, p, txt); },
      finalizeCompositionBeforeCommand(opts?: { allowSyllableUpgrade?: boolean }) {
        return textMod.finalizeCompositionBeforeCommand.call(ih, opts);
      },
      executeOperation(op: any) {
        if (op.kind === 'record') {
          recordedTypes.push(op.command.type);
          history.recordWithoutExecute(op.command, wasm);
        }
      },
      dispatcher: {
        isEnabled: () => true,
        dispatch(id: string) {
          if (id === 'insert:endnote') {
            assert.equal(ih.isComposing, false, '미주 진입 전에 본문 조합이 먼저 확정돼 있어야 한다');
            inEndnote = true;
          }
        },
      },
    };

    textMod.onCompositionStart.call(ih);
    ih.textarea.value = '한';
    textMod.onInput.call(ih, { inputType: 'insertCompositionText', isComposing: true, data: '한' } as InputEvent);
    kb.onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
    kb.onKeyDown.call(ih, makeEvent({ key: 'Process', code: 'KeyE', isComposing: true, keyCode: 229 }));
    // 미주 모드 진입 이후 뒤늦게 도착한 native compositionend / ghost input이 미주에 기록되면 안 된다
    textMod.onCompositionEnd.call(ih, { data: '한' } as CompositionEvent);
    ih.textarea.value = '한';
    textMod.onInput.call(ih, { inputType: 'insertFromComposition', isComposing: false, data: '한' } as InputEvent);

    assert.equal(inEndnote, true);
    assert.deepEqual(recordedTypes, ['insertText'], '본문 InsertTextCommand만 기록되고 InsertTextInFootnoteCommand는 금지');
  } finally {
    await vite.close();
  }
});

test('[I4 · I6 · I7 · I8 · M3] 개체 IME Process+KeyP · 비-QWERTY 우선순위 · IME Escape chord 취소 · Ctrl+K→Ctrl+E 비파괴 · F5 Ctrl+Shift+Delete', async () => {
  await withKeyboardModule(({ onKeyDown }) => {
    // I4: 표/그림 개체 선택 상태에서 한글 IME Process+KeyP가 IME 조기 반환 전에 format:object-properties 실행 + 후속 조합 격리
    for (const mode of [{ inTableObjectSelection: true }, { inPictureObjectSelection: true }]) {
      const state = makeMockHandler({ ...mode, enabledCommands: new Set(['format:object-properties']) });
      const ev = makeEvent({ key: 'Process', code: 'KeyP', isComposing: true, keyCode: 229 });
      onKeyDown.call(state.ih, ev);
      assert.equal(ev.defaultPrevented, true);
      assert.deepEqual(state.dispatched, ['format:object-properties']);
      assert.equal(state.exitedTable, false);
      assert.equal(state.exitedPicture, false);
      assert.equal(state.ih._cellBlockLetterImeGuard.consume('compositionstart'), true);
      assert.equal(state.ih._cellBlockLetterImeGuard.consume('input', 'ㅔ'), true);
      assert.equal(state.ih._cellBlockLetterImeGuard.consume('compositionend', 'ㅔ'), true);
    }

    // I6 (F5): 비-QWERTY key='h'+code='KeyP' → 높이 균등화, key='w'+code='KeyP' → 너비 균등화, 미매핑 영문자 key='r'+code='KeyP' → null
    const f5Ctx = { inCellSelectionMode: true };
    assert.deepEqual(resolveCellBlockLetterShortcut(makeEvent({ key: 'h', code: 'KeyP' }), f5Ctx), {
      kind: 'dispatch', commandId: 'table:cell-height-equal',
    });
    assert.deepEqual(resolveCellBlockLetterShortcut(makeEvent({ key: 'w', code: 'KeyP' }), f5Ctx), {
      kind: 'dispatch', commandId: 'table:cell-width-equal',
    });
    assert.equal(resolveCellBlockLetterShortcut(makeEvent({ key: 'r', code: 'KeyP' }), f5Ctx), null);

    // I6 (IME chord arming): IME 중 논리 영문자 Ctrl+i(code='KeyG')는 G chord가 아니라 format:italic으로 라우팅
    const imeNonQwerty = makeMockHandler({ enabledCommands: new Set(['format:italic']) });
    onKeyDown.call(imeNonQwerty.ih, makeEvent({ key: 'i', code: 'KeyG', ctrlKey: true, isComposing: true, keyCode: 229 }));
    assert.equal(imeNonQwerty.ih._pendingChordG, false);
    assert.deepEqual(imeNonQwerty.dispatched, ['format:italic']);

    // I7: 4개 chord 모두 IME Process+Escape 시 chord만 취소하고 _pendingNavAfterIME를 예약하지 않는다
    for (const [key, code, mods] of [
      ['k', 'KeyK', { ctrlKey: true }],
      ['m', 'KeyM', { ctrlKey: true }],
      ['g', 'KeyG', { ctrlKey: true }],
      ['v', 'KeyV', { altKey: true }],
    ] as const) {
      const st = makeMockHandler();
      st.ih._pendingNavAfterIME = null;
      onKeyDown.call(st.ih, makeEvent({ key: 'Process', code, ...mods, isComposing: true, keyCode: 229 }));
      const escEv = makeEvent({ key: 'Process', code: 'Escape', isComposing: true, keyCode: 229 });
      onKeyDown.call(st.ih, escEv);
      assert.equal(escEv.defaultPrevented, true, `${key} chord IME Escape는 preventDefault`);
      assert.equal(st.ih._pendingChordK || st.ih._pendingChordM || st.ih._pendingChordG || st.ih._pendingChordV, false);
      assert.equal(st.ih._pendingNavAfterIME, null, `${key} chord IME Escape는 _pendingNavAfterIME를 예약하면 안 된다`);
    }

    // I8: 선택이 있어 edit:delete가 활성화된 상태에서도 Ctrl+K → Ctrl+E 는 edit:delete가 아니라 insert:field 실행
    const kThenCtrlE = makeMockHandler({ enabledCommands: new Set(['edit:delete', 'insert:field']) });
    onKeyDown.call(kThenCtrlE.ih, makeEvent({ key: 'k', code: 'KeyK', ctrlKey: true }));
    const ctrlE = makeEvent({ key: 'e', code: 'KeyE', ctrlKey: true });
    onKeyDown.call(kThenCtrlE.ih, ctrlE);
    assert.equal(ctrlE.defaultPrevented, true);
    assert.deepEqual(kThenCtrlE.dispatched, ['insert:field']);

    // M3: F5 셀 선택 상태에서 Ctrl+Shift+Delete는 선택을 해제하지 않는 무해한 no-op
    const f5Del = makeMockHandler({ inCellSelectionMode: true });
    const csd = makeEvent({ key: 'Delete', code: 'Delete', ctrlKey: true, shiftKey: true });
    onKeyDown.call(f5Del.ih, csd);
    assert.equal(csd.defaultPrevented, true);
    assert.equal(f5Del.exitedCell, false);
    assert.deepEqual(f5Del.dispatched, []);
  });
});

test('[I5 · I8] 표 개체 속성(format:object-properties)은 직전 커서 cellIndex가 아닌 0을 전달하고 insert:field 표기는 Ctrl+K,E다', async () => {
  const { readFileSync } = await import('node:fs');
  const { join } = await import('node:path');
  const formatSrc = readFileSync(join(rootDir, 'src/command/commands/format.ts'), 'utf8');
  const insertSrc = readFileSync(join(rootDir, 'src/command/commands/insert.ts'), 'utf8');
  const htmlSrc = readFileSync(join(rootDir, 'index.html'), 'utf8');

  // I5: selectedTableRef 경로에서 pos.cellIndex 대신 0 전달
  assert.match(formatSrc, /if \(ref\) \{\s*const tableCtx = \{ sec: ref\.sec, ppi: ref\.ppi, ci: ref\.ci, cellPath: ref\.cellPath \};\s*const dialog = new TableCellPropsDialog\(services\.wasm, services\.eventBus, tableCtx, 0, 'table', services\);/);
  // I8: Ctrl+K+E 제거 및 Ctrl+K,E 통일
  assert.doesNotMatch(insertSrc, /Ctrl\+K\+E/);
  assert.doesNotMatch(htmlSrc, /Ctrl\+K\+E/);
  assert.match(insertSrc, /id: 'insert:field'[\s\S]*?shortcutLabel: 'Ctrl\+K,E'/);
  assert.match(htmlSrc, /data-cmd="insert:field"[\s\S]*?<span class="md-shortcut">Ctrl\+K,E<\/span>/);
});

test('[R2 B1 · B2 · I4 · I7 · I8 · N4] 일반 keydown Undo · #10395 지연 완료(Undo/Redo/미주/Ctrl+G,P) · event-only I4 · fcitx 재전달 Escape · 비활성 Ctrl+M,Ctrl+E · 별도 캐럿 Ctrl+M,T 차단', async () => {
  const vite = await createServer({
    root: rootDir,
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
  });
  try {
    const [kb, textMod, historyMod, cmdMod, navGuardMod, tableCmdMod] = await Promise.all([
      vite.ssrLoadModule('/src/engine/input-handler-keyboard.ts'),
      vite.ssrLoadModule('/src/engine/input-handler-text.ts'),
      vite.ssrLoadModule('/src/engine/history.ts'),
      vite.ssrLoadModule('/src/engine/command.ts'),
      vite.ssrLoadModule('/src/engine/ime-navigation-guard.ts'),
      vite.ssrLoadModule('/src/command/commands/table.ts'),
    ]) as [
      typeof import('../src/engine/input-handler-keyboard.ts'),
      typeof import('../src/engine/input-handler-text.ts'),
      typeof import('../src/engine/history.ts'),
      typeof import('../src/engine/command.ts'),
      typeof import('../src/engine/ime-navigation-guard.ts'),
      { tableCommands: Array<{ id: string; execute: (services: any, params?: any) => void }> },
    ];

    function makeRichEnv(initialText = 'B') {
      let docText = initialText;
      let pos = { sectionIndex: 0, paragraphIndex: 0, charOffset: 0 };
      let inEndnote = false;
      let inHeaderFooter = false;
      let inCell = false;
      let inCellSelection = false;
      let inTableObject = false;
      let pageHidden = false;
      let clearedCellBlock = 0;
      let enteredTableObj = 0;
      const fnCalls: string[] = [];
      let nextSnapId = 1;
      const snaps = new Map<number, { text: string; pageHidden: boolean }>();
      const history = new historyMod.CommandHistory();
      const replaceSlice = (off: number, del: number, ins: string) => {
        const chars = [...docText];
        chars.splice(off, del, ...[...ins]);
        docText = chars.join('');
      };
      const wasm: any = {
        getParagraphLength: () => [...docText].length,
        getLogicalLength: () => [...docText].length,
        getTextRange: (_s: number, _p: number, off: number, count: number) => [...docText].slice(off, off + count).join(''),
        insertText: (_s: number, _p: number, off: number, txt: string) => replaceSlice(off, 0, txt),
        insertTextLocal: (_s: number, _p: number, off: number, txt: string) => {
          replaceSlice(off, 0, txt);
          return { ok: true, flowChanged: false, affectedPageIndex: 0 };
        },
        deleteText: (_s: number, _p: number, off: number, count: number) => replaceSlice(off, count, ''),
        replaceBodyTextLocal: (_s: number, _p: number, off: number, del: number, ins: string) => {
          replaceSlice(off, del, ins);
          return { ok: true, flowChanged: false, affectedPageIndex: 0 };
        },
        saveSnapshot: () => {
          const id = nextSnapId++;
          snaps.set(id, { text: docText, pageHidden });
          return id;
        },
        restoreSnapshot: (id: number) => {
          const saved = snaps.get(id);
          assert.ok(saved !== undefined, `snapshot ${id} must exist`);
          docText = saved.text;
          pageHidden = saved.pageHidden;
        },
        discardSnapshot: (id: number) => { snaps.delete(id); },
        insertTextInFootnote: (...args: unknown[]) => {
          fnCalls.push(`ins:${JSON.stringify(args)}`);
          return { charOffset: 3 };
        },
        deleteTextInFootnote: (...args: unknown[]) => { fnCalls.push(`del:${JSON.stringify(args)}`); },
        snapshotCapacity: () => 100,
        hasBodyInlineCaretSlots: () => false,
        clearActiveField: () => {},
      };
      const dispatched: string[] = [];
      const enabledSet = new Set<string>(['edit:undo', 'edit:redo', 'edit:delete', 'insert:endnote', 'page:hide', 'view:zoom-fit-page', 'format:object-properties']);
      const ih: any = {
        active: true,
        insertMode: true,
        isComposing: false,
        compositionAnchor: null,
        compositionLength: 0,
        compositionBodyLogical: false,
        compositionAreaTextStart: null,
        _compositionCovered: '',
        _compositionFragment: null,
        _compositionOutsideField: false,
        _lastCompositionText: '',
        _lastComposedText: '',
        _pendingEarlyCompositionEnd: false,
        _earlyCommittedComposition: null,
        _capturingEarlyFollowup: false,
        _isIOS: false,
        _pendingChordK: false,
        _pendingChordM: false,
        _pendingChordV: false,
        _pendingChordG: false,
        _pendingChordAt: 0,
        _pendingNavAfterIME: null,
        _imeNavigationGuard: new navGuardMod.ImeNavigationGuard(),
        _cellBlockLetterImeGuard: new CellBlockLetterImeGuard(),
        textarea: { value: '', focus() {} },
        caret: { hide() {}, hideComposition() {} },
        selectionRenderer: { clear() {} },
        cellSelectionRenderer: { clear() {} },
        pictureObjectRenderer: { clear() {} },
        eventBus: { emit() {} },
        wasm,
        history,
        cursor: {
          hasSelection: () => false,
          isInHeaderFooter: () => inHeaderFooter,
          isInFootnote: () => inEndnote,
          fnSectionIdx: 0, fnParaIdx: 0, fnControlIdx: 0, fnFootnoteIndex: 0, fnPageNum: 0, fnInnerParaIdx: 0, fnCharOffset: 2,
          setFnCursorPosition() {},
          isInPictureObjectSelection: () => false,
          isInTableObjectSelection: () => inTableObject,
          isInBlockSelectionMode: () => false,
          isInCellSelectionMode: () => inCellSelection,
          isProtectedCellSelectionMode: () => false,
          isInCell: () => inCell,
          isInTextBox: () => false,
          nestingDepth: () => 0,
          enterTableObjectSelection() { enteredTableObj += 1; inTableObject = true; return true; },
          exitCellSelectionMode() { inCellSelection = false; },
          exitTableObjectSelection() { inTableObject = false; },
          getPosition: () => ({ ...pos }),
          getRect: () => ({ pageIndex: 0 }),
          moveTo(next: any) { pos = { ...next }; },
        },
        canInsertTextInFormMode: () => true,
        canDeleteTextInFormMode: () => true,
        canDeleteSelectionInFormMode: () => true,
        getPendingCharShape: () => undefined,
        applyPendingCharShapeToRange: () => false,
        resetRawTextMutationEffects() {},
        consumeRawTextMutationBeforeCursor: () => false,
        prepareTextMutationBeforeCursor() {},
        flushDeferredPaginationIfNeeded() {},
        cancelDeferredPaginationForOwnedMutation() {},
        afterEdit() {},
        afterTextInputEdit() {},
        updateCaret() {},
        updateSelection() {},
        updateCellSelection() {},
        clearSelectedCellBlock() { clearedCellBlock += 1; },
        getTextAt(p: any, count: number) { return textMod.getTextAt.call(ih, p, count); },
        replaceTextAtRaw(p: any, del: number, txt: string) { return textMod.replaceTextAtRaw.call(ih, p, del, txt); },
        insertTextAtRaw(p: any, txt: string) { return textMod.insertTextAtRaw.call(ih, p, txt); },
        finalizeCompositionBeforeCommand(opts?: { allowSyllableUpgrade?: boolean }) {
          return textMod.finalizeCompositionBeforeCommand.call(ih, opts);
        },
        captureEarlyCompositionFollowup<T>(fn: () => T): T {
          const early = ih._earlyCommittedComposition;
          if (!early || !early.allowUpgrade) return fn();
          const prev = ih._capturingEarlyFollowup;
          ih._capturingEarlyFollowup = true;
          try { return fn(); } finally { ih._capturingEarlyFollowup = prev; }
        },
        handleCtrlKey(e: KeyboardEvent) { return kb.handleCtrlKey.call(ih, e); },
        executeOperation(op: any) {
          if (op.kind === 'record') {
            history.recordWithoutExecute(op.command, wasm);
            if (ih._earlyCommittedComposition) ih._earlyCommittedComposition.allowUpgrade = false;
          } else if (op.kind === 'command') {
            pos = { ...history.execute(op.command, wasm) };
            const top = history.peekUndoTop();
            if (ih._capturingEarlyFollowup && ih._earlyCommittedComposition?.allowUpgrade && ih._earlyCommittedComposition.followupCommand === null && top && top !== ih._earlyCommittedComposition.command) {
              ih._earlyCommittedComposition.followupCommand = top;
            } else if (ih._earlyCommittedComposition) {
              ih._earlyCommittedComposition.allowUpgrade = false;
            }
          } else if (op.kind === 'snapshot') {
            const snapCmd = new cmdMod.SnapshotCommand(op.operationType, { ...pos }, { ...pos }, op.operation);
            pos = { ...history.execute(snapCmd, wasm) };
            const top = history.peekUndoTop();
            if (ih._capturingEarlyFollowup && ih._earlyCommittedComposition?.allowUpgrade && ih._earlyCommittedComposition.followupCommand === null && top && top !== ih._earlyCommittedComposition.command) {
              ih._earlyCommittedComposition.followupCommand = top;
            } else if (ih._earlyCommittedComposition) {
              ih._earlyCommittedComposition.allowUpgrade = false;
            }
          }
        },
        dispatcher: {
          isEnabled: (id: string) => {
            if (id === 'edit:undo') return history.canUndo();
            if (id === 'edit:redo') return history.canRedo();
            return enabledSet.has(id);
          },
          dispatch(id: string) {
            dispatched.push(id);
            if (id === 'edit:undo') {
              if (ih.isComposing) ih.finalizeCompositionBeforeCommand({ allowSyllableUpgrade: false });
              if (ih._earlyCommittedComposition) ih._earlyCommittedComposition.allowUpgrade = false;
              const next = history.undo(wasm);
              if (next) { pos = { ...next }; inEndnote = false; }
            } else if (id === 'edit:redo') {
              if (ih.isComposing) ih.finalizeCompositionBeforeCommand({ allowSyllableUpgrade: true });
              const next = history.redo(wasm);
              if (next) {
                if (ih._earlyCommittedComposition) ih._earlyCommittedComposition.allowUpgrade = false;
                pos = { ...next };
              }
            } else if (id === 'insert:endnote') {
              ih.executeOperation({ kind: 'snapshot', operationType: 'insertEndnote', operation: () => ({ ...pos }) });
              inEndnote = true;
            } else if (id === 'page:hide') {
              ih.executeOperation({
                kind: 'snapshot',
                operationType: 'pageHide',
                operation: () => { pageHidden = true; return { ...pos }; },
              });
            }
          },
        },
      };
      return {
        ih, history, wasm, dispatched, enabledSet, fnCalls,
        getText: () => docText,
        getInEndnote: () => inEndnote,
        getPageHidden: () => pageHidden,
        triggerInputBlur: () => {
          ih._imeNavigationGuard.reset();
          ih._earlyCommittedComposition = null;
          kb.clearPendingChords(ih);
        },
        setInHeaderFooter: (v: boolean) => { inHeaderFooter = v; },
        setInEndnote: (v: boolean) => { inEndnote = v; },
        setInCell: (v: boolean) => { inCell = v; },
        setInCellSelection: (v: boolean) => { inCellSelection = v; },
        setInTableObject: (v: boolean) => { inTableObject = v; },
        getClearedCellBlock: () => clearedCellBlock,
        getEnteredTableObj: () => enteredTableObj,
      };
    }

    // 1) B1-a: ordinary keydown (key='ㅋ', code='KeyZ', keyCode=90, isComposing=false) while ih.isComposing===true
    {
      const env = makeRichEnv('B');
      env.ih.executeOperation({ kind: 'command', command: new cmdMod.InsertTextCommand({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }, 'X', Date.now() - 1000) });
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = '한';
      textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: '한' } as InputEvent);
      assert.equal(env.getText(), 'X한B');

      kb.onKeyDown.call(env.ih, makeEvent({ key: 'ㅋ', code: 'KeyZ', ctrlKey: true, keyCode: 90, isComposing: false }));
      assert.equal(env.getText(), 'XB');
      textMod.onCompositionEnd.call(env.ih, { data: '한' } as CompositionEvent);
      env.ih.textarea.value = '한';
      textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '한' } as InputEvent);
      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.getText(), 'B', '일반 keydown Ctrl+Z도 기존 B를 삭제하면 안 된다');
    }

    // 2) B1-b: XㅏB → Process Ctrl+Z → XB(Redo 유지) → compositionend('하') + ghost input('하') → XB 유지 + Redo 유지
    {
      const env = makeRichEnv('B');
      env.ih.executeOperation({ kind: 'command', command: new cmdMod.InsertTextCommand({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }, 'X', Date.now() - 1000) });
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyZ', ctrlKey: true, isComposing: true, keyCode: 229 }));
      assert.equal(env.getText(), 'XB');
      assert.equal(env.history.canRedo(), true);
      textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(env.getText(), 'XB', 'Undo 뒤 지연 완성 음절 유령 입력이 새 편집을 만들면 안 된다');
      assert.equal(env.history.canRedo(), true, 'Redo 스택이 손실되면 안 된다');
    }

    // 3) B1-c: 기존 Redo 존재 → 'ㅏ' 조합 → Process Ctrl+Y → compositionend('하') + ghost input('하') → '하B' (중복 'ㅏ하B' 금지)
    {
      const env = makeRichEnv('B');
      env.ih.executeOperation({ kind: 'command', command: new cmdMod.InsertTextCommand({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }, 'Z', Date.now() - 1000) });
      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.history.canRedo(), true);
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyY', ctrlKey: true, isComposing: true, keyCode: 229 }));
      textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(env.getText(), '하B', 'Ctrl+Y 뒤 중복 ㅏ하B 금지');
    }

    // 4) B2 (#10395): 'B' → 조합 'ㅏ' → Process Ctrl+M,E → compositionend('하') + ghost input('하') → 본문 '하B', 미주 오염 0, Undo 2회로 '하B'→'B'
    {
      const env = makeRichEnv('B');
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyE', isComposing: true, keyCode: 229 }));
      textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(env.getInEndnote(), true);
      assert.equal(env.getText(), '하B', '본문 미완성 모음이 완성 음절 하로 승격돼야 한다');
      assert.deepEqual(env.fnCalls, [], '미주 편집 공간에 유령 하가 들어가면 안 된다');
      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.getText(), '하B', '미주 스냅샷 Undo 후에도 본문 하B 유지');
      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.getText(), 'B', '두 번째 Undo 후 원문 B 복원');
    }

    // 5) B2 (Ctrl+G,P): 조합 'ㅏ' → Process Ctrl+G,P → compositionend('하') + ghost input('하') → '하B'
    {
      const env = makeRichEnv('B');
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyG', ctrlKey: true, isComposing: true, keyCode: 229 }));
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyP', isComposing: true, keyCode: 229 }));
      textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(env.getText(), '하B');
    }

    // 6) I4: 표 개체 선택 + Process/KeyP → compositionstart → event-only compositionend(data='ㅔ', textarea.value='') → input('ㅔ') 차단
    {
      const env = makeRichEnv('B');
      env.setInTableObject(true);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyP', isComposing: true, keyCode: 229 }));
      assert.deepEqual(env.dispatched, ['format:object-properties']);
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = '';
      textMod.onCompositionEnd.call(env.ih, { data: 'ㅔ' } as CompositionEvent);
      env.ih.textarea.value = 'ㅔ';
      textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: 'ㅔ', preventDefault() {} } as unknown as InputEvent);
      assert.equal(env.getText(), 'B', 'event-only compositionend.data 유령 ㅔ가 문서에 들어가면 안 된다');
    }

    // 7) I7: 4개 chord 모두 셀 조합 중 Process+Escape → compositionend → fcitx 재전달 Escape가 셀을 탈출하지 않음
    for (const [code, mods] of [
      ['KeyK', { ctrlKey: true }],
      ['KeyM', { ctrlKey: true }],
      ['KeyG', { ctrlKey: true }],
      ['KeyV', { altKey: true }],
    ] as const) {
      const env = makeRichEnv('B');
      env.setInCell(true);
      textMod.onCompositionStart.call(env.ih);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code, ...mods, isComposing: true, keyCode: 229 }));
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'Escape', isComposing: true, keyCode: 229 }));
      textMod.onCompositionEnd.call(env.ih, { data: '' } as CompositionEvent);
      const forwardedEsc = makeEvent({ key: 'Escape', code: 'Escape', isComposing: false, keyCode: 27 });
      kb.onKeyDown.call(env.ih, forwardedEsc);
      assert.equal(forwardedEsc.defaultPrevented, true, `${code}: fcitx 재전달 Escape 소비`);
      assert.equal(env.getEnteredTableObj(), 0, `${code}: 재전달 Escape가 셀에서 표 개체 선택으로 탈출하면 안 된다`);
    }

    // 8) I8: 비활성 Ctrl+M,Ctrl+E (표 셀 / F5 블록)가 파괴적 edit:delete / clearSelectedCellBlock으로 폴스루하지 않는다
    {
      const env = makeRichEnv('B');
      env.enabledSet.delete('insert:endnote');
      env.setInCell(true);
      // 일반 키다운
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'm', code: 'KeyM', ctrlKey: true }));
      const ctrlE = makeEvent({ key: 'e', code: 'KeyE', ctrlKey: true });
      kb.onKeyDown.call(env.ih, ctrlE);
      assert.equal(ctrlE.defaultPrevented, true);
      assert.deepEqual(env.dispatched, []);
      // IME Process + F5 셀 블록
      env.setInCellSelection(true);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
      const imeCtrlE = makeEvent({ key: 'Process', code: 'KeyE', ctrlKey: true, isComposing: true, keyCode: 229 });
      kb.onKeyDown.call(env.ih, imeCtrlE);
      assert.equal(imeCtrlE.defaultPrevented, true);
      assert.equal(env.getClearedCellBlock(), 0, '비활성 Ctrl+M,Ctrl+E가 F5 셀 블록 내용을 지우면 안 된다');
    }

    // 9) N4: 머리말/꼬리말·각주에서 IME Process Ctrl+M,T가 본문 캐럿에 표를 만들지 않는다
    for (const area of ['hf', 'fn'] as const) {
      const env = makeRichEnv('B');
      env.enabledSet.add('table:create');
      if (area === 'hf') env.setInHeaderFooter(true);
      else env.setInEndnote(true);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
      assert.equal(env.ih._pendingChordM, false, `${area}: 별도 캐럿에서 M chord 진입 차단`);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyT', isComposing: true, keyCode: 229 }));
      assert.deepEqual(env.dispatched, [], `${area}: table:create 실행 금지`);

      // table:create 직접 호출도 별도 캐럿에서 차단
      const createCmd = tableCmdMod.tableCommands.find((c) => c.id === 'table:create')!;
      let touchedPos = false;
      createCmd.execute({
        getInputHandler: () => ({
          isInSeparateCaretSpace: () => true,
          getCursorPosition: () => { touchedPos = true; return { sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }; },
        }),
      });
      assert.equal(touchedPos, false, `${area}: table:create 직접 호출도 별도 캐럿에서 조기 반환`);
    }

    // 10) B1 확장 — 하→한, ㅎ→하, blur 경유 ㅏ→하 모두 Undo 후 유령 input이 Redo를 깨지 않는다 (일반·Process Ctrl+Z)
    for (const [preview, finalText, withBlur] of [
      ['하', '한', false],
      ['ㅎ', '하', false],
      ['ㅏ', '하', true],
    ] as const) {
      for (const isProcess of [false, true]) {
        const env = makeRichEnv('B');
        env.ih.executeOperation({ kind: 'command', command: new cmdMod.InsertTextCommand({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }, 'X', Date.now() - 1000) });
        textMod.onCompositionStart.call(env.ih);
        env.ih.textarea.value = preview;
        textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: preview } as InputEvent);
        assert.equal(env.getText(), `X${preview}B`);

        kb.onKeyDown.call(env.ih, makeEvent({
          key: isProcess ? 'Process' : 'ㅋ',
          code: 'KeyZ',
          ctrlKey: true,
          isComposing: isProcess,
          keyCode: isProcess ? 229 : 90,
        }));
        assert.equal(env.getText(), 'XB');
        assert.equal(env.history.canRedo(), true);
        if (withBlur) env.triggerInputBlur();

        textMod.onCompositionEnd.call(env.ih, { data: finalText } as CompositionEvent);
        env.ih.textarea.value = finalText;
        const ghost = textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: finalText } as InputEvent);
        assert.equal(ghost, false, `${preview}→${finalText} blur=${withBlur} process=${isProcess}: 유령 input 차단`);
        assert.equal(env.getText(), 'XB', `${preview}→${finalText} blur=${withBlur} process=${isProcess}: 본문 XB 유지`);
        assert.equal(env.history.canRedo(), true, `${preview}→${finalText} blur=${withBlur} process=${isProcess}: Redo 보존`);
      }
    }

    // 11) B2 확장 — 연속 커맨드(FW→NB→Ctrl+M,E / Ctrl+M,E→FW / 하→Ctrl+M,E→한) 뒤에도 미주 오염 0
    {
      // ㅏ → FW → NB → Ctrl+M,E → compositionend('하') + ghost('하')
      const env1 = makeRichEnv('B');
      textMod.onCompositionStart.call(env1.ih);
      env1.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env1.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      textMod.insertCommittedText.call(env1.ih, '\u001F');
      textMod.insertCommittedText.call(env1.ih, '\u001E');
      kb.onKeyDown.call(env1.ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
      kb.onKeyDown.call(env1.ih, makeEvent({ key: 'Process', code: 'KeyE', isComposing: true, keyCode: 229 }));
      textMod.onCompositionEnd.call(env1.ih, { data: '하' } as CompositionEvent);
      env1.ih.textarea.value = '하';
      assert.equal(textMod.onInput.call(env1.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent), false);
      assert.deepEqual(env1.fnCalls, [], 'FW→NB→Ctrl+M,E 뒤 미주에 유령 하가 들어가면 안 된다');

      // ㅏ → Ctrl+M,E → FW(미주 안) → compositionend('하') + ghost('하')
      const env2 = makeRichEnv('B');
      textMod.onCompositionStart.call(env2.ih);
      env2.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env2.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      kb.onKeyDown.call(env2.ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
      kb.onKeyDown.call(env2.ih, makeEvent({ key: 'Process', code: 'KeyE', isComposing: true, keyCode: 229 }));
      textMod.insertCommittedText.call(env2.ih, '\u001F');
      const fnCallsAfterFw = env2.fnCalls.length;
      textMod.onCompositionEnd.call(env2.ih, { data: '하' } as CompositionEvent);
      env2.ih.textarea.value = '하';
      assert.equal(textMod.onInput.call(env2.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent), false);
      assert.equal(env2.fnCalls.length, fnCallsAfterFw, 'Ctrl+M,E→FW 뒤 미주에 유령 하가 추가되면 안 된다');

      // 하 → Ctrl+M,E → compositionend('한') + ghost('한')
      const env3 = makeRichEnv('B');
      textMod.onCompositionStart.call(env3.ih);
      env3.ih.textarea.value = '하';
      textMod.onInput.call(env3.ih, { inputType: 'insertCompositionText', isComposing: true, data: '하' } as InputEvent);
      kb.onKeyDown.call(env3.ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
      kb.onKeyDown.call(env3.ih, makeEvent({ key: 'Process', code: 'KeyE', isComposing: true, keyCode: 229 }));
      textMod.onCompositionEnd.call(env3.ih, { data: '한' } as CompositionEvent);
      env3.ih.textarea.value = '한';
      assert.equal(textMod.onInput.call(env3.ih, { inputType: 'insertFromComposition', isComposing: false, data: '한' } as InputEvent), false);
      assert.deepEqual(env3.fnCalls, [], '하→Ctrl+M,E 뒤 최종 한 유령 입력이 미주에 들어가면 안 된다');
    }

    // 12) N6 — Ctrl+M,S(감추기) SnapshotCommand도 지연 음절 승격 시 beforeId를 함께 갱신한다
    for (const isProcess of [false, true]) {
      const env = makeRichEnv('B');
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      kb.onKeyDown.call(env.ih, makeEvent({
        key: isProcess ? 'Process' : 'm',
        code: 'KeyM',
        ctrlKey: true,
        isComposing: isProcess,
        keyCode: isProcess ? 229 : 77,
      }));
      kb.onKeyDown.call(env.ih, makeEvent({
        key: isProcess ? 'Process' : 's',
        code: 'KeyS',
        isComposing: isProcess,
        keyCode: isProcess ? 229 : 83,
      }));
      textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(env.getText(), '하B');
      assert.equal(env.getPageHidden(), true);

      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.getText(), '하B', `process=${isProcess}: 감추기 Undo 후 미완성 ㅏB가 아니라 하B 유지`);
      assert.equal(env.getPageHidden(), false);

      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.getText(), 'B');
      assert.equal(env.getPageHidden(), false);

      env.ih.dispatcher.dispatch('edit:redo');
      assert.equal(env.getText(), '하B');
      assert.equal(env.getPageHidden(), false);

      env.ih.dispatcher.dispatch('edit:redo');
      assert.equal(env.getText(), '하B');
      assert.equal(env.getPageHidden(), true);
    }

    // 13) N9 — SnapshotCommand.refreshBeforeForPriorUpgrade 두 번째 승격 실패 시 beforeId가 부분 커밋되지 않는다
    {
      const env = makeRichEnv('B');
      textMod.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyM', ctrlKey: true, isComposing: true, keyCode: 229 }));
      kb.onKeyDown.call(env.ih, makeEvent({ key: 'Process', code: 'KeyE', isComposing: true, keyCode: 229 }));

      const origReplace = env.wasm.replaceBodyTextLocal;
      let replaceCalls = 0;
      env.wasm.replaceBodyTextLocal = (...args: any[]) => {
        replaceCalls += 1;
        if (replaceCalls === 2) throw new Error('injected second upgrade failure');
        return origReplace(...args);
      };
      textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.wasm.replaceBodyTextLocal = origReplace;

      assert.equal(env.getText(), 'ㅏB', '실패 후 라이브 본문은 ㅏB 유지');
      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.getText(), 'ㅏB', '미주 Undo 시 beforeId가 부분 승격된 하B가 아니라 ㅏB여야 한다');
      env.ih.dispatcher.dispatch('edit:undo');
      assert.equal(env.getText(), 'B');
      env.ih.dispatcher.dispatch('edit:redo');
      assert.equal(env.getText(), 'ㅏB', 'Redo 시 삽입 커맨드와 일치하는 ㅏB 복원');
    }

    // 14) N10 — 조기 확정과 native compositionend('하') 사이에 insertCompositionText('ㅏ') 미리보기가
    //     재전달돼도 Ctrl+Z, Ctrl+M,E(미주), Ctrl+M,S(감추기) 모두 유령 누수 없이 정상 동작한다 (일반·Process 공통)
    for (const isProcess of [false, true]) {
      // Ctrl+Z: XB + Redo 보존
      {
        const env = makeRichEnv('B');
        env.ih.executeOperation({ kind: 'command', command: new cmdMod.InsertTextCommand({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }, 'X', Date.now() - 1000) });
        textMod.onCompositionStart.call(env.ih);
        env.ih.textarea.value = 'ㅏ';
        textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
        kb.onKeyDown.call(env.ih, makeEvent({
          key: isProcess ? 'Process' : 'ㅋ', code: 'KeyZ', ctrlKey: true, isComposing: isProcess, keyCode: isProcess ? 229 : 90,
        }));
        env.ih.textarea.value = 'ㅏ';
        assert.equal(textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent), false);
        textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
        env.ih.textarea.value = '하';
        assert.equal(textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent), false);
        assert.equal(env.getText(), 'XB', `N10 Ctrl+Z process=${isProcess}: XB 유지`);
        assert.equal(env.history.canRedo(), true, `N10 Ctrl+Z process=${isProcess}: Redo 보존`);
      }

      // Ctrl+M,E: 본문 하B + 미주 오염 0
      {
        const env = makeRichEnv('B');
        textMod.onCompositionStart.call(env.ih);
        env.ih.textarea.value = 'ㅏ';
        textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
        kb.onKeyDown.call(env.ih, makeEvent({
          key: isProcess ? 'Process' : 'm', code: 'KeyM', ctrlKey: true, isComposing: isProcess, keyCode: isProcess ? 229 : 77,
        }));
        kb.onKeyDown.call(env.ih, makeEvent({
          key: isProcess ? 'Process' : 'e', code: 'KeyE', isComposing: isProcess, keyCode: isProcess ? 229 : 69,
        }));
        env.ih.textarea.value = 'ㅏ';
        assert.equal(textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent), false);
        textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
        env.ih.textarea.value = '하';
        assert.equal(textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent), false);
        assert.equal(env.getText(), '하B', `N10 Ctrl+M,E process=${isProcess}: 본문 하B 승격`);
        assert.deepEqual(env.fnCalls, [], `N10 Ctrl+M,E process=${isProcess}: 미주 오염 0`);
      }

      // Ctrl+M,S: 본문 하B + Undo 감추기 후 하B
      {
        const env = makeRichEnv('B');
        textMod.onCompositionStart.call(env.ih);
        env.ih.textarea.value = 'ㅏ';
        textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
        kb.onKeyDown.call(env.ih, makeEvent({
          key: isProcess ? 'Process' : 'm', code: 'KeyM', ctrlKey: true, isComposing: isProcess, keyCode: isProcess ? 229 : 77,
        }));
        kb.onKeyDown.call(env.ih, makeEvent({
          key: isProcess ? 'Process' : 's', code: 'KeyS', isComposing: isProcess, keyCode: isProcess ? 229 : 83,
        }));
        env.ih.textarea.value = 'ㅏ';
        assert.equal(textMod.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent), false);
        textMod.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
        env.ih.textarea.value = '하';
        assert.equal(textMod.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent), false);
        assert.equal(env.getText(), '하B', `N10 Ctrl+M,S process=${isProcess}: 하B 유지`);
        env.ih.dispatcher.dispatch('edit:undo');
        assert.equal(env.getText(), '하B', `N10 Ctrl+M,S process=${isProcess}: 감추기 Undo 후 하B`);
      }
    }
  } finally {
    await vite.close();
  }
});
