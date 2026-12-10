// A delayed page-local resource must not block an edit on the already visible page.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { runTest } from './helpers.mjs';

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
