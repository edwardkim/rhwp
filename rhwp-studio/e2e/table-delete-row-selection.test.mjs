/**
 * E2E (관계형): 표 안을 드래그해 셀을 선택한 뒤 메뉴로 줄/칸·표를 지우면 선택 표시도 사라진다.
 *
 * 셀 선택 하이라이트는 문서 canvas 와 별개인 DOM 오버레이라, 구조 삭제 뒤 선택을 끝내지 않으면
 * 사라진 칸 자리(빈 공간)에 그대로 남는다. 실제 마우스 드래그와 메뉴 커맨드·대화상자를 거친다.
 */
import { runTest, setTestCase, createNewDocument, clickEditArea, screenshot, assert } from './helpers.mjs';

const settle = () => new Promise((resolve) => setTimeout(resolve, 400));

async function buildTable(page) {
  await page.evaluate(() => window.__inputHandler.exitCellSelectionMode());
  await createNewDocument(page);
  return page.evaluate(async () => {
    const created = window.__wasm.createTable(0, 0, 0, 3, 3);
    await window.__canvasView?.loadDocument?.();
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    return { paraIdx: created.paraIdx, controlIdx: created.controlIdx };
  });
}

/** 칸 중심의 화면 좌표. 하이라이트 렌더러와 같은 배치 정보를 쓴다. */
const cellCenter = (page, table, row, col) => page.evaluate(({ paraIdx, controlIdx, row, col }) => {
  const b = window.__wasm.getTableCellBboxes(0, paraIdx, controlIdx).find((c) => c.row === row && c.col === col);
  const canvas = document.querySelector('#scroll-container canvas').getBoundingClientRect();
  const zoom = window.__inputHandler.viewportManager.getZoom();
  return { x: canvas.left + (b.x + b.w / 2) * zoom, y: canvas.top + (b.y + b.h / 2) * zoom };
}, { ...table, row, col });

async function dragCells(page, table, from, to) {
  const a = await cellCenter(page, table, ...from);
  const b = await cellCenter(page, table, ...to);
  await page.mouse.move(a.x, a.y);
  await page.mouse.down();
  await page.mouse.move(b.x, b.y, { steps: 8 });
  await page.mouse.up();
  await settle();
}

const state = (page, table) => page.evaluate(({ paraIdx, controlIdx }) => {
  let rows = 0;
  let cols = 0;
  try {
    ({ rowCount: rows, colCount: cols } = window.__wasm.getTableDimensions(0, paraIdx, controlIdx));
  } catch { /* 표가 지워짐 */ }
  return {
    rows, cols,
    highlights: document.querySelectorAll('.cell-selection-highlight').length,
    selecting: window.__inputHandler.isInCellSelectionMode(),
  };
}, table);

async function deleteViaDialog(page, label) {
  await page.evaluate(() => window.__inputHandler.dispatcher.dispatch('table:delete-row-col'));
  await page.waitForSelector('.modal-overlay .dialog-btn-primary');
  await page.evaluate((text) => {
    [...document.querySelectorAll('.modal-overlay label')].find((l) => l.textContent.trim() === text)
      .querySelector('input').click();
  }, label);
  await page.click('.modal-overlay .dialog-btn-primary');
  await settle();
}

await runTest('표 구조 삭제 뒤 셀 선택 표시 해제', async ({ page }) => {
  await createNewDocument(page);
  await clickEditArea(page);

  for (const [name, remove, expected] of [
    ['줄 지우기', () => deleteViaDialog(page, '줄'), { rows: 2, cols: 3 }],
    ['칸 지우기', () => deleteViaDialog(page, '칸'), { rows: 3, cols: 2 }],
    ['표 지우기', async () => {
      await page.evaluate(() => window.__inputHandler.dispatcher.dispatch('table:delete'));
      await settle();
    }, { rows: 0, cols: 0 }],
  ]) {
    setTestCase(name);
    const table = await buildTable(page);
    await dragCells(page, table, [1, 0], [1, 2]);
    const before = await state(page, table);
    assert(before.selecting && before.highlights === 3, `${name}: 드래그로 한 줄(세 칸) 선택 (${JSON.stringify(before)})`);
    await remove();
    await screenshot(page, `table-delete-selection-${expected.rows}x${expected.cols}`);
    const after = await state(page, table);
    assert(after.rows === expected.rows && after.cols === expected.cols, `${name}: 실제로 지워짐 (${JSON.stringify(after)})`);
    assert(!after.selecting && after.highlights === 0, `${name}: 선택 표시가 남지 않음 (${JSON.stringify(after)})`);
  }
});
