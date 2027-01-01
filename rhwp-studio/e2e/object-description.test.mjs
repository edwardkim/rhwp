/**
 * [#10643] 설명이 빠진 그림을 모아 적고, 한 번에 되돌리고, 본문 접근성 트리에서 읽히는지 검사한다.
 */
import { assert, clickEditArea, loadHwpFile, runTest, setTestCase } from './helpers.mjs';

const settle = (page, ms = 400) => page.evaluate(value => new Promise(resolve => setTimeout(resolve, value)), ms);
const objects = page => page.evaluate(() => window.__wasm.getDescribedObjects());
const open = async page => {
  await page.click('[data-menu="tool"] .menu-title');
  await page.click('[data-cmd="tool:object-descriptions"]');
  await page.waitForSelector('.od-body');
  await settle(page);
};
const dialog = page => page.evaluate(() => {
  const root = document.querySelector('.od-body')?.closest('.dialog-wrap');
  if (!root) return null;
  const rows = [...root.querySelectorAll('.od-row')];
  return {
    label: root.getAttribute('aria-label'),
    summary: root.querySelector('[role="status"]').textContent,
    shown: rows.filter(row => !row.hidden).length,
    rows: rows.length,
    previews: [...root.querySelectorAll('.od-preview img')].filter(image => image.naturalWidth > 0).length,
    focus: document.activeElement.id,
    inside: root.contains(document.activeElement),
    invalid: root.querySelectorAll('[aria-invalid="true"]').length,
    error: [...root.querySelectorAll('.od-error')].map(item => item.textContent).join(''),
  };
});
const confirm = page => page.evaluate(() =>
  document.querySelector('.od-body').closest('.dialog-wrap').querySelector('.dialog-btn-primary').click());

runTest('그림 설명 (#10643)', async ({ page }) => {
  setTestCase('설명이 없는 그림을 보여 준다');
  await loadHwpFile(page, 'kps-ai.hwp');
  await clickEditArea(page);
  const before = await objects(page);
  const missing = before.filter(item => !item.description).length;
  assert(missing >= 2, `설명 없는 그림이 있다 (${missing}/${before.length})`);
  await open(page);
  const first = await dialog(page);
  assert(first.shown === missing && first.rows === before.length, `빠진 것만 보인다 (${first.shown}/${first.rows})`);
  assert(first.summary.includes(`${missing}개`), first.summary);
  assert(first.previews > 0, `미리보기를 그린다 (${first.previews})`);
  assert(first.focus.startsWith('od-input-') && first.label === '그림 설명', '첫 입력칸에 포커스가 있다');

  setTestCase('초점은 대화상자 안에서 돌고 Esc는 버린다');
  await page.keyboard.down('Shift');
  for (let step = 0; step < 4; step++) await page.keyboard.press('Tab');
  await page.keyboard.up('Shift');
  assert((await dialog(page)).inside, 'Shift+Tab이 밖으로 나가지 않는다');
  await page.evaluate(() => document.querySelector('.od-row:not([hidden]) textarea').focus());
  await page.keyboard.type('버릴 글');
  await page.keyboard.press('Escape');
  await settle(page);
  assert(await dialog(page) === null && JSON.stringify(await objects(page)) === JSON.stringify(before), 'Esc는 적용하지 않는다');

  setTestCase('여러 그림을 적용하고 한 번에 되돌린다');
  await open(page);
  const at = await page.evaluate(() => {
    const shown = [...document.querySelectorAll('.od-row')].map((row, index) => [row, index]).filter(([row]) => !row.hidden);
    const set = (row, text) => {
      const input = row.querySelector('textarea');
      input.value = text;
      input.dispatchEvent(new Event('input', { bubbles: true }));
    };
    set(shown[0][0], '첫 그림의 뜻');
    set(shown[1][0], '그림입니다.');
    return [shown[0][1], shown[1][1]];
  });
  await confirm(page);
  await settle(page);
  const refused = await dialog(page);
  assert(refused?.invalid === 1 && refused.error && refused.focus === `od-input-${at[1]}`,
    `읽을 수 없는 설명만 남긴다 (${JSON.stringify(refused)})`);
  await page.evaluate(index => { document.querySelector(`#od-input-${index}`).value = ''; }, at[1]);
  await page.focus(`#od-input-${at[1]}`);
  await page.keyboard.type('둘째 그림의 뜻');
  await confirm(page);
  await settle(page, 700);
  const saved = await objects(page);
  assert(await dialog(page) === null, '모두 적용하면 닫힌다');
  assert(saved[at[0]].description === '첫 그림의 뜻' && saved[at[1]].description === '둘째 그림의 뜻', '문서에 남는다');

  const labels = () => page.evaluate(target => window.__wasm.getPageCount?.() !== 0
    && JSON.parse(window.__wasm.doc.getPageTextRanges(target, 0, 512)).regions.map(region => region.label), saved[at[0]].page);
  const read = await labels();
  assert(read.includes('첫 그림의 뜻'), `본문 접근성 자료에 나온다 (${JSON.stringify(read)})`);

  await clickEditArea(page);
  for (let step = 0; step < 2; step++) {
    await page.keyboard.down('Control');
    await page.keyboard.press('z');
    await page.keyboard.up('Control');
    await settle(page, 700);
  }
  assert(JSON.stringify(await objects(page)) === JSON.stringify(before), '되돌리면 원래 문서다');

  setTestCase('그림이 없는 문서');
  await loadHwpFile(page, 'form-01.hwp');
  if (!(await objects(page)).length) {
    await open(page);
    const none = await dialog(page);
    assert(none.rows === 0 && none.inside, '빈 목록에서도 대화상자를 조작할 수 있다');
    await page.keyboard.press('Escape');
  }
});
