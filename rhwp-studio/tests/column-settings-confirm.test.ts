// 관계형·고정형. 단 간격 원본과 쓰기 인수를 대조하고 실패 시 안내 문구의 키를 확인한다.
// 주석 갱신 2026-12-27T15:26:51+09:00. 직전 파일 변경 2026-12-27T14:23:05+09:00 a80c54dc80a83e9e0d251682ba0ca5054c557055.
// 2026-12-27에 Node 검사 5건을 통과했다. 2,288 HWPUNIT가 8.1 mm로 표시될 때 그대로 확인하면
// 쓰기 0회였고, 단 수만 3으로 바꾸면 원래 간격을 전달했다. 입력 또는 적용 실패 시 창을 유지했다.
// 모의 엔진과 대화상자의 호출을 검사하므로 문서의 쪽별 실루엣 측정은 적용하지 않는다.
// 브라우저 대조 결과는 mydocs/pr/assets/dragonnite1221-20261227/studio.tsv의 10931 행에 있다.
// 보완본의 실행 근거는 mydocs/pr/assets/dragonnite1221-20261227/correction/README.md에 있다.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { applyThroughRouter } from '../src/ui/dialog-apply.ts';

// Browser-free check of ColumnSettingsDialog.onConfirm(): the dialog must not
// round-trip the stored column spacing through its one-decimal display, and it
// must keep the dialog open (with a message) when the input cannot be applied.
const source = readFileSync(new URL('../src/ui/column-settings-dialog.ts', import.meta.url), 'utf8');

const APPLY_ERROR_KEY = 'dialog.columnSettings.onConfirm.message.apply';
const HWPUNIT_PER_MM = 7200 / 25.4;
const hwpunitToMm = (hu: number) => Math.round(hu / HWPUNIT_PER_MM * 10) / 10;
const mmToHwpunit = (mm: number) => Math.round(mm * HWPUNIT_PER_MM);

function methodText(marker: string): string {
  const start = source.indexOf(marker);
  assert.notEqual(start, -1, `method not found: ${marker}`);
  let depth = 0;
  for (let i = source.indexOf('{', start); i < source.length; i += 1) {
    const ch = source[i];
    if (ch === "'" || ch === '"' || ch === '`') {
      const quote = ch;
      i += 1;
      while (i < source.length && source[i] !== quote) {
        if (source[i] === '\\') i += 1;
        i += 1;
      }
      continue;
    }
    if (ch === '{') depth += 1;
    if (ch === '}') {
      depth -= 1;
      if (depth === 0) return source.slice(start, i + 1);
    }
  }
  throw new Error(`unbalanced method: ${marker}`);
}

function loadOnConfirm(): Function {
  const marker = '  protected onConfirm(): boolean {';
  const method = methodText(marker).replace(marker, 'function onConfirm() {');
  return new Function('applyThroughRouter', 't', 'hwpunitToMm', 'mmToHwpunit', `${method}\nreturn onConfirm;`)(
    applyThroughRouter,
    (key: string) => key,
    hwpunitToMm,
    mmToHwpunit,
  );
}

const field = (value: unknown) => ({
  value: String(value),
  checked: false,
  focused: false,
  get valueAsNumber() {
    return this.value === '' ? NaN : Number(this.value);
  },
  focus() {
    this.focused = true;
  },
});

type ColumnDef = { columnCount: number; columnType: number; sameWidth: boolean; spacing: number };

function fixture(
  def: ColumnDef = { columnCount: 2, columnType: 0, sameWidth: true, spacing: 2288 },
  fail = false,
) {
  const calls: unknown[][] = [];
  const events: string[] = [];
  const wasm = {
    setColumnDef(...args: unknown[]) {
      if (fail) throw new Error('rejected');
      calls.push(args);
    },
  };
  const dialog = {
    sectionIdx: 0,
    services: undefined,
    eventBus: { emit: (name: string) => events.push(name) },
    wasm,
    original: def as ColumnDef | null,
    feedback: { textContent: '' },
    countInput: field(Math.max(def.columnCount, 1)),
    typeSelect: field(def.columnType),
    sameWidthCheck: { checked: def.sameWidth, focused: false, focus(this: { focused: boolean }) { this.focused = true; } },
    // populateFields shows the gap rounded to 0.1 mm (2288 HU -> 8.1 mm).
    spacingInput: field(hwpunitToMm(def.spacing)),
    reportApplyFailure(this: { feedback: { textContent: string } }): false {
      this.feedback.textContent = APPLY_ERROR_KEY;
      return false;
    },
  };
  const onConfirm = loadOnConfirm();
  return { dialog, calls, events, confirm: () => onConfirm.call(dialog) };
}

test('confirming without edits writes nothing', () => {
  const f = fixture();
  assert.equal(f.confirm(), true);
  assert.deepEqual(f.calls, []);
  assert.deepEqual(f.events, []);
});

test('changing only the column count keeps the exact stored gap', () => {
  const f = fixture();
  f.dialog.countInput.value = '3';
  assert.equal(f.confirm(), true);
  assert.deepEqual(f.calls, [[0, 3, 0, 1, 2288]]);
  assert.deepEqual(f.events, ['document-changed']);
});

test('fractional count, negative gap and failed reads keep the dialog open', () => {
  const fractional = fixture();
  fractional.dialog.countInput.value = '2.5';
  assert.equal(fractional.confirm(), false);
  assert.equal(fractional.dialog.feedback.textContent, 'dialog.columnSettings.onConfirm.message.count');
  assert.equal(fractional.dialog.countInput.focused, true);

  const negative = fixture({ columnCount: 2, columnType: 0, sameWidth: true, spacing: 0 });
  negative.dialog.countInput.value = '3';
  negative.dialog.spacingInput.value = '-0.001';
  assert.equal(negative.confirm(), false);
  assert.equal(negative.dialog.feedback.textContent, 'dialog.columnSettings.onConfirm.message.spacing');

  const unread = fixture();
  unread.dialog.original = null;
  assert.equal(unread.confirm(), false);

  for (const f of [fractional, negative, unread]) assert.deepEqual(f.calls, []);
});

test('unequal widths without width inputs and engine errors are reported, not applied', () => {
  const unequal = fixture();
  unequal.dialog.sameWidthCheck.checked = false;
  assert.equal(unequal.confirm(), false);
  assert.equal(unequal.dialog.sameWidthCheck.focused, true);
  assert.equal(unequal.dialog.feedback.textContent, 'dialog.columnSettings.onConfirm.message.widths');
  assert.deepEqual(unequal.calls, []);

  const failing = fixture(undefined, true);
  failing.dialog.countInput.value = '3';
  assert.equal(failing.confirm(), false);
  assert.equal(failing.dialog.feedback.textContent, 'dialog.columnSettings.onConfirm.message.apply');
  assert.deepEqual(failing.events, []);
});

test('failure messages use the shared i18n keys', () => {
  assert.match(source, /this\.feedback\.textContent = t\('dialog\.columnSettings\.populateFields\.message'\)/);
  const report = source.slice(source.indexOf('private reportApplyFailure(): false {'));
  assert.ok(report.includes(`this.feedback.textContent = t('${APPLY_ERROR_KEY}')`));
  assert.match(report, /return false;/);
});
