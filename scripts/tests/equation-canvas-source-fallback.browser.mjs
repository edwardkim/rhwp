// 관계형·고정형: Canvas2D 수식의 원 face 글리프 선택. 등록된 실제 프로그램의 cmap에 없는 PUA만
// 공개 수식 글꼴의 의미 문자로 그리고, 조건과 무관하게 같은 원점·기준선·크기를 쓴다.
// #7688. equation-prime-width-diagnostic-2020.hwp의 인용 작은따옴표와 미분 기호를 구분한다.
// 2026-12-27 KST, pdf/equation-font-metrics/equation-prime-width-diagnostic-print-2020.pdf.
// 96 DPI, 색상 경계 보정 전 2px 실루엣. 전 3쪽 최저 Native PNG 99.96%, Native SVG 98.91%,
// fresh WASM SVG 98.91%. 3쪽 작은따옴표의 모양 차이는 보고서에서 별도로 판독했다.
// 주석 갱신 2026-12-27T00:57:18+09:00. 직전 변경 2026-12-12T21:46:03+09:00 4e8ecea27d917e76b268c92ee181e4c0f53e5471.
// 근거 mydocs/report/assets/issue7688-equation-print/visual.tsv, mydocs/report/task_m100_7688_report.md
// 주석 갱신: 2026-12-12T21:42:53+09:00, 관계 화살표 조각(59쪽 카탈로그) 조건 추가.
// 입력은 한컴 저장본 samples/hml/exambank_math_equations_min.hwpx(HYhwpEQ, 수식 x²+1 둘과 3 둘)와
// samples/issue8927/a4-inserted-HancomEQN.hwp(HancomEQN), 그리고 현대 수식의 %를 원 face의 낱 글리프 상자로
// 그리는 mydocs/pr/assets/legacy_literal_operator_plane_20261025/inputs/equation-cc9-modern-percent.hwpx다. 독립 Print는
// pdf/issue7642-equation-print/hml-saved-hwpx-exambank_math_equations_min-2020.pdf,
// pdf/issue-8927/a4-inserted-HancomEQN-2020.pdf, pdf/legacy-literal-operator-plane/equation-cc9-modern-percent-2020.pdf다. 이 검사는 실제 WASM·Canvas paint 호출의 문자와 글꼴을
// 대조하며 화소를 비교하지 않는다. 한컴 Print와의 시각 대조는 mydocs/pr/assets/issue_9455_canvas2d_equation_fallback/
// 의 Native/fresh WASM TSV와 대표 PNG에 있다.
// 원 face는 독점 글꼴이라 싣지 않는다. 공개 fixture의 cmap으로 공급 조건을 만든다:
//   LastResortHE(전 코드 포함) = 전체 공급, HappinessSansVF(U+E0FC 없음) = 일부 공급.
// 실행: RHWP_SWEEP_TEST_WASM_PKG=<같은 source의 fresh pkg> node --test scripts/tests/equation-canvas-source-fallback.browser.mjs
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
// 한컴 Print가 쓰는 원 face 코드: x, 2, +, 1, 3.
const SOURCE = '\ue0fc\ue035\ue048\ue034\ue0fc\ue035\ue048\ue034\ue036\ue036';

