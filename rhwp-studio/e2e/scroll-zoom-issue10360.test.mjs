// CHROME_PATH=/usr/bin/chromium node e2e/run-with-vite.mjs -- node e2e/scroll-zoom-issue10360.test.mjs --mode=headless --backend=canvas2d
// --backend=canvaskit uses the software surface. Elapsed times are observations only.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { crc32 } from 'node:zlib';
import { closeBrowser, createPage, launchBrowser, loadApp, openSampleInStandardEditor } from './helpers.mjs';

const backend = process.argv.find(arg => arg.startsWith('--backend='))?.slice('--backend='.length) ?? 'canvas2d';
assert.ok(['canvas2d', 'canvaskit'].includes(backend));
assert.ok(process.argv.includes('--mode=headless'), 'Run with --mode=headless');
const pageCount = 1000;
const name = 'synthetic-scroll-10360.hwpx';
const marker = index => 'PAGE' + String(index + 1).padStart(4, '0');

// A tiny in-memory ZIP with stored entries. The same inputs yield the same package.
function storedZip(entries) {
  const body = [], directory = [];
  let offset = 0;
  for (const [path, text] of entries) {
    const filename = Buffer.from(path), bytes = Buffer.from(text);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50);
    local.writeUInt16LE(20, 4);
    local.writeUInt16LE(33, 12); // 1980-01-01
    local.writeUInt32LE(crc32(bytes), 14);
    local.writeUInt32LE(bytes.length, 18);
    local.writeUInt32LE(bytes.length, 22);
    local.writeUInt16LE(filename.length, 26);
    body.push(local, filename, bytes);
    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50);
    central.writeUInt16LE(20, 4);
    local.copy(central, 6, 4);
    central.writeUInt32LE(offset, 42);
    directory.push(central, filename);
    offset += local.length + filename.length + bytes.length;
  }
  const index = Buffer.concat(directory), end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(index.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...body, index, end]);
}

function makeDocument() {
  const template = file => readFileSync(new URL('../../src/serializer/hwpx/templates/' + file, import.meta.url), 'utf8');
  // Use faces shipped with Studio for both backends. The empty template's
  // default local faces otherwise select Canvas2D on machines without them.
  const header = template('empty_header.xml')
    .replaceAll('face="함초롬돋움"', 'face="Noto Sans KR"')
    .replaceAll('face="함초롬바탕"', 'face="Noto Serif KR"');
  const section = template('empty_section0.xml');
  // Keep the section/page definition only on the first paragraph.
  const run = section.match(/<hp:run charPrIDRef="0"><hp:t\/><\/hp:run>.*?<\/hp:p>/s)?.[0];
  assert.ok(run, 'Expected the empty HWPX template text run and line segments');
  const paragraphs = Array.from({ length: pageCount }, (_, index) => {
    const open = index ? '<hp:p id="' + index + '" paraPrIDRef="0" styleIDRef="0" pageBreak="1" columnBreak="0" merged="0">' : '';
    return open + run.replace('<hp:t/>', '<hp:t>' + marker(index) + ' Studio scroll and zoom</hp:t>');
  });
  return storedZip([
    ['mimetype', 'application/hwp+zip'], ['version.xml', template('version.xml')],
    ['Contents/header.xml', header],
    ['Contents/section0.xml', section.replace(run, paragraphs.join(''))],
    ['Contents/content.hpf', template('empty_content.hpf')], ['settings.xml', template('settings.xml')],
  ]);
}

// Only the generated input is supplied here. The file picker, parser, renderer
// selection, font loading and viewport updates are Studio's normal path.
async function openGenerated(page, bytes) {
  const url = new URL('/samples/' + name, page.url()).href;
  await page.setRequestInterception(true);
  const intercept = request => request.url() === url
    ? request.respond({ status: 200, contentType: 'application/hwp+zip', body: bytes })
    : request.continue();
  page.on('request', intercept);
  try {
    await openSampleInStandardEditor(page, name);
  } finally {
    await page.setRequestInterception(false);
    page.off('request', intercept);
  }
}

