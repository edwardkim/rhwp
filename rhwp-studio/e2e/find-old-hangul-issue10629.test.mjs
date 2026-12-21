/** #10629. 붙여 쓴 옛한글의 선택 범위와 치환·실행 취소 결과를 원문 문자로 비교한다. */
import assert from 'node:assert/strict';
import { createNewDocument, runTest } from './helpers.mjs';

const pua = '\uF53A글';
const jamo = '\u1112\u119E\u11AB글';

await runTest('한양 PUA와 첫가끝 혼용 본문의 찾기와 바꾸기', async ({ page }) => {
  await page.evaluate(() => {
    document.querySelector('.skin-onboarding-card')?.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }));
    const start = [...document.querySelectorAll('button.dialog-btn-primary')]
      .find(b => b.offsetParent !== null && ['시작하기', 'Get Started'].includes(b.textContent.trim()));
    start?.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }));
    start?.click();
  });
  await createNewDocument(page);
  const ctrl = async key => {
    await page.keyboard.down('Control');
    await page.keyboard.press(key);
    await page.keyboard.up('Control');
  };
  const focusBody = () => page.evaluate(() => window.__inputHandler.textarea.focus());
  const selection = () => page.evaluate(() => {
    const range = window.__inputHandler.getSelection();
    return [range?.start.charOffset, range?.end.charOffset];
  });
  const text = () => page.evaluate(() => window.__wasm.getTextRange(0, 0, 0, 100));
  const original = pua + jamo;
  await focusBody();
  await page.keyboard.sendCharacter(original);
  assert.equal(await text(), original);
  await ctrl('F2');
  await page.waitForSelector('.find-dialog-input', { visible: true });
  const [find, replace] = await page.$$('.find-dialog-input');
  const [prev, next, one, all] = await page.$$('.find-dialog-buttons button');
  const fill = async (field, value) => {
    await field.evaluate(input => { input.focus(); input.select(); });
    await page.keyboard.sendCharacter(value);
  };
  const undo = async () => {
    await focusBody();
    await ctrl('KeyZ');
    assert.equal(await text(), original);
  };
  await fill(find, jamo);
  await next.click();
  assert.deepEqual(await selection(), [0, 2]);
  await next.click();
  assert.deepEqual(await selection(), [2, 6]);
  await prev.click();
  assert.deepEqual(await selection(), [0, 2]);
  await fill(replace, '바꿈');
  await one.click();
  assert.equal(await text(), '바꿈' + jamo);
  await undo();
  await fill(find, pua);
  await all.click();
  assert.equal(await text(), '바꿈바꿈');
  await undo();

  // 대화상자를 닫은 뒤에도 선택 끝에 붙은 낱말을 건너뛰지 않아야 한다.
  await fill(find, jamo);
  await next.click();
  if ((await selection())[0] !== 0) await next.click();
  assert.deepEqual(await selection(), [0, 2]);
  await page.keyboard.press('Escape');
  await page.waitForSelector('.find-dialog-input', { hidden: true });
  await focusBody();
  await ctrl('KeyL');
  assert.deepEqual(await selection(), [2, 6]);
});
