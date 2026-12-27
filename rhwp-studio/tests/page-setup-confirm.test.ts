// 관계형·고정형. 구역별 용지의 정수 보존, 수정값과 저장 실패 안내 키를 검사한다.
// 주석 갱신 2026-12-27T15:30:07+09:00. 직전 파일 변경 2026-12-27T03:23:38+09:00 5a5d269688dcad202e6a023fc2cbced6074786f0.
// 2026-12-27 Node 6건 통과. 7개 여백에 빈칸·음수·범위 밖 값을 넣으면 쓰기 0회였다.
// 유효한 20.1 mm는 5,698 HWPUNIT로 기록됐고 나머지 여백은 원래 값을 유지했다.
// 모의 용지 입력에서 저장 함수의 인수를 검사하므로 쪽별 실루엣 측정은 적용하지 않는다.
// 보완본의 실행 근거는 mydocs/pr/assets/dragonnite1221-20261227/correction/README.md에 있다.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import { applyThroughRouter } from '../src/ui/dialog-apply.ts';
import { pageBodyViolation } from '../src/core/page-body-limits.ts';

// Browser-free check of PageSetupDialog.onConfirm(): the dialog must not write
// its rounded one-decimal preview back as a new paper size or margin.
const source = readFileSync(new URL('../src/ui/page-setup-dialog.ts', import.meta.url), 'utf8');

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

const HWPUNIT_PER_MM = 7200 / 25.4;
const hwpunitToMm = (hu: number) => Math.round(hu / HWPUNIT_PER_MM * 10) / 10;
const mmToHwpunit = (mm: number) => Math.round(mm * HWPUNIT_PER_MM);
const mm = (hu: number) => hwpunitToMm(hu).toFixed(1);

function loadDialogMethods() {
  const onConfirm = methodText('  protected onConfirm(): boolean {')
    .replace('  protected onConfirm(): boolean {', 'function onConfirm() {');
  const report = methodText('  private reportApplyFailure(): false {')
    .replace('  private reportApplyFailure(): false {', 'function reportApplyFailure() {');
  const stripped = stripTypeScriptTypes(
    `function __init() {\n${onConfirm}\n${report}\nreturn { onConfirm, reportApplyFailure };\n}`,
  );
  return new Function(
    'applyThroughRouter',
    'i18nText',
    'mmToHwpunit',
    'hwpunitToMm',
    'pageBodyViolation',
    'alert',
    `${stripped}\nreturn __init();`,
  )(
    applyThroughRouter,
    (key: string) => key,
    mmToHwpunit,
    hwpunitToMm,
    pageBodyViolation,
    () => {},
  ) as { onConfirm: Function; reportApplyFailure: Function };
}

const input = (value: string) => ({
  value,
  disabled: false,
  focused: false,
  get valueAsNumber() {
    return this.value === '' ? NaN : Number(this.value);
  },
  focus() {
    this.focused = true;
  },
});
const error = () => ({ hidden: true, textContent: '', focused: false, focus(this: { focused: boolean }) { this.focused = true; } });
const KEYS = ['marginLeft', 'marginRight', 'marginTop', 'marginBottom', 'marginHeader', 'marginFooter', 'marginGutter'] as const;

function fixture(failure: 'throw' | 'notok' | null = null) {
  const pageDef = {
    width: 59987, height: 84237, marginLeft: 6143, marginRight: 8504, marginTop: 4923, marginBottom: 4252,
    marginHeader: 4252, marginFooter: 4252, marginGutter: 0, landscape: false, binding: 0,
  };
  const saved: unknown[][] = [];
  const events: string[] = [];
  const alerts: string[] = [];
  const wasm = {
    setPageDef(sec: number, def: unknown) {
      if (failure === 'throw') throw new Error('Engine rejected change');
      if (failure === 'notok') return { ok: false };
      saved.push([sec, def]);
      return { ok: true };
    },
  };
  const methods = loadDialogMethods();
  const dialog: Record<string, unknown> = {
    sectionIdx: 1,
    pageDef,
    referenceWidth: pageDef.width,
    referenceHeight: pageDef.height,
    paperSelect: input('custom'),
    widthInput: input(mm(pageDef.width)),
    heightInput: input(mm(pageDef.height)),
    landscapeRadios: [{ checked: true }, { checked: false }],
    bindingRadios: [{ checked: true, value: '0' }],
    marginInputs: Object.fromEntries(KEYS.map(key => [key, input(mm(pageDef[key]))])),
    dimensionError: error(),
    marginError: error(),
    applyError: error(),
    services: undefined,
    eventBus: { emit: (name: string) => events.push(name) },
    wasm,
  };
  dialog.reportApplyFailure = methods.reportApplyFailure;
  const confirm = () => methods.onConfirm.call(dialog);
  return { dialog, pageDef, saved, events, alerts, confirm, methods };
}

