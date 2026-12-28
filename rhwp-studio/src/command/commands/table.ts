import type { CommandDef, CommandServices, EditorContext } from '../types';
import { TableCellPropsDialog } from '@/ui/table-cell-props-dialog';
import { TableCreateDialog } from '@/ui/table-create-dialog';
import type { TableCreateOptions } from '@/ui/table-create-dialog';
import { CellSplitDialog } from '@/ui/cell-split-dialog';
import { CellBorderBgDialog } from '@/ui/cell-border-bg-dialog';
import { FormulaDialog } from '@/ui/formula-dialog';
import {
  planBlockCalculation,
  preflightBlockCalculationJobs,
  type BlockCalculationCellState,
  type BlockCalculationFunction,
  type BlockCalculationJob,
} from '@/command/block-calculation-plan';
import {
  TableDeleteRowColumnDialog,
  TableInsertRowColumnDialog,
  type TableDeleteRowColumnMode,
  type TableInsertRowColumnMode,
} from '@/ui/table-row-column-dialog';
import { t } from '../../i18n/index.ts';
import { clampedCellAfterDelete } from '@/engine/table-cell-clamp';
import { positionInParentCell, withCellPathTarget } from '@/engine/cell-block-format';
import { isSameNestedTablePath } from '@/engine/table-bbox-cache';
import type { WasmBridge } from '@/core/wasm-bridge';
import type { CellPathEntry, DocumentPosition } from '@/core/types';
const inTable = (ctx: EditorContext) => ctx.inTable;
const inTableOrCellSelection = (ctx: EditorContext) => ctx.inTable || ctx.inCellSelectionMode;
const hasMultiCellSelection = (ctx: EditorContext) => ctx.hasMultiCellSelection;

type CellRange = { startRow: number; startCol: number; endRow: number; endCol: number };
type TableDimensions = { rowCount: number; colCount: number; cellCount: number };
type TableCellCommandContext = {
  ih: NonNullable<ReturnType<CommandServices['getInputHandler']>>;
  pos: ReturnType<NonNullable<ReturnType<CommandServices['getInputHandler']>>['getCursorPosition']>;
  cellInfo: ReturnType<CommandServices['wasm']['getCellInfo']>;
};

function safeTableOp(fn: () => void, label: string): boolean {
  try {
    fn();
    return true;
  } catch (error) {
    console.error(`[table] ${label} 실패:`, error);
    return false;
  }
}

/** 블록 계산이 다루는 표. `basePath` 마지막 항목의 표가 대상이라 표 안의 표도 같은 길로 읽고 쓴다. */
type BlockCalculationTable = { sec: number; ppi: number; basePath: CellPathEntry[] };

function blockCellPathJson(table: BlockCalculationTable, cellIndex: number, cellParaIndex = 0): string {
  return JSON.stringify(table.basePath.map((entry, i) => (
    i === table.basePath.length - 1 ? { ...entry, cellIndex, cellParaIndex } : entry
  )));
}

function isTableCellEmpty(
  wasm: CommandServices['wasm'],
  table: BlockCalculationTable,
  cellIdx: number,
): boolean {
  const paragraphCount = wasm.getCellParagraphCountByPath(table.sec, table.ppi, blockCellPathJson(table, cellIdx));
  for (let cellParaIdx = 0; cellParaIdx < paragraphCount; cellParaIdx += 1) {
    if (wasm.getCellParagraphLengthByPath(
      table.sec, table.ppi, blockCellPathJson(table, cellIdx, cellParaIdx),
    ) > 0) return false;
  }
  return true;
}

type CalculationCell = BlockCalculationCellState & { cellIdx: number };

function selectedBlockCalculationCells(
  wasm: CommandServices['wasm'],
  table: BlockCalculationTable,
  range: CellRange,
  dims: TableDimensions,
): CalculationCell[][] | null {
  if (range.startRow < 0 || range.startCol < 0 ||
      range.endRow >= dims.rowCount || range.endCol >= dims.colCount) return null;

  const byCoordinate = new Map<string, {
    cellIdx: number;
    rowSpan: number;
    colSpan: number;
  }>();
  for (let cellIdx = 0; cellIdx < dims.cellCount; cellIdx += 1) {
    const info = wasm.getCellInfoByPath(table.sec, table.ppi, blockCellPathJson(table, cellIdx));
    if (!isCellInRange(info, range)) continue;
    const key = `${info.row}:${info.col}`;
    if (byCoordinate.has(key)) return null;
    byCoordinate.set(key, {
      cellIdx,
      rowSpan: info.rowSpan,
      colSpan: info.colSpan,
    });
  }

  const cells: CalculationCell[][] = [];
  for (let row = range.startRow; row <= range.endRow; row += 1) {
    const cellRow: CalculationCell[] = [];
    for (let col = range.startCol; col <= range.endCol; col += 1) {
      const cell = byCoordinate.get(`${row}:${col}`);
      // 병합 셀이 덮은 비-anchor 좌표도 여기서 빠지므로 fail-closed한다.
      if (!cell) return null;
      cellRow.push({
        cellIdx: cell.cellIdx,
        empty: isTableCellEmpty(wasm, table, cell.cellIdx),
        rowSpan: cell.rowSpan,
        colSpan: cell.colSpan,
      });
    }
    cells.push(cellRow);
  }
  return cells;
}

function hasNonRectangularCellSelection(ih: ReturnType<CommandServices['getInputHandler']>): boolean {
  return Boolean(ih?.isInCellSelectionMode?.() && ih.hasExcludedCellSelection?.());
}

function isTransposeTargetOverflowError(err: unknown): boolean {
  const message = err instanceof Error ? err.message : String(err);
  return message.includes('표 크기') && message.includes('초과');
}

function isCellInRange(cell: { row: number; col: number }, range: CellRange): boolean {
  return cell.row >= range.startRow && cell.row <= range.endRow &&
    cell.col >= range.startCol && cell.col <= range.endCol;
}

function stub(id: string, label: string, icon?: string, shortcut?: string): CommandDef {
  return {
    id,
    label,
    icon,
    shortcutLabel: shortcut,
    canExecute: inTable,
    execute() { /* TODO: 후속 타스크에서 구현 */ },
  };
}

