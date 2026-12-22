// 관계형 검사. 주석 갱신 2026-12-20T08:40:39+09:00.
// 직전 변경 2026-12-18T11:16:07+09:00 689beab01284b9c93063e3daee9b1db12ac466c9.
// 합성 WASM 응답과 편집 결과의 관계를 검사한다. 독립 인쇄에 대응하는 문서가 없다.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

// Node의 strip-only TypeScript loader는 command.ts의 parameter property를 실행할 수 없다.
// 실제 production 모듈을 임시 CommonJS로 변환해 source 복제 없이 동작을 검증한다.
const studioRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const runtimeRoot = mkdtempSync(path.join(tmpdir(), 'rhwp-cell-flow-boundary-'));
// npm bin 을 직접 spawn 하지 않는다: Windows 의 `.bin/tsc` 는 확장자 없는 shell 스크립트라
// 실행되지 않고, `.cmd` 는 Node 가 shell 없는 spawn 을 막는다(CVE-2024-27980 완화). 어느
// 쪽이든 status=null 로 죽어 테스트가 통째로 중단된다. typescript 의 JS 진입점을 현재
// node 로 실행하면 셸 없이도 모든 OS 에서 동일하게 동작한다.
const compiler = process.env.RHWP_STUDIO_TSC ?? process.execPath;
const compilerArgs = process.env.RHWP_STUDIO_TSC
  ? []
  : [path.join(studioRoot, 'node_modules', 'typescript', 'bin', 'tsc')];
const compilation = spawnSync(compiler, [
  ...compilerArgs,
  '--ignoreConfig',
  'src/engine/command.ts',
  'src/engine/history.ts',
  'src/engine/input-edit-invalidation.ts',
  '--target', 'ES2022',
  '--module', 'commonjs',
  '--rootDir', '..',
  '--outDir', runtimeRoot,
  '--listEmittedFiles',
  '--skipLibCheck',
  '--noCheck',
], {
  cwd: studioRoot,
  encoding: 'utf8',
});

assert.equal(
  compilation.status,
  0,
  `cell-flow test runtime compile failed:\n${compilation.stdout}${compilation.stderr}`,
);

// Type-only imports also enter the compiler program. Shared sources must stay
// inside the owned temporary tree rather than emit beside workspace inputs.
for (const line of compilation.stdout.split(/\r?\n/).filter(line => line.startsWith('TSFILE: '))) {
  const relative = path.relative(runtimeRoot, line.slice(8).trim());
  assert.ok(relative !== '..' && !relative.startsWith(`..${path.sep}`) && !path.isAbsolute(relative),
    `test compiler escaped temporary output: ${line}`);
}

const require = createRequire(import.meta.url);
const {
  DeleteTextCommand,
  InsertTextCommand,
  IMMEDIATE_TEXT_MUTATION_EFFECTS,
  NO_TEXT_MUTATION_EFFECTS,
  TextMutationEffectAccumulator,
  deleteTextWithMutationEffects,
  insertTextWithMutationEffects,
  replaceBodyTextWithMutationEffects,
  replaceTextWithMutationEffects,
  canUseDeferredCellTextReplace,
  replaceCellTextWithMutationEffects,
} = require(path.join(runtimeRoot, 'rhwp-studio', 'src', 'engine', 'command.js'));
const { CommandHistory } = require(path.join(runtimeRoot, 'rhwp-studio', 'src', 'engine', 'history.js'));

after(() => {
  rmSync(runtimeRoot, { recursive: true, force: true });
});

function depth1Position(charOffset = 0) {
  return {
    sectionIndex: 0,
    paragraphIndex: 0,
    charOffset,
    parentParaIndex: 5,
    controlIndex: 2,
    cellIndex: 3,
    cellParaIndex: 0,
    cellPath: [{ controlIndex: 2, cellIndex: 3, cellParaIndex: 0 }],
  };
}

function depth2Position(charOffset = 0) {
  return {
    ...depth1Position(charOffset),
    paragraphIndex: 2,
    controlIndex: 1,
    cellIndex: 4,
    cellParaIndex: 2,
    cellPath: [
      { controlIndex: 2, cellIndex: 3, cellParaIndex: 0 },
      { controlIndex: 1, cellIndex: 4, cellParaIndex: 2 },
    ],
  };
}

