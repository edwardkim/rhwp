// A delayed page-local resource must not block an edit on the already visible page.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { loadApp, runTest } from './helpers.mjs';

const fixtures = [
  { name: '2025 행정업무운영 편람(최종).hwpx', resource: 'font', front: 1, distant: 10, x: 105.9, y: 191 },
  { name: 'hwp3-sample14-hwp5.hwpx', resource: 'image', front: 0, distant: 3, x: 166.8, y: 139 },
];

await runTest('#10041 — 뒤쪽 글꼴·벡터 이미지가 지연되어도 현재 쪽 입력이 우선된다', async ({ page }) => {
  await page.goto((process.env.VITE_URL ?? 'http://localhost:7700') + '/src/core/viewport-document-client.ts');
  for (const fixture of fixtures) {
    const source = await readFile(new URL('../../samples/' + fixture.name, import.meta.url));
    const result = await page.evaluate(async ({ fixture, encoded }) => {
      const { ViewportDocumentClient } = await import('/src/core/viewport-document-client.ts');
      const bytes = Uint8Array.from(atob(encoded), c => c.charCodeAt(0));
      const latch = () => {
        let release;
        const promise = new Promise(resolve => { release = resolve; });
        return { promise, release };
      };
      const entered = [latch(), latch()], held = [latch(), latch()];
      let armed = false, requests = 0, firstSignal;
      const delay = async signal => {
        if (!armed || requests >= held.length) return;
        const index = requests++;
        if (!index) firstSignal = signal;
        entered[index].release();
        await held[index].promise;
      };
      const nativeDecode = HTMLImageElement.prototype.decode;
      if (fixture.resource === 'image') {
        HTMLImageElement.prototype.decode = async function () {
          const result = nativeDecode.call(this);
          result.catch(() => {}); // the host may release its image while the test holds its reply
          await delay();
          return result;
        };
      }
      const failures = [];
      const client = new ViewportDocumentClient(undefined, undefined, error => failures.push(error.message), {
        rendering: 'canvas2d',
        scale: 1,
        fonts: fixture.resource === 'font' ? async (_families, signal) => { await delay(signal); return []; } : undefined,
      });
      const discard = frame => { for (const page of frame.pages) page.bitmap?.close(); };
      const bounded = async (promise, operation) => {
        let timer;
        try {
          return await Promise.race([promise, new Promise((_, reject) => {
            timer = setTimeout(() => reject(new Error(operation + ' 대기 초과')), 20_000);
          })]);
        } finally { clearTimeout(timer); }
      };
      try {
        await client.setBackgroundEnabled(false);
        const first = await client.open(bytes, fixture.name);
        const visible = fixture.front === 0 ? first : await client.view(fixture.front);
        if (first !== visible) discard(first);
        const before = await client.hitTest(visible, fixture.front, fixture.x, fixture.y);
        discard(visible);
        armed = true;
        const distant = client.view(fixture.distant).then(frame => { discard(frame); return 'completed'; }, error => error.name);
        await bounded(entered[0].promise, '뒤쪽 첫 자원');
        armed = false;
        const start = performance.now();
        const front = await bounded(client.edit(fixture.front, { kind: 'replace', text: '한', deleteCount: 0 }, undefined, false), '현재 쪽 편집');
        const editMs = performance.now() - start;
        const after = front.cursor.position;
        discard(front);
        const cancelled = await bounded(distant, '이전 쪽 취소');
        armed = true;
        const next = client.view(fixture.distant);
        next.catch(() => {});
        await bounded(entered[1].promise, '뒤쪽 자원 재요청');
        let nextSettled = false;
        next.then(() => { nextSettled = true; }, () => { nextSettled = true; });
        held[0].release();
        await new Promise(resolve => setTimeout(resolve, 40));
        const staleIgnored = !nextSettled;
        held[1].release();
        discard(await bounded(next, '뒤쪽 새 자원'));
        return { before: before.position, after, editMs, cancelled, hostAbort: firstSignal?.aborted, staleIgnored, failures };
      } finally {
        for (const gate of held) gate.release();
        client.close();
        HTMLImageElement.prototype.decode = nativeDecode;
      }
    }, { fixture, encoded: source.toString('base64') });
    assert.equal(result.after.paragraphIndex, result.before.paragraphIndex);
    assert.equal(result.after.charOffset, result.before.charOffset + 1);
    assert.equal(result.cancelled, 'AbortError');
    if (fixture.resource === 'font') assert.equal(result.hostAbort, true);
    assert.equal(result.staleIgnored, true);
    assert.deepEqual(result.failures, []);
    console.log(fixture.resource, JSON.stringify(result));
  }
}, { skipLoadApp: true });

