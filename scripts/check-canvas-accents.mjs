// Node 24, rhwp-studio's locked dependencies, fresh web package in pkg/.
// 2026-12-16T11:19:43+09:00. 직전 c678d2e614f (2026-12-16T02:13:42+09:00).
// 합성 입력의 잉크 방향을 검사한다. 한컴 Print 대조는 task_m100_10357_stage5.md 참조.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { once } from 'node:events';
import { createServer } from 'node:http';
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

// At 96 pt, inspect the first 24 ink rows (0.1875 em) above the body.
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
// Send the binary over HTTP instead of base64 through DevTools. A debug
// package can exceed the protocol's message size after encoding.
const server = createServer((req, res) => {
  const route = routes.get(req.url);
  if (!route || req.method !== 'GET') return res.writeHead(404).end();
  res.writeHead(200, { 'Content-Type': route[0] }).end(route[1]);
});
try {
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const page = await browser.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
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
} finally {
  server.close();
  await browser.close();
}
