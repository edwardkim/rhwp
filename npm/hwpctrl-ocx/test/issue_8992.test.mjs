// 고정형·관계형 — #8992 칸 선택에 따른 저장 결과와 누름틀의 한 글자 이동 순서를 검사한다.
// 주석 갱신 2026-12-30T06:54:04+09:00. API·스트림 검사로 페이지·픽셀 측정은 해당하지 않는다.
// 기준판 재현 근거는 mydocs/tech/investigations/oldest3_20261230/8992.md에 있다.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';
import { createHwpCtrl } from '../src/index.mjs';
import { hwpctrlStudioPlugin } from '../src/studio-plugin.mjs';

const binary = new URL('../../../pkg/rhwp_bg.wasm', import.meta.url);
const wasm = fs.existsSync(binary) && await import('../../../pkg/rhwp.js');
if (wasm) wasm.initSync({ module: fs.readFileSync(binary) });
const options = { skip: !wasm && 'pkg WASM 없음' };

function table(t) {
  const file = new URL('../../../samples/21868765_별표2_보건소_분장사무.hwp', import.meta.url);
  const doc = new wasm.HwpDocument(fs.readFileSync(file));
  t.after(() => doc.free());
  return doc;
}

function run(ctrl, action) {
  const results = [];
  ctrl.Run(action, (_sender, ok) => results.push(ok));
  assert.equal(results.length, 1, action);
  return results[0];
}

test('칸 안에 캐럿만 두고 크기 변경을 요청하면 저장본과 이력을 보존한다', options, t => {
  const doc = table(t);
  const ctrl = createHwpCtrl({ wasm, doc });
  assert.ok(ctrl.SetPos(2, 0, 0));
  const initial = ctrl.GetPos();
  doc.exportHwp(); // 기존 pN-TableResizeRight 시나리오처럼 첫 저장의 정규화를 제외한다.
  const saved = doc.exportHwp();
  for (const mode of ['', 'Cell', 'Line']) {
    for (const direction of ['Right', 'Left', 'Down', 'Up']) {
      const action = 'TableResize' + mode + direction;
      assert.equal(run(ctrl, action), false, action);
      assert.deepEqual(ctrl.GetPos(), initial);
    }
  }
  assert.equal(ctrl.IsModified, false);
  assert.deepEqual(doc.exportHwp(), saved);
  assert.equal(run(ctrl, 'Undo'), false);
});

test('셀 필드 선택과 확장 블록은 실제 크기 변경을 허용한다', options, t => {
  const doc = table(t);
  const ctrl = createHwpCtrl({ wasm, doc });
  const cell = JSON.parse(doc.getCursorModel()).lists.find(c => c.listId === 2);
  const address = [0, cell.hostPara, cell.controlIndex, cell.cellIndex];
  const width = d => JSON.parse(d.getCellProperties(...address)).width;
  const initial = width(doc);
  doc.setCellProperties(...address, JSON.stringify({ fieldName: '검사칸' }));
  assert.ok(ctrl.MoveToField('검사칸', true, true, true));
  assert.equal(ctrl.SelectionMode, 3);
  assert.equal(run(ctrl, 'TableResizeRight'), true);
  assert.equal(width(doc), initial + 283);
  const reopened = new wasm.HwpDocument(doc.exportHwp());
  t.after(() => reopened.free());
  assert.equal(width(reopened), initial + 283);
  assert.ok(ctrl.SetPos(2, 0, 0));
  assert.equal(run(ctrl, 'TableCellBlock'), true);
  assert.equal(run(ctrl, 'TableCellBlockExtend'), true);
  assert.equal(ctrl.SelectionMode, 19);
  assert.equal(run(ctrl, 'TableResizeLeft'), true);
  assert.equal(width(doc), initial);
});

test('Studio는 배치 안에서 선택과 취소를 반영하고 실제 편집만 한 번 묶는다', options, t => {
  const doc = table(t);
  let transactions = 0;
  const api = hwpctrlStudioPlugin.activate({
    borrowDocument: () => ({ handle: doc, generation: 1 }),
    onDocumentSwap: () => {},
    read: fn => fn(doc),
    transaction: (_label, fn) => {
      transactions++;
      return fn({ doc: () => doc, deferPagination() {} });
    },
  });
  assert.ok(api.invoke('SetPos', [2, 0, 0]));
  const batch = (...actions) => api.batch(actions.map(id => ({ m: 'Run', a: [id] })));
  assert.equal(api.invoke('Run', ['TableResizeCellRight']), false);
  assert.deepEqual(batch('TableCellBlock', 'Cancel', 'TableResizeLineRight'), [true, true, false]);
  assert.equal(transactions, 0);
  assert.deepEqual(batch('TableResizeRight', 'TableCellBlock', 'TableResizeCellRight'),
    [false, true, true]);
  assert.equal(transactions, 1);
});

test('표 칸에서 마지막 글자 뒤와 누름틀 밖을 이동·선택으로 구분한다', options, t => {
  const doc = wasm.HwpDocument.createEmpty();
  t.after(() => doc.free());
  doc.createBlankDocument();
  const { paraIdx, controlIdx } = JSON.parse(doc.createTable(0, 0, 0, 3, 3));
  doc.insertClickHereFieldInCell(0, paraIdx, controlIdx, 0, 0, 0, false, '', '', 'T11', true);
  const ctrl = createHwpCtrl({ wasm, doc });
  ctrl.PutFieldText('T11', '홍길동');
  assert.ok(ctrl.MoveToField('T11', true, true, false));
  assert.equal(ctrl.GetPos().pos, 8);
  for (const pos of [9, 10, 11, 19]) {
    assert.ok(run(ctrl, 'MoveRight'));
    assert.equal(ctrl.GetPos().pos, pos);
    assert.equal(ctrl.GetCurFieldName(), pos === 19 ? '' : 'T11');
  }
  assert.ok(run(ctrl, 'MoveLeft'));
  assert.equal(ctrl.GetPos().pos, 11);
  assert.equal(ctrl.GetCurFieldName(), 'T11');
  assert.ok(ctrl.MoveToField('T11', true, true, false));
  for (const pos of [9, 10, 11, 19]) {
    assert.ok(run(ctrl, 'MoveSelRight'));
    assert.equal(ctrl.GetSelectedPos().epos, pos);
  }
});
