/**
 * 주석 갱신: 2026-12-27 23:37 KST. 직전 변경 2026-12-27 10:38 KST.
 * 글자처럼 취급한 그림이 있는 문단에서 플랫폼별 이동·삭제 단축키가 단어 경계를 지키는지 실제 키로 검사한다.
 * 멈추는 자리는 한/글 2022 에서 잰 값이다(그림 한 개 = 한 칸).
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

/** `P` 자리에 글자처럼 취급한 그림을 넣은 한 줄을 본문이나 표 칸에 만든다. */
const prepare = (page, line, inCell) => page.evaluate(async ({ line, inCell }) => {
  const wasm = window.__wasm;
  const png = Uint8Array.from(atob(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC',
  ), c => c.charCodeAt(0));
  let target = null;
  if (inCell) {
    const table = wasm.createTable(0, 0, 0, 1, 1);
    const cellPath = [{ controlIndex: table.controlIdx, cellIndex: 0, cellParaIndex: 0 }];
    target = { para: table.paraIdx, cellPath, json: JSON.stringify(cellPath) };
  }
  const text = line.replaceAll('P', '');
  if (target) wasm.insertTextInCellByPath(0, target.para, target.json, 0, text);
  else wasm.insertText(0, 0, 0, text);
  const at = line.indexOf('P');
  const inline = { treatAsChar: true };
  if (target) {
    const pic = wasm.insertPictureInCell(0, target.para, at, target.json, png, 1134, 567, 1, 1, 'png');
    wasm.setCellPicturePropertiesByPath(0, target.para, target.cellPath, pic.controlIdx, inline);
  } else {
    const pic = wasm.insertPicture(0, 0, at, '', png, 1134, 567, 1, 1, 'png');
    wasm.setPictureProperties(0, pic.paraIdx, pic.controlIdx, inline);
  }
  await window.__canvasView.loadDocument();
  window.__wordMoveTarget = target;
}, { line, inCell });

const placeCaret = (page, charOffset) => page.evaluate(offset => {
  const input = window.__inputHandler;
  const target = window.__wordMoveTarget;
  input.cursor.moveTo({
    sectionIndex: 0, paragraphIndex: 0, charOffset: offset,
    ...(target && { parentParaIndex: target.para, ...target.cellPath[0], cellPath: target.cellPath }),
  });
  input.updateCaret();
  input.focus();
}, charOffset);

const pressWordKey = async (page, modifier, key) => {
  await page.keyboard.down(modifier);
  try {
    await page.keyboard.press(key);
  } finally {
    await page.keyboard.up(modifier);
  }
};

const caret = page => page.evaluate(() => window.__inputHandler.cursor.getPosition().charOffset);

const read = page => page.evaluate(() => {
  const wasm = window.__wasm;
  const target = window.__wordMoveTarget;
  return target
    ? wasm.getTextInCellByPath(0, target.para, target.json, 0, wasm.getCellParagraphLengthByPath(0, target.para, target.json))
    : wasm.getTextRange(0, 0, 0, wasm.getParagraphLength(0, 0));
});

runTest('글자처럼 취급한 그림이 있는 문단의 단어 이동과 단어 지우기', async ({ page }) => {
  for (const platform of ['other', 'mac']) {
    await page.evaluate(kind => { window.__rhwpTestPlatformKind = kind; }, platform);
    const modifier = platform === 'mac' ? 'Alt' : 'Control';
    for (const inCell of [false, true]) {
      const place = platform + (inCell ? ' 칸' : ' 본문');
      // macOS 표 칸의 Option+Delete는 행 삭제이므로 단어 삭제에는 Ctrl을 쓴다.
      const deleteModifier = inCell ? 'Control' : modifier;

      await createNewDocument(page);
      await prepare(page, '가나P다라 마바', inCell);
      await placeCaret(page, 0);
      for (const expected of [6, 8]) {
        await pressWordKey(page, modifier, 'ArrowRight');
        assert.equal(await caret(page), expected, `${place} ${modifier}+→`);
      }
      for (const expected of [6, 0]) {
        await pressWordKey(page, modifier, 'ArrowLeft');
        assert.equal(await caret(page), expected, `${place} ${modifier}+←`);
      }
      await placeCaret(page, 8);
      await pressWordKey(page, modifier, 'Backspace');
      assert.equal(await read(page), '가나다라 ', `${place} ${modifier}+Backspace 는 끝 단어만 지운다`);

      await createNewDocument(page);
      await prepare(page, 'P가나 다라', inCell);
      await placeCaret(page, 1);
      await pressWordKey(page, deleteModifier, 'Delete');
      assert.equal(await read(page), '다라', `${place} ${deleteModifier}+Delete 는 다음 단어 앞까지 지운다`);
    }
  }
});
