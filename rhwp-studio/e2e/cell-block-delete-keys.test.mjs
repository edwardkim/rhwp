/**
 * E2E: 셀 블록 지우기 키 — macOS 정합.
 *
 * 한컴 Mac 단축키표: 셀 내용 지우기 = Delete(=브라우저 Backspace)·fn+Delete(=Delete),
 * 지우기(셀 삭제) = ⌘E. ⌘⌫·⌘Delete 는 같은 지우기 경로로 매핑한다.
 *
 * 시나리오 (3x3 표, 셀 텍스트 A1..C3, 앞뒤 본문 BEFORE/AFTER):
 *  (a) 2x2 부분 블록 + Backspace  → 4칸 내용만, 블록 유지, 대화상자 없음
 *  (b) 부분 블록 + Meta+Backspace → 동일 (묻지 않음)
 *  (c) 부분 블록 + Meta+E        → 동일
 *  (d) 부분 블록 + Meta+Delete   → 동일
 *  (e) 전체 줄 블록 + Meta+Backspace + [남김] → 내용만 지움, 3줄 유지
 *  (f) 전체 줄 블록 + Meta+Backspace + [지우기] → 줄 구조 삭제, Meta+Z 로 복원
 *  (g) 전체 표 블록 + Meta+Backspace + [지우기] → 표 삭제, 본문 보존
 *  (h) 전체 줄 블록 + [취소] → 아무 변화 없음
 * 모든 케이스에서 pageerror 0건을 요구한다.
 */
import { runTest, createNewDocument, clickEditArea, loadHwpFile, screenshot, assert } from './helpers.mjs';

const pageErrors = [];

const key = (page, init) => page.evaluate((i) => {
  const ih = window.__inputHandler;
  ih.textarea.dispatchEvent(new KeyboardEvent('keydown', {
    key: i.key, code: i.code || '', shiftKey: !!i.shift, ctrlKey: !!i.ctrl,
    metaKey: !!i.meta, altKey: !!i.alt, bubbles: true, cancelable: true,
  }));
}, init).then(() => page.evaluate(() => new Promise(r => setTimeout(r, 250))));

// 셀 선택/개체 선택 모드는 createNewDocument 를 넘어 남는다 — 케이스마다 명시 해제.
const resetModes = (page) => page.evaluate(() => {
  const ih = window.__inputHandler;
  const cur = ih.cursor;
  try { if (cur.isInCellSelectionMode?.()) cur.exitCellSelectionMode(); } catch {}
  try { if (cur.isInTableObjectSelection?.()) cur.exitTableObjectSelection?.(); } catch {}
  try { if (cur.isInPictureObjectSelection?.()) cur.exitPictureObjectSelection?.(); } catch {}
  try { if (cur.isInBlockSelectionMode?.()) cur.exitBlockSelectionMode(); } catch {}
  ih.cellSelectionRenderer?.clear?.();
  ih.updateCaret?.();
  // 이전 케이스가 남긴 모달은 취소로 닫아 pending Promise 를 해소한다.
  document.querySelectorAll('.modal-overlay').forEach((ov) => {
    ov.querySelector('.dialog-footer .dialog-btn:not(.dialog-btn-primary)')?.dispatchEvent(new MouseEvent('click', { bubbles: true }));
    ov.remove();
  });
});

const buildDoc = (page) => createNewDocument(page)
  .then(() => resetModes(page))
  .then(() => page.evaluate(async () => {
  const w = window.__wasm;
  const nextFrame = () => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  w.doc.insertText(0, 0, 0, 'BEFORE');
  w.doc.splitParagraph(0, 0, 6);
  const created = w.createTable(0, 1, 0, 3, 3);
  if (!created?.ok) throw new Error(`createTable: ${JSON.stringify(created)}`);
  w.doc.insertParagraph(0, created.paraIdx + 1);
  w.doc.insertText(0, created.paraIdx + 1, 0, 'AFTER');
  for (const b of w.getTableCellBboxes(0, created.paraIdx, created.controlIdx, 0) || []) {
    w.doc.insertTextInCell(0, created.paraIdx, created.controlIdx, b.cellIdx, 0, 0, `${'ABC'[b.col]}${b.row + 1}`);
  }
  window.__canvasView?.loadDocument?.();
  await nextFrame(); await nextFrame();
  return { paraIdx: created.paraIdx, controlIdx: created.controlIdx };
}));

