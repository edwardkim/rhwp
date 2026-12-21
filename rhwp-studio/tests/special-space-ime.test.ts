import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createServer } from 'vite';

import type { DocumentPosition } from '../src/core/types.ts';
import type { CommandDef } from '../src/command/types.ts';

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));

async function withStudioModules<T>(
  run: (mods: {
    text: typeof import('../src/engine/input-handler-text.ts');
    history: typeof import('../src/engine/history.ts');
    command: typeof import('../src/engine/command.ts');
    insert: { insertCommands: CommandDef[] };
    keyboard: typeof import('../src/engine/input-handler-keyboard.ts');
  }) => T | Promise<T>,
): Promise<T> {
  const vite = await createServer({
    root: rootDir,
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
  });
  try {
    const [text, history, command, insert, keyboard] = await Promise.all([
      vite.ssrLoadModule('/src/engine/input-handler-text.ts'),
      vite.ssrLoadModule('/src/engine/history.ts'),
      vite.ssrLoadModule('/src/engine/command.ts'),
      vite.ssrLoadModule('/src/command/commands/insert.ts'),
      vite.ssrLoadModule('/src/engine/input-handler-keyboard.ts'),
    ]);
    return await run({
      text: text as typeof import('../src/engine/input-handler-text.ts'),
      history: history as typeof import('../src/engine/history.ts'),
      command: command as typeof import('../src/engine/command.ts'),
      insert: insert as { insertCommands: CommandDef[] },
      keyboard: keyboard as typeof import('../src/engine/input-handler-keyboard.ts'),
    });
  } finally {
    await vite.close();
  }
}

function bodyPos(charOffset: number): DocumentPosition {
  return { sectionIndex: 0, paragraphIndex: 0, charOffset };
}

function cellPos(charOffset: number): DocumentPosition {
  return {
    sectionIndex: 0,
    paragraphIndex: 0,
    parentParaIndex: 0,
    controlIndex: 0,
    cellIndex: 0,
    cellParaIndex: 0,
    charOffset,
  };
}

function normalizeInserted(text: string): string {
  return text.replace(/\u001F/g, '\u2007').replace(/\u001E/g, '\u00A0');
}

