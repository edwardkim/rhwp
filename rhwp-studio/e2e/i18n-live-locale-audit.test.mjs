import { runTest, assert, createNewDocument, screenshot } from './helpers.mjs';

const base = process.env.VITE_URL || 'http://localhost:7700';
const execute = (page, command) => page.evaluate(id =>
  window.rhwpStudio.automation.execute(id, {}, { allowDialog: true }), command);
const label = (page, selector) => page.$eval(selector, el => el.textContent.trim());
const value = (page, selector) => page.$eval(selector, el => el.value);
const lang = page => page.evaluate(() => document.documentElement.lang);

async function switchLanguage(page, locale) {
  await page.click('.menu-language');
  await page.waitForSelector('#opt-display-language', { visible: true });
  await page.select('#opt-display-language', locale);
  await page.click('.dialog-wrap .dialog-btn-primary');
  await page.waitForFunction(expected => document.documentElement.lang === expected, {}, locale);
  await page.waitForSelector('#opt-display-language', { hidden: true });
}

async function auditEnglishCommands(page) {
  const audit = await page.evaluate(async () => {
    const { t } = await import('/src/i18n/index.ts');
    const automation = window.rhwpStudio.automation;
    const commands = automation.listCommands();
    const menu = automation.getMenuModel();
    const labels = [];
    const walk = nodes => nodes.forEach(node => {
      labels.push({ label: node.label, id: node.commandId || node.menuId || '' });
      if (node.items) walk(node.items);
      if (node.submenu) walk(node.submenu);
    });
    walk(menu);
    const markers = ['data-i18n', 'data-i18n-title', 'data-i18n-aria-label', 'data-i18n-placeholder', 'data-i18n-lines', 'data-i18n-label'];
    const stale = [];
    let markerCount = 0;
    for (const marker of markers) {
      for (const element of document.querySelectorAll('[' + marker + ']')) {
        markerCount++;
        const key = element.getAttribute(marker);
        const translated = t(key);
        const text = marker === 'data-i18n' || marker === 'data-i18n-lines'
          ? marker === 'data-i18n-lines' ? element.textContent : Array.from(element.childNodes).filter(node => node.nodeType === Node.TEXT_NODE).map(node => node.textContent).join('')
          : element.getAttribute(marker.slice('data-i18n-'.length));
        if (/[가-힣]/.test(text || '') && !/[가-힣]/.test(translated)) stale.push({ marker, key, text });
      }
    }
    return { commands: commands.length, menuItems: labels.length, markerCount, stale,
      korean: [...commands, ...labels].filter(item => /[가-힣]/.test(item.label)) };
  });
  console.log('[English inventory]', JSON.stringify(audit));
  assert(audit.korean.length === 0, '전체 명령 레지스트리와 메뉴 모델에 한국어 UI 문구가 남지 않는다');
  assert(audit.stale.length === 0, '정적 번역 표식의 텍스트와 접근성 라벨에 한국어가 남지 않는다');
}

