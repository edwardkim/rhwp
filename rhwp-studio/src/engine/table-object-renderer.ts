import { VirtualScroll } from '@/view/virtual-scroll';
import { objectSelectionViewportBox } from './object-selection-page';

const SVG_NS = 'http://www.w3.org/2000/svg';

function createObjectHandle(cx: number, cy: number, size: number, locked: boolean): HTMLDivElement {
  const actualSize = locked ? Math.max(size, 10) : size;
  const half = actualSize / 2;
  const el = document.createElement('div');
  el.style.cssText =
    `position:absolute;` +
    `left:${cx - half}px;top:${cy - half}px;` +
    `width:${actualSize}px;height:${actualSize}px;` +
    `box-sizing:border-box;pointer-events:none;`;
  if (!locked) {
    el.style.background = '#fff';
    el.style.border = '1px solid #000';
    return el;
  }

  el.style.background = 'rgba(255,255,255,0.9)';
  el.style.border = '1px solid #777';
  el.style.borderRadius = '50%';
  const slash = document.createElement('div');
  slash.style.cssText =
    `position:absolute;left:50%;top:50%;` +
    `width:${Math.max(actualSize - 1, 1)}px;height:1px;` +
    `background:#777;transform:translate(-50%,-50%) rotate(45deg);` +
    `transform-origin:center;`;
  el.appendChild(slash);
  return el;
}

/**
 * [#10403] 표 개체 손잡이 — 한/글 2022 처럼 크기 손잡이 e·s 는 채운 네모, se 는 채운 동그라미,
 * 나머지 다섯은 금지 표시(`createObjectHandle` 의 잠금 모양).
 */
function createTableHandle(dir: HandleDirection, cx: number, cy: number, size: number): HTMLDivElement {
  if (dir !== 'e' && dir !== 's' && dir !== 'se') return createObjectHandle(cx, cy, size, true);
  const half = size / 2;
  const el = document.createElement('div');
  el.className = 'table-size-handle';
  el.style.cssText =
    `position:absolute;` +
    `left:${cx - half}px;top:${cy - half}px;` +
    `width:${size}px;height:${size}px;` +
    `box-sizing:border-box;pointer-events:none;` +
    `background:#3d6fd6;border:1px solid #2a52a8;` +
    (dir === 'se' ? 'border-radius:50%;' : '');
  return el;
}

function createSvgRoot(width: string, height: string): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, 'svg');
  svg.style.width = width;
  svg.style.height = height;
  svg.style.overflow = 'visible';
  return svg;
}

function createSvgLine(
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  stroke: string,
  strokeWidth: number,
  strokeDasharray?: string,
): SVGLineElement {
  const line = document.createElementNS(SVG_NS, 'line');
  line.setAttribute('x1', String(x1));
  line.setAttribute('y1', String(y1));
  line.setAttribute('x2', String(x2));
  line.setAttribute('y2', String(y2));
  line.setAttribute('stroke', stroke);
  line.setAttribute('stroke-width', String(strokeWidth));
  if (strokeDasharray) line.setAttribute('stroke-dasharray', strokeDasharray);
  return line;
}

/** 핸들 방향 */
export type HandleDirection = 'nw' | 'n' | 'ne' | 'e' | 'se' | 's' | 'sw' | 'w' | 'rotate' | 'midpoint';

interface HandleInfo {
  dir: HandleDirection;
  el: HTMLDivElement;
  /** 화면 좌표 기준 중심 (render 시 계산) */
  cx: number;
  cy: number;
}

/** 표/그림 객체 선택 시 외곽선 + 8개 리사이즈 핸들(+회전 핸들)을 표시한다 */
export class TableObjectRenderer {
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public layer: HTMLDivElement;
  private borders: HTMLDivElement[] = [];
  private handles: HandleInfo[] = [];
  private tableLocked = false;

  get tableSizeProtected(): boolean {
    return this.tableLocked;
  }
  private extraEls: HTMLElement[] = [];  // 회전 연결선 등 부가 요소
  private previewEl: HTMLDivElement | null = null;
  private static readonly HANDLE_SIZE = 8; // px (화면 고정)
  private static readonly ROTATE_HANDLE_SIZE = 10; // px
  private static readonly ROTATE_HANDLE_GAP = 20; // px (상단 중앙에서 위로)

