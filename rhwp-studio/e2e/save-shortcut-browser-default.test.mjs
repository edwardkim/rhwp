/**
 * E2E (관계형): Ctrl+S 는 한글 IME 상태·포커스 위치와 무관하게 문서 저장으로 간다.
 *
 * 앱이 이 키를 놓치면 브라우저의 "페이지 저장" 이 열려 파일 형식이 HTML 로 뜬다. 실제 키 입력을
 * CDP 로 보내고, 저장 picker 호출 횟수와 기본 동작 차단 여부를 함께 본다.
 */
import { runTest, setTestCase, createNewDocument, clickEditArea, assert } from './helpers.mjs';

const settle = () => new Promise((resolve) => setTimeout(resolve, 400));

await runTest('Ctrl+S 는 브라우저 페이지 저장으로 넘어가지 않는다', async ({ page }) => {
  await createNewDocument(page);
  await clickEditArea(page);
  await page.evaluate(() => {
    window.__saves = [];
    window.__leaked = 0;
    window.showSaveFilePicker = async (options) => {
      window.__saves.push(options.types.flatMap((t) => Object.values(t.accept).flat()));
      throw new DOMException('cancel', 'AbortError');
    };
    window.addEventListener('keydown', (e) => {
      if (e.ctrlKey && e.code === 'KeyS') {
        if (!e.defaultPrevented) window.__leaked += 1;
        e.preventDefault();
      }
    });
  });
  const cdp = await page.createCDPSession();
  const ctrlS = async (key, keyCode = 83) => {
    const event = { modifiers: 2, key, code: 'KeyS', windowsVirtualKeyCode: keyCode };
    await cdp.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...event });
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', ...event });
    await settle();
    return page.evaluate(() => {
      const result = { saves: window.__saves, leaked: window.__leaked };
      window.__saves = [];
      window.__leaked = 0;
      return result;
    });
  };
  const check = (name, result) => assert(
    result.leaked === 0 && result.saves.length === 1 && result.saves[0].every((ext) => /^\.hwpx?$/.test(ext)),
    `${name}: 한글 문서 형식으로 한 번만 저장 (${JSON.stringify(result)})`,
  );

  setTestCase('편집기 포커스');
  await page.evaluate(() => window.__inputHandler.focus());
  check('영문 입력', await ctrlS('s'));
  check('한글 입력', await ctrlS('ㄴ'));
  check('한글 조합 중', await ctrlS('Process', 229));

  setTestCase('편집기 밖 포커스');
  await page.evaluate(() => { document.activeElement?.blur(); });
  check('포커스 없음', await ctrlS('s'));
  await page.evaluate(() => { document.querySelector('#font-size').focus(); });
  check('글자 크기 입력란', await ctrlS('s'));

  setTestCase('모달 내부 입력란');
  await page.evaluate(() => window.__inputHandler.dispatcher.dispatch('file:page-setup'));
  await page.waitForSelector('.modal-overlay input');
  await page.evaluate(() => {
    document.querySelector('.modal-overlay input').focus();
    window.addEventListener('keydown', e => { window.__modalSaveEvent = e; }, { capture: true, once: true });
  });
  const modalSave = await ctrlS('s');
  const modalBlocked = await page.evaluate(() => window.__modalSaveEvent.defaultPrevented);
  assert(modalBlocked && modalSave.saves.length === 0, '모달 Ctrl+S는 기본 저장과 문서 저장을 차단');
  const compositionBlocked = await page.evaluate(() => {
    const input = document.querySelector('.modal-overlay input');
    return [
      { metaKey: true, key: 'ㄴ', code: 'KeyS' },
      { ctrlKey: true, key: 'Process', code: 'KeyS', isComposing: true },
    ].every(data => {
      const event = new KeyboardEvent('keydown', { ...data, bubbles: true, cancelable: true });
      input.dispatchEvent(event);
      return event.defaultPrevented;
    });
  });
  assert(compositionBlocked, '모달 Meta+S와 IME 조합 중 Ctrl+S의 기본 동작도 차단');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('.modal-overlay'));

  // 찾기 창·커맨드 팔레트도 capture에서 전파를 끊는다. .modal-overlay 가 아니어도 기본 저장을 막는다.
  // 화면을 덮는 커맨드 팔레트는 모달처럼 저장하지 않고, 비모달인 찾기 창은 문서를 저장한다.
  setTestCase('찾기 창·커맨드 팔레트 입력란');
  const swallowedInputs = [
    ['찾기 창', '.find-dialog input', '.find-dialog', 1, () => page.evaluate(() => window.__inputHandler.dispatcher.dispatch('edit:find'))],
    ['커맨드 팔레트', '.cp-overlay input', '.cp-overlay', 0, async () => {
      await page.evaluate(() => window.__inputHandler.focus());
      await page.keyboard.down('Control'); await page.keyboard.press('/'); await page.keyboard.up('Control');
    }],
  ];
  for (const [name, inputSelector, rootSelector, saves, open] of swallowedInputs) {
    await open();
    await page.waitForSelector(inputSelector, { visible: true });
    await page.evaluate((selector) => {
      document.querySelector(selector).focus();
      window.addEventListener('keydown', e => { window.__swallowedSaveEvent = e; }, { capture: true, once: true });
    }, inputSelector);
    const result = await ctrlS('s');
    const blocked = await page.evaluate(() => window.__swallowedSaveEvent.defaultPrevented);
    assert(
      blocked && result.saves.length === saves && result.saves.every((exts) => exts.every((ext) => /^\.hwpx?$/.test(ext))),
      `${name} Ctrl+S는 기본 저장을 차단하고 문서 저장 ${saves}회 (prevented ${blocked}, ${JSON.stringify(result.saves)})`,
    );
    await page.keyboard.press('Escape');
    await page.waitForFunction((selector) => !document.querySelector(selector)?.offsetParent, {}, rootSelector);
  }

  // 줄 간격 직접 입력처럼 blur 때 값을 확정하는 입력란: 저장 파일에 입력값이 들어가야 한다.
  setTestCase('blur 확정 입력란');
  await page.evaluate(() => {
    window.__inputHandler.focus();
    window.showSaveFilePicker = async () => ({
      name: 'saved.hwp',
      createWritable: async () => ({
        write: async (blob) => { window.__savedBytes = new Uint8Array(await blob.arrayBuffer()); },
        close: async () => {},
      }),
    });
  });
  await page.evaluate(() => document.querySelector('#linespacing-select').dispatchEvent(new MouseEvent('dblclick', { bubbles: true })));
  await page.waitForSelector('input.sb-ls-select');
  await page.keyboard.type('237');
  await ctrlS('s');
  await settle();
  const saved = await page.evaluate(() => {
    const current = window.__wasm.exportHwp();
    const bytes = window.__savedBytes;
    return {
      lineSpacing: document.querySelector('#linespacing-select').value,
      inputOpen: !!document.querySelector('input.sb-ls-select'),
      savedSameAsDocument: !!bytes && bytes.length === current.length && bytes.every((b, i) => b === current[i]),
    };
  });
  assert(saved.lineSpacing === '237' && !saved.inputOpen, `줄 간격 입력값이 문서에 확정됨 (${JSON.stringify(saved)})`);
  assert(saved.savedSameAsDocument, `저장 파일이 입력값을 반영한 문서와 같음 (${JSON.stringify(saved)})`);
});
