/**
 * 모드 동등성 — standalone 과 plugin 이 **같은 문서를 만든다**.
 *
 * 이 검사가 있는 이유: 결합 모드를 만들면서 `index.mjs` 를 건드리면 단독 동작이 조용히 갈릴 수
 * 있다. 같은 호출 순서를 두 모드로 돌려 산출 바이트를 비교하면, 어댑터가 조작의 **의미**를
 * 바꿨는지 한 번에 드러난다.
 *
 * plugin 모드의 호스트는 여기서 최소 구현으로 세운다 — studio 를 끌어오지 않는다는 계약을
 * 이 파일 자체가 증명한다(패키지는 studio 없이 테스트된다).
 */
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { createHwpCtrl } from '../src/index.mjs';
import { hwpctrlStudioPlugin } from '../src/studio-plugin.mjs';
import { isMutating, READ_ONLY_METHODS } from '../src/adapter.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(here, '..', '..', '..');
const wasmPath = path.join(repoRoot, 'pkg', 'rhwp_bg.wasm');
const hasWasm = fs.existsSync(wasmPath);

async function loadWasm() {
  const mod = await import(path.join(repoRoot, 'pkg', 'rhwp.js'));
  await mod.default({ module_or_path: fs.readFileSync(wasmPath) });
  return mod;
}

const sampleBytes = () =>
  new Uint8Array(fs.readFileSync(path.join(repoRoot, 'samples', 'table-001.hwp')));

/**
 * 최소 호스트 — studio 의 계약만 흉내 낸다.
 *
 * 트랜잭션은 "감싸고 세는" 것으로 충분하다. 여기서 검증하려는 것은 undo 기구가 아니라
 * **어댑터가 문서에 하는 일이 두 모드에서 같은가** 이다.
 */
function fakeHost(wasm, doc) {
  const stats = { transactions: 0, reads: 0, deferred: 0, labels: [] };
  let current = doc;
  const swapListeners = [];
  const host = {
    stats,
    borrowDocument: () => ({ handle: current, generation: 1 }),
    currentGeneration: () => 1,
    read(fn) { stats.reads += 1; return fn(current); },
    transaction(label, fn) {
      stats.transactions += 1;
      stats.labels.push(label);
      return fn({
        doc: () => current,
        deferPagination: () => { stats.deferred += 1; },
      });
    },
    async loadDocument(bytes) { current = new wasm.HwpDocument(bytes); },
    createBlankDocument() {
      current = wasm.HwpDocument.createEmpty();
      try { current.createBlankDocument(); } catch { /* 최소 문서라도 남긴다 */ }
    },
    automation: { execute: () => ({ ok: true }) },
    events: { on: () => () => {} },
    onDocumentSwap(cb) { swapListeners.push(cb); return () => {}; },
  };
  return host;
}

/** 두 모드에 똑같이 먹일 호출 순서. 읽기와 쓰기를 섞는다. */
const SCENARIO = [
  { m: 'MovePos', a: [2, 0, 0] },
  { m: 'GetPos', a: [] },
  { m: 'PageCount', a: [] },
  { m: 'MovePos', a: [3, 0, 0] },
];

test('두 모드가 같은 문서 바이트를 만든다', { skip: !hasWasm && 'pkg WASM 없음' }, async () => {
  const wasm = await loadWasm();

  // standalone — 이 층이 문서를 소유한다
  const soloDoc = new wasm.HwpDocument(sampleBytes());
  soloDoc.convertToEditable?.();
  const solo = createHwpCtrl({ wasm, doc: soloDoc });
  const soloResults = SCENARIO.map(({ m, a }) => solo[m](...a));
  const soloBytes = solo.getWasmDoc().exportHwp();

  // plugin — studio 가 소유하고 빌려준다
  const hostedDoc = new wasm.HwpDocument(sampleBytes());
  hostedDoc.convertToEditable?.();
  const host = fakeHost(wasm, hostedDoc);
  const surface = hwpctrlStudioPlugin.activate(host);
  const pluginResults = SCENARIO.map(({ m, a }) => surface.invoke(m, a));
  const pluginBytes = surface.exportBytes();

  assert.deepEqual(pluginResults, soloResults, '같은 호출은 같은 값을 돌려준다');
  assert.equal(pluginBytes.length, soloBytes.length, '산출 바이트 길이가 같다');
  assert.deepEqual(Buffer.from(pluginBytes), Buffer.from(soloBytes), '산출 바이트가 같다');
});