function mutationResult(cellFlowChanged) {
  return {
    ok: true,
    charOffset: 1,
    paginationDeferred: true,
    cellFlowChanged,
  };
}

class FakeWasm {
  getHyperlinkContext() { return { text: '', links: [] }; }
  getMemoAnchors() { return []; }
  constructor(...deferredResults) {
    this.deferredResults = [...deferredResults];
    this.bodyResults = [];
    this.calls = [];
  }

  queueBodyResult(result) {
    this.bodyResults.push(result);
  }

  replaceBodyTextLocal(...args) {
    this.calls.push({ name: 'body-local', args });
    return this.bodyResults.shift() ?? {
      ok: true,
      charOffset: args[2] + String(args[4]).length,
      documentPaginationPending: true,
      flowChanged: false,
    };
  }

  insertTextInCellDeferredPagination(...args) {
    this.calls.push({ name: 'deferred', args });
    const result = this.deferredResults.shift();
    assert.ok(result, 'deferred mutation result fixture exhausted');
    return result;
  }

  deleteTextInCellDeferredPagination(...args) {
    this.calls.push({ name: 'delete-deferred', args });
    const result = this.deferredResults.shift();
    assert.ok(result, 'deferred mutation result fixture exhausted');
    return result;
  }

  replaceTextInCellDeferredPagination(...args) {
    this.calls.push({ name: 'replace-deferred', args });
    const result = this.deferredResults.shift();
    assert.ok(result, 'deferred mutation result fixture exhausted');
    return result;
  }

  insertTextInCell(...args) {
    this.calls.push({ name: 'cell-immediate', args });
    return JSON.stringify({ ok: true, charOffset: args[5] + String(args[6]).length });
  }

  insertTextInCellByPath(...args) {
    this.calls.push({ name: 'path-immediate', args });
    return JSON.stringify({ ok: true, charOffset: args[3] + String(args[4]).length });
  }

  insertText(...args) {
    this.calls.push({ name: 'body-immediate', args });
    return JSON.stringify({ ok: true, charOffset: args[2] + String(args[3]).length });
  }

  deleteTextInCell(...args) {
    this.calls.push({ name: 'delete-cell', args });
    return JSON.stringify({ ok: true, charOffset: args[5] });
  }

  getTextInCell(...args) {
    return '1'.repeat(args[6]);
  }

  deleteTextInCellByPath(...args) {
    this.calls.push({ name: 'delete-path', args });
    return JSON.stringify({ ok: true, charOffset: args[3] });
  }

  deleteText(...args) {
    this.calls.push({ name: 'delete-body', args });
    return JSON.stringify({ ok: true, charOffset: args[2] });
  }

  getTextRange(...args) {
    return 'x'.repeat(args[3]);
  }
}

// 본문 문자열은 scalar만 센다. Paragraph::insert_text_at처럼 넘친 삽입 자리는
// 끝에 붙이고, 인라인 개체 뒤 요청 번호를 삭제할 scalar 번호로 바꾸지는 않는다.
class FakeScalarBodyWasm extends FakeWasm {
  constructor(text = '') {
    super();
    this.text = text;
  }

  getParagraphLength() {
    return [...this.text].length;
  }

  snapshotCapacity() { return 100; }