function blockCalcCommand(
  id: string,
  labelKey: string,
  func: BlockCalculationFunction,
  shortcut: string,
): CommandDef {
  return {
    id,
    get label() { return t(labelKey); },
    shortcutLabel: shortcut,
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      try {
        const tableContext = ih.getCellTableContext();
        const range = ih.getSelectedCellRange();
        if (!tableContext || !range || !ih.isInCellSelectionMode()) return;
        if (ih.hasExcludedCellSelection()) return;

        const { sec, ppi, ci, cellPath } = tableContext;
        const table: BlockCalculationTable = {
          sec,
          ppi,
          basePath: cellPath?.length ? cellPath : [{ controlIndex: ci, cellIndex: 0, cellParaIndex: 0 }],
        };
        const tablePathJson = blockCellPathJson(table, 0);
        const dims = services.wasm.getTableDimensionsByPath(sec, ppi, tablePathJson);
        const cells = selectedBlockCalculationCells(services.wasm, table, range, dims);
        if (!cells) return;
        const plan = planBlockCalculation({
          range,
          cells,
          functionName: func,
          hasExcludedCells: false,
        });
        if (!plan) return;
        // 편집 가능한 칸에서 시작한 블록에도 보호된 결과 칸이 섞일 수 있다.
        // 결과 하나라도 쓸 수 없으면 계산 전에 전체 작업을 중단한다.
        for (const { targetRow, targetCol } of plan.jobs) {
          const { cellIdx } = cells[targetRow - range.startRow][targetCol - range.startCol];
          if (services.wasm.getCellPropertiesByPath(sec, ppi, tablePathJson, cellIdx).cellProtect) return;
        }

        const evaluate = (
          wasm: CommandServices['wasm'],
          job: BlockCalculationJob,
          writeResult: boolean,
        ): { ok: boolean } => JSON.parse(wasm.evaluateTableFormulaByPath(
          sec, ppi, tablePathJson, job.targetRow, job.targetCol, job.formula, writeResult,
        ));
        const preflightOk = preflightBlockCalculationJobs(
          plan.jobs,
          (job, writeResult) => evaluate(services.wasm, job, writeResult),
        );
        if (!preflightOk) return;

        // 모든 결과를 먼저 dry-run한 뒤 하나의 snapshot에서 기록한다. write 중 예외가 나면
        // SnapshotCommand가 before snapshot으로 전체 rollback한다.
        safeTableOp(() => ih.executeOperation({
          kind: 'snapshot',
          operationType: 'tableBlockCalc',
          operation: (wasm) => {
            for (const job of plan.jobs) {
              const result = evaluate(wasm, job, true);
              if (!result.ok) throw new Error(`블록 계산 쓰기 실패: ${job.formula}`);
            }
            return pos;
          },
        }), '블록 계산');
      } catch (err) {
        console.warn(`[${id}] 블록 계산 실패:`, err);
      }
    },
  };
}

function isNestedPath(cellPath?: CellPathEntry[]): cellPath is CellPathEntry[] {
  return (cellPath?.length ?? 0) > 1;
}

function cellInfoForPosition(
  wasm: CommandServices['wasm'],
  pos: DocumentPosition,
): ReturnType<CommandServices['wasm']['getCellInfo']> {
  if (isNestedPath(pos.cellPath)) {
    return wasm.getCellInfoByPath(pos.sectionIndex, pos.parentParaIndex!, JSON.stringify(pos.cellPath));
  }
  return wasm.getCellInfo(
    pos.sectionIndex,
    pos.parentParaIndex!,
    pos.controlIndex!,
    pos.cellIndex!,
  );
}

function openFormulaDialog(services: Parameters<CommandDef['execute']>[0]): void {
  const ih = services.getInputHandler();
  if (!ih) return;
  const pos = ih.getCursorPosition();
  if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
  const dialog = new FormulaDialog(services.wasm, services.eventBus, {
    sec: pos.sectionIndex,
    ppi: pos.parentParaIndex,
    cellPath: pos.cellPath?.length
      ? pos.cellPath
      : [{ controlIndex: pos.controlIndex, cellIndex: pos.cellIndex, cellParaIndex: 0 }],
  }, services);
  dialog.show();
}

function currentTableCellContext(services: CommandServices): TableCellCommandContext | null {
  const ih = services.getInputHandler();
  if (!ih) return null;
  const pos = ih.getCursorPosition();
  if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return null;
  const cellInfo = cellInfoForPosition(services.wasm, pos);
  return { ih, pos, cellInfo };
}

function restoreEditorFocus(ih: TableCellCommandContext['ih']): void {
  const textarea = (ih as unknown as { textarea?: HTMLTextAreaElement }).textarea;
  textarea?.focus();
}

function applyTableInsertRowColumn(
  services: CommandServices,
  mode: TableInsertRowColumnMode,
  count: number,
): void {
  const ctx = currentTableCellContext(services);
  if (!ctx) return;
  const { ih, pos, cellInfo } = ctx;
  const nested = isNestedPath(pos.cellPath);
  safeTableOp(() => ih.executeOperation({
    kind: 'snapshot',
    operationType: mode.startsWith('row') ? 'insertTableRow' : 'insertTableColumn',
    operation: (wasm) => {
      for (let i = 0; i < count; i += 1) {
        switch (mode) {
          case 'row-above':
            if (nested) wasm.insertTableRowByPath(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, cellInfo.row, false);
            else wasm.insertTableRow(pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!, cellInfo.row, false);
            break;
          case 'row-below':
            if (nested) wasm.insertTableRowByPath(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, cellInfo.row, true);
            else wasm.insertTableRow(pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!, cellInfo.row, true);
            break;
          case 'col-left':
            if (nested) wasm.insertTableColumnByPath(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, cellInfo.col, false);
            else wasm.insertTableColumn(pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!, cellInfo.col, false);
            break;
          case 'col-right':
            if (nested) wasm.insertTableColumnByPath(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, cellInfo.col, true);
            else wasm.insertTableColumn(pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!, cellInfo.col, true);
            break;
        }
      }
      return pos;
    },
  }), '줄/칸 추가');
  restoreEditorFocus(ih);
}


function applyTableDeleteRowColumn(
  services: CommandServices,
  mode: TableDeleteRowColumnMode,
): void {
  const ctx = currentTableCellContext(services);
  if (!ctx) return;
  const { ih, pos, cellInfo } = ctx;
  const nested = isNestedPath(pos.cellPath);
  const deleted = safeTableOp(() => ih.executeOperation({
    kind: 'snapshot',
    operationType: mode === 'row' ? 'deleteTableRow' : 'deleteTableColumn',
    operation: (wasm) => {
      const res = mode === 'row'
        ? (nested
            ? wasm.deleteTableRowByPath(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, cellInfo.row)
            : wasm.deleteTableRow(pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!, cellInfo.row))
        : (nested
            ? wasm.deleteTableColumnByPath(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, cellInfo.col)
            : wasm.deleteTableColumn(pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!, cellInfo.col));
      if (!res.ok) return pos;
      // 삭제 후 셀 수가 줄면 기존 cellIndex가 범위를 벗어날 수 있어 보정한다 (#1483).
      const corrected = clampedCellAfterDelete(
        wasm, pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!,
        cellInfo.row, cellInfo.col, res.rowCount, res.colCount,
        pos.cellPath,
      );
      if (!corrected) {
        // 표 소멸 → 표 밖 본문(중첩 표는 부모 칸) 위치로 폴백.
        return nested
          ? positionInParentCell(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, pos.isTextBox)
          : { sectionIndex: pos.sectionIndex, paragraphIndex: pos.parentParaIndex ?? 0, charOffset: 0 };
      }
      return { ...pos, charOffset: 0, ...corrected };
    },
  }), '줄/칸 지우기');
  // 셀 선택 표시는 DOM 오버레이라 구조가 바뀌어도 스스로 사라지지 않는다.
  if (deleted) ih.exitCellSelectionMode();
  restoreEditorFocus(ih);
}

