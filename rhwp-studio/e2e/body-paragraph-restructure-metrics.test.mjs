/**
 * E2E 테스트 — 본문 Enter·문단 합치기는 글자 폭 요청을 위해 문서 전체를 다시 조회하지 않는다
 *
 * 검증 항목:
 * 1. Enter, 문단 처음의 Backspace, 문단 끝의 Delete 뒤에 collectCanvasMetricRequests 를 부르지 않고
 *    나뉘거나 합쳐진 문단만 확인한다 (종전에는 편집마다 문서의 모든 문단을 다시 조회했다)
 * 2. 탭이 든 문단처럼 확인만으로 부족한 문단을 나누면 종전처럼 문서 전체를 조회한다
 * 3. 표 칸 안 Enter 는 이 경로에 들어가지 않는다
 * 4. 문단 글자·캐럿·실행 취소/다시 실행과 HWP·HWPX 저장 → 다시 열기 → 재저장 → 다시 열기 결과가 맞다
 */

import { runTest, createNewDocument, clickEditArea, moveCursorTo, assert } from './helpers.mjs';

process.env.VITE_URL = process.env.VITE_URL || 'http://localhost:7700';

const settle = (page, ms = 600) => page.evaluate((delay) => new Promise(r => setTimeout(r, delay)), ms);

const recordQueries = (page) => page.evaluate(() => {
  const proto = Object.getPrototypeOf(window.__wasm.doc);
  window.__metricQueries = [];
  const collect = proto.collectCanvasMetricRequests;
  proto.collectCanvasMetricRequests = function (...args) {
    window.__metricQueries.push('document');
    return collect.apply(this, args);
  };
  const cover = proto.canvasMetricsCoverBodyParagraph;
  proto.canvasMetricsCoverBodyParagraph = function (...args) {
    window.__metricQueries.push(args[3]);
    return cover.apply(this, args);
  };
});

const readState = (page) => page.evaluate(() => {
  const wasm = window.__wasm;
  const { paragraphIndex, charOffset } = window.__inputHandler.cursor.getPosition();
  return {
    text: Array.from({ length: wasm.getParagraphCount(0) }, (_, para) =>
      wasm.getTextRange(0, para, 0, wasm.getParagraphLength(0, para))),
    caret: [paragraphIndex, charOffset],
  };
});

const readSaved = (page) => page.evaluate(() => {
  const wasm = window.__wasm;
  const read = () => Array.from({ length: wasm.getParagraphCount(0) }, (_, para) =>
    wasm.getTextRange(0, para, 0, wasm.getParagraphLength(0, para)));
  const results = [];
  for (const [format, bytes] of [['hwp', wasm.exportHwp()], ['hwpx', wasm.exportHwpx()]]) {
    wasm.loadDocument(bytes, 'restructure.' + format);
    results.push([format + ' 다시 열기', read()]);
    const resaved = format === 'hwp' ? wasm.exportHwp() : wasm.exportHwpx();
    wasm.loadDocument(resaved, 'restructure-resaved.' + format);
    results.push([format + ' 재저장 후 다시 열기', read()]);
  }
  return results;
});

