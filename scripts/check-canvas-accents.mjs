// Node 24, rhwp-studio's locked dependencies, fresh web package in pkg/.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';

const require = createRequire(new URL('../rhwp-studio/package.json', import.meta.url));
const root = resolve(import.meta.dirname, '..');
const pkg = resolve(process.argv[2] ?? join(root, 'pkg'));
const out = process.argv[3];
const wasm = readFileSync(join(pkg, 'rhwp_bg.wasm'));
console.log('WASM', createHash('sha256').update(wasm).digest('hex'));
const routes = new Map([
  ['/', ['text/html', '<!doctype html>']],
  ['/rhwp.js', ['text/javascript', readFileSync(join(pkg, 'rhwp.js'))]],
  ['/rhwp_bg.wasm', ['application/wasm', wasm]],
]);

// All fixtures use 96 pt, i.e. 128 CSS px. The accent is contained in the
// first quarter em and its ink spans at most 0.18 em. Exclude body glyphs.
function capture(bytes) {
  const doc = new window.Doc(Uint8Array.from(bytes));
  const canvas = document.createElement('canvas');
  try { doc.renderPageToCanvas(0, canvas, 1); } finally { doc.free(); }
  const { width, height } = canvas;
  const pixels = canvas.getContext('2d').getImageData(0, 0, width, height).data;
  function ink(x, y) {
    const i = (x + y * width) * 4;
    return (255 - pixels[i]) * pixels[i + 3] / 255;
  }
  let top = 0;
  rows: for (; top < height; top++) {
    for (let x = 0; x < width; x++) if (ink(x, top) > 35) break rows;
  }
  const centers = [];
  for (let x = 0; x < width; x++) {
    let total = 0, moment = 0;
    for (let y = top; y < Math.min(top + 24, height); y++) {
      const weight = ink(x, y);
      moment += weight * (y - top);
      total += weight;
    }
    if (total > 30) centers.push(moment / total);
  }
  const third = Math.floor(centers.length / 3);
  if (!third) throw new Error('Missing accent ink');
  const means = [centers.slice(0, third), centers.slice(third, -third), centers.slice(-third)]
    .map(part => part.reduce((a, b) => a + b, 0) / part.length);
  return { means, png: canvas.toDataURL().split(',')[1] };
}

const browser = await require('puppeteer-core').launch({
  executablePath: process.env.VISUAL_SWEEP_CHROME, headless: true,
});
try {
  const page = await browser.newPage();
  await page.setRequestInterception(true);
  page.on('request', request => {
    const route = routes.get(new URL(request.url()).pathname);
    if (!route) return request.abort();
    return request.respond({ status: 200, contentType: route[0], body: route[1] });
  });
  await page.goto('http://127.0.0.1/');
  await page.evaluate(async () => {
    const module = await import('/rhwp.js');
    await module.default();
    window.Doc = module.HwpDocument;
  });
  if (out) mkdirSync(out, { recursive: true });
  for (const name of ['check', 'acute', 'grave', 'arch']) {
    const bytes = readFileSync(join(root, 'tests/fixtures/issue10357', name + '.hwpx'));
    const { means, png } = await page.evaluate(capture, Array.from(bytes));
    const [left, middle, right] = means;
    if (out) writeFileSync(join(out, name + '.png'), Buffer.from(png, 'base64'));
    console.log(name, means);
    const gap = 2;
    const expected = {
      check: middle > Math.max(left, right) + gap,
      acute: left > middle + gap && middle > right + gap,
      grave: left + gap < middle && middle + gap < right,
      arch: middle + gap < Math.min(left, right),
    };
    assert.ok(expected[name], name + ' accent direction');
  }
} finally { await browser.close(); }
