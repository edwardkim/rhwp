// #9767: F5 블록의 H/W가 본문·중첩 표 엔진을 호출하고 Undo가 크기를 복원한다.
import { runTest, createNewDocument, clickEditArea, assert, screenshot } from './helpers.mjs';

async function settle(page) {
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
}

async function prepareTable(page, nested) {
  await createNewDocument(page);
  await clickEditArea(page);
  const table = await page.evaluate(inner => {
    const wasm = window.__wasm;
    const created = wasm.createTable(0, 0, 0, 2, 2);
    if (!created.ok) throw new Error(JSON.stringify(created));
    const { paraIdx, controlIdx } = created;
    const outer = { controlIndex: controlIdx, cellIndex: 0, cellParaIndex: 0 };
    const path = inner
      ? wasm.createTableInCellByPath(0, paraIdx, [outer], 0, { rowCount: 2, colCount: 2 }).cellPath
      : [outer];
    const delta = inner ? 1000 : 1800;
    const updates = [
      { cellIdx: 0, widthDelta: delta, heightDelta: delta },
      { cellIdx: 1, widthDelta: -delta, heightDelta: delta },
      { cellIdx: 2, widthDelta: delta },
      { cellIdx: 3, widthDelta: -delta },
    ];
    const result = inner
      ? wasm.resizeTableCellsByPath(0, paraIdx, JSON.stringify(path), updates)
      : wasm.resizeTableCells(0, paraIdx, controlIdx, updates);
    if (!result.ok) throw new Error(JSON.stringify(result));
    window.__canvasView.loadDocument();
    return { paraIdx, controlIdx, path };
  }, nested);
  await settle(page);
  return table;
}

async function sizes(page, table) {
  return page.evaluate(({ paraIdx, controlIdx, path }) => {
    const wasm = window.__wasm;
    return [0, 1, 2, 3].map(index => {
      const cell = path.length > 1
        ? wasm.getCellPropertiesByPath(0, paraIdx, JSON.stringify(path), index)
        : wasm.getCellProperties(0, paraIdx, controlIdx, index);
      return [cell.width, cell.height];
    });
  }, table);
}

async function selectAll(page, table) {
  await page.evaluate(({ paraIdx, controlIdx, path }) => {
    const input = window.__inputHandler;
    input.cursor.moveToCellByIndex(0, paraIdx, controlIdx, path, 0, 'start');
    input.updateCaret();
    input.focus();
  }, table);
  for (let phase = 0; phase < 3; phase++) await page.keyboard.press('F5');
  await settle(page);
  const state = await page.evaluate(() => ({
    selection: window.__inputHandler.getResolvedCellSelection(),
    context: window.__inputHandler.getCellTableContext(),
  }));
  assert(state.selection?.cellIndices.length === 4 && state.context?.cellPath?.length === table.path.length,
    `F5 블록의 실제 표 경로: ${JSON.stringify(state)}`);
}

await runTest('#9767 본문·중첩 표 F5 H/W', async ({ page }) => {
  const errors = [];
  page.on('pageerror', err => errors.push(String(err)));
  for (const nested of [false, true]) {
    const label = nested ? '중첩' : '본문';
    const table = await prepareTable(page, nested);
    const before = await sizes(page, table);
    assert(before[0][0] !== before[1][0] && before[0][1] !== before[2][1], `${label}: 다른 초기 크기`);
    await selectAll(page, table);
    await page.keyboard.press('w');
    await settle(page);
    const width = await sizes(page, table);
    assert(Math.abs(width[0][0] - width[1][0]) <= 1 && width[0][0] !== before[0][0], `${label}: W 너비 같게`);
    if (!nested) await screenshot(page, 'issue-9767-width');
    await selectAll(page, table);
    await page.keyboard.press('h');
    await settle(page);
    const height = await sizes(page, table);
    assert(Math.abs(height[0][1] - height[2][1]) <= 1 && height[0][1] !== width[0][1], `${label}: H 높이 같게`);
    await screenshot(page, nested ? 'issue-9767-nested' : 'issue-9767-height');
    await page.keyboard.down('Meta');
    await page.keyboard.press('z');
    await page.keyboard.up('Meta');
    await settle(page);
    assert(JSON.stringify(await sizes(page, table)) === JSON.stringify(width), `${label}: Undo H 복원`);
  }
  assert(errors.length === 0, `브라우저 예외: ${errors.join('; ')}`);
});
