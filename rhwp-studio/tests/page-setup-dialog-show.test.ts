import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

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
  return new Function('alert', 'i18nText', 'console', 'superShow', `${body}\nreturn show;`);
}

type PageDef = { width: number };

function run(outcomes: (PageDef | null)[]) {
  const alerts: string[] = [];
  const opened: number[] = [];
  const populated: number[] = [];
  const reads: number[] = [];
  const pending = outcomes.slice();
  const createShow = loadShow();
  const show = createShow(
    (message: string) => alerts.push(message),
    (key: string) => key,
    { warn() {} },
    () => opened.push(context.sectionIdx),
  );
  const context = {
    sectionIdx: 2,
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
  return { alerts, opened, populated, reads, escaped };
}

test('successful read opens the dialog and fills fields once', () => {
  const result = run([{ width: 62000 }]);
  assert.equal(result.escaped, 0);
  assert.deepEqual(result.reads, [2]);
  assert.deepEqual(result.alerts, []);
  assert.deepEqual(result.opened, [2]);
  assert.deepEqual(result.populated, [62000]);
});

test('failed read explains the failure and does not open an empty dialog', () => {
  const result = run([null]);
  assert.equal(result.escaped, 0);
  assert.deepEqual(result.reads, [2]);
  assert.deepEqual(result.alerts, ['dialog.pageSetup.show.message']);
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
