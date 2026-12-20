/** Run with node e2e/run-with-vite.mjs -- node e2e/canvaskit-prepared-bitmap-cache.test.mjs */
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import puppeteer from 'puppeteer-core';

const executablePath = process.env.CHROME_PATH || [
  '/usr/bin/chromium', '/usr/bin/google-chrome',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
].find(path => existsSync(path));
const browser = await puppeteer.launch({ executablePath, headless: true, args: ['--no-sandbox'] });
try {
  const page = await browser.newPage();
  await page.goto(`${process.env.VITE_URL || 'http://127.0.0.1:7700'}/favicon.ico`);
  const result = await page.evaluate(async () => {
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    await new WasmBridge().initialize();
    const { CanvasKitLayerRenderer } = await import('/src/view/canvaskit-renderer.ts');
    const renderer = await CanvasKitLayerRenderer.create('default', 'software');
    const target = document.createElement('canvas');
    target.width = target.height = 160;
    const copy = document.createElement('canvas');
    copy.width = copy.height = 160;
    const context = copy.getContext('2d', { willReadFrequently: true });
    const makeImage = (size, rgb) => {
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = size;
      const context = canvas.getContext('2d');
      context.fillStyle = rgb;
      context.fillRect(0, 0, size, size);
      context.fillStyle = '#001922';
      for (let x = 0; x < size; x += 11) context.fillRect(x, Math.floor(x / 2), Math.min(4, size - 1), size - x / 2);
      return canvas.toDataURL().split(',')[1];
    };
    const original = makeImage(256, '#db234a');
    const render = ({ profile = 'print', base64 = original, x = 7.25, width = 160, scale = 1, opacity = 1 } = {}) => {
      const bbox = { x, y: 11.5, width: 64, height: 62.75 };
      const tree = { pageWidth: width, pageHeight: 160, profile,
        root: { kind: 'leaf', bounds: bbox, ops: [{ type: 'image', bbox, base64, mimeType: 'image/png', opacity }] } };
      const output = renderer.renderPage(tree, target, scale);
      const diagnostics = renderer.diagnostics();
      if (!diagnostics.lastRenderCompleted || diagnostics.lastUnexpectedUnsupportedOps.length) {
        throw new Error(JSON.stringify({ error: diagnostics.lastRenderError, unsupported: diagnostics.lastUnexpectedUnsupportedOps }));
      }
      return output;
    };
    const digest = async (output) => {
      context.clearRect(0, 0, 160, 160);
      context.drawImage(output, 0, 0);
      const rgba = context.getImageData(0, 0, 160, 160).data;
      const bytes = await crypto.subtle.digest('SHA-256', rgba);
      return Array.from(new Uint8Array(bytes)).join(',');
    };
    const kit = renderer.canvasKit;
    const decode = kit.MakeImageFromEncoded;
    let decodes = 0;
    kit.MakeImageFromEncoded = function (...args) {
      decodes += 1;
      return decode.apply(this, args);
    };
    try {
      const first = await digest(render());
      for (let replay = 0; replay < 8; replay++) render();
      const repeated = await digest(render());
      const repeatedDecodes = decodes;
      const repeatedHits = renderer.diagnostics().preparedBitmapCacheHits;
      const variants = [
        { x: 7.625 }, { width: 160.25 }, { scale: 1.25 }, { profile: 'highQuality' },
        { base64: makeImage(256, '#24c393') }, { opacity: 0.5 },
      ];
      const variantsWithCache = [];
      for (const variant of variants) variantsWithCache.push(await digest(render(variant)));
      const variantMisses = renderer.diagnostics().preparedBitmapCacheMisses;
      for (let x = 8; x < 42; x++) render({ x });
      const afterPlacementEviction = renderer.diagnostics();
      const afterEviction = await digest(render());
      const evictedMisses = renderer.diagnostics().preparedBitmapCacheMisses - afterPlacementEviction.preparedBitmapCacheMisses;
      for (let index = 0; index < afterPlacementEviction.imageCacheLimit; index++) {
        render({ profile: 'screen', base64: makeImage(2, `rgb(${index}, 0, 0)`) });
      }
      const afterSourceEviction = renderer.diagnostics();
      const variantsAfterReset = [];
      for (const variant of variants) {
        renderer.resetDocumentResources();
        variantsAfterReset.push(await digest(render(variant)));
      }
      renderer.resetDocumentResources();
      const afterReset = renderer.diagnostics();
      return { first, repeated, repeatedDecodes, repeatedHits, variantMisses, variantsWithCache, variantsAfterReset,
        afterEviction, evictedMisses, placementEntries: afterPlacementEviction.preparedBitmapCacheEntries,
        sourceEvictions: afterSourceEviction.imageCacheEvictions, sourceEntries: afterSourceEviction.preparedBitmapCacheEntries,
        resetBytes: afterReset.preparedBitmapCacheBytes, resetEntries: afterReset.preparedBitmapCacheEntries };
    } finally {
      kit.MakeImageFromEncoded = decode;
      renderer.dispose();
    }
  });
  assert.equal(result.repeatedDecodes, 2, 'ten draws decode only the source and prepared bitmap');
  assert.equal(result.repeatedHits, 9);
  assert.equal(result.repeated, result.first);
  assert.equal(result.variantMisses, 6, 'destination, paper grid, scale, profile and source miss; opacity reuses pixels');
  assert.deepEqual(result.variantsWithCache, result.variantsAfterReset);
  assert.equal(result.placementEntries, 32);
  assert.equal(result.evictedMisses, 1);
  assert.equal(result.afterEviction, result.first);
  assert.ok(result.sourceEvictions >= 2);
  assert.equal(result.sourceEntries, 0);
  assert.equal(result.resetBytes, 0);
  assert.equal(result.resetEntries, 0);
  console.log('PASS prepared bitmap cache: 10 draws, 2 decodes, 9 hits, pixel parity and eviction');
} finally {
  await browser.close();
}