  constructor(
    private container: HTMLElement,
    private virtualScroll: VirtualScroll,
    private showRotateHandle = false,
  ) {
    this.layer = document.createElement('div');
    this.layer.className = 'table-object-layer';
    this.layer.style.cssText = 'position:absolute;top:0;left:0;width:100%;height:100%;pointer-events:none;z-index:7;';
    const scrollContent = container.querySelector('#scroll-content');
    if (scrollContent) {
      scrollContent.appendChild(this.layer);
    }
  }

  /** 표 바운딩박스 기준으로 외곽선 + 핸들을 렌더링한다 */
  render(
    tableBBox: { pageIndex: number; x: number; y: number; width: number; height: number },
    zoom: number,
    angleDeg: number = 0,
    locked: boolean = false,
  ): void {
    if (angleDeg === 0) {
      this.renderMultiPage([tableBBox], zoom, locked);
      return;
    }
    // 회전된 도형: CSS 회전 테두리 + 실제 회전된 꼭짓점에 핸들 배치
    this.clear();
    this.ensureAttached();

    const scrollContent = this.container.querySelector('#scroll-content');
    const contentWidth = scrollContent?.clientWidth ?? 0;
    const pageOffset = this.virtualScroll.getPageOffset(tableBBox.pageIndex);
    const pageLeft = this.virtualScroll.getPageLeftResolved(tableBBox.pageIndex, contentWidth);

    const left = pageLeft + tableBBox.x * zoom;
    const top = pageOffset + tableBBox.y * zoom;
    const w = tableBBox.width * zoom;
    const h = tableBBox.height * zoom;
    const cx = left + w / 2;
    const cy = top + h / 2;

    const rad = angleDeg * Math.PI / 180;
    const cosA = Math.cos(rad);
    const sinA = Math.sin(rad);
    const rot = (lx: number, ly: number): [number, number] =>
      [cx + lx * cosA - ly * sinA, cy + lx * sinA + ly * cosA];

    // 외곽선 (CSS 회전)
    const border = document.createElement('div');
    border.style.cssText =
      `position:absolute;` +
      `left:${left}px;top:${top}px;` +
      `width:${w}px;height:${h}px;` +
      `border:1px solid #000;box-sizing:border-box;pointer-events:none;` +
      `transform:rotate(${angleDeg}deg);`;
    this.layer.appendChild(border);
    this.borders.push(border);

    // 8개 핸들 (실제 회전된 꼭짓점/변 중점)
    const hs = TableObjectRenderer.HANDLE_SIZE;
    const positions: { dir: HandleDirection; lx: number; ly: number }[] = [
      { dir: 'nw', lx: -w / 2, ly: -h / 2 },
      { dir: 'n',  lx: 0,      ly: -h / 2 },
      { dir: 'ne', lx:  w / 2, ly: -h / 2 },
      { dir: 'e',  lx:  w / 2, ly: 0      },
      { dir: 'se', lx:  w / 2, ly:  h / 2 },
      { dir: 's',  lx: 0,      ly:  h / 2 },
      { dir: 'sw', lx: -w / 2, ly:  h / 2 },
      { dir: 'w',  lx: -w / 2, ly: 0      },
    ];
    for (const pos of positions) {
      const [px, py] = rot(pos.lx, pos.ly);
      const el = createObjectHandle(px, py, hs, locked);
      this.layer.appendChild(el);
      this.handles.push({ dir: pos.dir, el, cx: px, cy: py });
    }

    // 회전 핸들 (도형 위쪽 방향으로 gap만큼 이동)
    if (this.showRotateHandle) {
      const rhs = TableObjectRenderer.ROTATE_HANDLE_SIZE;
      const rhalf = rhs / 2;
      const gap = TableObjectRenderer.ROTATE_HANDLE_GAP;
      const [topCx, topCy] = rot(0, -h / 2);
      const [rcx, rcy] = rot(0, -h / 2 - gap);

      if (!locked) {
        // 연결선 (SVG)
        const svgEl = document.createElement('div');
        svgEl.style.cssText = 'position:absolute;left:0;top:0;width:0;height:0;pointer-events:none;';
        const svg = createSvgRoot('', '');
        svg.style.position = 'absolute';
        svg.style.pointerEvents = 'none';
        svg.appendChild(createSvgLine(topCx, topCy, rcx, rcy, '#4CAF50', 1));
        svgEl.appendChild(svg);
        this.layer.appendChild(svgEl);
        this.extraEls.push(svgEl);
      }

      // 원형 회전 핸들
      const el = locked ? createObjectHandle(rcx, rcy, rhs, true) : document.createElement('div');
      if (!locked) {
        el.style.cssText =
          `position:absolute;` +
          `left:${rcx - rhalf}px;top:${rcy - rhalf}px;` +
          `width:${rhs}px;height:${rhs}px;` +
          `background:#4CAF50;border:1px solid #388E3C;border-radius:50%;box-sizing:border-box;pointer-events:none;`;
      }
      this.layer.appendChild(el);
      this.handles.push({ dir: 'rotate', el, cx: rcx, cy: rcy });
    }
  }

