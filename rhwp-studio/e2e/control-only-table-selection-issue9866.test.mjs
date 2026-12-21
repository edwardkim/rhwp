import { runTest, loadHwpFile, assert } from './helpers.mjs';

await runTest('#9866 글자 없는 문단의 여러 표 선택', async ({ page }) => {
  await loadHwpFile(page, 'issue2020/passport_application_lawgo.hwp');
  const result = await page.evaluate(() => {
    const wasm = window.__wasm;
    const handler = window.__inputHandler;
    const tableIndices = wasm.getControls()
      .filter(control => control.ctrlId === 'tbl' && control.list === 0 && control.para === 0)
      .map(control => control.controlIndex);
    const raw = wasm.getControlTextPositions(0, 0);
    const logical = wasm.getControlLogicalPositions(0, 0);
    const pos = charOffset => ({ sectionIndex: 0, paragraphIndex: 0, charOffset });
    const actual = [0, 1].map(i => handler.bodyTableRectsInRange(pos(i), pos(i + 1)));
    const expected = tableIndices.map(ci => {
      const pages = new Map();
      for (const box of wasm.getTableCellBboxes(0, 0, ci)) {
        const old = pages.get(box.pageIndex) ?? { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
        old.x0 = Math.min(old.x0, box.x);
        old.y0 = Math.min(old.y0, box.y);
        old.x1 = Math.max(old.x1, box.x + box.w);
        old.y1 = Math.max(old.y1, box.y + box.h);
        pages.set(box.pageIndex, old);
      }
      return [...pages].map(([pageIndex, box]) => ({ pageIndex, x: box.x0, y: box.y0, width: box.x1 - box.x0, height: box.y1 - box.y0 }));
    });
    return { tableIndices, textOffsets: tableIndices.map(i => raw[i]), logicalOffsets: tableIndices.map(i => logical[i]), actual, expected };
  });
  assert(result.tableIndices.length === 2, '빈 문단의 표 2개');
  assert(JSON.stringify(result.textOffsets) === '[0,0]', '두 표의 원문자 오프셋 0');
  assert(JSON.stringify(result.logicalOffsets) === '[0,1]', '두 표의 논리 오프셋 0, 1');
  assert(result.actual.every((rects, i) => rects.length > 0 && JSON.stringify(rects) === JSON.stringify(result.expected[i])), JSON.stringify(result));
  console.log(JSON.stringify(result));
});
