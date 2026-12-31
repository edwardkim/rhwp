// 고정형. #644 한글 2020 인쇄본 13쪽 첫 그림의 아래 경계.
// 2026-12-31 신설. 96 DPI의 0.16px 검은 띠가 차지하는 장치 화소를 검사한다.
// 전체 페이지 대조는 mydocs/pr/assets/integration_11194_11220_20261231/ 참고.
// RHWP_SWEEP_TEST_WASM_PKG=<fresh pkg> node --test scripts/tests/print-picture-border-band.browser.mjs
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync, rmSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import {createSweepBrowserProfile, createSweepServer} from '../export-wasm-png-for-sweep.mjs';
import {findChrome} from '../rasterize-svg-webfonts.mjs';

const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));
const require = createRequire(join(root, 'rhwp-studio/package.json'));

test('인쇄 그림의 한 화소 안에 든 채움 띠는 옆줄에 번지지 않는다', async t => {
  const pkg = resolve(process.env.RHWP_SWEEP_TEST_WASM_PKG || join(root, 'pkg'));
  const files = new Map([
    ['/rhwp.js', ['application/javascript', readFileSync(join(pkg, 'rhwp.js'))]],
    ['/rhwp_bg.wasm', ['application/wasm', readFileSync(join(pkg, 'rhwp_bg.wasm'))]],
    ['/plan.hwp', ['application/octet-stream', readFileSync(join(root, 'samples/docs644/flood-control-plan-chapter3.hwp'))]],
  ]);
  const server = createSweepServer(files, new Map());
  await new Promise((accept, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', accept); });
  t.after(async () => { server.closeAllConnections(); await new Promise(accept => server.close(accept)); });
  const profile = createSweepBrowserProfile(join(root, 'output/pr-review/browser-profile-tests'), 'print-picture-border-band');
  let browser;
  t.after(async () => {
    if (browser) await browser.close();
    rmSync(profile, {recursive: true, force: true, maxRetries: 5, retryDelay: 100});
  });
  browser = await require('puppeteer-core').launch({
    executablePath: findChrome(process.env.VISUAL_SWEEP_CHROME), headless: true, userDataDir: profile,
  });
  const page = await browser.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}`);
  const environment = readFileSync(join(root, 'mydocs/pr/assets/issue_644_flood_plan/font-environment.json'), 'utf8');
  const pixels = await page.evaluate(async env => {
    const wasm = await import('/rhwp.js');
    await wasm.default();
    const doc = new wasm.HwpDocument(new Uint8Array(await (await fetch('/plan.hwp')).arrayBuffer()));
    try {
      doc.setHangul2024Compat(false);
      doc.setFontEnvironment(env);
      doc.setPrintJobContext(JSON.stringify({
        fileName: 'flood-control-plan-chapter3.hwp', printedAt: '2026-12-29T20:53:46+09:00',
        fillOnlyHairlinePictureBorders: true,
      }));
      const canvas = document.createElement('canvas');
      doc.renderPageToCanvasFilteredWithProfile(12, canvas, 1, 'all', 'print');
      // 검정 띠의 범위는 y=555.073~555.233이다. 흰 바탕 기준의 농도를 구한다.
      const data = canvas.getContext('2d').getImageData(400, 554, 1, 3).data;
      return [0, 4, 8].map(i => Math.round((255 - data[i]) * data[i + 3] / 255));
    } finally {
      doc.free();
    }
  }, environment);
  assert.ok(Math.abs(pixels[1] - 0.16 * 255) < 2, JSON.stringify(pixels));
  assert.equal(pixels[0] + pixels[2], 0);
});
