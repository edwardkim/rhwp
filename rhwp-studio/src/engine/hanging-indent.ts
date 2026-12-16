import type { ParaProperties } from '../core/types.ts';
import { paragraphLengthFromPx } from '../core/paragraph-spacing.ts';

export function computeHangingIndentPx(cursorX: number, firstLineStartX: number): number {
  if (!Number.isFinite(cursorX) || !Number.isFinite(firstLineStartX)) return 0;
  return Math.max(0, cursorX - firstLineStartX);
}

/** 커서가 첫 줄 시작보다 이만큼(px) 왼쪽까지는 첫 줄 시작에 있는 것으로 본다. 좌표 반올림 오차. */
const CARET_ON_FIRST_LINE_START_PX = 0.5;

export interface HangingIndentFormat {
  indent: number;
  marginLeft?: number;
}

/**
 * 한컴식 Shift+Tab이 쓰는 문단 모양 값. 반환이 null이면 문단을 바꾸지 않는다.
 *
 * 한컴 2024(ParagraphShapeIndentAtCaret)와 같게 첫 줄은 제자리에 두고 나머지 줄을 커서 아래에서
 * 시작한다. 첫 줄 들여쓰기는 왼쪽 여백으로 옮기고, 커서가 첫 줄 시작보다 왼쪽이면 바꾸지 않는다.
 * `para`는 `detail: 'spacing'`으로 읽은 문단 속성이다.
 */
export function computeHangingIndentFormat(
  cursorX: number,
  firstLineStartX: number,
  para: ParaProperties,
): HangingIndentFormat | null {
  if (!Number.isFinite(cursorX) || !Number.isFinite(firstLineStartX)) return null;
  if (cursorX < firstLineStartX - CARET_ON_FIRST_LINE_START_PX) return null;

  const format: HangingIndentFormat = {
    indent: 0 - paragraphLengthFromPx(computeHangingIndentPx(cursorX, firstLineStartX)),
  };
  const firstLineIndentPx = para.indentPx ?? para.indent ?? 0;
  if (firstLineIndentPx > 0) {
    const marginRaw = para.marginLeftRaw;
    const indentRaw = para.indentRaw;
    // 둘 다 절대 길이(짝수)면 저장값을 그대로 더하고, 글자 단위가 섞이면 보이는 길이로 옮긴다.
    format.marginLeft = marginRaw !== undefined && indentRaw !== undefined
      && marginRaw % 2 === 0 && indentRaw % 2 === 0
      ? marginRaw + indentRaw
      : paragraphLengthFromPx((para.marginLeftPx ?? para.marginLeft ?? 0) + firstLineIndentPx);
  }
  return format;
}