const caretInCell = (page, doc, row, col) => page.evaluate(({ paraIdx, controlIdx, row, col }) => {
  const w = window.__wasm;
  const ih = window.__inputHandler;
  const b = (w.getTableCellBboxes(0, paraIdx, controlIdx, 0) || []).find(x => x.row === row && x.col === col);
  if (!b) throw new Error(`cell (${row},${col}) 없음`);
  ih.cursor.moveToCellByIndex(0, paraIdx, controlIdx,
    [{ controlIndex: controlIdx, cellIndex: b.cellIdx, cellParaIndex: 0 }], b.cellIdx, 'end');
  ih.updateCaret(); ih.focus();
}, { ...doc, row, col });

const snapshot = (page, doc) => page.evaluate(({ paraIdx, controlIdx }) => {
  const w = window.__wasm;
  const ih = window.__inputHandler;
  let dims = null;
  const cells = {};
  try {
    const bboxes = w.getTableCellBboxes(0, paraIdx, controlIdx, 0) || [];
    const rows = new Set(); const cols = new Set();
    for (const b of bboxes) {
      rows.add(b.row); cols.add(b.col);
      const n = w.getCellParagraphCount(0, paraIdx, controlIdx, b.cellIdx);
      const parts = [];
      for (let p = 0; p < n; p++) parts.push(w.getTextInCell(0, paraIdx, controlIdx, b.cellIdx, p, 0, 100));
      cells[`${'ABC'[b.col]}${b.row + 1}`] = parts.join('¶');
    }
    dims = bboxes.length ? { rows: rows.size, cols: cols.size } : null;
  } catch { dims = null; }
  const n = w.getParagraphCount(0);
  const body = [];
  for (let p = 0; p < n; p++) body.push(w.getTextRange(0, p, 0, 50));
  return { dims, cells, body, cellSel: !!ih.cursor.isInCellSelectionMode(), phase: ih.cursor.getCellSelectionPhase() };
}, doc);

const dialogOpen = (page) => page.evaluate(() => !!document.querySelector('.modal-overlay .dialog-wrap'));
const clickDialogButton = (page, label) => page.evaluate((want) => {
  const btn = [...document.querySelectorAll('.modal-overlay .dialog-footer button')]
    .find(b => b.textContent?.trim() === want);
  if (!btn) return false;
  btn.click();
  return true;
}, label).then(ok => page.evaluate(() => new Promise(r => setTimeout(r, 400))).then(() => ok));

const select2x2 = async (page, doc) => {
  await caretInCell(page, doc, 0, 0);
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'ArrowDown', code: 'ArrowDown' });
  await key(page, { key: 'ArrowRight', code: 'ArrowRight' });
};
const selectRow1 = async (page, doc) => {
  await caretInCell(page, doc, 1, 0);
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'ArrowRight', code: 'ArrowRight' });
  await key(page, { key: 'ArrowRight', code: 'ArrowRight' });
};
const selectAll = async (page, doc) => {
  await caretInCell(page, doc, 0, 0);
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'F5', code: 'F5' });
};

const FULL = { A1: 'A1', B1: 'B1', C1: 'C1', A2: 'A2', B2: 'B2', C2: 'C2', A3: 'A3', B3: 'B3', C3: 'C3' };

