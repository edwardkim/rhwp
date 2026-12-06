/** Run with node e2e/run-with-vite.mjs -- node e2e/canvaskit-image-matrix-query.test.mjs */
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
  const observations = await page.evaluate(async () => {
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    await new WasmBridge().initialize();
    const { CanvasKitLayerRenderer } = await import('/src/view/canvaskit-renderer.ts');
    const renderer = await CanvasKitLayerRenderer.create('default', 'software');
    const compatRenderer = await CanvasKitLayerRenderer.create('compat', 'software');
    const source = document.createElement('canvas');
    source.width = source.height = 128;
    const sourceContext = source.getContext('2d');
    sourceContext.fillStyle = '#db234a';
    sourceContext.fillRect(0, 0, 128, 128);
    sourceContext.fillStyle = '#001922';
    for (let x = 0; x < 128; x += 9) sourceContext.fillRect(x, Math.floor(x / 2), 4, 128 - x / 2);
    const base64 = source.toDataURL().split(',')[1];
    const target = document.createElement('canvas');
    target.width = target.height = 288;
    const copy = document.createElement('canvas');
    copy.width = copy.height = 288;
    const context = copy.getContext('2d', { willReadFrequently: true });
    const variants = {
      defaultScreen: {},
      fastPreview: { profile: 'fastPreview' },
      croppedScreen: { crop: { left: 9, top: 0, right: 110, bottom: 128 }, originalSizeHu: [128, 128] },
      rotatedNearest: { width: 164, height: 164, imageInterpolation: 'nearest', transform: { rotation: 19, horzFlip: true } },
      scaledLinear: { width: 164, height: 164, imageInterpolation: 'linear' },
      minifiedNearest: { imageInterpolation: 'nearest' },
      qualityMipmap: { profile: 'highQuality', width: 128, height: 116 },
      compatMipmap: { mode: 'compat', width: 128, height: 116 },
      qualityCubic: { profile: 'highQuality', width: 128, height: 116, imageReconstruction: 'catmullRom' },
      printDevice: { profile: 'print', printImageCoverage: 'device' },
      printArea: { profile: 'print', printImageCoverage: 'device', imageReconstruction: 'printArea' },
      printMaskedFallback: { profile: 'print', printImageCoverage: 'device', imageReconstruction: 'printMaskedArea' },
      printFrame: { profile: 'print', width: 144, height: 140, imagePrintFrame: [288, 288, 32, 34, 144, 140, 176, 174] },
      printAnisotropic: { profile: 'print', width: 144, imageAnisotropicReduction: true },
      tiledNearest: { width: 230, height: 230, fillMode: 'tileAll', originalSize: { width: 144, height: 144 }, imageInterpolation: 'nearest' },
    };
    const observations = {};
    try {
      for (const [name, { profile = 'screen', mode = 'default', width = 88, height = 92, ...settings }] of Object.entries(variants)) {
        const backend = mode === 'compat' ? compatRenderer : renderer;
        const replay = backend.drawImageOp;
        let matrixReads = 0;
        const imageCalls = [];
        backend.drawImageOp = function (canvas, ...args) {
          const methods = ['getTotalMatrix', 'drawImageRectOptions', 'drawImageRectCubic', 'drawImage'];
          const originals = new Map();
          for (const method of methods) {
            const original = canvas[method];
            if (typeof original !== 'function') continue;
            originals.set(method, original);
            canvas[method] = function (...parameters) {
              if (method === 'getTotalMatrix') matrixReads++;
              else imageCalls.push(method === 'drawImageRectOptions' ? [method, parameters[3], parameters[4]] : [method]);
              return original.apply(this, parameters);
            };
          }
          try { return replay.call(this, canvas, ...args); }
          finally { for (const [method, original] of originals) canvas[method] = original; }
        };
        const bbox = { x: 32, y: 34, width, height };
        const tree = { profile, pageWidth: 288, pageHeight: 288, root: { kind: 'leaf', bounds: bbox,
          ops: [{ type: 'image', bbox, base64, mimeType: 'image/png', ...settings }] } };
        try {
          const output = backend.renderPage(tree, target, 1);
          const diagnostics = backend.diagnostics();
          if (!diagnostics.lastRenderCompleted || diagnostics.lastUnexpectedUnsupportedOps.length) {
            throw new Error(JSON.stringify({ error: diagnostics.lastRenderError, unsupported: diagnostics.lastUnexpectedUnsupportedOps }));
          }
          context.clearRect(0, 0, 288, 288);
          context.drawImage(output, 0, 0);
          const hash = await crypto.subtle.digest('SHA-256', context.getImageData(0, 0, 288, 288).data);
          observations[name] = { matrixReads, imageCalls, digest: Array.from(new Uint8Array(hash)).join(',') };
        } finally { backend.drawImageOp = replay; }
      }
      return observations;
    } finally { renderer.dispose(); compatRenderer.dispose(); }
  });
  for (const [name, { matrixReads, imageCalls }] of Object.entries(observations)) {
    const expected = ['defaultScreen', 'fastPreview', 'croppedScreen'].includes(name) ? 0 : 1;
    assert.equal(matrixReads, expected, `${name} should query the device matrix ${expected} times`);
    assert.ok(imageCalls.length, `${name} should actually draw`);
  }
  assert.equal(observations.qualityCubic.imageCalls[0][0], 'drawImageRectCubic');
  for (const name of ['printArea', 'printFrame', 'printAnisotropic']) {
    assert.equal(observations[name].imageCalls[0][0], 'drawImage', `${name} should use device-space reconstruction`);
  }
  assert.equal(observations.tiledNearest.imageCalls.length, 4);
  console.log('PASS CanvasKit image matrix queries across Screen, Print, compat, and special sampling paths');
} finally {
  await browser.close();
}
