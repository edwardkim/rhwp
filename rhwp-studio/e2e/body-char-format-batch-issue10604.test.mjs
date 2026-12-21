/**
 * E2E 테스트 — 본문 여러 문단의 글자 서식은 조판을 한 번으로 묶는다 (#10604)
 *
 * 검증 항목:
 * 1. 본문 여러 문단을 선택하고 굵게를 걸면 엔진 호출이 beginBatch ~ endBatch 한 번에 묶인다
 *    (종전에는 셀 안 선택만 묶어, 본문은 문단마다 구역 전체를 다시 조판했다)
 * 2. 실행 취소·다시 실행도 한 번으로 묶이고 글자 서식이 문단마다 되돌아간다
 * 3. 본문 문단 하나의 서식은 종전대로 묶지 않고 적용한다
 * 4. 글자·쪽 수는 그대로이고, 건 서식은 HWP·HWPX 로 저장 → 다시 열기 → 재저장 → 다시 열기 뒤에도 남는다
 */

import { runTest, createNewDocument, clickEditArea, moveCursorTo, assert } from './helpers.mjs';

process.env.VITE_URL = process.env.VITE_URL || 'http://localhost:7700';

const LINES = ['Alpha one', 'Bravo two', 'Charlie three', 'Delta four', 'Echo five'];
const MUTATIONS = ['applyCharFormat', 'setCharShapeRuns'];

const settle = (page, ms = 300) => page.evaluate((delay) => new Promise(r => setTimeout(r, delay)), ms);

/** 엔진의 batch·글자 서식 호출 순서를 기록한다. */
const recordEngineCalls = (page) => page.evaluate((names) => {
  const proto = Object.getPrototypeOf(window.__wasm.doc);
  window.__engineCalls = [];
  for (const name of names) {
    const original = proto[name];
    proto[name] = function (...args) {
      window.__engineCalls.push(name);
      return original.apply(this, args);
    };
  }
}, ['beginBatch', 'endBatch', ...MUTATIONS]);

const takeEngineCalls = (page) => page.evaluate(() => window.__engineCalls.splice(0));

const readDocument = (page, count) => page.evaluate((count) => {
  const wasm = window.__wasm;
  return {
    pages: wasm.pageCount,
    text: Array.from({ length: count }, (_, para) => wasm.getTextRange(0, para, 0, wasm.getParagraphLength(0, para))),
    bold: Array.from({ length: count }, (_, para) => wasm.getCharPropertiesAt(0, para, 0).bold === true),
  };
}, count);

const readSavedBold = (page, count) => page.evaluate((count) => {
  const wasm = window.__wasm;
  const read = () => Array.from({ length: count }, (_, para) => wasm.getCharPropertiesAt(0, para, 0).bold === true);
  const results = [];
  for (const [format, bytes] of [['hwp', wasm.exportHwp()], ['hwpx', wasm.exportHwpx()]]) {
    wasm.loadDocument(bytes, 'char-format-batch.' + format);
    results.push([format + ' 다시 열기', read()]);
    const resaved = format === 'hwp' ? wasm.exportHwp() : wasm.exportHwpx();
    wasm.loadDocument(resaved, 'char-format-batch-resaved.' + format);
    results.push([format + ' 재저장 후 다시 열기', read()]);
  }
  return results;
}, count);

const chord = async (page, key, { shift = false } = {}) => {
  await page.keyboard.down('Control');
  if (shift) await page.keyboard.down('Shift');
  await page.keyboard.press(key);
  if (shift) await page.keyboard.up('Shift');
  await page.keyboard.up('Control');
  await settle(page);
};

/** 한 번의 batch 안에서만 문단 수만큼 글자 서식을 바꿨는지 본다. */
const isSingleBatch = (calls, count) => calls.length === count + 2
  && calls[0] === 'beginBatch' && calls.at(-1) === 'endBatch'
  && calls.slice(1, -1).every(name => MUTATIONS.includes(name));

