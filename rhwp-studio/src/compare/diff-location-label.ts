import { t as uiText } from '../i18n/index.ts';
import type { DiffItem } from './types';

/** 미리보기에 쓰이는 문자열이 “변경 내용 없음”으로 간주되는지 */
export function isComparePreviewAbsent(raw: string | undefined): boolean {
  const t = (raw ?? '').trim();
  return t === '' || t === '(없음)';
}

/**
 * 한쪽 문서 기준 사람이 읽는 구역·쪽 (annotateDiffSectionPages 결과 + 스냅샷 직후 앵커).
 * - 오른쪽 `added`: path가 오른쪽 문단이라 왼쪽에는 `contextOnLeft` 구역을 씀.
 * - 왼쪽 `removed`: 오른쪽에는 `contextOnRight` 구역을 씀.
 */
export function formatParagraphLocationForSide(item: DiffItem, side: 'left' | 'right'): string | null {
  let sec: number;
  if (side === 'left' && item.severity === 'added') {
    if (!item.contextOnLeft) return null;
    sec = item.contextOnLeft.section;
  } else if (side === 'right' && item.severity === 'removed') {
    if (!item.contextOnRight) return null;
    sec = item.contextOnRight.section;
  } else {
    sec = item.path.section;
  }

  if (sec < 0) return null;

  const sectionPage = side === 'left' ? item.leftSectionPage : item.rightSectionPage;
  if (sectionPage !== undefined && sectionPage > 0) {
    return uiText('ui.diff.location.label.x290f1247f', { p1: String(sec + 1), p2: String(sectionPage) });
  }

  const anchor = side === 'left' ? item.leftAnchor : item.rightAnchor;
  if (anchor) return uiText('ui.diff.location.label.x290f1247f', { p1: String(sec + 1), p2: String(anchor.pageIndex + 1) });

  return uiText('ui.diff.location.label.x29302f97c', { p1: String(sec + 1) });
}

/** 비교 결과 목록·요약 줄 (좌/우 각각 채워지면 둘 다 표시) */
export function formatDiffLocationCombined(item: DiffItem): string | null {
  const L = formatParagraphLocationForSide(item, 'left');
  const R = formatParagraphLocationForSide(item, 'right');
  if (!L && !R) return null;
  if (L && R) return uiText('ui.diff.location.label.xd2260a632', { p1: String(L), p2: String(R) });
  return L ?? R;
}
