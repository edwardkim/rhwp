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
  /** 1부터 시작하는 개요 수준. */
  headingLevel?: number;
  /** 1부터 시작하는 번호·글머리표 목록의 수준. */
  listLevel?: number;
  /** 이 쪽에 그린 번호나 글머리표. `text`에는 들어 있지 않다. */
  marker?: string;
}

export type PageTextRegionKind =
  | 'masterPage' | 'header' | 'footer' | 'footnotes' | 'endnotes'
  | 'noteReference' | 'textBox' | 'caption' | 'table'
  | 'picture' | 'equation' | 'drawing' | 'object' | 'form';

/** 양식 개체의 상태와 값. 암호 입력 상자는 가린 글만 온다. */
export interface PageTextFormState {
  type: 'pushButton' | 'checkBox' | 'comboBox' | 'radioButton' | 'edit';
  /** 선택 상자·라디오 단추. 0 해제, 1 선택, 2 중간. */
  value?: number;
  /** 목록 상자·입력 상자에 보이는 글. */
  text?: string;
  enabled: boolean;
  readOnly: boolean;
  password: boolean;
  multiLine: boolean;
  items?: string[];
}

/** 영역이나 개체를 소유한 문단. `position.scalarOffset`은 개체가 놓인 글 위치다. */
export interface PageTextAnchor {
  position: PageTextPosition;
  control: number;
  /** 글자처럼 놓인 개체. 아니면 문단 글 뒤에 읽는다. */
  inline: boolean;
  cellLayouts: PageTextCellLayout[];
}

/** 본문·표 셀 글에 담기지 않는 내용. 글은 화면에 그린 그대로이며 편집 위치로 쓸 수 없다. */
export interface PageTextRegion {
  kind: PageTextRegionKind;
  key: string;
  /** 이 영역보다 먼저 읽는 본문 노드 수. */
  nodeIndex: number;
  /** 없으면 쪽 자체에 속한 영역이다. */
  anchor?: PageTextAnchor;
  /** 작성자가 쓴 설명, 수식 스크립트, 각주 번호. */
  label?: string;
  /** `kind`가 `form`일 때만 있다. */
  form?: PageTextFormState;
  items: { kind: 'paragraph' | 'picture'; text: string; pageBounds: PageTextBounds[] }[];
  pageBounds: PageTextBounds[];
}

export interface PageText {
  page: number;
  nodes: PageTextNode[];
  complete: boolean;
  truncated: boolean;
  limitations: string[];
  nextNodeOffset: number | null;
  /** 읽는 순서. 처음 응답에만 있다. */
  regions?: PageTextRegion[];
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
