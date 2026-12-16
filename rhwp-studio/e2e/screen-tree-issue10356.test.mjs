// Run with node e2e/run-with-vite.mjs -- node e2e/screen-tree-issue10356.test.mjs --mode=headless
// --large-image also exercises a page whose inline JSON exceeds the screen cache budget.
// 관계형. 전송 횟수와 두 경로의 RGBA를 비교한다. 인쇄 일치율은 이 검사의 대상이 아니다.
// 근거 mydocs/working/task_m100_10360_stage1.md. 주석 갱신 2026-12-16T13:16:53+09:00.
// 직전 파일 커밋 2026-12-16T11:01:35+09:00 (`420bf8c5fe6`).
import assert from 'node:assert/strict';
import { closeBrowser, createPage, launchBrowser } from './helpers.mjs';
import { observeWasmArtifact } from './wasm-artifact-check.mjs';

const browser = await launchBrowser();
try {
  const page = await createPage(browser);
  await page.goto(new URL('/favicon.ico', process.env.VITE_URL).href);
  const observer = await observeWasmArtifact(page);
  const sample = process.argv.includes('--large-image')
    ? { path: 'issue9279/forest-press-release-tac-table-shape-tail.hwpx', index: 2 }
    : { path: 'tac-img-02.hwpx', index: 0 };
  const result = await page.evaluate(async ({ path, index }) => {
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    const { CanvasKitLayerRenderer } = await import('/src/view/canvaskit-renderer.ts');
    const bridge = new WasmBridge();
    await bridge.initialize();
    const response = await fetch('/samples/' + path);
    if (!response.ok) throw new Error(path + ' unavailable');
    bridge.loadDocument(new Uint8Array(await response.arrayBuffer()), path.split('/').pop());
    const doc = bridge.doc;
    const lengths = [];
    const exportPage = doc.getPageLayerTreeWithProfile.bind(doc);
    doc.getPageLayerTreeWithProfile = (...args) => {
      const json = exportPage(...args);
      lengths.push(json.length);
      return json;
    };
    const inline = bridge.getPageLayerTreeObject(index);
    const read = () => bridge.getPageLayerTreeObject(index, 'screen', { forScreenReplay: true });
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
      bridge.hitTest(index, 300, 950);
      bridge.getPageControlLayout(index);
    }
    const captures = [];
    for (const tree of [inline, keyed]) {
      // Each backend starts cold. A decoded inline image must not hide a broken key lookup.
      const renderer = await CanvasKitLayerRenderer.create('default', 'software');
      try {
        const keys = new Set();
        let reads = 0, imageBytes = 0;
        const resolve = key => {
          keys.add(key);
          reads++;
          const data = bridge.getSourceImageBytes(key);
          imageBytes += data?.byteLength ?? 0;
          return data;
        };
        const dest = document.createElement('canvas');
        dest.width = Math.ceil(tree.pageWidth);
        dest.height = Math.ceil(tree.pageHeight);
        await renderer.preparePageResources(tree, resolve, bridge.documentGeneration, true);
        const output = renderer.renderPage(tree, dest, 1, bridge.getPageInfo(index),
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
        captures.push({
          keys: keys.size, reads, imageBytes, evictions: diag.imageCacheEvictions,
          failures: diag.imageFailures.length,
          hash: Array.from(digest, b => b.toString(16).padStart(2, '0')).join(''),
        });
      } finally { renderer.dispose(); }
    }
    return { lengths, reused, queries, captures, modes: [inline.imageBytes, keyed.imageBytes] };
  }, sample);
  await observer.finish();
  console.log(JSON.stringify({ sample, ...result }));
  assert.deepEqual(result.modes, ['inline', 'byKey']);
  assert.deepEqual(result.queries, { hitTest: 1, getPageControlLayout: 1 });
  assert.equal(result.lengths.length, 2);
  assert.ok(result.lengths[1] < result.lengths[0]);
  assert.ok(result.reused);
  assert.ok(result.captures[1].keys > 0);
  assert.ok(result.captures[1].imageBytes > 0);
  assert.equal(result.captures[1].reads, result.captures[1].keys);
  for (const capture of result.captures) assert.equal(capture.failures, 0);
  assert.equal(result.captures[1].hash, result.captures[0].hash);
} finally { await closeBrowser(browser); }
