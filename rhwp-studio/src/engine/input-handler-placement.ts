/**
 * 글상자·다각형 배치(placement) — input-handler에서 순수 이동(#11291 S1).
 * 클래스에는 위임 래퍼만 남는다. 로직 무변경.
 */
import { log } from '../core/log.ts';
import type { InputHandler } from './input-handler.ts';
import { SVG_NS, setSvgAttrs, createOverlaySvg, appendOverlayLine, createOverlayLabel } from './overlay-svg.ts';

/** 다각형 그리기: 꼭짓점 추가 (클릭) */
export function polygonAddPoint(this: InputHandler, clientX: number, clientY: number): void {
  this.polygonPoints.push({ x: clientX, y: clientY });
  this.updatePolygonOverlay(clientX, clientY);
}

/** 다각형 그리기: 마우스 이동 시 프리뷰 갱신 */
export function updatePolygonOverlay(this: InputHandler, mx: number, my: number): void {
  this.polygonMousePos = { x: mx, y: my };
  if (!this.polygonOverlay) {
    this.polygonOverlay = document.createElement('div');
    this.polygonOverlay.style.cssText =
      'position:fixed;left:0;top:0;width:100vw;height:100vh;pointer-events:none;z-index:9999;';
    document.body.appendChild(this.polygonOverlay);
  }
  const pts = this.polygonPoints;
  if (pts.length === 0) {
    this.polygonOverlay.replaceChildren();
    return;
  }

  const svg = createOverlaySvg();
  // 확정된 변
  for (let i = 0; i < pts.length - 1; i++) {
    appendOverlayLine(svg, pts[i].x, pts[i].y, pts[i + 1].x, pts[i + 1].y);
  }
  // 마지막 점 → 마우스 위치 (프리뷰)
  const last = pts[pts.length - 1];
  appendOverlayLine(svg, last.x, last.y, mx, my, true);
  // 꼭짓점 마커
  for (const p of pts) {
    const circle = document.createElementNS(SVG_NS, 'circle');
    setSvgAttrs(circle, {
      cx: p.x,
      cy: p.y,
      r: 3,
      fill: '#fff',
      stroke: '#333',
      'stroke-width': 1,
    });
    svg.appendChild(circle);
  }
  // 크기 표시
  const allX = [...pts.map(p => p.x), mx];
  const allY = [...pts.map(p => p.y), my];
  const minX = Math.min(...allX), maxX = Math.max(...allX);
  const minY = Math.min(...allY), maxY = Math.max(...allY);
  const zoom = this.viewportManager.getZoom();
  const wMm = ((maxX - minX) / zoom * 25.4 / 96).toFixed(1);
  const hMm = ((maxY - minY) / zoom * 25.4 / 96).toFixed(1);
  const sizeLabel = createOverlayLabel(maxX + 4, maxY + 4, `${wMm} × ${hMm} mm`);

  this.polygonOverlay.replaceChildren(svg, sizeLabel);
}

/** 다각형 그리기: 완료 (더블클릭 또는 시작점 근접) */
export function finishPolygonDrawing(this: InputHandler): void {
  const pts = this.polygonPoints;
  if (pts.length < 2) { this.cancelPolygonDrawing(); return; }

  // 화면 좌표 → 종이 좌표 (HWPUNIT)
  const zoom = this.viewportManager.getZoom();
  const scrollContent = this.container.querySelector('#scroll-content');
  const contentRect = scrollContent?.getBoundingClientRect();
  if (!contentRect) { this.cancelPolygonDrawing(); return; }

  // bbox 계산
  const xs = pts.map(p => p.x), ys = pts.map(p => p.y);
  const minX = Math.min(...xs), minY = Math.min(...ys);
  const maxX = Math.max(...xs), maxY = Math.max(...ys);
  const wPx = (maxX - minX) / zoom;
  const hPx = (maxY - minY) / zoom;
  const wHwp = Math.round(wPx * 75);
  const hHwp = Math.round(hPx * 75);

  // 종이 좌표로 오프셋 계산
  const centerX = (minX + maxX) / 2;
  const centerY = (minY + maxY) / 2;
  const cX = centerX - contentRect.left;
  const cY = centerY - contentRect.top;
  const pageIdx = this.virtualScroll.getPageAtPoint(cX, cY);
  const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
  const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, (scrollContent as HTMLElement).clientWidth);
  const paperX = ((cX - pageLeft) / zoom) * 75;
  const paperY = ((cY - pageOffset) / zoom) * 75;
  const horzOffset = Math.max(0, Math.round(paperX - wHwp / 2));
  const vertOffset = Math.max(0, Math.round(paperY - hHwp / 2));

  // 꼭짓점을 HWPUNIT 로컬 좌표로 변환 (bbox 기준)
  const pointsHwp = pts.map(p => ({
    x: Math.round(((p.x - minX) / zoom) * 75),
    y: Math.round(((p.y - minY) / zoom) * 75),
  }));

  // 커서 위치
  const cursorPos = this.cursor.getPosition();
  const sec = cursorPos.sectionIndex;
  const paraIdx = cursorPos.paragraphIndex;
  const charOffset = cursorPos.charOffset;

  try {
    const result = this.wasm.createShapeControl({
      sectionIdx: sec,
      paraIdx,
      charOffset,
      width: wHwp || 2250,
      height: hHwp || 2250,
      horzOffset,
      vertOffset,
      shapeType: 'polygon',
      polygonPoints: pointsHwp,
    });
    if (result.ok) {
      this.eventBus.emit('document-changed');
      this.cursor.enterPictureObjectSelectionDirect(sec, result.paraIdx, result.controlIdx, 'shape');
      this.caret.hide();
      this.selectionRenderer.clear();
      this.renderPictureObjectSelection();
      this.eventBus.emit('picture-object-selection-changed', true);
    }
  } catch (err) {
    log.warn('[InputHandler] 다각형 삽입 실패:', err);
  }

  this.cancelPolygonDrawing();
}

