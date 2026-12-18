import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const srcRoot = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'src');
registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.startsWith('@/')) {
      return nextResolve(pathToFileURL(join(srcRoot, specifier.slice(2) + '.ts')).href, context);
    }
    if (/^\.{1,2}\//.test(specifier) && !/\.[a-z]+$/.test(specifier)) {
      return nextResolve(specifier + '.ts', context);
    }
    return nextResolve(specifier, context);
  },
});

const { onKeyDown } = await import(pathToFileURL(join(srcRoot, 'engine/input-handler-keyboard.ts')).href);
const { CursorState } = await import(pathToFileURL(join(srcRoot, 'engine/cursor.ts')).href);

const text = 'alpha beta';

function createHandler(isHeader) {
  const calls = { inserts: [], deletes: [], operations: [], replacements: [], afterEdit: 0 };
  const wasm = {
    getCursorRectInHeaderFooter: (_sec, _header, _apply, paraIdx, charOffset, previewPage) =>
      ({ pageIndex: previewPage, x: charOffset * 8, y: paraIdx * 20, height: 12 }),
    getHeaderFooterParaInfo: () =>
      JSON.stringify({ paraCount: 1, charCount: text.length + calls.inserts.length, text }),
    insertTextInHeaderFooter: (...args) => {
      calls.inserts.push(args);
      return JSON.stringify({ charOffset: args[4] + args[5].length });
    },
    deleteTextInHeaderFooter: (...args) => { calls.deletes.push(args); },
  };
  const cursor = new CursorState(wasm);
  cursor.enterHeaderFooterMode(isHeader, 1, 2, 3);
  cursor.setHfCursorPosition(0, 5);
  const handler = {
    active: true,
    cursor,
    wasm,
    flushDeferredPaginationIfNeeded() {},
    updateCaret() {},
    afterEdit() { calls.afterEdit++; },
    executeOperation(operation) { calls.operations.push(operation); },
    getNonEmptyHeaderFooterSelection() {
      const selection = cursor.getHeaderFooterSelectionOrdered();
      if (!selection) return null;
      return CursorState.compareHeaderFooterPositions(selection.start, selection.end) === 0 ? null : selection;
    },
    replaceHeaderFooterSelection(...args) { calls.replacements.push(args); return true; },
  };
  const pressTab = (modifiers = {}) => {
    let prevented = false;
    onKeyDown.call(handler, {
      key: 'Tab', code: 'Tab', keyCode: 9, isComposing: false,
      shiftKey: false, ctrlKey: false, metaKey: false, altKey: false,
      preventDefault() { prevented = true; },
      ...modifiers,
    });
    return prevented;
  };
  return { cursor, calls, wasm, pressTab };
}

for (const isHeader of [true, false]) {
  const label = isHeader ? '머리말' : '꼬리말';

  // Tab은 포커스를 넘기지 않고 커서 자리에 탭 문자를 넣는다. 실행 취소는 그 한 글자만 지운다.
  {
    const { cursor, calls, wasm, pressTab } = createHandler(isHeader);
    assert.equal(pressTab(), true, `${label}: 브라우저 기본 포커스 이동을 막는다`);
    assert.deepEqual(calls.inserts, [[1, isHeader, 2, 0, 5, '\t']], `${label}: 커서 자리에 탭을 넣는다`);
    assert.equal(cursor.hfCharOffset, 6, `${label}: 커서는 넣은 탭 뒤로 간다`);
    assert.equal(calls.afterEdit, 1);
    assert.equal(calls.operations.length, 1);
    const [operation] = calls.operations;
    assert.equal(operation.kind, 'record');
    assert.equal(operation.command.type, 'insertTextInHeaderFooter');
    operation.command.undo(wasm);
    assert.deepEqual(calls.deletes, [[1, isHeader, 2, 0, 5, 1]], `${label}: 실행 취소는 넣은 탭 한 글자만 지운다`);
  }

  // Shift+Tab은 포커스만 지키고 글자를 넣지 않는다.
  {
    const { cursor, calls, pressTab } = createHandler(isHeader);
    assert.equal(pressTab({ shiftKey: true }), true, `${label}: Shift+Tab도 포커스 이동을 막는다`);
    assert.deepEqual(calls.inserts, []);
    assert.deepEqual(calls.operations, []);
    assert.equal(cursor.hfCharOffset, 5);
  }

  // 선택이 있으면 일반 글자 입력처럼 선택을 탭으로 치환한다.
  {
    const { cursor, calls, pressTab } = createHandler(isHeader);
    cursor.setHfAnchor();
    cursor.setHfCursorPosition(0, 8);
    assert.equal(pressTab(), true);
    assert.deepEqual(calls.replacements, [['\t', { operationType: 'replaceSelectionInHeaderFooter' }]],
      `${label}: 선택을 탭으로 치환한다`);
    assert.deepEqual(calls.inserts, [], `${label}: 선택 치환은 범위 primitive 한 번으로 끝낸다`);
  }

  // Ctrl/Alt/Meta+Tab은 가로채지 않는다.
  {
    const { calls, pressTab } = createHandler(isHeader);
    for (const modifiers of [{ ctrlKey: true }, { altKey: true }, { metaKey: true }]) {
      assert.equal(pressTab(modifiers), false, `${label}: 수정자 조합은 브라우저·OS에 맡긴다`);
    }
    assert.deepEqual(calls.inserts, []);
    assert.deepEqual(calls.operations, []);
  }
}

console.log('HEADER_FOOTER_TAB_INSERT_OK');