  #replace(offset, count, text) {
    const chars = [...this.text];
    const start = Math.min(offset, chars.length);
    chars.splice(start, count, ...text);
    this.text = chars.join('');
    return start + [...text].length;
  }

  replaceBodyTextLocal(...args) {
    this.calls.push({ name: 'body-local', args });
    const charOffset = this.#replace(args[2], args[3], args[4]);
    return {
      ok: true,
      charOffset,
      documentPaginationPending: true,
      flowChanged: false,
    };
  }

  insertText(...args) {
    this.calls.push({ name: 'body-immediate', args });
    return JSON.stringify({ ok: true, charOffset: this.#replace(args[2], 0, args[3]) });
  }

  deleteText(...args) {
    this.calls.push({ name: 'delete-body', args });
    this.#replace(args[2], args[3], '');
    return JSON.stringify({ ok: true, charOffset: args[2] });
  }

  getTextRange(_section, _paragraph, offset, count) {
    return [...this.text].slice(offset, offset + count).join('');
  }
}

test('InsertTextCommand effect는 실행별로 한 번만 소비되고 undo에서 초기화된다', () => {
  const wasm = new FakeWasm(mutationResult(true), mutationResult(true));
  const command = new InsertTextCommand(depth1Position(), '1', 1_000);

  command.execute(wasm);
  assert.deepEqual(command.consumeTextMutationEffects(), {
    documentPaginationPending: true,
    flowChanged: true,
    paginationCompleted: false,
  });
  assert.deepEqual(command.consumeTextMutationEffects(), NO_TEXT_MUTATION_EFFECTS);

  command.execute(wasm);
  command.undo(wasm);
  assert.deepEqual(
    command.consumeTextMutationEffects(),
    NO_TEXT_MUTATION_EFFECTS,
    'undo must not expose the preceding execute effect',
  );
});

test('TextMutationEffectAccumulator는 묶음 effect를 OR 누적하고 한 번만 소비한다', () => {
  const accumulator = new TextMutationEffectAccumulator();
  accumulator.add(IMMEDIATE_TEXT_MUTATION_EFFECTS);
  accumulator.add({ documentPaginationPending: true, flowChanged: false, paginationCompleted: false });
  accumulator.add({ documentPaginationPending: true, flowChanged: true, paginationCompleted: false });

  assert.deepEqual(accumulator.consume(), {
    documentPaginationPending: true,
    flowChanged: true,
    paginationCompleted: true,
  });
  assert.deepEqual(accumulator.consume(), NO_TEXT_MUTATION_EFFECTS);

  accumulator.add({ documentPaginationPending: true, flowChanged: true, paginationCompleted: false });
  accumulator.clear();
  assert.deepEqual(accumulator.consume(), NO_TEXT_MUTATION_EFFECTS);
});

test('#3137 repaint patch accumulator는 같은 페이지 dirty rect를 합치고 불일치면 버린다', () => {
  const accumulator = new TextMutationEffectAccumulator();
  const base = {
    documentPaginationPending: true,
    flowChanged: false,
    paginationCompleted: false,
  };
  accumulator.add({
    ...base,
    focusedPagePatch: { pageIndex: 0, x: 10, y: 20, width: 30, height: 10 },
  });
  accumulator.add({
    ...base,
    focusedPagePatch: { pageIndex: 0, x: 8, y: 22, width: 40, height: 12 },
  });
  assert.deepEqual(accumulator.consume().focusedPagePatch, {
    pageIndex: 0,
    x: 8,
    y: 20,
    width: 40,
    height: 14,
  });

  accumulator.add({
    ...base,
    focusedPagePatch: { pageIndex: 0, x: 0, y: 0, width: 10, height: 10 },
  });
  accumulator.add({
    ...base,
    focusedPagePatch: { pageIndex: 1, x: 0, y: 0, width: 10, height: 10 },
  });
  assert.equal(accumulator.consume().focusedPagePatch, undefined);
});

test('flat 셀 삭제는 deferred effect를 반환하고 undo는 즉시 pagination을 사용한다', () => {
  const wasm = new FakeWasm(mutationResult(true));
  const history = new CommandHistory();

  history.execute(new DeleteTextCommand(depth1Position(), 1, 'forward'), wasm);
  assert.deepEqual(history.consumeLastExecutionEffects(), {
    documentPaginationPending: true,
    flowChanged: true,
    paginationCompleted: false,
  });
  assert.equal(wasm.calls.at(-1).name, 'delete-deferred');
  assert.deepEqual(history.consumeLastExecutionEffects(), NO_TEXT_MUTATION_EFFECTS);
  history.undo(wasm);
  assert.equal(wasm.calls.at(-1).name, 'cell-immediate');
  assert.deepEqual(history.consumeLastExecutionEffects(), NO_TEXT_MUTATION_EFFECTS);
});

test('history merge는 이전 effect를 누수하지 않고 redo 때 실제 결과를 다시 계산한다', () => {
  const wasm = new FakeWasm(
    mutationResult(true),
    mutationResult(false),
    mutationResult(true),
    mutationResult(false),
  );
  const history = new CommandHistory();

  history.execute(new InsertTextCommand(depth1Position(0), '1', 1_000), wasm);
  assert.deepEqual(history.consumeLastExecutionEffects(), {
    documentPaginationPending: true,
    flowChanged: true,
    paginationCompleted: false,
  });
  assert.deepEqual(history.consumeLastExecutionEffects(), NO_TEXT_MUTATION_EFFECTS);

  // 연속 위치·300ms 이내이므로 두 command는 하나의 history entry로 병합된다.
  history.execute(new InsertTextCommand(depth1Position(1), '2', 1_100), wasm);
  assert.deepEqual(
    history.consumeLastExecutionEffects(),
    { documentPaginationPending: true, flowChanged: false, paginationCompleted: false },
    'merged history entry must not inherit the preceding true effect',
  );

  assert.deepEqual(history.undo(wasm), depth1Position(0));
  assert.deepEqual(history.consumeLastExecutionEffects(), NO_TEXT_MUTATION_EFFECTS);

  history.redo(wasm);
  assert.deepEqual(
    history.consumeLastExecutionEffects(),
    { documentPaginationPending: true, flowChanged: true, paginationCompleted: false },
    'redo must expose its newly calculated mutation result',
  );

  history.undo(wasm);
  assert.deepEqual(
    history.consumeLastExecutionEffects(),
    NO_TEXT_MUTATION_EFFECTS,
    'undo must clear an unconsumed redo effect',
  );

  history.redo(wasm);
  assert.deepEqual(
    history.consumeLastExecutionEffects(),
    { documentPaginationPending: true, flowChanged: false, paginationCompleted: false },
    'a later redo must replace, not reuse, the preceding true result',
  );
});

test('insert helper는 depth 1 셀만 deferred로 보내고 depth 2 셀은 path immediate로 보낸다', () => {
  const wasm = new FakeWasm(mutationResult(true));

  assert.deepEqual(insertTextWithMutationEffects(wasm, depth1Position(), '1'), {
    documentPaginationPending: true,
    flowChanged: true,
    paginationCompleted: false,
  });
  assert.equal(wasm.calls.length, 1);
  assert.equal(wasm.calls[0].name, 'deferred');

  wasm.calls.length = 0;
  assert.deepEqual(
    insertTextWithMutationEffects(wasm, depth2Position(), '1'),
    IMMEDIATE_TEXT_MUTATION_EFFECTS,
  );
  assert.equal(wasm.calls.length, 1);
  assert.equal(wasm.calls[0].name, 'path-immediate');
  assert.equal(JSON.parse(wasm.calls[0].args[2]).length, 2);

  const fallbackWasm = new FakeWasm({
    ok: true,
    charOffset: 1,
    paginationDeferred: false,
    cellFlowChanged: false,
  });
  assert.deepEqual(
    insertTextWithMutationEffects(fallbackWasm, depth1Position(), '1'),
    IMMEDIATE_TEXT_MUTATION_EFFECTS,
    'immediate bridge fallback은 deferred pending을 만들지 않아야 한다',
  );
});

test('delete helper는 depth 1 셀만 deferred로 보내고 depth 2 셀은 path immediate로 보낸다', () => {
  const wasm = new FakeWasm(mutationResult(false));

  assert.deepEqual(deleteTextWithMutationEffects(wasm, depth1Position(1), 1), {
    documentPaginationPending: true,
    flowChanged: false,
    paginationCompleted: false,
  });
  assert.equal(wasm.calls.length, 1);
  assert.equal(wasm.calls[0].name, 'delete-deferred');

  wasm.calls.length = 0;
  assert.deepEqual(
    deleteTextWithMutationEffects(wasm, depth2Position(1), 1),
    IMMEDIATE_TEXT_MUTATION_EFFECTS,
  );
  assert.equal(wasm.calls.length, 1);
  assert.equal(wasm.calls[0].name, 'delete-path');
  assert.equal(JSON.parse(wasm.calls[0].args[2]).length, 2);

  const fallbackWasm = new FakeWasm({
    ok: true,
    charOffset: 0,
    paginationDeferred: false,
    cellFlowChanged: false,
  });
  assert.deepEqual(
    deleteTextWithMutationEffects(fallbackWasm, depth1Position(1), 1),
    IMMEDIATE_TEXT_MUTATION_EFFECTS,
    '구형 WASM bridge fallback은 deferred pending을 만들지 않아야 한다',
  );
});

test('depth-1 IME replace는 atomic deferred mutation 한 번만 사용한다', () => {
  const wasm = new FakeWasm(mutationResult(false));
  const position = depth1Position(7);

  assert.equal(canUseDeferredCellTextReplace(position, 1, '하'), true);
  assert.deepEqual(
    replaceCellTextWithMutationEffects(wasm, position, 1, '하'),
    {
      documentPaginationPending: true,
      flowChanged: false,
      paginationCompleted: false,
    },
  );
  assert.deepEqual(wasm.calls, [{
    name: 'replace-deferred',
    args: [0, 5, 2, 3, 0, 7, 1, '하', true],
  }]);
});

test('flow boundary replace effect는 pre-caret flush 신호를 보존한다', () => {
  const wasm = new FakeWasm(mutationResult(true));

  assert.deepEqual(
    replaceCellTextWithMutationEffects(wasm, depth1Position(7), 1, '가나다라마바사아'),
    {
      documentPaginationPending: true,
      flowChanged: true,
      paginationCompleted: false,
    },
  );
});

test('중첩 셀과 빈 replacement는 atomic cell replace 대상이 아니다', () => {
  assert.equal(canUseDeferredCellTextReplace(depth2Position(), 1, '하'), false);
  assert.equal(canUseDeferredCellTextReplace(depth1Position(), 1, ''), false);
  assert.equal(canUseDeferredCellTextReplace(depth1Position(), 0, '하'), false);
  assert.equal(canUseDeferredCellTextReplace(depth1Position(), 1, '가나다라마바사아자'), false);
});

test('atomic API fallback 결과는 immediate-completed effect다', () => {
  const wasm = new FakeWasm({
    ok: true,
    charOffset: 8,
    paginationDeferred: false,
    cellFlowChanged: false,
  });

  assert.deepEqual(
    replaceCellTextWithMutationEffects(wasm, depth1Position(7), 1, '하'),
    {
      documentPaginationPending: false,
      flowChanged: false,
      paginationCompleted: true,
    },
  );
});

test('#3137 stable deferred 결과는 source/target cell path와 revision geometry를 전달한다', () => {
  const wasm = new FakeWasm({
    ok: true,
    charOffset: 8,
    paginationDeferred: true,
    cellFlowChanged: false,
    focusedPageTreePatched: true,
    focusedPagePatch: {
      pageIndex: 0,
      x: 100,
      y: 200,
      width: 300,
      height: 24,
    },
    focusedCursorGeometry: {
      baseRevision: 11,
      revision: 12,
      sourceCharOffset: 7,
      targetCharOffset: 8,
      deltaX: 6.25,
    },
  });

  const effects = insertTextWithMutationEffects(wasm, depth1Position(7), '1');
  assert.equal(effects.focusedCursorGeometry?.baseRevision, 11);
  assert.equal(effects.focusedCursorGeometry?.revision, 12);
  assert.equal(effects.focusedCursorGeometry?.deltaX, 6.25);
  assert.deepEqual(effects.focusedCursorGeometry?.source, {
    ...depth1Position(7),
    cursorRect: undefined,
  });
  assert.deepEqual(effects.focusedCursorGeometry?.target, {
    ...depth1Position(8),
    cursorRect: undefined,
  });
  assert.deepEqual(effects.focusedPagePatch, {
    pageIndex: 0,
    x: 100,
    y: 200,
    width: 300,
    height: 24,
  });
});

test('#3137 조합 교체는 실제로 편집한 범위의 시작 좌표를 전달한다', () => {
  const startRect = {
    pageIndex: 0, x: 17, y: 23.8, height: 12,
    cellBounds: { x: 0, y: 20, w: 100, h: 20 }, cellOverflowed: false,
  };
  const response = {
    ...mutationResult(false), charOffset: 8, focusedPageTreePatched: true,
    focusedPagePatch: { pageIndex: 0, x: 0, y: 20, width: 100, height: 20 },
    focusedCursorGeometry: {
      baseRevision: 11, revision: 12, sourceCharOffset: 8, targetCharOffset: 8, deltaX: 0, startRect,
    },
  };
  const wasm = new FakeWasm(response, { ...response, focusedPageTreePatched: false });
  const pos = depth1Position(7);
  const first = replaceCellTextWithMutationEffects(wasm, pos, 1, '하').focusedCursorGeometry;
  const second = replaceCellTextWithMutationEffects(wasm, pos, 1, '한').focusedCursorGeometry;
  assert.equal(first?.source.charOffset, 8);
  assert.deepEqual(first?.start, { position: { ...pos, cursorRect: undefined }, rect: startRect });
  assert.equal(second?.start, undefined);
});

test('본문 insert와 delete command는 stable local replace effect를 반환한다', () => {
  const wasm = new FakeWasm();
  const position = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };

  const insert = new InsertTextCommand(position, '가');
  insert.execute(wasm);
  assert.deepEqual(insert.consumeTextMutationEffects(), {
    documentPaginationPending: true,
    flowChanged: false,
    paginationCompleted: false,
    bodyParagraph: { sectionIndex: 0, paragraphIndex: 2 },
  });
  assert.deepEqual(wasm.calls.at(-1), {
    name: 'body-local',
    args: [0, 2, 3, 0, '가'],
  });

  const deletion = new DeleteTextCommand(position, 1, 'forward');
  deletion.execute(wasm);
  assert.deepEqual(deletion.consumeTextMutationEffects(), {
    documentPaginationPending: true,
    flowChanged: false,
    paginationCompleted: false,
    bodyParagraph: { sectionIndex: 0, paragraphIndex: 2 },
  });
  assert.deepEqual(wasm.calls.at(-1), {
    name: 'body-local',
    args: [0, 2, 3, 1, ''],
  });
});

