// 한컴 F5 셀 블록 편집: 셀 너비/높이를 같게(W/H), Shift/Alt+방향키 크기 조절,
// 표 뒤집기(T), 표 자동 채우기(A), PageUp/PageDown/Home/End 블록 이동.
//
// 모든 문서 변경은 executeOperation snapshot 으로 기록한다(#2327). 격자를 다시 나누는
// 편집은 셀 번호가 바뀌므로 Rust 가 돌려준 cellMap 으로 캐럿과 블록을 옮긴다.
// 중첩 표는 아직 경로 API 가 없어 다루지 않는다(false 를 돌려 호출자가 기존 동작을 쓴다).

import type { TableFlipMode, TableRegridResult, WasmBridge } from '@/core/wasm-bridge';
import type { CellInfo } from '@/core/types';
import { planAutoFill } from './table-auto-fill';
import { KEYBOARD_RESIZE_DELTA_HWP, type ResizeArrowKey } from './table-resize-updates';

interface BlockCell extends CellInfo { idx: number }

interface FlatTable { sec: number; ppi: number; ci: number }

interface FlatBlock extends FlatTable {
  range: { startRow: number; startCol: number; endRow: number; endCol: number };
  rowCount: number;
  colCount: number;
  /** 왼쪽 위 칸이 블록 안에 있는 셀 */
  cells: BlockCell[];
}

/** 최상위 표의 F5 셀 블록. 블록이 아니거나 중첩 표면 null. */
function flatBlock(this: any): FlatBlock | null {
  if (!this.cursor.isInCellSelectionMode()) return null;
  const ctx = this.cursor.getCellTableContext();
  const range = this.cursor.getSelectedCellRange();
  if (!ctx || !range || (ctx.cellPath?.length ?? 0) > 1) return null;
  const wasm: WasmBridge = this.wasm;
  const dims = wasm.getTableDimensions(ctx.sec, ctx.ppi, ctx.ci);
  const cells: BlockCell[] = [];
  for (let idx = 0; idx < dims.cellCount; idx++) {
    const info = wasm.getCellInfo(ctx.sec, ctx.ppi, ctx.ci, idx);
    if (info.row >= range.startRow && info.row <= range.endRow
      && info.col >= range.startCol && info.col <= range.endCol) {
      cells.push({ ...info, idx });
    }
  }
  return { sec: ctx.sec, ppi: ctx.ppi, ci: ctx.ci, range, rowCount: dims.rowCount, colCount: dims.colCount, cells };
}

/** 캐럿이 든 최상위 표(셀 블록·셀 안·표 개체 선택). */
function currentFlatTable(this: any): FlatTable | null {
  if (this.cursor.isInCellSelectionMode()) {
    const ctx = this.cursor.getCellTableContext();
    if (!ctx || (ctx.cellPath?.length ?? 0) > 1) return null;
    return { sec: ctx.sec, ppi: ctx.ppi, ci: ctx.ci };
  }
  const ref = this.getSelectedTableRef?.();
  if (ref) return { sec: ref.sec, ppi: ref.ppi, ci: ref.ci };
  const pos = this.cursor.getPosition();
  if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return null;
  if ((pos.cellPath?.length ?? 0) > 1) return null;
  return { sec: pos.sectionIndex, ppi: pos.parentParaIndex, ci: pos.controlIndex };
}

/**
 * 격자를 다시 나누는 표 편집을 snapshot 으로 실행하고, 캐럿·셀 블록을 새 셀 번호로 옮긴다.
 * 실패(엔진 거부)하면 문서는 그대로이고 false 를 돌려준다.
 */
