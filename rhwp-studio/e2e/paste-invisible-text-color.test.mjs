import { assert, createNewDocument, runTest } from './helpers.mjs';

const CASES = [
  ['다크 화면 WebKit이 넣은 기본 흰 글자색은 지운다',
    '<p style="caret-color: rgb(255, 255, 255); color: rgb(255, 255, 255);">plain</p>', 'plain', '#000000'],
  ['다크 페이지의 밝은 글자색과 어두운 배경은 지운다',
    '<span style="color: rgb(230, 237, 243); background-color: rgb(13, 17, 23);">page</span>', 'page', '#000000'],
  ['명시한 유채색은 남긴다', '<p style="color: rgb(208, 0, 0);">red</p>', 'red', '#d00000'],
];

runTest('외부 HTML 붙여넣기에서 흰 종이에 안 보이는 글자색을 걷어 낸다', async ({ page }) => {
  for (const [name, html, text, color] of CASES) {
    await createNewDocument(page);
    const pasted = await page.evaluate((value) => {
      const data = new DataTransfer();
      data.setData('text/html', value);
      window.__inputHandler.textarea.dispatchEvent(new ClipboardEvent('paste', {
        clipboardData: data, bubbles: true, cancelable: true,
      }));
      const wasm = window.__wasm;
      for (let index = 0; index < wasm.getParagraphCount(0); index += 1) {
        const length = wasm.getParagraphLength(0, index);
        if (length) {
          return {
            text: wasm.getTextRange(0, index, 0, length),
            color: wasm.getCharPropertiesAt(0, index, 0).textColor,
          };
        }
      }
      return null;
    }, html);
    assert(pasted?.text === text && pasted?.color === color, `${name}: ${JSON.stringify(pasted)}`);
  }
});