test('배치는 트랜잭션 한 번으로 묶인다', { skip: !hasWasm && 'pkg WASM 없음' }, async () => {
  const wasm = await loadWasm();
  const doc = new wasm.HwpDocument(sampleBytes());
  doc.convertToEditable?.();
  const host = fakeHost(wasm, doc);
  const surface = hwpctrlStudioPlugin.activate(host);

  const before = host.stats.transactions;
  surface.batch([
    { m: 'MovePos', a: [2, 0, 0] },
    { m: 'PutFieldText', a: ['A', 'first'] },
    { m: 'PutFieldText', a: ['A', 'second'] },
  ]);
  assert.equal(host.stats.transactions - before, 1, '편집 포함 3개 호출이 트랜잭션 1건');
  assert.ok(host.stats.deferred >= 1, '조판을 미룬다');
});

test('읽기만 모인 배치는 트랜잭션을 열지 않는다', { skip: !hasWasm && 'pkg WASM 없음' }, async () => {
  const wasm = await loadWasm();
  const doc = new wasm.HwpDocument(sampleBytes());
  doc.convertToEditable?.();
  const host = fakeHost(wasm, doc);
  const surface = hwpctrlStudioPlugin.activate(host);

  const before = host.stats.transactions;
  surface.batch([{ m: 'GetPos', a: [] }, { m: 'PageCount', a: [] }, { m: 'MovePos', a: [2, 0, 0] }]);
  assert.equal(host.stats.transactions - before, 0, '읽기 배치는 히스토리를 건드리지 않는다');
});

test('모르는 이름은 바꾼다고 본다 (보수적 기본값)', () => {
  assert.equal(isMutating('전혀모르는이름'), true);
  assert.equal(isMutating('GetPos'), false);
  assert.ok(READ_ONLY_METHODS.has('PageCount'));
});

test('Open 은 호스트에 위임한다 — 문서를 따로 만들지 않는다', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = new wasm.HwpDocument(sampleBytes());
  doc.convertToEditable?.();
  const host = fakeHost(wasm, doc);
  let delegated = false;
  const origLoad = host.loadDocument.bind(host);
  host.loadDocument = async (bytes) => { delegated = true; await origLoad(bytes); };

  const surface = hwpctrlStudioPlugin.activate(host);
  await new Promise((resolve, reject) => {
    surface.invoke('Open', [sampleBytes(), '', '', (ok) => (ok ? resolve() : reject(new Error('Open 실패')))]);
  });
  assert.ok(delegated, 'host.loadDocument 를 태워야 한다');
});

test('RPC Run uses the action result and pure queries/moves avoid transactions (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = new wasm.HwpDocument(sampleBytes());
  doc.convertToEditable?.();
  const host = fakeHost(wasm, doc);
  const surface = hwpctrlStudioPlugin.activate(host);
  const before = Buffer.from(doc.exportHwp());
  assert.equal(surface.invoke('FieldExist', ['unknown-field']), false);
  assert.equal(surface.invoke('Run', ['MoveDocBegin']), true);
  assert.deepEqual(surface.batch([
    { m: 'Run', a: ['MoveDocEnd'] },
    { m: 'Run', a: ['MoveDocBegin'] },
    { m: 'FieldExist', a: ['unknown-field'] },
  ]), [true, true, false]);
  assert.equal(host.stats.transactions, 0);
  assert.deepEqual(Buffer.from(doc.exportHwp()), before);
  assert.equal(surface.isMutating('Run', ['TableRightCellAppend']), true);
  assert.equal(surface.isMutating('Run', ['CharShapeBold']), true);
  assert.equal(surface.isMutating('Run', ['UnsupportedAction']), true);
  let callbackResult;
  surface.invoke('Run', ['MoveDocBegin', (_sender, ok) => { callbackResult = ok; }]);
  assert.equal(callbackResult, true);
});

test('InsertText action consumes Text, retains tabs, and splits CRLF paragraphs (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = wasm.HwpDocument.createEmpty();
  doc.createBlankDocument();
  const ctrl = createHwpCtrl({ wasm, doc });
  const insert = ctrl.CreateAction('InsertText');
  const params = insert.CreateSet;
  params.SetItem('Text', 'a\tb\r\nx');
  assert.equal(insert.Execute(params), true);
  assert.equal(doc.getParagraphCount(0), 2);
  assert.equal(doc.getTextRange(0, 0, 0, 3), 'a\tb');
  assert.equal(doc.getTextRange(0, 1, 0, 1), 'x');
  params.SetItem('Text', 'y');
  assert.equal(insert.Execute(params), true);
  assert.equal(doc.getTextRange(0, 1, 0, 2), 'xy');
  for (const bytes of [doc.exportHwp(), doc.exportHwpx()]) {
    const reopened = new wasm.HwpDocument(bytes);
    assert.equal(reopened.getParagraphCount(0), 2);
    assert.equal(reopened.getTextRange(0, 0, 0, 3), 'a\tb');
    assert.equal(reopened.getTextRange(0, 1, 0, 2), 'xy');
    reopened.free();
  }
});

