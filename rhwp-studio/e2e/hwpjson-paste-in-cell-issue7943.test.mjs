import assert from 'node:assert/strict';
import { runTest, createNewDocument } from './helpers.mjs';

// 한글이 클립보드 HTML 끝 주석에 싣는 문서 모델(`[data-hwpjson]`). 코어가 아는 개체만 들어 있어
// 문서 모델 경로를 그대로 탄다(#7506 시험의 조각과 같은 꼴).
const MODEL = JSON.stringify({
  ro: { hp: 'p0', p0: { id: 0, ru: [{ cp: '', ch: [{ t: '가나다라' }] }] } },
  cs: {},
});
const HTML = `<html><body><!--StartFragment--><p>가나다라</p><!--EndFragment-->`
  + `<!--[data-hwpjson]${MODEL}--></body></html>`;

runTest('Issue 7943: Hangul clipboard pasted in a table cell stays in that cell', async ({ page }) => {
  await createNewDocument(page);
  const target = await page.evaluate(async () => {
    const wasm = window.__wasm;
    const result = wasm.createTable(0, 0, 0, 1, 1);
    if (!result.ok) throw new Error('createTable failed');
    await window.__canvasView.loadDocument();
    const input = window.__inputHandler;
    input.cursor.moveTo({
      sectionIndex: 0, paragraphIndex: 0, charOffset: 0,
      parentParaIndex: result.paraIdx, controlIndex: result.controlIdx,
      cellIndex: 0, cellParaIndex: 0,
      cellPath: [{ controlIndex: result.controlIdx, cellIndex: 0, cellParaIndex: 0 }],
    });
    input.updateCaret();
    input.focus();
    return { para: result.paraIdx, control: result.controlIdx };
  });
  const readState = () => page.evaluate(({ para, control }) => {
    const wasm = window.__wasm;
    const cellCount = wasm.getCellParagraphCount(0, para, control, 0);
    return {
      body: Array.from({ length: wasm.getParagraphCount(0) }, (_, index) =>
        wasm.getTextRange(0, index, 0, wasm.getParagraphLength(0, index))),
      cell: Array.from({ length: cellCount }, (_, index) =>
        wasm.getTextInCell(0, para, control, 0, index, 0,
          wasm.getCellParagraphLength(0, para, control, 0, index))),
      cursor: window.__inputHandler.cursor.getPosition(),
    };
  }, target);
  const before = await readState();

  await page.evaluate(({ html }) => {
    const data = new DataTransfer();
    data.setData('text/plain', '가나다라');
    data.setData('text/html', html);
    window.__inputHandler.textarea.dispatchEvent(new ClipboardEvent('paste', {
      clipboardData: data, bubbles: true, cancelable: true,
    }));
  }, { html: HTML });

  const state = await readState();
  console.log(JSON.stringify({ before, state }));
  // 붙인 글은 캐럿이 있던 칸에 들어가고 본문은 그대로다.
  assert.deepEqual(state.body, before.body, '본문 문단이 바뀌지 않는다');
  assert.ok(state.cell.join('\n').includes('가나다라'), '칸 안에 붙는다');
  // 캐럿도 칸 안에 남는다.
  assert.equal(state.cursor.parentParaIndex, target.para);
  assert.equal(state.cursor.controlIndex, target.control);

  const depth = await page.evaluate(() => window.__inputHandler.history.undoStack.length);
  assert.ok(depth > 0);
  for (let index = 0; index < depth; index++) {
    await page.evaluate(() => window.__inputHandler.performUndo());
  }
  const undone = await readState();
  assert.deepEqual(undone.body, before.body);
  assert.deepEqual(undone.cell, before.cell);
});
