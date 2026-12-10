// 관계형·고정형: 기본 렌더러(Canvas2D)가 수식의 원 face 글리프를 실제로 어떤 문자·글꼴로 그리는지.
// 주석 갱신: 2026-12-07T23:18:00+09:00, 승인 해제 뒤 낡은 등록 조건 추가.
// 입력은 한컴 저장본 samples/hml/exambank_math_equations_min.hwpx(HYhwpEQ, 수식 x²+1 둘과 3 둘),
// 독립 Print는 pdf/issue7642-equation-print/hml-saved-hwpx-exambank_math_equations_min-2020.pdf다.
// 화소를 비교하지 않는다. 한컴 Print와의 시각 대조와 원 글꼴을 설치한 실제 화면은
// mydocs/pr/assets/issue_9455_canvas2d_equation_fallback/ 에 있다.
// 원 face는 독점 글꼴이라 싣지 않는다. 「승인된 로컬 글꼴에 원 face가 있음」은 Local Font Access가
// 공개 fixture(LastResortHE, 전 코드 포함)를 HyhwpEQ로 돌려주게 해서 만든다. 글자 모양의 증거가 아니다.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runTest, loadApp, loadHwpFile } from './helpers.mjs';

const SAMPLE = 'hml/exambank_math_equations_min.hwpx';
const SOURCE = '\ue0fc\ue035\ue048\ue034\ue0fc\ue035\ue048\ue034\ue036\ue036';
const fixture = readFileSync(
  new URL('../../tests/fixtures/fonts/last-resort/LastResortHE-Regular.ttf', import.meta.url)).toString('base64');
// 사설 영역 문자는 터미널에 보이지 않으므로 실패 메시지에서 읽히게 적는다.
const visible = value => value.replace(/[\ue000-\uf8ff]/g,
  character => `<U+${character.charCodeAt(0).toString(16).toUpperCase()}>`);

/** 현재 문서의 1쪽을 한 번 그려 원 face 글리프 런의 문자와 실제 Canvas 글꼴을 모은다. */
async function equationGlyphs(page) {
  return page.evaluate(() => {
    const proto = CanvasRenderingContext2D.prototype;
    const fillText = proto.fillText;
    const calls = [];
    proto.fillText = function (text, x, y, ...rest) {
      calls.push({ text: String(text), font: this.font, x, y });
      return fillText.call(this, text, x, y, ...rest);
    };
    try {
      window.__wasm.renderPageToCanvas(0, document.createElement('canvas'), 1);
    } finally { proto.fillText = fillText; }
    // 원 face 글리프 런은 글자마다 transform으로 원점을 옮기고 (0, 0)에 그린다. 원 face 코드는 Studio가
    // 글꼴 목록에서 원 face를 뺀 경우에도 놓치지 않게 글꼴과 무관하게 모은다.
    return calls.filter(call => [...call.text].length === 1 && call.x === 0 && call.y === 0
      && (/px HyhwpEQ\b/.test(call.font) || call.font.includes('Latin Modern Math')
        || /[\ue000-\uf8ff]/.test(call.text)));
  });
}

await runTest('#9455 수식 원 face가 없으면 의미 문자로, 승인된 로컬 글꼴에 있으면 원 글리프로 그린다', async ({ page, browser }) => {
  // Local Font Access가 공개 fixture를 HyhwpEQ로 돌려주게 한다. 승인 전에는 Studio가 부르지 않는다.
  await page.evaluateOnNewDocument(fixture => {
    const bytes = Uint8Array.from(atob(fixture), character => character.charCodeAt(0));
    const face = { family: 'HyhwpEQ', fullName: 'HyhwpEQ', postscriptName: 'HyhwpEQ', style: 'Regular',
      blob: async () => new Blob([bytes]) };
    window.queryLocalFonts = async options => (!options?.postscriptNames
      || options.postscriptNames.includes(face.postscriptName)) ? [face] : [];
  }, fixture);
  await loadApp(page, '?renderer=canvas2d');
  const origin = await page.evaluate(() => location.origin);
  const cdp = await browser.target().createCDPSession();
  await cdp.send('Browser.grantPermissions', { origin, permissions: ['localFonts'] });

  // 조건 A: 로컬 글꼴 감지를 승인하지 않은 기본 상태.
  await page.evaluate(async () => {
    const { clearStoredLocalFonts } = await import('/src/core/local-fonts.ts');
    await clearStoredLocalFonts();
  });
  await loadHwpFile(page, SAMPLE);
  const missing = await equationGlyphs(page);
  assert.equal(visible(missing.map(glyph => glyph.text).join('')), 'x2+1x2+133', '원 face 없음: 한컴 Print와 같은 문자');
  assert.ok(missing.every(glyph => glyph.font.includes('Latin Modern Math')
    && glyph.font.startsWith('italic ') === (glyph.text === 'x')), JSON.stringify(missing));

  try {
    // 조건 B: 로컬 글꼴 감지를 승인했고 원 face가 있다.
    const detection = await page.evaluate(async () => {
      const fonts = await import('/src/core/local-fonts.ts');
      await fonts.detectLocalFonts({ force: true });
      return { stored: fonts.getLocalFontState().stored, face: fonts.resolveLocalFont('HyhwpEQ')?.family ?? null };
    });
    assert.deepEqual(detection, { stored: true, face: 'HyhwpEQ' });
    await page.evaluate(() => window.__wasm.invalidateCanvasMetricFonts());
    await loadHwpFile(page, SAMPLE);
    const supplied = await equationGlyphs(page);
    assert.equal(visible(supplied.map(glyph => glyph.text).join('')), visible(SOURCE), '원 face 있음: 원 글리프 코드');
    assert.ok(supplied.every(glyph => /px HyhwpEQ\b/.test(glyph.font)), JSON.stringify(supplied));

    // 조건 C: 문서를 다시 열지 않고 승인을 해제한다(옵션 대화상자 「초기화」와 같은 순서). 이때 Studio는
    // 글꼴 목록에서 원 face를 빼므로, 낡은 등록이 남으면 원 face 코드가 다른 글꼴의 빈 상자로 그려진다.
    await page.evaluate(async () => {
      const fonts = await import('/src/core/local-fonts.ts');
      const before = fonts.getLocalFontRecords({ includeRegistered: true });
      await fonts.clearStoredLocalFonts();
      window.__eventBus.emit('local-fonts-changed',
        { fonts: [], changedNames: fonts.changedLocalFontNames(before, []), source: 'options-dialog-clear' });
    });
    let released = [];
    // 화면 갱신은 비동기다. 등록 해제가 끝날 때까지 기다린다.
    for (let attempt = 0; attempt < 50; attempt++) {
      released = await equationGlyphs(page);
      if (!released.some(glyph => /[\ue000-\uf8ff]/.test(glyph.text))) break;
      await new Promise(accept => setTimeout(accept, 100));
    }
    assert.equal(visible(released.map(glyph => glyph.text).join('')), 'x2+1x2+133', '승인 해제: 낡은 등록이 남지 않는다');
    assert.ok(released.every(glyph => glyph.font.includes('Latin Modern Math')), JSON.stringify(released));
  } finally {
    await page.evaluate(async () => {
      const { clearStoredLocalFonts } = await import('/src/core/local-fonts.ts');
      await clearStoredLocalFonts();
    });
  }
}, { skipLoadApp: true });