  /**
   * 다중 페이지 표 바운딩박스 기준으로 외곽선 + 핸들을 렌더링한다.
   * `tableHandles` = 표 개체 선택(한/글처럼 e·s·se 만 크기 손잡이, 나머지는 금지 표시).
   */
  renderMultiPage(
    bboxes: { pageIndex: number; x: number; y: number; width: number; height: number }[],
    zoom: number,
    locked: boolean = false,
    tableHandles: boolean = false,
  ): void {
    this.clear();
    this.ensureAttached();
    this.tableLocked = tableHandles && locked;
    if (bboxes.length === 0) return;

    const scrollContent = this.container.querySelector('#scroll-content');
    const contentWidth = scrollContent?.clientWidth ?? 0;

    for (const tableBBox of bboxes) {
      const pageOffset = this.virtualScroll.getPageOffset(tableBBox.pageIndex);
      const pageLeft = this.virtualScroll.getPageLeftResolved(tableBBox.pageIndex, contentWidth);

      const { left, top, width, height } = objectSelectionViewportBox(
        {
          pageIndex: tableBBox.pageIndex,
          x: tableBBox.x,
          y: tableBBox.y,
          w: tableBBox.width,
          h: tableBBox.height,
        },
        zoom,
        pageLeft,
        pageOffset,
      );

      // 외곽선 — HWP 스타일 (검은색 실선)
      const border = document.createElement('div');
      border.style.cssText =
        `position:absolute;` +
        `left:${left}px;top:${top}px;` +
        `width:${width}px;height:${height}px;` +
        `border:1px solid #000;box-sizing:border-box;pointer-events:none;`;
      this.layer.appendChild(border);
      this.borders.push(border);
    }

    // 각 페이지 bbox마다 8개 핸들 생성
    const hs = TableObjectRenderer.HANDLE_SIZE;
    for (const bbox of bboxes) {
      const pageOffset = this.virtualScroll.getPageOffset(bbox.pageIndex);
      const pageLeft = this.virtualScroll.getPageLeftResolved(bbox.pageIndex, contentWidth);
      const { left: l, top: t, width: w, height: h } = objectSelectionViewportBox(
        {
          pageIndex: bbox.pageIndex,
          x: bbox.x,
          y: bbox.y,
          w: bbox.width,
          h: bbox.height,
        },
        zoom,
        pageLeft,
        pageOffset,
      );

      const positions: { dir: HandleDirection; cx: number; cy: number }[] = [
        { dir: 'nw', cx: l, cy: t },
        { dir: 'n', cx: l + w / 2, cy: t },
        { dir: 'ne', cx: l + w, cy: t },
        { dir: 'e', cx: l + w, cy: t + h / 2 },
        { dir: 'se', cx: l + w, cy: t + h },
        { dir: 's', cx: l + w / 2, cy: t + h },
        { dir: 'sw', cx: l, cy: t + h },
        { dir: 'w', cx: l, cy: t + h / 2 },
      ];

      for (const pos of positions) {
        const el = tableHandles && !locked
          ? createTableHandle(pos.dir, pos.cx, pos.cy, hs)
          : createObjectHandle(pos.cx, pos.cy, hs, locked);
        this.layer.appendChild(el);
        this.handles.push({ dir: pos.dir, el, cx: pos.cx, cy: pos.cy });
      }

      // 회전 핸들 (그림/글상자 전용)
      if (this.showRotateHandle) {
        const rhs = TableObjectRenderer.ROTATE_HANDLE_SIZE;
        const rhalf = rhs / 2;
        const gap = TableObjectRenderer.ROTATE_HANDLE_GAP;
        const rcx = l + w / 2;
        const rcy = t - gap;

        if (!locked) {
          // 연결선: 상단 중앙 → 회전 핸들
          const line = document.createElement('div');
          line.style.cssText =
            `position:absolute;` +
            `left:${rcx}px;top:${rcy}px;` +
            `width:1px;height:${gap}px;` +
            `background:#4CAF50;pointer-events:none;`;
          this.layer.appendChild(line);
          this.extraEls.push(line);
        }

        // 원형 회전 핸들
        const el = locked ? createObjectHandle(rcx, rcy, rhs, true) : document.createElement('div');
        if (!locked) {
          el.style.cssText =
            `position:absolute;` +
            `left:${rcx - rhalf}px;top:${rcy - rhalf}px;` +
            `width:${rhs}px;height:${rhs}px;` +
            `background:#4CAF50;border:1px solid #388E3C;border-radius:50%;box-sizing:border-box;pointer-events:none;`;
        }
        this.layer.appendChild(el);
        this.handles.push({ dir: 'rotate', el, cx: rcx, cy: rcy });
      }
    }
  }