test('unselected color action is retained across field writes and cleared by movement (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = wasm.HwpDocument.createEmpty();
  doc.createBlankDocument();
  const ctrl = createHwpCtrl({ wasm, doc });
  let applied;
  ctrl.Run('CharShapeTextColorRed', (_sender, ok) => { applied = ok; });
  assert.equal(applied, true);
  assert.equal(ctrl.IsModified, false);
  for (let i = 0; i < 3; i += 1) doc.splitParagraph(0, i, 0);
  for (const [index, name] of ['A', 'B', 'C'].entries()) {
    ctrl.SetPos(0, index, 0);
    assert.equal(ctrl.CreateField('', '', name), true);
  }
  ctrl.SetPos(0, 3, 0);
  ctrl.Run('CharShapeTextColorRed');
  ctrl.PutFieldText('A', '12');
  ctrl.PutFieldText('B', '34');
  ctrl.Run('MoveDocBegin');
  ctrl.PutFieldText('C', '56');
  for (const current of [doc, new wasm.HwpDocument(doc.exportHwp()), new wasm.HwpDocument(doc.exportHwpx())]) {
    const fields = JSON.parse(current.getFieldListForCursor());
    for (const field of fields) {
      const shape = JSON.parse(current.getCharShapeSet(field.listId, field.paraInList, field.startPos));
      assert.equal(shape.TextColor, field.name === 'C' ? 0 : 255, field.name);
    }
    if (current !== doc) current.free();
  }
});

test('vertical moves keep desired x and stay in place at document edges (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = wasm.HwpDocument.createEmpty();
  doc.createBlankDocument();
  for (let i = 0; i < 2; i += 1) doc.splitParagraph(0, i, 0);
  for (let i = 0; i < 3; i += 1) doc.insertText(0, i, 0, 'abcdefghijklm');
  const ctrl = createHwpCtrl({ wasm, doc });
  ctrl.SetPos(0, 0, 20);
  for (const [action, para, pos] of [
    ['MoveUp', 0, 20], ['MoveDown', 1, 4], ['MoveDown', 2, 4],
    ['MoveDown', 2, 4], ['MoveUp', 1, 4], ['MoveUp', 0, 20], ['MoveUp', 0, 20],
  ]) {
    let ok;
    ctrl.Run(action, (_sender, result) => { ok = result; });
    assert.equal(ok, true, action);
    assert.deepEqual(ctrl.GetPos(), { list: 0, para, pos }, action);
  }
  assert.equal(ctrl.IsModified, false);
  doc.free();
});


test('pending character action alone does not create a Studio transaction (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = wasm.HwpDocument.createEmpty();
  doc.createBlankDocument();
  const host = fakeHost(wasm, doc);
  const plugin = hwpctrlStudioPlugin.activate(host);
  assert.equal(plugin.invoke('Run', ['CharShapeTextColorRed']), true);
  assert.equal(host.stats.transactions, 0);
  assert.equal(host.stats.reads, 1);
  doc.free();
});

test('external Studio caret and text selection sync without resetting a script cursor (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = wasm.HwpDocument.createEmpty();
  doc.createBlankDocument();
  doc.insertText(0, 0, 0, 'abcdefghi');
  const host = fakeHost(wasm, doc);
  const { caretToCursor } = await import('../src/cursor-map.mjs');
  const at = (charOffset) => ({ sectionIndex: 0, parentParaIndex: 0, cellPath: [], charOffset });
  let caret = at(1);
  let range = null;
  const listeners = new Map();
  host.events.on = (name, cb) => { listeners.set(name, cb); return () => listeners.delete(name); };
  host.getCaret = () => caret;
  host.getSelectionRange = () => range;
  const plugin = hwpctrlStudioPlugin.activate(host);
  const expected = caretToCursor(doc, caret);
  assert.deepEqual(plugin.invoke('GetPos', []), expected);
  const script = caretToCursor(doc, at(5));
  plugin.invoke('SetPos', [script.list, script.para, script.pos]);
  assert.deepEqual(plugin.invoke('GetPos', []), script, 'unchanged UI must not reset script cursor');
  listeners.get('cursor-format-changed')();
  assert.deepEqual(plugin.invoke('GetPos', []), expected, 'external caret event at the same address resyncs');
  range = { start: at(2), end: at(7) };
  caret = range.end;
  const start = caretToCursor(doc, range.start);
  const end = caretToCursor(doc, range.end);
  assert.deepEqual(plugin.invoke('GetSelectedPos', []), {
    slist: start.list, spara: start.para, spos: start.pos,
    elist: end.list, epara: end.para, epos: end.pos,
  });
  assert.equal(host.stats.transactions, 0);
  doc.free();
});

