// 오버레이 SVG 공용 helper — input-handler에서 순수 이동(#11291 S1). 로직 무변경.
export const SVG_NS = 'http://www.w3.org/2000/svg';

export function createOverlaySvg(): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, 'svg');
  svg.style.width = '100%';
  svg.style.height = '100%';
  svg.style.overflow = 'visible';
  return svg;
}

export function setSvgAttrs(el: SVGElement, attrs: Record<string, string | number>): void {
  for (const [key, value] of Object.entries(attrs)) {
    el.setAttribute(key, String(value));
  }
}

export function appendOverlayLine(
  svg: SVGSVGElement,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  dashed = false,
): void {
  const line = document.createElementNS(SVG_NS, 'line');
  setSvgAttrs(line, {
    x1,
    y1,
    x2,
    y2,
    stroke: '#333',
    'stroke-width': 2,
  });
  if (dashed) line.setAttribute('stroke-dasharray', '6,3');
  svg.appendChild(line);
}

export function createOverlayLabel(x: number, y: number, text: string): HTMLDivElement {
  const label = document.createElement('div');
  label.style.cssText =
    `position:fixed;left:${x}px;top:${y}px;` +
    'background:rgba(0,0,0,0.75);color:#fff;font-size:11px;padding:2px 6px;' +
    'border-radius:3px;white-space:nowrap;pointer-events:none';
  label.textContent = text;
  return label;
}

/** 연속 형광펜 모드 커서: 펜 몸통을 선택한 색으로 칠한 SVG (핫스팟 = 펜촉) */
export function highlightPenCursor(color: string): string {
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' width='20' height='20' viewBox='0 0 20 20'>`
    + `<path d='M13 2l5 5-9 9H4v-5z' fill='${color}' stroke='#333' stroke-width='1.2'/>`
    + `<path d='M2 18h7' stroke='${color}' stroke-width='2.5'/></svg>`;
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}") 2 18, text`;
}