runTest('본문 Enter·문단 합치기의 글자 폭 조회', async ({ page }) => {
  const same = (actual, expected) => JSON.stringify(actual) === JSON.stringify(expected);
  await createNewDocument(page);
  // 첫 실행 안내가 떠 있으면 모달이 키 전파를 막는다 — 정상 경로로 닫는다.
  await page.evaluate(() => document.querySelector('.modal-overlay .dialog-btn-primary')?.click());
  await settle(page);
  await clickEditArea(page);
  // 첫 문단은 구역 정의를 가져 언제나 문서 전체를 조회한다. 그 뒤 문단에서 검사한다.
  for (const [index, line] of ['First', 'Alpha Bravo', 'Charlie'].entries()) {
    if (index > 0) await page.keyboard.press('Enter');
    await page.keyboard.type(line, { delay: 10 });
  }
  await settle(page);
  await recordQueries(page);

  /** 편집 한 번의 조회 기록. 입력이 멎은 뒤(300ms)의 재선택까지 포함한다. */
  const edit = async (action) => {
    await page.evaluate(() => { window.__metricQueries.length = 0; });
    await action();
    await settle(page);
    return { queries: await page.evaluate(() => window.__metricQueries.slice()), ...await readState(page) };
  };
  const chord = async (key, shift = false) => {
    await page.keyboard.down('Control');
    if (shift) await page.keyboard.down('Shift');
    await page.keyboard.press(key);
    if (shift) await page.keyboard.up('Shift');
    await page.keyboard.up('Control');
  };
  const onlyChecks = (queries, paragraphs) => queries.length > 0 && queries.every(query => paragraphs.includes(query))
    && paragraphs.every(paragraph => queries.includes(paragraph));

  // ── TC1: 나누기·합치기는 결과 문단만 확인한다 ──
  await moveCursorTo(page, 0, 1, 5);
  const split = await edit(() => page.keyboard.press('Enter'));
  assert(onlyChecks(split.queries, [1, 2]), `TC1: Enter 는 나뉜 두 문단만 확인 (${JSON.stringify(split.queries)})`);
  assert(same(split.text, ['First', 'Alpha', ' Bravo', 'Charlie']) && same(split.caret, [2, 0]),
    `TC1: Enter 결과 (${JSON.stringify([split.text, split.caret])})`);
  const joined = await edit(() => page.keyboard.press('Backspace'));
  assert(onlyChecks(joined.queries, [1]), `TC1: Backspace 합치기는 합쳐진 문단만 확인 (${JSON.stringify(joined.queries)})`);
  assert(same(joined.text, ['First', 'Alpha Bravo', 'Charlie']) && same(joined.caret, [1, 5]),
    `TC1: Backspace 결과 (${JSON.stringify([joined.text, joined.caret])})`);
  await page.keyboard.press('End');
  const joinedNext = await edit(() => page.keyboard.press('Delete'));
  assert(onlyChecks(joinedNext.queries, [1]), `TC1: Delete 합치기는 합쳐진 문단만 확인 (${JSON.stringify(joinedNext.queries)})`);
  assert(same(joinedNext.text, ['First', 'Alpha BravoCharlie']) && same(joinedNext.caret, [1, 11]),
    `TC1: Delete 결과 (${JSON.stringify([joinedNext.text, joinedNext.caret])})`);

  // ── TC2: 실행 취소·다시 실행 ──
  const undone = await edit(() => chord('z'));
  assert(same(undone.text, ['First', 'Alpha Bravo', 'Charlie']), `TC2: 실행 취소 (${JSON.stringify(undone.text)})`);
  const redone = await edit(() => chord('z', true));
  assert(same(redone.text, ['First', 'Alpha BravoCharlie']), `TC2: 다시 실행 (${JSON.stringify(redone.text)})`);

  // ── TC3: 확인만으로 부족한 문단은 문서 전체를 조회한다 ──
  await moveCursorTo(page, 0, 1, 11);
  await page.keyboard.press('Tab');
  await settle(page);
  const splitTab = await edit(() => page.keyboard.press('Enter'));
  assert(splitTab.queries.includes('document'), `TC3: 탭이 든 문단의 Enter 는 문서 전체 조회 (${JSON.stringify(splitTab.queries)})`);
  assert(same(splitTab.text, ['First', 'Alpha Bravo\t', 'Charlie']), `TC3: 탭 문단 Enter 결과 (${JSON.stringify(splitTab.text)})`);

  // ── TC4: 저장 → 다시 열기 → 재저장 → 다시 열기 ──
  for (const [step, text] of await readSaved(page)) {
    assert(same(text, splitTab.text), `TC4: ${step} 뒤에도 문단 유지 (${JSON.stringify(text)})`);
  }

  // ── TC5: 표 칸 안 Enter 는 본문 문단 확인으로 대신하지 않는다 ──
  await createNewDocument(page);
  await settle(page);
  const cellSplit = await edit(() => page.evaluate(() => {
    const handler = window.__inputHandler;
    const { paraIdx, controlIdx } = window.__wasm.createTable(0, 0, 0, 1, 1);
    handler.cursor.moveTo({
      sectionIndex: 0, paragraphIndex: 0, charOffset: 0,
      parentParaIndex: paraIdx, controlIndex: controlIdx, cellIndex: 0, cellParaIndex: 0,
    });
    handler.focus();
  }).then(() => page.evaluate(() => { window.__metricQueries.length = 0; })).then(() => page.keyboard.press('Enter')));
  assert(cellSplit.queries.length > 0 && cellSplit.queries.every(query => query === 'document'),
    `TC5: 표 칸 Enter 는 종전대로 문서 전체 조회 (${JSON.stringify(cellSplit.queries)})`);
});