runTest('전체 메뉴와 지속 UI 및 새 이름의 표시 언어를 양방향으로 확인한다', async ({ page }) => {
  await page.setViewport({ width: 1600, height: 900 });
  await page.goto(new URL('/?lang=ko', base).href, { waitUntil: 'domcontentloaded' });
  await page.waitForFunction(() => !!window.__wasm && !!window.__canvasView && window.rhwpStudio?.plugins?.isLoaded?.('ai-assistant'));
  await page.evaluate(() => {
    for (const button of document.querySelectorAll('.dialog-close')) button.click();
  });
  await createNewDocument(page);
  assert(await lang(page) === 'ko', '한국어 초기 실행');
  assert(await page.evaluate(() => window.__wasm.fileName) === '새 문서.hwp', '한국어 새 문서 기본 이름');
  await execute(page, 'ext:ai.toggle-panel');
  await page.waitForSelector('.ai-panel', { visible: true });
  await page.waitForFunction(() => document.querySelector('.ai-panel')?.dataset.state === 'none');
  await execute(page, 'insert:memo-here');
  await page.waitForSelector('.memo-inline-editor', { visible: true });
  await page.type('.memo-inline-editor input', '테스트 작성자');
  await page.type('.memo-inline-editor textarea', '메모 내용');
  const original = await page.evaluate(() => ({
    doc: window.__wasm.documentGeneration,
    author: document.querySelector('.memo-inline-editor input').value,
    memo: document.querySelector('.memo-inline-editor textarea').value,
  }));
  await switchLanguage(page, 'en');
  assert(await label(page, '#side-panel-host .spl-title') === 'AI Assistant', '열린 AI 패널 제목 즉시 영어');
  assert(await label(page, '.memo-margin .spl-title') === 'Margin comments', '열린 여백 메모 제목 즉시 영어');
  assert(await label(page, '.memo-inline-editor strong') === 'Insert memo', '작성 중 메모 제목 즉시 영어');
  assert(await label(page, '.ai-open-settings') === 'AI Settings', '기존 AI 버튼 즉시 영어');
  assert(await label(page, '[data-cmd="ext:ai.toggle-panel"] .md-label') === 'AI Assistant', 'Tools 메뉴 AI 이름 즉시 영어');
  assert(await label(page, '[data-cmd="ext:ai.settings"] .md-label') === 'AI Settings', 'Tools 메뉴 AI 설정 즉시 영어');
  assert(await page.$eval('#side-panel-host', el => el.getAttribute('aria-label')) === 'AI Assistant', '패널 접근성 이름도 영어');
  assert(await page.evaluate(() => window.__wasm.documentGeneration) === original.doc, '문서 교체 없음');
  assert(await value(page, '.memo-inline-editor input') === original.author && await value(page, '.memo-inline-editor textarea') === original.memo, '메모 작성값 보존');
  await auditEnglishCommands(page);
  await screenshot(page, 'issue10707-panels-en');
  await switchLanguage(page, 'ko');
  assert(await label(page, '#side-panel-host .spl-title') === 'AI 도우미', '열린 AI 패널 제목 즉시 한국어');
  assert(await label(page, '.memo-margin .spl-title') === '여백 메모', '열린 여백 메모 제목 즉시 한국어');
  assert(await value(page, '.memo-inline-editor textarea') === original.memo, '반대 방향 전환 시 작성값 보존');
  await page.click('.memo-inline-editor button:last-child');
  await page.waitForSelector('.memo-inline-editor', { hidden: true });

  await execute(page, 'insert:bookmark');
  await page.waitForSelector('.bm-name-input', { visible: true });
  assert(await value(page, '.bm-name-input') === '책갈피1', '한국어 책갈피 제안 이름');
  await page.$eval('.bm-name-input', el => { el.value = '사용자 책갈피'; });
  await page.click('.bm-dialog .dialog-btn-primary');
  await page.waitForSelector('.bm-dialog', { hidden: true });
  await switchLanguage(page, 'en');
  await execute(page, 'insert:bookmark');
  await page.waitForSelector('.bm-name-input', { visible: true });
  assert(await value(page, '.bm-name-input') === 'Bookmark2', '영어 책갈피 제안 이름');
  assert(await page.$eval('.bm-list', el => el.textContent.includes('사용자 책갈피')), '기존 사용자 책갈피 이름은 보존');
  await screenshot(page, 'issue10707-bookmark-en');
  await page.keyboard.press('Escape');
  await execute(page, 'insert:field');
  await page.waitForSelector('.field-edit-input', { visible: true });
  assert(await value(page, '.field-edit-input') === 'Enter text', '영어 누름틀 기본 안내문');
  await page.keyboard.press('Escape');
  await createNewDocument(page);
  await execute(page, 'insert:bookmark');
  await page.waitForSelector('.bm-name-input', { visible: true });
  assert(await value(page, '.bm-name-input') === 'Bookmark1', '영어 빈 문서의 첫 책갈피 기본 이름');
  await page.keyboard.press('Escape');
  assert(await page.evaluate(() => window.__wasm.fileName) === 'New Document.hwp', '영어 새 문서 기본 이름');
  assert(await page.evaluate(() => window.__wasm.isNewDocument), '새 문서의 저장 상태는 언어에 의존하지 않는다');
  await switchLanguage(page, 'ko');
  assert(await page.evaluate(() => window.__wasm.fileName) === '새 문서.hwp', '미저장 새 문서 기본 이름도 한국어 전환');
  // 비모달 창은 환경 설정을 여는 동안 계속 살아 있으므로 제목과 표시 문구를 갱신해야 한다.
  for (const [command, selector, english] of [
    ['edit:compare-documents', '.doc-compare-dialog', 'Compare'],
    ['edit:document-history', '.history-dialog', 'History'],
  ]) {
    await execute(page, command);
    await page.waitForSelector(selector, { visible: true });
    await switchLanguage(page, 'en');
    const title = await label(page, selector + ' .compare-dialog-title span');
    assert(!/[가-힣]/.test(title) && title.toLowerCase().includes(english.toLowerCase()), command + ' 열린 창의 제목 영어 전환');
    await page.click(selector + ' .dialog-close');
    await page.waitForSelector(selector, { hidden: true });
    await switchLanguage(page, 'ko');
  }
  // 재사용 대화상자는 직전 로케일의 내부 캐시를 재사용하면 안 된다.
  await execute(page, 'insert:equation');
  await page.waitForSelector('.eq-dialog', { visible: true });
  assert(/[가-힣]/.test(await label(page, '.eq-dialog .dialog-title')), '수식 편집 한국어 제목');
  await page.click('.eq-dialog .dialog-close');
  await page.waitForSelector('.eq-dialog', { hidden: true });
  await switchLanguage(page, 'en');
  await execute(page, 'insert:equation');
  await page.waitForSelector('.eq-dialog', { visible: true });
  assert(!/[가-힣]/.test(await label(page, '.eq-dialog .dialog-title')), '재사용 수식 편집 대화상자 영어 제목');
  await page.click('.eq-dialog .dialog-close');
  await page.waitForSelector('.eq-dialog', { hidden: true });
  for (const id of ['edit:goto', 'format:para-shape', 'format:para-num-shape', 'format:style-dialog',
    'page:setup', 'page:page-border', 'page:col-settings', 'page:section-settings',
    'insert:symbols', 'insert:endnote-shape', 'table:create', 'ext:ai.settings']) {
    await execute(page, id);
    if (id === 'table:create') {
      await page.waitForFunction(() => Array.from(document.querySelectorAll('div')).some(el =>
        Array.from(el.childNodes).some(node => node.nodeType === Node.TEXT_NODE && node.textContent.trim() === 'Insert Table...')));
      await page.evaluate(() => Array.from(document.querySelectorAll('div')).find(el =>
        Array.from(el.childNodes).some(node => node.nodeType === Node.TEXT_NODE && node.textContent.trim() === 'Insert Table...')).click());
    }
    await page.waitForSelector('.modal-overlay .dialog-wrap', { visible: true });
    const title = await page.evaluate(() => {
      const dialogs = document.querySelectorAll('.modal-overlay .dialog-wrap');
      return dialogs[dialogs.length - 1].querySelector('.dialog-title')?.textContent || '';
    });
    assert(title.trim() !== '' && !/[가-힣]/.test(title), id + ' 영어 대화상자 제목');
    if (id === 'format:style-dialog') {
      await page.click('.sd-icon-bar button:first-child');
      await page.waitForSelector('.se-field-input', { visible: true });
      assert(await value(page, '.se-field-input') === 'New Style', '영어 새 스타일 기본 이름');
      await page.evaluate(() => Array.from(document.querySelectorAll('.modal-overlay')).at(-1).querySelector('.dialog-close').click());
      await page.waitForSelector('.se-field-input', { hidden: true });
    }
    await page.click('.modal-overlay .dialog-close');
    await page.waitForSelector('.modal-overlay', { hidden: true });
  }
  await auditEnglishCommands(page);

}, { skipLoadApp: true, isolatedContext: true });