test('누름틀이 있는 줄의 DeleteLine은 캐럿과 문서를 보존한다 (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  for (const file of ['누름틀-2024.hwp', 'field-01.hwp']) {
    const doc = new wasm.HwpDocument(fs.readFileSync(path.join(repoRoot, 'samples', file)));
    try {
      const ctrl = createHwpCtrl({ wasm, doc });
      const field = JSON.parse(doc.getFieldListForCursor()).find(f =>
        !f.cellField && f.fieldType === 'clickhere' && f.listId === 0);
      ctrl.SetPos(field.listId, field.paraInList, field.startPos);
      const before = ctrl.GetPos();
      const saved = doc.exportHwpx();
      let result;
      ctrl.Run('DeleteLine', (_sender, ok) => { result = ok; });
      assert.equal(result, false, file);
      assert.deepEqual(ctrl.GetPos(), before);
      assert.deepEqual(doc.exportHwpx(), saved);
    } finally {
      doc.free();
    }
  }
});

test('표 블록의 종류에 따라 확장과 줄 삭제를 구분한다 (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  const doc = new wasm.HwpDocument(sampleBytes());
  try {
    const ctrl = createHwpCtrl({ wasm, doc });
    const cell = JSON.parse(doc.getCursorModel()).lists.find(c => c.row === 0 && c.col === 0);
    ctrl.SetPos(cell.listId, 0, 0);
    const run = action => {
      let result;
      ctrl.Run(action, (_sender, ok) => { result = ok; });
      return result;
    };
    const initial = ctrl.GetPos();
    const original = doc.exportHwpx();
    assert.equal(run('TableCellBlockExtend'), false);
    assert.deepEqual(ctrl.GetPos(), initial);
    assert.equal(ctrl.getStudioCellBlock(), null);
    assert.equal(run('TableCellBlockExtendAbs'), true);
    ctrl.SetPos(cell.listId, 0, 0);
    assert.equal(run('TableCellBlock'), true);
    assert.equal(run('TableCellBlockExtend'), true);
    ctrl.SetPos(cell.listId, 0, 0);
    assert.equal(run('TableCellBlockRow'), true);
    const selected = ctrl.getStudioCellBlock();
    assert.equal(run('TableSubtractRow'), false);
    assert.deepEqual(ctrl.getStudioCellBlock(), selected);
    assert.deepEqual(doc.exportHwpx(), original);
  } finally {
    doc.free();
  }
});

test('표 칸 안의 쪽 이동은 마지막 쪽과 다음 쪽이 있을 때를 구분한다 (#8992)', {
  skip: !hasWasm && 'pkg WASM 없음',
}, async () => {
  const wasm = await loadWasm();
  for (const hasNext of [false, true]) {
    const doc = wasm.HwpDocument.createEmpty();
    try {
      doc.createBlankDocument();
      doc.createTable(0, 0, 0, 2, 2);
      if (hasNext) doc.insertPageBreak(0, 0, 1);
      const ctrl = createHwpCtrl({ wasm, doc });
      const cell = { list: 2, para: 0, pos: 0 };
      const first = { list: 0, para: 0, pos: 24 };
      const second = { list: 0, para: 1, pos: 0 };
      const original = doc.exportHwpx();
      // 한글 2020 11.0.0.9172 COM에서 같은 2×2 표로 관찰한 쪽별 도착점.
      for (const [action, expected] of [
        ['MovePageBegin', first], ['MovePageUp', first],
        ['MovePageDown', hasNext ? second : first],
        ['MovePageEnd', hasNext ? first : cell],
        ['MoveSelPageDown', cell],
      ]) {
        ctrl.SetPos(cell.list, cell.para, cell.pos);
        let ok;
        ctrl.Run(action, (_, result) => { ok = result; });
        assert.equal(ok, action !== 'MoveSelPageDown', action);
        assert.deepEqual(ctrl.GetPos(), expected, action);
      }
      assert.deepEqual(doc.exportHwpx(), original);
    } finally {
      doc.free();
    }
  }
});