function runRegrid(
  this: any,
  table: FlatTable,
  operationType: string,
  blockCells: BlockCell[] | null,
  run: (wasm: WasmBridge) => TableRegridResult,
): boolean {
  const selection = this.cursor.captureCellSelection();
  const before = this.cursor.getPosition();
  const sameTable = before.parentParaIndex === table.ppi && before.controlIndex === table.ci
    && before.sectionIndex === table.sec && (before.cellPath?.length ?? 0) <= 1;
  let result: TableRegridResult | null = null;
  try {
    this.executeOperation({
      kind: 'snapshot',
      operationType,
      operation: (wasm: WasmBridge) => {
        result = run(wasm);
        if (sameTable && before.cellIndex !== undefined) {
          const cellIndex = result.cellMap[before.cellIndex] ?? 0;
          return {
            ...before,
            cellIndex,
            cellPath: before.cellPath?.length === 1
              ? [{ ...before.cellPath[0], cellIndex }]
              : before.cellPath,
          };
        }
        return before;
      },
      selectionBefore: selection ? { mode: 'cellBlock', state: selection } : null,
    });
  } catch (err) {
    console.warn(`[InputHandler] ${operationType} 실패:`, err);
    return false;
  }
  const done = result as TableRegridResult | null;
  if (!done) return false;
  if (selection && blockCells && blockCells.length > 0) {
    // 블록 셀이 새 격자에서 차지하는 범위로 블록을 다시 세운다. 앵커 쪽 모서리는 그대로 둔다.
    let r0 = Infinity, c0 = Infinity, r1 = -1, c1 = -1;
    for (const cell of blockCells) {
      const info: CellInfo = this.wasm.getCellInfo(table.sec, table.ppi, table.ci, done.cellMap[cell.idx] ?? cell.idx);
      r0 = Math.min(r0, info.row); c0 = Math.min(c0, info.col);
      r1 = Math.max(r1, info.row + Math.max(1, info.rowSpan) - 1);
      c1 = Math.max(c1, info.col + Math.max(1, info.colSpan) - 1);
    }
    const anchorTop = selection.anchor.row <= selection.focus.row;
    const anchorLeft = selection.anchor.col <= selection.focus.col;
    this.cursor.restoreCellSelection({
      ...selection,
      anchor: { row: anchorTop ? r0 : r1, col: anchorLeft ? c0 : c1 },
      focus: { row: anchorTop ? r1 : r0, col: anchorLeft ? c1 : c0 },
      excluded: [],
    });
    this.updateCellSelection();
  }
  return true;
}

/** 셀 블록 W/H — 블록 셀의 너비/높이를 같게 맞춘다. */
export function equalizeSelectedCellBlock(this: any, axis: 'width' | 'height'): boolean {
  const b = flatBlock.call(this);
  if (!b) return false;
  const { startRow, startCol, endRow, endCol } = b.range;
  return runRegrid.call(this, b, axis === 'width' ? 'equalizeCellWidth' : 'equalizeCellHeight', b.cells,
    (wasm) => wasm.equalizeTableCellSizes(b.sec, b.ppi, b.ci, startRow, startCol, endRow, endCol, axis));
}

/**
 * 셀 블록 Shift/Alt+방향키 — 표 크기를 그대로 두고 블록 끝 경계를 옮긴다.
 *
 * - `cell`(Shift): 블록의 줄만 옮긴다 → 현재 셀(블록)만 커지거나 작아진다.
 * - `line`(Alt): 표 전체 줄의 경계를 옮긴다 → 칸/줄 전체 크기가 바뀌고 이웃이 그만큼 줄어든다.
 *
 * →/↓ 은 키우고 ←/↑ 은 줄인다. 블록이 표 끝에 닿으면 `line` 은 앞쪽 경계를 옮기고, `cell`
 * 은 false 를 돌려 호출자가 표 크기를 바꾸는 Ctrl+방향키 동작으로 대신한다.
 */