const browser = await launchBrowser();
try {
  const page = await createPage(browser, 1280, 900);
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.setBypassServiceWorker(true);
  // loadApp registers observeWasmArtifact before navigation and checks the actual response.
  await loadApp(page, '?layout=standard&renderer=' + backend + '&canvaskitMode=default&canvaskitSurface=software');
  const bytes = makeDocument();
  const started = performance.now();
  await openGenerated(page, bytes);
  const openMs = performance.now() - started;
  const opened = await page.evaluate(() => ({
    count: window.__wasm.pageCount, backend: window.__canvasView.pageRenderer.getBackend(),
  }));
  if (opened.backend !== backend) {
    const diagnostic = await page.evaluate(() => {
      const selection = window.__canvasView.getRendererSessionDiagnostics();
      return { mode: selection.request, reason: selection.selectionReason,
        fallback: selection.fallbackReason, details: selection.selectionError,
        preflight: selection.preflight, page: window.__canvasView.getCanvasKitRenderDiagnostics(0) };
    });
    console.error(JSON.stringify(diagnostic).slice(0, 2000));
  }
  assert.deepEqual(opened, { count: pageCount, backend });

  await page.evaluate(() => {
    const view = window.__canvasView, renderer = view.pageRenderer;
    const vm = view.getViewportManager(), vs = view.getVirtualScroll();
    const original = renderer.renderPage;
    const renders = [];
    renderer.renderPage = function(index, ...args) {
      renders.push(index);
      return original.call(this, index, ...args);
    };
    const counters = () => {
      const { visibleExecuted, prefetchExecuted } = view.pageRenderScheduler.snapshot();
      return { visibleExecuted, prefetchExecuted, hits: view.pageSurfaceLru.snapshot().hits };
    };
    let before, start, visibleMs, settledMs;
    window.__scrollZoom10360 = {
      move(index, zoom) {
        renders.length = 0;
        visibleMs = settledMs = undefined;
        before = counters();
        start = performance.now();
        if (vm.getZoom() !== zoom) vm.setZoom(zoom);
        vm.setScrollTop(vs.getPageOffset(index));
      },
      ready(index, zoom) {
        if (view.rendererSelectionPending || vm.isZoomAnimating() || vm.isZoomRasterPending()
            || vm.getZoom() !== zoom || document.fonts.status !== 'loaded') return false;
        const { width, height } = vm.getViewportSize();
        const visible = vs.getVisiblePages(vm.getScrollY(), height, vm.getScrollX(), width);
        if (!visible.includes(index) || visible.length !== view.currentVisiblePages.length) return false;
        const viewport = view.container.getBoundingClientRect();
        const complete = visible.every(p => {
          const canvas = view.canvasPool.getCanvas(p);
          if (!view.currentVisiblePages.includes(p) || !canvas?.isConnected || !canvas.width || !canvas.height
              || Number(canvas.dataset.rhwpRenderedZoom) !== zoom
              || !renderer.isPageSurfaceComplete(view.scrollContent, p)) return false;
          const rect = canvas.getBoundingClientRect();
          return rect.bottom > viewport.top && rect.top < viewport.bottom
            && rect.right > viewport.left && rect.left < viewport.right;
        });
        if (!complete) return false;
        visibleMs ??= performance.now() - start;
        // Include prefetch work in this step, not the following scroll.
        const queue = view.pageRenderScheduler.snapshot();
        if (queue.visibleQueued || queue.prefetchQueued || queue.scrollSettleScheduled) return false;
        settledMs = performance.now() - start;
        return true;
      },
      async capture(index) {
        const after = counters();
        const visible = [...view.currentVisiblePages], rendered = [...renders];
        const canvas = view.canvasPool.getCanvas(index);
        // The only ink on each page is its numbered first line. A stale canvas
        // can carry the correct page metadata, so inspect the actual bitmap too.
        const crop = document.createElement('canvas');
        crop.width = canvas.width;
        crop.height = Math.ceil(canvas.height / 3);
        const ctx = crop.getContext('2d');
        ctx.drawImage(canvas, 0, 0);
        const rgba = ctx.getImageData(0, 0, crop.width, crop.height).data;
        let ink = 0;
        for (let i = 0; i < rgba.length; i += 4) if (rgba[i + 3] > 128 && rgba[i] < 128) ink++;
        const text = JSON.parse(window.__wasm.doc.getPageTextLayout(index)).runs.map(run => run.text).join('');
        const hash = await crypto.subtle.digest('SHA-256', rgba);
        return { visibleMs, settledMs, visible, rendered, ink, text, backend: renderer.getBackend(),
          visibleJobs: after.visibleExecuted - before.visibleExecuted,
          prefetchJobs: after.prefetchExecuted - before.prefetchExecuted,
          surfaceHits: after.hits - before.hits,
          sha256: Array.from(new Uint8Array(hash), b => b.toString(16).padStart(2, '0')).join('') };
      },
    };
  });

  const steps = [], digests = new Map();
  const middle = pageCount / 2, last = pageCount - 1;
  for (const [index, zoom] of [[0, 1], [1, 1], [2, 1], [middle, 1], [last, 1],
    [middle, 1], [middle, 1.25], [middle, 1], [2, 1], [1, 1], [0, 1]]) {
    await page.evaluate((p, z) => window.__scrollZoom10360.move(p, z), index, zoom);
    // Liveness watchdog only. No elapsed time is compared with a performance target.
    const ready = await page.waitForFunction((p, z) => window.__scrollZoom10360.ready(p, z),
      { polling: 'raf', timeout: 90000 }, index, zoom);
    await ready.dispose();
    const result = await page.evaluate(p => window.__scrollZoom10360.capture(p), index);
    assert.equal(result.backend, backend);
    assert.ok(result.visible.includes(index) && result.ink > 0 && result.text.includes(marker(index)), JSON.stringify(result));
    const key = index + '@' + zoom;
    if (digests.has(key)) assert.equal(result.sha256, digests.get(key), 'Failed to restore ' + key);
    digests.set(key, result.sha256);
    steps.push({ index, zoom, ...result });
  }
  assert.equal(new Set(digests.values()).size, digests.size, 'Distinct pages or scales reused a stale bitmap');
  assert.deepEqual(errors, []);
  const renderCalls = steps.reduce((n, step) => n + step.rendered.length, 0);
  assert.ok(renderCalls > 0 && renderCalls < pageCount, 'Expected viewport-sized render work across the route');
  // A step can draw the visible pages and one neighbor on either side.
  // Allow one repeat while resources settle or a new zoom takes effect.
  const renderBudget = steps.reduce((n, step) => n + 2 * (step.visible.length + 2), 0);
  assert.ok(renderCalls <= renderBudget, JSON.stringify({ backend, renderCalls, renderBudget }));
  console.log(JSON.stringify({ backend, pageCount, bytes: bytes.length, openMs, renderCalls, renderBudget, steps }));
} finally {
  await closeBrowser(browser);
}
