/** Browser language, explicit preference, URL override and actual localized dialogs. */
import { runTest, assert, loadHwpFile, screenshot } from './helpers.mjs';

const base = process.env.VITE_URL || 'http://localhost:7700';

runTest('표시 언어 설정과 한국어·영어 문서 보존', async ({ page }) => {
  await page.setViewport({ width: 1280, height: 900 });
  await page.evaluateOnNewDocument(() => {
    Object.defineProperty(navigator, 'language', { get: () => 'en-US' });
    Object.defineProperty(navigator, 'languages', { get: () => ['en-US', 'en'] });
  });
  const visit = async (query = '') => {
    await page.goto(new URL('/' + query, base).href, { waitUntil: 'domcontentloaded' });
    await page.waitForFunction(() => !!window.__wasm && !!window.__canvasView);
    await page.evaluate(() => {
      for (const button of document.querySelectorAll('.dialog-close')) button.click();
    });
  };
  const lang = () => page.evaluate(() => document.documentElement.lang);
  const snapshot = () => page.evaluate(() => ({
    pages: window.__wasm.pageCount,
    hwp: Array.from(window.__wasm.exportHwp()),
  }));
  const languageOptionsFit = () => page.$eval('#opt-display-language', select => {
    const style = getComputedStyle(select);
    const ctx = document.createElement('canvas').getContext('2d');
    ctx.font = `${style.fontSize} ${style.fontFamily}`;
    const longest = Math.max(...Array.from(select.options, option => ctx.measureText(option.text).width));
    return select.clientWidth >= longest + 20;
  });
  const selectLanguage = async value => {
    await page.click('.menu-language');
    await page.waitForSelector('#opt-display-language');
    if (value === 'ko') {
      assert(await languageOptionsFit(), '영어 언어 선택 항목의 전체 이름이 표시된다');
      await screenshot(page, 'issue5852-language-en');
    }
    await page.select('#opt-display-language', value);
    await page.click('.dialog-wrap .dialog-btn-primary');
    await page.waitForFunction(() => !document.querySelector('#opt-display-language'));
  };

  await visit();
  assert(await lang() === 'en', '새 프로필은 브라우저 영어를 따른다');
  assert(await page.$eval('.menu-title', e => e.innerText) === 'File', '메뉴도 영어로 표시된다');
  await loadHwpFile(page, 'issue10678/leading-space-box.hwpx');
  const english = await snapshot();
  await selectLanguage('ko');
  assert(await lang() === 'en', '현재 편집기는 재시작 전까지 언어와 상태를 유지한다');
  assert(await page.evaluate(() => localStorage.getItem('rhwp-locale')) === 'ko', '한국어 선택이 저장된다');
  assert(JSON.stringify(await snapshot()) === JSON.stringify(english), '언어 설정으로 문서 쪽수와 HWP 저장 바이트가 달라지지 않는다');

  await visit();
  assert(await lang() === 'ko', '다음 실행은 저장된 한국어 선택을 따른다');
  await loadHwpFile(page, 'issue10678/leading-space-box.hwpx');
  const korean = await snapshot();
  await page.click('.menu-language');
  await page.waitForSelector('#opt-display-language', { visible: true });
  assert(await languageOptionsFit(), '한국어 언어 선택 항목의 전체 이름이 표시된다');
  await screenshot(page, 'issue5852-language-ko');
  await page.keyboard.press('Escape');
  assert(korean.pages === english.pages, '동일 원본의 한국어와 영어 쪽수가 일치한다');
  assert(JSON.stringify(korean.hwp) === JSON.stringify(english.hwp), '동일 원본의 한국어와 영어 HWP 저장 바이트가 일치한다');

  await visit('?lang=en');
  assert(await lang() === 'en', 'URL 영어가 저장된 한국어보다 우선한다');
  await selectLanguage('auto');
  assert(await page.evaluate(() => localStorage.getItem('rhwp-locale')) === null, '자동 선택은 저장된 언어를 지운다');
  await visit();
  assert(await lang() === 'en', '자동 선택으로 브라우저 영어를 다시 따른다');
  await loadHwpFile(page, 'issue10678/leading-space-box.hwpx');
  await page.evaluate(() => window.rhwpStudio.automation.execute('insert:hyperlink', {}, { allowDialog: true }));
  await page.waitForSelector('#hyperlink-web-tab', { visible: true });
  assert(await page.$eval('#hyperlink-web-tab', e => e.textContent) === 'Link target', '하이퍼링크 연결 대상 라벨이 영어로 표시된다');
  await screenshot(page, 'issue5852-hyperlink-en');
  await page.keyboard.press('Escape');
  await page.evaluate(async () => {
    const { showPdfImportDialog } = await import('/src/ui/pdf-import-dialog.ts');
    void showPdfImportDialog({ byteLength: 128, read: async () => {
      throw new Error('PDF should not be read before confirmation');
    } }, 'language-test.pdf', options => window.__wasm.getPdfImportPolicy(options)).catch(() => {});
  });
  await page.waitForSelector('.dialog-pdf-import', { visible: true });
  await page.click('.dialog-pdf-import-advanced > summary');
  assert(await page.$eval('.dialog-pdf-import', e => !/[가-힣]/.test(e.innerText)), 'PDF import and advanced settings are displayed in English');
  await screenshot(page, 'issue5852-pdf-import-en');
  await page.keyboard.press('Escape');
}, { skipLoadApp: true, isolatedContext: true });
