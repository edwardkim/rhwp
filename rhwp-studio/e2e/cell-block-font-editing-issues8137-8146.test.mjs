/** Actual Studio selection, clipboard, protected-cell deletion, font slots, and IME. */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

const settle = page => page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
async function chord(page, modifier, key) {
  await page.keyboard.down(modifier);
  try { await page.keyboard.press(key); }
  finally { await page.keyboard.up(modifier); }
}

await runTest('Issues #8137 #8139 #8140 #8146 editing contracts', async ({ page }) => {
  await createNewDocument(page);
  const table = await page.evaluate(async () => {
    const wasm = window.__wasm;
    const input = window.__inputHandler;
    const created = wasm.createTable(0, 0, 0, 3, 3);
    for (let cell = 0; cell < 9; cell++) wasm.doc.insertTextInCell(0, created.paraIdx, created.controlIdx, cell, 0, 0, `CELL${cell}`);
    wasm.doc.setCellProperties(0, created.paraIdx, created.controlIdx, 1, JSON.stringify({ cellProtect: true }));
    await window.__canvasView.loadDocument();
    input.cursor.moveToCellByIndex(0, created.paraIdx, created.controlIdx,
      [{ controlIndex: created.controlIdx, cellIndex: 0, cellParaIndex: 0 }], 0, 'end');
    input.updateCaret(); input.focus();
    return created;
  });
  for (const key of ['F5', 'F5', 'ArrowDown', 'ArrowRight']) {
    await page.keyboard.press(key); await settle(page);
  }
  assert.equal(await page.evaluate(() => window.__inputHandler.cursor.isInCellSelectionMode()), true);
  const clipboard = await page.evaluate(() => {
    const data = new DataTransfer();
    const event = new ClipboardEvent('copy', { clipboardData: data, bubbles: true, cancelable: true });
    window.__inputHandler.textarea.dispatchEvent(event);
    return { text: data.getData('text/plain'), html: data.getData('text/html'), active: window.__inputHandler.cursor.isInCellSelectionMode() };
  });
  assert.equal(clipboard.text, 'CELL0\tCELL1\nCELL3\tCELL4');
  assert.match(clipboard.html, /<table/);
  assert.equal(clipboard.active, true);
  await page.keyboard.press('Backspace'); await settle(page);
  const contents = await page.evaluate(({ paraIdx, controlIdx }) => Array.from({ length: 9 }, (_, cell) =>
    window.__wasm.getTextInCell(0, paraIdx, controlIdx, cell, 0, 0, 100)), table);
  assert.deepEqual(contents, ['', 'CELL1', 'CELL2', '', '', 'CELL5', 'CELL6', 'CELL7', 'CELL8']);
  await page.keyboard.press('Escape');
  const tableRoundtrips = await page.evaluate(async ({ paraIdx, controlIdx }) => {
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    const live = window.__wasm;
    const results = [];
    for (const format of ['hwp', 'hwpx']) {
      let bytes = format === 'hwp' ? live.exportHwp() : live.exportHwpx();
      for (let cycle = 1; cycle <= 2; cycle++) {
        const reopened = new WasmBridge();
        try {
          reopened.loadDocument(bytes, `roundtrip.${format}`);
          results.push({ format, cycle, contents: Array.from({ length: 9 }, (_, cell) =>
            reopened.getTextInCell(0, paraIdx, controlIdx, cell, 0, 0, 100)),
            protected: reopened.getCellProperties(0, paraIdx, controlIdx, 1).cellProtect });
          bytes = format === 'hwp' ? reopened.exportHwp() : reopened.exportHwpx();
        } finally { reopened.releaseDocument(); }
      }
    }
    return results;
  }, table);
  for (const saved of tableRoundtrips) {
    assert.deepEqual(saved.contents, contents, `${saved.format} save ${saved.cycle}`);
    assert.equal(saved.protected, true);
  }
  await createNewDocument(page);
  await page.evaluate(() => {
    const input = window.__inputHandler;
    input.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 });
    input.updateCaret(); input.focus();
    window.__wasm.findOrCreateFontIdForLang(1, 'Distinct English Test');
    const name = document.querySelector('#font-name');
    name.value = '맑은 고딕';
    name.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await settle(page);
  const client = await page.createCDPSession();
  await client.send('Input.imeSetComposition', { text: 'ㅎ', selectionStart: 1, selectionEnd: 1 });
  await client.send('Input.imeSetComposition', { text: '한', selectionStart: 1, selectionEnd: 1 });
  await client.send('Input.insertText', { text: '한' });
  await page.waitForFunction(() => window.__wasm.getTextRange(0, 0, 0, 10) === '한' && !window.__inputHandler.isComposing);
  const font = await page.evaluate(() => window.__wasm.getCharPropertiesAt(0, 0, 0).fontFamilies);
  assert.deepEqual(font, Array(7).fill('맑은 고딕'));
  await page.keyboard.type('ABC'); await settle(page);
  await page.evaluate(() => {
    const input = window.__inputHandler;
    input.cursor.clearSelection();
    input.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 });
    input.cursor.setAnchor();
    input.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 4 }, true);
    input.updateCaret(); input.focus();
  });
  await chord(page, 'Alt', 'l');
  await page.waitForSelector('.cs-dialog');
  const before = await page.evaluate(() => {
    document.querySelector('.cs-dialog select').focus();
    return window.__wasm.getTextRange(0, 0, 0, 10);
  });
  await chord(page, process.platform === 'darwin' ? 'Meta' : 'Control', 'z');
  await settle(page);
  assert.equal(await page.evaluate(() => window.__wasm.getTextRange(0, 0, 0, 10)), before);
  await page.keyboard.press('Escape');
  const textRoundtrips = await page.evaluate(async () => {
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    const live = window.__wasm;
    const results = [];
    for (const format of ['hwp', 'hwpx']) {
      let bytes = format === 'hwp' ? live.exportHwp() : live.exportHwpx();
      for (let cycle = 1; cycle <= 2; cycle++) {
        const reopened = new WasmBridge();
        try {
          reopened.loadDocument(bytes, `roundtrip.${format}`);
          results.push({ format, cycle, text: reopened.getTextRange(0, 0, 0, 10),
            font: reopened.getCharPropertiesAt(0, 0, 0).fontFamilies });
          bytes = format === 'hwp' ? reopened.exportHwp() : reopened.exportHwpx();
        } finally { reopened.releaseDocument(); }
      }
    }
    return results;
  });
  for (const saved of textRoundtrips) {
    assert.equal(saved.text, before, `${saved.format} save ${saved.cycle}`);
    assert.deepEqual(saved.font, font);
  }
  console.log(JSON.stringify({ tableRoundtrips, textRoundtrips }));
});