/**
 * [#8262] 캐럿이 있는 칸 안에 표를 만들고, 캐럿을 안쪽 표 첫 칸에 둔다.
 * 깊이 1 칸은 `cellPath` 가 없을 수 있어 평면 필드로 경로를 만든다.
 */
function createTableInCell(
  wasm: WasmBridge,
  pos: DocumentPosition,
  rows: number,
  cols: number,
  options?: TableCreateOptions,
): DocumentPosition {
  const cellPath: CellPathEntry[] = pos.cellPath?.length
    ? pos.cellPath
    : [{ controlIndex: pos.controlIndex!, cellIndex: pos.cellIndex!, cellParaIndex: pos.cellParaIndex! }];
  const result = wasm.createTableInCellByPath(pos.sectionIndex, pos.parentParaIndex!, cellPath, pos.charOffset, {
    rowCount: rows,
    colCount: cols,
    ...(options?.colWidths ? { colWidths: options.colWidths } : {}),
    ...(options?.rowHeights ? { rowHeights: options.rowHeights } : {}),
  });
  if (!result.ok) return pos;
  const [outer] = result.cellPath;
  return {
    sectionIndex: pos.sectionIndex,
    paragraphIndex: pos.paragraphIndex,
    charOffset: 0,
    parentParaIndex: pos.parentParaIndex,
    controlIndex: outer.controlIndex,
    cellIndex: outer.cellIndex,
    cellParaIndex: outer.cellParaIndex,
    cellPath: result.cellPath,
  };
}

function equalizeSelectedCellBlock(services: CommandServices, axis: 'width' | 'height'): void {
  const ih = services.getInputHandler();
  if (!ih) return;
  const selection = ih.getResolvedCellSelection();
  const ctx = ih.getCellTableContext();
  if (!selection || selection.cellIndices.length < 2 || !ctx || hasNonRectangularCellSelection(ih)) return;
  const { range } = selection;
  const { sec, ppi, ci, cellPath } = ctx;
  const cursor = ih.getCursorPosition();
  const nested = isNestedPath(cellPath);
  const sameTable = cursor.sectionIndex === sec && cursor.parentParaIndex === ppi
    && cursor.controlIndex === ci
    && (nested ? isSameNestedTablePath(cellPath, cursor.cellPath) : !isNestedPath(cursor.cellPath));
  const cursorCell = cursor.cellPath?.at(-1)?.cellIndex ?? cursor.cellIndex;
  const keepCursor = sameTable && cursorCell !== undefined && selection.cellIndices.includes(cursorCell);
  const oldCell = keepCursor ? cursorCell! : selection.cellIndices[0];
  const paraIndex = keepCursor ? cursor.cellPath?.at(-1)?.cellParaIndex ?? cursor.cellParaIndex ?? 0 : 0;
  let changed = false;
  const succeeded = safeTableOp(() => ih.executeOperation({
    kind: 'snapshot',
    operationType: 'equalizeTableCellSizes',
    operation: (wasm) => {
      const { startRow, startCol, endRow, endCol } = range;
      const result = nested
        ? wasm.equalizeTableCellSizesByPath(sec, ppi, cellPath!, startRow, startCol, endRow, endCol, axis)
        : wasm.equalizeTableCellSizes(sec, ppi, ci, startRow, startCol, endRow, endCol, axis);
      if (!result.ok) throw new Error('셀 크기를 같게 맞출 수 없습니다.');
      if (!result.changed) return null;
      const cellIndex = result.cellMap[oldCell];
      const targetPath = cellPath && withCellPathTarget(cellPath, cellIndex, paraIndex);
      changed = true;
      return {
        sectionIndex: sec, parentParaIndex: ppi, controlIndex: ci,
        paragraphIndex: paraIndex, charOffset: keepCursor ? cursor.charOffset : 0,
        cellIndex: targetPath?.[0].cellIndex ?? cellIndex,
        cellParaIndex: targetPath?.[0].cellParaIndex ?? paraIndex,
        cellPath: targetPath,
        ...(nested && cursor.isTextBox ? { isTextBox: true } : {}),
      };
    },
  }), '셀 크기를 같게 맞추기');
  if (succeeded && changed) ih.exitCellSelectionMode();
}