/** 다각형 그리기: 취소 */
export function cancelPolygonDrawing(this: InputHandler): void {
  this.polygonDrawingMode = false;
  this.polygonPoints = [];
  this.polygonMousePos = null;
  if (this.polygonOverlay) {
    this.polygonOverlay.remove();
    this.polygonOverlay = null;
  }
  this.container.style.cursor = '';
}

/** 글상자 배치 모드 취소 */
export function cancelTextboxPlacement(this: InputHandler): void {
  this.textboxPlacementMode = false;
  this.textboxPlacementDrag = null;
  this.hideTextboxPlacementOverlay();
  this.container.style.cursor = '';
}

/** 도형 배치 오버레이 표시/갱신 (도형 타입별 SVG) */
export function showTextboxPlacementOverlay(this: InputHandler, x1: number, y1: number, x2: number, y2: number, shiftKey = false): void {
  if (!this.textboxPlacementOverlay) {
    this.textboxPlacementOverlay = document.createElement('div');
    this.textboxPlacementOverlay.style.cssText =
      'position:fixed;left:0;top:0;width:100vw;height:100vh;pointer-events:none;z-index:9999;';
    document.body.appendChild(this.textboxPlacementOverlay);
  }
  const type = this.shapePlacementType;

  const zoom = this.viewportManager.getZoom();
  const left = Math.min(x1, x2);
  const top = Math.min(y1, y2);
  const w = Math.abs(x2 - x1);
  const h = Math.abs(y2 - y1);
  // mm 크기 계산 (96dpi 기준: 1px = 25.4/96 mm)
  const wMm = (w / zoom * 25.4 / 96).toFixed(1);
  const hMm = (h / zoom * 25.4 / 96).toFixed(1);
  const sizeLabel = createOverlayLabel(left + w + 4, top + h + 4, `${wMm} × ${hMm} mm`);

  const svg = createOverlaySvg();
  let customLabel: HTMLDivElement | null = null;
  if (type === 'line') {
    let ex = x2, ey = y2;
    if (shiftKey) {
      const dx = x2 - x1, dy = y2 - y1;
      const angle = Math.atan2(dy, dx);
      const snapAngle = Math.round(angle / (Math.PI / 4)) * (Math.PI / 4);
      const dist = Math.sqrt(dx * dx + dy * dy);
      ex = x1 + dist * Math.cos(snapAngle);
      ey = y1 + dist * Math.sin(snapAngle);
    }
    if (this.textboxPlacementDrag && shiftKey) {
      this.textboxPlacementDrag.currentClientX = ex;
      this.textboxPlacementDrag.currentClientY = ey;
    }
    appendOverlayLine(svg, x1, y1, ex, ey, true);
    // 직선: 길이 표시
    const lenPx = Math.hypot(ex - x1, ey - y1);
    const lenMm = (lenPx / zoom * 25.4 / 96).toFixed(1);
    const mx = (x1 + ex) / 2, my = (y1 + ey) / 2;
    customLabel = createOverlayLabel(mx + 8, my + 8, `${lenMm} mm`);
  } else if (type === 'ellipse') {
    const cx = left + w / 2, cy = top + h / 2;
    const ellipse = document.createElementNS(SVG_NS, 'ellipse');
    setSvgAttrs(ellipse, {
      cx,
      cy,
      rx: w / 2,
      ry: h / 2,
      fill: 'rgba(0,0,0,0.05)',
      stroke: '#333',
      'stroke-width': 2,
      'stroke-dasharray': '6,3',
    });
    svg.appendChild(ellipse);
  } else if (type === 'arc') {
    // 호: 사각형에 내접하는 타원의 1/4 호
    // 우상 사분면: 상단 중앙 → 우측 중앙
    const rx = w / 2, ry = h / 2;
    if (rx > 1 && ry > 1) {
      const cx = left + w / 2, cy = top + h / 2;
      // 시작: 상단 중앙 (cx, top), 끝: 우측 중앙 (left+w, cy)
      const path = document.createElementNS(SVG_NS, 'path');
      setSvgAttrs(path, {
        d: `M ${cx} ${top} A ${rx} ${ry} 0 0 1 ${left + w} ${cy}`,
        fill: 'none',
        stroke: '#333',
        'stroke-width': 2,
        'stroke-dasharray': '6,3',
      });
      svg.appendChild(path);
      // 보조선: 내접 사각형
      const guide = document.createElementNS(SVG_NS, 'rect');
      setSvgAttrs(guide, {
        x: left,
        y: top,
        width: w,
        height: h,
        fill: 'none',
        stroke: '#ccc',
        'stroke-width': 1,
        'stroke-dasharray': '3,3',
      });
      svg.appendChild(guide);
    }
  } else if (type === 'polygon') {
    // 다각형: 삼각형 프리뷰
    const tx = left + w / 2, ty = top;
    const polygon = document.createElementNS(SVG_NS, 'polygon');
    setSvgAttrs(polygon, {
      points: `${tx},${ty} ${left + w},${top + h} ${left},${top + h}`,
      fill: 'rgba(0,0,0,0.05)',
      stroke: '#333',
      'stroke-width': 2,
      'stroke-dasharray': '6,3',
    });
    svg.appendChild(polygon);
  } else {
    // rectangle / textbox
    const rect = document.createElementNS(SVG_NS, 'rect');
    setSvgAttrs(rect, {
      x: left,
      y: top,
      width: w,
      height: h,
      fill: 'rgba(0,0,0,0.05)',
      stroke: '#333',
      'stroke-width': 2,
      'stroke-dasharray': '6,3',
    });
    svg.appendChild(rect);
  }

  const label = customLabel || (w > 5 || h > 5 ? sizeLabel : null);
  this.textboxPlacementOverlay.replaceChildren(...(label ? [svg, label] : [svg]));
}