function makeMockTextEnv(
  mods: {
    text: typeof import('../src/engine/input-handler-text.ts');
    history: typeof import('../src/engine/history.ts');
  },
  mode: 'body' | 'cell',
  initialText: string,
  initialOffset: number,
) {
  let docText = initialText;
  let pos: DocumentPosition = mode === 'body' ? bodyPos(initialOffset) : cellPos(initialOffset);
  const history = new mods.history.CommandHistory();
  let afterEditCount = 0;

  const replaceSlice = (offset: number, del: number, ins: string) => {
    const chars = [...docText];
    chars.splice(offset, del, ...[...normalizeInserted(ins)]);
    docText = chars.join('');
  };

  const wasm: any = {
    getParagraphLength: () => [...docText].length,
    getLogicalLength: () => [...docText].length,
    getTextRange: (_s: number, _p: number, off: number, count: number) =>
      [...docText].slice(off, off + count).join(''),
    getTextInCell: (_s: number, _pp: number, _ci: number, _cell: number, _cp: number, off: number, count: number) =>
      [...docText].slice(off, off + count).join(''),
    insertText: (_s: number, _p: number, off: number, text: string) => replaceSlice(off, 0, text),
    insertTextLocal: (_s: number, _p: number, off: number, text: string) => {
      replaceSlice(off, 0, text);
      return { ok: true, usedLocal: true, affectedPageIndex: 0 };
    },
    deleteText: (_s: number, _p: number, off: number, count: number) => replaceSlice(off, count, ''),
    replaceBodyTextLocal: (_s: number, _p: number, off: number, del: number, ins: string) => {
      replaceSlice(off, del, ins);
      return { ok: true, flowChanged: false, affectedPageIndex: 0 };
    },
    insertTextInCell: (_s: number, _pp: number, _ci: number, _cell: number, _cp: number, off: number, text: string) =>
      replaceSlice(off, 0, text),
    insertTextInCellDeferredPagination: (
      _s: number, _pp: number, _ci: number, _cell: number, _cp: number, off: number, text: string,
    ) => {
      replaceSlice(off, 0, text);
      return { ok: true, paginationDeferred: true, cellFlowChanged: false, affectedPageIndex: 0 };
    },
    deleteTextInCell: (_s: number, _pp: number, _ci: number, _cell: number, _cp: number, off: number, count: number) =>
      replaceSlice(off, count, ''),
    replaceTextInCellDeferredPagination: (
      _s: number, _pp: number, _ci: number, _cell: number, _cp: number, off: number, del: number, ins: string,
    ) => {
      replaceSlice(off, del, ins);
      return { ok: true, paginationDeferred: true, cellFlowChanged: false, affectedPageIndex: 0 };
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
    _pendingEarlyCompositionEnd: false,
    _earlyCommittedComposition: null,
    _isIOS: false,
    textarea: { value: '', focus() {} },
    caret: { hideComposition() {} },
    wasm,
    history,
    cursor: {
      hasSelection: () => false,
      isInHeaderFooter: () => false,
      isInFootnote: () => false,
      getPosition: () => ({ ...pos }),
      getRect: () => ({ pageIndex: 0 }),
      moveTo(next: DocumentPosition) { pos = { ...next }; },
    },
    canInsertTextInFormMode: () => true,
    canDeleteTextInFormMode: () => true,
    canDeleteSelectionInFormMode: () => true,
    getPendingCharShape: () => undefined,
    applyPendingCharShapeToRange: () => false,
    resetRawTextMutationEffects() {},
    consumeRawTextMutationBeforeCursor: () => false,
    prepareTextMutationBeforeCursor() {},
    afterEdit() { afterEditCount += 1; },
    afterTextInputEdit() { afterEditCount += 1; },
    updateCaret() {},
    getTextAt(p: DocumentPosition, count: number) {
      return mods.text.getTextAt.call(ih, p, count);
    },
    replaceTextAtRaw(p: DocumentPosition, del: number, text: string) {
      return mods.text.replaceTextAtRaw.call(ih, p, del, text);
    },
    insertTextAtRaw(p: DocumentPosition, text: string) {
      return mods.text.insertTextAtRaw.call(ih, p, text);
    },
    executeOperation(op: any) {
      if (op.kind === 'record') {
        history.recordWithoutExecute(op.command, wasm);
      } else if (op.kind === 'command') {
        const nextPos = history.execute(op.command, wasm);
        pos = { ...nextPos };
        afterEditCount += 1;
      }
    },
  };

  return {
    ih,
    history,
    wasm,
    getText: () => docText,
    getPos: () => ({ ...pos }),
    getAfterEditCount: () => afterEditCount,
    undo() {
      const next = history.undo(wasm);
      if (next) pos = { ...next };
    },
    redo() {
      const next = history.redo(wasm);
      if (next) pos = { ...next };
    },
  };
}

test('[#10395] 특수 빈칸 삽입 직후 native compositionend.data에만 도착한 완성 음절을 본문·셀·병합 이력에서 보존하고 유령 input을 차단한다', async () => {
  await withStudioModules((mods) => {
    for (const mode of ['body', 'cell'] as const) {
      // 1) 단독 조합 미리보기 'ㅏ' → Ctrl+Space('\u001F') → compositionend('하') → ghost input('하')
      const env = makeMockTextEnv(mods, mode, '앞뒤', 1);
      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      assert.equal(env.getText(), '앞ㅏ뒤');

      const inserted = mods.text.insertCommittedText.call(env.ih, '\u001F');
      assert.equal(inserted, true);
      assert.equal(env.getText(), '앞ㅏ\u2007뒤');

      // native compositionend에 완성 음절 '하' 도착 + 유령 input('하')
      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      assert.equal(env.getText(), '앞하\u2007뒤', `${mode}: 완성 음절 승격`);

      env.ih.textarea.value = '하';
      const ghostApplied = mods.text.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(ghostApplied, false);
      assert.equal(env.getText(), '앞하\u2007뒤', `${mode}: 유령 input 차단`);

      // Undo/Redo 정합성 (특수 빈칸 → 완성 음절 순)
      env.undo();
      assert.equal(env.getText(), '앞하뒤');
      env.undo();
      assert.equal(env.getText(), '앞뒤');
      env.redo();
      assert.equal(env.getText(), '앞하뒤');
      env.redo();
      assert.equal(env.getText(), '앞하\u2007뒤');

      // 2) 직전 일반 입력('가')과 300ms 이내 병합된 InsertTextCommand에서도 끝 글자 승격이 Undo/Redo와 일치해야 한다
      const mergedEnv = makeMockTextEnv(mods, mode, '', 0);
      mergedEnv.ih.textarea.value = '가';
      mods.text.onInput.call(mergedEnv.ih, { inputType: 'insertText', isComposing: false, data: '가' } as InputEvent);
      mods.text.onCompositionStart.call(mergedEnv.ih);
      mergedEnv.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(mergedEnv.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(mergedEnv.ih, '\u001F');
      mods.text.onCompositionEnd.call(mergedEnv.ih, { data: '하' } as CompositionEvent);
      assert.equal(mergedEnv.getText(), '가하\u2007');
      mergedEnv.undo();
      assert.equal(mergedEnv.getText(), '가하');
      mergedEnv.undo();
      assert.equal(mergedEnv.getText(), '');
      mergedEnv.redo();
      assert.equal(mergedEnv.getText(), '가하');
      mergedEnv.redo();
      assert.equal(mergedEnv.getText(), '가하\u2007');
    }
  });
});

test('고정폭·묶음 빈칸 커맨드는 insertPlainText 경로와 별도로 document-changed를 중복·오발행하지 않는다', async () => {
  await withStudioModules(({ insert }) => {
    for (const cmdId of ['insert:fixed-width-space', 'insert:non-breaking-space']) {
      const cmd = insert.insertCommands.find((c) => c.id === cmdId);
      assert.ok(cmd, `${cmdId} must exist`);

      const emitted: string[] = [];
      let focused = 0;
      const inserted: string[] = [];
      // 성공 시에도 커맨드 자체가 추가 emit을 하지 않는다(afterEdit이 단일 emit 책임)
      cmd.execute({
        getInputHandler: () => ({
          insertPlainText(text: string) {
            inserted.push(text);
            return true;
          },
          focus() { focused += 1; },
        }),
        eventBus: { emit(ev: string) { emitted.push(ev); } },
      } as any);
      assert.deepEqual(emitted, [], `${cmdId}: 성공 시 중복 document-changed 금지`);
      assert.equal(focused, 1);
      assert.deepEqual(inserted, [cmdId === 'insert:fixed-width-space' ? '\u001F' : '\u001E']);

      // 삽입 실패(false 반환) 시에도 문서를 더럽힘 표시하지 않는다
      cmd.execute({
        getInputHandler: () => ({
          insertPlainText: () => false,
          focus() {},
        }),
        eventBus: { emit(ev: string) { emitted.push(ev); } },
      } as any);
      assert.deepEqual(emitted, [], `${cmdId}: 실패 시 허위 document-changed 금지`);
    }
  });
});

test('[B3 · N1 · N3] 특수 빈칸 조기 확정 후 문맥 전환(미주)·Undo 오염 차단, 수정 모드 조각 갱신(#7489), 예약 서식(#4162/#8146) 보존', async () => {
  await withStudioModules((mods) => {
    // 1) B3 — Alt+Space 직후 Ctrl+M,E로 미주 진입 + 지연 compositionend('하') 시 미주 자동 번호(오프셋 0) 파괴 및 유령 입력 차단
    {
      const env = makeMockTextEnv(mods, 'body', 'B', 0);
      let inEndnote = false;
      const fnCalls: string[] = [];
      env.ih.cursor.isInFootnote = () => inEndnote;
      env.wasm.deleteTextInFootnote = (...args: unknown[]) => { fnCalls.push(`del:${JSON.stringify(args)}`); };
      env.wasm.insertTextInFootnote = (...args: unknown[]) => {
        fnCalls.push(`ins:${JSON.stringify(args)}`);
        return { charOffset: 3 };
      };

      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');
      assert.equal(env.getText(), 'ㅏ\u2007B');

      // 미주 진입(별도 스냅샷 명령 적재 + 주석 편집 모드 전환)
      const noteSnap = new mods.command.SnapshotCommand('insertEndnote', env.getPos(), env.getPos(), () => env.getPos());
      env.wasm.saveSnapshot = () => 1;
      env.wasm.restoreSnapshot = () => {};
      env.wasm.discardSnapshot = () => {};
      env.history.execute(noteSnap, env.wasm);
      if (env.ih._earlyCommittedComposition) env.ih._earlyCommittedComposition.allowUpgrade = false;
      inEndnote = true;

      // 지연 compositionend('하') + 유령 input('하') → 미주 오프셋 0 삭제/삽입 모두 0건
      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      const ghost = mods.text.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(ghost, false);
      assert.deepEqual(fnCalls, [], '지연 확정이 미주 자동 번호를 삭제하거나 미주에 텍스트를 넣으면 안 된다');
      assert.equal(env.getText(), 'ㅏ\u2007B');
    }

    // 2) B3 — 기존 'ㅏB' 앞에 조합 'ㅏ'+반띄움 삽입 → 2회 Undo 후 지연 compositionend('하')가 원문 'ㅏB'를 '하B'로 변조하지 않음
    {
      const env = makeMockTextEnv(mods, 'body', 'ㅏB', 0);
      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');
      assert.equal(env.getText(), 'ㅏ\u2007ㅏB');

      env.undo();
      env.undo();
      assert.equal(env.getText(), 'ㅏB');
      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      mods.text.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent);
      assert.equal(env.getText(), 'ㅏB', '이미 되돌린 조합의 지연 완료가 원문 ㅏB를 변조하면 안 된다');
    }

    // 3) N1 — 수정(덮어쓰기) 모드에서 'ABC' → 조합 'ㅏ' → 반띄움/묶음빈칸 → compositionend('하') → 첫 Undo/Redo 모두 '하' 유지
    for (const mode of ['body', 'cell'] as const) {
      for (const [ctrl, norm] of [['\u001F', '\u2007'], ['\u001E', '\u00A0']] as const) {
        const env = makeMockTextEnv(mods, mode, 'ABC', 0);
        env.ih.insertMode = false;
        let nextFragId = 1;
        const fragments = new Map<number, string>();
        env.wasm.getFieldInfoAt = () => ({ inField: false });
        env.wasm.textToLogicalOffset = (_s: number, _p: number, off: number) => off;
        env.wasm.captureDeleteRange = () => {
          const id = nextFragId++;
          fragments.set(id, env.getText());
          return id;
        };
        env.wasm.restoreDeleteFragment = (id: number) => {
          const saved = fragments.get(id);
          assert.ok(saved !== undefined, `fragment ${id} must exist`);
          fragments.delete(id); // Rust delete_fragment.rs 소비 시맨틱 동일 적용
          if (mode === 'body') {
            env.wasm.replaceBodyTextLocal(0, 0, 0, [...env.getText()].length, saved);
          } else {
            env.wasm.replaceTextInCellDeferredPagination(0, 0, 0, 0, 0, 0, [...env.getText()].length, saved);
          }
        };
        env.wasm.discardDeleteFragment = (id: number) => { fragments.delete(id); };

        mods.text.onCompositionStart.call(env.ih);
        env.ih.textarea.value = 'ㅏ';
        mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
        assert.equal(env.getText(), 'ㅏBC');

        mods.text.insertCommittedText.call(env.ih, ctrl);
        assert.equal(env.getText(), `ㅏ${norm}C`);

        mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
        assert.equal(env.getText(), `하${norm}C`, `${mode}: 수정 모드 지연 승격`);

        env.undo();
        assert.equal(env.getText(), '하BC', `${mode}: 첫 Undo 시 미완성 'ㅏBC'가 아니라 '하BC' 복원`);
        env.redo();
        assert.equal(env.getText(), `하${norm}C`, `${mode}: 즉시 Redo 시 '하${norm}C' 복원`);
        env.undo();
        env.undo();
        assert.equal(env.getText(), 'ABC', `${mode}: 두 번 Undo 시 원문 'ABC' 복원`);
      }
    }

    // 4) N3 — 예약 글자 모양(굵게 + 7개 언어 글꼴 슬롯 #4162/#8140/#8146)이 지연 승격 '하'에도 재적용된다
    {
      const env = makeMockTextEnv(mods, 'body', 'AB', 1);
      const pending = { bold: true, fontSlotIds: [3, 3, 3, 3, 3, 3, 3] };
      const appliedFormats: Array<{ from: number; to: number; props: any }> = [];
      env.ih.getPendingCharShape = () => pending;
      env.ih.applyPendingCharShapeToRange = (anchor: any, count: number) => {
        appliedFormats.push({ from: anchor.charOffset, to: anchor.charOffset + count, props: { ...pending } });
        return true;
      };
      env.wasm.applyCharFormat = (_s: number, _p: number, from: number, to: number, propsJson: string) => {
        appliedFormats.push({ from, to, props: JSON.parse(propsJson) });
      };

      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');
      const countBeforeUpgrade = appliedFormats.length;
      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);

      assert.equal(env.getText(), 'A하\u2007B');
      assert.ok(appliedFormats.length > countBeforeUpgrade, '지연 승격 시 예약 글자 서식이 재적용돼야 한다');
      const last = appliedFormats[appliedFormats.length - 1];
      assert.equal(last.from, 1);
      assert.equal(last.to, 2);
      assert.equal(last.props.bold, true);
      assert.deepEqual(last.props.fontSlotIds, [3, 3, 3, 3, 3, 3, 3]);
    }

    // 5) B2 확장 — 연속 특수 빈칸(FW→NB) 사이에서도 1회 유령 input 억제가 유지되고,
    //    이미 정상 종료된 조합 뒤에는 다음 입력이 오차단되지 않는다.
    {
      // ㅏ → FW → NB → compositionend('하') + ghost('하') → ㅏ[FW][NB]B
      const env1 = makeMockTextEnv(mods, 'body', 'B', 0);
      mods.text.onCompositionStart.call(env1.ih);
      env1.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env1.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env1.ih, '\u001F');
      mods.text.insertCommittedText.call(env1.ih, '\u001E');
      mods.text.onCompositionEnd.call(env1.ih, { data: '하' } as CompositionEvent);
      env1.ih.textarea.value = '하';
      assert.equal(
        mods.text.onInput.call(env1.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent),
        false,
        '연속 FW→NB 뒤 지연 완성 유령 하 차단',
      );
      assert.equal(env1.getText(), 'ㅏ\u2007\u00A0B');

      // 한 → FW → NB → compositionend('한') + ghost('한') → 한[FW][NB]B
      const env2 = makeMockTextEnv(mods, 'body', 'B', 0);
      mods.text.onCompositionStart.call(env2.ih);
      env2.ih.textarea.value = '한';
      mods.text.onInput.call(env2.ih, { inputType: 'insertCompositionText', isComposing: true, data: '한' } as InputEvent);
      mods.text.insertCommittedText.call(env2.ih, '\u001F');
      mods.text.insertCommittedText.call(env2.ih, '\u001E');
      mods.text.onCompositionEnd.call(env2.ih, { data: '한' } as CompositionEvent);
      env2.ih.textarea.value = '한';
      assert.equal(
        mods.text.onInput.call(env2.ih, { inputType: 'insertFromComposition', isComposing: false, data: '한' } as InputEvent),
        false,
        '연속 FW→NB 뒤 동일 완성 유령 한 차단',
      );
      assert.equal(env2.getText(), '한\u2007\u00A0B');

      // 정상 종료 대조군: 한 → 정상 compositionend('한') → FW → 새 입력 '한' → 한[FW]한B
      const env3 = makeMockTextEnv(mods, 'body', 'B', 0);
      mods.text.onCompositionStart.call(env3.ih);
      env3.ih.textarea.value = '한';
      mods.text.onInput.call(env3.ih, { inputType: 'insertCompositionText', isComposing: true, data: '한' } as InputEvent);
      mods.text.onCompositionEnd.call(env3.ih, { data: '한' } as CompositionEvent);
      mods.text.insertCommittedText.call(env3.ih, '\u001F');
      env3.ih.textarea.value = '한';
      assert.equal(
        mods.text.onInput.call(env3.ih, { inputType: 'insertText', isComposing: false, data: '한' } as InputEvent),
        true,
        '정상 종료된 이전 조합은 FW 뒤 새 입력을 오차단하면 안 된다',
      );
      assert.equal(env3.getText(), '한\u2007한B');
    }

    // 6) N7 — 수정 모드 fragment 재실행 시 실제 deferred pagination effect가 손실되지 않고 전파된다
    {
      const env = makeMockTextEnv(mods, 'cell', 'ABC', 0);
      env.ih.insertMode = false;
      let nextFragId = 1;
      const fragments = new Map<number, string>();
      const preparedEffects: any[] = [];
      const afterEditFlushFlags: boolean[] = [];
      env.wasm.getFieldInfoAt = () => ({ inField: false });
      env.wasm.textToLogicalOffset = (_s: number, _p: number, off: number) => off;
      env.wasm.captureDeleteRange = () => {
        const id = nextFragId++;
        fragments.set(id, env.getText());
        return id;
      };
      env.wasm.restoreDeleteFragment = (id: number) => {
        const saved = fragments.get(id);
        assert.ok(saved !== undefined);
        fragments.delete(id);
        env.wasm.replaceTextInCellDeferredPagination(0, 0, 0, 0, 0, 0, [...env.getText()].length, saved);
      };
      env.wasm.discardDeleteFragment = (id: number) => { fragments.delete(id); };
      const origReplaceCell = env.wasm.replaceTextInCellDeferredPagination;
      env.wasm.replaceTextInCellDeferredPagination = (...args: any[]) => {
        const res = origReplaceCell(...args);
        return { ...res, paginationDeferred: true, cellFlowChanged: true };
      };
      env.ih.prepareTextMutationBeforeCursor = (eff: any) => {
        preparedEffects.push(eff);
        return Boolean(eff.documentPaginationPending && eff.flowChanged);
      };
      env.ih.afterEdit = (flushDeferred = true) => {
        afterEditFlushFlags.push(flushDeferred);
      };

      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');
      preparedEffects.length = 0;
      afterEditFlushFlags.length = 0;

      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      assert.equal(env.getText(), '하\u2007C');
      assert.equal(preparedEffects.length, 1);
      assert.equal(preparedEffects[0].documentPaginationPending, true, 'replay의 paginationDeferred=true 보존');
      assert.equal(preparedEffects[0].flowChanged, true, 'replay의 cellFlowChanged=true 보존');
      assert.equal(preparedEffects[0].paginationCompleted, false, '지연 조판 중 paginationCompleted=false 유지');
      assert.deepEqual(afterEditFlushFlags, [false], 'boundaryHandled=true 시 afterEdit(false)로 지연 작업 유지');
    }

    // 7) N8 — 수정 모드 fragment refresh 중 예외가 발생해도 원본 공간·Undo 조각이 소실되지 않는다
    {
      const env = makeMockTextEnv(mods, 'body', 'ABC', 0);
      env.ih.insertMode = false;
      let nextFragId = 1;
      const fragments = new Map<number, string>();
      env.wasm.getFieldInfoAt = () => ({ inField: false });
      env.wasm.textToLogicalOffset = (_s: number, _p: number, off: number) => off;
      env.wasm.captureDeleteRange = () => {
        const id = nextFragId++;
        fragments.set(id, env.getText());
        return id;
      };
      const origReplaceBody = env.wasm.replaceBodyTextLocal;
      env.wasm.restoreDeleteFragment = (id: number) => {
        const saved = fragments.get(id);
        if (saved === undefined) throw new Error(`삭제 조각 ${id} 없음`);
        fragments.delete(id);
        origReplaceBody(0, 0, 0, [...env.getText()].length, saved);
      };
      env.wasm.discardDeleteFragment = (id: number) => { fragments.delete(id); };

      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');
      assert.equal(env.getText(), 'ㅏ\u2007C');

      // 지연 승격 시 첫 replaceBodyTextLocal 호출에 예외 주입
      let injected = false;
      env.wasm.replaceBodyTextLocal = (...args: any[]) => {
        if (!injected) {
          injected = true;
          throw new Error('injected upgrade failure');
        }
        return origReplaceBody(...args);
      };
      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      assert.equal(env.getText(), 'ㅏ\u2007C', '실패 롤백 후 라이브 문서의 특수 빈칸이 유지돼야 한다');
      env.undo();
      assert.equal(env.getText(), 'ㅏBC', '롤백 후 첫 Undo가 삭제 조각 오류 없이 ㅏBC를 복원해야 한다');
      env.undo();
      assert.equal(env.getText(), 'ABC', '두 번째 Undo가 원문 ABC를 복원해야 한다');
    }

    // 8) N10 — 조기 확정(FW)과 native compositionend('하') 사이에 insertCompositionText('ㅏ') 미리보기가
    //    재전달돼도 대기 중인 compositionend 승격·유령 input 가드가 유지된다
    {
      const env = makeMockTextEnv(mods, 'body', 'B', 0);
      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');
      assert.equal(env.getText(), 'ㅏ\u2007B');
      // 중간 미리보기 재전달
      env.ih.textarea.value = 'ㅏ';
      assert.equal(
        mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent),
        false,
        '중간 미리보기 재전달 소비',
      );
      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.ih.textarea.value = '하';
      assert.equal(
        mods.text.onInput.call(env.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' } as InputEvent),
        false,
        '최종 유령 하 차단',
      );
      assert.equal(env.getText(), '하\u2007B', '중간 미리보기 재전달 뒤에도 하[FW]B로 정상 승격');
    }

    // 9) N11 — refreshFragmentForPriorUpgrade의 1차/2차 captureDeleteRange 실패 모두 예외를 전파하지 않고
    //    소비된 조각 오류 없이 Undo(ㅏBC → ABC)를 보존한다 (본문·셀 공통)
    for (const mode of ['body', 'cell'] as const) {
      for (const failOnCall of [1, 2] as const) {
        const env = makeMockTextEnv(mods, mode, 'ABC', 0);
        env.ih.insertMode = false;
        let nextFragId = 1;
        let nextSnapId = 1;
        const fragments = new Map<number, string>();
        const snaps = new Map<number, string>();
        env.wasm.getFieldInfoAt = () => ({ inField: false });
        env.wasm.textToLogicalOffset = (_s: number, _p: number, off: number) => off;
        const baseCapture = () => {
          const id = nextFragId++;
          fragments.set(id, env.getText());
          return id;
        };
        env.wasm.captureDeleteRange = baseCapture;
        env.wasm.saveSnapshot = () => {
          const id = nextSnapId++;
          snaps.set(id, env.getText());
          return id;
        };
        env.wasm.restoreSnapshot = (id: number) => {
          const saved = snaps.get(id);
          assert.ok(saved !== undefined, `snapshot ${id} must exist`);
          if (mode === 'body') {
            env.wasm.replaceBodyTextLocal(0, 0, 0, [...env.getText()].length, saved);
          } else {
            env.wasm.replaceTextInCellDeferredPagination(0, 0, 0, 0, 0, 0, [...env.getText()].length, saved);
          }
        };
        env.wasm.discardSnapshot = (id: number) => { snaps.delete(id); };
        env.wasm.restoreDeleteFragment = (id: number) => {
          const saved = fragments.get(id);
          if (saved === undefined) throw new Error(`삭제 조각 ${id} 없음`);
          fragments.delete(id);
          if (mode === 'body') {
            env.wasm.replaceBodyTextLocal(0, 0, 0, [...env.getText()].length, saved);
          } else {
            env.wasm.replaceTextInCellDeferredPagination(0, 0, 0, 0, 0, 0, [...env.getText()].length, saved);
          }
        };
        env.wasm.discardDeleteFragment = (id: number) => { fragments.delete(id); };

        mods.text.onCompositionStart.call(env.ih);
        env.ih.textarea.value = 'ㅏ';
        mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
        mods.text.insertCommittedText.call(env.ih, '\u001F');
        assert.equal(env.getText(), 'ㅏ\u2007C');

        let refreshCaptureCall = 0;
        env.wasm.captureDeleteRange = () => {
          refreshCaptureCall += 1;
          if (refreshCaptureCall === failOnCall) {
            throw new Error(`injected capture failure #${failOnCall}`);
          }
          return baseCapture();
        };
        mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
        env.wasm.captureDeleteRange = baseCapture;

        assert.equal(env.getText(), 'ㅏ\u2007C', `${mode} fail#${failOnCall}: 라이브 ㅏ[FW]C 유지`);
        env.undo();
        assert.equal(env.getText(), 'ㅏBC', `${mode} fail#${failOnCall}: Undo가 삭제 조각 오류 없이 ㅏBC 복원`);
        env.undo();
        assert.equal(env.getText(), 'ABC', `${mode} fail#${failOnCall}: 두 번째 Undo가 원문 ABC 복원`);
      }
    }

    // 10) N13 — 조기 확정 + 미리보기 재전달 뒤 compositionend 없이 독립적인 일반 문자 키(KeyA)를 치면
    //     동일 문자 'a'도 누락되지 않고 정상 입력·이력 기록되며 지연 가드가 해제된다
    {
      const env = makeMockTextEnv(mods, 'body', 'B', 0);
      env.ih.cursor.isInCellSelectionMode = () => false;
      env.ih.cursor.isInPictureObjectSelection = () => false;
      env.ih.cursor.isInTableObjectSelection = () => false;
      env.ih.cursor.isInBlockSelectionMode = () => false;
      env.ih.cursor.isInCell = () => false;
      env.ih.cursor.isInTextBox = () => false;
      env.ih.cursor.nestingDepth = () => 0;
      env.ih.flushDeferredPaginationIfNeeded = () => false;
      env.ih.cancelDeferredPaginationForOwnedMutation = () => {};

      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'a';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'a' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');
      assert.equal(env.getText(), 'a\u2007B');

      // 미리보기 재전달
      env.ih.textarea.value = 'a';
      assert.equal(
        mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'a' } as InputEvent),
        false,
      );
      assert.equal(env.ih._pendingEarlyCompositionEnd, true);

      // compositionend 없이 독립적인 일반 KeyA 입력 시작
      mods.keyboard.onKeyDown.call(env.ih, {
        key: 'a', code: 'KeyA', isComposing: false, keyCode: 65,
        ctrlKey: false, metaKey: false, altKey: false, shiftKey: false,
        preventDefault() {},
      } as KeyboardEvent);
      assert.equal(env.ih._pendingEarlyCompositionEnd, false, '일반 문자 keydown에서 지연 가드 해제');
      env.ih.textarea.value = 'a';
      assert.equal(
        mods.text.onInput.call(env.ih, { inputType: 'insertText', isComposing: false, data: 'a' } as InputEvent),
        true,
        '동일 문자 일반 입력이 누락되면 안 된다',
      );
      assert.equal(env.getText(), 'a\u2007aB');
      env.undo();
      assert.equal(env.getText(), 'a\u2007B', '새 일반 입력이 독립 Undo 이력을 가져야 한다');
    }

    // 11) N14 — fallbackSnapshotId가 CommandHistory 스냅샷 예산에 반영되어 WASM 상한을 넘지 않는다
    {
      const env = makeMockTextEnv(mods, 'body', 'ABCDEFG', 0);
      const maxSnaps = 5;
      let nextSnapId = 1;
      let nextFragId = 1;
      const snaps = new Map<number, string>();
      const fragments = new Map<number, string>();
      env.wasm.snapshotCapacity = () => maxSnaps;
      env.wasm.saveSnapshot = () => {
        const id = nextSnapId++;
        snaps.set(id, env.getText());
        assert.ok(snaps.size <= maxSnaps, `WASM 스냅샷 상한(${maxSnaps}) 초과 금지: actual=${snaps.size}`);
        return id;
      };
      env.wasm.restoreSnapshot = (id: number) => {
        const saved = snaps.get(id);
        assert.ok(saved !== undefined, `스냅샷 ${id} 없음`);
        env.wasm.replaceBodyTextLocal(0, 0, 0, [...env.getText()].length, saved);
      };
      env.wasm.discardSnapshot = (id: number) => { snaps.delete(id); };
      env.wasm.getFieldInfoAt = () => ({ inField: false });
      env.wasm.textToLogicalOffset = (_s: number, _p: number, off: number) => off;
      const baseCapture = () => {
        const id = nextFragId++;
        fragments.set(id, env.getText());
        return id;
      };
      env.wasm.captureDeleteRange = baseCapture;
      env.wasm.restoreDeleteFragment = (id: number) => {
        const saved = fragments.get(id);
        assert.ok(saved !== undefined, `삭제 조각 ${id} 없음`);
        fragments.delete(id);
        env.wasm.replaceBodyTextLocal(0, 0, 0, [...env.getText()].length, saved);
      };
      env.wasm.discardDeleteFragment = (id: number) => { fragments.delete(id); };

      // 예산 한도(5-2=3)까지 스냅샷 3건 채움
      for (let i = 0; i < 3; i += 1) {
        const snapCmd = new mods.command.SnapshotCommand('pageHide', bodyPos(0), bodyPos(0), () => bodyPos(0));
        env.history.execute(snapCmd, env.wasm);
      }
      assert.equal(snaps.size, 3);

      // 수정 모드 2차 캡처 실패로 fallbackSnapshotId 확보 → reconcileSnapshotBudget으로 예산(<=3) 유지
      env.ih.insertMode = false;
      mods.text.onCompositionStart.call(env.ih);
      env.ih.textarea.value = 'ㅏ';
      mods.text.onInput.call(env.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' } as InputEvent);
      mods.text.insertCommittedText.call(env.ih, '\u001F');

      let calls = 0;
      env.wasm.captureDeleteRange = () => {
        calls += 1;
        if (calls === 2) throw new Error('injected 2nd capture failure');
        return baseCapture();
      };
      mods.text.onCompositionEnd.call(env.ih, { data: '하' } as CompositionEvent);
      env.wasm.captureDeleteRange = baseCapture;

      assert.ok(snaps.size <= 3, `복구 스냅샷 확보 후 예산(<=3) 재강제: actual=${snaps.size}`);
      // 남은 모든 Undo가 스냅샷 누락 오류 없이 완료돼야 한다
      while (env.history.canUndo()) {
        env.undo();
      }
    }
  });
});

