import type { LayerRenderProfile, PageInfo } from '../core/types';

/** 편집 안내선은 문서의 인쇄 내용에 포함하지 않는다. */
export function shouldDrawPageMarginGuides(profile: LayerRenderProfile = 'screen'): boolean {
  return profile === 'screen';
}

export interface PageSpaceRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export const PAGE_MARGIN_GUIDE_COLOR = '#C0C0C0';
export const PAGE_MARGIN_GUIDE_LINE_WIDTH = 1;
export const PAGE_MARGIN_GUIDE_MIN_SCREEN_LINE_WIDTH = 0.8;
export const PAGE_MARGIN_GUIDE_MAX_SCREEN_LINE_WIDTH = 1.5;
export const PAGE_MARGIN_GUIDE_LENGTH = 22;

export type PageMarginGuideEdges = 'both' | 'top' | 'bottom';

/**
 * 꺾쇠는 문서 좌표에 놓이지만 UI 안내선이므로 저배율에서도 화면상 0.8px은 유지한다.
 * 고배율에서는 문서처럼 무한히 굵어지지 않도록 1.5px에서 제한한다.
 */
export function resolvePageMarginGuideLineWidth(displayScale: number): number {
  const safeDisplayScale = Number.isFinite(displayScale) && displayScale > 0
    ? displayScale
    : 1;
  const screenLineWidth = Math.min(
    PAGE_MARGIN_GUIDE_MAX_SCREEN_LINE_WIDTH,
    Math.max(
      PAGE_MARGIN_GUIDE_MIN_SCREEN_LINE_WIDTH,
      PAGE_MARGIN_GUIDE_LINE_WIDTH * safeDisplayScale,
    ),
  );
  return screenLineWidth / safeDisplayScale;
}

export function appendPageMarginGuideCorners(
  path: Pick<CanvasPath, 'moveTo' | 'lineTo'>,
  rect: PageSpaceRect,
  edges: PageMarginGuideEdges,
): void {
  const left = rect.x;
  const top = rect.y;
  const right = rect.x + rect.width;
  const bottom = rect.y + rect.height;
  const L = PAGE_MARGIN_GUIDE_LENGTH;

  if (edges !== 'bottom') {
    // 좌상 코너
    path.moveTo(left, top - L);
    path.lineTo(left, top);
    path.lineTo(left - L, top);

    // 우상 코너
    path.moveTo(right + L, top);
    path.lineTo(right, top);
    path.lineTo(right, top - L);
  }

  if (edges !== 'top') {
    // 좌하 코너
    path.moveTo(left - L, bottom);
    path.lineTo(left, bottom);
    path.lineTo(left, bottom + L);

    // 우하 코너
    path.moveTo(right, bottom + L);
    path.lineTo(right, bottom);
    path.lineTo(right + L, bottom);
  }
}

/**
 * 페이지 공간 사각형의 선택한 모서리에 한컴형 바깥 꺾쇠를 그린다.
 *
 * 일반 본문 여백과 머리말/꼬리말 편집 경계가 같은 모양·확대 계약을 공유하도록
 * 좌표 계산과 페인트 속성을 이 함수 하나에서 관리한다.
 */
export function drawPageMarginGuideCorners(
  rect: PageSpaceRect,
  canvas: HTMLCanvasElement,
  scale: number,
  edges: PageMarginGuideEdges = 'both',
  clip?: PageSpaceRect,
  displayScale = 1,
): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  ctx.save();
  // WASM 렌더링 후 ctx transform 상태가 불확실하므로 명시적으로 설정
  ctx.setTransform(scale, 0, 0, scale, 0, 0);
  if (clip) {
    // partial replay가 지운 영역만 가이드를 복구한다. 이 clip이 없으면 patch 밖의
    // subpixel stroke가 타건마다 누적되어 점점 진해진다.
    ctx.beginPath();
    ctx.rect(clip.x, clip.y, clip.width, clip.height);
    ctx.clip();
  }
  ctx.strokeStyle = PAGE_MARGIN_GUIDE_COLOR;
  ctx.lineWidth = resolvePageMarginGuideLineWidth(displayScale);
  ctx.beginPath();

  appendPageMarginGuideCorners(ctx, rect, edges);
  ctx.stroke();
  ctx.restore();
}

export function pageMarginGuideRect(pageInfo: PageInfo): PageSpaceRect {
  const {
    width,
    height,
    marginLeft,
    marginRight,
    marginTop,
    marginBottom,
    marginHeader,
    marginFooter,
  } = pageInfo;
  // 한컴 HWP 기준: 본문 시작 = marginHeader + marginTop
  const top = marginHeader + marginTop;
  const right = width - marginRight;
  // 한컴 HWP 기준: 본문 끝 = height - marginFooter - marginBottom
  const bottom = height - marginFooter - marginBottom;
  return { x: marginLeft, y: top, width: right - marginLeft, height: bottom - top };
}

/** 편집 용지 여백 가이드라인을 캔버스에 그린다 (4모서리 L자 표시). */
export function drawPageMarginGuides(
  pageInfo: PageInfo,
  canvas: HTMLCanvasElement,
  scale: number,
  clip?: PageSpaceRect,
  edges: PageMarginGuideEdges = 'both',
  displayScale = 1,
): void {
  drawPageMarginGuideCorners(pageMarginGuideRect(pageInfo), canvas, scale, edges, clip, displayScale);
}
