// 실제 WASM과 Studio command/history로 #7444의 공개 fixture 편집을 실행한다.
import { registerHooks } from 'node:module';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const root = join(dirname(fileURLToPath(import.meta.url)), '../..');
const src = join(root, 'src');
const repo = join(root, '..');
registerHooks({ resolve(specifier, context, next) {
  if (specifier.endsWith('.json')) return next(specifier, context);
  if (specifier === '@wasm/rhwp.js') return { url: pathToFileURL(join(repo, 'pkg/rhwp.js')).href, shortCircuit: true };
  if (specifier.startsWith('@/')) return { url: pathToFileURL(join(src, specifier.slice(2) + '.ts')).href, shortCircuit: true };
  if (/^\.\.?\//.test(specifier) && !/\.[cm]?[tj]s$/.test(specifier)) {
    return { url: new URL(specifier + '.ts', context.parentURL).href, shortCircuit: true };
  }
  return next(specifier, context);
} });
const { initSync, HwpDocument } = await import(pathToFileURL(join(repo, 'pkg/rhwp.js')));
initSync({ module: readFileSync(join(repo, 'pkg/rhwp_bg.wasm')) });
const { WasmBridge } = await import(pathToFileURL(join(src, 'core/wasm-bridge.ts')));
const { DeleteTextCommand, DeleteSelectionCommand, InsertTextCommand } = await import(pathToFileURL(join(src, 'engine/command.ts')));
const { CommandHistory } = await import(pathToFileURL(join(src, 'engine/history.ts')));
const { CursorState } = await import(pathToFileURL(join(src, 'engine/cursor.ts')));

const input = readFileSync(join(repo, 'tests/fixtures/issue_9146/edge_t3x3.hwpx'));
const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC', 'base64');
const cellPath = [{ controlIndex: 0, cellIndex: 4, cellParaIndex: 0 }];
const path = JSON.stringify(cellPath);
for (const usePath of [true, false]) {
  const wasm = new WasmBridge();
  wasm.doc = new HwpDocument(input);
  const history = new CommandHistory();
  const result = JSON.parse(wasm.doc.insertPictureInCell(0, 1, 1, path, png, 1134, 567, 1, 1, 'png', 'cell-inline'));
  wasm.doc.setCellPicturePropertiesByPath(0, 1, path, result.controlIdx, JSON.stringify({ treatAsChar: true }));
  const pos = offset => ({
    sectionIndex: 0, paragraphIndex: 0, parentParaIndex: 1, controlIndex: 0, cellIndex: 4, cellParaIndex: 0,
    charOffset: offset, ...(usePath ? { cellPath } : {}),
  });
  const check = (text, logicalLen) => {
    assert.equal(wasm.getCellParagraphLengthByPath(0, 1, path, true), logicalLen);
    assert.equal(wasm.getTextInCellByPath(0, 1, path, 0, logicalLen, true), text);
    const reopened = new HwpDocument(wasm.doc.exportHwpx());
    try {
      assert.equal(reopened.getCellLogicalLengthByPath(0, 1, path), logicalLen);
    } finally { reopened.free(); }
  };
  check('30', 3);
  const cursor = new CursorState(wasm);
  cursor.updateRect = () => {};
  cursor.moveTo(pos(0));
  assert.equal(cursor.selectAllInCell(), true);
  const selection = cursor.getSelectionOrdered();
  assert.equal(selection.end.charOffset, 3);
  history.execute(new DeleteSelectionCommand(selection.start, selection.end), wasm);
  check('', 0);
  history.undo(wasm);
  check('30', 3);
  history.redo(wasm);
  check('', 0);
  history.undo(wasm);
  check('30', 3);
  // 그림 바로 뒤에서 새 글자를 입력하고 undo한다.
  history.execute(new InsertTextCommand(pos(2), 'X'), wasm);
  check('3X0', 4);
  history.undo(wasm);
  check('30', 3);
  // Delete는 바로 뒤의 글자 0만 제거해야 하며 그림은 보존된다.
  history.execute(new DeleteTextCommand(pos(2), 1, 'forward'), wasm);
  check('3', 2);
  history.undo(wasm);
  check('30', 3);
  // 그림 자체의 논리 슬롯을 지운 뒤 undo/redo.
  history.execute(new DeleteTextCommand(pos(1), 1, 'forward'), wasm);
  check('30', 2);
  history.undo(wasm);
  check('30', 3);
  history.redo(wasm);
  check('30', 2);
  history.undo(wasm);
  check('30', 3);
  // 실제 브리지의 복사/붙이기에서 그림 뒤 글자 위치를 보존한다.
  if (usePath) {
    wasm.copySelectionInCellByPath(0, 1, path, 0, 2, 0, 3, true);
    assert.equal(wasm.getClipboardText(), '0');
    wasm.pasteInternalInCellByPath(0, 1, path, 2, true);
  } else {
    wasm.copySelectionInCell(0, 1, 0, 4, 0, 2, 0, 3, true);
    assert.equal(wasm.getClipboardText(), '0');
    wasm.pasteInternalInCell(0, 1, 0, 4, 0, 2, true);
  }
  check('300', 4);
  wasm.doc.free();
}
console.log('CELL_CARET_WASM_OK');
