/**
 * E2E (관계형): Ctrl+F·P·O 는 포커스 위치와 무관하게 편집기 안에서 누른 것과 같은 Studio 명령을
 * 한 번만 실행하고, 브라우저 기본 동작(찾기·인쇄·파일 열기)으로 넘어가지 않는다.
 *
 * 실제 키 입력을 CDP 로 보내 window capture 리스너가 잡은 이벤트의 defaultPrevented 와
 * dispatcher.dispatch 호출 횟수를 함께 본다. 인쇄·열기는 모달/파일 선택창을 피하려고 호출만 센다.
 */
import { runTest, setTestCase, createNewDocument, clickEditArea, assert } from './helpers.mjs';

const settle = () => new Promise((resolve) => setTimeout(resolve, 300));
// 키가 도착하지 않은 빈 배열을 차단으로 세지 않도록 keydown 이 정확히 한 번 왔는지도 본다.
const blocked = ({ prevented }) => prevented.length === 1 && prevented[0];

const KEYS = [
  ['Ctrl+F', 'f', 'KeyF', 70, 'edit:find'],
  ['Ctrl+P', 'p', 'KeyP', 80, 'file:print'],
  ['Ctrl+O', 'o', 'KeyO', 79, 'file:open'],
  ['한글 Ctrl+F', 'ㄹ', 'KeyF', 70, 'edit:find'],
  ['한글 Ctrl+P', 'ㅔ', 'KeyP', 80, 'file:print'],
  ['한글 Ctrl+O', 'ㅐ', 'KeyO', 79, 'file:open'],
  ['조합 중 Ctrl+F', 'Process', 'KeyF', 229, 'edit:find'],
  ['조합 중 Ctrl+P', 'Process', 'KeyP', 229, 'file:print'],
  ['조합 중 Ctrl+O', 'Process', 'KeyO', 229, 'file:open'],
  ['Cmd+F', 'f', 'KeyF', 70, 'edit:find', 4],
  ['Cmd+P', 'p', 'KeyP', 80, 'file:print', 4],
  ['Cmd+O', 'o', 'KeyO', 79, 'file:open', 4],
];