test('본문 local result의 focusedPagePatch 를 text-edit 렌더에 넘긴다', () => {
  const wasm = new FakeWasm();
  const position = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };
  wasm.queueBodyResult({
    ok: true,
    charOffset: 4,
    documentPaginationPending: true,
    flowChanged: false,
    focusedPagePatch: { pageIndex: 0, x: 10, y: 20, width: 30, height: 12 },
  });

  assert.deepEqual(
    replaceBodyTextWithMutationEffects(wasm, position, 0, '가'),
    {
      documentPaginationPending: true,
      flowChanged: false,
      paginationCompleted: false,
      bodyParagraph: { sectionIndex: 0, paragraphIndex: 2 },
      focusedPagePatch: { pageIndex: 0, x: 10, y: 20, width: 30, height: 12 },
    },
  );
});

test('본문 flow boundary local result는 pagination 완료 effect로 전달된다', () => {
  const wasm = new FakeWasm();
  const position = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };
  wasm.queueBodyResult({
    ok: true,
    charOffset: 4,
    documentPaginationPending: false,
    flowChanged: true,
  });

  assert.deepEqual(
    replaceBodyTextWithMutationEffects(wasm, position, 0, '가'),
    {
      documentPaginationPending: false,
      flowChanged: true,
      paginationCompleted: true,
      bodyParagraph: { sectionIndex: 0, paragraphIndex: 2 },
    },
  );
});

