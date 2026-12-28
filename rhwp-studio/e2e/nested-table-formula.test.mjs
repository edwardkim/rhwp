/**
 * 주석 갱신: 2026-12-27 KST. 새 파일이라 직전 변경이 없다.
 * 본문 표와 표 안의 표에서 [계산식] 창과 블록 합계·평균·곱을 실제 입력으로 실행하고, 결과가 커서가 있는 표의 셀에만
 * 들어가는지, 되돌리기로 사라지는지 검사한다.
 * 계산식과 합계 기대값은 한/글 2022에서 저장한 문서에서 읽었다. 평균과 곱은 10과 20으로 계산했다.
 */
import assert from 'node:assert/strict';
import { runTest, createNewDocument, screenshot } from './helpers.mjs';

/** 3×3 표에 `3 4 _ / 10 20 _` 을 쓴다. 합친 표는 첫 줄 앞 두 칸을 합쳐 `3 _ / 10 20 _` 이다. */
const prepare = (page, nested, merged) => page.evaluate(({ nested, merged }) => {
  const wasm = window.__wasm;
  const outer = wasm.createTable(0, 0, 0, nested ? 2 : 3, 3);
  let path = [{ controlIndex: outer.controlIdx, cellIndex: 0, cellParaIndex: 0 }];
  const at = cellIndex => JSON.stringify([...path.slice(0, -1), { ...path.at(-1), cellIndex }]);
  if (nested) {
    ['1000', '', '2000', '3000', '4000', '5000'].forEach((text, cell) => {
      if (text) wasm.insertTextInCellByPath(0, outer.paraIdx, at(cell), 0, text);
    });
    path[0].cellIndex = 1;
    path = wasm.createTableInCellByPath(0, outer.paraIdx, path, 0, { rowCount: 3, colCount: 3 }).cellPath;
  }
  [[0, '3'], ...(merged ? [] : [[1, '4']]), [3, '10'], [4, '20']].forEach(([cell, text]) => {
    wasm.insertTextInCellByPath(0, outer.paraIdx, at(cell), 0, text);
  });
  if (merged) wasm.mergeTableCellsByPath(0, outer.paraIdx, path, 0, 0, 0, 1);
  window.__canvasView.loadDocument();
  window.__formula = { para: outer.paraIdx, control: outer.controlIdx, path };
}, { nested, merged });

/** 표의 셀 글을 `좌표: 글` 로 준다. `depth` 0 은 본문 표, 1 은 안쪽 표. */
const texts = (page, depth) => page.evaluate(depth => {
  const wasm = window.__wasm;
  const { para, path } = window.__formula;
  const base = path.slice(0, depth + 1);
  const at = cellIndex => JSON.stringify([...base.slice(0, -1), { ...base.at(-1), cellIndex, cellParaIndex: 0 }]);
  const { cellCount } = wasm.getTableDimensionsByPath(0, para, at(0));
  return Object.fromEntries(Array.from({ length: cellCount }, (_, cell) => {
    const { row, col } = wasm.getCellInfoByPath(0, para, at(cell));
    const length = wasm.getCellParagraphLengthByPath(0, para, at(cell));
    return [`${'ABC'[col]}${row + 1}`, length ? wasm.getTextInCellByPath(0, para, at(cell), 0, length) : ''];
  }).filter(([, text]) => text));
}, depth);

const settle = page => page.evaluate(() => new Promise(resolve => setTimeout(resolve, 250)));

const moveTo = async (page, name) => {
  await page.evaluate(name => {
    const wasm = window.__wasm;
    const { para, control, path } = window.__formula;
    const at = cellIndex => [...path.slice(0, -1), { ...path.at(-1), cellIndex, cellParaIndex: 0 }];
    const { cellCount } = wasm.getTableDimensionsByPath(0, para, JSON.stringify(path));
    const cell = Array.from({ length: cellCount }, (_, i) => i).find(i => {
      const { row, col } = wasm.getCellInfoByPath(0, para, JSON.stringify(at(i)));
      return `${'ABC'[col]}${row + 1}` === name;
    });
    const input = window.__inputHandler;
    input.cursor.moveToCellByIndex(0, para, control, at(cell), cell, 'start');
    input.updateCaret();
    input.focus();
  }, name);
  await settle(page);
};