await runTest('Ctrl+F·P·O 는 브라우저 기본 동작으로 넘어가지 않는다', async ({ page }) => {
  await createNewDocument(page);
  await clickEditArea(page);
  await page.evaluate(() => {
    const dispatcher = window.__inputHandler.dispatcher;
    const original = dispatcher.dispatch.bind(dispatcher);
    window.__rhwpTestPlatformKind = 'other';
    window.__calls = [];
    window.__events = [];
    window.__realDispatch = original;
    dispatcher.dispatch = (id, ...rest) => {
      window.__calls.push(id);
      if (id === 'edit:find') return original(id, ...rest); // 찾기 창은 실제로 연다
      return undefined; // 인쇄 모달·파일 선택창은 열지 않고 호출만 센다
    };
    window.addEventListener('keydown', (e) => { window.__events.push(e); }, true);
  });
  const cdp = await page.createCDPSession();
  const press = async (key, code, keyCode, modifiers = 2) => {
    await page.evaluate(() => { window.__calls = []; window.__events = []; });
    const event = { modifiers, key, code, windowsVirtualKeyCode: keyCode };
    await cdp.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...event });
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', ...event });
    await settle();
    return page.evaluate(() => ({
      calls: window.__calls,
      prevented: window.__events.map((e) => e.defaultPrevented),
    }));
  };
  const closeFind = async () => {
    await page.evaluate(() => document.querySelector('.find-dialog input')?.focus());
    if (await page.$('.find-dialog')) await page.keyboard.press('Escape');
    await page.waitForFunction(() => !document.querySelector('.find-dialog')?.offsetParent);
  };

  const focusCases = [
    ['편집기', () => window.__inputHandler.focus()],
    ['포커스 없음', () => { document.activeElement?.blur(); }],
    ['글자 크기 입력란', () => document.querySelector('#font-size').focus()],
    ['스타일 선택 상자', () => document.querySelector('#style-name').focus()],
  ];
  for (const [focusName, focus] of focusCases) {
    setTestCase(focusName);
    for (const [label, key, code, keyCode, command, modifiers] of KEYS) {
      await page.evaluate(focus);
      const result = await press(key, code, keyCode, modifiers);
      assert(
        blocked(result) && result.calls.filter((id) => id === command).length === 1,
        `${focusName} ${label}: 기본 동작 차단 + ${command} 한 번 (${JSON.stringify(result)})`,
      );
      if (command === 'edit:find') await closeFind();
    }
  }

  // 그리기 모드: 편집기 textarea 는 Ctrl 조합을 흘려보낸다. 전역 처리가 textarea 를 blur 하면
  // 이후 Esc 가 닿지 않아 그리기를 취소할 수 없다.
  setTestCase('그리기 모드');
  for (const [mode, flag] of [['polygon', 'polygonDrawingMode'], ['connector-straight', 'connectorDrawingMode']]) {
    for (const [label, key, code, keyCode, command, modifiers] of KEYS.slice(0, 3)) {
      await page.evaluate((m) => { window.__inputHandler.focus(); window.__inputHandler.enterShapePlacementMode(m); }, mode);
      const result = await press(key, code, keyCode, modifiers);
      // 찾기는 명령 자체가 찾기 창으로 포커스를 옮기므로 포커스 유지·Esc 종료는 인쇄·열기에서만 본다.
      const keepsEditor = command !== 'edit:find';
      const stillFocused = await page.evaluate(() => document.activeElement === window.__inputHandler.textarea);
      await page.keyboard.press('Escape');
      await settle();
      const exited = await page.evaluate((f) => !window.__inputHandler[f], flag);
      assert(
        blocked(result) && result.calls.filter((id) => id === command).length === 1
          && (!keepsEditor || (stillFocused && exited)),
        `${mode} ${label}: 기본 동작 차단 + 명령 한 번${keepsEditor ? ' + 편집기 포커스 유지 + Esc 로 그리기 종료' : ''} (${JSON.stringify({ ...result, stillFocused, exited })})`,
      );
      if (command === 'edit:find') await closeFind();
      await page.evaluate(() => window.__inputHandler.focus());
    }
  }

  // 키 반복(repeat)은 명령을 다시 실행하지 않되 기본 동작은 막는다.
  setTestCase('키 반복');
  await page.evaluate(() => document.querySelector('#font-size').focus());
  for (const [label, key, code, keyCode, command] of KEYS.slice(0, 3)) {
    await page.evaluate(() => { window.__calls = []; window.__events = []; });
    const event = { modifiers: 2, key, code, windowsVirtualKeyCode: keyCode, autoRepeat: true };
    await cdp.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...event });
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', ...event });
    await settle();
    const result = await page.evaluate(() => ({ calls: window.__calls, prevented: window.__events.map((e) => e.defaultPrevented) }));
    assert(
      blocked(result) && result.calls.length === 0,
      `반복 ${label}: 기본 동작 차단, 명령 실행 없음 (${JSON.stringify(result)})`,
    );
  }

  // 모달·커맨드 팔레트가 떠 있으면 명령은 실행하지 않고 기본 동작만 막는다.
  setTestCase('모달·커맨드 팔레트');
  const overlays = [
    ['모달', '.modal-overlay input', async () => page.evaluate(() => window.__realDispatch('file:page-setup'))],
    ['커맨드 팔레트', '.cp-overlay input', async () => {
      await page.evaluate(() => window.__inputHandler.focus());
      await page.keyboard.down('Control'); await page.keyboard.press('/'); await page.keyboard.up('Control');
    }],
  ];
  for (const [name, inputSelector, open] of overlays) {
    for (const [label, key, code, keyCode, command, modifiers] of KEYS.slice(0, 3)) {
      await open();
      await page.waitForSelector(inputSelector, { visible: true });
      await page.evaluate((selector) => document.querySelector(selector).focus(), inputSelector);
      const result = await press(key, code, keyCode, modifiers);
      assert(
        blocked(result) && result.calls.length === 0,
        `${name} ${label}: 기본 동작 차단, 명령 실행 없음 (${JSON.stringify(result)})`,
      );
      await page.keyboard.press('Escape');
      await page.waitForFunction(() => !document.querySelector('.modal-overlay, .cp-overlay'));
    }
  }

  setTestCase('찾기 창 입력란');
  for (const [label, key, code, keyCode, command, modifiers] of KEYS) {
    await page.evaluate(() => window.__inputHandler.dispatcher.dispatch('edit:find'));
    await page.waitForSelector('.find-dialog input', { visible: true });
    await page.evaluate(() => document.querySelector('.find-dialog input').focus());
    const result = await press(key, code, keyCode, modifiers);
    assert(
      blocked(result) && result.calls.filter((id) => id === command).length === 1,
      `찾기 창 ${label}: 기본 동작 차단 + ${command} 한 번 (${JSON.stringify(result)})`,
    );
    await closeFind();
  }

  // macOS Ctrl+F/P/O are native text-editing bindings in ordinary inputs. The
  // editor keeps its existing Hancom shortcuts; Command remains the app shortcut.
  setTestCase('macOS 입력란 기본 편집키');
  await page.evaluate(() => { window.__rhwpTestPlatformKind = 'mac'; });
  for (const [label, key, code, keyCode] of KEYS.slice(0, 3)) {
    await page.evaluate(() => document.querySelector('#font-size').focus());
    const toolbar = await press(key, code, keyCode);
    assert(toolbar.calls.length === 0 && toolbar.prevented.length === 1 && !toolbar.prevented[0],
      `macOS 툴바 ${label}: 입력란 기본 동작 유지 (${JSON.stringify(toolbar)})`);

    await page.evaluate(() => window.__realDispatch('edit:find'));
    await page.waitForSelector('.find-dialog input', { visible: true });
    await page.evaluate(() => document.querySelector('.find-dialog input').focus());
    const find = await press(key, code, keyCode);
    assert(find.calls.length === 0 && find.prevented.length === 1 && !find.prevented[0],
      `macOS 찾기 입력란 ${label}: 입력란 기본 동작 유지 (${JSON.stringify(find)})`);
    await closeFind();
  }
  for (const [label, key, code, keyCode, command, modifiers] of KEYS.slice(9)) {
    await page.evaluate(() => document.querySelector('#font-size').focus());
    const result = await press(key, code, keyCode, modifiers);
    assert(blocked(result) && result.calls.filter((id) => id === command).length === 1,
      `macOS ${label}: Studio 명령 한 번 (${JSON.stringify(result)})`);
    if (command === 'edit:find') await closeFind();
  }
});
