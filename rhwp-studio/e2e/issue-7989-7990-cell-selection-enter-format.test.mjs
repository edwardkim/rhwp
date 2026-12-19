/**
 * #7989, #7990: F5/Shift 셀 선택과 Enter 앞 캐럿 글자 모양 유지.
 * 실제 브라우저 키 입력을 사용하며 저장·재열기 뒤 빈 문단 서식과 글자 서식을 검사한다.
 */
import { runTest, createNewDocument, clickEditArea, typeText, assert, setTestCase } from './helpers.mjs';

async function prepareTable(page) {
  await createNewDocument(page);
  return page.evaluate(() => {
    const wasm = window.__wasm;
    const input = window.__inputHandler;
    const table = wasm.createTable(0, 0, 0, 3, 3);
    const cell = wasm.getTableCellBboxes(0, table.paraIdx, table.controlIdx, 0)
      .find(box => box.row === 1 && box.col === 0);
    window.__canvasView.loadDocument();
    input.cursor.moveToCellByIndex(0, table.paraIdx, table.controlIdx,
      [{ controlIndex: table.controlIdx, cellIndex: cell.cellIdx, cellParaIndex: 0 }], cell.cellIdx, 'end');
    input.updateCaret();
    input.focus();
    return { paraIdx: table.paraIdx, controlIdx: table.controlIdx, cellIdx: cell.cellIdx };
  });
}

async function cellRange(page) {
  return page.evaluate(() => {
    const cursor = window.__inputHandler.cursor;
    return { range: cursor.getSelectedCellRange(), phase: cursor.getCellSelectionPhase() };
  });
}

await runTest('F5 Shift selection and Enter formatting', async ({ page }) => {
  setTestCase('#7989 F5 phase 1 and Shift+Right');
  await prepareTable(page);
  await page.keyboard.press('F5');
  const first = await cellRange(page);
  assert(first.phase === 1 && first.range.startCol === 0 && first.range.endCol === 0, 'F5 selects one cell');
  await page.keyboard.down('Shift');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.up('Shift');
  const expanded = await cellRange(page);
  assert(expanded.phase === 2 && expanded.range.startRow === 1 && expanded.range.endRow === 1
    && expanded.range.startCol === 0 && expanded.range.endCol === 1, 'Shift+Right expands from the original anchor');
  await page.keyboard.press('ArrowRight');
  const wider = await cellRange(page);
  assert(wider.range.startCol === 0 && wider.range.endCol === 2, 'expanded selection retains its anchor');
  await page.keyboard.press('Escape');

  setTestCase('#7990 body: underline off then Enter');
  await createNewDocument(page);
  await clickEditArea(page);
  await page.evaluate(() => window.__inputHandler.toggleFormat('underline'));
  await typeText(page, 'abc');
  await page.evaluate(() => window.__inputHandler.toggleFormat('underline'));
  await page.keyboard.press('Enter');
  const body = await page.evaluate(async () => {
    const w = window.__wasm;
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    const roundtrips = [];
    for (const [name, bytes] of [['body.hwp', w.exportHwp()], ['body.hwpx', w.exportHwpx()]]) {
      const reopened = new WasmBridge();
      reopened.loadDocument(bytes, name);
      roundtrips.push([reopened.getCharPropertiesAt(0, 0, 0).underline, reopened.getCharPropertiesAt(0, 1, 0).underline]);
      reopened.doc.free();
    }
    return { before: w.getCharPropertiesAt(0, 0, 0).underline, after: w.getCharPropertiesAt(0, 1, 0).underline, roundtrips };
  });
  assert(body.before && !body.after, 'previous text remains underlined; new empty paragraph is not underlined');
  assert(body.roundtrips.every(([before, after]) => before && !after), 'HWP and HWPX preserve the empty paragraph format');
  await typeText(page, 'xyz');
  assert(await page.evaluate(() => !window.__wasm.getCharPropertiesAt(0, 1, 0).underline), 'typing after Enter respects the staged format');

  setTestCase('#7990 table cell: underline off then Enter');
  const cell = await prepareTable(page);
  await page.evaluate(() => window.__inputHandler.toggleFormat('underline'));
  await typeText(page, 'abc');
  await page.evaluate(() => window.__inputHandler.toggleFormat('underline'));
  await page.keyboard.press('Enter');
  const readCell = () => page.evaluate(({ paraIdx, controlIdx, cellIdx }) => {
    const w = window.__wasm;
    return [w.getCellCharPropertiesAt(0, paraIdx, controlIdx, cellIdx, 0, 0).underline,
      w.getCellCharPropertiesAt(0, paraIdx, controlIdx, cellIdx, 1, 0).underline];
  }, cell);
  const empty = await readCell();
  assert(empty[0] && !empty[1], 'cell split preserves previous text and new empty paragraph format');
  await typeText(page, 'xyz');
  const typed = await readCell();
  assert(typed[0] && !typed[1], 'cell typing keeps the selected format after Enter');
});