await runTest('#10041 — 입력과 Backspace 도중 화면에 들어온 다음 쪽 갱신', async ({ page }) => {
  await page.setViewport({width:1280, height:465});
  await loadApp(page, '?layout=viewport&background=paused');
  const caret = await page.evaluate(async () => {
    const { HwpDocument } = window.__wasm.getWasmModuleExports();
    const doc = HwpDocument.createEmpty();
    let bytes, caret;
    try {
      doc.createBlankDocument();
      doc.setPageDef(0, JSON.stringify({
        ...JSON.parse(doc.getPageDef(0)), width:29000, height:16700,
        marginLeft:3000, marginRight:3000, marginTop:2100, marginBottom:2100,
        marginHeader:0, marginFooter:0,
      }));
      // One more syllable wraps the first paragraph and moves body lines to page 2.
      const paragraphs = ['가'.repeat(23), ...Array.from({length:34}, (_, i) => '본문 확인 ' + (i + 1))];
      doc.beginBatch();
      for (const [index, text] of paragraphs.entries()) {
        doc.insertText(0, index, 0, text);
        if (index < paragraphs.length - 1) doc.splitParagraph(0, index, text.length);
      }
      doc.endBatch();
      caret = JSON.parse(doc.getCursorRect(0, 0, 1));
      bytes = doc.exportHwpx();
    } finally {
      doc.free();
    }
    const requestId = crypto.randomUUID();
    await new Promise((resolve, reject) => {
      const off = window.__eventBus.on('open-document-bytes:done', result => {
        if (result.requestId !== requestId) return;
        off();
        if (result.ok) resolve();
        else reject(new Error(result.error));
      });
      window.__eventBus.emit('open-document-bytes', {
        bytes, fileName:'page-boundary.hwpx', requestId, skipUnsavedGuard:true,
      });
    });
    return caret;
  });
  const first = '.viewport-document-page[data-page-index="0"]';
  const following = '.viewport-document-page[data-page-index="1"]';
  await page.waitForSelector(following + ' canvas');
  const point = await page.$eval(first, (sheet, caret) => {
    const bounds = sheet.getBoundingClientRect();
    return { x:bounds.left + caret.x + 0.3, y:bounds.top + caret.y + caret.height / 2 };
  }, caret);
  await page.mouse.click(point.x, point.y);
  await page.waitForSelector(first + ' .viewport-document-caret:not([hidden])');
  const initialPixels = await page.$eval(following + ' canvas', canvas => canvas.toDataURL());
  await page.setViewport({width:1280, height:245});
  const client = await page.createCDPSession();

  try {
    for (const key of ['insert', 'Backspace']) {
      const previous = await page.evaluate(async following => {
        const view = document.querySelector('.viewport-document-view');
        const sheet = document.querySelector(following);
        view.scrollTop = 0;
        const { ViewportDocumentClient } = await import('/src/core/viewport-document-client.ts');
        const edit = ViewportDocumentClient.prototype.edit;
        const gate = {};
        const held = new Promise(resolve => { gate.release = resolve; });
        window.nextPageEditGate = gate;
        // Allow real worker layout and paint, then delay delivery to the view until after scrolling.
        ViewportDocumentClient.prototype.edit = async function (...args) {
          ViewportDocumentClient.prototype.edit = edit;
          const frame = await edit.apply(this, args);
          gate.pages = frame.pages.map(page => page.info.pageIndex);
          await held;
          return frame;
        };
        return {revision:sheet.dataset.revision, hidden:sheet.getBoundingClientRect().top >= view.getBoundingClientRect().bottom};
      }, following);
      assert.equal(previous.hidden, true);
      if (key === 'insert') await client.send('Input.insertText', {text:'가'});
      else await page.keyboard.press(key);
      await page.waitForFunction(() => window.nextPageEditGate.pages, {timeout:5000});
      const reveal = await page.evaluate(async following => {
        const view = document.querySelector('.viewport-document-view');
        const sheet = document.querySelector(following);
        await new Promise(resolve => {
          const observer = new IntersectionObserver(([entry]) => {
            if (!entry.isIntersecting) return;
            observer.disconnect();
            resolve();
          }, {root:view});
          observer.observe(sheet);
          view.scrollTop = 120;
        });
        return {revision:sheet.dataset.revision, pages:window.nextPageEditGate.pages};
      }, following);
      assert.deepEqual(reveal, {revision:previous.revision, pages:[0]});
      await page.evaluate(() => window.nextPageEditGate.release());
      await page.waitForFunction((first, following, revision) => {
        const current = document.querySelector(first).dataset.revision;
        return current !== revision && document.querySelector(following).dataset.revision === current;
      }, {timeout:5000}, first, following, previous.revision).catch(async cause => {
        const revisions = await page.$$eval(`${first}, ${following}`, sheets =>
          sheets.map(sheet => sheet.dataset.revision));
        throw new Error(`${key} 후 두 쪽의 화면 버전이 일치하지 않습니다 (${revisions.join(', ')})`, {cause});
      });
      const pixels = await page.$eval(following + ' canvas', canvas => canvas.toDataURL());
      if (key === 'insert') assert.notEqual(pixels, initialPixels, '이월된 본문이 다음 쪽에 그려져야 합니다.');
      else assert.equal(pixels, initialPixels, 'Backspace로 이월 전 화면을 복원해야 합니다.');
    }
  } finally {
    await page.evaluate(() => window.nextPageEditGate?.release());
    await client.detach();
  }
}, { skipLoadApp: true });
