// 관계형. 같은 글자를 떨어뜨려 그린 합성 Canvas에서 호출별 잉크와 원본 보존을 대조한다.
// 주석 갱신 2026-12-22T08:40:06+09:00.
// tests/fixtures/fonts/RHWPHostFixture-Regular.ttf의 A를 사용한다. 실제 문서 조판이나
// 절대 위치를 판정하지 않으므로 Native·WASM과 한컴 PDF의 일치율은 해당하지 않는다.
// 판정 근거는 mydocs/manual/verification/visual_sweep_guide.md의 Canvas 잉크 진단이다.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import test from 'node:test';
import {createSweepServer} from '../export-wasm-png-for-sweep.mjs';
import {findChrome} from '../rasterize-svg-webfonts.mjs';
import {inkProbeSettings, readInkProbe} from '../visual-sweep-ink-probe.mjs';

const require = createRequire(new URL('../../rhwp-studio/package.json', import.meta.url));

test('좌표는 쪽별로 받으며 기존 CSS 진단과 동시에 활성화하지 않는다', () => {
  const pages = {1: [{x: 0, y: 0, glyph: 'A'}]};
  const settings = {RHWP_REVIEW_INK_PIXELS: JSON.stringify(pages)};
  assert.equal(inkProbeSettings({RHWP_REVIEW_FONT_GLYPH: 'A'}), null);
  assert.deepEqual(inkProbeSettings(settings), {pages, programs: []});
  assert.throws(() => inkProbeSettings({...settings, RHWP_REVIEW_FONT_GLYPH: 'A'}), /separately/);
  for (const value of [[], {}, {0: pages[1]}, {1: []}, {1: Array(129).fill(pages[1][0])}]) {
    assert.throws(() => inkProbeSettings({RHWP_REVIEW_INK_PIXELS: JSON.stringify(value)}), /RHWP_REVIEW_INK_PIXELS/);
  }
});

test('공급·적재 양쪽에 없는 프로그램은 브라우저에 전달하지 않는다', async () => {
  const sha256 = 'a'.repeat(64);
  await assert.rejects(readInkProbe(null, {}, ['short'], [], []), /SHA-256/);
  await assert.rejects(readInkProbe(null, {}, [sha256], [{sha256}], []), /Only loaded/);
  await assert.rejects(readInkProbe(null, {}, [sha256], [], [{sha256}]), /Only loaded/);
});

