/**
 * E2E 테스트 — 긴 본문 선택의 음영은 보이는 쪽 주변만 계산한다
 *
 * 검증 항목:
 * 1. Ctrl+A 와 긴 Shift 선택이 보이는 쪽 주변 문단만 조회한다 (종전에는 바뀔 때마다 선택 전체를 조회했다)
 * 2. 스크롤·쪽 건너뛰기·배율·두 쪽 보기 뒤에도 보이는 쪽의 음영이 선택 전체를 조회한 결과와 같다
 * 3. 이미 그린 범위 안의 스크롤은 다시 조회하지 않고, 해제한 선택은 스크롤해도 되살아나지 않는다
 * 4. 표가 다음 쪽으로 밀려 뒤 문단이 앞 쪽을 먼저 채운 문서에서도 음영이 빠지지 않는다
 * 5. 표 상자는 그 표가 놓인 쪽에서만 찾는다 (종전에는 표마다 첫 쪽부터 찾아, 번호가 같은 다른 표를 앞 쪽에 칠하기도 했다)
 *    바깥 표가 덮는 안쪽 표는 겹쳐 칠하지 않는다
 * 6. 선택 자체는 그대로다 — 복사·지우기·실행 취소는 화면 밖을 포함한 선택 전체에 적용된다
 */

import { runTest, createNewDocument, loadHwpFile, clickEditArea, moveCursorTo, assert } from './helpers.mjs';

process.env.VITE_URL = process.env.VITE_URL || 'http://localhost:7700';

const PARAGRAPHS = 900;
const settle = (page, ms = 300) => page.evaluate((delay) => new Promise(r => setTimeout(r, delay)), ms);

const recordQueries = (page) => page.evaluate(() => {
  const proto = Object.getPrototypeOf(window.__wasm.doc);
  window.__selectionQueries = [];
  const query = window.__selectionQuery = proto.getSelectionRects;
  proto.getSelectionRects = function (...args) {
    window.__selectionQueries.push([args[1], args[3]]);
    return query.apply(this, args);
  };
});
const takeQueries = (page) => page.evaluate(() => window.__selectionQueries.splice(0));

const scrollToPage = async (page, target, offset = 0) => {
  await page.evaluate((p, dy) => {
    const ih = window.__inputHandler;
    ih.viewportManager.setScrollTop(ih.virtualScroll.getPageOffset(p) + dy);
  }, target, offset);
  await settle(page);
};

/** 화면의 음영을 쪽별로 나눠, 선택 전체를 조회한 결과와 비교한다. */
const readState = (page) => page.evaluate(() => {
  const ih = window.__inputHandler;
  const wasm = window.__wasm;
  const content = document.getElementById('scroll-content');
  const zoom = ih.viewportManager.getZoom();
  const { width, height } = ih.viewportManager.getViewportSize();
  const visible = ih.virtualScroll.getVisiblePages(
    ih.viewportManager.getScrollY(), height, ih.viewportManager.getScrollX(), width);
  const selection = ih.cursor.getSelectionOrdered();
  const rects = selection ? JSON.parse(window.__selectionQuery.call(wasm.doc, selection.start.sectionIndex,
    selection.start.paragraphIndex, selection.start.charOffset,
    selection.end.paragraphIndex, selection.end.charOffset)) : [];
  // Chrome 은 style 값을 유효숫자 6자리로 돌려주므로 긴 문서의 아래쪽에서는 1px 미만의 차이가 난다.
  const near = (a, b) => a.every((v, i) => Math.abs(v - b[i]) < 1);
  const painted = [...content.querySelectorAll('.selection-highlight')].filter(el => el.style.display !== 'none')
    .map(el => ['left', 'top', 'width', 'height'].map(k => parseFloat(el.style[k])));
  const project = (r) => [
    ih.virtualScroll.getPageLeftResolved(r.pageIndex, content.clientWidth) + r.x * zoom,
    ih.virtualScroll.getPageOffset(r.pageIndex) + r.y * zoom, r.width * zoom, r.height * zoom,
  ];
  const onScreen = rects.filter(r => visible.includes(r.pageIndex)).map(project);
  const all = rects.map(project);
  return {
    visible, pages: wasm.pageCount, painted: painted.length, total: rects.length, onScreen: onScreen.length,
    missing: onScreen.filter(r => !painted.some(p => near(p, r))).length,
    stray: painted.filter(p => !all.some(r => near(p, r))).length,
    selection: selection && [selection.start.paragraphIndex, selection.start.charOffset,
      selection.end.paragraphIndex, selection.end.charOffset],
  };
});

