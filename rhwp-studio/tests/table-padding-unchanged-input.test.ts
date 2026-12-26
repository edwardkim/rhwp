import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import vm from 'node:vm';

// 안 여백은 0.1mm로 표시하므로 141HU 표시를 그대로 다시 바꾸면 142HU가 된다. 손대지 않은
// 여백은 원래 값으로 보내야 다른 속성만 고친 확인이 여백 편집으로 처리되지 않는다.
// 실제 대화상자의 채우기와 확인 메서드를 실행한다.

const SIDES = ['Left', 'Right', 'Top', 'Bottom'];
const noop = () => {};
const element = () => ({
  value: '', checked: false, disabled: false, readOnly: false, dataset: {},
  style: { removeProperty: noop }, classList: { add: noop, remove: noop, toggle: noop, contains: () => false },
});

function dialog(padding: Record<string, number>) {
  const text = readFileSync(new URL('../src/ui/table-cell-props-dialog.ts', import.meta.url), 'utf8')
    .replace(/^import\s[\s\S]*?\sfrom\s+['"][^'"]+['"];\s*$/gm, '');
  const source = stripTypeScriptTypes(text, { mode: 'transform' }).replace(/\bexport\s+/g, '');
  const C = vm.runInContext(`{${source};TableCellPropsDialog}`, vm.createContext({ ModalDialog: class {} }));
  const sides = () => Object.fromEntries(['left', 'right', 'top', 'bottom'].map(side => [side, element()]));
  const sent: Record<string, any> = {};
  const target = Object.assign(Object.create(C.prototype), {
    tableCtx: { sec: 0, ppi: 0, ci: 0 }, cellIdx: 0, mode: 'cell', services: undefined,
    cellProps: { width: 0, height: 0, applyInnerMargin: true, ...padding },
    tableProps: { cellSpacing: 0, ...padding },
    cellPaddingInputs: sides(), tablePaddingInputs: sides(), marginOuterInputs: sides(),
    cellVAlignBtns: [], cellTextDirBtns: [], captionPosBtns: [], wrapBtns: [], wrapValues: [],
    borderCellSpacingInput: undefined, bgNoneRadio: undefined,
    eventBus: { emit: noop },
    wasm: {
      setCellProperties: (...args: any[]) => { sent.cell = args[4]; },
      setTableProperties: (...args: any[]) => { sent.table = args[3]; },
    },
  });
  const d: any = new Proxy(target, { get(o, key) { return key in o ? o[key] : o[key] = element(); } });
  C.prototype.populateFields.call(d);
  return { d, confirm: () => { C.prototype.onConfirm.call(d); return sent; } };
}

const pick = (props: any) => Object.fromEntries(SIDES.map(side => [`padding${side}`, props[`padding${side}`]]));

test('여백을 고치지 않고 확인하면 원래 HWPUNIT을 보낸다', () => {
  // 실제로 쓰는 안 여백과, 0.1mm 표시로 되돌리면 다른 값이 되는 이웃 값.
  for (const hu of [0, 141, 142, 150, 510, 1417]) {
    const padding = Object.fromEntries(SIDES.map(side => [`padding${side}`, hu]));
    const sent = dialog(padding).confirm();
    assert.deepEqual(pick(sent.table), padding, `표 ${hu}HU`);
    assert.deepEqual(pick(sent.cell), padding, `셀 ${hu}HU`);
  }
});

test('고친 방향만 입력한 mm 값으로 보낸다', () => {
  const padding = { paddingLeft: 510, paddingRight: 510, paddingTop: 141, paddingBottom: 141 };
  const { d, confirm } = dialog(padding);
  d.tablePaddingInputs.top.value = '1.0';
  assert.deepEqual(pick(confirm().table), { ...padding, paddingTop: Math.round(7200 / 25.4) });
});
