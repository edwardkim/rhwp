/** An OTS-rejected cmap must not abort opening a document in the viewport editor. */
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { runTest, loadApp, screenshot } from './helpers.mjs';

// Corrupt U+0041 in the public synthetic SFNT. The original stays available as a control.
function invalidCmapFont(bytes) {
  const malformed = new Uint8Array(bytes);
  const view = new DataView(malformed.buffer);
  for (let index = 0; index < view.getUint16(4); index++) {
    const record = 12 + index * 16;
    if (view.getUint32(record) !== 0x636d6170) continue;
    const cmap = view.getUint32(record + 8);
    for (let table = 0; table < view.getUint16(cmap + 2); table++) {
      const subtable = cmap + view.getUint32(cmap + 4 + table * 8 + 4);
      if (view.getUint16(subtable) !== 4) continue;
      const count = view.getUint16(subtable + 6) / 2;
      const starts = subtable + 16 + 2 * count;
      const deltas = starts + 2 * count;
      for (let segment = 0; segment < count; segment++) {
        if (view.getUint16(starts + 2 * segment) === 65) view.setUint16(deltas + 2 * segment, 65535 - 65);
      }
    }
  }
  return malformed;
}

const name = 'kps-ai.hwp';
const original = await readFile(new URL('../../tests/fixtures/fonts/RHWPHostFixture-Regular.ttf', import.meta.url));
const invalid = invalidCmapFont(original);
const source = await readFile(new URL('../../samples/' + name, import.meta.url));

await runTest('Issue #10689 잘못된 cmap의 부분 조판 열기와 정상 글꼴 공급', async ({ page }) => {
  await loadApp(page, '?renderBackend=canvas2d&background=paused');
  const result = await page.evaluate(async ({ valid, malformed, doc, name }) => {
    const decode = data => Uint8Array.from(atob(data), ch => ch.charCodeAt(0));
    const validBytes = decode(valid).buffer;
    const invalidBytes = decode(malformed).buffer;
    let rejected = false;
    try { await new FontFace('invalid-font-fixture', invalidBytes).load(); }
    catch (error) { rejected = error instanceof DOMException && error.name === 'SyntaxError'; }
    await new FontFace('valid-font-fixture', validBytes).load();
    if (!rejected) throw new Error('손상 cmap이 브라우저에서 거부되지 않았습니다.');
    const { ViewportDocumentClient } = await import('/src/core/viewport-document-client.ts');
    const clean = { family: '휴먼명조', bytes: validBytes };
    const corrupt = { family: 'HY헤드라인M', bytes: invalidBytes };
    async function render(fonts) {
      const client = new ViewportDocumentClient(undefined, undefined, undefined, { fonts: async () => fonts });
      try {
        const frame = await client.open(decode(doc), name);
        const bitmap = frame.pages[0]?.bitmap;
        if (!bitmap) throw new Error('첫 쪽 bitmap 누락');
        const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
        const ctx = canvas.getContext('2d');
        ctx.drawImage(bitmap, 0, 0);
        bitmap.close();
        const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
        const hash = Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', data)));
        return { hash, page: frame.pages[0].info.pageIndex, readyPages: frame.progress.readyPages };
      } finally { client.close(); }
    }
    const reference = await render([clean]);
    const candidate = await render([corrupt, clean]);
    const { detectLocalFonts } = await import('/src/core/local-fonts.ts');
    const { userSettings } = await import('/src/core/user-settings.ts');
    const faces = [
      { family: corrupt.family, fullName: corrupt.family, postscriptName: 'InvalidFixture-Regular', style: 'Regular', blob: async () => new Blob([invalidBytes]) },
      { family: clean.family, fullName: clean.family, postscriptName: 'RHWPHostFixture-Regular', style: 'Regular', blob: async () => new Blob([validBytes]) },
    ];
    const requestedFaces = [];
    window.queryLocalFonts = async ({ postscriptNames } = {}) => {
      if (!postscriptNames) return faces;
      requestedFaces.push(...postscriptNames);
      return faces.filter(f => postscriptNames.includes(f.postscriptName));
    };
    await detectLocalFonts({ force: true, includeRegistered: true });
    userSettings.setViewportLayout(true);
    const requestId = crypto.randomUUID();
    await new Promise((resolve, reject) => {
      const off = window.__eventBus.on('open-document-bytes:done', result => {
        if (result.requestId !== requestId) return;
        off();
        if (result.ok) resolve(); else reject(new Error(result.error));
      });
      window.__eventBus.emit('open-document-bytes', { bytes: decode(doc), fileName: name, requestId, skipUnsavedGuard: true });
    });
    return { reference, candidate, rejected, requestedFaces };
  }, { valid: original.toString('base64'), malformed: Buffer.from(invalid).toString('base64'), doc: source.toString('base64'), name });
  assert.equal(result.rejected, true, '브라우저가 잘못된 cmap을 거부한다');
  assert.deepEqual(result.candidate, result.reference, '유효한 글꼴만 공급한 대조군과 첫 쪽 픽셀이 동일하다');
  assert.ok(result.requestedFaces.includes('InvalidFixture-Regular'), '부분 조판 실제 파일 열기가 결함 글꼴을 요청한다');
  assert.ok(result.requestedFaces.includes('RHWPHostFixture-Regular'), '부분 조판 실제 파일 열기가 정상 글꼴도 요청한다');
  await page.waitForSelector('.viewport-document-dialog[open] .viewport-document-page canvas', { visible: true });
  assert.equal(await page.$eval('.viewport-document-dialog [role=alert]', el => el.textContent), '');
  await screenshot(page, 'issue10689-viewport');
  await page.evaluate(() => [...document.querySelectorAll('.viewport-document-dialog button')].find(b => b.textContent === '전체 편집기에서 계속').click());
  await page.waitForFunction(() => !document.querySelector('.viewport-document-dialog') && window.__wasm.fileName === 'kps-ai.hwp' && window.__wasm.pageCount > 1, { timeout: 90000 });
  await screenshot(page, 'issue10689-full-editor');
  console.log('PASS: malformed cmap rejected; viewport first page matches control; actual option open and full editor handoff passed');
}, { skipLoadApp: true });