test('settled body edits preserve a page hint only when all batched edits agree on the page', () => {
  const wasm = new FakeWasm();
  const position = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };
  wasm.queueBodyResult({
    ok: true,
    charOffset: 4,
    documentPaginationPending: false,
    flowChanged: false,
    affectedPageIndex: 0,
  });
  const effects = replaceBodyTextWithMutationEffects(wasm, position, 0, '가');
  assert.deepEqual(effects, {
    documentPaginationPending: false,
    flowChanged: false,
    paginationCompleted: true,
    affectedPageIndex: 0,
    bodyParagraph: { sectionIndex: 0, paragraphIndex: 2 },
  });

  const accumulator = new TextMutationEffectAccumulator();
  accumulator.add(effects);
  accumulator.add(effects);
  assert.equal(accumulator.consume().affectedPageIndex, 0);
  for (const other of [{ ...effects, affectedPageIndex: 1 }, IMMEDIATE_TEXT_MUTATION_EFFECTS]) {
    accumulator.add(effects);
    accumulator.add(other);
    assert.equal(accumulator.consume().affectedPageIndex, undefined);
  }
});

test('an empty body replacement calls no WASM edit and cannot erase an earlier page hint', () => {
  const wasm = new FakeWasm();
  const position = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };
  const noop = replaceTextWithMutationEffects(wasm, position, 0, '');
  assert.deepEqual(noop, NO_TEXT_MUTATION_EFFECTS);
  assert.deepEqual(wasm.calls, []);

  const edit = { ...IMMEDIATE_TEXT_MUTATION_EFFECTS, affectedPageIndex: 0 };
  const accumulator = new TextMutationEffectAccumulator();
  accumulator.add(noop);
  accumulator.add(edit);
  accumulator.add(noop);
  assert.deepEqual(accumulator.consume(), edit);
  assert.deepEqual(accumulator.consume(), NO_TEXT_MUTATION_EFFECTS);
});

