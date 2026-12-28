/**
 * 주석 갱신: 2026-12-27 KST. 새 파일이라 직전 변경이 없다.
 * 떠 있는 표를 실제 마우스로 끌어 다른 쪽에 놓으면 그 쪽의 문단으로 옮겨 붙는지 검사한다.
 * 붙을 문단은 한/글 2022 에서 같은 동작을 하고 저장한 문서의 규칙을 쓴다: 표가 없을 때의 배치에서
 * 윗선이 놓은 높이보다 위에 있는 마지막 문단.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument, screenshot } from './helpers.mjs';

const settle = (page, ms = 300) => page.evaluate(ms => new Promise(resolve => setTimeout(resolve, ms)), ms);

/**
 * 문단 60개짜리 문서의 `at` 문단에 2×2 표를 띄우고, 표가 자리를 차지하지 않을 때(글 앞으로) 문단마다
 * 놓이는 쪽과 높이를 돌려준다.
 */
const prepare = async (page, at, wrap) => {
  await createNewDocument(page);
  const lines = await page.evaluate((at, wrap) => {
    const wasm = window.__wasm;
    for (let i = 0; i < 60; i += 1) {
      wasm.insertText(0, i, 0, `문단${String(i + 1).padStart(2, '0')}`);
      if (i < 59) wasm.splitParagraph(0, i, 4);
    }
    const { paraIdx, controlIdx } = wasm.createTableEx({ sectionIdx: 0, paraIdx: at, charOffset: 0, rowCount: 2, colCount: 2,
      treatAsChar: false, colWidths: [7000, 7000], rowHeights: [2500, 2500] });
    wasm.setTableProperties(0, paraIdx, controlIdx, { textWrap: 'InFrontOfText' });
    const lines = Array.from({ length: wasm.getParagraphCount(0) }, (_, i) => ({ i, name: wasm.getTextRange(0, i, 0, wasm.getParagraphLength(0, i)) }))
      .filter(line => line.name !== '')
      .map(({ i, name }) => ({ name, ...wasm.getCursorRect(0, i, 0) }));
    wasm.setTableProperties(0, paraIdx, controlIdx, { textWrap: wrap });
    window.__canvasView.loadDocument();
    return lines;
  }, at, wrap);
  await settle(page, 600);
  return lines;
};

/** 문서 안 표마다 그려진 쪽·자리와 붙은 문단의 글. */
const tables = page => page.evaluate(() => {
  const wasm = window.__wasm;
  const found = [];
  for (let pageIndex = 0; pageIndex < wasm.pageCount; pageIndex += 1) {
    for (const c of wasm.getPageControlLayout(pageIndex).controls) {
      if (c.type !== 'table') continue;
      found.push({ pageIndex, x: c.x, y: c.y, w: c.w, h: c.h,
        host: wasm.getTextRange(0, c.paraIdx, 0, wasm.getParagraphLength(0, c.paraIdx)) });
    }
  }
  return found;
});

const screenPoint = (page, pageIndex, x, y) => page.evaluate((pageIndex, x, y) => {
  const tops = [];
  for (const canvas of document.querySelectorAll('#scroll-content canvas')) {
    const box = canvas.getBoundingClientRect();
    if (box.width > 300 && !tops.some(other => Math.abs(other.top - box.top) < 50)) tops.push(box);
  }
  tops.sort((a, b) => a.top - b.top);
  const box = tops[pageIndex];
  const scale = box.width / window.__wasm.getPageInfo(pageIndex).width;
  return { x: box.left + x * scale, y: box.top + y * scale };
}, pageIndex, x, y);

/** 표를 골라 왼쪽 위가 `to` 에 오도록 끈다. */
const dragTable = async (page, table, to) => {
  const border = await screenPoint(page, table.pageIndex, table.x + table.w, table.y + table.h / 4);
  // 오른쪽 바깥 테두리에 올렸다가 누르면 표가 골라진다.
  await page.mouse.move(border.x, border.y);
  await settle(page);
  await page.mouse.click(border.x, border.y);
  await settle(page);
  assert.equal(await page.evaluate(() => window.__inputHandler.isInTableObjectSelection()), true, '표가 골라졌다');
  const grab = { x: 25, y: table.h / 4 };
  const from = await screenPoint(page, table.pageIndex, table.x + grab.x, table.y + grab.y);
  const end = await screenPoint(page, to.pageIndex, to.x + grab.x, to.y + grab.y);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: 20 });
  await page.mouse.up();
  await settle(page, 600);
};

runTest('떠 있는 표를 다른 쪽으로 끌기', async ({ page }) => {
  // 두 쪽이 한 화면에 들어와야 실제 마우스로 쪽을 넘겨 끌 수 있다.
  await page.setViewport({ width: 1280, height: 2500 });
  for (const [label, at, wrap, to] of [
    ['앞쪽 → 뒤쪽', 1, 'TopAndBottom', { pageIndex: 1, x: 200, y: 400 }],
    ['뒤쪽 → 앞쪽', 45, 'TopAndBottom', { pageIndex: 0, x: 220, y: 500 }],
    ['글 앞으로, 앞쪽 → 뒤쪽', 2, 'InFrontOfText', { pageIndex: 1, x: 300, y: 400 }],
  ]) {
    const lines = await prepare(page, at, wrap);
    const [before, ...rest] = await tables(page);
    assert.equal(rest.length, 0, `${label}: 전제 — 표 하나`);
    assert.notEqual(before.pageIndex, to.pageIndex, `${label}: 전제 — 표는 다른 쪽에 있다`);
    const host = lines.filter(line => line.pageIndex === to.pageIndex && line.y <= to.y).at(-1).name;

    await dragTable(page, before, to);
    const after = await tables(page);
    await screenshot(page, `floating-table-page-drag-${at}`);
    assert.equal(after.length, 1, `${label}: 표는 하나뿐이다`);
    assert.equal(after[0].pageIndex, to.pageIndex, `${label}: 놓은 쪽`);
    assert.equal(after[0].host, host, `${label}: 붙은 문단`);
    assert.ok(Math.abs(after[0].x - to.x) < 2 && Math.abs(after[0].y - to.y) < 2,
      `${label}: 놓은 자리 ${JSON.stringify(after[0])}`);

    await page.keyboard.down('Control');
    await page.keyboard.press('z');
    await page.keyboard.up('Control');
    await settle(page, 600);
    assert.deepEqual(await tables(page), [before], `${label}: 되돌리기 한 번에 처음 자리`);
  }
});
