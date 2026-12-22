/**
 * 쪽별 접근성 텍스트 (`HwpDocument.getPageTextRanges`).
 *
 * 문서 주소와 길이는 유니코드 스칼라, DOM 오프셋은 UTF-16 코드 유닛이다. 두 축은
 * `scalarToUtf16`·`utf16ToScalar`로만 바꾼다.
 */

export interface PageTextCellPathEntry {
  control: number;
  cell: number;
  paragraph: number;
}

export interface PageTextPosition {
  section: number;
  paragraph: number;
  scalarOffset: number;
  cellPath: PageTextCellPathEntry[];
}

export interface PageTextCellLayout {
  row: number;
  column: number;
  rowSpan: number;
  columnSpan: number;
  rowCount: number;
  columnCount: number;
}

export interface PageTextBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PageTextNode {
  /** 문단 주소. 여러 쪽에 걸친 문단은 모든 쪽에서 같은 값을 갖는다. */
  key: string;
  start: PageTextPosition;
  end: PageTextPosition;
  text: string;
  textComplete: boolean;
  pageBounds: PageTextBounds[];
  /** `start.cellPath`와 같은 순서의 셀 위치. 바깥 표가 먼저다. */
  cellLayouts: PageTextCellLayout[];
  fragment: {
    paragraphLength: number;
    continuedFromPreviousPage: boolean;
    continuesOnNextPage: boolean;
    repeatedHeader: boolean;
    inlineOffsets: number[];
  };
}

export interface PageText {
  page: number;
  nodes: PageTextNode[];
  complete: boolean;
  truncated: boolean;
  limitations: string[];
  nextNodeOffset: number | null;
}

/**
 * 한도에 걸린 응답을 이어 읽어 한 쪽을 완성한다. 이어받을 위치가 늘지 않으면 멈춘다.
 * 이어받아 해소된 노드 수·글 길이 한도는 결과의 제한에서 뺀다.
 */
export function readWholePageText(read: (nodeOffset: number) => PageText): PageText {
  const whole = read(0);
  const limitations = new Set(whole.limitations);
  let next = whole.nextNodeOffset;
  let offset = 0;
  while (next !== null && next !== undefined && next > offset) {
    offset = next;
    const part = read(offset);
    whole.nodes.push(...part.nodes);
    for (const limitation of part.limitations) limitations.add(limitation);
    next = part.nextNodeOffset;
  }
  if (next === null || next === undefined) {
    limitations.delete('nodeLimit');
    if (whole.nodes.every(node => node.textComplete)) limitations.delete('textLimit');
  }
  whole.nextNodeOffset = next ?? null;
  whole.limitations = [...limitations];
  whole.complete = limitations.size === 0;
  whole.truncated = whole.limitations.some(value => value.endsWith('Limit'));
  return whole;
}

export function scalarLength(text: string): number {
  let count = 0;
  for (const _ of text) count++;
  return count;
}

/** 스칼라 위치를 UTF-16 위치로 바꾼다. 글보다 긴 위치는 끝으로 맞춘다. */
export function scalarToUtf16(text: string, scalar: number): number {
  let units = 0;
  let count = 0;
  for (const character of text) {
    if (count >= scalar) break;
    units += character.length;
    count++;
  }
  return units;
}

/** UTF-16 위치를 스칼라 위치로 바꾼다. 범위 밖이거나 서로게이트 쌍의 가운데면 null이다. */
export function utf16ToScalar(text: string, units: number): number | null {
  if (units < 0 || units > text.length) return null;
  let at = 0;
  let count = 0;
  for (const character of text) {
    if (at >= units) break;
    at += character.length;
    count++;
  }
  return at === units ? count : null;
}
