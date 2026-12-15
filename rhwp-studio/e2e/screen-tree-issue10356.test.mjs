// Run with node e2e/run-with-vite.mjs -- node e2e/screen-tree-issue10356.test.mjs --mode=headless
import assert from 'node:assert/strict';
import { closeBrowser, createPage, launchBrowser } from './helpers.mjs';
import { observeWasmArtifact } from './wasm-artifact-check.mjs';

const browser = await launchBrowser();
try {
  const page = await createPage(browser);
  await page.goto(new URL('/favicon.ico', process.env.VITE_URL).href);
  const observer = await observeWasmArtifact(page);
  const result = await page.evaluate(async () => {
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    const { CanvasKitLayerRenderer } = await import('/src/view/canvaskit-renderer.ts');
    const bridge = new WasmBridge();
    await bridge.initialize();
    const response = await fetch('/samples/tac-img-02.hwpx');
    if (!response.ok) throw new Error('tac-img-02.hwpx unavailable');
    bridge.loadDocument(new Uint8Array(await response.arrayBuffer()), 'tac-img-02.hwpx');
    const doc = bridge.doc;
    const lengths = [];
    const exportPage = doc.getPageLayerTreeWithProfile.bind(doc);
    doc.getPageLayerTreeWithProfile = (...args) => {
      const json = exportPage(...args);
      lengths.push(json.length);
      return json;
    };
    const inline = bridge.getPageLayerTreeObject(0);
    const read = () => bridge.getPageLayerTreeObject(0, 'screen', { forScreenReplay: true });
    const keyed = read();
    const reused = keyed === read();
    const queries = { hitTest: 0, getPageControlLayout: 0 };
    for (const name of Object.keys(queries)) {
      const original = doc[name].bind(doc);
      doc[name] = (...args) => {
        queries[name]++;
        return original(...args);
      };
    }
    for (let i = 0; i < 2; i++) {
      bridge.hitTest(0, 300, 950);
      bridge.getPageControlLayout(0);
    }
    const captures = [];
    for (const tree of [inline, keyed]) {
      // Each backend starts cold. A decoded inline image must not hide a broken key lookup.
      const renderer = await CanvasKitLayerRenderer.create('default', 'software');
      try {
        const keys = new Set();
        const resolve = key => {
          keys.add(key);
          return bridge.getSourceImageBytes(key);
        };
        const dest = document.createElement('canvas');
        dest.width = Math.ceil(tree.pageWidth);
        dest.height = Math.ceil(tree.pageHeight);
        await renderer.preparePageResources(tree, resolve, bridge.documentGeneration);
        const output = renderer.renderPage(tree, dest, 1, bridge.getPageInfo(0),
          key => bridge.getSourceFontBytes(key), bridge.documentGeneration, resolve, undefined, true);
        const diag = renderer.diagnostics();
        if (!diag.lastRenderCompleted || diag.lastUnexpectedUnsupportedOps.length) {
          throw new Error(JSON.stringify({ error: diag.lastRenderError, ops: diag.lastUnexpectedUnsupportedOps }));
        }
        const copy = document.createElement('canvas');
        copy.width = output.width;
        copy.height = output.height;
        const ctx = copy.getContext('2d');
        ctx.drawImage(output, 0, 0);
        const rgba = ctx.getImageData(0, 0, copy.width, copy.height).data;
        const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', rgba));
        captures.push({ keys: keys.size, hash: Array.from(digest, b => b.toString(16).padStart(2, '0')).join('') });
      } finally { renderer.dispose(); }
    }
    return { lengths, reused, queries, captures, modes: [inline.imageBytes, keyed.imageBytes] };
  });
  await observer.finish();
  console.log(JSON.stringify(result));
  assert.deepEqual(result.modes, ['inline', 'byKey']);
  assert.deepEqual(result.queries, { hitTest: 1, getPageControlLayout: 1 });
  assert.equal(result.lengths.length, 2);
  assert.ok(result.lengths[1] < result.lengths[0]);
  assert.ok(result.reused);
  assert.ok(result.captures[1].keys > 0);
  assert.equal(result.captures[1].hash, result.captures[0].hash);
} finally { await closeBrowser(browser); }
