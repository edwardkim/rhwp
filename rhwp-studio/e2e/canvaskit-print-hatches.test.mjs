/** Run with node e2e/run-with-vite.mjs -- node e2e/canvaskit-print-hatches.test.mjs */
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import puppeteer from 'puppeteer-core';

const executablePath = process.env.CHROME_PATH || [
  '/usr/bin/chromium', '/usr/bin/google-chrome',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
].find(path => existsSync(path));
const browser = await puppeteer.launch({ executablePath, headless: true, args: ['--no-sandbox'] });

// Interior right-column ink from pdf/issue8978/hancom-print/ at 300 dpi.
const printInk = [0.095711, 0.122974, 0.179159, 0.178983, 0.217332, 0.322860];
const screenInk = [0.093627, 0.122827, 0.124236, 0.124355, 0.220177, 0.214848];
try {
  const page = await browser.newPage();
  await page.goto(`${process.env.VITE_URL || 'http://127.0.0.1:7700'}/favicon.ico`);
  for (const file of ['fill-patterns-0-6.hwp', 'fill-patterns-0-6.hancom2024.hwpx']) {
    const bytes = Array.from(readFileSync(new URL(`../../samples/issue8978/${file}`, import.meta.url)));
    const profiles = await page.evaluate(async ({ file, bytes }) => {
      const { WasmBridge } = await import('/src/core/wasm-bridge.ts');
      const { CanvasKitLayerRenderer } = await import('/src/view/canvaskit-renderer.ts');
      const bridge = new WasmBridge();
      await bridge.initialize();
      bridge.loadDocument(new Uint8Array(bytes), file);
      const renderer = await CanvasKitLayerRenderer.create('default', 'software');
      const profiles = {};
      const scale = 300 / 96;
      try {
        for (const profile of ['print', 'screen']) {
          const tree = bridge.withPortableMetrics(() => bridge.getPageLayerTreeObject(0, profile));
          const target = document.createElement('canvas');
          target.width = Math.ceil(tree.pageWidth * scale);
          target.height = Math.ceil(tree.pageHeight * scale);
          const rendered = renderer.renderPage(tree, target, scale);
          const diagnostics = renderer.diagnostics();
          if (!diagnostics.lastRenderCompleted || diagnostics.lastUnexpectedUnsupportedOps.length) {
            throw new Error(JSON.stringify({ error: diagnostics.lastRenderError, unsupported: diagnostics.lastUnexpectedUnsupportedOps }));
          }
          const copy = document.createElement('canvas');
          copy.width = target.width;
          copy.height = target.height;
          const context = copy.getContext('2d', { willReadFrequently: true });
          context.drawImage(rendered, 0, 0);
          const inkByPattern = {};
          const walk = node => {
            if (node.kind === 'group') return node.children.forEach(walk);
            if (node.kind === 'clipRect') return walk(node.child);
            for (const op of node.ops) {
              const kind = op.style?.pattern?.patternType;
              if (kind === undefined) continue;
              const { x, y, width, height } = op.bbox;
              const left = Math.round((x + width * 0.12) * scale);
              const top = Math.round((y + height * 0.20) * scale);
              const right = Math.round((x + width * 0.88) * scale);
              const bottom = Math.round((y + height * 0.80) * scale);
              const rgba = context.getImageData(left, top, right - left, bottom - top).data;
              let grayscaleSum = 0;
              for (let index = 0; index < rgba.length; index += 4) grayscaleSum += rgba[index];
              inkByPattern[kind] = 1 - grayscaleSum / (rgba.length / 4 * 255);
            }
          };
          walk(tree.root);
          profiles[profile] = inkByPattern;
        }
      } finally { renderer.dispose(); }
      return profiles;
    }, { file, bytes });
    assert.equal(Object.keys(profiles.print).length, printInk.length, `${file} Print hatch count`);
    assert.equal(Object.keys(profiles.screen).length, screenInk.length, `${file} Screen hatch count`);
    for (let kind = 0; kind < printInk.length; kind++) {
      assert.ok(Math.abs(profiles.print[kind] - printInk[kind]) < 0.02,
        `${file} Print pattern ${kind}: ${profiles.print[kind]} versus Hancom ${printInk[kind]}`);
      assert.ok(Math.abs(profiles.screen[kind] - screenInk[kind]) < 0.005,
        `${file} Screen pattern ${kind}: ${profiles.screen[kind]} versus ${screenInk[kind]}`);
    }
    console.log(`PASS ${file}: Hancom Print hatch ink with Screen coverage preserved`);
  }
} finally {
  await browser.close();
}