test('character formatting performed after a certified insertion invalidates the page-only hint', () => {
  const wasm = new FakeWasm();
  const calls: unknown[][] = [];
  Object.assign(wasm, { applyCharFormat: (...args: unknown[]) => calls.push(args) });
  const position = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };
  wasm.queueBodyResult({
    ok: true, charOffset: 4, documentPaginationPending: false,
    flowChanged: false, affectedPageIndex: 0,
  });
  const command = new InsertTextCommand(position, '가', undefined, { fontSize: 20 });
  assert.deepEqual(command.execute(wasm), { ...position, charOffset: 4 });
  assert.deepEqual(calls, [[0, 2, 3, 4, '{"fontSize":20}']]);
  assert.deepEqual(command.consumeTextMutationEffects(), IMMEDIATE_TEXT_MUTATION_EFFECTS);
});

test('본문 command undo는 local pending을 만들지 않고 기존 immediate API를 사용한다', () => {
  const wasm = new FakeScalarBodyWasm('앞🦦뒤');
  const position = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };
  const command = new InsertTextCommand(position, '가');

  command.execute(wasm);
  command.undo(wasm);

  assert.equal(wasm.calls.at(-1).name, 'delete-body');
  assert.deepEqual(command.consumeTextMutationEffects(), NO_TEXT_MUTATION_EFFECTS);
});

