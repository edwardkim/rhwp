/** 한글 테두리 굵기 16가지. 순서가 문서에 저장되는 굵기 번호다. */
export const BORDER_WIDTH_MM = [0.1, 0.12, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.7, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0];

/** 굵기 목록의 [번호, 표시 글자] */
export const BORDER_WIDTH_OPTIONS: string[][] = BORDER_WIDTH_MM.map((mm, index) =>
  [String(index), `${mm < 1 ? mm : mm.toFixed(1)}mm`]);