test('N7 실제 WASM: 수정 모드 표 셀 지연 승격 뒤 불필요한 2쪽이 남지 않고 후속 본문 Y가 일치한다', async (t) => {
  const wasmPath = join(rootDir, '../pkg/rhwp_bg.wasm');
  const jsPath = join(rootDir, '../pkg/rhwp.js');
  if (!existsSync(wasmPath) || !existsSync(jsPath)) {
    t.skip('fresh WASM 필요');
    return;
  }

  const pkg = await import(pathToFileURL(jsPath).href);
  pkg.initSync({ module: readFileSync(wasmPath) });

  const vite = await createServer({
    root: rootDir,
    appType: 'custom',
    logLevel: 'silent',
    resolve: { alias: { '@wasm/rhwp.js': jsPath } },
    server: { middlewareMode: true },
  });
  try {
    const [bridgeMod, textMod, historyMod, cmdMod] = await Promise.all([
      vite.ssrLoadModule('/src/core/wasm-bridge.ts'),
      vite.ssrLoadModule('/src/engine/input-handler-text.ts'),
      vite.ssrLoadModule('/src/engine/history.ts'),
      vite.ssrLoadModule('/src/engine/command.ts'),
    ]);

    const setupScenario = (followingParas: number, reuseTrailing = false) => {
      const wasm = new (bridgeMod as any).WasmBridge();
      wasm.doc = pkg.HwpDocument.createEmpty();
      wasm.doc.createBlankDocument();
      const tbl = JSON.parse(wasm.doc.createTable(0, 0, 0, 2, 2));
      const parentParaIndex = tbl.paraIdx as number;
      const controlIndex = tbl.controlIdx as number;
      wasm.insertTextInCell(0, parentParaIndex, controlIndex, 0, 0, 0, 'AB' + '나'.repeat(19));
      wasm.insertTextInCell(0, parentParaIndex, controlIndex, 2, 0, 0, 'NEXT');
      for (let i = 1; i <= followingParas; i += 1) {
        const paraIdx = parentParaIndex + i;
        if (!(reuseTrailing && i === 1)) {
          wasm.doc.insertParagraph(0, paraIdx);
        }
        wasm.insertText(0, paraIdx, 0, `L${i}`);
      }
      wasm.flushDeferredPagination();
      const history = new (historyMod as any).CommandHistory();
      let pos: DocumentPosition = {
        sectionIndex: 0,
        paragraphIndex: 0,
        parentParaIndex,
        controlIndex,
        cellIndex: 0,
        cellParaIndex: 0,
        charOffset: 0,
      };
      let deferredPaginationPending = false;
      const rawEffects = new (cmdMod as any).TextMutationEffectAccumulator();
      const ih: any = {
        active: true,
        insertMode: false,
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
        rawTextMutationEffects: rawEffects,
        textarea: { value: '', focus() {} },
        caret: { hideComposition() {} },
        wasm,
        history,
        cursor: {
          hasSelection: () => false,
          isInHeaderFooter: () => false,
          isInFootnote: () => false,
          getPosition: () => ({ ...pos }),
          getRect: () => ({ pageIndex: 0 }),
          moveTo(next: DocumentPosition) { pos = { ...next }; },
        },
        canInsertTextInFormMode: () => true,
        canDeleteTextInFormMode: () => true,
        canDeleteSelectionInFormMode: () => true,
        getPendingCharShape: () => undefined,
        applyPendingCharShapeToRange: () => false,
        resetRawTextMutationEffects() { rawEffects.clear(); },
        prepareTextMutationBeforeCursor(effects: any) {
          if (effects.paginationCompleted) deferredPaginationPending = false;
          if (effects.flowChanged && effects.paginationCompleted) return true;
          if (!effects.documentPaginationPending) return false;
          deferredPaginationPending = true;
          return Boolean(effects.flowChanged);
        },
        consumeRawTextMutationBeforeCursor() {
          return ih.prepareTextMutationBeforeCursor(rawEffects.consume());
        },
        flushDeferredPaginationIfNeeded() {
          if (!deferredPaginationPending) return false;
          wasm.flushDeferredPagination();
          deferredPaginationPending = false;
          return true;
        },
        afterEdit(flushDeferred = true) {
          if (flushDeferred) ih.flushDeferredPaginationIfNeeded();
        },
        afterTextInputEdit(_b: any, _a: any, _o: any, boundaryHandled = false) {
          if (!boundaryHandled) ih.flushDeferredPaginationIfNeeded();
        },
        updateCaret() {},
        getTextAt(p: DocumentPosition, count: number) { return (textMod as any).getTextAt.call(ih, p, count); },
        replaceTextAtRaw(p: DocumentPosition, del: number, txt: string) {
          return (textMod as any).replaceTextAtRaw.call(ih, p, del, txt);
        },
        insertTextAtRaw(p: DocumentPosition, txt: string) {
          return (textMod as any).insertTextAtRaw.call(ih, p, txt);
        },
        captureEarlyCompositionFollowup<T>(fn: () => T): T {
          const early = ih._earlyCommittedComposition;
          if (!early || !early.allowUpgrade) return fn();
          const prev = ih._capturingEarlyFollowup;
          ih._capturingEarlyFollowup = true;
          try { return fn(); } finally { ih._capturingEarlyFollowup = prev; }
        },
        executeOperation(op: { kind: 'command' | 'record'; command: any }) {
          if (op.kind === 'record') {
            history.recordWithoutExecute(op.command, wasm);
            if (ih._earlyCommittedComposition) ih._earlyCommittedComposition.allowUpgrade = false;
            return;
          }
          const next = history.execute(op.command, wasm);
          const effects = history.consumeLastExecutionEffects();
          const boundaryHandled = ih.prepareTextMutationBeforeCursor(effects);
          pos = { ...next };
          const top = history.peekUndoTop();
          if (ih._capturingEarlyFollowup && ih._earlyCommittedComposition?.allowUpgrade
            && ih._earlyCommittedComposition.followupCommand === null
            && top && top !== ih._earlyCommittedComposition.command) {
            ih._earlyCommittedComposition.followupCommand = top;
          } else if (ih._earlyCommittedComposition) {
            ih._earlyCommittedComposition.allowUpgrade = false;
          }
          ih.afterEdit(!boundaryHandled);
        },
      };
      return { wasm, ih, isPending: () => deferredPaginationPending };
    };

    // 1) 38개 후속 문단: delayed 'ㅏ'→FW→'하' 후 flush 시 1쪽 복귀 및 L1 SVG Y좌표가 대조군('하' 직접 입력)과 일치
    const delayed = setupScenario(38);
    const control = setupScenario(38);
    try {
      assert.equal(delayed.wasm.pageCount, 1);
      (textMod as any).onCompositionStart.call(delayed.ih);
      delayed.ih.textarea.value = 'ㅏ';
      (textMod as any).onInput.call(delayed.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' });
      (textMod as any).insertCommittedText.call(delayed.ih, '\u001F');
      (textMod as any).onCompositionEnd.call(delayed.ih, { data: '하' });
      delayed.ih.textarea.value = '하';
      (textMod as any).onInput.call(delayed.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' });
      if (delayed.isPending()) {
        assert.equal(delayed.ih.flushDeferredPaginationIfNeeded(), true, '지연 페이지네이션이 유지되어 flush 가능해야 한다');
      }
      assert.equal(delayed.wasm.pageCount, 1, '불필요한 2쪽이 남으면 안 된다');

      (textMod as any).onCompositionStart.call(control.ih);
      control.ih.textarea.value = '하';
      (textMod as any).onInput.call(control.ih, { inputType: 'insertCompositionText', isComposing: true, data: '하' });
      (textMod as any).insertCommittedText.call(control.ih, '\u001F');
      (textMod as any).onCompositionEnd.call(control.ih, { data: '하' });
      control.ih.flushDeferredPaginationIfNeeded();
      assert.equal(control.wasm.pageCount, 1);

      const extractL1Y = (svg: string): number | null => {
        const m = svg.match(/<text\b[^>]*\sy="([0-9.]+)"[^>]*>L<\/text>/);
        return m ? Number(m[1]) : null;
      };
      const delayedSvg = delayed.wasm.doc.renderPageSvg(0);
      const controlSvg = control.wasm.doc.renderPageSvg(0);
      const delayedY = extractL1Y(delayedSvg);
      const controlY = extractL1Y(controlSvg);
      assert.ok(delayedY !== null && Number.isFinite(delayedY) && delayedY > 0, 'L1 SVG 숫자 y 좌표를 읽어야 한다');
      assert.equal(delayedY, controlY, '지연 승격 후 L1 SVG Y 좌표가 대조군과 일치해야 한다');
      assert.equal(delayedSvg, controlSvg, '지연 승격 후 1쪽 SVG 전체가 대조군과 일치해야 한다');
    } finally {
      delayed.wasm.doc.free();
      control.wasm.doc.free();
    }

    // 2) 39개 후속 문단(L1..L39): L39가 2쪽에 고립되지 않고 flush 후 1쪽에 머문다
    const boundary39 = setupScenario(39, true);
    try {
      assert.equal(boundary39.wasm.pageCount, 1);
      (textMod as any).onCompositionStart.call(boundary39.ih);
      boundary39.ih.textarea.value = 'ㅏ';
      (textMod as any).onInput.call(boundary39.ih, { inputType: 'insertCompositionText', isComposing: true, data: 'ㅏ' });
      (textMod as any).insertCommittedText.call(boundary39.ih, '\u001F');
      (textMod as any).onCompositionEnd.call(boundary39.ih, { data: '하' });
      boundary39.ih.textarea.value = '하';
      (textMod as any).onInput.call(boundary39.ih, { inputType: 'insertFromComposition', isComposing: false, data: '하' });
      if (boundary39.isPending()) {
        assert.equal(boundary39.ih.flushDeferredPaginationIfNeeded(), true);
      }
      assert.equal(boundary39.wasm.pageCount, 1, '39개 후속 문단에서도 L39가 2쪽으로 밀린 채 남지 않아야 한다');
    } finally {
      boundary39.wasm.doc.free();
    }
  } finally {
    await vite.close();
  }
});
