/**
 * Word 와 표·그림을 주고받는다.
 *
 * - 붙이기: Word 는 HTML 에 `file://` 그림 주소만 적고 그림 자체는 RTF 의 `\pict` 에 넣는다.
 * - 복사: 본문을 드래그해 복사하면 글 사이의 표와 그림도 HTML 에 순서대로 담긴다.
 */
import { assert, createNewDocument, runTest } from './helpers.mjs';

const PNG = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC';
const hex = Buffer.from(PNG, 'base64').toString('hex');
const rtf = String.raw`{\rtf1{\*\shppict{\pict{\*\picprop{\sp{\sn shapeType}{\sv 75}}}\picw635\pich635\picwgoal360\pichgoal360\pngblip\bliptag1{\*\blipuid 9b7d5ceabad8dcc6e217df3fe9cc2ffd}
${hex}}}{\nonshppict{\pict\picw635\pich635\wmetafile8{\*\blipuid 9b7d5ceabad8dcc6e217df3fe9cc2ffd}
${'010009000003'.repeat(8)}}}\par}`;
const html = `<p>앞</p><table border="1"><tr><td style="background-color:#ffcc00">가</td><td>나</td></tr></table>
<p><img width="24" height="24" src="file:///C:/clip_image001.png"></p><p>뒤</p>`;

runTest('Word 와 표·그림을 복사하고 붙인다', async ({ page }) => {
  await createNewDocument(page);
  await page.evaluate(({ html, rtf }) => {
    const data = new DataTransfer();
    data.setData('text/html', html);
    data.setData('text/rtf', rtf);
    window.__inputHandler.focus();
    window.__inputHandler.textarea.dispatchEvent(new ClipboardEvent('paste', {
      clipboardData: data, bubbles: true, cancelable: true,
    }));
  }, { html, rtf });
  await page.waitForFunction(() => window.__wasm.getParagraphCount(0) > 1, { timeout: 5000 });

  await page.keyboard.down('Control');
  await page.keyboard.press('a');
  await page.keyboard.up('Control');
  const copied = await page.evaluate(() => {
    const data = new DataTransfer();
    window.__inputHandler.textarea.dispatchEvent(new ClipboardEvent('copy', {
      clipboardData: data, bubbles: true, cancelable: true,
    }));
    return data.getData('text/html');
  });
  const order = ['>앞<', '<table', '>가<', '>나<', '</table>', `<img src="data:image/png;base64,${PNG}"`, '>뒤<'];
  const positions = order.map(part => copied.indexOf(part));
  assert(positions.every((at, index) => at >= 0 && (index === 0 || at > positions[index - 1])),
    `붙인 Word 그림과 표가 복사한 HTML 에 순서대로 있다: ${JSON.stringify(positions)}`);
});