runTest('긴 본문 선택의 음영 계산 범위', async ({ page }) => {
  const same = (actual, expected) => JSON.stringify(actual) === JSON.stringify(expected);
  const checkPaint = (s, label) => assert(s.onScreen > 0 && s.missing === 0 && s.stray === 0,
    `${label}: 보이는 쪽의 음영이 선택 전체를 조회한 결과와 같다 — ${JSON.stringify(s)}`);
  const narrow = (queries) => queries.every(([from, to]) => to - from < PARAGRAPHS / 2);

  await createNewDocument(page);
  await clickEditArea(page);
  const text = Array.from({ length: PARAGRAPHS }, (_, i) => `P${String(i).padStart(3, '0')} 긴 선택`).join('\n');
  await page.evaluate((value) => {
    const clipboardData = new DataTransfer();
    clipboardData.setData('text/plain', value);
    window.__inputHandler.textarea.dispatchEvent(
      new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
  }, text);
  await page.waitForFunction((n) => window.__wasm.getParagraphCount(0) === n
    && window.__inputHandler.virtualScroll.pageCount === window.__wasm.pageCount, { timeout: 30_000 }, PARAGRAPHS);
  await settle(page, 1000);
  await recordQueries(page);
  const pages = await page.evaluate(() => window.__wasm.pageCount);
  assert(pages > 12, `여러 쪽 문서 — ${pages}쪽`);

  // 1. 전체 선택
  await moveCursorTo(page, 0, 0, 0);
  await scrollToPage(page, 0);
  await takeQueries(page);
  await page.keyboard.down('Control');
  await page.keyboard.press('a');
  await page.keyboard.up('Control');
  await settle(page);
  let queries = await takeQueries(page);
  assert(queries.length > 0 && narrow(queries), `전체 선택: 주변 문단만 조회 — ${JSON.stringify(queries)}`);
  const all = await readState(page);
  checkPaint(all, '전체 선택');
  assert(all.painted < all.total / 2, `전체 선택: 화면 밖 음영을 만들지 않음 — ${all.painted}/${all.total}`);

  // 2. 스크롤
  const middle = Math.floor(pages / 2);
  for (const target of [middle, pages - 1, middle, 0]) {
    await scrollToPage(page, target);
    queries = await takeQueries(page);
    assert(queries.length > 0 && narrow(queries), `${target + 1}쪽으로 이동: 주변 문단만 다시 조회 — ${JSON.stringify(queries)}`);
    const moved = await readState(page);
    checkPaint(moved, `${target + 1}쪽으로 이동`);
    assert(same(moved.selection, all.selection), `${target + 1}쪽으로 이동: 선택 유지`);
  }
  await scrollToPage(page, middle);
  await takeQueries(page);
  await scrollToPage(page, middle, 40);
  assert(same(await takeQueries(page), []), '이미 그린 범위 안의 스크롤은 다시 조회하지 않음');
  checkPaint(await readState(page), '작은 스크롤');
  for (let step = 1; step <= 6; step++) {
    await scrollToPage(page, middle, step * 700);
    checkPaint(await readState(page), `이어서 스크롤 ${step}`);
  }

  // 3. 배율·쪽 배치
  for (const zoom of [0.4, 1.5, 1]) {
    await page.evaluate((z) => window.__inputHandler.viewportManager.setZoom(z), zoom);
    await settle(page);
    checkPaint(await readState(page), `배율 ${zoom}`);
  }
  for (const kind of ['double', 'single']) {
    await page.evaluate((k) => window.__eventBus.emit('page-view-settings-changed', {
      arrangement: { kind: k }, pageMovement: { direction: 'vertical', wheelHorizontal: false },
    }), kind);
    await settle(page);
    checkPaint(await readState(page), `쪽 배치 ${kind}`);
    await scrollToPage(page, 3);
    checkPaint(await readState(page), `쪽 배치 ${kind} 스크롤`);
  }

  // 4. 복사·지우기·실행 취소는 선택 전체에 적용
  const copied = await page.evaluate(() => {
    const clipboardData = new DataTransfer();
    window.__inputHandler.textarea.dispatchEvent(
      new ClipboardEvent('copy', { clipboardData, bubbles: true, cancelable: true }));
    return clipboardData.getData('text/plain');
  });
  assert(same(copied.trim().split(/\r?\n/), text.split('\n')), '복사: 화면 밖을 포함한 선택 전체');
  await page.keyboard.press('Backspace');
  await page.waitForFunction(() => window.__wasm.getParagraphCount(0) === 1);
  await settle(page, 800);
  assert(await page.evaluate(() => window.__wasm.getParagraphLength(0, 0)) === 0, '지우기: 선택 전체');
  await page.keyboard.down('Control');
  await page.keyboard.press('z');
  await page.keyboard.up('Control');
  await page.waitForFunction((n) => window.__wasm.getParagraphCount(0) === n
    && window.__inputHandler.virtualScroll.pageCount === window.__wasm.pageCount, { timeout: 30_000 }, PARAGRAPHS);
  await settle(page, 1000);
  const restored = await readState(page);
  checkPaint(restored, '실행 취소');
  assert(same(restored.selection, all.selection), '실행 취소: 선택 복원');

  // 5. 화면 밖 선택과 긴 Shift 선택
  await moveCursorTo(page, 0, 0, 0);
  await scrollToPage(page, 0);
  await page.keyboard.down('Shift');
  for (let i = 0; i < 3; i++) await page.keyboard.press('ArrowDown');
  await page.keyboard.up('Shift');
  await settle(page);
  checkPaint(await readState(page), '짧은 선택');
  await scrollToPage(page, middle);
  await scrollToPage(page, 0);
  checkPaint(await readState(page), '짧은 선택: 화면 밖으로 나갔다 돌아옴');

  await page.evaluate((n) => {
    const ih = window.__inputHandler;
    ih.cursor.selectRange({ sectionIndex: 0, paragraphIndex: 3, charOffset: 2 },
      { sectionIndex: 0, paragraphIndex: n - 5, charOffset: 1 });
    ih.updateCaret();
  }, PARAGRAPHS);
  await settle(page);
  await takeQueries(page);
  await page.keyboard.down('Shift');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.up('Shift');
  await settle(page);
  queries = await takeQueries(page);
  assert(queries.length > 0 && narrow(queries), `긴 선택을 한 글자 늘리기: 주변 문단만 조회 — ${JSON.stringify(queries)}`);
  const extended = await readState(page);
  checkPaint(extended, '긴 선택을 한 글자 늘리기');
  assert(same(extended.selection, [3, 2, PARAGRAPHS - 5, 2]), `선택 끝점 — ${extended.selection}`);

  // 6. 해제한 선택은 되살아나지 않음
  await page.keyboard.press('ArrowLeft');
  await settle(page);
  await scrollToPage(page, 0);
  await scrollToPage(page, middle);
  const cleared = await readState(page);
  assert(cleared.selection === null && cleared.painted === 0, '해제한 선택은 스크롤해도 되살아나지 않음');

  // 7. 문단 순서와 쪽 순서가 어긋난 문서. 음영 목록에 표 상자도 있으므로 글줄의 누락만 본다.
  await loadHwpFile(page, 'issue8842/1351000-201800239_hpv_cohort_final_report.hwp');
  await clickEditArea(page);
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    const last = window.__wasm.getParagraphCount(2) - 1;
    ih.cursor.selectRange({ sectionIndex: 2, paragraphIndex: 0, charOffset: 0 },
      { sectionIndex: 2, paragraphIndex: last, charOffset: window.__wasm.getParagraphLength(2, last) });
    ih.updateCaret(true);
  });
  for (const target of [154, 211]) {
    await scrollToPage(page, target);
    const s = await readState(page);
    assert(s.onScreen > 0 && s.missing === 0 && s.painted < s.total / 2,
      `앞 쪽을 먼저 채운 문단 ${target + 1}쪽: 보이는 쪽의 글줄 음영이 빠지지 않음 — ${JSON.stringify(s)}`);
  }

  // 8. 표 상자. form-002 의 문단 5 표는 9쪽에 있지만 첫 쪽부터 찾으면 1쪽의 안쪽 표가 먼저 걸린다.
  await scrollToPage(page, 0);
  await loadHwpFile(page, 'hwpx/hancom-hwp/form-002.hwp');
  await clickEditArea(page);
  await page.evaluate(() => {
    const wasm = window.__wasm;
    window.__tablePages = [];
    for (const name of ['getTableCellBboxes', 'getTableCellBboxesAtPage']) {
      const query = wasm[name];
      wasm[name] = function (...args) {
        window.__tablePages.push([args[1], args[3] ?? null]);
        return query.apply(this, args);
      };
    }
    // 첫 클릭이 표 칸에 들어가므로 본문 전체를 직접 선택한다. 표 목록 캐시는 편집 때 비우는 것과 같은 경로로 비운다.
    const ih = window.__inputHandler;
    ih.clearTableResizeRuntimeCache();
    const last = wasm.getParagraphCount(0) - 1;
    ih.cursor.selectRange({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 },
      { sectionIndex: 0, paragraphIndex: last, charOffset: wasm.getParagraphLength(0, last) });
    ih.updateCaret(true);
  });
  for (const target of [0, 8]) {
    await page.evaluate(() => { window.__tablePages.length = 0; });
    await scrollToPage(page, target);
    const s = await page.evaluate(() => {
      const ih = window.__inputHandler;
      const wasm = window.__wasm;
      ih.updateSelection();
      const asked = window.__tablePages.splice(0);
      const content = document.getElementById('scroll-content');
      const zoom = ih.viewportManager.getZoom();
      const { width, height } = ih.viewportManager.getViewportSize();
      const visible = ih.virtualScroll.getVisiblePages(
        ih.viewportManager.getScrollY(), height, ih.viewportManager.getScrollX(), width);
      const painted = [...content.querySelectorAll('.selection-highlight')].filter(el => el.style.display !== 'none')
        .map(el => ['left', 'top', 'width', 'height'].map(k => parseFloat(el.style[k])));
      const near = (a, b) => a.every((v, i) => Math.abs(v - b[i]) < 1);
      const found = [];
      for (let para = 0; para < wasm.getParagraphCount(0); para++) {
        for (const pageIndex of visible) {
          if (pageIndex < wasm.getPageOfPosition(0, para).page) continue;
          const cells = JSON.parse(wasm.doc.getTableCellBboxesAtPage(0, para, 0, pageIndex));
          if (cells.length === 0) continue;
          const x = Math.min(...cells.map(c => c.x));
          const y = Math.min(...cells.map(c => c.y));
          found.push([ih.virtualScroll.getPageLeftResolved(pageIndex, content.clientWidth) + x * zoom,
            ih.virtualScroll.getPageOffset(pageIndex) + y * zoom,
            (Math.max(...cells.map(c => c.x + c.w)) - x) * zoom, (Math.max(...cells.map(c => c.y + c.h)) - y) * zoom]);
        }
      }
      // 번호로만 찾으므로 앞 표의 번호로 다음 쪽의 안쪽 표가 걸린다. 바깥 표가 덮는 상자는 따로 센다.
      const inside = (a, b) => a !== b && a[0] >= b[0] && a[1] >= b[1]
        && a[0] + a[2] <= b[0] + b[2] && a[1] + a[3] <= b[1] + b[3];
      const covered = found.filter(b => found.some(o => inside(b, o)));
      const boxes = found.filter(b => !covered.includes(b));
      // 1쪽 안쪽 표의 상자 — 문단 5 의 표를 첫 쪽부터 찾으면 나오는 자리
      const inner = JSON.parse(wasm.doc.getTableCellBboxesAtPage(0, 5, 0, 0)).map(c => [
        ih.virtualScroll.getPageLeftResolved(0, content.clientWidth) + c.x * zoom,
        ih.virtualScroll.getPageOffset(0) + c.y * zoom, c.w * zoom, c.h * zoom]);
      return { asked, visible, boxes: boxes.length, missing: boxes.filter(b => !painted.some(p => near(p, b))).length,
        covered: covered.length, doubled: painted.filter(p => covered.some(b => near(p, b))).length,
        inner: inner.length, wrong: painted.filter(p => inner.some(b => near(p, b))).length };
    });
    assert(s.missing === 0 && (target === 0 || s.boxes > 0), `표 상자 ${target + 1}쪽: 놓인 쪽에 칠함 — ${JSON.stringify(s)}`);
    assert(s.asked.length > 0 && s.asked.every(([para, from]) => from !== null && from >= (para === 5 ? 8 : 0)),
      `표 상자 ${target + 1}쪽: 표가 놓인 쪽부터 찾음`);
    assert((target === 0 || s.covered > 0) && s.doubled === 0, `표 상자 ${target + 1}쪽: 바깥 표가 덮는 안쪽 표를 겹쳐 칠하지 않음`);
    assert(s.inner > 0 && s.wrong === 0, `표 상자 ${target + 1}쪽: 번호가 같은 안쪽 표를 칠하지 않음`);
  }
});
