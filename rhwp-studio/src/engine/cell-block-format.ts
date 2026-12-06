/**
 * F5 셀 블록 선택을 서식 적용 대상으로 바꾸는 순수 로직.
 *
 * 셀 블록 선택은 cellAnchor/cellFocus 축이라 텍스트 선택(cursor.anchor)을 만들지 않는다.
 * 그래서 대상 산출은 "행/열 범위 + 제외 셀"에서 셀 인덱스를 골라내는 별도 경로가 된다.
 * 선택 범위와 문서 모델의 셀 주소를 연결하는 로직을 여기에 둔다.
 */
import type { ParaFormatTarget } from './command';
import type { CellInfo, CellPathEntry, DocumentPosition } from '@/core/types';
import type { WasmBridge } from '@/core/wasm-bridge';

/** 셀 블록이 가리키는 표와 그 안에서 선택된 셀 인덱스 목록 (제외 셀 반영 후) */
export type SelectedCellBlock = {
  sec: number;
  ppi: number;
  ci: number;
  cellIndices: number[];
  /** 중첩 표일 때만 존재. cellIndices 의 각 값으로 이 경로의 마지막 엔트리 cellIndex 를 대체해 사용한다. */
  cellPath?: CellPathEntry[];
};

export type CellRowCol = { row: number; col: number };

export type CellBlockRange = {
  startRow: number;
  startCol: number;
  endRow: number;
  endCol: number;
};

/** 걸친 셀을 모두 포함한 뒤 새로 걸친 셀이 있는지 다시 확인한다. */
export function includeMergedCells(range: CellBlockRange, cells: readonly CellInfo[]): CellBlockRange {
  const expanded = { ...range };
  let changed: boolean;
  do {
    changed = false;
    for (const cell of cells) {
      const endRow = cell.row + Math.max(1, cell.rowSpan) - 1;
      const endCol = cell.col + Math.max(1, cell.colSpan) - 1;
      if (cell.row > expanded.endRow || endRow < expanded.startRow ||
          cell.col > expanded.endCol || endCol < expanded.startCol) continue;
      if (cell.row >= expanded.startRow && endRow <= expanded.endRow &&
          cell.col >= expanded.startCol && endCol <= expanded.endCol) continue;
      expanded.startRow = Math.min(expanded.startRow, cell.row);
      expanded.startCol = Math.min(expanded.startCol, cell.col);
      expanded.endRow = Math.max(expanded.endRow, endRow);
      expanded.endCol = Math.max(expanded.endCol, endCol);
      changed = true;
    }
  } while (changed);
  return expanded;
}

/** 중첩 표 경로의 마지막 엔트리 cellIndex(및 필요 시 cellParaIndex)를 지정 값으로 대체한다. */
export function withCellPathTarget(
  path: readonly CellPathEntry[],
  cellIndex: number,
  cellParaIndex = 0,
): CellPathEntry[] {
  const last = path[path.length - 1];
  return [...path.slice(0, -1), { ...last, cellIndex, cellParaIndex }];
}

export function positionInParentCell(
  sectionIndex: number,
  parentParaIndex: number,
  path: readonly CellPathEntry[],
  wasInTextBox?: boolean,
): DocumentPosition {
  const cellPath = path.slice(0, -1);
  return {
    ...cellPath[0],
    sectionIndex,
    parentParaIndex,
    paragraphIndex: cellPath[cellPath.length - 1].cellParaIndex,
    charOffset: 0,
    cellPath,
    ...(wasInTextBox && cellPath.length === 1 ? { isTextBox: true } : {}),
  };
}

/** 반환 순서는 문서의 셀 인덱스다. 분할 표의 렌더 조각 번호는 편집 주소로 쓸 수 없다. */
export function readTableCellInfosByPath(
  wasm: Pick<WasmBridge, 'getTableDimensionsByPath' | 'getCellInfoByPath'>,
  sec: number,
  ppi: number,
  path: readonly CellPathEntry[],
): CellInfo[] {
  const { cellCount } = wasm.getTableDimensionsByPath(sec, ppi, JSON.stringify(path));
  return Array.from({ length: cellCount }, (_, index) =>
    wasm.getCellInfoByPath(sec, ppi, JSON.stringify(withCellPathTarget(path, index))),
  );
}

/**
 * 제외 셀 Set 의 키를 만든다.
 *
 * 키를 조립하는 쪽(CursorState.ctrlToggleCell)과 조회하는 쪽이 형식을 따로 갖고 있으면
 * 한쪽만 바뀌어도 조회가 조용히 빗나가 제외 셀이 무시된다. 형식은 여기 한 곳에서만 만든다.
 */
export function excludedCellKey(row: number, col: number): string {
  return `${row},${col}`;
}

/** 선택 범위에 드는 셀 인덱스를 고른다. 제외 셀(Ctrl+클릭)은 뺀다. */
export function selectCellIndicesInRange(
  cellCount: number,
  cellInfoAt: (cellIdx: number) => CellRowCol,
  range: CellBlockRange,
  excluded: ReadonlySet<string>,
): number[] {
  const cellIndices: number[] = [];
  for (let cellIdx = 0; cellIdx < cellCount; cellIdx++) {
    const info = cellInfoAt(cellIdx);
    if (info.row < range.startRow || info.row > range.endRow ||
        info.col < range.startCol || info.col > range.endCol) {
      continue;
    }
    if (excluded.has(excludedCellKey(info.row, info.col))) continue;
    cellIndices.push(cellIdx);
  }
  return cellIndices;
}

/**
 * 셀 블록 안 모든 셀의 모든 문단을 문단 서식 대상으로 펼친다.
 *
 * ApplyParaFormatCommand 는 target 목록을 그대로 받아 target 별 before/after paraShapeId 로
 * 되돌리므로, 목록을 늘리는 것만으로 셀 블록 전체가 한 번의 Undo 단위가 된다.
 */
export function paraFormatTargetsForCellBlock(
  block: SelectedCellBlock,
  paraCountAt: (cellIdx: number) => number,
): ParaFormatTarget[] {
  const targets: ParaFormatTarget[] = [];
  for (const cellIdx of block.cellIndices) {
    const paraCount = paraCountAt(cellIdx);
    for (let cellParaIdx = 0; cellParaIdx < paraCount; cellParaIdx++) {
      if (block.cellPath) {
        targets.push({
          kind: 'cellPath',
          sec: block.sec,
          parentPara: block.ppi,
          path: withCellPathTarget(block.cellPath, cellIdx, cellParaIdx),
        });
        continue;
      }
      targets.push({
        kind: 'cell',
        sec: block.sec,
        parentPara: block.ppi,
        controlIdx: block.ci,
        cellIdx,
        cellParaIdx,
      });
    }
  }
  return targets;
}
