import type { PageTextCellLayout, PageTextNode } from '../core/page-text.ts';

export interface PageTextParagraph {
  kind: 'paragraph';
  node: PageTextNode;
}

export interface PageTextCell {
  layout: PageTextCellLayout;
  blocks: PageTextBlock[];
}

export interface PageTextTable {
  kind: 'table';
  key: string;
  rowCount: number;
  columnCount: number;
  rows: { row: number; cells: PageTextCell[] }[];
}

export type PageTextBlock = PageTextParagraph | PageTextTable;

/**
 * 구조 순서로 나열된 문단을 표·행·셀·중첩 표로 묶는다. 한 표가 여러 쪽에 걸치면 이 쪽에
 * 놓인 행만 담기며, 행 번호는 표 전체 기준을 유지한다.
 */
export function buildPageTextTree(nodes: readonly PageTextNode[]): PageTextBlock[] {
  const root: PageTextBlock[] = [];
  const tables = new Map<string, { table: PageTextTable; cells: Map<number, PageTextCell> }>();
  for (const node of nodes) {
    let blocks = root;
    let key = `s${node.start.section}:p${node.start.paragraph}`;
    node.start.cellPath.forEach((entry, depth) => {
      const layout = node.cellLayouts[depth];
      key += `:t${entry.control}`;
      let owner = tables.get(key);
      if (!owner) {
        owner = {
          table: { kind: 'table', key, rowCount: layout.rowCount, columnCount: layout.columnCount, rows: [] },
          cells: new Map(),
        };
        tables.set(key, owner);
        blocks.push(owner.table);
      }
      let cell = owner.cells.get(entry.cell);
      if (!cell) {
        cell = { layout, blocks: [] };
        owner.cells.set(entry.cell, cell);
        const { rows } = owner.table;
        let row = rows.find(candidate => candidate.row === layout.row);
        if (!row) {
          row = { row: layout.row, cells: [] };
          rows.push(row);
          rows.sort((left, right) => left.row - right.row);
        }
        row.cells.push(cell);
        row.cells.sort((left, right) => left.layout.column - right.layout.column);
      }
      blocks = cell.blocks;
      key += `:c${entry.cell}:p${entry.paragraph}`;
    });
    blocks.push({ kind: 'paragraph', node });
  }
  return root;
}

/** 글과 좌표를 뺀 구조. 같으면 DOM을 새로 만들지 않고 글만 바꿀 수 있다. */
export function pageTextShape(blocks: readonly PageTextBlock[]): string {
  return blocks.map(block => {
    if (block.kind === 'paragraph') return `${block.node.key}${block.node.text ? '' : '-'}`;
    const rows = block.rows.map(row => row.cells.map(cell => {
      const { column, rowSpan, columnSpan } = cell.layout;
      return `${row.row},${column},${rowSpan},${columnSpan}(${pageTextShape(cell.blocks)})`;
    }).join('|')).join('/');
    return `${block.key}[${block.rowCount}x${block.columnCount}:${rows}]`;
  }).join(';');
}