  /** 직선/연결선 개체 선택: 시작점/끝점 핸들 + 직선 표시 (연결선은 중간점 추가) */
  renderLine(
    lineBBox: { pageIndex: number; x1: number; y1: number; x2: number; y2: number;
                x: number; y: number; width: number; height: number },
    zoom: number,
    midPoint: { x: number; y: number } | undefined,
    showStraightGuide: boolean,
  ): void {
    this.clear();
    this.ensureAttached();

    const scrollContent = this.container.querySelector('#scroll-content');
    const contentWidth = scrollContent?.clientWidth ?? 0;
    const pageOffset = this.virtualScroll.getPageOffset(lineBBox.pageIndex);
    const pageLeft = this.virtualScroll.getPageLeftResolved(lineBBox.pageIndex, contentWidth);

    const sx = pageLeft + lineBBox.x1 * zoom;
    const sy = pageOffset + lineBBox.y1 * zoom;
    const ex = pageLeft + lineBBox.x2 * zoom;
    const ey = pageOffset + lineBBox.y2 * zoom;

    // 직선 표시 (SVG) — 연결선은 점선 불필요 (마커만 표시)
    if (showStraightGuide) {
      const svgEl = document.createElement('div');
      svgEl.style.cssText = 'position:absolute;left:0;top:0;width:100%;height:100%;pointer-events:none;';
      const svg = createSvgRoot('100%', '100%');
      svg.appendChild(createSvgLine(sx, sy, ex, ey, '#000', 1, '4,2'));
      svgEl.appendChild(svg);
      this.layer.appendChild(svgEl);
      this.extraEls.push(svgEl);
    }

    // 시작점/끝점 핸들 (사각형)
    const hs = TableObjectRenderer.HANDLE_SIZE;
    const half = hs / 2;
    const handlePoints: [HandleDirection, number, number][] = [
      ['sw', sx, sy],
      ['ne', ex, ey],
    ];
    // 연결선 중간점 핸들
    if (midPoint) {
      const mx = pageLeft + midPoint.x * zoom;
      const my = pageOffset + midPoint.y * zoom;
      handlePoints.push(['midpoint', mx, my]);
    }
    for (const [dir, cx, cy] of handlePoints) {
      const el = document.createElement('div');
      el.style.cssText =
        `position:absolute;` +
        `left:${cx - half}px;top:${cy - half}px;` +
        `width:${hs}px;height:${hs}px;` +
        `background:#fff;border:1px solid #000;box-sizing:border-box;pointer-events:none;`;
      this.layer.appendChild(el);
      this.handles.push({ dir, el, cx, cy });
    }
  }

  /** 마우스 좌표가 어떤 핸들 위인지 판별한다. scroll-content 기준 좌표. */
  getHandleAtPoint(x: number, y: number): HandleDirection | null {
    // 회전 핸들 우선 검사 (더 작은 원형이므로 먼저 체크)
    for (const h of this.handles) {
      if (h.dir === 'rotate') {
        const rt = TableObjectRenderer.ROTATE_HANDLE_SIZE / 2 + 2;
        if (Math.abs(x - h.cx) <= rt && Math.abs(y - h.cy) <= rt) {
          return h.dir;
        }
      }
    }
    const tolerance = TableObjectRenderer.HANDLE_SIZE / 2 + 2;
    for (const h of this.handles) {
      if (h.dir === 'rotate') continue;
      if (Math.abs(x - h.cx) <= tolerance && Math.abs(y - h.cy) <= tolerance) {
        return h.dir;
      }
    }
    return null;
  }

