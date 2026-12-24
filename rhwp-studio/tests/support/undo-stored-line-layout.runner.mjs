// 글자 편집은 문단의 줄 배치를 새로 계산한다. 가짜 코어는 그 사실만 옮겨 담는다:
// 문단마다 배치가 'stored'(파일에 저장된 값)로 시작하고, 글자를 넣거나 지우면 'reflowed'가 된다.
// 실제 코어의 쪽수와 저장 바이트는 e2e/undo-typing-stored-layout.test.mjs 가 확인한다.
import { registerHooks } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, resolve } from 'node:path';
import assert from 'node:assert/strict';

const src = resolve(dirname(fileURLToPath(import.meta.url)), '../../src');
registerHooks({ resolve(specifier, context, next) {
  if (specifier.startsWith('@/')) return {
    url: pathToFileURL(resolve(src, specifier.slice(2) + '.ts')).href, shortCircuit: true,
  };
  if (specifier.startsWith('.') && !/\.[cm]?[jt]s$/.test(specifier)) return {
    url: new URL(specifier + '.ts', context.parentURL).href, shortCircuit: true,
  };
  return next(specifier, context);
} });
const { InsertTextCommand } = await import(pathToFileURL(resolve(src, 'engine/command.ts')));
const { CommandHistory } = await import(pathToFileURL(resolve(src, 'engine/history.ts')));
const text = await import(pathToFileURL(resolve(src, 'engine/input-handler-text.ts')));

function makeWasm() {
  const paras = [{ text: '첫 문단', layout: 'stored' }, { text: '둘째 문단', layout: 'stored' }];
  const cell = { text: '칸', layout: 'stored' };
  const fragments = new Map();
  let nextId = 1;
  const edit = (target, at, count, added) => {
    const chars = [...target.text];
    chars.splice(at, count, ...added);
    target.text = chars.join('');
    target.layout = 'reflowed';
  };
  const wasm = {
    paras, cell, fragments, captures: 0,
    snapshotCapacity: () => 100,
    getParagraphCount: () => paras.length,
    getControlTextPositions: (_s, p) => Array(paras[p].controls ?? 0).fill(0),
    getParagraphLength: (_s, p) => [...paras[p].text].length,
    getTextRange: (_s, p, at, count) => [...paras[p].text].slice(at, at + count).join(''),
    // 글자처럼 취급한 개체가 있는 문단은 논리 위치로 입력한다. 이 모형에서는 위치가 글자 위치와 같다.
    hasBodyInlineCaretSlots: (_s, p) => paras[p].inline === true,
    logicalToTextOffset: (_s, _p, at) => at,
    insertTextLogical: (_s, p, at, value) => edit(paras[p], at, 0, value),
    getFieldInfoAt: () => ({ inField: false }),
    insertText: (_s, p, at, value) => edit(paras[p], at, 0, value),
    deleteText: (_s, p, at, count) => edit(paras[p], at, count, ''),
    replaceBodyTextLocal: (_s, p, at, count, value) => {
      edit(paras[p], at, count, value);
      return { documentPaginationPending: false, flowChanged: false };
    },
    insertTextInCell: (_s, _pp, _c, _i, _p, at, value) => edit(cell, at, 0, value),
    deleteTextInCell: (_s, _pp, _c, _i, _p, at, count) => edit(cell, at, count, ''),
    applyCharFormat: () => { throw new Error('서식 거절'); },
    captureDeleteRange: (_s, p) => {
      wasm.captures++;
      fragments.set(nextId, { p, value: { ...paras[p] } });
      return nextId++;
    },
    restoreDeleteFragment: (id) => {
      const saved = fragments.get(id);
      assert.ok(saved, `조각 ${id} 없음`);
      fragments.delete(id);
      paras[saved.p] = saved.value; // 실제 코어처럼 문단을 통째로 바꾼다
    },
    discardDeleteFragment: (id) => { fragments.delete(id); },
  };
  return wasm;
}

const at = (paragraphIndex, charOffset) => ({ sectionIndex: 0, paragraphIndex, charOffset });
const type = (history, wasm, pos, value, time) =>
  history.execute(new InsertTextCommand(pos, value, time), wasm);

const failures = [];
function scenario(name, run) {
  try { run(); } catch (error) { failures.push(`${name}: ${error.message}`); }
}

scenario('한 글자를 넣고 되돌리기와 다시 실행을 거듭한다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  type(history, wasm, at(0, 0), '가', 0);
  for (let cycle = 0; cycle < 2; cycle++) {
    history.undo(wasm);
    assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored' });
    history.redo(wasm);
    assert.equal(wasm.paras[0].text, '가첫 문단');
  }
});

scenario('개체가 든 문단의 입력도 되돌린다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  wasm.paras[0].inline = true;
  type(history, wasm, at(0, 0), '가', 0);
  history.undo(wasm);
  assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored', inline: true });
});

