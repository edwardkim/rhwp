/**
 * 주석 갱신: 2026-12-31T19:05:50+09:00 · 직전 변경 a0d7398aa4 2026-12-31T16:19:39+09:00.
 * 관계형 검사. 첫 문단에 표나 그림이 든 여러 문단을 골라 복사해 본문에 붙이면 문단이 모두 들어가는지 검사한다.
 * 화면 좌표·픽셀은 고정하지 않는다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

const settle = page => page.evaluate(() => new Promise(resolve => setTimeout(resolve, 250)));

/** `머리글 / 앞글자 / 둘째 문단 / 셋째 문단 / 받는 곳` 을 만들고 `앞` 뒤에 개체를 둔다. */
const prepare = (page, object) => page.evaluate(async object => {
  const wasm = window.__wasm;
  const png = Uint8Array.from(atob(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC',
  ), c => c.charCodeAt(0));
  const texts = ['머리글', '앞글자', '둘째 문단', '셋째 문단', '받는 곳'];
  texts.forEach((text, index) => {
    if (index) wasm.splitParagraph(0, index - 1, texts[index - 1].length);
    wasm.insertText(0, index, 0, text);
  });
  if (object === '끝 표' || object === '양쪽 표') {
    wasm.doc.createTableEx(JSON.stringify({
      sectionIdx: 0, paraIdx: 3, charOffset: 1, rowCount: 1, colCount: 1,
      treatAsChar: true, colWidths: [6000], rowHeights: [2000],
    }));
  }
  if (object === '표' || object === '양쪽 표') {
    wasm.doc.createTableEx(JSON.stringify({
      sectionIdx: 0, paraIdx: 1, charOffset: 1, rowCount: 1, colCount: 1,
      treatAsChar: true, colWidths: [6000], rowHeights: [2000],
    }));
  } else if (object === '그림') {
    const picture = wasm.insertPicture(0, 1, 1, '', png, 4000, 3000, 1, 1, 'png');
    wasm.setPictureProperties(0, picture.paraIdx, picture.controlIdx, { treatAsChar: true });
  }
  await window.__canvasView.loadDocument();
}, object);

const state = page => page.evaluate(() => {
  const wasm = window.__wasm;
  const { paragraphIndex, charOffset } = window.__inputHandler.cursor.getPosition();
  return {
    texts: Array.from({ length: wasm.getParagraphCount(0) }, (_, index) =>
      wasm.getTextRange(0, index, 0, wasm.getParagraphLength(0, index))),
    objects: wasm.getPageControlLayout(0).controls
      .filter(control => control.type === 'image' || control.type === 'table').length,
    caret: [paragraphIndex, charOffset],
  };
});

/** `앞글자` 처음부터 `셋째 문단` 끝까지 골라 복사하고, 문서 끝에 붙인다. */
const copyAndPaste = async (page, endsWithTable) => {
  await page.evaluate(() => {
    window.__inputHandler.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 1, charOffset: 0 });
    window.__inputHandler.focus?.();
  });
  await page.keyboard.down('Shift');
  await page.keyboard.press('ArrowDown');
  if (endsWithTable) {
    // 아래로 바로 이동하면 마지막 문단의 표 안으로 진입한다.
    await page.keyboard.press('End');
    await page.keyboard.press('ArrowRight');
  } else {
    await page.keyboard.press('ArrowDown');
  }
  await page.keyboard.press('End');
  await page.keyboard.up('Shift');
  const range = await page.evaluate(() => {
    const selection = window.__inputHandler.cursor.getSelectionOrdered();
    if (!selection) return null;
    return [selection.start, selection.end].map(pos =>
      [pos.sectionIndex, pos.paragraphIndex, pos.charOffset, pos.parentParaIndex ?? null]);
  });
  assert.deepEqual(range, [[0, 1, 0, null], [0, 3, endsWithTable ? 6 : 5, null]], '본문 세 문단 선택');
  await page.evaluate(() => {
    window.__copied = new DataTransfer();
    document.activeElement.dispatchEvent(new ClipboardEvent('copy', {
      clipboardData: window.__copied, bubbles: true, cancelable: true,
    }));
  });
  await page.keyboard.down('Control');
  await page.keyboard.press('End');
  await page.keyboard.up('Control');
  await settle(page);
  await page.evaluate(() => {
    document.activeElement.dispatchEvent(new ClipboardEvent('paste', {
      clipboardData: window.__copied, bubbles: true, cancelable: true,
    }));
  });
  await settle(page);
};

const history = async (page, key) => {
  await page.keyboard.down('Control');
  await page.keyboard.press(key);
  await page.keyboard.up('Control');
  await settle(page);
};

runTest('첫 문단에 개체가 있어도 복사한 문단을 모두 붙인다', async ({ page }) => {
  for (const object of ['없음', '표', '그림', '끝 표', '양쪽 표']) {
    await createNewDocument(page);
    await prepare(page, object);
    const before = await state(page);
    const count = object === '없음' ? 0 : object === '양쪽 표' ? 2 : 1;
    assert.equal(before.objects, count, `${object}: 준비한 개체`);

    const endsWithTable = object === '끝 표' || object === '양쪽 표';
    await copyAndPaste(page, endsWithTable);
    const pasted = {
      texts: ['머리글', '앞글자', '둘째 문단', '셋째 문단', '받는 곳앞글자', '둘째 문단', '셋째 문단'],
      objects: count * 2,
      caret: [6, endsWithTable ? 6 : 5],
    };
    assert.deepEqual(await state(page), pasted, `${object}: 붙인 뒤`);
    await history(page, 'KeyZ');
    const undone = await state(page);
    assert.deepEqual([undone.texts, undone.objects], [before.texts, count], `${object}: 되돌린 뒤`);
    await history(page, 'KeyY');
    assert.deepEqual(await state(page), pasted, `${object}: 다시 실행한 뒤`);
    await page.keyboard.type('x');
    await settle(page);
    assert.equal((await state(page)).texts[6], '셋째 문단x', `${object}: 이어 친 글`);
  }
});