export function moveCellBlockEdge(this: any, key: ResizeArrowKey, scope: 'cell' | 'line'): boolean {
  const b = flatBlock.call(this);
  if (!b) return false;
  const horiz = key === 'ArrowLeft' || key === 'ArrowRight';
  const grow = key === 'ArrowRight' || key === 'ArrowDown';
  const D = KEYBOARD_RESIZE_DELTA_HWP;
  const lines = horiz ? b.colCount : b.rowCount;
  const others = horiz ? b.rowCount : b.colCount;
  const start = horiz ? b.range.startCol : b.range.startRow;
  const end = (horiz ? b.range.endCol : b.range.endRow) + 1;
  let boundary: number;
  let delta: number;
  if (end < lines) {
    boundary = end;
    delta = grow ? D : -D;
  } else if (scope === 'line' && start > 0) {
    boundary = start;
    delta = grow ? -D : D;
  } else {
    return false;
  }
  const [crossStart, crossEnd] = scope === 'line'
    ? [0, others - 1]
    : horiz ? [b.range.startRow, b.range.endRow] : [b.range.startCol, b.range.endCol];
  // 엔진이 거부해도(병합 셀이 걸침·최소 크기) 키는 소비한다 — 블록을 풀지 않는다.
  runRegrid.call(this, b, scope === 'cell' ? 'resizeCellBlockEdge' : 'resizeCellBlockLine', b.cells,
    (wasm) => wasm.moveTableCellEdge(b.sec, b.ppi, b.ci, horiz ? 'width' : 'height', boundary, crossStart, crossEnd, delta));
  return true;
}

/** 셀 안(블록 아님) Ctrl+Alt+방향키 — 현재 셀 크기를 바꾼다(한컴). */
export function resizeCurrentCellByKeyboard(this: any, key: ResizeArrowKey): boolean {
  const pos = this.cursor.getPosition();
  if (!this.cursor.isInCell?.() || (pos.cellPath?.length ?? 0) > 1) return false;
  if (!this.cursor.enterCellSelectionMode()) return false;
  try {
    // 표 끝 칸 → 표 크기를 바꾸는 Ctrl+방향키 동작으로 대신한다.
    if (!moveCellBlockEdge.call(this, key, 'cell')) this.resizeCellByKeyboard(key);
  } finally {
    this.cursor.exitCellSelectionMode();
    this.cellSelectionRenderer?.clear();
    this.updateCaret();
  }
  return true;
}

/** 표 뒤집기. 셀 블록이면 블록을, 아니면 캐럿 칸을 새 자리로 옮긴다. */
export function flipCurrentTable(this: any, mode: TableFlipMode, flipPadding: boolean): boolean {
  const table = currentFlatTable.call(this);
  if (!table) return false;
  const b = flatBlock.call(this);
  return runRegrid.call(this, table, 'flipTable', b?.cells ?? null,
    (wasm) => wasm.flipTable(table.sec, table.ppi, table.ci, mode, flipPadding));
}

/** 칸 글자(여러 문단은 공백으로 잇는다). 빈 칸은 null. */
function cellText(wasm: WasmBridge, t: FlatTable, idx: number): string | null {
  const count = wasm.getCellParagraphCount(t.sec, t.ppi, t.ci, idx);
  const parts: string[] = [];
  for (let p = 0; p < count; p++) {
    const len = wasm.getCellParagraphLength(t.sec, t.ppi, t.ci, idx, p);
    parts.push(len > 0 ? wasm.getTextInCell(t.sec, t.ppi, t.ci, idx, p, 0, len) : '');
  }
  const text = parts.join(' ').trim();
  return text === '' ? null : text;
}

/**
 * 셀 블록 A — 표 자동 채우기. 칸이 줄보다 많거나 같으면 줄 방향, 아니면 칸 방향으로
 * 각 줄의 첫 값들을 규칙으로 삼아 나머지 칸을 덮어쓴다(규칙: table-auto-fill.ts).
 */