scenario('이어서 친 글자는 한 번에 되돌리고 조각은 하나만 남긴다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  [...'가나다'].forEach((ch, i) => type(history, wasm, at(0, i), ch, i * 10));
  assert.equal(wasm.captures, 1);
  history.undo(wasm);
  assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored' });
  assert.equal(history.canUndo(), false);
  assert.equal(wasm.fragments.size, 0);
});

scenario('천천히 친 글자는 하나씩 되돌리고 조각은 하나만 남긴다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  [...'가나다'].forEach((ch, i) => type(history, wasm, at(0, i), ch, i * 1000));
  assert.equal(wasm.captures, 1);
  history.undo(wasm);
  assert.equal(wasm.paras[0].text, '가나첫 문단');
  history.undo(wasm);
  history.undo(wasm);
  assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored' });
});

scenario('문단을 옮겨 친 글자는 문단마다 되돌린다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  type(history, wasm, at(0, 0), '가', 0);
  type(history, wasm, at(1, 0), '나', 1000);
  history.undo(wasm);
  assert.deepEqual(wasm.paras[1], { text: '둘째 문단', layout: 'stored' });
  history.undo(wasm);
  assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored' });
});

scenario('이력을 비우면 조각도 버린다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  type(history, wasm, at(0, 0), '가', 0);
  type(history, wasm, at(1, 0), '나', 1000);
  assert.equal(wasm.fragments.size, 2);
  history.clear(wasm);
  assert.equal(wasm.fragments.size, 0);
});

scenario('조각을 남기지 못해도 입력과 되돌리기는 된다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  wasm.captureDeleteRange = () => { throw new Error('조각 거절'); };
  type(history, wasm, at(0, 0), '가', 0);
  assert.equal(wasm.paras[0].text, '가첫 문단');
  history.undo(wasm);
  assert.equal(wasm.paras[0].text, '첫 문단');
});

scenario('입력이 실패하면 조각을 남기지 않는다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  wasm.insertText = wasm.replaceBodyTextLocal = () => { throw new Error('입력 거절'); };
  assert.throws(() => type(history, wasm, at(0, 0), '가', 0), /입력 거절/);
  assert.equal(wasm.captures, 1);
  assert.equal(wasm.fragments.size, 0);
});

scenario('예약 서식 적용이 실패하면 조각을 남기지 않는다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  const command = new InsertTextCommand(at(0, 0), '가', 0, { bold: true });
  assert.throws(() => history.execute(command, wasm), /서식 거절/);
  assert.equal(wasm.captures, 1);
  assert.equal(wasm.fragments.size, 0);
});

// 머리말 더블 클릭 생성처럼 이력에 남지 않는 편집이 같은 문단에 끼면, 문단을 통째로 되돌리는 조각은
// 그 편집까지 지운다. 그때는 넣은 글자만 지운다.
for (const [name, edit, text] of [
  ['개체', wasm => { wasm.paras[0].controls = 1; }, '첫 문단'],
  ['글', wasm => { wasm.paras[0].text += '!'; }, '첫 문단!'],
]) {
  scenario(`이력에 없는 ${name} 편집은 입력을 되돌려도 남는다`, () => {
    const wasm = makeWasm(), history = new CommandHistory();
    type(history, wasm, at(0, 0), '가', 0);
    type(history, wasm, at(0, 1), '나', 10);
    edit(wasm);
    history.undo(wasm);
    assert.equal(wasm.paras[0].text, text);
    assert.equal(wasm.paras[0].controls, name === '개체' ? 1 : undefined);
    assert.equal(wasm.fragments.size, 0);
  });

  scenario(`이력에 없는 ${name} 편집은 조합을 되돌려도 남는다`, () => {
    const wasm = makeWasm(), h = makeHandler(wasm);
    h.compose('ㅎ', '하', '한');
    edit(wasm);
    h.history.undo(wasm);
    assert.equal(wasm.paras[0].text, text);
    assert.equal(wasm.paras[0].controls, name === '개체' ? 1 : undefined);
    assert.equal(wasm.fragments.size, 0);
  });
}

scenario('문단의 겉모습을 읽지 못해도 입력과 되돌리기는 이어진다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  wasm.getControlTextPositions = () => { throw new Error('조회 거절'); };
  type(history, wasm, at(0, 0), '가', 0);
  assert.equal(wasm.paras[0].text, '가첫 문단');
  history.undo(wasm);
  assert.equal(wasm.paras[0].text, '첫 문단');
  assert.equal(wasm.fragments.size, 0);
});

scenario('이력에 없는 편집으로 문단 수가 달라져도 넣은 글자는 되돌린다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  type(history, wasm, at(0, 0), '가', 0);
  wasm.paras.push({ text: '새 문단', layout: 'stored' });
  history.undo(wasm);
  assert.equal(wasm.paras[0].text, '첫 문단');
  assert.equal(wasm.fragments.size, 0);
});

