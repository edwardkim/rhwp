/**
 * 본문 선택 음영을 계산할 범위를 보이는 쪽 주변으로 좁힌다.
 *
 * `getSelectionRects` 는 범위에 든 쪽마다 쪽 트리를 만들므로 비용이 선택 길이에 비례한다.
 * 화면에 보이는 것은 그중 몇 쪽뿐이라, 앞뒤 여유 쪽까지의 문단만 묻고 스크롤해 벗어나면 다시 묻는다.
 * 선택 자체(anchor/focus)는 바꾸지 않는다. 경계를 믿을 수 없으면 좁히지 않는다.
 */

export interface BodySelectionPoint {
  sectionIndex: number;
  paragraphIndex: number;
  charOffset: number;
}

/** 양 끝을 포함하는 쪽 범위 */
export interface PageSpan {
  from: number;
  to: number;
}

export interface VisibleSelectionRange {
  /** 음영을 계산할 범위. null 이면 보이는 쪽 주변에 선택이 없다. */
  range: { start: BodySelectionPoint; end: BodySelectionPoint } | null;
  /** 좁혔을 때 음영을 빠짐없이 담은 쪽 범위. 좁히지 않았으면 null. */
  pages: PageSpan | null;
}

/** 보이는 쪽 앞뒤로 음영을 더 계산해 두는 쪽 수 */
export const SELECTION_MARGIN_PAGES = 2;

/** 위 경계 뒤에서 앞 쪽을 먼저 채운 문단을 찾을 때, 연달아 이만큼 없으면 멈춘다 */
const UPPER_LOOKAHEAD_PARAGRAPHS = 8;

const isIndex = (value: unknown): value is number =>
  typeof value === 'number' && Number.isInteger(value) && value >= 0;

/** 보이는 쪽이 모두 이미 계산한 범위 안에 있는가 */
export function pageSpanCovers(span: PageSpan, visiblePages: readonly number[]): boolean {
  return visiblePages.length > 0 && visiblePages.every(page => page >= span.from && page <= span.to);
}

/**
 * @param pageStart 쪽의 첫 항목이 속한 본문 문단. 모르면 null.
 * @param firstPageOf 선택 구역의 문단이 처음 놓인 쪽. 어느 쪽에도 놓이지 않았으면 null.
 */
export function visibleSelectionRange(
  start: BodySelectionPoint,
  end: BodySelectionPoint,
  visiblePages: readonly number[],
  pageCount: number,
  pageStart: (page: number) => { sectionIndex: number; paragraphIndex: number } | null,
  firstPageOf: (paragraphIndex: number) => number | null,
): VisibleSelectionRange {
  const whole: VisibleSelectionRange = { range: { start, end }, pages: null };
  const section = start.sectionIndex;
  if (end.sectionIndex !== section || start.paragraphIndex === end.paragraphIndex
    || visiblePages.length === 0 || !visiblePages.every(isIndex)) return whole;

  // 쪽의 첫 항목이 뒤 문단에 매인 개체일 수 있어 아래 경계 쪽 자체는 담았다고 치지 않는다.
  // 그래서 양쪽 모두 여유 쪽보다 한 쪽 더 바깥을 경계로 삼는다.
  const lowerPage = Math.min(...visiblePages) - SELECTION_MARGIN_PAGES - 1;
  const upperPage = Math.max(...visiblePages) + SELECTION_MARGIN_PAGES + 1;
  if (upperPage - SELECTION_MARGIN_PAGES - 1 >= pageCount) return whole;
  const firstPage = Math.max(0, lowerPage);
  const lastPage = Math.min(pageCount - 1, upperPage);

  let lower: number | null = null;
  let upper: number | null = null;
  let previous = -1;
  for (let page = firstPage; page <= lastPage; page++) {
    const at = pageStart(page);
    if (!at || !isIndex(at.sectionIndex) || !isIndex(at.paragraphIndex)) return whole;
    // 다른 구역의 쪽에는 이 선택이 없다. 그쪽 끝은 좁힐 필요가 없다.
    if (at.sectionIndex !== section) continue;
    // 개체가 앞 문단에 매여 순서가 뒤집히거나 빈 쪽이 끼면 문단 번호로 쪽을 가를 수 없다.
    if (at.paragraphIndex < previous) return whole;
    previous = at.paragraphIndex;
    if (page === lowerPage) lower = at.paragraphIndex;
    if (page === upperPage) upper = at.paragraphIndex;
  }

  // 주변이 모두 다른 구역이면 그릴 음영이 없다.
  if (previous < 0) return { range: null, pages: { from: firstPage, to: lastPage } };

  // 자리차지 개체가 다음 쪽으로 밀리면 그 뒤 문단이 앞 쪽의 남은 자리를 먼저 채운다. 그 문단들까지 담는다.
  if (upper !== null) {
    let stop = Math.min(end.paragraphIndex, upper + UPPER_LOOKAHEAD_PARAGRAPHS);
    for (let next = upper + 1; next <= stop; next++) {
      const page = firstPageOf(next);
      if (page === null || page >= upperPage) continue;
      upper = next;
      stop = Math.min(end.paragraphIndex, next + UPPER_LOOKAHEAD_PARAGRAPHS);
    }
  }

  const from = lower !== null && lower > start.paragraphIndex
    ? { sectionIndex: section, paragraphIndex: lower, charOffset: 0 } : start;
  // 위 경계 문단은 앞쪽에서 이어질 수 있으므로 통째로 담고 다음 문단의 처음에서 끊는다.
  const to = upper !== null && upper < end.paragraphIndex
    ? { sectionIndex: section, paragraphIndex: upper + 1, charOffset: 0 } : end;
  if (from === start && to === end) return whole;

  const empty = from.paragraphIndex > to.paragraphIndex
    || (from.paragraphIndex === to.paragraphIndex && from.charOffset >= to.charOffset);
  return {
    range: empty ? null : { start: from, end: to },
    pages: {
      from: lower === null ? 0 : lowerPage + 1,
      to: upper === null ? pageCount - 1 : upperPage - 1,
    },
  };
}