runTest('본문 여러 문단의 글자 서식 batch (#10604)', async ({ page }) => {
  const count = LINES.length;
  const all = (value) => LINES.map(() => value);
  await createNewDocument(page);
  // 첫 실행 안내가 떠 있으면 모달이 키 전파를 막는다 — 정상 경로로 닫는다.
  await page.evaluate(() => document.querySelector('.modal-overlay .dialog-btn-primary')?.click());
  await settle(page);
  await clickEditArea(page);
  for (const [index, line] of LINES.entries()) {
    if (index > 0) await page.keyboard.press('Enter');
    await page.keyboard.type(line, { delay: 10 });
  }
  await settle(page);
  const typed = await readDocument(page, count);
  assert(JSON.stringify(typed.text) === JSON.stringify(LINES) && typed.bold.every(bold => !bold),
    `준비: 본문 ${count}문단 입력 (${JSON.stringify(typed)})`);
  await recordEngineCalls(page);

  // ── TC1: 여러 문단에 굵게 — batch 한 번 ──
  await chord(page, 'a');
  await takeEngineCalls(page);
  await chord(page, 'b');
  const applyCalls = await takeEngineCalls(page);
  assert(isSingleBatch(applyCalls, count),
    `TC1: 굵게는 beginBatch ~ endBatch 한 번에 ${count}문단을 건다 (${JSON.stringify(applyCalls)})`);
  const applied = await readDocument(page, count);
  assert(JSON.stringify(applied.bold) === JSON.stringify(all(true)), `TC1: 모든 문단이 굵게 (${JSON.stringify(applied.bold)})`);
  assert(JSON.stringify(applied.text) === JSON.stringify(LINES) && applied.pages === typed.pages,
    `TC1: 글자·쪽 수 유지 (${JSON.stringify(applied)})`);

  // ── TC2: 실행 취소·다시 실행 — 각각 batch 한 번 ──
  await chord(page, 'z');
  const undoCalls = await takeEngineCalls(page);
  assert(isSingleBatch(undoCalls, count), `TC2: 실행 취소도 batch 한 번 (${JSON.stringify(undoCalls)})`);
  const undone = await readDocument(page, count);
  assert(JSON.stringify(undone.bold) === JSON.stringify(all(false)), `TC2: 실행 취소 — 굵게 해제 (${JSON.stringify(undone.bold)})`);
  await chord(page, 'z', { shift: true });
  const redoCalls = await takeEngineCalls(page);
  assert(isSingleBatch(redoCalls, count), `TC2: 다시 실행도 batch 한 번 (${JSON.stringify(redoCalls)})`);
  const redone = await readDocument(page, count);
  assert(JSON.stringify(redone.bold) === JSON.stringify(all(true)), `TC2: 다시 실행 — 굵게 복원 (${JSON.stringify(redone.bold)})`);

  // ── TC3: 문단 하나의 서식은 종전대로 batch 없이 ──
  await moveCursorTo(page, 0, 1, 0);
  await page.keyboard.down('Shift');
  await page.keyboard.press('End');
  await page.keyboard.up('Shift');
  await settle(page);
  await takeEngineCalls(page);
  await chord(page, 'b');
  const singleCalls = await takeEngineCalls(page);
  assert(JSON.stringify(singleCalls) === JSON.stringify(['applyCharFormat']),
    `TC3: 문단 하나는 batch 없이 한 번 (${JSON.stringify(singleCalls)})`);
  const expected = all(true);
  expected[1] = false;
  const single = await readDocument(page, count);
  assert(JSON.stringify(single.bold) === JSON.stringify(expected), `TC3: 둘째 문단만 굵게 해제 (${JSON.stringify(single.bold)})`);
  assert(JSON.stringify(single.text) === JSON.stringify(LINES) && single.pages === typed.pages,
    `TC3: 글자·쪽 수 유지 (${JSON.stringify(single)})`);

  // ── TC4: HWP·HWPX 저장 → 다시 열기 → 재저장 → 다시 열기 ──
  for (const [step, bold] of await readSavedBold(page, count)) {
    assert(JSON.stringify(bold) === JSON.stringify(expected), `TC4: ${step} 뒤에도 서식 유지 (${JSON.stringify(bold)})`);
  }
});
