// Run with node e2e/run-with-vite.mjs -- node e2e/replay-issue10360.test.mjs --mode=headless
import assert from 'node:assert/strict';
import { closeBrowser, createPage, launchBrowser } from './helpers.mjs';
import { observeWasmArtifact } from './wasm-artifact-check.mjs';

const results = [];
const browser = await launchBrowser();
try {
  for (const name of ['tac-img-02.hwpx', 'issue5599_oracle/3191107_leave_request_form.hwpx']) {
    const page = await createPage(browser);
    await page.goto(new URL('/favicon.ico', process.env.VITE_URL).href);
    const observer = await observeWasmArtifact(page);
    const result = await page.evaluate(async file => {
      // Install before instantiating the web module. Count only draws on the target.
      const counts = { fonts: 0, texts: 0 };
      const target = document.createElement('canvas');
      const prototype = CanvasRenderingContext2D.prototype;
      const font = Object.getOwnPropertyDescriptor(prototype, 'font');
      const text = prototype.fillText;
      Object.defineProperty(prototype, 'font', { ...font, set(value) {
        if (this.canvas === target) counts.fonts++;
        font.set.call(this, value);
      } });
      prototype.fillText = function (...args) {
        if (this.canvas === target) counts.texts++;
        return text.apply(this, args);
      };
      const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
      const { CanvasKitLayerRenderer } = await import('/src/view/canvaskit-renderer.ts');
      const bridge = new WasmBridge();
      await bridge.initialize();
      const response = await fetch('/samples/' + file);
      if (!response.ok) throw new Error('cannot load ' + file);
      bridge.loadDocument(new Uint8Array(await response.arrayBuffer()), file);
      const tree = bridge.getPageLayerTreeObject(0, 'screen', { forScreenReplay: true });
      const generation = bridge.documentGeneration;
      async function digest(canvas) {
        const copy = document.createElement('canvas');
        copy.width = canvas.width;
        copy.height = canvas.height;
        const ctx = copy.getContext('2d');
        ctx.drawImage(canvas, 0, 0);
        const pixels = ctx.getImageData(0, 0, copy.width, copy.height).data;
        if (!pixels.some((value, i) => i % 4 === 0 && value < 192 && pixels[i + 3])) {
          throw new Error('blank page ' + file);
        }
        const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', pixels));
        return Array.from(hash, value => value.toString(16).padStart(2, '0')).join('');
      }
      const canvas2d = [];
      // The first render can schedule image and font preparation.
      bridge.renderPageToCanvas(0, target, 1);
      await document.fonts.ready;
      for (const scale of [1, 1.5, 1]) {
        await new Promise(requestAnimationFrame);
        counts.fonts = counts.texts = 0;
        bridge.renderPageToCanvas(0, target, scale);
        canvas2d.push({ scale, ...counts, hash: await digest(target) });
      }
      const renderer = await CanvasKitLayerRenderer.create('default', 'software');
      try {
        const canvases = [document.createElement('canvas'), document.createElement('canvas')];
        for (const canvas of canvases) {
          canvas.width = Math.ceil(tree.pageWidth);
          canvas.height = Math.ceil(tree.pageHeight);
        }
        const resolve = key => bridge.getSourceImageBytes(key);
        const canvaskit = [];
        for (const destination of [canvases[0], canvases[1], canvases[0]]) {
          await renderer.preparePageResources(tree, resolve, generation);
          const output = renderer.renderPage(tree, destination, 1, bridge.getPageInfo(0),
            key => bridge.getSourceFontBytes(key), generation, resolve, undefined, true);
          const diag = renderer.diagnostics();
          if (!diag.lastRenderCompleted || diag.lastUnexpectedUnsupportedOps.length) {
            throw new Error(JSON.stringify({ error: diag.lastRenderError, ops: diag.lastUnexpectedUnsupportedOps }));
          }
          canvaskit.push(await digest(output));
        }
        const { surfaceCreated, surfaceReused } = renderer.diagnostics();
        return { file, canvas2d, canvaskit, surfaceCreated, surfaceReused };
      } finally { renderer.dispose(); }
    }, name);
    await observer.finish();
    console.log(JSON.stringify(result));
    results.push(result);
    await page.close();
  }

  // Two 4096² SVG viewports would use the entire 128 MiB pixel budget
  // before adding their URLs, even though each is drawn at only 96².
  const page = await createPage(browser);
  await page.goto(new URL('/favicon.ico', process.env.VITE_URL).href);
  const observer = await observeWasmArtifact(page);
  const pair = await page.evaluate(async () => {
    const prototype = HTMLImageElement.prototype;
    const src = Object.getOwnPropertyDescriptor(prototype, 'src');
    const loads = [];
    Object.defineProperty(prototype, 'src', { ...src, set(value) {
      if (value.startsWith('data:image/svg+xml;')) loads.push(this);
      src.set.call(this, value);
    } });
    try {
      const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
      const bridge = new WasmBridge();
      await bridge.initialize();
      bridge.createNewDocument();
      for (const [color, x] of [['red', 10800], ['blue', 21600]]) {
        const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="4096" height="4096"><rect width="4096" height="4096" fill="${color}"/></svg>`;
        const inserted = bridge.insertPicture(0, 0, 0, '[]', new TextEncoder().encode(svg),
          7200, 7200, 4096, 4096, 'svg', color, x, 14400);
        if (!inserted.ok) throw new Error('could not insert ' + color + ' SVG');
      }
      const canvas = document.createElement('canvas');
      bridge.renderPageToCanvas(0, canvas, 1);
      const initial = loads.length;
      await Promise.all(loads.map(image => image.decode()));
      bridge.renderPageToCanvas(0, canvas, 1);
      const pixels = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data;
      let red = false, blue = false;
      for (let i = 0; i < pixels.length; i += 4) {
        if (pixels[i + 3] !== 255 || pixels[i + 1] !== 0) continue;
        if (pixels[i] === 255 && pixels[i + 2] === 0) red = true;
        if (pixels[i] === 0 && pixels[i + 2] === 255) blue = true;
      }
      return { initial, total: loads.length, red, blue };
    } finally { Object.defineProperty(prototype, 'src', src); }
  });
  await observer.finish();
  await page.close();
  console.log(JSON.stringify({ svgPair: pair }));
  assert.deepEqual(pair, { initial: 2, total: 2, red: true, blue: true });
} finally { await closeBrowser(browser); }
for (const item of results) {
  assert.deepEqual(item.canvas2d[0], item.canvas2d[2]);
  assert.equal(new Set(item.canvaskit).size, 1);
  assert.equal(item.surfaceCreated, 2);
  assert.equal(item.surfaceReused, 1);
}
assert.ok(results.some(item => item.canvas2d[0].fonts > 0 && item.canvas2d[0].fonts < item.canvas2d[0].texts));
