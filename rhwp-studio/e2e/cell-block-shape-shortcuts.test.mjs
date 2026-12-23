/**
 * F5 셀 블록에서 글자·문단 모양 단축키(Ctrl+B, Alt+L, Alt+T)가 블록을 둔 채 고른 칸 모두에 적용되는지 검사한다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

async function chord(page, modifier, key) {
  await page.keyboard.down(modifier);
  try { await page.keyboard.press(key); }
  finally { await page.keyboard.up(modifier); }
}

/** 대화상자에서 최솟값·최댓값으로 찾은 숫자 칸에 값을 넣고 설정을 누른다. */
async function confirmNumber(page, min, max, value) {
  const field = `.dialog-wrap input[type="number"][min="${min}"][max="${max}"]`;
  await page.waitForSelector(field);
  await page.evaluate((selector, next) => {
    const input = document.querySelector(selector);
    input.value = String(next);
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, field, value);
  await page.click('.dialog-wrap .dialog-btn-primary');
  await page.waitForSelector(field, { hidden: true });
}

runTest('셀 블록에서 글자·문단 모양 단축키는 고른 칸 모두에 적용된다', async ({ page }) => {
  await createNewDocument(page);
  const table = await page.evaluate(async () => {
    const wasm = window.__wasm;
    const created = wasm.createTable(0, 0, 0, 1, 3);
    const { paraIdx, controlIdx } = created;
    for (let cell = 0; cell < 3; cell++) wasm.doc.insertTextInCell(0, paraIdx, controlIdx, cell, 0, 0, `CELL${cell}`);
    // 첫 칸은 문단 둘 — 커서가 없는 문단도 대상이어야 한다.
    wasm.doc.splitParagraphInCell(0, paraIdx, controlIdx, 0, 0, 2);
    await window.__canvasView.loadDocument();
    const input = window.__inputHandler;
    input.cursor.moveToCellByIndex(0, paraIdx, controlIdx,
      [{ controlIndex: controlIdx, cellIndex: 0, cellParaIndex: 0 }], 0, 'end');
    input.updateCaret();
    input.focus();
    return created;
  });
  // 문단 순서: 첫 칸의 두 문단, 둘째 칸, 고르지 않은 셋째 칸
  const read = () => page.evaluate(({ paraIdx, controlIdx }) => {
    const wasm = window.__wasm;
    const paras = [[0, 0], [0, 1], [1, 0], [2, 0]];
    const chars = paras.map(([cell, para]) => wasm.getCellCharPropertiesAt(0, paraIdx, controlIdx, cell, para, 0));
    return {
      bold: chars.map(props => props.bold),
      ratio: chars.map(props => props.ratios[0]),
      lineSpacing: paras.map(([cell, para]) =>
        wasm.getCellParaPropertiesAt(0, paraIdx, controlIdx, cell, para).lineSpacing),
      block: window.__inputHandler.isInCellSelectionMode(),
    };
  }, table);
  const before = await read();

  for (const key of ['F5', 'F5', 'ArrowRight']) await page.keyboard.press(key);
  await chord(page, 'Control', 'KeyB');
  const bold = await read();
  assert.deepEqual(bold.bold, [true, true, true, false]);
  assert.equal(bold.block, true, 'Ctrl+B 뒤에도 블록이 남는다');

  await chord(page, 'Alt', 'KeyL');
  await confirmNumber(page, 50, 200, 120);
  const ratio = await read();
  assert.deepEqual(ratio.ratio, [120, 120, 120, 100]);
  assert.equal(ratio.block, true, '글자 모양 창을 닫아도 블록이 남는다');

  await chord(page, 'Alt', 'KeyT');
  await confirmNumber(page, 0, 9999, 90);
  const spacing = await read();
  assert.deepEqual(spacing.lineSpacing, [90, 90, 90, before.lineSpacing[3]]);
  assert.equal(spacing.block, true, '문단 모양 창을 닫아도 블록이 남는다');

  await page.evaluate(() => { for (let index = 0; index < 3; index++) window.__inputHandler.performUndo(); });
  const undone = await read();
  assert.deepEqual([undone.bold, undone.ratio, undone.lineSpacing], [before.bold, before.ratio, before.lineSpacing]);
});
