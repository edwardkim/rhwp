/**
 * E2E 테스트 — 머리말/꼬리말 편집 중 Tab 은 포커스를 넘기지 않고 탭 문자를 넣는다
 *
 * 검증 항목:
 * 1. 머리말·꼬리말에서 Tab 을 누르면 커서 자리에 탭 문자가 들어가고 편집 문맥·포커스가 유지된다
 *    (종전에는 모드 분기가 Tab 을 받지 않아 브라우저 기본 동작으로 포커스가 편집 영역 밖으로 빠졌다)
 * 2. Shift+Tab 은 글자를 넣지 않고 포커스만 지킨다
 * 3. 실행 취소·다시 실행이 탭 한 글자 단위로 동작한다
 * 4. 선택이 있으면 선택을 탭으로 치환한다
 * 5. 넣은 탭은 HWP·HWPX 로 저장 → 다시 열기 → 재저장 → 다시 열기 뒤에도 남는다
 */

import { runTest, createNewDocument, assert } from './helpers.mjs';

process.env.VITE_URL = process.env.VITE_URL || 'http://localhost:7700';

const settle = (page, ms = 300) => page.evaluate((delay) => new Promise(r => setTimeout(r, delay)), ms);

const readArea = (page, isHeader) => page.evaluate((isHeader) => {
  const handler = window.__inputHandler;
  const cursor = handler.cursor;
  const paragraph = JSON.parse(handler.wasm.getHeaderFooterParaInfo(cursor.hfSectionIdx, isHeader, cursor.hfApplyTo, 0));
  return {
    inHeaderFooter: cursor.isInHeaderFooter(),
    text: paragraph.text,
    offset: cursor.hfCharOffset,
    editorFocused: document.activeElement === handler.textarea,
  };
}, isHeader);

const readSavedText = (page, isHeader) => page.evaluate((isHeader) => {
  const wasm = window.__wasm;
  const read = () => JSON.parse(wasm.getHeaderFooterParaInfo(0, isHeader, 0, 0)).text;
  const results = [];
  for (const [format, bytes] of [['hwp', wasm.exportHwp()], ['hwpx', wasm.exportHwpx()]]) {
    wasm.loadDocument(bytes, 'hf-tab.' + format);
    results.push([format + ' 다시 열기', read()]);
    const resaved = format === 'hwp' ? wasm.exportHwp() : wasm.exportHwpx();
    wasm.loadDocument(resaved, 'hf-tab-resaved.' + format);
    results.push([format + ' 재저장 후 다시 열기', read()]);
  }
  return results;
}, isHeader);

runTest('머리말·꼬리말 편집 중 Tab 키', async ({ page }) => {
  for (const isHeader of [true, false]) {
    const label = isHeader ? '머리말' : '꼬리말';
    await createNewDocument(page);
    // 첫 실행 안내가 떠 있으면 모달이 키 전파를 막는다 — 정상 경로로 닫는다.
    await page.evaluate(() => document.querySelector('.modal-overlay .dialog-btn-primary')?.click());
    await settle(page);

    // 실제 메뉴 명령으로 머리말/꼬리말을 만들고 편집 모드에 들어간다.
    await page.evaluate((commandId) => {
      const handler = window.__inputHandler;
      handler.focus();
      handler.dispatcher.dispatch(commandId);
    }, isHeader ? 'page:header-create' : 'page:footer-create');
    await settle(page);
    const entered = await readArea(page, isHeader);
    assert(entered.inHeaderFooter && entered.editorFocused, `${label}: 편집 모드 진입 (${JSON.stringify(entered)})`);

    // ── TC1: Tab 은 탭 문자를 넣고 포커스·문맥을 유지한다 ──
    await page.keyboard.type('AB', { delay: 30 });
    await settle(page);
    await page.keyboard.press('Tab');
    await settle(page);
    const afterTab = await readArea(page, isHeader);
    assert(afterTab.editorFocused, `${label} TC1: Tab 뒤에도 포커스가 편집 영역에 남는다`);
    assert(afterTab.inHeaderFooter, `${label} TC1: Tab 뒤에도 편집 문맥 유지`);
    assert(afterTab.text === 'AB\t' && afterTab.offset === 3,
      `${label} TC1: 커서 자리에 탭 문자 삽입 (${JSON.stringify(afterTab)})`);

    await page.keyboard.type('C', { delay: 30 });
    await settle(page);
    const afterType = await readArea(page, isHeader);
    assert(afterType.text === 'AB\tC' && afterType.offset === 4,
      `${label} TC1: Tab 뒤 입력이 같은 문단에 이어진다 (${JSON.stringify(afterType)})`);

    // ── TC2: Shift+Tab 은 글자를 넣지 않고 포커스만 지킨다 ──
    await page.keyboard.down('Shift');
    await page.keyboard.press('Tab');
    await page.keyboard.up('Shift');
    await settle(page);
    const afterShiftTab = await readArea(page, isHeader);
    assert(afterShiftTab.editorFocused && afterShiftTab.inHeaderFooter,
      `${label} TC2: Shift+Tab 뒤에도 포커스·문맥 유지`);
    assert(afterShiftTab.text === 'AB\tC' && afterShiftTab.offset === 4,
      `${label} TC2: Shift+Tab 은 글자를 넣지 않는다 (${JSON.stringify(afterShiftTab)})`);

    // ── TC3: 실행 취소·다시 실행 ──
    const undo = async () => {
      await page.keyboard.down('Control');
      await page.keyboard.press('z');
      await page.keyboard.up('Control');
      await settle(page);
      return readArea(page, isHeader);
    };
    const redo = async () => {
      await page.keyboard.down('Control');
      await page.keyboard.down('Shift');
      await page.keyboard.press('z');
      await page.keyboard.up('Shift');
      await page.keyboard.up('Control');
      await settle(page);
      return readArea(page, isHeader);
    };
    const undoC = await undo();
    assert(undoC.text === 'AB\t' && undoC.offset === 3, `${label} TC3: 실행 취소 1 — 'C' 제거 (${JSON.stringify(undoC)})`);
    const undoTab = await undo();
    assert(undoTab.text === 'AB' && undoTab.offset === 2 && undoTab.inHeaderFooter,
      `${label} TC3: 실행 취소 2 — 탭 한 글자 제거 (${JSON.stringify(undoTab)})`);
    const redoTab = await redo();
    assert(redoTab.text === 'AB\t' && redoTab.offset === 3, `${label} TC3: 다시 실행 — 탭 복원 (${JSON.stringify(redoTab)})`);
    const redoC = await redo();
    assert(redoC.text === 'AB\tC' && redoC.offset === 4, `${label} TC3: 다시 실행 — 'C' 복원 (${JSON.stringify(redoC)})`);

    // ── TC4: 선택이 있으면 선택을 탭으로 치환한다 ──
    await page.keyboard.down('Shift');
    await page.keyboard.press('ArrowLeft');
    await page.keyboard.up('Shift');
    await settle(page);
    await page.keyboard.press('Tab');
    await settle(page);
    const afterReplace = await readArea(page, isHeader);
    assert(afterReplace.text === 'AB\t\t' && afterReplace.offset === 4 && afterReplace.editorFocused,
      `${label} TC4: 선택한 'C' 를 탭으로 치환 (${JSON.stringify(afterReplace)})`);

    // ── TC5: HWP·HWPX 저장 → 다시 열기 → 재저장 → 다시 열기 ──
    for (const [step, text] of await readSavedText(page, isHeader)) {
      assert(text === 'AB\t\t', `${label} TC5: ${step} 뒤에도 탭 유지 (${JSON.stringify(text)})`);
    }
  }
});
