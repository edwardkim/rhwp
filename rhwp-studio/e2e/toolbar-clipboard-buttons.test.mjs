/**
 * 기본 도구 상자의 오려두기·복사하기·붙이기 단추와 편집 메뉴 [붙이기]가 실제로 동작하는지 검사한다.
 *
 * 웹 페이지에서는 document.execCommand('paste')가 늘 false라, 붙이기 명령은 클립보드 읽기 API로
 * 받은 내용을 Ctrl+V와 같은 paste 처리로 넘겨야 한다. 읽기 권한이 없으면 편집기 안에서 복사한
 * 내용을 붙인다.
 */
import nodeAssert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

const button = icon => `#icon-toolbar .tb-btn:has(.${icon})`;

const bodyText = page => page.evaluate(() => {
  const wasm = window.__wasm;
  return Array.from({ length: wasm.getParagraphCount(0) }, (_, index) =>
    wasm.getTextRange(0, index, 0, wasm.getParagraphLength(0, index)));
});

const waitForBody = (page, expected) => page.waitForFunction(text => {
  const wasm = window.__wasm;
  return wasm.getTextRange(0, 0, 0, wasm.getParagraphLength(0, 0)) === text;
}, { timeout: 5000 }, expected).catch(async () => {
  nodeAssert.deepEqual(await bodyText(page), [expected]);
});

async function newDocumentWithSelection(page, text) {
  await createNewDocument(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await page.keyboard.type(text);
  await page.keyboard.down('Shift');
  await page.keyboard.press('Home');
  await page.keyboard.up('Shift');
}

runTest('도구 상자 오려두기·복사하기·붙이기 단추와 메뉴 붙이기', async ({ browser, page }) => {
  // 임시 headless 프로필에서만 권한을 바꾼다.
  if (browser._isRemote) return;
  const context = browser.defaultBrowserContext();
  const origin = new URL(page.url()).origin;
  await context.overridePermissions(origin, ['clipboard-read', 'clipboard-write', 'clipboard-sanitized-write']);

  await newDocumentWithSelection(page, 'abc');
  await page.click(button('icon-copy'));
  await page.keyboard.press('End');
  await page.click(button('icon-paste'));
  await waitForBody(page, 'abcabc');

  await newDocumentWithSelection(page, 'cut');
  await page.click(button('icon-cut'));
  await waitForBody(page, '');
  await page.click(button('icon-paste'));
  await waitForBody(page, 'cut');

  // 다른 프로그램에서 복사한 글: 편집 메뉴 [붙이기]
  await createNewDocument(page);
  await page.evaluate(() => navigator.clipboard.writeText('outside'));
  await page.evaluate(() => window.__inputHandler.focus());
  await page.click('.menu-item[data-menu="edit"] .menu-title');
  await page.click('.menu-item[data-menu="edit"] .md-item[data-cmd="edit:paste"]');
  await waitForBody(page, 'outside');

  // 읽기 권한이 없으면 편집기 안에서 복사한 내용을 붙인다.
  await context.overridePermissions(origin, ['clipboard-sanitized-write']);
  await newDocumentWithSelection(page, 'in');
  await page.click(button('icon-copy'));
  await page.keyboard.press('End');
  await page.click(button('icon-paste'));
  await waitForBody(page, 'inin');

  // 권한 대화상자가 떠 있는 동안 다른 문서를 열면 이전 요청을 새 문서에 적용하지 않는다.
  await page.evaluate(() => {
    navigator.clipboard.read = () => new Promise(resolve => {
      window.finishDelayedClipboard = () => resolve([{
        types: ['text/plain'],
        getType: async () => new Blob(['stale text'], { type: 'text/plain' }),
      }]);
    });
  });
  await page.click(button('icon-paste'));
  await page.waitForFunction(() => typeof window.finishDelayedClipboard === 'function');
  await createNewDocument(page);
  await page.evaluate(() => window.finishDelayedClipboard());
  await new Promise(resolve => setTimeout(resolve, 150));
  nodeAssert.deepEqual(await bodyText(page), [''], '이전 문서의 늦은 붙이기는 새 문서에 적용되지 않는다');
});