scenario('표 셀 입력은 조각을 남기지 않는다', () => {
  const wasm = makeWasm(), history = new CommandHistory();
  const pos = { ...at(0, 0), parentParaIndex: 0, controlIndex: 0, cellIndex: 0, cellParaIndex: 0 };
  type(history, wasm, pos, '가\n', 0);
  assert.equal(wasm.captures, 0);
  history.undo(wasm);
  assert.equal(wasm.cell.text, '칸');
});

/** 조합 경로가 쓰는 InputHandler 의 필드·메서드만 채운다. */
function makeHandler(wasm) {
  let position = at(0, 0);
  const history = new CommandHistory();
  const h = {
    active: true, insertMode: true, wasm, history, textarea: { value: '' },
    isComposing: false, compositionAnchor: null, compositionLength: 0, compositionBodyLogical: false,
    _compositionCovered: '', _compositionFragment: null, _lastCompositionText: '', _lastComposedText: '',
    caret: { hideComposition() {} },
    cursor: {
      isInHeaderFooter: () => false, isInFootnote: () => false, hasSelection: () => false,
      getPosition: () => ({ ...position }), getRect: () => ({ pageIndex: 0 }),
      moveTo: (pos) => { position = { ...pos }; },
    },
    canInsertTextInFormMode: () => true, canDeleteTextInFormMode: () => true,
    resetRawTextMutationEffects() {}, consumeRawTextMutationBeforeCursor: () => false,
    prepareTextMutationBeforeCursor: () => false, flushDeferredPaginationIfNeeded() {},
    afterTextInputEdit() {}, afterEdit() {}, updateCaret() {},
    executeOperation: ({ command }) => history.recordWithoutExecute(command, wasm),
    compose(...updates) {
      text.onCompositionStart.call(h);
      for (const value of updates) {
        h.textarea.value = value;
        text.onInput.call(h);
      }
      text.onCompositionEnd.call(h);
    },
  };
  for (const name of ['getTextAt', 'replaceTextAtRaw', 'insertTextAtRaw']) {
    h[name] = (...args) => text[name].apply(h, args);
  }
  return h;
}

scenario('한글 조합을 되돌린다', () => {
  const wasm = makeWasm(), h = makeHandler(wasm);
  h.compose('ㅎ', '하', '한');
  h.compose('ㄱ', '그', '글');
  assert.equal(wasm.paras[0].text, '한글첫 문단');
  assert.equal(wasm.captures, 1);
  while (h.history.canUndo()) h.history.undo(wasm);
  assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored' });
  assert.equal(wasm.fragments.size, 0);
});

scenario('문단을 옮겨 조합한 글자는 문단마다 되돌린다', () => {
  const wasm = makeWasm(), h = makeHandler(wasm);
  h.compose('ㅎ', '하', '한');
  h.cursor.moveTo(at(1, 0));
  h.compose('ㄱ', '그', '글');
  h.history.undo(wasm);
  assert.deepEqual(wasm.paras[1], { text: '둘째 문단', layout: 'stored' });
  h.history.undo(wasm);
  assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored' });
});

scenario('한글 조합을 취소한다', () => {
  const wasm = makeWasm(), h = makeHandler(wasm);
  h.compose('ㅎ', '');
  assert.deepEqual(wasm.paras[0], { text: '첫 문단', layout: 'stored' });
  assert.equal(h.history.canUndo(), false);
  assert.equal(wasm.fragments.size, 0);
});

scenario('조합이 다른 문단으로 옮겨 가면 앞 문단의 조각으로 되돌리지 않는다', () => {
  const wasm = makeWasm(), h = makeHandler(wasm);
  text.onCompositionStart.call(h);
  h.textarea.value = 'ㅎ';
  text.onInput.call(h);
  const replace = wasm.replaceBodyTextLocal;
  // 다음 교체를 거부하고 캐럿을 둘째 문단으로 옮긴다. 조합은 현재 캐럿에서 이어진다.
  wasm.replaceBodyTextLocal = () => {
    wasm.replaceBodyTextLocal = replace;
    h.cursor.moveTo(at(1, 0));
    throw new Error('낡은 조합 범위');
  };
  const warn = console.warn;
  console.warn = () => {};
  try {
    h.textarea.value = '한';
    text.onInput.call(h);
  } finally { console.warn = warn; }
  text.onCompositionEnd.call(h);
  assert.equal(wasm.paras[1].text, '한둘째 문단');
  h.history.undo(wasm);
  assert.equal(wasm.paras[1].text, '둘째 문단');
  assert.equal(wasm.paras[0].text, 'ㅎ첫 문단', '기록하지 않은 앞 문단은 건드리지 않는다');
  assert.equal(wasm.fragments.size, 0);
});

if (failures.length) {
  console.error(failures.join('\n'));
  process.exit(1);
}
console.log('UNDO_STORED_LINE_LAYOUT_OK');
