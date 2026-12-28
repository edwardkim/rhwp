/**
 * 주석 갱신: 2026-12-27 KST. 새 파일이라 직전 변경이 없다.
 * 표 안쪽 가로선을 실제 마우스로 끌 때 줄어드는 줄이 내용 높이에서 멈추고, 표 높이가 그대로인지 검사한다.
 * 기대값은 한/글 2022 에서 같은 모양의 4줄 표를 마우스로 끌고 저장한 문서에서 읽었다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument, screenshot } from './helpers.mjs';

/** 줄 높이가 2000·5000·2882·2000 인 4×2 표. 셋째 줄은 10pt 글 두 줄(1600 + 1000)과 위아래 여백(282)으로 가득하다. */
const prepare = (page, nested) => page.evaluate(nested => {
  const wasm = window.__wasm;
  const size = { rowCount: 4, colCount: 2, rowHeights: [2000, 5000, 2882, 2000] };
  const outer = nested
    ? wasm.createTable(0, 0, 0, 1, 1)
    : wasm.createTableEx({ sectionIdx: 0, paraIdx: 0, charOffset: 0, ...size });
  let path = [{ controlIndex: outer.controlIdx, cellIndex: 0, cellParaIndex: 0 }];
  if (nested) path = wasm.createTableInCellByPath(0, outer.paraIdx, path, 0, size).cellPath;
  const cell = (cellIndex, cellParaIndex = 0) => JSON.stringify([...path.slice(0, -1), { ...path.at(-1), cellIndex, cellParaIndex }]);
  wasm.insertTextInCellByPath(0, outer.paraIdx, cell(4), 0, '가나');
  wasm.splitParagraphInCellByPath(0, outer.paraIdx, cell(4), 1);
  window.__canvasView.loadDocument();
  window.__drag = { para: outer.paraIdx, path: JSON.stringify(path) };
}, nested);

const settle = page => page.evaluate(() => new Promise(resolve => setTimeout(resolve, 250)));

/** 첫 칸 열의 줄 높이(HWPUNIT, 화면에 그려진 값). */
const rows = page => page.evaluate(() => {
  const { para, path } = window.__drag;
  return window.__wasm.getTableCellBboxesByPath(0, para, path)
    .filter(box => box.col === 0).sort((a, b) => a.row - b.row).map(box => Math.round(box.h * 75));
});

const near = (actual, expected, message) => assert.ok(
  actual.length === expected.length && actual.every((value, i) => Math.abs(value - expected[i]) <= 40),
  `${message}: ${JSON.stringify(actual)} — 기대 ${JSON.stringify(expected)}`,
);

/** `row` 줄 아래 가로선을 `dy`(문서 px)만큼 끈다. */
const drag = async (page, row, dy) => {
  const point = await page.evaluate(row => {
    const { para, path } = window.__drag;
    const box = window.__wasm.getTableCellBboxesByPath(0, para, path).find(b => b.row === row && b.col === 0);
    const canvas = document.querySelector('#scroll-content canvas').getBoundingClientRect();
    const scale = canvas.width / window.__wasm.getPageInfo(0).width;
    return { x: canvas.left + (box.x + box.w / 2) * scale, y: canvas.top + (box.y + box.h) * scale, scale };
  }, row);
  await page.mouse.move(point.x, point.y - 6);
  await page.mouse.move(point.x, point.y, { steps: 3 });
  await settle(page);
  await page.mouse.down();
  assert.equal(await page.evaluate(() => window.__inputHandler.isResizeDragging), true, '가로선을 잡는다');
  await page.mouse.move(point.x, point.y + dy * point.scale, { steps: 8 });
  await page.mouse.up();
  await settle(page);
};

const undo = async page => {
  await page.keyboard.down('Control');
  await page.keyboard.press('KeyZ');
  await page.keyboard.up('Control');
  await settle(page);
};

runTest('표 안쪽 가로선 끌기는 줄의 내용 높이에서 멈춘다', async ({ page }) => {
  for (const nested of [false, true]) {
    const label = nested ? '표 안의 표' : '본문 표';
    await createNewDocument(page);
    await prepare(page, nested);
    await settle(page);
    const start = await rows(page);
    near(start, [2000, 5000, start[2], 2000], `${label} 준비`);
    const total = start.reduce((sum, height) => sum + height, 0);
    const full = start[2];

    // 가득한 셋째 줄은 어느 쪽 선을 끌어도 줄지 않는다.
    await drag(page, 2, -20);
    near(await rows(page), start, `${label}: 가득한 줄의 아래 선을 위로`);
    await drag(page, 1, 20);
    near(await rows(page), start, `${label}: 가득한 줄의 위 선을 아래로`);

    // 여유가 있는 둘째 줄은 끈 만큼 줄고 셋째 줄이 그만큼 는다.
    await drag(page, 1, -20);
    near(await rows(page), [2000, 3500, full + 1500, 2000], `${label}: 여유 있는 줄의 아래 선을 위로`);
    await undo(page);
    near(await rows(page), start, `${label}: 되돌리기`);

    // 많이 끌면 한 줄 높이에서 멈춘다. 표 높이는 그대로다.
    await drag(page, 1, -100);
    const floor = await rows(page);
    assert.ok(floor[1] >= 1200 && floor[1] <= 1400, `${label}: 빈 줄의 바닥 ${JSON.stringify(floor)}`);
    near([floor.reduce((sum, height) => sum + height, 0)], [total], `${label}: 표 높이`);
    if (nested) await screenshot(page, 'row-line-drag-content-floor');
  }
});
