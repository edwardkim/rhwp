/**
 * #4026: 각주 편집 중에도 전역 되돌리기와 찾아가기 단축키가 동작해야 한다.
 */
import { runTest, loadHwpFile, createNewDocument, assert } from './helpers.mjs';

async function waitForUi(page) {
  await page.evaluate(() => new Promise(resolve => setTimeout(resolve, 300)));
}

async function enterFirstFootnote(page) {
  await page.evaluate(() => {
    const handler = window.__inputHandler;
    if (!handler) throw new Error('input handler를 찾을 수 없습니다');

    handler.cursor.enterFootnoteMode(0, 3, 0, 0, 0);
    handler.eventBus.emit('footnoteModeChanged', true);
    handler.cursor.setFnCursorPosition(0, 0);
    handler.active = true;
    handler.focus();
    handler.updateCaret();
  });
  await waitForUi(page);
}

async function footnoteCursor(page) {
  return await page.evaluate(() => {
    const cursor = window.__inputHandler?.cursor;
    return {
      inFootnote: cursor?.isInFootnote?.() ?? false,
      innerParaIdx: cursor?.fnInnerParaIdx,
      charOffset: cursor?.fnCharOffset,
    };
  });
}

async function pressMetaZ(page) {
  await page.keyboard.down('Meta');
  await page.keyboard.press('KeyZ');
  await page.keyboard.up('Meta');
}

async function openGotoWithOptionG(page) {
  await page.keyboard.down('Alt');
  await page.keyboard.press('KeyG');
  await page.keyboard.up('Alt');
  await page.waitForSelector('.modal-overlay .goto-dialog-body', { timeout: 10_000 });
}

runTest('#4026 각주 편집 전역 단축키', async ({ page }) => {
  await loadHwpFile(page, 'footnote-01.hwp');
  await enterFirstFootnote(page);

  const beforeInput = await footnoteCursor(page);
  assert(beforeInput.inFootnote, '각주 편집 모드에 진입');

  await page.keyboard.type('X');
  await waitForUi(page);
  const afterInput = await footnoteCursor(page);
  assert(
    afterInput.charOffset === beforeInput.charOffset + 1,
    `각주 텍스트 입력 후 커서 이동 (${beforeInput.charOffset} -> ${afterInput.charOffset})`,
  );

  await pressMetaZ(page);
  await waitForUi(page);
  const afterUndo = await footnoteCursor(page);
  assert(afterUndo.inFootnote, 'Cmd+Z 후에도 각주 편집 모드 유지');
  assert(
    afterUndo.charOffset === beforeInput.charOffset,
    `Cmd+Z가 각주 입력을 되돌림 (${afterInput.charOffset} -> ${afterUndo.charOffset})`,
  );

  await openGotoWithOptionG(page);
  const gotoVisible = await page.$('.modal-overlay .goto-dialog-body');
  assert(gotoVisible !== null, 'Option+G가 각주 편집 중 찾아가기 대화상자를 표시');
  await page.keyboard.press('Escape');
  await page.waitForSelector('.modal-overlay', { hidden: true, timeout: 10_000 });

  // #10613: 각주·미주 Tab은 문자 입력이며 브라우저 포커스 이동이 아니다.
  for (const endnote of [false, true]) {
    await createNewDocument(page);
    const target = await page.evaluate(endnote => {
      const handler = window.__inputHandler;
      const wasm = window.__wasm;
      const note = endnote ? wasm.insertEndnote(0, 0, 0) : wasm.insertFootnote(0, 0, 0);
      const prefix = wasm.getFootnoteInfo(0, note.paraIdx, note.controlIdx).texts[0];
      handler.cursor.enterFootnoteMode(0, note.paraIdx, note.controlIdx, 0, 0);
      handler.eventBus.emit('footnoteModeChanged', true);
      handler.cursor.setFnCursorPosition(0, [...prefix].length);
      handler.active = true;
      handler.focus();
      handler.updateCaret();
      return { para: note.paraIdx, control: note.controlIdx, prefix };
    }, endnote);
    await page.keyboard.type('AB');
    await page.keyboard.press('Tab');
    assert(await page.evaluate(() => document.activeElement === window.__inputHandler.textarea), 'Tab 후 편집 포커스 유지');
    await page.keyboard.type('C');
    const text = () => page.evaluate(({para, control}) => window.__wasm.getFootnoteInfo(0, para, control).texts[0], target);
    assert(await text() === target.prefix + 'AB\tC', '각주·미주 Tab 문자 입력');
    const offset = (await footnoteCursor(page)).charOffset;
    await page.keyboard.press('ArrowLeft');
    assert((await footnoteCursor(page)).charOffset === offset - 1, '탭 뒤 좌우 이동');
    await page.keyboard.press('End');
    assert((await footnoteCursor(page)).charOffset === offset, '탭 포함 문단 끝 이동');
    await page.keyboard.down('Shift');
    await page.keyboard.press('Tab');
    await page.keyboard.up('Shift');
    assert(await text() === target.prefix + 'AB\tC', 'Shift+Tab은 문서 변경 없음');
    assert(await page.evaluate(() => document.activeElement === window.__inputHandler.textarea), 'Shift+Tab 후 편집 포커스 유지');
  }

});