test('빈 인라인 그림 뒤 입력은 요청 캐럿을 보존하며 한 번에 되돌린다', () => {
  const wasm = new FakeScalarBodyWasm();
  const history = new CommandHistory();
  const position = { sectionIndex: 0, paragraphIndex: 0, charOffset: 1 };

  assert.deepEqual(history.execute(new InsertTextCommand(position, 'X'), wasm), {
    ...position, charOffset: 2,
  });
  assert.equal(wasm.text, 'X');
  for (let cycle = 0; cycle < 2; cycle++) {
    assert.deepEqual(history.undo(wasm), position);
    assert.equal(wasm.text, '');
    assert.equal(history.canUndo(), false);
    assert.deepEqual(history.redo(wasm), { ...position, charOffset: 2 });
    assert.equal(wasm.text, 'X');
  }
});

test('빈 인라인 그림 뒤 연속 XY 입력의 병합은 남는 글 없이 왕복한다', () => {
  const wasm = new FakeScalarBodyWasm();
  const history = new CommandHistory();
  const position = { sectionIndex: 0, paragraphIndex: 0, charOffset: 1 };

  history.execute(new InsertTextCommand(position, 'X', 1_000), wasm);
  history.execute(new InsertTextCommand({ ...position, charOffset: 2 }, 'Y', 1_100), wasm);
  assert.equal(wasm.text, 'XY');
  assert.deepEqual(history.peekUndoTop().getPageLocalTextEditOptions(), { insertedText: 'XY' });
  for (let cycle = 0; cycle < 2; cycle++) {
    assert.deepEqual(history.undo(wasm), position);
    assert.equal(wasm.text, '');
    assert.equal(history.canUndo(), false);
    assert.deepEqual(history.redo(wasm), { ...position, charOffset: 3 });
    assert.equal(wasm.text, 'XY');
  }
});

