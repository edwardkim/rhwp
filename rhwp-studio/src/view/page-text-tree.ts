import type {
  PageTextCellLayout, PageTextNode, PageTextPosition, PageTextRegion,
} from '../core/page-text.ts';

export interface PageTextParagraph {
  kind: 'paragraph';
  node: PageTextNode;
  /** 글줄 안에 놓인 수식·그림·각주 번호. 글 위치 순서다. */
  inlines: PageTextRegion[];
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
  caption?: PageTextRegion;
  /** 작성자가 쓴 표 설명. */
  label?: string;
}

export interface PageTextRegionBlock {
  kind: 'region';
  region: PageTextRegion;
  caption?: PageTextRegion;
}

export type PageTextBlock = PageTextParagraph | PageTextTable | PageTextRegionBlock;

const INLINE_KINDS = new Set<PageTextRegion['kind']>(['noteReference', 'equation', 'picture', 'drawing', 'object', 'form']);

function addressKey({ section, paragraph, cellPath }: PageTextPosition): string {
  return cellPath.reduce((key, entry) => `${key}:t${entry.control}:c${entry.cell}:p${entry.paragraph}`,
    `s${section}:p${paragraph}`);
}

/** 개체 이름은 표가 셀 경로에서 쓰는 이름과 같다. */
function controlKey(region: PageTextRegion): string | null {
  return region.anchor ? `${addressKey(region.anchor.position)}:t${region.anchor.control}` : null;
}

/**
 * 구조 순서로 나열된 문단과 영역을 표·행·셀·중첩 표로 묶는다. 한 표가 여러 쪽에 걸치면 이 쪽에
 * 놓인 행만 담기며, 행 번호는 표 전체 기준을 유지한다.
 *
 * 문단에 딸린 개체는 그 문단 바로 뒤나 글줄 안에, 캡션은 자기 개체에 붙는다.
 */
export function buildPageTextTree(
  nodes: readonly PageTextNode[],
  regions: readonly PageTextRegion[] = [],
): PageTextBlock[] {
  const root: PageTextBlock[] = [];
  const tables = new Map<string, { table: PageTextTable; cells: Map<number, PageTextCell> }>();
  const paragraphs = new Map<string, PageTextParagraph>();
  const captions = new Map<string, PageTextRegion>();
  const tableLabels = new Map<string, string>();
  // 캡션이 붙을 개체. 이 쪽에 개체가 없으면 캡션만 따로 읽는다.
  const owners = new Set<string>();
  for (const { start } of nodes) {
    let key = `s${start.section}:p${start.paragraph}`;
    for (const entry of start.cellPath) {
      owners.add(key += `:t${entry.control}`);
      key += `:c${entry.cell}:p${entry.paragraph}`;
    }
  }
  for (const region of regions) {
    const key = controlKey(region);
    if (!key) continue;
    if (region.kind === 'caption') captions.set(key, region);
    else if (region.kind === 'table') tableLabels.set(key, region.label ?? '');
    else owners.add(key);
  }

  const containerOf = (position: PageTextPosition, layouts: readonly PageTextCellLayout[]): PageTextBlock[] => {
    let blocks = root;
    let key = `s${position.section}:p${position.paragraph}`;
    for (const [depth, entry] of position.cellPath.entries()) {
      const layout = layouts[depth];
      // 글상자는 표가 아니다. 그 안의 개체는 글상자가 놓인 곳에서 읽는다.
      if (!layout) break;
      key += `:t${entry.control}`;
      let owner = tables.get(key);
      if (!owner) {
        owner = {
          table: {
            kind: 'table', key, rowCount: layout.rowCount, columnCount: layout.columnCount, rows: [],
            caption: captions.get(key), label: tableLabels.get(key),
          },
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
    }
    return blocks;
  };

  const captioned = new Set<string>();
  const addRegion = (region: PageTextRegion): void => {
    const { anchor } = region;
    const key = controlKey(region);
    if (!anchor || !key) {
      root.push({ kind: 'region', region });
      return;
    }
    // 표의 설명과 캡션은 표를 만들 때 붙인다.
    if (region.kind === 'table' || (region.kind === 'caption' && owners.has(key))) return;
    const caption = region.kind === 'caption' || captioned.has(key) ? undefined : captions.get(key);
    const host = paragraphs.get(addressKey(anchor.position));
    if (host && anchor.inline && !caption && INLINE_KINDS.has(region.kind)) {
      host.inlines.push(region);
      return;
    }
    if (caption) captioned.add(key);
    containerOf(anchor.position, anchor.cellLayouts).push({ kind: 'region', region, caption });
  };

  let next = 0;
  nodes.forEach((node, at) => {
    for (; next < regions.length && regions[next].nodeIndex <= at; next++) addRegion(regions[next]);
    const paragraph: PageTextParagraph = { kind: 'paragraph', node, inlines: [] };
    paragraphs.set(addressKey(node.start), paragraph);
    containerOf(node.start, node.cellLayouts).push(paragraph);
  });
  for (; next < regions.length; next++) addRegion(regions[next]);
  for (const { inlines } of paragraphs.values()) {
    inlines.sort((left, right) => left.anchor!.position.scalarOffset - right.anchor!.position.scalarOffset);
  }
  return root;
}

function regionShape(region: PageTextRegion | undefined): string {
  return region ? `${region.key}{${region.items.map(item => item.kind[1]).join('')}}` : '';
}

/** 글과 좌표를 뺀 구조. 같으면 DOM을 새로 만들지 않고 글만 바꿀 수 있다. */
export function pageTextShape(blocks: readonly PageTextBlock[]): string {
  return blocks.map(block => {
    if (block.kind === 'paragraph') {
      const { key, text, headingLevel = '', listLevel = '' } = block.node;
      return `${key}${text || block.inlines.length > 0 ? '' : '-'}h${headingLevel}l${listLevel}`;
    }
    if (block.kind === 'region') return `${regionShape(block.region)}^${regionShape(block.caption)}`;
    const rows = block.rows.map(row => row.cells.map(cell => {
      const { column, rowSpan, columnSpan } = cell.layout;
      return `${row.row},${column},${rowSpan},${columnSpan}(${pageTextShape(cell.blocks)})`;
    }).join('|')).join('/');
    return `${block.key}[${block.rowCount}x${block.columnCount}:${rows}]^${regionShape(block.caption)}`;
  }).join(';');
}