export function autoFillSelectedCellBlock(this: any): boolean {
  const b = flatBlock.call(this);
  if (!b || b.cells.length === 0) return false;
  const byRow = (b.range.endCol - b.range.startCol) >= (b.range.endRow - b.range.startRow);
  const groups = new Map<number, BlockCell[]>();
  for (const cell of b.cells) {
    const key = byRow ? cell.row : cell.col;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key)!.push(cell);
  }
  const lines = [...groups.entries()]
    .sort((x, y) => x[0] - y[0])
    .map(([, cells]) => cells.sort((x, y) => (byRow ? x.col - y.col : x.row - y.row)));
  const reader: WasmBridge = this.wasm;
  const plan = planAutoFill(lines.map((line) => line.map((c) => cellText(reader, b, c.idx))));
  if (!plan) return true; // 블록 첫 칸이 비었으면 채우지 않는다(한컴).
  const writes: Array<[number, string]> = [];
  plan.forEach((fills, i) => fills.forEach((text, k) => writes.push([lines[i][k].idx, text])));
  if (writes.length === 0) return true;

  const selection = this.cursor.captureCellSelection();
  const before = this.cursor.getPosition();
  try {
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'autoFillCellBlock',
      operation: (wasm: WasmBridge) => {
        for (const [idx, text] of writes) {
          const count = wasm.getCellParagraphCount(b.sec, b.ppi, b.ci, idx);
          const last = Math.max(0, count - 1);
          const lastLen = wasm.getCellParagraphLength(b.sec, b.ppi, b.ci, idx, last);
          if (count > 1 || lastLen > 0) wasm.deleteRangeInCell(b.sec, b.ppi, b.ci, idx, 0, 0, last, lastLen);
          wasm.insertTextInCell(b.sec, b.ppi, b.ci, idx, 0, 0, text);
        }
        const touched = before.cellIndex !== undefined && writes.some(([idx]) => idx === before.cellIndex)
          && before.parentParaIndex === b.ppi && before.controlIndex === b.ci;
        return touched ? { ...before, cellParaIndex: 0, charOffset: 0 } : before;
      },
      selectionBefore: selection ? { mode: 'cellBlock', state: selection } : null,
    });
  } catch (err) {
    console.warn('[InputHandler] autoFillCellBlock 실패:', err);
  }
  if (selection) {
    this.cursor.restoreCellSelection(selection);
    this.updateCellSelection();
  }
  return true;
}

/**
 * 셀 블록 PageUp/PageDown/Home/End — 같은 칸의 첫/마지막 줄, 같은 줄의 첫/마지막 칸으로.
 * 범위 확장 단계(F5 두 번)에서는 그쪽으로 블록을 넓힌다.
 */
export function jumpCellBlock(this: any, key: string): boolean {
  if (!['PageUp', 'PageDown', 'Home', 'End'].includes(key)) return false;
  const ctx = this.cursor.getCellTableContext();
  const focus = this.cursor.getCellSelectionFocus();
  if (!ctx || !focus) return false;
  let dims: { rowCount: number; colCount: number };
  try {
    dims = (ctx.cellPath?.length ?? 0) > 0
      ? this.wasm.getTableDimensionsByPath(ctx.sec, ctx.ppi, JSON.stringify(ctx.cellPath))
      : this.wasm.getTableDimensions(ctx.sec, ctx.ppi, ctx.ci);
  } catch { return false; }
  const dr = key === 'PageUp' ? -focus.row : key === 'PageDown' ? dims.rowCount - 1 - focus.row : 0;
  const dc = key === 'Home' ? -focus.col : key === 'End' ? dims.colCount - 1 - focus.col : 0;
  const phase = this.cursor.getCellSelectionPhase();
  if (phase === 2) this.cursor.expandCellSelection(dr, dc);
  else if (phase === 1) {
    // moveCellSelection 은 병합 셀을 건너뛰며 한 칸씩 간다 — 목표 줄/칸에 닿거나 멈출 때까지.
    const target = { row: focus.row + dr, col: focus.col + dc };
    for (let guard = 0; guard < dims.rowCount + dims.colCount; guard++) {
      const at = this.cursor.getCellSelectionFocus();
      if (!at || (dr !== 0 ? at.row === target.row : at.col === target.col)) break;
      this.cursor.moveCellSelection(Math.sign(dr), Math.sign(dc));
      const next = this.cursor.getCellSelectionFocus();
      if (!next || (next.row === at.row && next.col === at.col)) break;
      // 가로 이동이 줄을 넘어가면(표 끝 감기) 멈춘다.
      if (dc !== 0 && next.row !== at.row) {
        this.cursor.moveCellSelection(0, -Math.sign(dc));
        break;
      }
    }
    this.caret.hide();
  }
  this.updateCellSelection();
  return true;
}
