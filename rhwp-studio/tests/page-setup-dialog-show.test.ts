// 관계형·고정형. 조회 결과에 따른 모달·포커스 전환과 오류 안내 키를 검사한다.
// 주석 갱신 2026-12-27T15:30:07+09:00. 직전 파일 변경 2026-12-27T03:12:52+09:00 21920e31455cb4bd3f9467b21bdbd9b875723489.
// 2026-12-27 Node 4건 통과. 조회 실패 시 모달을 열지 않고 안내 후 활성 편집기에만 포커스를 돌려줬다.
// Chrome 159 한국어·영어에서 경고 직후 F7으로 다시 열었다. 구역 읽기와 키 입력에 관한
// 검사이므로 문서의 쪽별 실루엣 측정은 적용하지 않는다.
// 보완본의 실행 근거는 mydocs/pr/assets/dragonnite1221-20261227/correction/README.md에 있다.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { restorePageSetupFocus } from '../src/command/open-page-setup.ts';

// PageSetupDialog.show() must read the current section before opening the
// dialog so a failed read shows a message instead of an empty dialog.
const source = readFileSync(new URL('../src/ui/page-setup-dialog.ts', import.meta.url), 'utf8');

function loadShow(): Function {
  const start = source.indexOf('  show(): void {');
  assert.notEqual(start, -1, 'PageSetupDialog.show() not found');
  const end = source.indexOf('\n  protected createBody', start);
  assert.notEqual(end, -1, 'PageSetupDialog.createBody() not found');
  const body = source
    .slice(start, end)
    .replace('  show(): void {', 'function show() {')
    .replace('super.show()', 'superShow()');
  return new Function('restorePageSetupFocus', 'alert', 'i18nText', 'console', 'superShow', `${body}\nreturn show;`);
}

type PageDef = { width: number };

function run(outcomes: (PageDef | null)[], active = true) {
  const focusAfter: number[] = [];
  const alerts: string[] = [];
  const opened: number[] = [];
  const populated: number[] = [];
  const reads: number[] = [];
  const pending = outcomes.slice();
  const createShow = loadShow();
  const show = createShow(
    restorePageSetupFocus,
    (message: string) => alerts.push(message),
    (key: string) => key,
    { warn() {} },
    () => opened.push(context.sectionIdx),
  );
  const context = {
    sectionIdx: 2,
    services: {
      getInputHandler: () => ({ isActive: () => active, focus: () => focusAfter.push(alerts.length) }),
    },
    pageDef: undefined as unknown,
    wasm: {
      getPageDef(index: number) {
        reads.push(index);
        const next = pending.shift();
        if (!next) throw new Error('section gone');
        return next;
      },
    },
    populateFields(this: { pageDef: unknown }) {
      populated.push((this.pageDef as PageDef).width);
    },
  };
  let escaped = 0;
  for (let i = 0; i < outcomes.length; i += 1) {
    try {
      show.call(context);
    } catch {
      escaped += 1;
    }
  }
  return { alerts, opened, populated, reads, escaped, focusAfter };
}

test('successful read opens the dialog and fills fields once', () => {
  const result = run([{ width: 62000 }]);
  assert.equal(result.escaped, 0);
  assert.deepEqual(result.reads, [2]);
  assert.deepEqual(result.alerts, []);
  assert.deepEqual(result.focusAfter, []);
  assert.deepEqual(result.opened, [2]);
  assert.deepEqual(result.populated, [62000]);
});

test('failed read explains the failure and does not open an empty dialog', () => {
  const result = run([null]);
  assert.equal(result.escaped, 0);
  assert.deepEqual(result.reads, [2]);
  assert.deepEqual(result.alerts, ['dialog.pageSetup.show.message']);
  assert.deepEqual(result.focusAfter, [1]);
  assert.deepEqual(result.opened, []);
  assert.deepEqual(result.populated, []);
});

test('retrying after a failed read opens the dialog when the section is readable', () => {
  const result = run([null, { width: 59528 }]);
  assert.equal(result.escaped, 0);
  assert.deepEqual(result.reads, [2, 2]);
  assert.deepEqual(result.alerts, ['dialog.pageSetup.show.message']);
  assert.deepEqual(result.opened, [2]);
  assert.deepEqual(result.populated, [59528]);
});

test('a failed read leaves an inactive editor unfocused', () => {
  const result = run([null], false);
  assert.equal(result.escaped, 0);
  assert.deepEqual(result.focusAfter, []);
});
