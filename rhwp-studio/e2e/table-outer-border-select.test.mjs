/**
 * 주석 갱신: 2026-12-29 KST. 새 파일이라 직전 변경이 없다.
 * 표의 바깥 선을 실제 마우스로 누르면 네 변 모두 그 표가 골라지는지 검사한다(본문 표, 표 안의 표,
 * 여러 쪽에 나뉜 표의 뒤쪽 조각). 왼쪽·위쪽 선은 끌어도 표 크기가 그대로여야 하고, 안쪽 선을 누르면
 * 표가 골라지지 않아야 한다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument, screenshot } from './helpers.mjs';

const settle = (page, ms = 300) => page.evaluate(ms => new Promise(resolve => setTimeout(resolve, ms)), ms);

/** 표를 만들고, `nested` 면 첫 칸에 2×2 표를 하나 더 만든다. 눌러 볼 표의 경로를 돌려준다. */
const prepare = async (page, { rows = 2, nested = false }) => {
  await createNewDocument(page);
  const target = await page.evaluate((rows, nested) => {
    const wasm = window.__wasm;
    const { paraIdx, controlIdx } = wasm.createTableEx({ sectionIdx: 0, paraIdx: 0, charOffset: 0,
      rowCount: rows, colCount: 2, treatAsChar: false, colWidths: [18000, 18000], rowHeights: Array(rows).fill(9000) });
    const outer = { controlIndex: controlIdx, cellIndex: 0, cellParaIndex: 0 };
    const path = nested
      ? wasm.createTableInCellByPath(0, paraIdx, [outer], 0,
        { rowCount: 2, colCount: 2, colWidths: [6000, 6000], rowHeights: [2500, 2500] }).cellPath
      : [outer];
    window.__canvasView.loadDocument();
    return { paraIdx, path };
  }, rows, nested);
  await settle(page, 600);
  return target;
};

const cells = (page, { paraIdx, path }) => page.evaluate((paraIdx, path) =>
  window.__wasm.getTableCellBboxesByPath(0, paraIdx, JSON.stringify(path)), paraIdx, path);

const point = (page, pageIndex, x, y) => page.evaluate((pageIndex, x, y) => {
  const ih = window.__inputHandler;
  const content = ih.container.querySelector('#scroll-content');
  const rect = content.getBoundingClientRect();
  const zoom = ih.viewportManager.getZoom();
  return {
    x: rect.left + ih.virtualScroll.getPageLeftResolved(pageIndex, content.clientWidth) + x * zoom,
    y: rect.top + ih.virtualScroll.getPageOffset(pageIndex) + y * zoom,
  };
}, pageIndex, x, y);

/** 왼쪽·위쪽 선 바로 안쪽의 화면 점. 선 위의 점은 바깥 표의 칸에 속한다. */
const justInside = value => Math.floor(value) + 1;

/** 골라진 표가 `target` 이면 true, 골라진 표가 없으면 false. 다른 표면 실패한다. */
const isSelected = async (page, target) => {
  const ref = await page.evaluate(() => window.__inputHandler.isInTableObjectSelection()
    ? window.__inputHandler.cursor.getSelectedTableRef() : null);
  if (!ref) return false;
  assert.equal(ref.ppi, target.paraIdx);
  assert.equal(ref.cellPath?.length ?? 1, target.path.length, '누른 표가 골라졌다');
  return true;
};

/**
 * 선 위에 올렸다가 누르고, `move` 만큼 끌어 놓는다. 마우스 좌표는 정수라 `round` 로 선의 어느 쪽 화면
 * 점을 누를지 정한다. 표 안의 표는 선 바깥이면 바깥 표의 칸을 누른 것이 되므로 표 쪽 점을 누른다.
 */
const press = async (page, pageIndex, x, y, { round = Math.round, move = null } = {}) => {
  const exact = await point(page, pageIndex, x, y);
  const from = { x: round(exact.x), y: round(exact.y) };
  await page.mouse.move(from.x, from.y);
  await settle(page);
  await page.mouse.down();
  if (move) await page.mouse.move(from.x + move.x, from.y + move.y, { steps: 10 });
  await page.mouse.up();
  await settle(page);
};

runTest('표 바깥 선으로 표 고르기', async ({ page }) => {
  // 나뉜 표의 두 쪽이 한 화면에 들어와야 실제 마우스로 뒤쪽 조각을 누를 수 있다.
  await page.setViewport({ width: 1280, height: 2500 });
  for (const [label, options, pageIndex] of [
    ['본문 표', {}, 0], ['표 안의 표', { nested: true }, 0], ['뒤쪽 조각', { rows: 12 }, 1],
  ]) {
    const target = await prepare(page, options);
    const before = await cells(page, target);
    const shown = before.filter(cell => cell.pageIndex === pageIndex);
    assert.ok(shown.length >= 4, `${label}: 전제 — 이 쪽에 두 줄 이상 있다`);
    if (pageIndex > 0) assert.ok(before.some(cell => cell.pageIndex < pageIndex), `${label}: 전제 — 앞쪽에서 이어진다`);
    const left = Math.min(...shown.map(c => c.x));
    const top = Math.min(...shown.map(c => c.y));
    const right = Math.max(...shown.map(c => c.x + c.w));
    const bottom = Math.max(...shown.map(c => c.y + c.h));
    const [first] = shown;
    const midX = first.x + first.w / 2;
    const midY = first.y + first.h / 2;

    for (const [name, x, y, round, move] of [
      ['왼쪽', left, midY, justInside], ['위쪽', midX, top, justInside],
      ['오른쪽', right, midY, Math.floor], ['아래쪽', midX, bottom, Math.floor],
      ['왼쪽 끌기', left, midY, justInside, { x: -40, y: 0 }], ['위쪽 끌기', midX, top, justInside, { x: 0, y: 40 }],
    ]) {
      await press(page, pageIndex, x, y, { round, move });
      assert.equal(await isSelected(page, target), true, `${label}: ${name} 바깥 선`);
      if (name === '왼쪽') await screenshot(page, `table-outer-border-select-page${pageIndex}-depth${target.path.length}`);
      assert.deepEqual(await cells(page, target), before, `${label}: ${name} — 표 크기는 그대로다`);
      await page.keyboard.press('Escape');
      await settle(page);
      assert.equal(await isSelected(page, target), false, `${label}: ${name} — Esc 로 풀었다`);
    }

    await press(page, pageIndex, first.x + first.w, midY);
    assert.equal(await isSelected(page, target), false, `${label}: 안쪽 세로선`);
    await press(page, pageIndex, midX, first.y + first.h);
    assert.equal(await isSelected(page, target), false, `${label}: 안쪽 가로선`);
  }
});
