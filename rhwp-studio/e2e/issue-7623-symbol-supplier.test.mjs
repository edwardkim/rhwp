import assert from 'node:assert/strict';
import { loadApp, loadHwpFile, runTest, screenshot } from './helpers.mjs';

runTest('#7623 CanvasKit 화면의 측정된 기호 공급자', async ({ page, browser }) => {
  await page.setBypassServiceWorker(true);
  await page.setCacheEnabled(false);
  const origin = new URL(process.env.VITE_URL ?? 'http://localhost:7700').origin;
  const permission = await browser.target().createCDPSession();
  await permission.send('Browser.grantPermissions', { origin, permissions: ['localFonts'] });
  await loadApp(page, '?renderer=canvaskit&canvaskitSurface=software');
  await page.evaluate(async () => {
    const local = await import('/src/core/local-fonts.ts');
    await local.detectLocalFonts({ force: true, includeRegistered: true });
  });
  const loaded = await loadHwpFile(page, 'issue7623/issue7623.hwp');
  await page.waitForFunction(() => window.__canvasView?.getCanvasKitRenderDiagnostics(0)?.lastRenderCompleted);
  const result = await page.evaluate(() => {
    const tree = JSON.parse(window.__wasm.doc.getPageLayerTree(0));
    const pending = [tree.root];
    const circles = [];
    while (pending.length) {
      const node = pending.pop();
      if (node.kind === 'group') pending.push(...node.children);
      else if (node.kind === 'clipRect' || node.kind === 'clipPath') pending.push(node.child);
      else for (const op of node.ops ?? []) {
        if (op.type === 'textRun' && op.text.startsWith('⚪')) {
          circles.push({ source: op.style.fontFamily, supplier: op.glyphPaintFamilies });
        }
      }
    }
    return {
      circles,
      backend: window.__renderBackend,
      fallbackReason: window.__renderBackendFallbackReason,
      diagnostics: window.__canvasView.getCanvasKitRenderDiagnostics(0),
    };
  });
  assert.equal(loaded.pageCount, 1);
  assert.equal(result.backend, 'canvaskit');
  assert.equal(result.fallbackReason, null);
  assert.equal(result.circles.length, 6);
  for (const circle of result.circles) {
    assert.equal(circle.source, 'KoPub돋움체 Light');
    assert.deepEqual(circle.supplier, [[0, '함초롬바탕']]);
  }
  assert.equal(result.diagnostics.lastRenderCompleted, true);
  assert.deepEqual(result.diagnostics.lastUnexpectedUnsupportedOps, []);
  assert.deepEqual(result.diagnostics.lastUnsupportedOps, [],
    'the independent tally mark must not suppress the adjacent heading');
  assert.ok(result.diagnostics.fontSubstitutions.some(entry =>
    entry.kind === 'glyphCoverageFallback' && /HCR\s*Batang|함초롬바탕/i.test(entry.resolvedFamily)),
  'CanvasKit must actually paint with the prepared HCR Batang face');
  console.log(JSON.stringify(result, null, 2));
  await screenshot(page, 'issue7623-canvaskit-symbol-supplier');
}, { skipLoadApp: true });