await runTest('셀 블록 지우기 키 — Backspace/Delete/⌘⌫/⌘E/⌘Delete', async ({ page }) => {
  page.on('pageerror', (err) => pageErrors.push(String(err)));
  await createNewDocument(page);
  await clickEditArea(page);
  await page.evaluate(() => {
    const btn = [...document.querySelectorAll('button')].find(b => b.textContent?.includes('시작하기'));
    btn?.click();
  });
  await page.evaluate(() => new Promise(r => setTimeout(r, 300)));

  // <보 기> 셀은 두 행에 걸쳐 있다. 둘째 행부터 선택해 병합해도 좌상단 셀이 남는다.
  await loadHwpFile(page, 'exam_social.hwp');
  await resetModes(page);
  const examTable = { paraIdx: 6, controlIdx: 0 };
  await caretInCell(page, examTable, 0, 1);
  await key(page, { key: 'F5', code: 'F5' });
  assert(!await page.evaluate(() => window.__inputHandler.hasMultiCellSelection()),
    '두 행에 걸친 병합 셀을 한 셀로 판정');
  await key(page, { key: 's', code: 'KeyS' });
  await page.waitForSelector('#csd-mf-check');
  assert(await page.$eval('#csd-mf-check', (option) => !option.disabled),
    '병합 셀 하나를 선택하면 합친 후 나누기 옵션 활성화');
  await page.click('.modal-overlay .dialog-btn-primary');
  assert(await page.evaluate(() => window.__wasm.getTableDimensions(0, 6, 0).cellCount > 6),
    'S로 단일 병합 셀 나누기');
  await key(page, { key: 'z', code: 'KeyZ', meta: true });
  await resetModes(page);
  await caretInCell(page, examTable, 1, 0);
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'ArrowRight', code: 'ArrowRight' });
  const range = await page.evaluate(() => window.__inputHandler.getSelectedCellRange());
  assert(JSON.stringify(range) === JSON.stringify({ startRow: 0, startCol: 0, endRow: 1, endCol: 1 }),
    '병합 셀 스팬 전체를 선택 범위에 포함');
  assert((await page.$$('.cell-selection-highlight')).length === 3, '선택한 논리 셀 세 개를 표시');
  await key(page, { key: 'ArrowLeft', code: 'ArrowLeft' });
  assert((await page.$$('.cell-selection-highlight')).length === 1,
    '반대 방향키로 원래 선택까지 축소');
  await key(page, { key: 'ArrowRight', code: 'ArrowRight' });
  await page.evaluate(() => window.__inputHandler.cursor.ctrlToggleCell(0, 0));
  await key(page, { key: 'm', code: 'KeyM' });
  assert(await page.evaluate(() => window.__wasm.getTableDimensions(0, 6, 0).cellCount === 6
    && window.__inputHandler.cursor.isInCellSelectionMode()), '제외 셀이 있으면 표와 선택을 유지');
  await page.evaluate(() => window.__inputHandler.cursor.ctrlToggleCell(0, 0));
  await key(page, { key: 'm', code: 'KeyM' });
  const examCells = () => page.evaluate(() => {
    const wasm = window.__wasm;
    const cursor = window.__inputHandler.getCursorPosition();
    const { cellCount } = wasm.getTableDimensions(0, 6, 0);
    return {
      count: cellCount,
      cursorCell: wasm.getCellInfo(0, 6, 0, cursor.cellIndex),
      cells: Array.from({ length: cellCount }, (_, index) => {
        const { row, col } = wasm.getCellInfo(0, 6, 0, index);
        const parts = Array.from({ length: wasm.getCellParagraphCount(0, 6, 0, index) }, (_, p) =>
          wasm.getTextInCell(0, 6, 0, index, p, 0, 100));
        return { row, col, text: parts.join('¶') };
      }),
    };
  });
  const merged = await examCells();
  assert(merged.count === 4 && merged.cursorCell.row === 0 && merged.cursorCell.col === 0
    && merged.cursorCell.rowSpan === 2 && merged.cursorCell.colSpan === 2,
    '실제 셀 세 개를 합치고 캐럿을 좌상단 결과 셀에 둠');
  await page.keyboard.type('X');
  const afterInput = (await examCells()).cells;
  assert(afterInput[0].text === `X${merged.cells[0].text}`
    && JSON.stringify(afterInput.slice(1)) === JSON.stringify(merged.cells.slice(1)),
    '병합 직후 입력이 결과 셀에만 반영');
  await key(page, { key: 'z', code: 'KeyZ', meta: true });
  await key(page, { key: 'z', code: 'KeyZ', meta: true });
  assert(await page.evaluate(() => window.__wasm.getTableDimensions(0, 6, 0).cellCount === 6),
    '실행 취소로 원래 표 복원');
  await key(page, { key: 'z', code: 'KeyZ', meta: true, shift: true });
  await key(page, { key: 'z', code: 'KeyZ', meta: true, shift: true });
  assert(JSON.stringify((await examCells()).cells) === JSON.stringify(afterInput),
    '다시 실행으로 병합과 입력 복원');
  const reopened = await page.evaluate(() => {
    const wasm = window.__wasm;
    return [['hwp', wasm.exportHwp()], ['hwpx', wasm.exportHwpx()]].flatMap(([format, bytes]) => {
      const readResult = () => {
        const { cellCount } = wasm.getTableDimensions(0, 6, 0);
        const cell = wasm.getCellInfo(0, 6, 0, 0);
        return cellCount === 4 && cell.rowSpan === 2 && cell.colSpan === 2
          && wasm.getTextInCell(0, 6, 0, 0, 0, 0, 1) === 'X';
      };
      wasm.loadDocument(bytes, `merge.${format}`);
      const first = readResult();
      const saved = format === 'hwp' ? wasm.exportHwp() : wasm.exportHwpx();
      wasm.loadDocument(saved, `merge-resaved.${format}`);
      return [first, readResult()];
    });
  });
  assert(reopened.every(Boolean), 'HWP와 HWPX를 두 번 저장하고 열어도 병합과 입력 유지');

  const fullWidthCell = await buildDoc(page);
  await page.evaluate(({ paraIdx, controlIdx }) => {
    window.__wasm.mergeTableCells(0, paraIdx, controlIdx, 1, 0, 1, 2);
    window.__canvasView.loadDocument();
  }, fullWidthCell);
  await caretInCell(page, fullWidthCell, 1, 0);
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'Delete', meta: true });
  const fullWidthResult = await snapshot(page, fullWidthCell);
  assert(!await dialogOpen(page) && fullWidthResult.dims?.rows === 3
    && fullWidthResult.cells.A2 === '' && fullWidthResult.cells.A1 === 'A1',
    '전체 폭을 덮는 병합 셀 하나의 내용만 지움');
  await key(page, { key: 'Escape', code: 'Escape' });
  assert(await page.evaluate(() => {
    const cursor = window.__inputHandler.cursor;
    const pos = cursor.getPosition();
    return pos.paragraphIndex === 0 && pos.cellParaIndex === 0
      && pos.cellPath?.at(-1)?.cellParaIndex === 0 && cursor.getRect() !== null;
  }), '병합 셀의 내용을 지우고 선택을 해제하면 첫 문단에 캐럿 표시');
  await page.keyboard.type('X');
  assert((await snapshot(page, fullWidthCell)).cells.A2 === 'X',
    '내용을 지운 병합 셀에 바로 입력 가능');

  const nestedDoc = await buildDoc(page);
  const nestedPath = await page.evaluate(({ paraIdx, controlIdx }) => {
    const wasm = window.__wasm;
    const ih = window.__inputHandler;
    const outerCell = wasm.getTableCellBboxes(0, paraIdx, controlIdx, 0)
      .find(cell => cell.row === 1 && cell.col === 1);
    wasm.splitParagraphInCell(0, paraIdx, controlIdx, outerCell.cellIdx, 0, 2);
    wasm.splitParagraphInCell(0, paraIdx, controlIdx, outerCell.cellIdx, 1, 0);
    const outer = { controlIndex: controlIdx, cellIndex: outerCell.cellIdx, cellParaIndex: 2 };
    const { cellPath } = wasm.createTableInCellByPath(0, paraIdx, [outer], 0, { rowCount: 1, colCount: 1 });
    wasm.insertTextInCellByPath(0, paraIdx, JSON.stringify(cellPath), 0, 'first');
    wasm.splitParagraphInCellByPath(0, paraIdx, JSON.stringify(cellPath), 5);
    const lastPath = [cellPath[0], { ...cellPath[1], cellParaIndex: 1 }];
    wasm.insertTextInCellByPath(0, paraIdx, JSON.stringify(lastPath), 0, 'last');
    window.__canvasView.loadDocument();
    ih.cursor.moveTo({
      ...outer, sectionIndex: 0, parentParaIndex: paraIdx, paragraphIndex: 1, charOffset: 4, cellPath: lastPath,
    });
    ih.updateCaret();
    ih.focus();
    return cellPath;
  }, nestedDoc);
  const outerBefore = (await snapshot(page, nestedDoc)).cells.B2;
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'Delete', code: 'Delete' });
  await key(page, { key: 'Escape', code: 'Escape' });
  assert(await page.evaluate((path) => {
    const cursor = window.__inputHandler.cursor;
    const pos = cursor.getPosition();
    return pos.paragraphIndex === 0 && pos.cellParaIndex === path[0].cellParaIndex
      && pos.controlIndex === path[0].controlIndex && pos.cellIndex === path[0].cellIndex
      && JSON.stringify(pos.cellPath) === JSON.stringify(path)
      && cursor.getRect() !== null;
  }, nestedPath), '중첩 셀을 비우면 바깥 경로를 보존하고 안쪽 첫 문단에 캐럿 표시');
  await page.keyboard.type('X');
  const nestedResult = await page.evaluate(({ paraIdx, path }) => {
    const wasm = window.__wasm;
    const pathJson = JSON.stringify(path);
    return {
      paragraphCount: wasm.getCellParagraphCountByPath(0, paraIdx, pathJson),
      text: wasm.getTextInCellByPath(0, paraIdx, pathJson, 0, 100),
    };
  }, { ...nestedDoc, path: nestedPath });
  const outerAfter = (await snapshot(page, nestedDoc)).cells.B2;
  assert(nestedResult.paragraphCount === 1 && nestedResult.text === 'X' && outerAfter === outerBefore,
    `내용을 지운 중첩 셀에만 입력 (실제 ${JSON.stringify({ ...nestedResult, outerBefore, outerAfter })})`);
  const nestedCaret = (inner) => page.evaluate(({ outer, inner }) => {
    const pos = window.__inputHandler.cursor.getPosition();
    return pos.paragraphIndex === inner && pos.cellPath?.at(-1)?.cellParaIndex === inner
      && pos.cellParaIndex === outer.cellParaIndex && pos.cellIndex === outer.cellIndex
      && pos.controlIndex === outer.controlIndex;
  }, { outer: nestedPath[0], inner });
  await key(page, { key: 'Enter', code: 'Enter' });
  assert(await nestedCaret(1), '중첩 셀에서 문단을 나누면 바깥 좌표를 유지');
  await key(page, { key: 'Backspace', code: 'Backspace' });
  assert(await nestedCaret(0), '중첩 셀에서 문단을 합치면 바깥 좌표를 유지');

  // ── (a)~(d): 부분 블록 + 내용 지우기 키들 ──
  const partial = [
    ['a-Backspace', { key: 'Backspace' }],
    ['b-Meta+Backspace', { key: 'Backspace', meta: true }],
    ['c-Meta+E', { key: 'e', code: 'KeyE', meta: true }],
    ['d-Meta+Delete', { key: 'Delete', meta: true }],
  ];
  for (const [name, k] of partial) {
    const doc = await buildDoc(page);
    await select2x2(page, doc);
    await key(page, k);
    const s = await snapshot(page, doc);
    assert(s.cells.A1 === '' && s.cells.B1 === '' && s.cells.A2 === '' && s.cells.B2 === ''
      && s.cells.C1 === 'C1' && s.cells.C2 === 'C2' && s.cells.A3 === 'A3' && s.cells.B3 === 'B3' && s.cells.C3 === 'C3',
      `${name}: 2x2 블록 내용만 지워짐 (실제 ${JSON.stringify(s.cells)})`);
    assert(s.cellSel === true, `${name}: 셀 블록 유지`);
    assert(s.dims?.rows === 3 && s.dims?.cols === 3, `${name}: 표 차수 3x3 유지`);
    assert(await dialogOpen(page) === false, `${name}: 대화상자가 열리지 않음`);
  }

  // ── (e) 전체 줄 + Meta+Backspace + 남김 ──
  {
    const doc = await buildDoc(page);
    await selectRow1(page, doc);
    await key(page, { key: 'Backspace', meta: true });
    assert(await dialogOpen(page), 'e: 구조 삭제 확인 대화상자 표시');
    assert(await clickDialogButton(page, '남김'), 'e: [남김] 클릭');
    const s = await snapshot(page, doc);
    assert(s.cells.A2 === '' && s.cells.B2 === '' && s.cells.C2 === '' && s.cells.A1 === 'A1',
      `e: 남김 — 줄 내용만 지움 (실제 ${JSON.stringify(s.cells)})`);
    assert(s.dims?.rows === 3, `e: 남김 — 줄 수 3 유지 (실제 ${s.dims?.rows})`);
    assert(s.cellSel === true, 'e: 남김 — 셀 블록 유지');
  }

  // ── (f) 전체 줄 + Meta+Backspace + 지우기 → undo ──
  {
    const doc = await buildDoc(page);
    await selectRow1(page, doc);
    await key(page, { key: 'Backspace', meta: true });
    assert(await dialogOpen(page), 'f: 대화상자 표시');
    assert(await clickDialogButton(page, '지우기'), 'f: [지우기] 클릭');
    const s = await snapshot(page, doc);
    assert(s.dims?.rows === 2, `f: 지우기 — 줄 수 2 (실제 ${JSON.stringify(s.dims)})`);
    assert(s.cells.A1 === 'A1' && s.cells.A2 === 'A3' && s.cells.C2 === 'C3',
      `f: 남은 줄 텍스트 (실제 ${JSON.stringify(s.cells)})`);
    assert(s.cellSel === false, 'f: 구조 삭제 뒤 블록 해제');
    await key(page, { key: 'z', code: 'KeyZ', meta: true });
    const u = await snapshot(page, doc);
    assert(u.dims?.rows === 3 && u.cells.A2 === 'A2' && u.cells.C2 === 'C2',
      `f: ⌘Z 복원 — 3줄+텍스트 (실제 ${JSON.stringify(u.cells)})`);
    assert(u.cellSel === true, 'f: undo 뒤 셀 블록 복원');
  }

  // ── (g) 전체 표 + Meta+Backspace + 지우기 ──
  {
    const doc = await buildDoc(page);
    await selectAll(page, doc);
    await key(page, { key: 'Backspace', meta: true });
    assert(await dialogOpen(page), 'g: 대화상자 표시');
    assert(await clickDialogButton(page, '지우기'), 'g: [지우기] 클릭');
    const s = await snapshot(page, doc);
    assert(s.dims === null, `g: 표 삭제됨 (실제 ${JSON.stringify(s.dims)})`);
    assert(s.body.includes('BEFORE') && s.body.includes('AFTER'),
      `g: 앞뒤 본문 보존 (실제 ${JSON.stringify(s.body)})`);
  }

  // ── (h) 취소 ──
  {
    const doc = await buildDoc(page);
    await selectRow1(page, doc);
    await key(page, { key: 'Backspace', meta: true });
    assert(await dialogOpen(page), 'h: 대화상자 표시');
    assert(await clickDialogButton(page, '취소'), 'h: [취소] 클릭');
    const s = await snapshot(page, doc);
    assert(JSON.stringify(s.cells) === JSON.stringify(FULL) && s.dims?.rows === 3,
      `h: 취소 — 아무 변화 없음 (실제 ${JSON.stringify(s.cells)})`);
    assert(s.cellSel === true, 'h: 취소 — 셀 블록 유지');
  }

  // ── (i) 대화상자 포커스 순환·설명 연결·Escape 취소 ──
  {
    const doc = await buildDoc(page);
    await selectRow1(page, doc);
    await key(page, { key: 'e', code: 'KeyE', meta: true });
    assert(await dialogOpen(page), 'i: ⌘E 대화상자 표시');
    const dialogState = () => page.evaluate(() => {
      const dialog = document.querySelector('.modal-overlay .dialog-wrap');
      const describedBy = dialog?.getAttribute('aria-describedby');
      return {
        focused: document.activeElement?.textContent?.trim(),
        describedBy,
        description: describedBy && document.getElementById(describedBy)?.textContent?.trim(),
      };
    });
    const initial = await dialogState();
    assert(initial.focused === '지우기', `i: 초기 포커스 [지우기] (실제 ${initial.focused})`);
    assert(initial.description?.length > 0, 'i: aria-describedby가 본문 id를 가리킴');
    for (const label of ['남김', '취소', '×', '지우기']) {
      await page.keyboard.press('Tab');
      const state = await dialogState();
      assert(state.focused === label, `i: Tab → ${label} (실제 ${state.focused})`);
    }
    for (const label of ['×', '취소', '남김', '지우기']) {
      await page.keyboard.down('Shift');
      await page.keyboard.press('Tab');
      await page.keyboard.up('Shift');
      const state = await dialogState();
      assert(state.focused === label, `i: Shift+Tab → ${label} (실제 ${state.focused})`);
    }
    await page.keyboard.press('Escape');
    assert(await dialogOpen(page) === false, 'i: Escape가 대화상자를 닫음');
    const s = await snapshot(page, doc);
    assert(JSON.stringify(s.cells) === JSON.stringify(FULL) && s.dims?.rows === 3,
      'i: Escape=취소, 내용과 행 수 유지');
  }

  // 실제 키 입력으로 포커스된 버튼의 Enter/Space 활성화를 확인한다.
  for (const activation of ['Enter', 'Space']) {
    for (const [label, tabs] of [['지우기', 0], ['남김', 1], ['취소', 2], ['×', 3]]) {
      const doc = await buildDoc(page);
      await selectRow1(page, doc);
      await key(page, { key: 'e', code: 'KeyE', meta: true });
      for (let i = 0; i < tabs; i++) await page.keyboard.press('Tab');
      assert(await page.evaluate(() => document.activeElement?.textContent?.trim()) === label,
        `${activation}: ${label} 포커스`);
      await page.keyboard.press(activation);
      await page.waitForFunction(() => !document.querySelector('.modal-overlay'));
      const s = await snapshot(page, doc);
      assert(s.dims?.rows === (label === '지우기' ? 2 : 3), `${activation}: ${label} 행 수`);
      if (label === '남김') {
        assert(s.cells.A2 === '' && s.cells.C2 === '' && s.cells.A3 === 'A3',
          `${activation}: 남김은 선택 내용만 지움`);
      } else if (label === '취소' || label === '×') {
        assert(JSON.stringify(s.cells) === JSON.stringify(FULL), `${activation}: ${label} 내용 보존`);
      }
    }
  }

  // 마지막 행/열 삭제 뒤 경로 기반 커서, 이동·입력, Undo/Redo를 검사한다.
  for (const axis of ['row', 'column']) {
    const doc = await buildDoc(page);
    await page.evaluate(({ paraIdx, controlIdx }) => {
      const w = window.__wasm;
      const b = w.getTableCellBboxes(0, paraIdx, controlIdx, 0).find(x => x.row === 2 && x.col === 2);
      w.doc.splitParagraphInCell(0, paraIdx, controlIdx, b.cellIdx, 0, 2);
      w.doc.insertTextInCell(0, paraIdx, controlIdx, b.cellIdx, 1, 0, 'TAIL');
      window.__canvasView.loadDocument();
    }, doc);
    await caretInCell(page, doc, 2, 2);
    await key(page, { key: 'F5', code: 'F5' });
    await key(page, { key: 'F5', code: 'F5' });
    for (let i = 0; i < 2; i++) await key(page, {
      key: axis === 'row' ? 'ArrowLeft' : 'ArrowUp',
    });
    await key(page, { key: 'e', code: 'KeyE', meta: true });
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => !document.querySelector('.modal-overlay'));
    const cursorState = () => page.evaluate(() => {
      const cursor = window.__inputHandler.cursor;
      return { pos: cursor.getPosition(), rect: cursor.getRect() };
    });
    const checkCursor = async (stage) => {
      const { pos, rect } = await cursorState();
      assert(pos.cellPath?.length === 1 && pos.cellPath[0].cellIndex === pos.cellIndex,
        `${axis}/${stage}: flat 셀과 경로 일치`);
      assert(pos.paragraphIndex === pos.cellParaIndex && pos.cellParaIndex === pos.cellPath[0].cellParaIndex,
        `${axis}/${stage}: 문단 좌표 일치`);
      assert(rect !== null, `${axis}/${stage}: 커서 rect 존재`);
    };
    const deleted = await snapshot(page, doc);
    assert(deleted.dims?.[axis === 'row' ? 'rows' : 'cols'] === 2, `${axis}: 마지막 구조 삭제`);
    await checkCursor('delete');
    await key(page, { key: 'z', code: 'KeyZ', meta: true });
    const restored = await snapshot(page, doc);
    assert(restored.dims?.rows === 3 && restored.dims?.cols === 3 && restored.cells.C3 === 'C3¶TAIL',
      `${axis}: Undo 내용과 구조 복원`);
    assert(restored.cellSel, `${axis}: Undo 블록 복원`);
    await key(page, { key: 'z', code: 'KeyZ', meta: true, shift: true });
    assert((await snapshot(page, doc)).dims?.[axis === 'row' ? 'rows' : 'cols'] === 2, `${axis}: Redo 구조 삭제`);
    await checkCursor('redo');
    await key(page, { key: 'ArrowRight', code: 'ArrowRight' });
    await page.keyboard.type('X');
    await checkCursor('input');
    assert(Object.values((await snapshot(page, doc)).cells).some(text => text.includes('X')),
      `${axis}: 커서 이동 뒤 입력이 남은 셀에 반영`);
  }

  const tabDoc = await buildDoc(page);
  const tabPath = await page.evaluate(({ paraIdx, controlIdx }) => {
    const wasm = window.__wasm;
    const ih = window.__inputHandler;
    const outerCell = wasm.getTableCellBboxes(0, paraIdx, controlIdx, 0)
      .find(cell => cell.row === 1 && cell.col === 1);
    wasm.splitParagraphInCell(0, paraIdx, controlIdx, outerCell.cellIdx, 0, 2);
    const outer = { controlIndex: controlIdx, cellIndex: outerCell.cellIdx, cellParaIndex: 1 };
    const { cellPath } = wasm.createTableInCellByPath(0, paraIdx, [outer], 0, { rowCount: 2, colCount: 2 });
    window.__canvasView.loadDocument();
    ih.cursor.moveToCellByIndex(0, paraIdx, controlIdx, cellPath, 3, 'start');
    ih.updateCaret();
    ih.focus();
    return cellPath;
  }, tabDoc);
  const tabState = () => page.evaluate(({ paraIdx, controlIdx, path }) => {
    const wasm = window.__wasm;
    const cursor = window.__inputHandler.cursor;
    const pos = cursor.getPosition();
    const inner = wasm.getTableDimensionsByPath(0, paraIdx, JSON.stringify(path));
    const outer = wasm.getTableDimensions(0, paraIdx, controlIdx);
    const caret = wasm.getCellInfoByPath(0, paraIdx, JSON.stringify(pos.cellPath));
    return { inner, outer, caret, pos, rect: cursor.getRect() };
  }, { ...tabDoc, path: tabPath });

  const beforeTab = await tabState();
  assert(beforeTab.inner.rowCount === 2 && beforeTab.caret.row === 1 && beforeTab.caret.col === 1,
    'Tab 시작: 안쪽 2×2 표의 마지막 셀');
  await page.keyboard.press('Tab');
  const inserted = await tabState();
  assert(inserted.inner.rowCount === 3 && inserted.outer.rowCount === 3 && inserted.outer.colCount === 3,
    '마지막 안쪽 셀 Tab: 안쪽 표에만 한 행 추가');
  assert(inserted.caret.row === 2 && inserted.caret.col === 0 && inserted.rect &&
    inserted.pos.cellIndex === tabPath[0].cellIndex &&
    inserted.pos.cellParaIndex === tabPath[0].cellParaIndex, 'Tab 뒤 안쪽 표 새 행의 첫 셀에 캐럿 표시');
  await key(page, { key: 'z', code: 'KeyZ', meta: true });
  assert((await tabState()).inner.rowCount === 2, 'Tab 행 추가 Undo');
  await key(page, { key: 'z', code: 'KeyZ', meta: true, shift: true });
  assert((await tabState()).inner.rowCount === 3, 'Tab 행 추가 Redo');

  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'F5', code: 'F5' });
  await key(page, { key: 'ArrowRight', code: 'ArrowRight' });
  await key(page, { key: 'm', code: 'KeyM' });
  const mergedNested = await tabState();
  assert(mergedNested.inner.cellCount === 5 && mergedNested.outer.cellCount === 9 && mergedNested.caret.colSpan === 2,
    'F5 블록 M: 안쪽 셀만 합치고 합친 셀에 캐럿 유지');

  await screenshot(page, 'cell-block-delete-keys');
  assert(pageErrors.length === 0, `pageerror 0건 (실제: ${JSON.stringify(pageErrors.slice(0, 3))})`);
  await page.close();
});