export const tableCommands: CommandDef[] = [
  { id: 'table:create', get label() { return t('command.table.create.label'); }, icon: 'icon-table',
    shortcutLabel: 'Ctrl+M,T',
    opensDialog: true,
    // [#8262] 표 칸 안에서도 만든다(깊이 무관). 글상자 안은 아직 받지 않는다.
    canExecute: (ctx) => ctx.hasDocument,
    execute(services, params) {
      const ih = services.getInputHandler();
      if (!ih) return;
      if (ih.isInSeparateCaretSpace?.() || (ih as any).cursor?.isInHeaderFooter?.() || (ih as any).cursor?.isInFootnote?.()) return;
      const pos = ih.getCursorPosition();
      if (pos.isTextBox) return;
      const inCell = pos.parentParaIndex !== undefined;
      const dialog = new TableCreateDialog();
      dialog.inlineOnly = inCell;
      dialog.onApply = (rows, cols, options?: TableCreateOptions) => {
        const ih2 = services.getInputHandler();
        if (!ih2) return;
        if (ih2.isInSeparateCaretSpace?.() || (ih2 as any).cursor?.isInHeaderFooter?.() || (ih2 as any).cursor?.isInFootnote?.()) return;
        safeTableOp(() => ih2.executeOperation({
          kind: 'snapshot',
          operationType: 'createTable',
          operation: (wasm) => {
            if (inCell) return createTableInCell(wasm, pos, rows, cols, options);
            const result = options
              ? wasm.createTableEx({
                  sectionIdx: pos.sectionIndex,
                  paraIdx: pos.paragraphIndex,
                  charOffset: pos.charOffset,
                  rowCount: rows,
                  colCount: cols,
                  ...options,
                })
              : wasm.createTable(pos.sectionIndex, pos.paragraphIndex, pos.charOffset, rows, cols);
            if (result.ok) {
              return {
                sectionIndex: pos.sectionIndex,
                paragraphIndex: 0,
                charOffset: 0,
                parentParaIndex: result.paraIdx,
                controlIndex: result.controlIdx,
                cellIndex: 0,
                cellParaIndex: 0,
                cellPath: [{ controlIndex: result.controlIdx, cellIndex: 0, cellParaIndex: 0 }],
              };
            }
            return pos;
          },
        }), '표 만들기');
        // 대화상자 닫힘 후 편집 포커스 복원 — textarea 에 keydown 이 바인딩되어
        // 있어, 복원하지 않으면 직후 F5 등이 브라우저 기본동작으로 빠진다 (#1140)
        (ih2 as any).textarea?.focus();
      };
      dialog.show(params?.anchorEl as HTMLElement | undefined);
    },
  },
  {
    id: 'table:cell-props',
    opensDialog: true,
    get label() { return t('command.table.cellProps.label'); },
    shortcutLabel: 'P',
    canExecute: (ctx) => ctx.inTable || ctx.inCellSelectionMode || ctx.inTableObjectSelection,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      if (ih.isInTableObjectSelection()) {
        const ref = ih.getSelectedTableRef();
        if (!ref) return;
        const tableCtx = { sec: ref.sec, ppi: ref.ppi, ci: ref.ci, cellPath: ref.cellPath };
        const dialog = new TableCellPropsDialog(services.wasm, services.eventBus, tableCtx, 0, 'table', services);
        dialog.show();
        return;
      }

      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      const tableCtx = { sec: pos.sectionIndex, ppi: pos.parentParaIndex, ci: pos.controlIndex, cellPath: pos.cellPath };
      const dialog = new TableCellPropsDialog(services.wasm, services.eventBus, tableCtx, pos.cellIndex, 'cell', services);
      dialog.show();
    },
  },
  {
    id: 'table:border-each',
    opensDialog: true,
    get label() { return t('command.table.borderEach.registryLabel'); },
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      const cellPath = ih.isInCellSelectionMode?.() ? ih.getCellTableContext?.()?.cellPath ?? pos.cellPath : pos.cellPath;
      const tableCtx = { sec: pos.sectionIndex, ppi: pos.parentParaIndex, ci: pos.controlIndex, cellPath };
      const selectionRange = ih.isInCellSelectionMode?.() ? ih.getSelectedCellRange?.() ?? null : null;
      const dialog = new CellBorderBgDialog(
        services.wasm,
        services.eventBus,
        tableCtx,
        pos.cellIndex,
        'each',
        selectionRange,
        services,
      );
      dialog.show();
    },
  },
  {
    id: 'table:border-one',
    opensDialog: true,
    get label() { return t('command.table.borderOne.registryLabel'); },
    canExecute: hasMultiCellSelection,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      if (!ih.hasMultiCellSelection()) return;
      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      const cellPath = ih.getCellTableContext?.()?.cellPath ?? pos.cellPath;
      const tableCtx = { sec: pos.sectionIndex, ppi: pos.parentParaIndex, ci: pos.controlIndex, cellPath };
      const dialog = new CellBorderBgDialog(
        services.wasm,
        services.eventBus,
        tableCtx,
        pos.cellIndex,
        'asOne',
        ih.getSelectedCellRange(),
        services,
      );
      dialog.show();
    },
  },
  {
    id: 'table:insert-row-col',
    opensDialog: true,
    get label() { return t('command.table.insertRowCol.label'); },
    shortcutLabel: 'Alt+Enter',
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const dialog = new TableInsertRowColumnDialog();
      dialog.onApply = ({ mode, count }) => applyTableInsertRowColumn(services, mode, count);
      dialog.afterClose = () => restoreEditorFocus(ih);
      dialog.show();
    },
  },
  {
    id: 'table:delete-row-col',
    opensDialog: true,
    get label() { return t('command.table.deleteRowCol.label'); },
    shortcutLabel: 'Alt+Delete',
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const dialog = new TableDeleteRowColumnDialog();
      dialog.onApply = ({ mode }) => applyTableDeleteRowColumn(services, mode);
      dialog.afterClose = () => restoreEditorFocus(ih);
      dialog.show();
    },
  },
  {
    id: 'table:insert-row-above',
    get label() { return t('command.table.insertRowAbove.registryLabel'); },
    canExecute: inTable,
    execute(services) {
      applyTableInsertRowColumn(services, 'row-above', 1);
    },
  },
  {
    id: 'table:insert-row-below',
    get label() { return t('command.table.insertRowBelow.registryLabel'); },
    canExecute: inTable,
    execute(services) {
      applyTableInsertRowColumn(services, 'row-below', 1);
    },
  },
  {
    id: 'table:insert-col-left',
    get label() { return t('command.table.insertColLeft.registryLabel'); },
    canExecute: inTable,
    execute(services) {
      applyTableInsertRowColumn(services, 'col-left', 1);
    },
  },
  {
    id: 'table:insert-col-right',
    get label() { return t('command.table.insertColRight.registryLabel'); },
    canExecute: inTable,
    execute(services) {
      applyTableInsertRowColumn(services, 'col-right', 1);
    },
  },
  {
    id: 'table:delete-row',
    get label() { return t('command.table.deleteRow.registryLabel'); },
    canExecute: inTable,
    execute(services) {
      applyTableDeleteRowColumn(services, 'row');
    },
  },
  {
    id: 'table:delete-col',
    get label() { return t('command.table.deleteCol.registryLabel'); },
    canExecute: inTable,
    execute(services) {
      applyTableDeleteRowColumn(services, 'col');
    },
  },
  {
    id: 'table:cell-split',
    opensDialog: true,
    get label() { return t('command.table.cellSplit.label'); },
    shortcutLabel: 'S',
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;

      // F5 셀 선택 모드: 범위 선택 여부 확인
      const selection = ih.getResolvedCellSelection();
      const range = selection?.range;
      const tableCtx = selection ? ih.getCellTableContext() : null;
      if (selection && (!tableCtx || !selection.cellIndices.length || hasNonRectangularCellSelection(ih))) return;
      const { sec, ppi, ci, cellPath } = tableCtx ?? {
        sec: pos.sectionIndex, ppi: pos.parentParaIndex, ci: pos.controlIndex, cellPath: pos.cellPath,
      };
      const isMultiCell = (selection?.cellIndices.length ?? 0) > 1;
      const cellInfo = selection
        ? selection.cells[selection.cellIndices[0]]
        : cellInfoForPosition(services.wasm, pos);
      const isMerged = !isMultiCell && (cellInfo.rowSpan > 1 || cellInfo.colSpan > 1);

      const dialog = new CellSplitDialog(isMerged);
      dialog.onApply = (nRows, mCols, equalHeight, mergeFirst) => {
        const ih2 = services.getInputHandler();
        if (!ih2) return;
        safeTableOp(() => ih2.executeOperation({
          kind: 'snapshot',
          operationType: 'splitTableCell',
          operation: (wasm) => {
            if (isMultiCell && range) {
              if (isNestedPath(cellPath)) {
                wasm.splitTableCellsInRangeByPath(
                  sec, ppi, cellPath,
                  range.startRow, range.startCol, range.endRow, range.endCol,
                  nRows, mCols, equalHeight,
                );
              } else {
                wasm.splitTableCellsInRange(
                  sec, ppi, ci,
                  range.startRow, range.startCol, range.endRow, range.endCol,
                  nRows, mCols, equalHeight,
                );
              }
            } else if (isNestedPath(cellPath)) {
              wasm.splitTableCellIntoByPath(
                sec, ppi, cellPath,
                cellInfo.row, cellInfo.col,
                nRows, mCols, equalHeight, mergeFirst,
              );
            } else {
              wasm.splitTableCellInto(
                sec, ppi, ci,
                cellInfo.row, cellInfo.col,
                nRows, mCols, equalHeight, mergeFirst,
              );
            }
            return pos;
          },
        }), '셀 나누기');
        if (isMultiCell) ih2.exitCellSelectionMode?.();
        // 대화상자 닫힘 후 편집 포커스 복원 (#1140 — 표 만들기와 동일 결함)
        (ih2 as any).textarea?.focus();
      };
      dialog.show();
    },
  },
  {
    id: 'table:cell-merge',
    get label() { return t('command.table.cellMerge.label'); },
    shortcutLabel: 'M',
    canExecute: (ctx) => ctx.inCellSelectionMode,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const selection = ih.getResolvedCellSelection();
      const tableCtx = ih.getCellTableContext();
      if (!selection || selection.cellIndices.length < 2 || !tableCtx ||
          hasNonRectangularCellSelection(ih)) return;
      const { range } = selection;
      const { sec, ppi, ci, cellPath } = tableCtx;
      const nestedPath = isNestedPath(cellPath) ? cellPath : undefined;
      const cursor = ih.getCursorPosition();
      let merged = false;
      const succeeded = safeTableOp(() => ih.executeOperation({
        kind: 'snapshot',
        operationType: 'mergeTableCells',
        operation: (wasm) => {
          const sameTable = cursor.cellIndex !== undefined && cursor.sectionIndex === sec &&
            cursor.parentParaIndex === ppi && cursor.controlIndex === ci &&
            (nestedPath ? isSameNestedTablePath(nestedPath, cursor.cellPath) : !isNestedPath(cursor.cellPath));
          const currentCell = sameTable ? cellInfoForPosition(wasm, cursor) : undefined;
          const keepsCaret = currentCell?.row === range.startRow && currentCell.col === range.startCol;
          const cellParaIndex = keepsCaret ? cursor.cellPath?.at(-1)?.cellParaIndex ?? cursor.cellParaIndex ?? 0 : 0;
          const { startRow, startCol, endRow, endCol } = range;
          const result = nestedPath
            ? wasm.mergeTableCellsByPath(sec, ppi, nestedPath, startRow, startCol, endRow, endCol)
            : wasm.mergeTableCells(sec, ppi, ci, startRow, startCol, endRow, endCol);
          if (!result.ok) throw new Error('? ??? ??');
          for (let cellIndex = 0; cellIndex < result.cellCount; cellIndex++) {
            const targetPath = cellPath && withCellPathTarget(cellPath, cellIndex, cellParaIndex);
            const cell = nestedPath
              ? wasm.getCellInfoByPath(sec, ppi, JSON.stringify(targetPath))
              : wasm.getCellInfo(sec, ppi, ci, cellIndex);
            if (cell.row !== startRow || cell.col !== startCol) continue;
            merged = true;
            return {
              sectionIndex: sec, parentParaIndex: ppi, controlIndex: ci,
              paragraphIndex: cellParaIndex, charOffset: keepsCaret ? cursor.charOffset : 0,
              cellIndex: targetPath?.[0].cellIndex ?? cellIndex,
              cellParaIndex: targetPath?.[0].cellParaIndex ?? cellParaIndex,
              cellPath: targetPath,
              ...(nestedPath && cursor.isTextBox ? { isTextBox: true } : {}),
            };
          }
          throw new Error('??? ?? ?? ? ????.');
        },
      }), '셀 합치기');
      if (succeeded && merged) ih.exitCellSelectionMode();
    },
  },
  {
    id: 'table:transpose-copy',
    get label() { return t('command.table.transposeCopy.label'); },
    canExecute: (ctx) => ctx.inCellSelectionMode,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const range = ih.getSelectedCellRange?.();
      const tableCtx = ih.getCellTableContext?.();
      if (!range || !tableCtx) return;
      if (hasNonRectangularCellSelection(ih)) return;
      if (tableCtx.cellPath && tableCtx.cellPath.length > 1) return;

      safeTableOp(() => {
        services.wasm.copyTableCellsTransposed(
          tableCtx.sec,
          tableCtx.ppi,
          tableCtx.ci,
          range.startRow,
          range.startCol,
          range.endRow,
          range.endCol,
        );
      }, '행/열 바꿈 복사');
      restoreEditorFocus(ih);
    },
  },
  {
    id: 'table:transpose-paste',
    get label() { return t('command.table.transposePaste.label'); },
    canExecute: (ctx) => ctx.hasDocument && ctx.hasTableTransposeClipboard,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if ((pos.cellPath?.length ?? 0) > 1) return;

      safeTableOp(() => ih.executeOperation({
        kind: 'snapshot',
        operationType: 'pasteTableCellsTransposed',
        operation: (wasm) => {
          const pasteAsNewTable = (sectionIndex: number, paragraphIndex: number, charOffset: number) => {
            const result = wasm.pasteTableCellsTransposedAsTable(
              sectionIndex,
              paragraphIndex,
              charOffset,
            );
            if (result.ok && result.paraIdx !== undefined && result.controlIdx !== undefined) {
              return {
                sectionIndex,
                paragraphIndex: 0,
                charOffset: 0,
                parentParaIndex: result.paraIdx,
                controlIndex: result.controlIdx,
                cellIndex: 0,
                cellParaIndex: 0,
              };
            }
            return pos;
          };

          const selectionTableCtx = ih.isInCellSelectionMode?.() ? ih.getCellTableContext?.() : null;
          if (selectionTableCtx) {
            if ((selectionTableCtx.cellPath?.length ?? 0) > 1) return pos;
            const range = ih.getSelectedCellRange?.();
            const dims = wasm.getTableDimensions(
              selectionTableCtx.sec,
              selectionTableCtx.ppi,
              selectionTableCtx.ci,
            );
            const isWholeTable = range
              && range.startRow === 0
              && range.startCol === 0
              && range.endRow === dims.rowCount - 1
              && range.endCol === dims.colCount - 1;
            if (isWholeTable) {
              wasm.transposeTableCellsInPlace(
                selectionTableCtx.sec,
                selectionTableCtx.ppi,
                selectionTableCtx.ci,
              );
              return {
                sectionIndex: selectionTableCtx.sec,
                paragraphIndex: 0,
                charOffset: 0,
                parentParaIndex: selectionTableCtx.ppi,
                controlIndex: selectionTableCtx.ci,
                cellIndex: 0,
                cellParaIndex: 0,
              };
            }
            if (range) {
              try {
                wasm.pasteTableCellsTransposed(
                  selectionTableCtx.sec,
                  selectionTableCtx.ppi,
                  selectionTableCtx.ci,
                  range.startRow,
                  range.startCol,
                );
                return {
                  sectionIndex: selectionTableCtx.sec,
                  paragraphIndex: 0,
                  charOffset: 0,
                  parentParaIndex: selectionTableCtx.ppi,
                  controlIndex: selectionTableCtx.ci,
                  cellIndex: 0,
                  cellParaIndex: 0,
                };
              } catch (err) {
                if (!isTransposeTargetOverflowError(err)) throw err;
              }
            }
            return pasteAsNewTable(selectionTableCtx.sec, selectionTableCtx.ppi, 0);
          }

          if (pos.parentParaIndex !== undefined && pos.controlIndex !== undefined && pos.cellIndex !== undefined) {
            const cellInfo = services.wasm.getCellInfo(
              pos.sectionIndex,
              pos.parentParaIndex,
              pos.controlIndex,
              pos.cellIndex,
            );
            try {
              wasm.pasteTableCellsTransposed(
                pos.sectionIndex,
                pos.parentParaIndex,
                pos.controlIndex,
                cellInfo.row,
                cellInfo.col,
              );
            } catch (err) {
              if (!isTransposeTargetOverflowError(err)) throw err;
              return pasteAsNewTable(pos.sectionIndex, pos.parentParaIndex, 0);
            }
            return pos;
          }

          return pasteAsNewTable(pos.sectionIndex, pos.paragraphIndex, pos.charOffset);
        },
      }), '행/열 바꿈 붙여넣기');
      restoreEditorFocus(ih);
    },
  },
  {
    id: 'table:split',
    get label() { return t('command.table.split.registryLabel'); },
    shortcutLabel: 'Ctrl+M,A',
    canExecute: (ctx) => ctx.inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if (pos?.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      // 중첩 표(cellPath 깊이 2+)는 경로판으로 그 안쪽 표를 나눈다.
      const nestedPath = isNestedPath(pos.cellPath) ? pos.cellPath : undefined;
      const { sectionIndex: sec, parentParaIndex: ppi, controlIndex: ci, cellIndex } = pos;
      safeTableOp(() => {
        // Rust 쪽에서도 첫 행을 거부하지만, snapshot 을 뜬 뒤 실패하면 빈 undo
        // 항목이 남으므로 확정 실패는 executeOperation 전에 걸러낸다.
        const info = cellInfoForPosition(services.wasm, pos);
        if (info.row === 0) {
          console.warn('[table:split] 첫 번째 줄에서는 표 나누기를 할 수 없습니다.');
          return;
        }
        ih.executeOperation({
          kind: 'snapshot',
          operationType: 'splitTable',
          operation: (wasm) => {
            if (nestedPath) {
              // 뒤 표는 같은 바깥 칸의 backCellParaIdx 문단에 놓인다. 커서 셀은 뒤 표로
              // 옮겨지므로 앞 표 셀 수를 빼서 뒤 표 셀 번호를 구한다(평면과 같은 규칙).
              const res = wasm.splitTableByPath(sec, ppi, nestedPath, info.row);
              const frontCells = wasm.getTableDimensionsByPath(sec, ppi, JSON.stringify(nestedPath)).cellCount;
              const parent = nestedPath[nestedPath.length - 2];
              const cellPath: CellPathEntry[] = [
                ...nestedPath.slice(0, -2),
                { ...parent, cellParaIndex: res.backCellParaIdx },
                { controlIndex: 0, cellIndex: Math.max(0, nestedPath[nestedPath.length - 1].cellIndex - frontCells), cellParaIndex: 0 },
              ];
              return {
                sectionIndex: sec,
                paragraphIndex: 0,
                charOffset: 0,
                parentParaIndex: ppi,
                controlIndex: ci,
                cellIndex: cellPath[0].cellIndex,
                cellParaIndex: cellPath[0].cellParaIndex,
                cellPath,
                ...(pos.isTextBox ? { isTextBox: true } : {}),
              };
            }
            // 커서 셀(row >= 분할행)은 예외 없이 뒤 표로 옮겨지므로, 작업 전
            // 위치를 그대로 반환하면 앞 표의 범위 밖 cellIndex 가 된다
            // (redo 시에도 같은 무효 위치로 복원). 뒤 표 기준으로 재계산한다.
            const res = wasm.splitTable(sec, ppi, ci, info.row);
            const frontCells = wasm.getTableDimensions(sec, ppi, ci).cellCount;
            return {
              sectionIndex: sec,
              paragraphIndex: 0,
              charOffset: 0,
              parentParaIndex: res.backParaIdx,
              controlIndex: 0,
              cellIndex: Math.max(0, cellIndex - frontCells),
              cellParaIndex: 0,
            };
          },
        });
      }, '표 나누기');
    },
  },
  {
    // 한컴 용어는 '붙이기'(attach)지만 의미는 다음 표와의 행 병합이라
    // WASM API 는 mergeTableWithNext, 이벤트는 TablesMerged 를 쓴다.
    id: 'table:attach',
    get label() { return t('command.table.attach.registryLabel'); },
    shortcutLabel: 'Ctrl+M,Z',
    canExecute: (ctx) => ctx.inTable || ctx.inTableObjectSelection,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      // 셀 컨텍스트가 필요 없는 명령이라 표 객체 선택 상태도 지원한다
      // (table:delete 와 같은 패턴 — 테두리 클릭 진입 시 커서는 셀 밖이다).
      // 중첩 표(cellPath 깊이 2+)는 경로판으로 그 안쪽 표에 같은 칸의 다음 표를 붙인다.
      let sec: number, ppi: number, ci: number;
      let nestedPath: CellPathEntry[] | undefined;
      const ref = ih.getSelectedTableRef();
      if (ref) {
        if (isNestedPath(ref.cellPath)) nestedPath = ref.cellPath;
        sec = ref.sec; ppi = ref.ppi; ci = ref.ci;
      } else {
        const pos = ih.getCursorPosition();
        if (pos?.parentParaIndex === undefined || pos.controlIndex === undefined) return;
        if (isNestedPath(pos.cellPath)) nestedPath = pos.cellPath;
        sec = pos.sectionIndex; ppi = pos.parentParaIndex; ci = pos.controlIndex;
      }
      safeTableOp(() => {
        ih.executeOperation({
          kind: 'snapshot',
          operationType: 'mergeTableWithNext',
          operation: (wasm) => {
            if (nestedPath) wasm.mergeTableWithNextByPath(sec, ppi, nestedPath);
            else wasm.mergeTableWithNext(sec, ppi, ci);
            return ih.getCursorPosition()!;
          },
        });
      }, '표 붙이기');
    },
  },
  {
    id: 'table:delete',
    get label() { return t('command.table.delete.registryLabel'); },
    canExecute: (ctx) => ctx.inTable || ctx.inTableObjectSelection,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      const ref = ih.getSelectedTableRef();
      if (ref) {
        const nested = isNestedPath(ref.cellPath);
        safeTableOp(() => ih.executeOperation({
          kind: 'snapshot',
          operationType: 'deleteTable',
          operation: (wasm) => {
            if (nested) {
              const innerCtrl = ref.cellPath![ref.cellPath!.length - 1].controlIndex;
              wasm.deleteCellTableControlByPath(ref.sec, ref.ppi, ref.cellPath!.slice(0, -1), innerCtrl);
              return positionInParentCell(ref.sec, ref.ppi, ref.cellPath!, pos.isTextBox);
            }
            wasm.deleteTableControl(ref.sec, ref.ppi, ref.ci);
            return { sectionIndex: ref.sec, paragraphIndex: ref.ppi, charOffset: 0 };
          },
        }), '표 지우기');
        ih.exitTableObjectSelection?.();
        return;
      }
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined) return;
      const nested = isNestedPath(pos.cellPath);
      const deleted = safeTableOp(() => ih.executeOperation({
        kind: 'snapshot',
        operationType: 'deleteTable',
        operation: (wasm) => {
          if (nested) {
            const innerCtrl = pos.cellPath![pos.cellPath!.length - 1].controlIndex;
            wasm.deleteCellTableControlByPath(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!.slice(0, -1), innerCtrl);
            return positionInParentCell(pos.sectionIndex, pos.parentParaIndex!, pos.cellPath!, pos.isTextBox);
          }
          wasm.deleteTableControl(pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!);
          return { sectionIndex: pos.sectionIndex, paragraphIndex: pos.parentParaIndex!, charOffset: 0 };
        },
      }), '표 지우기');
      if (deleted) ih.exitCellSelectionMode();
    },
  },
  {
    id: 'table:caption-toggle',
    get label() { return t('command.table.captionToggle.registryLabel'); },
    canExecute: (ctx) => ctx.inTable || ctx.inTableObjectSelection,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      // 표 참조 획득 (표 객체 선택 또는 셀 내부)
      let sec: number, ppi: number, ci: number;
      const ref = ih.getSelectedTableRef();
      if (ref) {
        if (isNestedPath(ref.cellPath)) return;
        sec = ref.sec; ppi = ref.ppi; ci = ref.ci;
      } else {
        const pos = ih.getCursorPosition();
        if (pos.parentParaIndex === undefined || pos.controlIndex === undefined) return;
        if (isNestedPath(pos.cellPath)) return;
        sec = pos.sectionIndex; ppi = pos.parentParaIndex; ci = pos.controlIndex;
      }
      // 현재 캡션 상태 조회
      let props: any;
      try { props = services.wasm.getTableProperties(sec, ppi, ci); } catch { return; }
      if (!props) return;
      let charOffset = 0;
      if (!props.hasCaption) {
        safeTableOp(() => ih.executeOperation({
          kind: 'snapshot',
          operationType: 'toggleTableCaption',
          operation: (wasm) => {
            const result: any = wasm.setTableProperties(sec, ppi, ci, { hasCaption: true });
            charOffset = result?.captionCharOffset ?? 3;
            return { sectionIndex: sec, paragraphIndex: ppi, charOffset: 0 };
          },
        }), '캡션 넣기');
      } else {
        try {
          const len = services.wasm.getCellParagraphLength(sec, ppi, ci, 65534, 0);
          charOffset = len;
        } catch { charOffset = 0; }
      }
      // 표 내부 편집 모드 종료 후 캡션 편집 진입
      if (ref) {
        ih.exitTableObjectSelection();
      }
      ih.enterTableCaptionEditing(sec, ppi, ci, charOffset);
    },
  },
  {
    id: 'table:cell-height-equal',
    get label() { return t('command.table.cellHeightEqual.label'); },
    shortcutLabel: 'H',
    canExecute: hasMultiCellSelection,
    execute(services) { equalizeSelectedCellBlock(services, 'height'); },
  },
  {
    id: 'table:cell-width-equal',
    get label() { return t('command.table.cellWidthEqual.label'); },
    shortcutLabel: 'W',
    canExecute: hasMultiCellSelection,
    execute(services) { equalizeSelectedCellBlock(services, 'width'); },
  },
  {
    id: 'table:formula',
    get label() { return t('command.table.formula.registryLabel'); },
    shortcutLabel: 'Ctrl+M,F',
    canExecute: inTable,
    execute(services) { openFormulaDialog(services); },
  },
  {
    id: 'table:block-formula',
    get label() { return t('command.table.blockFormula.label'); },
    canExecute: inTable,
    execute(services) { openFormulaDialog(services); },
  },
  blockCalcCommand('table:block-sum', 'command.table.blockSum.label', 'SUM', 'Ctrl+Shift+S'),
  blockCalcCommand('table:block-avg', 'command.table.blockAvg.label', 'AVERAGE', 'Ctrl+Shift+A'),
  blockCalcCommand('table:block-product', 'command.table.blockProduct.label', 'PRODUCT', 'Ctrl+Shift+P'),
  {
    id: 'table:thousand-sep',
    get label() { return t('command.table.thousandSep.label'); },
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      if (isNestedPath(pos.cellPath)) return;
      const sec = pos.sectionIndex, ppi = pos.parentParaIndex, ci = pos.controlIndex, cei = pos.cellIndex;
      const cpi = pos.cellParaIndex ?? 0;
      try {
        const len = services.wasm.getCellParagraphLength(sec, ppi, ci, cei, cpi);
        if (len <= 0) return;
        const text = services.wasm.getTextInCell(sec, ppi, ci, cei, cpi, 0, len);
        const trimmed = text.trim();
        if (!trimmed) return;
        const stripped = trimmed.replace(/,/g, '');
        const numMatch = stripped.match(/^([+-]?)(\d+)(\.?\d*)$/);
        if (!numMatch) return;
        const [, sign, intPart, decPart] = numMatch;
        let result: string;
        if (trimmed.includes(',')) {
          result = sign + intPart + decPart;
        } else {
          const formatted = intPart.replace(/\B(?=(\d{3})+(?!\d))/g, ',');
          result = sign + formatted + decPart;
        }
        if (result === text) return;
        // [#2344] delete+insert 를 하나의 snapshot 으로 원자화해 라우팅 — 미기록 시 셀 문자
        // 수가 바뀌어 후속 undo 오프셋이 오염되고 텍스트가 손상된다("1234567"→쉼표→Ctrl+Z="67").
        // 라우터가 refresh 하므로 수동 document-changed emit 은 제거.
        // [Task #2370] 종전에는 여기를 safeTableOp 으로 한 겹 더 감쌌으나, 이 문장이 바깥
        // try 의 마지막이라 바깥 catch 는 도달할 수 없었다. 관측 차이는 로그뿐이고 바깥
        // catch 의 메시지가 더 구체적이므로 한 겹만 남긴다.
        ih.executeOperation({
          kind: 'snapshot',
          operationType: 'cellNumberFormat',
          operation: (wasm) => {
            wasm.deleteTextInCell(sec, ppi, ci, cei, cpi, 0, len);
            wasm.insertTextInCell(sec, ppi, ci, cei, cpi, 0, result);
            return pos;
          },
        });
      } catch (err) {
        console.warn('[table:thousand-sep] 구분 쉼표 변환 실패:', err);
      }
    },
  },
  {
    id: 'table:decimal-add',
    get label() { return t('command.table.decimalAdd.label'); },
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      if (isNestedPath(pos.cellPath)) return;
      const sec = pos.sectionIndex, ppi = pos.parentParaIndex, ci = pos.controlIndex, cei = pos.cellIndex;
      const cpi = pos.cellParaIndex ?? 0;
      try {
        const len = services.wasm.getCellParagraphLength(sec, ppi, ci, cei, cpi);
        if (len <= 0) return;
        const text = services.wasm.getTextInCell(sec, ppi, ci, cei, cpi, 0, len);
        const trimmed = text.trim();
        const raw = trimmed.replace(/,/g, '');
        const match = raw.match(/^([+-]?)(\d+)(\.(\d*))?$/);
        if (!match) return;
        const [, sign, intPart, , decimals] = match;
        const newDecimals = (decimals ?? '') + '0';
        const hasCommas = trimmed.includes(',');
        const fmtInt = hasCommas ? intPart.replace(/\B(?=(\d{3})+(?!\d))/g, ',') : intPart;
        const result = sign + fmtInt + '.' + newDecimals;
        if (result === text) return;
        // [#2344] delete+insert 를 하나의 snapshot 으로 원자화해 라우팅 — 미기록 시 셀 문자
        // 수가 바뀌어 후속 undo 오프셋이 오염되고 텍스트가 손상된다("1234567"→쉼표→Ctrl+Z="67").
        // 라우터가 refresh 하므로 수동 document-changed emit 은 제거.
        // [Task #2370] 종전에는 여기를 safeTableOp 으로 한 겹 더 감쌌으나, 이 문장이 바깥
        // try 의 마지막이라 바깥 catch 는 도달할 수 없었다. 관측 차이는 로그뿐이고 바깥
        // catch 의 메시지가 더 구체적이므로 한 겹만 남긴다.
        ih.executeOperation({
          kind: 'snapshot',
          operationType: 'cellNumberFormat',
          operation: (wasm) => {
            wasm.deleteTextInCell(sec, ppi, ci, cei, cpi, 0, len);
            wasm.insertTextInCell(sec, ppi, ci, cei, cpi, 0, result);
            return pos;
          },
        });
      } catch (err) {
        console.warn('[table:decimal-add] 자릿점 넣기 실패:', err);
      }
    },
  },
  {
    id: 'table:decimal-remove',
    get label() { return t('command.table.decimalRemove.label'); },
    canExecute: inTable,
    execute(services) {
      const ih = services.getInputHandler();
      if (!ih) return;
      const pos = ih.getCursorPosition();
      if (pos.parentParaIndex === undefined || pos.controlIndex === undefined || pos.cellIndex === undefined) return;
      if (isNestedPath(pos.cellPath)) return;
      const sec = pos.sectionIndex, ppi = pos.parentParaIndex, ci = pos.controlIndex, cei = pos.cellIndex;
      const cpi = pos.cellParaIndex ?? 0;
      try {
        const len = services.wasm.getCellParagraphLength(sec, ppi, ci, cei, cpi);
        if (len <= 0) return;
        const text = services.wasm.getTextInCell(sec, ppi, ci, cei, cpi, 0, len);
        const trimmed = text.trim();
        const raw = trimmed.replace(/,/g, '');
        const match = raw.match(/^([+-]?)(\d+)\.(\d+)$/);
        if (!match) return;
        const [, sign, intPart, decimals] = match;
        const hasCommas = trimmed.includes(',');
        const fmtInt = hasCommas ? intPart.replace(/\B(?=(\d{3})+(?!\d))/g, ',') : intPart;
        const newDecimals = decimals.slice(0, -1);
        const result = newDecimals ? sign + fmtInt + '.' + newDecimals : sign + fmtInt;
        if (result === text) return;
        // [#2344] delete+insert 를 하나의 snapshot 으로 원자화해 라우팅 — 미기록 시 셀 문자
        // 수가 바뀌어 후속 undo 오프셋이 오염되고 텍스트가 손상된다("1234567"→쉼표→Ctrl+Z="67").
        // 라우터가 refresh 하므로 수동 document-changed emit 은 제거.
        // [Task #2370] 종전에는 여기를 safeTableOp 으로 한 겹 더 감쌌으나, 이 문장이 바깥
        // try 의 마지막이라 바깥 catch 는 도달할 수 없었다. 관측 차이는 로그뿐이고 바깥
        // catch 의 메시지가 더 구체적이므로 한 겹만 남긴다.
        ih.executeOperation({
          kind: 'snapshot',
          operationType: 'cellNumberFormat',
          operation: (wasm) => {
            wasm.deleteTextInCell(sec, ppi, ci, cei, cpi, 0, len);
            wasm.insertTextInCell(sec, ppi, ci, cei, cpi, 0, result);
            return pos;
          },
        });
      } catch (err) {
        console.warn('[table:decimal-remove] 자릿점 빼기 실패:', err);
      }
    },
  },
];
