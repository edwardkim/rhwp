// Follow ten Korean syllables through a continuous two-set IME stream on handbook page 2.
// Pixel references come from the same page in a separate, paced composition.
import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { PNG } from 'pngjs';
import { createPage, closeBrowser, launchBrowser } from './helpers.mjs';

const phrase = '가나다라마바사아자차';
const initials = 'ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊ';
const finals = 'ㄱ ㄲ ㄳ ㄴ ㄵ ㄶ ㄷ ㄹ ㄺ ㄻ ㄼ ㄽ ㄾ ㄿ ㅀ ㅁ ㅂ ㅄ ㅅ ㅆ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ'.split(' ');
const filename = '2025 행정업무운영 편람(최종).hwpx';
const fixture = fileURLToPath(new URL('../../samples/' + filename, import.meta.url));
const suffix = process.argv.includes('--suffix') ? '뒤글자' : '';
const base = process.env.VITE_URL ?? 'http://localhost:7700';
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const interval = Number(process.argv.find(a => a.startsWith('--interval='))?.split('=')[1] ?? 30);
const rounds = Number(process.argv.find(a => a.startsWith('--rounds='))?.split('=')[1] ?? 3);
assert.ok(Number.isFinite(interval) && interval > 0 && Number.isInteger(rounds) && rounds > 0);

function typingSteps() {
  const result = [{ kind: 'update', text: initials[0], key: 0, prefix: '' }];
  for (let i = 0; i < phrase.length; i++) {
    // Adding the next onset first makes it the current syllable's coda. Its vowel
    // then commits the previous syllable and starts another preedit in the same turn.
    const prefix = phrase.slice(0, i);
    result.push({ kind: 'update', text: phrase[i], key: 2 * i + 1, prefix });
    if (i + 1 < phrase.length) {
      const joined = String.fromCharCode(phrase.charCodeAt(i) + 1 + finals.indexOf(initials[i + 1]));
      result.push({ kind: 'update', text: joined, key: 2 * i + 2, prefix });
    }
    result.push({ kind: 'commit', text: phrase[i], key: 2 * i + 3, prefix });
  }
  return result;
}
const steps = typingSteps();

let hostContext;
async function openFixture(browser) {
  // A host run must never resize, reload or close the maintainer's existing tabs.
  const page = hostContext ? await hostContext.newPage() : await createPage(browser, 1280, 900);
  if (hostContext) {
    await page.setViewport({width: 1280, height: 900, deviceScaleFactor: 1});
    await page.bringToFront();
  }
  await page.setBypassServiceWorker(true);
  await page.goto(base, {waitUntil: 'domcontentloaded'});
  await page.waitForFunction(() => document.querySelector('#scroll-content canvas'));
  await page.evaluate(() => {
    window.rapidFontDialog = setInterval(() => {
      const proceed = [...document.querySelectorAll('button')].find(button =>
        button.offsetWidth && ['대체 글꼴로 보기', '그대로 보기'].includes(button.textContent.trim()));
      proceed?.click();
    }, 100);
  });
  const fileInput = await page.$('#file-input');
  if (process.argv.includes('--mode=headless')) {
    await fileInput.uploadFile(fixture);
  } else {
    // A host browser cannot open a path on the client filesystem.
    await fileInput.evaluate((el, name, b64) => {
      const file = new File([Uint8Array.from(atob(b64), c => c.charCodeAt(0))], name);
      const transfer = new DataTransfer();
      transfer.items.add(file);
      el.files = transfer.files;
      el.dispatchEvent(new Event('change', {bubbles: true}));
    }, filename, (await readFile(fixture)).toString('base64'));
  }
  await page.waitForFunction(() => document.querySelector('#scroll-container').scrollHeight > 300_000,
    {timeout: 90000});
  await page.evaluate(() => {
    clearInterval(window.rapidFontDialog);
    document.querySelector('#scroll-container').scrollTop = 991;
  });
  await page.waitForFunction(() => [...document.querySelectorAll('#scroll-content canvas')].some(el =>
    el.width > 1 && el.offsetTop > 800 && el.offsetTop < 1600), {timeout: 30000});
  assert.equal(await page.$('.viewport-document-dialog'), null);
  // This is the ordinary 100% zoom geometry of physical page 2's blank first
  // paragraph (sec 0, paragraph 2). Reject a changed projection or cursor hit.
  const point = await page.$$eval('#scroll-content canvas', canvases => {
    const page2 = canvases.find(canvas => canvas.offsetTop > 800 && canvas.offsetTop < 1600);
    const r = page2.getBoundingClientRect();
    const scale = r.width / 740.8;
    return {x: r.left + 106 * scale, y: r.top + 191.85 * scale};
  });
  await page.mouse.click(point.x, point.y);
  await page.waitForFunction(() => document.activeElement?.getAttribute('aria-label') === '문서 편집 입력');
  const caret = await page.$eval('#scroll-content .caret', el => {
    const r = el.getBoundingClientRect();
    return {x: Math.floor(r.x), y: Math.floor(r.y), height: Math.ceil(r.height)};
  });
  assert.ok(Math.abs(caret.x - point.x) < 3 && Math.abs(caret.y + caret.height / 2 - point.y) < 4,
    'expected the page 2 body caret under the actual click: ' + JSON.stringify({point, caret}));
  // Cursor blinking itself is unrelated to ink progress. Show its visible phase
  // whenever the editor displays it; keep composition/caret position unchanged.
  await page.addStyleTag({content:'#scroll-content .caret { opacity: 1 !important; }'});
  if (suffix) {
    await page.keyboard.sendCharacter(suffix);
    await page.keyboard.press('Home');
  }
  await page.evaluate(() => {
    window.rapidKoreanEvents = [];
    for (const type of ['compositionupdate', 'compositionend']) {
      document.addEventListener(type, event => window.rapidKoreanEvents.push({
        type, data: event.data, time: performance.timeOrigin + event.timeStamp,
        received: performance.timeOrigin + performance.now(),
      }), true);
    }
  });
  return { page, client: await page.createCDPSession(), caret };
}