test('같은 글자의 좌표를 호출별로 구분하고 성공과 실패 뒤에 원본과 글꼴을 보존한다', async t => {
  const bytes = readFileSync(new URL('../../tests/fixtures/fonts/RHWPHostFixture-Regular.ttf', import.meta.url));
  const sha256 = createHash('sha256').update(bytes).digest('hex');
  const program = {url: '/fixture.ttf', sha256, weight: 400, style: 'normal'};
  const server = createSweepServer(new Map([[program.url, ['application/octet-stream', bytes]]]), new Map());
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => {
    server.closeAllConnections();
    return new Promise(resolve => server.close(resolve));
  });
  const browser = await require('puppeteer-core').launch({
    executablePath: findChrome(process.env.VISUAL_SWEEP_CHROME), headless: true,
  });
  t.after(() => browser.close());
  const page = await browser.newPage();
  await page.goto('http://127.0.0.1:' + server.address().port);
  const targets = await page.evaluate(async url => {
    const face = new FontFace('InkFixture', await (await fetch(url)).arrayBuffer());
    document.fonts.add(await face.load());
    const proto = CanvasRenderingContext2D.prototype;
    const {fillText, strokeText} = proto;
    // 내보내기 도구가 글꼴 공급 목록을 구성할 때 쓰는 관측도 그대로 두어야 한다.
    const descriptor = Object.getOwnPropertyDescriptor(proto, 'font');
    globalThis.sweepRequestedFonts = new Set();
    Object.defineProperty(proto, 'font', {...descriptor, set(value) {
      globalThis.sweepRequestedFonts.add(value);
      descriptor.set.call(this, value);
    }});
    const source = document.getElementById('page');
    source.getContext('2d', {willReadFrequently: true});
    globalThis.sweepDocument = {
      renderPageToCanvasFilteredWithProfile(index, canvas, scale, layer, profile) {
        if (index !== 1 || scale !== 1 || layer !== 'all' || profile !== 'print') throw Error('Unexpected replay');
        canvas.width = 240;
        canvas.height = 60;
        const ctx = canvas.getContext('2d');
        ctx.font = '40px InkFixture';
        ctx.fillText('A', 12, 42);
        ctx.translate(160, 0);
        ctx.lineWidth = 2;
        ctx.strokeText('A', 12, 42);
      },
    };
    globalThis.sweepDocument.renderPageToCanvasFilteredWithProfile(1, source, 1, 'all', 'print');
    const original = source.toDataURL();
    globalThis.probeIsClean = () => original === source.toDataURL() &&
      proto.fillText === fillText && proto.strokeText === strokeText &&
      !document.getElementById('review-font-probe') &&
      [...document.fonts].every(f => f === face) && document.fonts.has(face) &&
      globalThis.sweepRequestedFonts.size === 1 && globalThis.sweepRequestedFonts.has('40px InkFixture') &&
      !('reviewGlyphRequests' in globalThis) && !('reviewInkFaces' in globalThis);
    // 고정 좌표 대신 좌우 영역의 첫 잉크와 그 왼쪽의 빈 점을 원본에서 찾는다.
    const pixels = source.getContext('2d').getImageData(0, 0, source.width, source.height).data;
    function firstInk(start) {
      for (let y = 0; y < source.height; y++) {
        for (let x = start; x < start + source.width / 2; x++) {
          if (pixels[(y * source.width + x) * 4 + 3] > 23) return {x, y, glyph: 'A'};
        }
      }
      throw Error('Fixture text is missing');
    }
    const left = firstInk(0);
    return [left, {...left, x: left.x - 1}, firstInk(source.width / 2), {...left, x: source.width / 2}];
  }, program.url);
  const input = {number: 2, scale: 1, targets};
  const trace = await readInkProbe(page, input, [sha256], [program], [program]);
  assert.deepEqual(trace.sampleStatus, ['candidate', 'candidate', 'candidate', 'outsideNeighborhood']);
  assert.deepEqual(trace.jobs.map(job => [job.method, job.samples.map(s => s.i)]),
    [['fillText', [0, 1]], ['strokeText', [2]]]);
  assert.deepEqual(trace.jobs.flatMap(job => job.samples.map(s => s.d2)), [0, 1, 0]);
  assert.deepEqual(trace.originalLevels.map(v => v < 232), [true, false, true, false]);
  assert.deepEqual(trace.resolved.map(item => item.glyph), ['A']);
  assert.equal(trace.resolved[0].requests.length, 2);
  assert.ok(trace.resolved[0].requests.every(req => req.faces.some(face => face.isCustomFont)));
  for (const job of trace.jobs) {
    assert.ok(job.samples.every(s => s.after === 255));
    assert.deepEqual(job.controls.map(c => [c.sha256, c.differences]), [[sha256, 0]]);
  }
  assert.ok(await page.evaluate(() => globalThis.probeIsClean()));

  // 글꼴 등록을 마친 뒤 CDP 조회가 실패해도 다음 쪽에 임시 글꼴이 남지 않는다.
  const noCdp = {
    evaluateHandle: page.evaluateHandle.bind(page),
    createCDPSession: async () => { throw Error('CDP unavailable'); },
  };
  await assert.rejects(readInkProbe(noCdp, input, [sha256], [program], [program]), /CDP unavailable/);
  assert.ok(await page.evaluate(() => globalThis.probeIsClean()));

  const wrong = {...program, sha256: '0'.repeat(64)};
  await assert.rejects(readInkProbe(page, input, [sha256, wrong.sha256], [program, wrong], [program, wrong]),
    /different font program/);
  assert.ok(await page.evaluate(() => globalThis.probeIsClean()));
  await assert.rejects(readInkProbe(page, {...input, targets: [{...targets[0], x: -1}]}, [], [], []), /Invalid ink sample/);

  const missing = await readInkProbe(noCdp, {...input, targets: [{...targets[0], glyph: 'B'}]}, [], [], []);
  assert.equal(missing.calls, 2);
  assert.deepEqual(missing.sampleStatus, ['glyphNotFound']);
  assert.deepEqual(missing.jobs, []);

  // 합성 경로만 그리면 호출 부재를 명시하고, 글자를 찾지 못한 경우와 구분한다.
  await page.evaluate(() => {
    const draw = canvas => {
      canvas.width = 240;
      canvas.height = 60;
      const context = canvas.getContext('2d');
      context.rect(10, 10, 20, 30);
      context.fill();
    };
    draw(document.getElementById('page'));
    globalThis.sweepDocument.renderPageToCanvasFilteredWithProfile = (_index, canvas) => draw(canvas);
  });
  const paths = await readInkProbe(noCdp, input, [sha256], [program], [program]);
  assert.equal(paths.calls, 0);
  assert.deepEqual(paths.sampleStatus, targets.map(() => 'noTextCalls'));
  assert.deepEqual(paths.jobs, []);
  assert.deepEqual(paths.resolved, []);

  // 경로만 그린 페이지도 원본 재현과 호출 순서 검증을 건너뛰지 않는다.
  await page.evaluate(() => {
    const draw = globalThis.sweepDocument.renderPageToCanvasFilteredWithProfile;
    let count = 0;
    globalThis.sweepDocument.renderPageToCanvasFilteredWithProfile = (index, canvas) => {
      draw(index, canvas);
      if (++count === 2) canvas.getContext('2d').fillText('A', 0, 0);
      if (count === 3) canvas.getContext('2d').fillRect(0, 0, 1, 1);
    };
  });
  await assert.rejects(readInkProbe(page, input, [], [], []), /Text calls changed/);
  await assert.rejects(readInkProbe(page, input, [], [], []), /Control replay did not match/);
});