const chord = async (page, keys) => {
  for (const key of keys.slice(0, -1)) await page.keyboard.down(key);
  await page.keyboard.press(keys.at(-1));
  for (const key of keys.slice(0, -1).reverse()) await page.keyboard.up(key);
  await settle(page);
};

const formula = async (page, text) => {
  await page.evaluate(() => window.__inputHandler.dispatcher.dispatch('table:formula'));
  await page.waitForSelector('.formula-input', { visible: true, timeout: 3000 });
  await page.evaluate(() => {
    const input = document.querySelector('.formula-input');
    input.focus();
    input.select();
  });
  await page.keyboard.type(text);
  await page.click('.dialog-btn-primary');
  await settle(page);
  assert.equal(await page.$('.formula-input'), null, `${text}: 계산한 뒤 창이 닫힌다`);
};

runTest('표 안의 표에서도 계산식과 블록 합계·평균·곱이 그 표를 계산한다', async ({ page }) => {
  for (const nested of [false, true]) {
    for (const merged of [false, true]) {
      const label = `${nested ? '표 안의 표' : '본문 표'}${merged ? '(합친 칸)' : ''}`;
      await createNewDocument(page);
      await prepare(page, nested, merged);
      const depth = nested ? 1 : 0;
      const start = merged ? { A1: '3', A2: '10', B2: '20' } : { A1: '3', B1: '4', A2: '10', B2: '20' };
      const outer = nested ? await texts(page, 0) : null;
      const check = async (expected, message) => {
        assert.deepEqual(await texts(page, depth), expected, `${label}: ${message}`);
        if (nested) {
          assert.deepEqual(await texts(page, 0), outer, `${label}: ${message} — 바깥 표는 그대로다`);
        }
      };
      await check(start, '준비');

      const sum = merged ? '3' : '7';
      for (const [cell, text, result] of [
        ['C1', '=SUM(A1:B1)', sum], ['C1', '=SUM(left)', sum], ['A3', '=SUM(above)', '13'],
      ]) {
        await moveTo(page, cell);
        await formula(page, text);
        await check({ ...start, [cell]: result }, `${cell} ${text}`);
        await chord(page, ['Control', 'KeyZ']);
        await check(start, `${cell} ${text} 되돌리기`);
      }

      // A2:C2를 선택한 상태로 계산해야 C2에만 결과가 들어간다.
      for (const [key, label, result] of [
        ['KeyS', '블록 합계', '30'], ['KeyA', '블록 평균', '15'], ['KeyP', '블록 곱', '200'],
      ]) {
        await moveTo(page, 'A2');
        await page.keyboard.press('F5');
        await page.keyboard.press('F5');
        await page.keyboard.press('ArrowRight');
        await page.keyboard.press('ArrowRight');
        await settle(page);
        await chord(page, ['Control', 'Shift', key]);
        await check({ ...start, C2: result }, `A2:C2 ${label}`);
        if (nested && key === 'KeyS') await screenshot(page, `nested-table-formula${merged ? '-merged' : ''}`);
        await page.keyboard.press('Escape');
        await chord(page, ['Control', 'KeyZ']);
        await check(start, `${label} 되돌리기`);
      }

      if (merged) continue;
      // A2에서 선택을 시작해도 결과 칸 C2가 보호되어 있으면 값을 쓰지 않는다.
      await page.evaluate(async () => {
        const { para, path } = window.__formula;
        const wasm = window.__wasm;
        wasm.setCellPropertiesByPath(0, para, path, 5, { cellProtect: true });
        await window.__canvasView.loadDocument();
      });
      await moveTo(page, 'A2');
      for (const action of ['F5', 'F5', 'ArrowRight', 'ArrowRight']) await page.keyboard.press(action);
      await settle(page);
      const state = await page.evaluate(() => {
        const { para, path } = window.__formula;
        return {
          range: window.__inputHandler.cursor.getSelectedCellRange(),
          protected: window.__wasm.getCellPropertiesByPath(0, para, JSON.stringify(path), 5).cellProtect,
        };
      });
      assert.deepEqual(state.range, { startRow: 1, endRow: 1, startCol: 0, endCol: 2 });
      assert.ok(state.protected);
      for (const key of ['KeyS', 'KeyA', 'KeyP']) {
        await chord(page, ['Control', 'Shift', key]);
        await check(start, `보호된 C2에 ${key} 결과를 쓰지 않는다`);
      }
      await page.keyboard.press('Escape');
    }
  }
});
