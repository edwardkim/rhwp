// [#7944] 한글에서 복사한 글을 표 칸 안에 붙이면 글자 모양·문단 정렬·딸린 표가 그대로 온다.
// 입력은 한/글 2022 클립보드의 문서모델이고, 기대값은 한/글 2022 에서 같은 자리에 붙여 저장한 문서다.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runTest, createNewDocument } from './helpers.mjs';

const fixture = (name) => readFileSync(new URL(`../../tests/fixtures/issue_7944/${name}.json`, import.meta.url), 'utf8').trim();
const TWO = fixture('two-paragraphs');
const MIXED = fixture('text-and-tables');
const htmlOf = (model) => '<html><body><!--StartFragment--><p>HTML 경로</p><!--EndFragment-->'
  + `<!--[data-hwpjson]${model}--></body></html>`;

async function setup(page) {
  await createNewDocument(page);
  return page.evaluate(async () => {
    const wasm = window.__wasm;
    const outer = wasm.createTable(0, 0, 0, 2, 2);
    wasm.createTableInCellByPath(0, outer.paraIdx,
      [{ controlIndex: outer.controlIdx, cellIndex: 0, cellParaIndex: 0 }], 0, { rowCount: 2, colCount: 2 });
    await window.__canvasView.loadDocument();
    const plain = [{ controlIndex: outer.controlIdx, cellIndex: 3, cellParaIndex: 0 }];
    const nested = [{ controlIndex: outer.controlIdx, cellIndex: 0, cellParaIndex: 0 },
      { controlIndex: 0, cellIndex: 3, cellParaIndex: 0 }];
    return { para: outer.paraIdx, control: outer.controlIdx, plain, nested };
  });
}

// 칸에 `text` 를 넣고 [from, to) 를 고른 뒤(같으면 캐럿만) 붙인다.
const pasteAt = (page, target, path, text, from, to, html) => page.evaluate(async (args) => {
  const { target, path, text, from, to, html } = args;
  const wasm = window.__wasm;
  const input = window.__inputHandler;
  wasm.insertTextInCellByPath(0, target.para, JSON.stringify(path), 0, text);
  await window.__canvasView.loadDocument();
  const at = (charOffset) => ({
    sectionIndex: 0, paragraphIndex: 0, charOffset,
    parentParaIndex: target.para, controlIndex: target.control,
    cellIndex: path[0].cellIndex, cellParaIndex: 0, cellPath: path,
  });
  input.cursor.moveTo(at(from));
  if (from !== to) { input.cursor.setAnchor(); input.cursor.moveTo(at(to)); }
  input.updateCaret();
  input.focus();
  const data = new DataTransfer();
  data.setData('text/plain', '글자 경로');
  data.setData('text/html', html);
  input.textarea.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
}, { target, path, text, from, to, html });

const readCell = (page, target, path) => page.evaluate(({ target, path }) => {
  const wasm = window.__wasm;
  const at = (para) => JSON.stringify([...path.slice(0, -1), { ...path.at(-1), cellParaIndex: para }]);
  const count = wasm.getCellParagraphCountByPath(0, target.para, at(0));
  const cursor = window.__inputHandler.cursor.getPosition();
  return {
    texts: Array.from({ length: count }, (_, i) => wasm.getTextInCellByPath(0, target.para, at(i), 0,
      wasm.getCellParagraphLengthByPath(0, target.para, at(i)))),
    caret: [(cursor.cellPath ?? [cursor]).at(-1).cellParaIndex, cursor.charOffset],
    depth: (cursor.cellPath ?? []).length,
    bold: Array.from({ length: 5 }, (_, i) => wasm.getCellCharPropertiesAtByPath(0, target.para, at(0), i).bold),
    align: Array.from({ length: count }, (_, i) => wasm.getCellParaPropertiesAtByPath(0, target.para, at(i)).alignment),
  };
}, { target, path });

runTest('Issue 7944: Hangul clipboard keeps its styles inside a table cell', async ({ page }) => {
  for (const kind of ['plain', 'nested']) {
    const target = await setup(page);
    const path = target[kind];
    await pasteAt(page, target, path, '앞뒤', 1, 1, htmlOf(TWO));
    const pasted = await readCell(page, target, path);
    console.log(kind, JSON.stringify(pasted));
    assert.deepEqual(pasted.texts, ['앞가나다라', '둘째줄뒤'], `${kind}: 글`);
    assert.deepEqual(pasted.bold, [false, false, true, true, false], `${kind}: 굵게`);
    assert.deepEqual(pasted.align, ['justify', 'right'], `${kind}: 정렬`);
    assert.deepEqual(pasted.caret, [1, 3], `${kind}: 커서`);
    await page.evaluate(() => window.__inputHandler.performUndo());
    assert.deepEqual((await readCell(page, target, path)).texts, ['앞뒤'], `${kind}: 되돌리기`);
    await page.evaluate(() => window.__inputHandler.performRedo());
    assert.deepEqual((await readCell(page, target, path)).texts, pasted.texts, `${kind}: 다시 하기`);
  }

  // 글과 표가 섞여 있으면 표도 같은 칸에 들어온다.
  const mixed = await setup(page);
  await pasteAt(page, mixed, mixed.plain, '앞뒤', 1, 1, htmlOf(MIXED));
  const withTables = await readCell(page, mixed, mixed.plain);
  assert.deepEqual(withTables.texts, ['앞원본 표', '', '대상 표', '', '뒤']);
  assert.deepEqual(withTables.caret, [4, 0]);

  // 고른 글 위에 붙이면 고른 글이 바뀌고, 한 번에 되돌아간다.
  const over = await setup(page);
  await pasteAt(page, over, over.plain, '앞지울글뒤', 1, 4, htmlOf(TWO));
  assert.deepEqual((await readCell(page, over, over.plain)).texts, ['앞가나다라', '둘째줄뒤']);
  await page.evaluate(() => window.__inputHandler.performUndo());
  assert.deepEqual((await readCell(page, over, over.plain)).texts, ['앞지울글뒤']);

  // 본문이 없거나 글자 배열이 깨져도 HTML로 선택 영역을 바꾸고 한 번에 되돌린다.
  for (const broken of [{}, { ro: { hp: 'p', p: { ru: {} } } }]) {
    const malformed = await setup(page);
    await pasteAt(page, malformed, malformed.plain, '앞지울글뒤', 1, 4, htmlOf(JSON.stringify(broken)));
    assert.deepEqual((await readCell(page, malformed, malformed.plain)).texts, ['앞HTML 경로뒤']);
    await page.evaluate(() => window.__inputHandler.performUndo());
    assert.deepEqual((await readCell(page, malformed, malformed.plain)).texts, ['앞지울글뒤']);
  }

  // 본문에서도 고른 글을 지운 자리에 붙는다.
  await createNewDocument(page);
  const body = await page.evaluate((html) => {
    const wasm = window.__wasm;
    const input = window.__inputHandler;
    wasm.insertText(0, 0, 0, '앞지울글뒤끝');
    input.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 1 });
    input.cursor.setAnchor();
    input.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 4 });
    input.focus();
    const data = new DataTransfer();
    data.setData('text/plain', '글자 경로');
    data.setData('text/html', html);
    input.textarea.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
    return Array.from({ length: wasm.getParagraphCount(0) }, (_, i) => wasm.getTextRange(0, i, 0, wasm.getParagraphLength(0, i)));
  }, htmlOf(TWO));
  assert.deepEqual(body, ['앞가나다라', '둘째줄뒤끝']);
});
