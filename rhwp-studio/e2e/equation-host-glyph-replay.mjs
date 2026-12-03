// Run against the Studio Vite server. Set RHWP_EQUATION_TEST_FONT to the local
// HYHWPEQ.TTF 1.13 to additionally exercise the supplied-font route.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { closeBrowser, createPage, launchBrowser, loadApp, loadHwpFile } from './helpers.mjs';

const fontPath = process.env.RHWP_EQUATION_TEST_FONT;
const font = fontPath ? readFileSync(fontPath) : null;
if (font) {
  assert.equal(createHash('sha256').update(font).digest('hex'),
    'a3a3cd992a89ac38e7707b58143ebdb1da9511d3c462f019cda7f92c30467807',
    'Expected HYHWPEQ.TTF 1.13 from the protected font supply manifest');
}

const browser = await launchBrowser();
try {
  for (const supplied of font ? [false, true] : [false]) {
    const page = await createPage(browser);
    try {
      await loadApp(page, '?renderer=canvaskit&canvaskitMode=default&canvaskitSurface=software');
      await page.evaluate(async encoded => {
        window.equationFaceReads = 0;
        await window.rhwpStudio.fonts.setProvider({
          getSnapshot: async () => ({ revision: '1', faces: encoded ? [{
            id: 'equation', family: 'HyhwpEQ', fullName: 'HyhwpEQ', postscriptName: 'HyhwpEQ', style: 'Regular',
            weight: 400, slant: 'normal',
          }] : [] }),
          subscribe: () => () => {},
          readFace: async id => {
            if (id !== 'equation' || !encoded) throw Error('Unexpected host face request');
            window.equationFaceReads++;
            return { bytes: Uint8Array.from(atob(encoded), c => c.charCodeAt(0)).buffer };
          },
        });
      }, supplied ? font.toString('base64') : null);
      await loadHwpFile(page, 'eq-01.hwp');
      if (!supplied) {
        const state = await page.evaluate(() => ({
          actual: window.__renderBackend, selection: window.__canvasView.getRendererSessionDiagnostics(),
          reads: window.equationFaceReads,
        }));
        assert.equal(state.actual, 'canvas2d');
        assert.equal(state.selection.selectionReason, 'canvaskitResourcePreparationFailed');
        assert.match(state.selection.selectionError, /HyhwpEQ/);
        assert.equal(state.reads, 0);
        console.log(JSON.stringify({ supplied, actual: state.actual, reason: state.selection.selectionError }));
        continue;
      }
      const result = await page.evaluate(() => {
        const wasm = window.__wasm;
        const renderer = window.__canvasView.pageRenderer.canvaskitRenderer;
        if (window.__renderBackend !== 'canvaskit' || !renderer) {
          throw Error(window.__canvasView.getRendererSessionDiagnostics().selectionError
            || 'Expected CanvasKit after supplying the equation font');
        }
        const tree = structuredClone(wasm.getPageLayerTreeObject(0, 'screen'));
        let equations = 0;
        const nodes = [tree.root];
        while (nodes.length) {
          const node = nodes.pop();
          if (node.children) nodes.push(...node.children);
          if (node.child) nodes.push(node.child);
          for (const op of node.ops ?? []) {
            if (op.type !== 'equation') continue;
            // Exercise direct glyph replay even when a usable SVG is available.
            delete op.svgContent;
            delete op.svgResourceId;
            equations++;
          }
        }
        const canvas = document.createElement('canvas');
        canvas.width = Math.ceil(tree.pageWidth);
        canvas.height = Math.ceil(tree.pageHeight);
        renderer.renderPage(tree, canvas, 1, wasm.getPageInfo(0),
          key => wasm.getSourceFontBytes(key), wasm.documentGeneration, key => wasm.getSourceImageBytes(key));
        return { equations, reads: window.equationFaceReads, ...renderer.getEquationReplayDiagnostics() };
      });
      console.log(JSON.stringify({ supplied, ...result }));
      assert.equal(result.equations, 3);
      assert.equal(result.svgReplays, 0);
      assert.equal(result.routes.length, result.equations);
      assert.equal(result.failedReplays, 0);
      assert.equal(result.layoutReplays, result.equations);
      assert.ok(result.reads > 0);
    } finally {
      await page.close();
    }
  }
} finally {
  await closeBrowser(browser);
}
