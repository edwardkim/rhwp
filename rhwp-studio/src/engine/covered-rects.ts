export interface PageRect {
  pageIndex: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

/** 좌표 반올림 차이로 볼 크기(px) */
const SLACK = 0.5;

function covers(a: PageRect, b: PageRect): boolean {
  return a.pageIndex === b.pageIndex
    && a.x <= b.x + SLACK && a.y <= b.y + SLACK
    && a.x + a.width >= b.x + b.width - SLACK
    && a.y + a.height >= b.y + b.height - SLACK;
}

/**
 * 같은 쪽의 다른 사각형이 통째로 덮는 사각형을 뺀다. 덮는 쪽은 남으므로 칠해지는 자리는 그대로다.
 * 반투명 음영은 겹친 만큼 진해지므로 표 음영을 그리기 전에 쓴다. 같은 자리의 사각형은 앞의 하나만 남긴다.
 */
export function dropCoveredRects<T extends PageRect>(rects: readonly T[]): T[] {
  return rects.filter((rect, i) => !rects.some((other, j) => (
    j !== i && covers(other, rect) && (j < i || !covers(rect, other)))));
}
