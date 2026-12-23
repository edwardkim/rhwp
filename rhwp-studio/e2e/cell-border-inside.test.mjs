/**
 * 셀 테두리/배경 창의 [안쪽]은 고른 칸 사이의 선만, [바깥쪽]은 고른 범위의 둘레만 바꾸는지 검사한다.
 * 본문 표와 표 안의 표를 같은 순서로 검사하고, 되돌리면 처음 선으로 돌아오는지 본다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

const DASH = 2;
const DOT = 3;

/** 3×3 표의 첫 칸에 커서를 둔다. nested면 1×1 표 안에 만든 3×3 표를 쓴다. */
const makeTable = (page, nested) => page.evaluate(async inTable => {
  const wasm = window.__wasm;
  let { paraIdx, controlIdx } = wasm.createTable(0, 0, 0, inTable ? 1 : 3, inTable ? 1 : 3);
  let path = [{ controlIndex: controlIdx, cellIndex: 0, cellParaIndex: 0 }];
  if (inTable) {
    const made = JSON.parse(wasm.doc.createTableInCellByPath(0, paraIdx, JSON.stringify(path), 0,
      JSON.stringify({ rowCount: 3, colCount: 3 })));
    path = made.cellPath.map(step => ({ ...step }));
    path[path.length - 1].cellIndex = 0;
  }
  await window.__canvasView.loadDocument();
  const input = window.__inputHandler;
  input.cursor.moveToCellByIndex(0, paraIdx, controlIdx, path, 0, 'end');
  input.updateCaret();
  input.focus();
  return { paraIdx, controlIdx, path };
}, nested);

/** 칸마다 [왼쪽, 오른쪽, 위, 아래] 선 종류 */
const borderTypes = (page, table) => page.evaluate(({ paraIdx, controlIdx, path }) =>
  Array.from({ length: 9 }, (_, cell) => {
    const props = path.length > 1
      ? window.__wasm.getCellOwnPropertiesByPath(0, paraIdx, path, cell)
      : window.__wasm.getCellOwnProperties(0, paraIdx, controlIdx, cell);
    return ['borderLeft', 'borderRight', 'borderTop', 'borderBottom'].map(side => props[side].type);
  }), table);

/** 3×3 표에서 rows×cols 범위를 골랐을 때 기대하는 칸별 선 종류. 범위 밖 이웃 칸은 보지 않는다. */
const expected = (rows, cols, outer, inner) => Array.from({ length: rows * cols }, (_, i) => {
  const [row, col] = [Math.floor(i / cols), i % cols];
  return [col === 0, col === cols - 1, row === 0, row === rows - 1].map(edge => edge ? outer : inner);
});
const block = (types, rows, cols) => types.filter((_, i) => Math.floor(i / 3) < rows && i % 3 < cols);

async function openDialog(page) {
  await page.click('.menu-item[data-menu="table"] .menu-title');
  // 하위 메뉴 항목이라 마우스 이동 없이 누른다.
  await page.evaluate(() => document.querySelector('[data-cmd="table:border-each"]').click());
  await page.waitForSelector('.tcp-border-bg-dialog');
}

const preset = index => `.tcp-border-bg-dialog .dialog-tab-panel.active .dialog-btn-group button:nth-child(${index})`;
const OUTSIDE = preset(2);
const INSIDE = preset(3);

async function draw(page, lineType, button) {
  await openDialog(page);
  await page.click(`.tcp-border-bg-dialog .tcp-line-type-item:nth-child(${lineType + 1})`);
  await page.click(button);
  await page.click('.tcp-border-bg-dialog .dialog-btn-primary');
  await page.waitForSelector('.tcp-border-bg-dialog', { hidden: true });
}

async function selectBlock(page, right, down) {
  for (const key of ['F5', 'F5', ...Array(right).fill('ArrowRight'), ...Array(down).fill('ArrowDown')]) {
    await page.keyboard.press(key);
  }
}

runTest('셀 테두리 [안쪽]·[바깥쪽]은 서로 다른 선을 바꾼다', async ({ page }) => {
  for (const nested of [false, true]) {
    const name = nested ? '표 안의 표' : '본문 표';
    await createNewDocument(page);
    const table = await makeTable(page, nested);
    const before = await borderTypes(page, table);
    const solid = before[0][0];

    // 왼쪽 위 2×2 칸
    await selectBlock(page, 1, 1);
    await draw(page, DASH, INSIDE);
    const inside = await borderTypes(page, table);
    assert.deepEqual(block(inside, 2, 2), expected(2, 2, solid, DASH), `${name}: 안쪽 선만 바뀐다`);
    assert.deepEqual([inside[2], inside[8]], [before[2], before[8]], `${name}: 고르지 않은 칸은 그대로다`);

    await draw(page, DOT, OUTSIDE);
    assert.deepEqual(block(await borderTypes(page, table), 2, 2), expected(2, 2, DOT, DASH), `${name}: 바깥 선만 바뀐다`);

    await page.evaluate(() => { for (let i = 0; i < 2; i++) window.__inputHandler.performUndo(); });
    assert.deepEqual(await borderTypes(page, table), before, `${name}: 되돌리기`);
  }

  // 칸 하나에는 안쪽 선이 없다. 적용 범위를 모든 셀로 바꾸면 표 안쪽 선을 바꾼다.
  await createNewDocument(page);
  const table = await makeTable(page, false);
  await openDialog(page);
  const insideDisabled = () => page.$eval(INSIDE, button => button.disabled);
  assert.equal(await insideDisabled(), true);
  await page.click('.tcp-border-bg-dialog input[name="borderScope"][value="all"]');
  assert.equal(await insideDisabled(), false);
  await page.click(`.tcp-border-bg-dialog .tcp-line-type-item:nth-child(${DASH + 1})`);
  await page.click(INSIDE);
  await page.click('.tcp-border-bg-dialog .dialog-btn-primary');
  await page.waitForSelector('.tcp-border-bg-dialog', { hidden: true });
  assert.deepEqual(await borderTypes(page, table), expected(3, 3, 1, DASH));

  // 방향 단추는 고른 모든 칸의 해당 변만 변경해야 한다.
  await createNewDocument(page);
  const directionalTable = await makeTable(page, false);
  const originalBorders = await borderTypes(page, directionalTable);
  await selectBlock(page, 1, 1);
  await page.evaluate(() => {
    const wasm = window.__wasm;
    const original = wasm.setCellProperties;
    window.__directionalPatches = [];
    wasm.setCellProperties = function (...args) {
      window.__directionalPatches.push([args[3], args[4].borderPaintSides]);
      return original.apply(this, args);
    };
  });
  await draw(page, DOT, '.tcp-border-bg-dialog .tcp-dir-left');
  const patches = await page.evaluate(() => window.__directionalPatches);
  assert.deepEqual(patches.sort((a, b) => a[0] - b[0]),
    [0, 1, 3, 4].map(index => [index, [true, false, false, false]]),
    '왼쪽 단추는 각 칸의 왼쪽 변만 명시적으로 변경한다');
  // 코어는 공유 변의 반대편도 동기화하므로 왼쪽 열의 오른쪽 선도 바뀐다.
  const expectedBorders = originalBorders.map((borders, index) => {
    if (Math.floor(index / 3) >= 2 || index % 3 >= 2) return borders;
    return [DOT, index % 3 === 0 ? DOT : borders[1], ...borders.slice(2)];
  });
  assert.deepEqual(await borderTypes(page, directionalTable), expectedBorders, '공유 변의 동기화는 유지한다');
});
