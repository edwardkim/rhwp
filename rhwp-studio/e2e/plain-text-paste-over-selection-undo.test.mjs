/**
 * 글을 고른 채 서식 없는 글을 붙이고 되돌리면, 붙이면서 지운 글까지 한 번에 돌아오는지 검사한다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

const paste = (page, text) => page.evaluate(value => {
  const data = new DataTransfer();
  if (value) data.setData('text/plain', value);
  window.__inputHandler.textarea.dispatchEvent(new ClipboardEvent('paste', {
    clipboardData: data, bubbles: true, cancelable: true,
  }));
}, text);

const run = (page, name) => page.evaluate(method => window.__inputHandler[method](), name);

/** `ABCDE` 를 치고 가운데 `BCD` 를 고른다. */
async function typeAndSelectMiddle(page) {
  await page.evaluate(() => window.__inputHandler.focus());
  await page.keyboard.type('ABCDE');
  await page.keyboard.press('Home');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.down('Shift');
  for (let index = 0; index < 3; index++) await page.keyboard.press('ArrowRight');
  await page.keyboard.up('Shift');
}

async function checkPasteAndUndo(page, read) {
  for (const [text, expected] of [
    ['X', ['AXE']],
    ['X\nY\r\nZ', ['AX', 'Y', 'ZE']],
  ]) {
    await paste(page, text);
    assert.deepEqual(await read(), expected);
    await run(page, 'performUndo');
    assert.deepEqual(await read(), ['ABCDE'], '되돌리기 한 번에 고른 글까지 돌아온다');
    await run(page, 'performRedo');
    assert.deepEqual(await read(), expected);
    await run(page, 'performUndo');
    // 되돌리면 선택이 풀리므로 같은 자리를 다시 고른다.
    await page.evaluate(() => window.__inputHandler.focus());
    await page.keyboard.press('Home');
    await page.keyboard.press('ArrowRight');
    await page.keyboard.down('Shift');
    for (let index = 0; index < 3; index++) await page.keyboard.press('ArrowRight');
    await page.keyboard.up('Shift');
  }
  // 붙일 내용이 없으면 고른 글도 그대로다.
  await paste(page, '');
  assert.deepEqual(await read(), ['ABCDE']);
}

runTest('고른 글 위에 서식 없는 글 붙이기와 되돌리기', async ({ page }) => {
  await createNewDocument(page);
  await typeAndSelectMiddle(page);
  await checkPasteAndUndo(page, () => page.evaluate(() => {
    const wasm = window.__wasm;
    return Array.from({ length: wasm.getParagraphCount(0) }, (_, index) =>
      wasm.getTextRange(0, index, 0, wasm.getParagraphLength(0, index)));
  }));

  await createNewDocument(page);
  const table = await page.evaluate(async () => {
    const result = window.__wasm.createTable(0, 0, 0, 1, 1);
    if (!result.ok) throw new Error('createTable failed');
    await window.__canvasView.loadDocument();
    const input = window.__inputHandler;
    input.cursor.moveTo({
      sectionIndex: 0, paragraphIndex: 0, charOffset: 0,
      parentParaIndex: result.paraIdx, controlIndex: result.controlIdx,
      cellIndex: 0, cellParaIndex: 0,
      cellPath: [{ controlIndex: result.controlIdx, cellIndex: 0, cellParaIndex: 0 }],
    });
    input.updateCaret();
    return { para: result.paraIdx, control: result.controlIdx };
  });
  await typeAndSelectMiddle(page);
  await checkPasteAndUndo(page, () => page.evaluate(({ para, control }) => {
    const wasm = window.__wasm;
    return Array.from({ length: wasm.getCellParagraphCount(0, para, control, 0) }, (_, index) =>
      wasm.getTextInCell(0, para, control, 0, index, 0,
        wasm.getCellParagraphLength(0, para, control, 0, index)));
  }, table));
});