test('confirming the rounded preview unchanged writes nothing', () => {
  const f = fixture();
  assert.notEqual(f.confirm(), false);
  assert.deepEqual(f.saved, []);
  assert.deepEqual(f.events, []);
});

test('editing one margin keeps every other exact value', () => {
  const f = fixture();
  (f.dialog.marginInputs as Record<string, ReturnType<typeof input>>).marginTop.value = '20.1';
  assert.notEqual(f.confirm(), false);
  assert.deepEqual(f.saved, [[1, { ...f.pageDef, marginTop: 5698 }]]);
  assert.deepEqual(f.events, ['document-changed']);
});

test('switching to landscape keeps the exact portrait-order dimensions', () => {
  const f = fixture();
  const d = f.dialog as {
    landscapeRadios: { checked: boolean }[];
    widthInput: ReturnType<typeof input>;
    heightInput: ReturnType<typeof input>;
  };
  d.landscapeRadios[0].checked = false;
  d.landscapeRadios[1].checked = true;
  [d.widthInput.value, d.heightInput.value] = [d.heightInput.value, d.widthInput.value];
  assert.notEqual(f.confirm(), false);
  assert.deepEqual(f.saved, [[1, { ...f.pageDef, landscape: true }]]);
});

test('invalid margins keep the dialog open without writing until the user enters zero', () => {
  for (const key of KEYS) {
    const f = fixture();
    const field = (f.dialog.marginInputs as Record<string, ReturnType<typeof input>>)[key];
    for (const value of ['', '-1', '-0.001', '1e20']) {
      field.value = value;
      field.focused = false;
      assert.equal(f.confirm(), false);
      assert.equal(field.focused, true);
      assert.equal(field.value, value);
      assert.equal((f.dialog.marginError as ReturnType<typeof error>).hidden, false);
      assert.deepEqual(f.saved, []);
      assert.deepEqual(f.events, []);
    }
    field.value = '0';
    assert.equal(f.confirm(), true);
    assert.equal((f.dialog.marginError as ReturnType<typeof error>).hidden, true);
    assert.deepEqual(f.saved, f.pageDef[key] === 0 ? [] : [[1, { ...f.pageDef, [key]: 0 }]]);
  }
});

test('invalid sizes, margins that leave no body and engine failures stay open', () => {
  const empty = fixture();
  (empty.dialog.widthInput as ReturnType<typeof input>).value = '';
  assert.equal(empty.confirm(), false);
  assert.equal((empty.dialog.widthInput as ReturnType<typeof input>).focused, true);
  assert.equal((empty.dialog.dimensionError as ReturnType<typeof error>).hidden, false);

  const tooWide = fixture();
  ((tooWide.dialog.marginInputs as Record<string, ReturnType<typeof input>>).marginLeft).value = '230';
  assert.equal(tooWide.confirm(), false);
  assert.notEqual(pageBodyViolation({ ...tooWide.pageDef, marginLeft: mmToHwpunit(230) }), null);

  for (const f of [empty, tooWide]) assert.deepEqual(f.saved, []);

  for (const failure of ['throw', 'notok'] as const) {
    const failing = fixture(failure);
    ((failing.dialog.marginInputs as Record<string, ReturnType<typeof input>>).marginTop).value = '20.1';
    assert.equal(failing.confirm(), false);
    assert.equal((failing.dialog.applyError as ReturnType<typeof error>).hidden, false);
    assert.equal((failing.dialog.applyError as ReturnType<typeof error>).textContent, 'dialog.pageSetup.onConfirm.message.apply');
    assert.deepEqual(failing.events, []);
  }
});

test('page setup commands both target the live section', () => {
  const file = readFileSync(new URL('../src/command/commands/file.ts', import.meta.url), 'utf8');
  const page = readFileSync(new URL('../src/command/commands/page.ts', import.meta.url), 'utf8');
  const helper = readFileSync(new URL('../src/command/open-page-setup.ts', import.meta.url), 'utf8');
  for (const commandFile of [file, page]) {
    assert.match(commandFile, /import \{ pageSetupSectionIndex \} from '\.\.\/open-page-setup'/);
    assert.match(commandFile, /new PageSetupDialog\(services\.wasm, services\.eventBus, sectionIndex, services\)\.show\(\)/);
  }
  assert.doesNotMatch(file, /new PageSetupDialog\(services\.wasm, services\.eventBus, 0, services\)/);
  assert.match(helper, /getInputHandler\(\)\?\.getPosition\(\)\.sectionIndex/);
  assert.doesNotMatch(source, /scopeSelect/);
});