test('원문 앞🦦와 뒤 인라인 개체가 있는 본문 입력은 원문을 보존한다', () => {
  const wasm = new FakeScalarBodyWasm('앞🦦');
  const history = new CommandHistory();
  const position = { sectionIndex: 0, paragraphIndex: 0, charOffset: 3 };

  history.execute(new InsertTextCommand(position, 'X'), wasm);
  assert.equal(wasm.text, '앞🦦X');
  for (let cycle = 0; cycle < 2; cycle++) {
    assert.deepEqual(history.undo(wasm), position);
    assert.equal(wasm.text, '앞🦦');
    assert.deepEqual(history.redo(wasm), { ...position, charOffset: 4 });
    assert.equal(wasm.text, '앞🦦X');
  }
});

test('인라인 개체 뒤 astral 입력의 Undo는 원문 이웃 글자를 지우지 않는다', () => {
  const wasm = new FakeScalarBodyWasm('앞🦦뒤');
  const history = new CommandHistory();
  const position = { sectionIndex: 0, paragraphIndex: 0, charOffset: 4 };

  assert.deepEqual(history.execute(new InsertTextCommand(position, '😀'), wasm), {
    ...position, charOffset: 5,
  });
  assert.equal(wasm.text, '앞🦦뒤😀');
  for (let cycle = 0; cycle < 2; cycle++) {
    assert.deepEqual(history.undo(wasm), position);
    assert.equal(wasm.text, '앞🦦뒤');
    assert.equal(wasm.getParagraphLength(), 3);
    assert.deepEqual(history.redo(wasm), { ...position, charOffset: 5 });
    assert.equal(wasm.text, '앞🦦뒤😀');
  }
});

test('일반 본문의 기존 scalar 입력 자리는 astral 이웃을 보존하며 왕복한다', () => {
  const wasm = new FakeScalarBodyWasm('앞🦦뒤');
  const history = new CommandHistory();
  const position = { sectionIndex: 0, paragraphIndex: 0, charOffset: 1 };

  history.execute(new InsertTextCommand(position, '😀'), wasm);
  assert.equal(wasm.text, '앞😀🦦뒤');
  for (let cycle = 0; cycle < 2; cycle++) {
    assert.deepEqual(history.undo(wasm), position);
    assert.equal(wasm.text, '앞🦦뒤');
    assert.deepEqual(wasm.calls.at(-1), { name: 'delete-body', args: [0, 0, 1, 1] });
    assert.deepEqual(history.redo(wasm), { ...position, charOffset: 2 });
    assert.equal(wasm.text, '앞😀🦦뒤');
  }
});

test('이미 삽입된 개체 뒤 본문 조합 기록도 새 삽입 없이 Undo와 Redo를 잇는다', () => {
  const wasm = new FakeScalarBodyWasm('앞🦦');
  const history = new CommandHistory();
  const position = { sectionIndex: 0, paragraphIndex: 0, charOffset: 3 };

  wasm.insertText(0, 0, position.charOffset, '😀');
  const calls = wasm.calls.length;
  history.recordWithoutExecute(new InsertTextCommand(position, '😀'), wasm);
  assert.equal(wasm.calls.length, calls);
  assert.equal(wasm.text, '앞🦦😀');
  for (let cycle = 0; cycle < 2; cycle++) {
    assert.deepEqual(history.undo(wasm), position);
    assert.equal(wasm.text, '앞🦦');
    assert.deepEqual(history.redo(wasm), { ...position, charOffset: 4 });
    assert.equal(wasm.text, '앞🦦😀');
  }
});

test('flat와 중첩 셀 입력 Undo는 본문 길이를 묻지 않고 기존 삭제 주소를 쓴다', () => {
  for (const position of [depth1Position(7), depth2Position(7)]) {
    const wasm = new FakeWasm(mutationResult(false));
    const command = new InsertTextCommand(position, '😀');
    command.execute(wasm);
    assert.deepEqual(command.undo(wasm), position);
    assert.deepEqual(wasm.calls.at(-1), position.cellPath.length > 1
      ? { name: 'delete-path', args: [0, 5, JSON.stringify(position.cellPath), 7, 1, true] }
      : { name: 'delete-cell', args: [0, 5, 2, 3, 0, 7, 1, true] });
  }
});
