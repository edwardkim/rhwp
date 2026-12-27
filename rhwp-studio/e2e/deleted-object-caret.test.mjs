/**
 * 주석 갱신: 2026-12-27 13:15 KST. 새 파일이라 직전 변경이 없다.
 * 글 가운데 놓인 그림을 마우스로 골라 지우거나 그 위에 글을 붙인 뒤 캐럿이 그림이 있던 자리에 남는지 실제 입력으로 검사한다.
 * 기대값은 한/글 2022 에서 잰 자리다(본문·표 칸 × 글자처럼 취급·떠 있음).
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

/** `앞 문단` 다음 문단이나 표 칸에 「가나[그림]다라」를 만들고 그림 가운데의 화면 좌표를 준다. */
const prepare = (page, place, treatAsChar) => page.evaluate(async ({ place, treatAsChar }) => {
  const wasm = window.__wasm;
  const png = Uint8Array.from(atob(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC',
  ), c => c.charCodeAt(0));
  wasm.insertText(0, 0, 0, '앞 문단');
  wasm.splitParagraph(0, 0, 4);
  let target = { para: 1, cellPath: null, json: null };
  if (place !== '본문') {
    const table = wasm.createTable(0, 1, 0, 2, 2);
    const cellPath = [{ controlIndex: table.controlIdx, cellIndex: 0, cellParaIndex: 0 }];
    if (place === '표 안의 표') {
      const inner = wasm.createTableInCellByPath(0, table.paraIdx, cellPath, 0, { rowCount: 1, colCount: 2 });
      cellPath.splice(0, 1, ...inner.cellPath);
    }
    target = { para: table.paraIdx, cellPath, json: JSON.stringify(cellPath) };
  }
  let picture;
  if (target.cellPath) {
    wasm.insertTextInCellByPath(0, target.para, target.json, 0, '가나다라');
    picture = wasm.insertPictureInCell(0, target.para, 2, target.json, png, 4000, 3000, 1, 1, 'png');
    wasm.setCellPicturePropertiesByPath(0, target.para, target.cellPath, picture.controlIdx, { treatAsChar });
  } else {
    wasm.insertText(0, target.para, 0, '가나다라');
    picture = wasm.insertPicture(0, target.para, 2, '', png, 4000, 3000, 1, 1, 'png');
    wasm.setPictureProperties(0, picture.paraIdx, picture.controlIdx, { treatAsChar });
  }
  await window.__canvasView.loadDocument();
  window.__caretTarget = target;
  const image = wasm.getPageControlLayout(0).controls.find(control => control.type === 'image');
  const pageCanvas = document.querySelector('#scroll-content canvas').getBoundingClientRect();
  const scale = pageCanvas.width / wasm.getPageInfo(0).width;
  return {
    x: pageCanvas.left + (image.x + image.w / 2) * scale,
    y: pageCanvas.top + (image.y + image.h / 2) * scale,
  };
}, { place, treatAsChar });

const state = page => page.evaluate(() => {
  const wasm = window.__wasm;
  const { para, cellPath, json } = window.__caretTarget;
  const pos = window.__inputHandler.cursor.getPosition();
  const length = cellPath
    ? wasm.getCellParagraphLengthByPath(0, para, json) : wasm.getParagraphLength(0, para);
  return {
    text: cellPath
      ? wasm.getTextInCellByPath(0, para, json, 0, length) : wasm.getTextRange(0, para, 0, length),
    offset: pos.charOffset,
    inPlace: cellPath
      ? pos.parentParaIndex === para && JSON.stringify(pos.cellPath) === json
      : pos.parentParaIndex === undefined && pos.paragraphIndex === para,
    pictures: wasm.getPageControlLayout(0).controls.filter(control => control.type === 'image').length,
    selected: window.__inputHandler.isInPictureObjectSelection(),
  };
});

const settle = page => page.evaluate(() => new Promise(resolve => setTimeout(resolve, 250)));

const select = async (page, point) => {
  await page.mouse.click(point.x, point.y);
  await settle(page);
  assert.equal((await state(page)).selected, true, '그림을 눌러 고른다');
};

const history = async (page, key) => {
  await page.keyboard.down('Control');
  await page.keyboard.press(key);
  await page.keyboard.up('Control');
  await settle(page);
};

runTest('고른 그림을 지운 뒤 캐럿이 그림이 있던 자리에 남는다', async ({ page }) => {
  for (const place of ['본문', '표 칸', '표 안의 표']) {
    for (const treatAsChar of [true, false]) {
      const name = `${place}·${treatAsChar ? '글자처럼 취급' : '떠 있음'}`;
      await createNewDocument(page);
      const point = await prepare(page, place, treatAsChar);

      await select(page, point);
      await page.keyboard.press('Delete');
      await settle(page);
      const stays = pictures => ({ text: '가나다라', offset: 2, inPlace: true, pictures, selected: false });
      assert.deepEqual(await state(page), stays(0), `${name}: 지운 뒤`);
      await history(page, 'KeyZ');
      assert.deepEqual(await state(page), stays(1), `${name}: 되돌린 뒤`);
      await history(page, 'KeyY');
      assert.deepEqual(await state(page), stays(0), `${name}: 다시 실행한 뒤`);
      await page.keyboard.type('x');
      await settle(page);
      assert.equal((await state(page)).text, '가나x다라', `${name}: 이어 친 글`);
      await history(page, 'KeyZ');
      await history(page, 'KeyZ');

      await select(page, point);
      await page.evaluate(() => {
        const data = new DataTransfer();
        data.setData('text/plain', '붙임');
        document.activeElement.dispatchEvent(new ClipboardEvent('paste', {
          clipboardData: data, bubbles: true, cancelable: true,
        }));
      });
      await settle(page);
      const pasted = await state(page);
      assert.equal(pasted.text, '가나붙임다라', `${name}: 고른 채 붙인 글`);
      assert.equal(pasted.inPlace, true, `${name}: 붙인 뒤 캐럿`);
    }
  }
});
