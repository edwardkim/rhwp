/**
 * 한글 조합 표시가 문서에 그려진 글자의 크기·글꼴·자리를 그대로 보여 주는지 검사한다.
 *
 * 조합 표시는 0.5초마다 켜졌다 꺼진다. 켜졌을 때 글자를 따로 그리면 꺼졌을 때 보이는 문서
 * 글자와 달라 글자가 커졌다 작아졌다 한다. 켜진 화면은 꺼진 화면을 흑백 반전한 것과 같아야 한다.
 */
import nodeAssert from 'node:assert/strict';
import { PNG } from 'pngjs';
import { runTest, createNewDocument } from './helpers.mjs';

const TOLERANCE = 24;

const showOverlay = (page, visible) => page.evaluate(async on => {
  const overlay = document.querySelector('#scroll-content .caret-composition');
  window.__inputHandler.caret.stopBlink();
  overlay.style.opacity = on ? '1' : '0';
  await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
}, visible);

/** 조합 상자 안쪽 화면. 가장자리의 부분 화소는 뺀다. */
async function captureOverlayArea(page) {
  const clip = await page.evaluate(() => {
    const box = document.querySelector('#scroll-content .caret-composition').getBoundingClientRect();
    const x = Math.ceil(box.left) + 1;
    const y = Math.ceil(box.top) + 1;
    return { x, y, width: Math.floor(box.right) - 1 - x, height: Math.floor(box.bottom) - 1 - y };
  });
  return PNG.sync.read(Buffer.from(await page.screenshot({ clip })));
}

async function compose(page, client, text) {
  await client.send('Input.imeSetComposition', { text, selectionStart: text.length, selectionEnd: text.length });
  await page.waitForFunction(
    expected => {
      const wasm = window.__wasm;
      return wasm.getTextRange(0, 0, 0, wasm.getParagraphLength(0, 0)).endsWith(expected)
        && document.querySelector('#scroll-content .caret-composition').style.display === 'block'
        && !window.__canvasView.rendererSelectionPending;
    },
    { timeout: 5000 },
    text,
  );
  await page.evaluate(() => document.fonts.ready);
  await new Promise(resolve => setTimeout(resolve, 300));
}

async function assertOverlayInvertsPage(page, name) {
  await showOverlay(page, false);
  const off = await captureOverlayArea(page);
  await showOverlay(page, true);
  const on = await captureOverlayArea(page);
  let ink = 0;
  let different = 0;
  const pixels = off.width * off.height;
  for (let i = 0; i < off.data.length; i += 4) {
    if (off.data[i] < 128) ink += 1;
    if ([0, 1, 2].some(c => Math.abs(255 - off.data[i + c] - on.data[i + c]) > TOLERANCE)) different += 1;
  }
  nodeAssert.ok(ink > pixels * 0.02, `${name}: 조합 글자가 문서에 그려져 있어야 한다 (${ink}/${pixels})`);
  nodeAssert.ok(different <= pixels * 0.01,
    `${name}: 조합 표시가 문서 글자와 다르다 (${different}/${pixels} 화소)`);
}

await runTest('한글 조합 표시와 문서 글자 모양', async ({ page }) => {
  const client = await page.createCDPSession();
  for (const [name, fontSize] of [['10pt', 1000], ['40pt', 4000]]) {
    await createNewDocument(page);
    await page.evaluate(size => {
      window.__inputHandler.focus();
      window.__inputHandler.applyCharFormat({ fontSize: size });
    }, fontSize);
    await page.keyboard.type('A ');
    await compose(page, client, '한');
    await assertOverlayInvertsPage(page, name);
    await client.send('Input.insertText', { text: '한' });
  }
  await client.detach();
});