/** 도형 배치 오버레이 제거 */
export function hideTextboxPlacementOverlay(this: InputHandler): void {
  if (this.textboxPlacementOverlay) {
    this.textboxPlacementOverlay.remove();
    this.textboxPlacementOverlay = null;
  }
}

/** 글상자 배치 완료: 마우스업 시 호출 */
export function finishTextboxPlacement(this: InputHandler, _e: MouseEvent): void {
  const drag = this.textboxPlacementDrag;
  if (!drag) { this.cancelTextboxPlacement(); return; }

  this.hideTextboxPlacementOverlay();

  // 커서 위치에 도형 컨트롤 삽입 (한컴 동작: 커서 위치에 인라인 컨트롤 배치)
  const cursorPos = this.cursor.getPosition();
  const hit = {
    sectionIndex: cursorPos.sectionIndex,
    paragraphIndex: cursorPos.paragraphIndex,
    charOffset: cursorPos.charOffset,
  };
  if (hit.sectionIndex === undefined) { this.cancelTextboxPlacement(); return; }

  const sec = hit.sectionIndex;
  const paraIdx = hit.paragraphIndex;
  const charOffset = hit.charOffset;

  // 크기 결정
  const zoom = this.viewportManager.getZoom();
  let wPx: number, hPx: number;
  if (drag.isDragging) {
    wPx = Math.abs(drag.currentClientX - drag.startClientX) / zoom;
    hPx = Math.abs(drag.currentClientY - drag.startClientY) / zoom;
    const isLineType = this.shapePlacementType === 'line' || this.shapePlacementType.startsWith('connector-');
    if (!isLineType) {
      if (wPx < 10) wPx = 10;
      if (hPx < 10) hPx = 10;
    }
  } else {
    // 클릭만 한 경우
    const mm30 = 30 * 96 / 25.4; // ≈113.4 px
    if (this.shapePlacementType === 'line' || this.shapePlacementType.startsWith('connector-')) {
      wPx = mm30; hPx = 0; // 수평 직선/연결선
    } else {
      wPx = mm30; hPx = mm30;
    }
  }

  // px → HWPUNIT (1px = 75 HWPUNIT at 96 DPI)
  let wHwp = Math.round(wPx * 75);
  let hHwp = Math.round(hPx * 75);

  // 열 폭 초과 시 비례 축소
  try {
    const pageDef = this.wasm.getPageDef(sec);
    const colWidth = pageDef.width - pageDef.marginLeft - pageDef.marginRight;
    if (wHwp > colWidth) {
      const ratio = colWidth / wHwp;
      wHwp = Math.round(colWidth);
      hHwp = Math.round(hHwp * ratio);
    }
  } catch { /* 페이지 정보 없으면 그대로 */ }

  // 도형 위치 계산 (종이 기준 오프셋, HWPUNIT)
  // [Task #1280 v2] 글상자도 floating(InFrontOfText)으로 삽입하므로 종이 기준 오프셋을
  //   계산한다(기존 사각형 등과 동일 경로). 수정 전엔 글상자만 인라인이라 offset=0 으로 스킵했다.
  let horzOffset = 0;
  let vertOffset = 0;
  {
    // 드래그 영역 중심점의 화면 좌표
    const centerX = (drag.startClientX + drag.currentClientX) / 2;
    const centerY = (drag.startClientY + drag.currentClientY) / 2;
    // 화면 좌표 → 종이 좌표 (px, 줌 보정 전)
    const scrollContent = this.container.querySelector('#scroll-content');
    if (scrollContent) {
      const contentRect = scrollContent.getBoundingClientRect();
      const cX = centerX - contentRect.left;
      const cY = centerY - contentRect.top;
      const pageIdx = this.virtualScroll.getPageAtPoint(cX, cY);
      const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
      const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, scrollContent.clientWidth);
      // 종이 좌표 (px → HWPUNIT)
      const paperX = ((cX - pageLeft) / zoom) * 75;
      const paperY = ((cY - pageOffset) / zoom) * 75;
      // 도형 좌상단 = 중심점 - 반폭/반높이
      horzOffset = Math.max(0, Math.round(paperX - wHwp / 2));
      vertOffset = Math.max(0, Math.round(paperY - hHwp / 2));
    }
  }

  // 직선 방향 결정: 드래그 시작→끝의 X/Y 방향
  let lineFlipX = false;
  let lineFlipY = false;
  if ((this.shapePlacementType === 'line' || this.shapePlacementType.startsWith('connector-')) && drag.isDragging) {
    lineFlipX = drag.currentClientX < drag.startClientX;
    lineFlipY = drag.currentClientY < drag.startClientY;
  }

  // WASM 호출로 도형 생성
  try {
    // [Task #1280 v2] 삽입 글상자는 한컴 정답값 floating(treat_as_char=false) + 글앞으로
    //   (InFrontOfText)로 생성한다. 그래야 글상자 위 어울림(Square) 이미지가 글상자 뒤로 가고
    //   (plane 3>2), 로드된 기존 글상자(이미 floating)와도 정합한다.
    const isTextbox = this.shapePlacementType === 'textbox';
    const result = this.wasm.createShapeControl({
      sectionIdx: sec,
      paraIdx,
      charOffset,
      width: wHwp,
      height: hHwp,
      horzOffset,
      vertOffset,
      shapeType: this.shapePlacementType,
      lineFlipX,
      lineFlipY,
      ...(isTextbox ? { treatAsChar: false, textWrap: 'InFrontOfText' } : {}),
    });
    if (result.ok && isTextbox) {
      this.eventBus.emit('document-changed');
      // 한컴 동작: 그린 글상자는 바로 그 안에 글을 쓰는 상태로 들어간다.
      //   개체 선택 상태로 두면 이어 친 글자가 글상자에 들어가지 않는다.
      // 그리기 전에 선택돼 있던 개체·표는 먼저 해제한다(조절점·선택 알림 포함). 남겨 두면 편집
      //   커서는 새 글상자에 있어도 Backspace·Delete가 이전 개체 삭제로 간다.
      this.exitPictureObjectSelectionIfNeeded();
      if (this.cursor.isInTableObjectSelection()) {
        this.cursor.exitTableObjectSelection();
        this.eventBus.emit('table-object-selection-changed', false);
      }
      this.enterTextboxEditing(sec, result.paraIdx, result.controlIdx);
    } else if (result.ok) {
      this.eventBus.emit('document-changed');
      // 생성된 도형을 선택 상태로 진입
      const selType = (this.shapePlacementType === 'line' || this.shapePlacementType.startsWith('connector-')) ? 'line' : 'shape';
      this.cursor.enterPictureObjectSelectionDirect(sec, result.paraIdx, result.controlIdx, selType);
      this.caret.hide();
      this.selectionRenderer.clear();
      this.renderPictureObjectSelection();
      this.eventBus.emit('picture-object-selection-changed', true);
    }
  } catch (err) {
    log.warn('[InputHandler] 글상자 삽입 실패:', err);
  }

  // 모드 종료
  this.textboxPlacementMode = false;
  this.textboxPlacementDrag = null;
  this.container.style.cursor = '';
}