async function send(client, step) {
  if (step.kind === 'update') {
    await client.send('Input.imeSetComposition', { text: step.text, selectionStart: 1, selectionEnd: 1 });
  } else {
    await client.send('Input.insertText', { text: step.text });
  }
}

function crop(bytes, caret) {
  const png = PNG.sync.read(bytes);
  const left = caret.x - 2, top = caret.y - 2, width = 250, height = caret.height + 4;
  assert.ok(left >= 0 && top >= 0 && left + width <= png.width && top + height <= png.height);
  const pixels = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) {
    const start = ((top + y) * png.width + left) * 4;
    png.data.copy(pixels, y * width * 4, start, start + width * 4);
  }
  return pixels;
}

async function references(browser) {
  const { page, client, caret } = await openFixture(browser);
  try {
    const images = [crop(await page.screenshot(), caret)];
    for (const step of steps) {
      await send(client, step);
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      await delay(75);
      images.push(crop(await page.screenshot(), caret));
    }
    assert.ok(images[0] && !images.at(-1).equals(images[0]), 'ten glyphs must change the input area');
    return images;
  } finally { await page.close(); }
}

function percentile(samples, fraction) {
  return [...samples].sort((a,b) => a-b)[Math.ceil(samples.length * fraction) - 1];
}

async function run(browser, refs, round) {
  const { page, client, caret } = await openFixture(browser);
  const frames = [];
  const capture = frame => {
    frames.push({ time: frame.metadata.timestamp * 1000, data: frame.data });
    void client.send('Page.screencastFrameAck', { sessionId: frame.sessionId }).catch(() => {});
  };
  try {
    const initial = crop(await page.screenshot(), caret);
    assert.ok(initial.equals(refs[0]), 'reference and rapid run must begin with identical pixels');
    client.on('Page.screencastFrame', capture);
    await client.send('Page.startScreencast', {format: 'png', everyNthFrame: 1});
    await delay(150);
    // Timestamp CDP sends in the browser's clock, also for a Windows host
    // attached from WSL. Pick the shortest round trip to bound midpoint error.
    const clocks = [];
    for (let i = 0; i < 5; i++) {
      const before = performance.timeOrigin + performance.now();
      const remote = await page.evaluate(() => performance.timeOrigin + performance.now());
      const after = performance.timeOrigin + performance.now();
      clocks.push({rtt: after - before, offset: remote - (before + after) / 2});
    }
    const clock = clocks.sort((a, b) => a.rtt - b.rtt)[0];
    const start = performance.now();
    const sent = [], replies = [];
    for (const step of steps) {
      const wait = start + step.key * interval - performance.now();
      if (wait > 0) await delay(wait);
      sent.push(performance.timeOrigin + performance.now() + clock.offset);
      // A blocked renderer can acknowledge an input command hundreds of ms late.
      // Dispatch the next physical key on time, independent of that acknowledgement.
      replies.push(send(client, step));
    }
    await Promise.all(replies);
    await delay(1000);
    await client.send('Page.stopScreencast');
    const rawEvents = await page.evaluate(() => window.rapidKoreanEvents);
    let eventIndex = 0;
    // Select and copy via the ordinary document editor to check the actual text
    // behind the rendered pixels, including text following the insertion point.
    await page.keyboard.press('End');
    await page.keyboard.down('Shift');
    try { await page.keyboard.press('Home'); }
    finally { await page.keyboard.up('Shift'); }
    const copied = await page.evaluate(() => {
      const data = new DataTransfer();
      document.activeElement.dispatchEvent(new ClipboardEvent('copy', {clipboardData: data, bubbles: true, cancelable: true}));
      return data.getData('text/plain');
    });
    assert.equal(copied, phrase + suffix);

    const events = steps.map(step => {
      const type = step.kind === 'commit' ? 'compositionend' : 'compositionupdate';
      // Chrome may emit a final compositionupdate while committing the old
      // temporary coda. Account for that event without treating it as a new key.
      while (eventIndex < rawEvents.length) {
        const event = rawEvents[eventIndex++];
        if (event.type === type && event.data === step.text) return event;
      }
      throw new Error('Unobserved IME step ' + step.kind + ' ' + step.text + ' events=' + JSON.stringify(rawEvents));
    });
    const recognized = [];
    const unknown = [];
    const traceDir = process.env.FRAME_OUTPUT;
    if (traceDir) await mkdir(traceDir, {recursive: true});
    for (const frame of frames) {
      const pixels = crop(Buffer.from(frame.data, 'base64'), caret);
      const idx = refs.findIndex(ref => ref.equals(pixels));
      if (traceDir) {
        const png = new PNG({width: 250, height: caret.height + 4});
        pixels.copy(png.data);
        await writeFile(`${traceDir}/r${round}-${frame.time.toFixed(1)}-s${idx}.png`, PNG.sync.write(png));
      }
      if (idx < 0) { unknown.push(Math.round(frame.time - sent[0])); continue; }
      if (idx === recognized.at(-1)?.step) continue;
      recognized.push({time: frame.time, step: idx});
    }
    assert.equal(recognized.at(-1)?.step, steps.length, 'last frame must contain the ten committed syllables');
    const progress = recognized.filter(f => f.step > 0);
    const first = sent[0];
    const last = sent.at(-1);
    const beforeEnd = progress.filter(f => f.time < last);
    // When a fast stream skips a fleeting coda, the first later state is the point
    // by which that key has had a visible effect. Also report exact-state coverage.
    const visible = events.map((event, i) => {
      const paint = progress.find(f => f.step >= i+1 && f.time >= event.received);
      assert.ok(paint, 'no painted result for step ' + (i+1));
      return paint.time;
    });
    const keyToVisible = visible.map((time, i) => time - sent[i]);
    const domToVisible = visible.map((time, i) => time - events[i].received);
    const gaps = progress.map((f, i) => f.time - (i ? progress[i-1].time : first));
    const stages = progress.map(f => ({
      ms: Math.round(f.time-first), step: f.step,
      text: steps[f.step-1].prefix + steps[f.step-1].text,
      newestEvent: events.filter(e => e.time <= f.time).length,
    }));
    if (!process.argv.includes('--record-baseline')) {
      assert.ok(beforeEnd.some(frame => frame.step < steps.length), 'no intermediate text was visible before the final key');
    }
    return {
      copied, interval, clockRttMs: Number(clock.rtt.toFixed(2)), durationMs: Math.round(last-first),
      domDeliveryP95Ms: Math.round(percentile(events.map((e,i) => e.time-sent[i]), .95)),
      longestGapMs: Math.round(Math.max(...gaps)),
      firstPaintMs: Math.round(progress[0].time-first), lastPaintMs: Math.round(progress.at(-1).time-last),
      keyToVisibleP95Ms: Math.round(percentile(keyToVisible, .95)), keyToVisibleMaxMs: Math.round(Math.max(...keyToVisible)),
      domToVisibleP95Ms: Math.round(percentile(domToVisible, .95)), domToVisibleMaxMs: Math.round(Math.max(...domToVisible)),
      visibleAtRelease: beforeEnd.length ? stages[beforeEnd.length-1].text : '',
      capturedFrames: frames.length, unmatchedFrames: unknown.length, unmatchedMs: unknown, stages,
    };
  } finally {
    client.off('Page.screencastFrame', capture);
    await page.close();
  }
}

const browser = await launchBrowser();
try {
  if (!process.argv.includes('--mode=headless')) hostContext = await browser.createBrowserContext();
  const refs = await references(browser);
  const results = [];
  for (let i = 0; i < rounds; i++) {
    const result = await run(browser, refs, i+1);
    console.log(JSON.stringify(result));
    results.push(result);
  }
  if (process.env.MEASUREMENT_OUTPUT) {
    await writeFile(process.env.MEASUREMENT_OUTPUT, JSON.stringify({browser: await browser.version(), steps, results}, null, 2) + '\n');
  }
} finally {
  if (hostContext) await hostContext.close();
  await closeBrowser(browser);
}
