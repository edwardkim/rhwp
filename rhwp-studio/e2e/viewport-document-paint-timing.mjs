// Optional measurement for viewport-document-edit.test.mjs. Run in Chrome with --measure.
// Compare the input region of actual compositor frames with the settled pixels for each keystroke.
import assert from 'node:assert/strict';
import { PNG } from 'pngjs';

function crop(bytes, point) {
  const image = PNG.sync.read(bytes);
  const left = Math.max(0, Math.floor(point.x) - 6);
  const top = Math.max(0, Math.floor(point.y) - 14);
  const right = Math.min(image.width, left + 180);
  const bottom = Math.min(image.height, top + 32);
  const region = Buffer.alloc((right - left) * (bottom - top) * 4);
  for (let y = top; y < bottom; y++) {
    const start = (y * image.width + left) * 4;
    image.data.copy(region, (y - top) * (right - left) * 4, start, start + (right - left) * 4);
  }
  return region;
}

export async function measureTyping(page, client, selector, point, mode) {
  const frames = [];
  const listener = frame => {
    frames.push({ time: frame.metadata.timestamp * 1000, bytes: Buffer.from(frame.data, 'base64') });
    void client.send('Page.screencastFrameAck', { sessionId: frame.sessionId }).catch(() => {});
  };
  await page.evaluate(() => {
    window.viewportInputTimes = [];
    for (const type of ['compositionupdate', 'compositionend', 'beforeinput']) {
      document.addEventListener(type, event => window.viewportInputTimes.push({
        type, data: event.data, time: performance.timeOrigin + event.timeStamp,
      }), true);
    }
  });
  const steps = [];
  let previousPixels = crop(await page.screenshot(), point);
  client.on('Page.screencastFrame', listener);
  await client.send('Page.startScreencast', { format: 'png', everyNthFrame: 1 });
  try {
    for (const [i, syllable] of Array.from('가나다라마바사').entries()) {
      const sequence = mode === 'plain' ? [['plain', syllable]]
        : [['update', 'ㄱㄴㄷㄹㅁㅂㅅ'[i]], ['update', syllable], ['commit', syllable]];
      for (const [kind, text] of sequence) {
        const before = await page.$eval(selector, el => ({
          revision: el.dataset.revision, eventIndex: window.viewportInputTimes.length,
        }));
        if (kind === 'update') {
          await client.send('Input.imeSetComposition', { text, selectionStart: 1, selectionEnd: 1 });
        } else {
          await client.send('Input.insertText', { text });
        }
        await page.waitForFunction((sel, revision, kind) => {
          const root = document.querySelector(sel);
          if (kind === 'commit') return !root.querySelector('.viewport-document-preedit:not([hidden])');
          return root.dataset.revision !== revision;
        }, { polling: 'raf', timeout: 10000 }, selector, before.revision, kind);
        const type = { plain: 'beforeinput', update: 'compositionupdate', commit: 'compositionend' }[kind];
        const time = await page.evaluate((i, type, text) =>
          window.viewportInputTimes.slice(i).find(event => event.type === type && event.data === text)?.time,
        before.eventIndex, type, text);
        assert.ok(Number.isFinite(time), 'missing input event for ' + text);
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
        const settled = crop(await page.screenshot(), point);
        assert.ok(!settled.equals(previousPixels), 'input produced no glyph or caret change: ' + text);
        steps.push({ kind, text, time, settled });
        previousPixels = settled;
      }
    }
  } finally {
    await client.send('Page.stopScreencast');
    client.off('Page.screencastFrame', listener);
  }
  const regions = frames.map(frame => ({ time: frame.time, pixels: crop(frame.bytes, point) }));
  return steps.map(({ kind, text, time, settled }, index) => {
    const nextEvent = steps[index + 1]?.time ?? Infinity;
    const match = regions.find(frame => frame.time >= time && frame.time < nextEvent && frame.pixels.equals(settled));
    assert.ok(match, 'no compositor frame matched the settled pixels for ' + text);
    return { kind, text, milliseconds: Math.round((match.time - time) * 10) / 10 };
  });
}