test('Canvas2D 수식은 원 face에 없는 PUA만 공개 수식 글꼴의 의미 문자로 그린다', async t => {
  const pkg = resolve(process.env.RHWP_SWEEP_TEST_WASM_PKG || join(root, 'pkg'));
  const asset = path => ['application/octet-stream', readFileSync(join(root, path))];
  const files = new Map([
    ['/rhwp.js', ['application/javascript', readFileSync(join(pkg, 'rhwp.js'))]],
    ['/rhwp_bg.wasm', ['application/wasm', readFileSync(join(pkg, 'rhwp_bg.wasm'))]],
    ['/hy.hwpx', asset('samples/hml/exambank_math_equations_min.hwpx')],
    ['/prime.hwp', asset('tests/fixtures/equation-font-metrics/equation-prime-width-diagnostic-2020.hwp')],
    ['/eqn.hwp', asset('samples/issue8927/a4-inserted-HancomEQN.hwp')],
    ['/pct.hwpx', asset('mydocs/pr/assets/legacy_literal_operator_plane_20261025/inputs/equation-cc9-modern-percent.hwpx')],
    // 한컴 저장 수식 카탈로그. 59쪽에 원 face 조각(몸통 U+E059·오른쪽 머리 U+E05A)으로 된 오른쪽 화살표가 둘 있다.
    ['/catalog.hwp', asset('mydocs/pr/assets/issue7445/remaining-regressions-20261019/catalog-full-scope/equation-command-catalog-generated-saved-2024.hwp')],
    ['/full.ttf', asset('tests/fixtures/fonts/last-resort/LastResortHE-Regular.ttf')],
    ['/partial.ttf', asset('ttfs/redistributable/happiness-sans/HappinessSansVF.ttf')],
  ]);
  const server = createSweepServer(files, new Map());
  await new Promise((accept, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', accept); });
  t.after(async () => { server.closeAllConnections(); await new Promise(accept => server.close(accept)); });
  const profile = createSweepBrowserProfile(join(root, 'output/pr-review/browser-profile-tests'), 'equation-canvas-source-fallback');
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
  const result = await page.evaluate(async () => {
    const wasm = await import('/rhwp.js'); await wasm.default();
    const bytes = async url => new Uint8Array(await (await fetch(url)).arrayBuffer());
    const [hy, eqn, pct, catalog, full, partial] = await Promise.all(
      ['/hy.hwpx', '/eqn.hwp', '/pct.hwpx', '/catalog.hwp', '/full.ttf', '/partial.ttf'].map(bytes));

    // 실제 paint 호출을 기록한다. 원 face 글리프 런은 글자마다 transform으로 원점을 옮기고 (0, 0)에 그린다.
    const proto = CanvasRenderingContext2D.prototype;
    const font = Object.getOwnPropertyDescriptor(proto, 'font');
    const fillText = proto.fillText;
    const fill = proto.fill;
    let requests = [], calls = [], fills = 0;
    proto.fill = function (...args) { fills += 1; return fill.apply(this, args); };
    Object.defineProperty(proto, 'font', {...font, set(value) { requests.push(String(value)); font.set.call(this, value); }});
    proto.fillText = function (text, x, y, ...rest) {
      const m = this.getTransform();
      calls.push({text: String(text), font: this.font, x, y,
        matrix: [m.a, m.b, m.c, m.d, m.e, m.f].map(value => Math.round(value * 1000) / 1000)});
      return fillText.call(this, text, x, y, ...rest);
    };
    const glyphRun = call => [...call.text].length === 1 && call.x === 0 && call.y === 0
      && (/px (HyhwpEQ|HancomEQN)$/.test(call.font) || call.font.includes('Latin Modern Math'));

    const render = (source, profile, supply, family = 'HyhwpEQ', page = 0) => {
      const doc = new wasm.HwpDocument(source);
      try {
        const registered = supply ? doc.registerTextFontGlyphCoverage(family, supply, 0) : null;
        requests = []; calls = []; fills = 0;
        doc.renderPageToCanvasFilteredWithProfile(page, document.createElement('canvas'), 1, 'all', profile);
        return {registered, requests, fills, all: calls, glyphs: calls.filter(glyphRun), others: calls.filter(call => !glyphRun(call))};
      } finally { doc.free(); }
    };
    // #7688. 같은 문서에서 인용한 작은따옴표와 미분 기호를 구분한다.
    const prime = await bytes('/prime.hwp');
    const standaloneText = profile => {
      const doc = new wasm.HwpDocument(prime);
      try {
        doc.registerTextFontGlyphCoverage('HyhwpEQ', full, 0);
        return Array.from({length: doc.pageCount()}, (_, page) => {
          const svg = doc.renderPageSvgWithProfile(page, profile);
          const xml = new DOMParser().parseFromString(svg, 'image/svg+xml');
          return [...xml.querySelectorAll('text')].map(node => node.textContent).join('');
        });
      } finally { doc.free(); }
    };
    const rows = {};
    for (const profile of ['screen', 'print']) {
      rows[profile] = {
        quoteMissing: render(prime, profile, null),
        quoteFull: render(prime, profile, full),
        quoteSvg: standaloneText(profile),
        missing: render(hy, profile, null),
        full: render(hy, profile, full),
        partial: render(hy, profile, partial),
        eqnMissing: render(eqn, profile, null),
        eqnFull: render(eqn, profile, full, 'HancomEQN'),
        pctMissing: render(pct, profile, null),
        pctFull: render(pct, profile, full),
        arrowMissing: render(catalog, profile, null, 'HyhwpEQ', 58),
        arrowFull: render(catalog, profile, full, 'HyhwpEQ', 58),
      };
    }
    return rows;
  });

  // 사설 영역 문자는 터미널에 보이지 않으므로 실패 메시지에서 읽히게 U+XXXX로 적는다.
  const visible = value => value.replace(/[\ue000-\uf8ff]/g,
    character => `<U+${character.charCodeAt(0).toString(16).toUpperCase()}>`);
  const text = row => visible(row.glyphs.map(glyph => glyph.text).join(''));
  const size = glyph => /([\d.]+)px/.exec(glyph.font)[1];
  const geometry = row => row.glyphs.map(glyph => [glyph.matrix, size(glyph)]);
  // 글리프 런 판별을 거치지 않은 모든 paint 호출 가운데 사설 영역 문자가 남은 것.
  const sourceCodes = row => row.all.filter(call => /[\ue000-\uf8ff]/.test(call.text))
    .map(call => `${visible(call.text)} ${call.font}`);
  const place = call => JSON.stringify([call.x, call.y, call.matrix, size(call)]);
  for (const profile of ['screen', 'print']) {
    const {missing, full, partial, eqnMissing, eqnFull, pctMissing, pctFull, arrowMissing, arrowFull} = result[profile];
    const {quoteMissing, quoteFull} = result[profile];
    const quoted = (row, mark) => row.all.filter(call => call.text === mark).map(place);
    const apostrophes = quoted(quoteFull, '\ue050');
    assert.ok(apostrophes.length > 0, profile);
    assert.deepEqual(quoted(quoteMissing, "'"), apostrophes, profile);
    assert.deepEqual(quoted(quoteMissing, '\ue050'), [], profile);
    const primes = quoted(quoteFull, '′');
    assert.ok(primes.length > 0, profile);
    assert.deepEqual(quoted(quoteMissing, '′'), primes, profile);
    const pages = result[profile].quoteSvg;
    assert.deepEqual(pages.map(s => (s.match(/'/gu) ?? []).length), [3, 2, 1], profile);
    assert.deepEqual(pages.map(s => (s.match(/′/gu) ?? []).length), [27, 27, 0], profile);
    assert.doesNotMatch(pages.join(''), /\ue050/u, profile);
    // 공급 없음: 한컴 Print와 같은 문자를 공개 수식 글꼴로 그린다. 변수 x만 기울인다.
    assert.equal(text(missing), 'x2+1x2+133', `${profile}: 원 face 없음`);
    assert.ok(missing.glyphs.every(glyph => glyph.font.includes('Latin Modern Math')
      && glyph.font.startsWith('italic ') === (glyph.text === 'x')), JSON.stringify(missing.glyphs));
    // 대체할 때도 원 face 요청을 남긴다. 호스트는 이 요청으로 실제 프로그램을 공급·등록한다.
    assert.ok(missing.requests.some(request => /px HyhwpEQ$/.test(request)), `${profile}: 원 face 요청`);

    // 전체 공급: 원 face의 PUA를 그대로 그린다.
    assert.equal(full.registered, true);
    assert.equal(text(full), visible(SOURCE), `${profile}: 전체 공급`);
    assert.ok(full.glyphs.every(glyph => /px HyhwpEQ$/.test(glyph.font)), JSON.stringify(full.glyphs));

    // 일부 공급: 프로그램에 없는 x(U+E0FC)만 대체한다.
    assert.equal(partial.registered, true);
    assert.equal(text(partial), visible('x\ue035\ue048\ue034x\ue035\ue048\ue034\ue036\ue036'), `${profile}: 일부 공급`);
    assert.ok(partial.glyphs.every(glyph => (glyph.text === 'x')
      ? glyph.font.startsWith('italic ') && glyph.font.includes('Latin Modern Math')
      : /px HyhwpEQ$/.test(glyph.font)), JSON.stringify(partial.glyphs));

    // 어느 face로 그리든 원점·기준선·기울임 행렬과 글자 크기는 생산값 그대로다.
    for (const other of [full, partial]) assert.deepEqual(geometry(other), geometry(missing), profile);
    // 수식 밖의 paint는 공급 조건과 무관하다.
    assert.deepEqual(full.others, missing.others, profile);
    assert.deepEqual(partial.others, missing.others, profile);

    // HancomEQN은 그리스 문자까지 PUA다. 공급이 없으면 원 face 코드가 남지 않는다.
    assert.ok(eqnMissing.glyphs.length > 20, `${profile}: HancomEQN 글리프 런 ${eqnMissing.glyphs.length}`);
    assert.deepEqual(eqnMissing.glyphs.filter(glyph => /[\ue000-\uf8ff]/.test(glyph.text)), [], profile);
    assert.equal(text(eqnMissing).slice(0, 8), 'a2+b2=c2', profile);
    assert.ok(eqnMissing.requests.some(request => /px HancomEQN$/.test(request)), `${profile}: HancomEQN 요청`);
    // HancomEQN을 공급하면 그리스 문자를 포함한 원 face 코드를 그대로, 같은 자리에 그린다.
    assert.equal(eqnFull.registered, true);
    assert.equal(eqnFull.glyphs.length, eqnMissing.glyphs.length, `${profile}: HancomEQN 공급`);
    assert.ok(eqnFull.glyphs.every(glyph => /px HancomEQN$/.test(glyph.font)),
      visible(JSON.stringify(eqnFull.glyphs.filter(glyph => !/px HancomEQN$/.test(glyph.font)).slice(0, 4))));
    // 공급이 없을 때 대체한 자리마다, 공급 조건은 원 face 코드를 그린다.
    const eqnReplaced = eqnMissing.glyphs.flatMap((glyph, index) =>
      glyph.font.includes('Latin Modern Math') ? [eqnFull.glyphs[index].text] : []);
    assert.ok(eqnReplaced.length > 20, `${profile}: HancomEQN 대체 ${eqnReplaced.length}`);
    assert.deepEqual(eqnReplaced.filter(text => !/^[\ue000-\uf8ff]$/.test(text)), [], `${profile}: HancomEQN 원 face 코드`);
    assert.deepEqual(geometry(eqnFull), geometry(eqnMissing), `${profile}: HancomEQN 원점`);
    assert.deepEqual(eqnFull.others, eqnMissing.others, profile);

    // 현대 수식의 %는 글리프 런이 아니라 원 face의 PUA 한 글자(U+E042)를 낱 상자로 그린다. 같은 판정을 따른다.
    const sourcePercent = pctFull.all.filter(call => call.text === '\ue042');
    assert.ok(sourcePercent.length > 0, `${profile}: 공급한 원 face의 %`);
    assert.ok(sourcePercent.every(call => /^[\d.]+px HYhwpEQ, /.test(call.font)), JSON.stringify(sourcePercent));
    const places = new Set(sourcePercent.map(place));
    const replaced = pctMissing.all.filter(call => places.has(place(call)));
    assert.deepEqual(replaced.map(call => visible(call.text)), sourcePercent.map(() => '%'), `${profile}: 원 face 없는 %`);
    assert.ok(replaced.every(call => !/hyhwpeq/i.test(call.font) && call.font.includes('Latin Modern Math')),
      JSON.stringify(replaced));
    assert.ok(pctMissing.requests.some(request => /px HYhwpEQ, /.test(request)), `${profile}: % 원 face 요청`);

    // 관계 화살표 조각은 의미 문자가 없다. 원 face가 없으면 조각마다 공개 윤곽을 채우고, 원 face 요청은 남긴다.
    const arrowPieces = row => row.all.filter(call => /^[\ue058-\ue05a]$/.test(call.text));
    assert.equal(arrowPieces(arrowFull).length, 4, `${profile}: 공급한 원 face의 화살표 조각(둘 × 몸통·머리)`);
    assert.ok(arrowPieces(arrowFull).every(call => /px HyhwpEQ$/.test(call.font)), JSON.stringify(arrowPieces(arrowFull)));
    assert.deepEqual(arrowPieces(arrowMissing), [], `${profile}: 원 face 없는 화살표 조각`);
    assert.equal(arrowMissing.fills - arrowFull.fills, 4, `${profile}: 조각마다 윤곽 채우기`);
    assert.deepEqual(arrowMissing.others.filter(call => !/^[\ue058-\ue05a]$/.test(call.text)).length,
      arrowFull.others.filter(call => !/^[\ue058-\ue05a]$/.test(call.text)).length, `${profile}: 화살표 밖의 글자`);
    assert.ok(arrowMissing.requests.some(request => /px HyhwpEQ$/.test(request)), `${profile}: 화살표 원 face 요청`);

    // 원 face가 없는 네 입력 어디에도 원 face 코드가 남지 않는다(글리프 런 밖의 낱 상자 포함).
    for (const [name, row] of Object.entries({missing, eqnMissing, pctMissing, arrowMissing})) {
      assert.deepEqual(sourceCodes(row), [], `${profile}: ${name}`);
    }
  }
});