  /** 모든 오버레이를 제거한다 */
  clear(): void {
    for (const b of this.borders) b.remove();
    this.borders = [];
    for (const h of this.handles) h.el.remove();
    this.handles = [];
    for (const el of this.extraEls) el.remove();
    this.extraEls = [];
    this.clearDragPreview();
  }

  /** 핸들·연결선은 남긴 채 테두리만 제거한다 (드래그 예비선 교체용) */
  private clearBordersOnly(): void {
    for (const b of this.borders) b.remove();
    this.borders = [];
  }

  /** 드래그 예비선을 제거한다 */
  clearDragPreview(): void {
    if (this.previewEl) {
      this.previewEl.remove();
      this.previewEl = null;
    }
  }

  /** 핸들은 그대로 두고 회전각이 적용된 드래그 예비 테두리만 렌더링한다 */
  renderDragPreview(
    bbox: { pageIndex: number; x: number; y: number; width: number; height: number },
    zoom: number,
    angleDeg: number = 0,
  ): void {
    this.clearBordersOnly();
    this.clearDragPreview();
    this.ensureAttached();

    const scrollContent = this.container.querySelector('#scroll-content');
    const contentWidth = scrollContent?.clientWidth ?? 0;
    const pageOffset = this.virtualScroll.getPageOffset(bbox.pageIndex);
    const pageLeft = this.virtualScroll.getPageLeftResolved(bbox.pageIndex, contentWidth);

    const left = pageLeft + bbox.x * zoom;
    const top = pageOffset + bbox.y * zoom;
    const width = bbox.width * zoom;
    const height = bbox.height * zoom;

    const el = document.createElement('div');
    el.style.cssText =
      `position:absolute;` +
      `left:${left}px;top:${top}px;` +
      `width:${width}px;height:${height}px;` +
      `border:1px solid #000;box-sizing:border-box;pointer-events:none;`;
    if (angleDeg !== 0) {
      el.style.transform = `rotate(${angleDeg}deg)`;
    }
    this.layer.appendChild(el);
    this.previewEl = el;
  }

  /**
   * [#10403] 표 손잡이 크기 끌기 안내선 — 한/글처럼 표는 다시 그리지 않고 마우스 자리에 편집 화면 끝에서 끝까지
   * 점선만 그린다(se 십자, e 세로선, s 가로선). `x`·`y` 는 scroll-content 좌표(px). 선택 테두리·손잡이는 그대로 둔다.
   */
  renderSizeGuides(x: number, y: number, vertical: boolean, horizontal: boolean): void {
    this.clearDragPreview();
    this.ensureAttached();
    const scrollContent = this.container.querySelector('#scroll-content') as HTMLElement | null;
    // 보이는 편집 화면(스크롤 영역)을 scroll-content 좌표로 — 그 끝에서 끝까지 긋는다.
    const view = this.container.getBoundingClientRect();
    const content = scrollContent?.getBoundingClientRect() ?? view;
    const left = view.left - content.left;
    const top = view.top - content.top;
    const width = this.container.clientWidth;
    const height = this.container.clientHeight;
    const box = document.createElement('div');
    box.className = 'table-size-guides';
    box.style.cssText = 'position:absolute;left:0;top:0;width:0;height:0;pointer-events:none;';
    if (vertical) {
      const v = document.createElement('div');
      v.className = 'table-size-guide-v';
      v.style.cssText =
        `position:absolute;left:${Math.round(x)}px;top:${top}px;width:0;height:${height}px;` +
        `border-left:1px dashed #000;pointer-events:none;`;
      box.appendChild(v);
    }
    if (horizontal) {
      const h = document.createElement('div');
      h.className = 'table-size-guide-h';
      h.style.cssText =
        `position:absolute;left:${left}px;top:${Math.round(y)}px;width:${width}px;height:0;` +
        `border-top:1px dashed #000;pointer-events:none;`;
      box.appendChild(h);
    }
    this.layer.appendChild(box);
    this.previewEl = box;
  }

  /** 레이어가 DOM에 없으면 재부착한다 */
  private ensureAttached(): void {
    if (this.layer.parentElement) return;
    const scrollContent = this.container.querySelector('#scroll-content');
    if (scrollContent) {
      scrollContent.appendChild(this.layer);
    }
  }

  dispose(): void {
    this.clear();
    this.layer.remove();
  }
}
