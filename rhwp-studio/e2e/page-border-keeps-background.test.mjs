/**
 * 쪽 배경이 그림·그러데이션인 문서에서 테두리만 바꿔 설정해도 배경이 남는지 검사한다.
 * 창에서 '채우기 없음'을 직접 고르면 종전처럼 배경을 지운다.
 */
import assert from 'node:assert/strict';
import { loadHwpFile, runTest } from './helpers.mjs';

const pageBorder = page => page.evaluate(() => {
  const { fillType, borderTop } = window.__wasm.getPageBorderFill(0);
  return { fillType, top: borderTop.type };
});

async function openDialog(page) {
  await page.click('.menu-item[data-menu="page"] .menu-title');
  await page.click('.menu-item[data-menu="page"] .md-item[data-cmd="page:page-border"]');
  await page.waitForSelector('.page-border-side-btn');
}

async function confirmDialog(page) {
  await page.click('.dialog-wrap .dialog-btn-primary');
  await page.waitForSelector('.page-border-side-btn', { hidden: true });
}

runTest('테두리만 바꿔도 그림·그러데이션 쪽 배경이 남는다', async ({ page }) => {
  for (const [sample, kind] of [
    ['issue2816/imgbrush_total_page_fill.hwpx', 'image'],
    ['basic/NewYear_s_Day.hwp', 'gradient'],
  ]) {
    await loadHwpFile(page, sample);
    const before = await pageBorder(page);
    assert.equal(before.fillType, kind);

    await openDialog(page);
    await page.click('.page-border-side-btn[title="위쪽"]');
    await confirmDialog(page);
    const after = await pageBorder(page);
    assert.notEqual(after.top, before.top, '위쪽 테두리를 바꿨다');
    assert.equal(after.fillType, kind, `${sample}: 배경이 그대로다`);

    await openDialog(page);
    await page.click('.dialog-tab:nth-child(2)');
    await page.click('input[name="page-border-bg"][value="none"]');
    await confirmDialog(page);
    assert.equal((await pageBorder(page)).fillType, 'none');

    await page.evaluate(() => window.__inputHandler.performUndo());
    assert.equal((await pageBorder(page)).fillType, kind, '되돌리면 배경이 돌아온다');
  }
});
