// iOS 26.4.1 Safari의 실제 deleteContentBackward/insertText 순서를 재생한다.
import { registerHooks } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, resolve } from 'node:path';
import assert from 'node:assert/strict';

const src = resolve(dirname(fileURLToPath(import.meta.url)), '../../src');
registerHooks({ resolve(specifier, context, next) {
  if (specifier.startsWith('@/')) {
    return { url: pathToFileURL(resolve(src, specifier.slice(2) + '.ts')).href, shortCircuit: true };
  }
  if (specifier.startsWith('.') && !/\.[cm]?[jt]s$/.test(specifier)) {
    return { url: new URL(specifier + '.ts', context.parentURL).href, shortCircuit: true };
  }
  return next(specifier, context);
} });
const { onInput, replaceTextAtRaw, finishIOSInput } = await import(pathToFileURL(resolve(src, 'engine/input-handler-text.ts')));
const { CommandHistory } = await import(pathToFileURL(resolve(src, 'engine/history.ts')));
const { onKeyDown } = await import(pathToFileURL(resolve(src, 'engine/input-handler-keyboard.ts')));

function makeHost(mode) {
  let content = '앞😀뒤';
  let offset = 2;
  const history = new CommandHistory();
  const splice = (at, count, text) => {
    const chars = [...content];
    assert.ok(at >= 0 && at + count <= chars.length, `${mode}: ${at} + ${count} out of bounds`);
    chars.splice(at, count, ...text);
    content = chars.join('');
    return { charOffset: at + [...text].length };
  };
  const insert = (...args) => {
    const result = splice(args.at(-2), 0, args.at(-1));
    return mode === 'footnote' ? result : JSON.stringify(result);
  };
  const remove = (...args) => splice(args.at(-2), args.at(-1), '');
  const wasm = {
    snapshotCapacity: () => 100, getParagraphLength: () => [...content].length,
    replaceBodyTextLocal: (_s, _p, at, count, text) => {
      splice(at, count, text);
      return { documentPaginationPending: false, flowChanged: false };
    },
    insertText: insert, deleteText: remove,
    insertTextInHeaderFooter: insert, deleteTextInHeaderFooter: remove,
    insertTextInFootnote: insert, deleteTextInFootnote: remove,
  };
  const cursor = {
    isInHeaderFooter: () => mode === 'header' || mode === 'footer', isInFootnote: () => mode === 'footnote',
    getRect: () => ({ pageIndex: 0 }), getPosition: () => ({ sectionIndex: 0, paragraphIndex: 0, charOffset: mode === 'body' ? offset : 42 }),
    headerFooterMode: mode, hfSectionIdx: 0, hfApplyTo: 0, hfPreviewPage: 0, hfParaIdx: 0,
    fnSectionIdx: 0, fnParaIdx: 0, fnControlIdx: 0, fnFootnoteIndex: 0, fnPageNum: 0, fnInnerParaIdx: 0,
    get hfCharOffset() { return offset; }, get fnCharOffset() { return offset; },
    setHfCursorPosition: (_, at) => { offset = at; }, setFnCursorPosition: (_, at) => { offset = at; },
    moveTo: pos => { offset = pos.charOffset; },
  };
  const host = { active: true, _isIOS: true, isComposing: false, cursor, wasm,
    _iosAnchor: null, _iosLength: 0, _iosPrevText: '', _iosCommittedText: '',
    textarea: { value: '', focus() {} }, canInsertTextInFormMode: () => true, canDeleteTextInFormMode: () => true,
    resetRawTextMutationEffects() {}, consumeRawTextMutationBeforeCursor: () => false, afterTextInputEdit() {},
    replaceTextAtRaw: (...args) => replaceTextAtRaw.call(host, ...args),
    executeOperation: ({ kind, command }) => { assert.equal(kind, 'record'); history.recordWithoutExecute(command, wasm); },
    finishIOSInput: () => finishIOSInput.call(host),
  };
  return { host, wasm, history, get content() { return content; }, get offset() { return offset; } };
}

const now = Date.now;
let tick = 10000;
Date.now = () => tick;
try {
  for (const mode of ['body', 'header', 'footer', 'footnote']) {
    const target = makeHost(mode);
    const stream = [
      'ㄱ', '', '가', '', '간', '', '가나', '가', '가낙', '가', '가나가', '가나가\u00a0',
      '가나가 ㅎ', '가나가\u00a0', '가나가 하', '가나가\u00a0', '가나가 한',
    ];
    for (const value of stream) {
      tick += 500; // 별도 음절은 데스크톱의 300ms 병합 범위 밖에서 확인한다.
      target.host.textarea.value = value;
      onInput.call(target.host);
      const expected = value.replace(/\u00a0/g, ' ');
      assert.equal(target.content, `앞😀${expected}뒤`, `${mode}: ${value}`);
      assert.equal(target.offset, 2 + [...expected].length);
    }
    // 조합 중 실제 Backspace의 delete/insert 쌍은 브라우저에 맡긴다.
    onKeyDown.call(target.host, { key: 'Backspace', preventDefault() { assert.fail('조합 자모 삭제가 차단됨'); } });
    for (const value of ['가나가\u00a0', '가나가 하']) {
      target.host.textarea.value = value;
      onInput.call(target.host);
    }
    target.host.finishIOSInput();
    assert.equal(target.host.textarea.value, '');
    assert.equal(target.content, '앞😀가나가 하뒤');
    target.history.undo(target.wasm);
    assert.equal(target.content, '앞😀가나가 뒤', `${mode}: 자모가 아니라 마지막 음절을 Undo`);
    for (let i = 0; i < 4; i++) target.history.undo(target.wasm);
    assert.equal(target.content, '앞😀뒤');
    assert.equal(target.history.canUndo(), false);
    for (let i = 0; i < 5; i++) target.history.redo(target.wasm);
    assert.equal(target.content, '앞😀가나가 하뒤');
    assert.equal(target.history.canRedo(), false);
  }
} finally { Date.now = now; }
console.log('IOS_FALLBACK_HISTORY_OK');
