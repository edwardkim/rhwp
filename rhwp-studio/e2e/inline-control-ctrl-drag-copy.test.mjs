/**
 * 주석 갱신: 2026-12-27 KST. 새 파일이라 직전 변경이 없다.
 * 글자처럼 취급하는 표·그림을 Ctrl 을 누른 채 실제 마우스로 끌면 원본을 두고 복사하는지 검사한다.
 * 기대값은 한/글 2022 에서 같은 동작을 하고 저장한 문서에서 읽었다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument, screenshot } from './helpers.mjs';

// macOS에서 Ctrl+클릭은 문맥 메뉴를 열어 다음 드래그를 가린다.
const copyKey = process.platform === 'darwin' ? 'Meta' : 'Control';
const settle = page => page.evaluate(() => new Promise(resolve => setTimeout(resolve, 250)));

/** 첫 문단 `앞□뒤`(□ = 글자처럼 취급 개체), 둘째 문단 `본문`. */
const prepare = async (page, kind, colWidths = [15000]) => {
  await createNewDocument(page);
  await page.evaluate((kind, colWidths) => {
    const wasm = window.__wasm;
    wasm.insertText(0, 0, 0, '앞뒤');
    wasm.splitParagraph(0, 0, 2);
    wasm.insertText(0, 1, 0, '본문');
    if (kind === 'table') {
      wasm.createTableEx({ sectionIdx: 0, paraIdx: 0, charOffset: 1, rowCount: 1, colCount: colWidths.length,
        treatAsChar: true, colWidths, rowHeights: [4000] });
    } else {
      const png = Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M/wHwAEBgIApD5fRAAAAABJRU5ErkJggg=='),
        c => c.charCodeAt(0));
      const { paraIdx, controlIdx } = wasm.insertPicture(0, 0, 1, '[]', png, 6000, 6000, 80, 80, 'png');
      wasm.setPictureProperties(0, paraIdx, controlIdx, { treatAsChar: true });
    }
    window.__canvasView.loadDocument();
  }, kind, colWidths);
  await settle(page);
};

/** 그려진 개체를 문단·칸 경로와 함께 읽는다. */
const objects = (page, type) => page.evaluate(type => window.__wasm.getPageControlLayout(0).controls
  .filter(item => item.type === type)
  .map(item => ({ x: item.x, y: item.y, w: item.w, h: item.h,
    para: item.parentParaIdx ?? item.paraIdx, inCell: (item.cellPath?.length ?? 0) > 0 })), type);

const screenPoint = (page, x, y) => page.evaluate((x, y) => {
  const canvas = document.querySelector('#scroll-content canvas').getBoundingClientRect();
  const scale = canvas.width / window.__wasm.getPageInfo(0).width;
  return { x: canvas.left + x * scale, y: canvas.top + y * scale };
}, x, y);

/** 개체를 한 번 눌러 고른 뒤 `to`(문서 px)로 끈다. */
const drag = async (page, grab, to, ctrl) => {
  const from = await screenPoint(page, grab.x, grab.y);
  const end = await screenPoint(page, to.x, to.y);
  await page.mouse.click(from.x, from.y);
  await settle(page);
  if (ctrl) await page.keyboard.down(copyKey);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: 8 });
  const cursor = await page.evaluate(() => document.querySelector('#scroll-container').style.cursor);
  await page.mouse.up();
  if (ctrl) await page.keyboard.up(copyKey);
  await settle(page);
  return cursor;
};

const undo = async page => {
  await page.keyboard.down('Control');
  await page.keyboard.press('KeyZ');
  await page.keyboard.up('Control');
  await settle(page);
};

/** `본|문` 캐럿 자리. */
const bodyCaret = page => page.evaluate(() => {
  const rect = window.__wasm.getCursorRect(0, 1, 1);
  return { x: rect.x, y: rect.y + rect.height / 2 };
});
const texts = page => page.evaluate(() => [0, 1].map(i => window.__wasm.getTextRange(0, i, 0, 10)));

runTest('Ctrl 을 누른 채 끌면 글자처럼 취급 개체를 복사한다', async ({ page }) => {
  for (const [kind, type] of [['table', 'table'], ['picture', 'image']]) {
    const grabOf = box => kind === 'table'
      ? { x: box.x, y: box.y + box.h / 2 }
      : { x: box.x + box.w / 2, y: box.y + box.h / 2 };

    await prepare(page, kind);
    const [box, ...rest] = await objects(page, type);
    assert.equal(rest.length, 0, `${kind}: 준비한 개체 하나`);

    const cursor = await drag(page, grabOf(box), await bodyCaret(page), true);
    let after = await objects(page, type);
    assert.deepEqual(after.map(item => item.para).sort(), [0, 1], `${kind}: 원본과 사본`);
    assert.equal(cursor, 'copy', `${kind}: 복사하는 동안 마우스 모양`);
    const copied = after.find(item => item.para === 1);
    assert.ok(Math.abs(copied.w - box.w) < 1 && Math.abs(copied.h - box.h) < 1, `${kind}: 사본 크기`);
    assert.deepEqual(await texts(page), ['앞뒤', '본문'], `${kind}: 글자는 그대로`);
    if (kind === 'table') await screenshot(page, 'inline-control-ctrl-drag-copy');
    await undo(page);
    after = await objects(page, type);
    assert.deepEqual(after.map(item => item.para), [0], `${kind}: 한 번에 되돌리기`);

    // Ctrl 없이 끌면 지금처럼 옮긴다.
    await drag(page, grabOf((await objects(page, type))[0]), await bodyCaret(page), false);
    after = await objects(page, type);
    assert.deepEqual(after.map(item => item.para), [1], `${kind}: Ctrl 없이 끌면 옮기기`);
  }

  // 표는 자기 칸 안으로도 복사되고, 칸이 사본만큼 커진다. 옮기기는 아무 일도 하지 않는다.
  // 칸 하나에 표만 든 표는 테두리 표로 접혀 목록에 나오지 않으므로 두 칸짜리로 확인한다.
  await prepare(page, 'table', [15000, 9000]);
  const [box] = await objects(page, 'table');
  const inside = { x: box.x + box.w / 4, y: box.y + box.h / 2 };
  await drag(page, { x: box.x, y: inside.y }, inside, false);
  assert.equal((await objects(page, 'table')).length, 1, '자기 칸으로 옮기기는 막힌다');
  await drag(page, { x: box.x, y: inside.y }, inside, true);
  const nested = await objects(page, 'table');
  assert.deepEqual(nested.map(item => item.inCell).sort(), [false, true], '자기 칸 안의 사본');
  assert.ok(nested.find(item => !item.inCell).h > box.h, '바깥 칸이 커진다');
});
