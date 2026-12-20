import fs from 'node:fs';
import assert from 'node:assert/strict';
import { launchBrowser, createPage, closeBrowser, loadApp } from './helpers.mjs';

// Existing synthetic SFNT has 900/1000 em advances. No host-installed fonts are required.
const program = fs.readFileSync(new URL('../../tests/fixtures/fonts/RHWPHostFixture-Regular.ttf', import.meta.url)).toString('base64');
const browser = await launchBrowser();
try {
  const page = await createPage(browser);
  await loadApp(page, '?renderer=canvaskit&canvaskitSurface=software');
  const results = await page.evaluate(async encoded => {
    const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
    const local = await import('/src/core/local-fonts.ts');
    const declared = await import('/src/core/declared-font-environment.ts');
    const bytes = Uint8Array.from(atob(encoded), ch => ch.charCodeAt(0));
    const family = 'RHWP Host Fixture';
    Object.defineProperty(window, 'queryLocalFonts', { configurable: true, value: async () => [{
      family, fullName: family + ' Regular', postscriptName: 'RHWPHostFixture-Regular', style: 'Regular',
      blob: async () => new Blob([bytes]),
    }] });
    declared.clearDeclaredLocalPrograms();
    await local.detectLocalFonts({ force: true, candidateFamilies: [family] });
    const records = [];
    for (const backend of ['canvas2d', 'canvaskit']) {
      const bridge = new WasmBridge();
      try {
        bridge.createNewDocument();
        bridge.insertText(0, 0, 0, 'A');
        bridge.applyCharFormat(0, 0, 0, 1, JSON.stringify({ fontId: bridge.findOrCreateFontId(family), fontSize: 1000 }));
        await bridge.prepareDeclaredFontEnvironment(backend);
        await bridge.prepareCanvasMetrics(backend);
        const trace = bridge.withPortableMetrics(() => JSON.parse(bridge.getFontDecisionTrace(0, 8)));
        const record = trace.records.find(record => record.source.character === 'A');
        records.push({ backend, metric: record?.layoutMetric, environment: JSON.parse(bridge.borrowDocumentHandle().getDocumentFontSelectionPlan()).environmentId });
      } finally { bridge.releaseDocument(); }
    }
    return records;
  }, program);
  console.log(JSON.stringify(results));
  for (const { backend, metric, environment } of results) {
    assert.ok(environment, `${backend} must own the approved original program`);
    assert.equal(metric?.widthSource, 'nativeTrueType', backend);
    assert.ok(Math.abs(metric.finalAdvanceHwpunit - 900) <= 1, `${backend}: ${metric.finalAdvanceHwpunit}`);
  }
} finally { await closeBrowser(browser); }
