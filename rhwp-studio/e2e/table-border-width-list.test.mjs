/**
 * 셀 테두리/배경 창과 표/셀 속성 창에서 테두리 굵기를 5.0mm까지 고를 수 있는지 검사한다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

const WIDTHS = ['0.1mm', '0.12mm', '0.15mm', '0.2mm', '0.25mm', '0.3mm', '0.4mm', '0.5mm', '0.6mm',
  '0.7mm', '1.0mm', '1.5mm', '2.0mm', '3.0mm', '4.0mm', '5.0mm'];
const MM_1_5 = 11;
const MM_5_0 = 15;

/** 보이는 창의 테두리 탭에서 쓸 수 있는 굵기 목록 */
const WIDTH_SELECT = '.dialog-tab-panel.active select';

async function openDialog(page, command) {
  await page.click('.menu-item[data-menu="table"] .menu-title');
  // 하위 메뉴 항목이라 마우스 이동 없이 누른다.
  await page.evaluate(cmd => document.querySelector(`.menu-item[data-menu="table"] [data-cmd="${cmd}"]`).click(), command);
  await page.waitForSelector('.dialog-wrap .dialog-tab');
}

const widthList = page => page.evaluate(selector => {
  const select = [...document.querySelectorAll(selector)].find(el => !el.disabled && el.options[0].textContent === '0.1mm');
  return { value: select.value, labels: [...select.options].map(option => option.textContent) };
}, WIDTH_SELECT);

const chooseWidth = (page, value) => page.evaluate((selector, width) => {
  const select = [...document.querySelectorAll(selector)].find(el => !el.disabled && el.options[0].textContent === '0.1mm');
  select.value = String(width);
  select.dispatchEvent(new Event('change', { bubbles: true }));
}, WIDTH_SELECT, value);

async function confirmDialog(page) {
  await page.click('.dialog-wrap .dialog-btn-primary');
  await page.waitForSelector('.dialog-wrap .dialog-tab', { hidden: true });
}

runTest('표 테두리 굵기를 5.0mm까지 고른다', async ({ page }) => {
  await createNewDocument(page);
  const table = await page.evaluate(async () => {
    const created = window.__wasm.createTable(0, 0, 0, 1, 2);
    await window.__canvasView.loadDocument();
    const input = window.__inputHandler;
    input.cursor.moveToCellByIndex(0, created.paraIdx, created.controlIdx,
      [{ controlIndex: created.controlIdx, cellIndex: 0, cellParaIndex: 0 }], 0, 'end');
    input.updateCaret();
    input.focus();
    return created;
  });
  const topWidth = () => page.evaluate(({ paraIdx, controlIdx }) =>
    window.__wasm.getCellOwnProperties(0, paraIdx, controlIdx, 0).borderTop.width, table);

  await openDialog(page, 'table:border-each');
  assert.deepEqual((await widthList(page)).labels, WIDTHS);
  await chooseWidth(page, MM_5_0);
  await page.click('.dialog-tab-panel.active .tcp-dir-top');
  await confirmDialog(page);
  assert.equal(await topWidth(), MM_5_0);

  // 0.4mm보다 굵은 선이 있는 표에서 창을 열어도 굵기가 비지 않는다.
  await page.evaluate(({ paraIdx, controlIdx }, width) => {
    const line = { type: 1, width, color: '#000000' };
    window.__wasm.setTableProperties(0, paraIdx, controlIdx,
      { borderLeft: line, borderRight: line, borderTop: line, borderBottom: line });
  }, table, MM_1_5);
  await page.keyboard.press('Escape'); // 표를 통째로 고른다
  await openDialog(page, 'table:cell-props');
  await page.click('.dialog-tab[data-tab="border"]');
  assert.deepEqual(await widthList(page), { value: String(MM_1_5), labels: WIDTHS });
});
