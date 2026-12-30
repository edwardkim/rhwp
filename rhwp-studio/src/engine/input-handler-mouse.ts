/** input-handler mouse methods — extracted from InputHandler class */
/* eslint-disable @typescript-eslint/no-explicit-any */

import { clearHyperlinkHover, hyperlinkAtPointer, hoverHyperlink, rememberHyperlinkClick, followHyperlinkClick } from './input-handler-hyperlink';
import { hyperlinkTarget } from '@/core/hyperlink';
import type { CellPathEntry, CellPathLike, DocumentPosition, HitTestResult } from '@/core/types';
import type { MemoInfo } from '@/core/memo-editor';
import { t } from '../i18n/index.ts';
import type { ContextMenuItem } from '@/ui/context-menu';
import { chartTargetFromSelection, matchChartRef } from '@/core/chart-data-target';
import * as _connector from './input-handler-connector';
import { inlineSource, inlinePosition, insideSource, previewInlineDrop } from './inline-control-drag';
import type { WasmBridge } from '@/core/wasm-bridge';
import { MoveConnectorMidpointCommand, MoveLineEndpointCommand, SetZOrderCommand } from './command';
import { computeLineEndpointRecord } from './object-drag-record';
import { emitHeaderFooterModeChanged } from './header-footer-mode';
import { cacheTableCellBboxes, ensureTableCellBboxCache } from './table-bbox-cache';
import { isNestedCellDescendantOfControl } from './picture-hit-policy';
import { MIN_SIZE_HWP } from './picture-resize';
import { shouldStartPersistentTableResize } from './table-resize-updates';
import {
  isDropInsideView,
  isTableHandleDragStarted,
  isTableLockedHandle,
  isTableSizeHandle,
  tableHandleCursor,
  tableHandleGuides,
  tableHandleTargetSize,
  type TableSizeHandle,
} from './table-handle-resize';

/** 묶음 안쪽 글상자로 적중한 경우에도 테두리는 개체 선택에 남긴다. */
function isGroupTextHit(
  self: any, group: { sec: number; ppi: number; ci: number; cellPath?: CellPathLike },
  hit: HitTestResult, pageX: number, pageY: number,
): boolean {
  return isNestedCellDescendantOfControl(
    { secIdx: group.sec, paraIdx: group.ppi, controlIdx: group.ci, cellPath: group.cellPath },
    { secIdx: hit.sectionIndex, paraIdx: hit.parentParaIndex, cellPath: hit.cellPath },
  ) && !self.isShapeBorderClick(pageX, pageY, group);
}

function protectedCellKey(hit: any): string | null {
  if (!hit || hit.isTextBox) return null;
  if (
    hit.parentParaIndex === undefined ||
    hit.controlIndex === undefined ||
    hit.cellIndex === undefined
  ) return null;
  if ((hit.cellPath?.length ?? 0) > 1) return null;
  return `${hit.sectionIndex}:${hit.parentParaIndex}:${hit.controlIndex}:${hit.cellIndex}`;
}

function isProtectedCellHit(self: any, hit: any): boolean {
  const key = protectedCellKey(hit);
  if (!key) return false;
  if (self.protectedCellHitCache?.key === key) {
    return self.protectedCellHitCache.protected === true;
  }

  let protectedCell = false;
  try {
    protectedCell = self.wasm.getCellProperties(
      hit.sectionIndex,
      hit.parentParaIndex,
      hit.controlIndex,
      hit.cellIndex,
    ).cellProtect === true;
  } catch { /* 보호 셀 판별 실패 시 일반 셀로 처리 */ }
  self.protectedCellHitCache = { key, protected: protectedCell };
  return protectedCell;
}

function showProtectedCellHover(self: any, e: Pick<MouseEvent, 'clientX' | 'clientY'>): void {
  if (!self.protectedCellHoverEl) {
    const el = document.createElement('div');
    el.className = 'protected-cell-hover-guard';
    el.setAttribute('aria-hidden', 'true');
    el.textContent = '×';
    document.body.appendChild(el);
    self.protectedCellHoverEl = el;
  }
  self.protectedCellHoverEl.style.left = `${e.clientX + 12}px`;
  self.protectedCellHoverEl.style.top = `${e.clientY + 12}px`;
  self.protectedCellHoverEl.style.display = 'flex';
  self.container.style.cursor = 'not-allowed';
}

function hideProtectedCellHover(self: any): void {
  if (self.protectedCellHoverEl) {
    self.protectedCellHoverEl.style.display = 'none';
  }
  if (self.container.style.cursor === 'not-allowed') {
    self.container.style.cursor = '';
  }
}

function selectTableObject(
  this: any,
  tableRef: { sec: number; ppi: number; ci: number; cellPath?: CellPathEntry[] },
): void {
  hideProtectedCellHover(this);
  this.cursor.clearSelection();
  this.cursor.exitCellSelectionMode();
  this.cellSelectionRenderer?.clear();
  this.exitPictureObjectSelectionIfNeeded();
  this.cursor.enterTableObjectSelectionDirect(tableRef.sec, tableRef.ppi, tableRef.ci, tableRef.cellPath);
  this.active = true;
  this.caret.hide();
  this.fieldMarker.hide();
  this.selectionRenderer.clear();
  this.tableResizeRenderer?.clear();
  this.renderTableObjectSelection();
  this.eventBus.emit('table-object-selection-changed', true);
  this.eventBus.emit('command-state-changed');
  this.textarea.focus();
}

/**
 * [#10403] 고른 표의 크기 손잡이(e·s·se) 누르기 → 「손잡이 끌기 대기」. 화면 3px 넘게 움직이면 끌기
 * (안내선만 그림), 놓으면 엔진 `scaleTableByPath` 한 번. 규칙은 table-handle-resize.ts 머리말(한/글 2022 실측).
 * 표 크기를 못 읽으면 false(호출부가 예전처럼 처리).
 */
function startTableHandlePress(this: any, e: MouseEvent, handle: TableSizeHandle, ref: any): boolean {
  try {
    const nested = (ref.cellPath?.length ?? 0) > 1;
    const tp: any = nested
      ? this.wasm.getTablePropertiesByPath(ref.sec, ref.ppi, ref.cellPath)
      : this.wasm.getTableProperties(ref.sec, ref.ppi, ref.ci);
    if (tp.sizeProtect) {
      // 크기 손잡이에서 시작한 입력이 표 옮기기로 넘어가지 않도록 여기서 소비한다.
      e.preventDefault();
      return true;
    }
    const startWidth = Number(tp.tableWidth) || 0;
    const startHeight = Number(tp.tableHeight) || 0;
    if (startWidth <= 0 || startHeight <= 0) return false;
    const path = nested
      ? ref.cellPath.map((p: any) => ({ ...p }))
      : [{ controlIndex: ref.ci, cellIndex: 0, cellParaIndex: 0 }];
    this.tableHandleDragState = {
      handle,
      sec: ref.sec,
      ppi: ref.ppi,
      pathJson: JSON.stringify(path),
      startClientX: e.clientX,
      startClientY: e.clientY,
      startWidth,
      startHeight,
      started: false,
    };
  } catch {
    return false;
  }
  e.preventDefault();
  this.container.style.cursor = tableHandleCursor(handle);
  document.addEventListener('mousemove', this.onMouseMoveBound);
  document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
  this.textarea.focus();
  return true;
}

/** 손잡이 끌기 중 마우스 이동 — 3px 넘으면 끌기 시작, 그 뒤로 마우스 자리에 점선 안내선. 표는 다시 그리지 않는다. */
function updateTableHandleDrag(this: any, e: MouseEvent): void {
  const st = this.tableHandleDragState;
  if (!st) return;
  if (!st.started) {
    if (!isTableHandleDragStarted(e.clientX - st.startClientX, e.clientY - st.startClientY)) return;
    st.started = true;
  }
  const sc = this.container.querySelector('#scroll-content');
  if (!sc || !this.tableObjectRenderer) return;
  const cr = sc.getBoundingClientRect();
  const g = tableHandleGuides(st.handle);
  this.tableObjectRenderer.renderSizeGuides(e.clientX - cr.left, e.clientY - cr.top, g.vertical, g.horizontal);
  this.container.style.cursor = tableHandleCursor(st.handle);
}

/** 손잡이 끌기 상태·안내선·문서 이동 듣기를 거둔다(표 개체 선택은 그대로). */
export function cancelTableHandleDrag(this: any): void {
  if (!this.tableHandleDragState) return;
  this.tableHandleDragState = null;
  this.tableObjectRenderer?.clearDragPreview();
  this.container.style.cursor = '';
  document.removeEventListener('mousemove', this.onMouseMoveBound);
}

/**
 * 손잡이 끌기 놓기 — 끌지 않았거나 편집 화면 밖에서 놓으면 아무것도 안 바꾼다(취소).
 * 화면 이동량 ÷ 확대 비율 → HWPUNIT 로 새 표 크기를 정해 엔진 연산 한 번 + 스냅샷 되돌리기 한 번. 표 개체 선택은 유지.
 */
function finishTableHandleDrag(this: any, e: MouseEvent): void {
  const st = this.tableHandleDragState;
  cancelTableHandleDrag.call(this);
  const ref = this.cursor.getSelectedTableRef();
  if (!st || !st.started || !ref) return;
  if (!isDropInsideView(e.clientX, e.clientY, this.container.getBoundingClientRect())) return;
  const { width, height } = tableHandleTargetSize(
    st.handle, st.startWidth, st.startHeight,
    e.clientX - st.startClientX, e.clientY - st.startClientY,
    this.viewportManager.getZoom(),
  );
  if (!width && !height) return;
  try {
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'scaleTableByHandle',
      operation: (wasm: any) => {
        const result = wasm.scaleTableByPath(st.sec, st.ppi, st.pathJson, width, height);
        // 엔진이 아무것도 안 바꿨으면(이미 최소 등) 되돌리기 기록을 남기지 않는다.
        if (result?.changed === false) return null;
        return this.cursor.getPosition();
      },
    });
  } catch (err) {
    console.warn('[InputHandler] scaleTableByPath 실패:', err);
  }
  // 한/글처럼 끝난 뒤에도 그 표를 개체로 고른 채 둔다(새 크기로 손잡이를 다시 그림).
  selectTableObject.call(this, { sec: ref.sec, ppi: ref.ppi, ci: ref.ci, cellPath: ref.cellPath });
}

function selectOleObjectFromHit(this: any, oleHit: any): void {
  hideProtectedCellHover(this);
  this.cursor.clearSelection();
  this.cursor.exitCellSelectionMode();
  this.cellSelectionRenderer?.clear();
  this.exitPictureObjectSelectionIfNeeded();
  this.cursor.enterPictureObjectSelectionDirect(
    oleHit.sec,
    oleHit.ppi,
    oleHit.ci,
    'ole',
    oleHit.cellIdx,
    oleHit.cellParaIdx,
    oleHit.headerFooter,
    oleHit.outerTableControlIdx,
    oleHit.cellPath,
    oleHit.noteRef,
  );
  this.active = true;
  this.caret.hide();
  this.fieldMarker.hide();
  this.selectionRenderer.clear();
  this.renderPictureObjectSelection();
  this.eventBus.emit('picture-object-selection-changed', true);
  this.eventBus.emit('command-state-changed');
  this.textarea.focus();
}

/**
 * 연결선은 표 셀·글상자 위에 그려질 수 있다. 본문 hit-test를 먼저 처리하면 그
 * 컨테이너가 선택을 소비하므로, 선 자체의 적중을 먼저 객체 선택으로 확정한다.
 */
function selectLineObjectFromHit(this: any, lineHit: any): void {
  this.cursor.clearSelection();
  this.exitPictureObjectSelectionIfNeeded();
  this.cursor.enterPictureObjectSelectionDirect(
    lineHit.sec,
    lineHit.ppi,
    lineHit.ci,
    'line',
    lineHit.cellIdx,
    lineHit.cellParaIdx,
    lineHit.headerFooter,
    lineHit.outerTableControlIdx,
    lineHit.cellPath,
    lineHit.noteRef,
    lineHit.missing,
    lineHit.pageIndex,
  );
  this.active = true;
  this.caret.hide();
  this.selectionRenderer.clear();
  this.renderPictureObjectSelection();
  this.eventBus.emit('picture-object-selection-changed', true);
  this.textarea.focus();
}


function selectPointerObjectFromHit(this: any, objectHit: any, toggle = false): void {
  if (toggle && this.cursor.isInPictureObjectSelection()) {
    this.cursor.togglePictureObjectSelection(objectHit);
  } else {
    this.cursor.clearSelection();
    this.exitPictureObjectSelectionIfNeeded();
    this.cursor.enterPictureObjectSelectionDirect(
      objectHit.sec,
      objectHit.ppi,
      objectHit.ci,
      objectHit.type,
      objectHit.cellIdx,
      objectHit.cellParaIdx,
      objectHit.headerFooter,
      objectHit.outerTableControlIdx,
      objectHit.cellPath,
      objectHit.noteRef,
      objectHit.missing,
      objectHit.pageIndex,
    );
  }
  this.active = true;
  this.caret.hide();
  this.selectionRenderer.clear();
  this.renderPictureObjectSelection();
  this.eventBus.emit('picture-object-selection-changed', this.cursor.isInPictureObjectSelection());
  this.textarea.focus();
}

function selectProtectedCell(this: any, hit: any): void {
  hideProtectedCellHover(this);
  this.cursor.clearSelection();
  this.exitPictureObjectSelectionIfNeeded();
  if (this.cursor.isInTableObjectSelection()) {
    this.cursor.exitTableObjectSelection();
    this.tableObjectRenderer?.clear();
    this.eventBus.emit('table-object-selection-changed', false);
  }
  this.cursor.moveToHit(hit);
  this.cursor.resetPreferredX();
  if (!this.cursor.enterCellSelectionMode('protected')) return;
  this.active = true;
  this.caret.hide();
  this.fieldMarker.hide();
  this.selectionRenderer.clear();
  this.updateCellSelection();
  this.eventBus.emit('command-state-changed');
  this.textarea.focus();
}

function startCellSelectionDrag(this: any, e: MouseEvent, cellRC: { row: number; col: number }): void {
  hideProtectedCellHover(this);
  this.active = true;
  this.cursor.setCellSelectionAnchor?.(cellRC.row, cellRC.col);
  this.updateCellSelection();
  this.cellSelectionDragState = {
    startClientX: e.clientX,
    startClientY: e.clientY,
    lastClientX: e.clientX,
    lastClientY: e.clientY,
    startRow: cellRC.row,
    startCol: cellRC.col,
    lastRow: cellRC.row,
    lastCol: cellRC.col,
    isDragging: false,
  };
  document.addEventListener('mousemove', this.onMouseMoveBound);
  document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
  this.textarea.focus();
}

function startCellSelectionDragCandidate(this: any, e: MouseEvent, cellRC: { row: number; col: number }): void {
  this.cellSelectionDragCandidate = {
    startClientX: e.clientX,
    startClientY: e.clientY,
    startRow: cellRC.row,
    startCol: cellRC.col,
  };
}

function resolveTableResizeHit(
  self: any,
  pageIdx: number,
  _pageX: number,
  _pageY: number,
): { tableRef: { sec: number; ppi: number; ci: number; pageHint?: number }; bboxes: any[]; pageBboxes: any[] } | null {
  // 일반 클릭에서 새 bbox를 만들면 대형/중첩 표 문서가 수 초 동안 멈춘다.
  // 리사이즈 시작은 이미 확보된 bbox 캐시가 있을 때만 판정하고, 없으면 텍스트 클릭으로 처리한다.
  // 캐시는 hover 경로(ensureTableCellBboxCache)가 표 진입 시 채워 둔다 (#4117).
  if (self.cachedTableRef && self.cachedCellBboxes?.length) {
    const pageBboxes = self.cachedCellBboxes.filter((b: any) => b.pageIndex === pageIdx);
    if (pageBboxes.length > 0) {
      return { tableRef: self.cachedTableRef, bboxes: self.cachedCellBboxes, pageBboxes };
    }
  }
  return null;
}

function updateCellSelectionDrag(this: any, e: MouseEvent): void {
  const state = this.cellSelectionDragState;
  if (!state) return;
  state.lastClientX = e.clientX;
  state.lastClientY = e.clientY;

  const dx = e.clientX - state.startClientX;
  const dy = e.clientY - state.startClientY;
  if (!state.isDragging && Math.hypot(dx, dy) < 3) return;
  state.isDragging = true;

  const cellRC = this.hitTestCellRowCol(e);
  if (!cellRC) return;
  if (cellRC.row === state.lastRow && cellRC.col === state.lastCol) return;

  state.lastRow = cellRC.row;
  state.lastCol = cellRC.col;
  this.cursor.setCellSelectionFocus?.(cellRC.row, cellRC.col);
  this.updateCellSelection();
}

function finishCellSelectionDrag(this: any, e: MouseEvent): void {
  const state = this.cellSelectionDragState;
  if (!state) return;
  this.cellSelectionDragState = null;
  document.removeEventListener('mousemove', this.onMouseMoveBound);

  if (!state.isDragging) {
    const hit = this.hitTestFromClientPoint?.(e.clientX, e.clientY);
    if (hit) {
      if (this.cursor.isProtectedCellSelectionMode?.() && isProtectedCellHit(this, hit)) {
        this.updateCellSelection();
        this.textarea.focus();
        return;
      }
      this.cursor.exitCellSelectionMode();
      this.cellSelectionRenderer?.clear();
      this.cursor.clearSelection();
      this.cursor.moveToHit(hit);
      this.cursor.resetPreferredX();
      this.cursor.setAnchor();
      this.active = true;
      this.selectionRenderer.clear();
      this.updateCaret();
      this.updateFieldMarkers?.();
      this.eventBus.emit('command-state-changed');
      this.textarea.focus();
      return;
    }
  }

  this.updateCellSelection();
  this.textarea.focus();
}

function promoteCellSelectionDragCandidate(this: any, e: MouseEvent): boolean {
  const candidate = this.cellSelectionDragCandidate;
  if (!candidate) return false;

  const dx = e.clientX - candidate.startClientX;
  const dy = e.clientY - candidate.startClientY;
  if (Math.hypot(dx, dy) < 3) return false;

  const cellRC = this.hitTestCellRowCol(e);
  if (!cellRC) return false;
  if (cellRC.row === candidate.startRow && cellRC.col === candidate.startCol) return false;

  this.stopTextSelectionDrag?.();
  this.cellSelectionDragCandidate = null;
  document.removeEventListener('mouseup', this.onMouseUpBound);
  this.cursor.clearSelection();
  if (!this.cursor.enterCellSelectionMode()) return false;

  this.caret.hide();
  this.fieldMarker.hide();
  this.selectionRenderer.clear();
  this.eventBus.emit('command-state-changed');

  startCellSelectionDrag.call(this, {
    clientX: candidate.startClientX,
    clientY: candidate.startClientY,
  } as MouseEvent, { row: candidate.startRow, col: candidate.startCol });
  updateCellSelectionDrag.call(this, e);
  return true;
}

export function onClick(this: any, e: MouseEvent): void {
  // 경계를 누르면 현재 표식과 커서를 그대로 크기 조절 드래그에 넘긴다.
  this.pointerHover?.cancelPending();
  rememberHyperlinkClick(this, e);
  if ((this.wasm?.pageCount ?? 0) <= 0) {
    return;
  }

  // 연결선 드로잉 모드: 연결점 클릭으로 시작/끝
  if (this.connectorDrawingMode && e.button === 0) {
    const target = e.target as HTMLElement;
    if (target.closest('#menu-bar') || target.closest('#icon-toolbar') || target.closest('#style-bar')) return;
    e.preventDefault();

    const sc = this.container.querySelector('#scroll-content');
    if (!sc) return;
    const zoom = this.viewportManager.getZoom();
    const cr = sc.getBoundingClientRect();
    const cx = e.clientX - cr.left;
    const cy = e.clientY - cr.top;
    const pi = this.virtualScroll.getPageAtPoint(cx, cy);
    const po = this.virtualScroll.getPageOffset(pi);
    const pw = this.virtualScroll.getPageWidth(pi);
    const pl = this.virtualScroll.getPageLeftResolved(pi, sc.clientWidth);
    const pageX = (cx - pl) / zoom;
    const pageY = (cy - po) / zoom;

    const cp = _connector.findNearestConnectionPoint.call(this, pi, pageX, pageY, 15,
      this.connectorStartRef ? { sec: this.connectorStartRef.sec, ppi: this.connectorStartRef.ppi, ci: this.connectorStartRef.ci } : undefined);

    this.textarea.focus();
    if (!this.connectorStartRef) {
      // 시작점 클릭
      if (cp) {
        this.connectorStartRef = { sec: cp.sec, ppi: cp.ppi, ci: cp.ci, index: cp.index, x: cp.x, y: cp.y, pageIdx: pi };
      }
    } else {
      // 끝점 클릭 → 연결선 생성
      if (cp) {
        _connector.finishConnectorDrawing.call(this,
          { ...this.connectorStartRef, instanceId: 0 } as any,
          { ...cp, instanceId: 0 } as any,
          this.connectorType);
      }
      _connector.exitConnectorDrawingMode.call(this);
    }
    return;
  }

  // 다각형 그리기 모드: 클릭으로 꼭짓점 추가
  if (this.polygonDrawingMode && e.button === 0) {
    const target = e.target as HTMLElement;
    if (target.closest('#menu-bar') || target.closest('#icon-toolbar') || target.closest('#style-bar')) return;
    e.preventDefault();
    // 시작점 근접 체크 (2mm ≈ 7.6px at 96dpi)
    if (this.polygonPoints.length >= 3) {
      const first = this.polygonPoints[0];
      const dist = Math.hypot(e.clientX - first.x, e.clientY - first.y);
      if (dist < 8) {
        // 닫힌 다각형
        this.polygonPoints.push({ x: first.x, y: first.y });
        this.finishPolygonDrawing();
        return;
      }
    }
    this.polygonAddPoint(e.clientX, e.clientY);
    this.textarea?.focus(); // Backspace/Esc 키 이벤트 수신 유지
    return;
  }

  // 그림 배치 모드: 마우스다운 시 드래그 시작
  if (this.imagePlacementMode && this.imagePlacementData && e.button === 0) {
    const target = e.target as HTMLElement;
    if (target.closest('#menu-bar') || target.closest('#icon-toolbar') || target.closest('#style-bar')) return;
    e.preventDefault();
    this.imagePlacementDrag = {
      startClientX: e.clientX, startClientY: e.clientY,
      currentClientX: e.clientX, currentClientY: e.clientY,
      isDragging: false,
    };
    this.showImagePlacementOverlay(e.clientX, e.clientY, e.clientX, e.clientY);
    document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
    return;
  }

  // 글상자 배치 모드: 마우스다운 시 드래그 시작
  if (this.textboxPlacementMode && e.button === 0) {
    const target = e.target as HTMLElement;
    if (target.closest('#menu-bar') || target.closest('#icon-toolbar') || target.closest('#style-bar')) return;
    e.preventDefault();
    this.textboxPlacementDrag = {
      startClientX: e.clientX, startClientY: e.clientY,
      currentClientX: e.clientX, currentClientY: e.clientY,
      isDragging: false,
    };
    this.showTextboxPlacementOverlay(e.clientX, e.clientY, e.clientX, e.clientY);
    document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
    return;
  }

  // 메뉴바/툴바/스타일바 클릭은 무시
  const target = e.target as HTMLElement;
  if (target.closest('#menu-bar') || target.closest('#icon-toolbar') || target.closest('#style-bar')) return;

  // 스크롤바 영역 클릭은 무시 (네이티브 스크롤 동작을 방해하지 않음)
  const containerRect = this.container.getBoundingClientRect();
  const localX = e.clientX - containerRect.left;
  const localY = e.clientY - containerRect.top;
  if (localX >= this.container.clientWidth || localY >= this.container.clientHeight) {
    return;
  }

  // 표 객체 선택 중 클릭 처리
  if (this.cursor.isInTableObjectSelection()) {
    // 우클릭 → 표 객체 선택 유지 (컨텍스트 메뉴에서 처리)
    if (e.button === 2) return;

    let clickedInsideSelectedTable = false;

    // 좌클릭이 표 내부이면 → 이동 드래그 시작
    const ref = this.cursor.getSelectedTableRef();
    if (ref && e.button === 0) {
      const zoom = this.viewportManager.getZoom();
      const sc = this.container.querySelector('#scroll-content');
      if (sc) {
        const cr = sc.getBoundingClientRect();
        const cx = e.clientX - cr.left;
        const cy = e.clientY - cr.top;
        const pi = this.virtualScroll.getPageAtPoint(cx, cy);
        const po = this.virtualScroll.getPageOffset(pi);
        const pw = this.virtualScroll.getPageWidth(pi);
        const pl = this.virtualScroll.getPageLeftResolved(pi, sc.clientWidth);
        const px = (cx - pl) / zoom;
        const py = (cy - po) / zoom;
        try {
          const handleDir = this.tableObjectRenderer?.getHandleAtPoint(cx, cy);
          // [#10403] 크기 손잡이(e·s·se)는 표 상자 판정보다 먼저 — 손잡이 크기 끌기(한/글 2022 실측).
          if (isTableSizeHandle(handleDir) && startTableHandlePress.call(this, e, handleDir, ref)) return;
          // 금지 표시 손잡이(nw·n·ne·w·sw)는 한/글처럼 표 안쪽을 누른 것과 같은 옮기기 끌기 — 손잡이가 표 상자
          // 밖으로 반쯤 나가 있어도 선택을 풀지 않는다.
          const onLockedHandle = isTableLockedHandle(handleDir);
          const nested = (ref.cellPath?.length ?? 0) > 1;
          let enterCellHit: any = null;
          if (!handleDir) {
            const hit = this.wasm.hitTest(pi, px, py);
            if (!hit.isTextBox &&
                hit.sectionIndex === ref.sec &&
                hit.parentParaIndex === ref.ppi &&
                hit.controlIndex === ref.ci &&
                !(nested
                  ? this.isNestedTableBorderClick(pi, px, py, ref.sec, ref.ppi, ref.cellPath)
                  : this.isTableBorderClick(pi, px, py, hit.sectionIndex, hit.parentParaIndex, hit.controlIndex))) {
              enterCellHit = hit;
            }
          }
          const bbox = this.wasm.getTableBBoxAtPage(ref.sec, ref.ppi, ref.ci, pi);
          if (onLockedHandle ||
              (px >= bbox.x && px <= bbox.x + bbox.width &&
                py >= bbox.y && py <= bbox.y + bbox.height)) {
            clickedInsideSelectedTable = true;
            const props = nested
              ? this.wasm.getTablePropertiesByPath(ref.sec, ref.ppi, ref.cellPath)
              : this.wasm.getTableProperties?.(ref.sec, ref.ppi, ref.ci);
            if (props?.treatAsChar && !enterCellHit) {
              startInlineDrag.call(this, e, ref, true);
              return;
            }
            e.preventDefault();
            this.isMoveDragging = true;
            this.moveDragState = {
              tableRef: { sec: ref.sec, ppi: ref.ppi, ci: ref.ci },
              startPpi: ref.ppi,
              startPageX: px, startPageY: py,
              lastPageX: px, lastPageY: py,
              totalDeltaH: 0, totalDeltaV: 0,
              pendingEnterCellHit: enterCellHit,
              reorderStandalone: this.wasm.canMoveStandaloneTable?.(ref.sec, ref.ppi, ref.ci) ?? false,
              startPageIndex: pi,
              startBox: { x: bbox.x, y: bbox.y, width: bbox.width, height: bbox.height },
              nested,
            };
            this.container.style.cursor = 'move';
            document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
            this.textarea.focus();
            return;
          }
        } catch { /* bbox 조회 실패 시 무시 */ }
      }
    }

    if (!clickedInsideSelectedTable) {
      // 표 밖 좌클릭 → 표 객체 선택 해제
      this.cursor.exitTableObjectSelection();
      this.eventBus.emit('table-object-selection-changed', false);
      this.container.style.cursor = '';
    }
  }

  // 그림/글상자 객체 선택 중 클릭 처리
  if (this.cursor.isInPictureObjectSelection()) {
    if (e.button === 2) return; // 우클릭 → 컨텍스트 메뉴에서 처리

    // 다중 선택 상태: 핸들 리사이즈 + BBOX 내부 이동 드래그
    if (this.cursor.isMultiPictureSelection()) {
      if (e.button === 0 && !e.shiftKey) {
        const sc = this.container.querySelector('#scroll-content');
        if (sc) {
          const zoom = this.viewportManager.getZoom();
          const cr = sc.getBoundingClientRect();
          const cx = e.clientX - cr.left;
          const cy = e.clientY - cr.top;
          const pi = this.virtualScroll.getPageAtPoint(cx, cy);
          const po = this.virtualScroll.getPageOffset(pi);
          const pw = this.virtualScroll.getPageWidth(pi);
          const pl = this.virtualScroll.getPageLeftResolved(pi, sc.clientWidth);
          const px = (cx - pl) / zoom;
          const py = (cy - po) / zoom;
          // 합산 BBOX 계산
          const refs = this.cursor.getSelectedPictureRefs();
          let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
          let bboxPage = 0;
          for (const r of refs) {
            const bbox = this.findPictureBbox(r);
            if (bbox) { bboxPage = bbox.pageIndex; minX = Math.min(minX, bbox.x); minY = Math.min(minY, bbox.y); maxX = Math.max(maxX, bbox.x + bbox.w); maxY = Math.max(maxY, bbox.y + bbox.h); }
          }

          // (1) 핸들 감지 → 리사이즈 드래그 시작
          if (minX < Infinity && this.pictureObjectRenderer) {
            const dir = this.pictureObjectRenderer.getHandleAtPoint(cx, cy);
            if (dir && dir !== 'rotate') {
              e.preventDefault();
              const combinedW = maxX - minX;
              const combinedH = maxY - minY;
              // 각 개체의 원래 크기/위치/bbox 저장
              const multiResizeRefs: { sec: number; ppi: number; ci: number; type: string; origWidth: number; origHeight: number; origHorzOffset: number; origVertOffset: number; bboxX: number; bboxY: number }[] = [];
              let hasSizeProtected = false;
              // #10851 합산 상자에 들어간 모든 개체를 함께 조절할 수 있어야 한다.
              let imageCorners = refs.length > 1 && ['nw', 'ne', 'sw', 'se'].includes(dir);
              let imageScaleFloor = 0;
              for (const r of refs) {
                try {
                  const p = this.getObjectProperties(r);
                  if (p.sizeProtect) {
                    hasSizeProtected = true;
                    continue;
                  }
                  const bb = this.findPictureBbox(r);
                  if (p.treatAsChar || !bb) continue;
                  multiResizeRefs.push({ ...r, origWidth: p.width, origHeight: p.height, origHorzOffset: p.horzOffset, origVertOffset: p.vertOffset, bboxX: bb.x, bboxY: bb.y });
                  if (r.type !== 'image' || r.headerFooter || r.noteRef || r.cellPath?.length || r.cellIdx != null ||
                      bb.pageIndex !== bboxPage || (p.rotationAngle ?? 0) !== 0 || !(p.width > 0 && p.height > 0)) {
                    imageCorners = false;
                  } else {
                    // 기존 하한보다 얇은 그림은 단일 선택과 같이 긴 변을 기준으로 제한한다.
                    const short = Math.min(p.width, p.height);
                    const limit = short < MIN_SIZE_HWP ? Math.max(p.width, p.height) : short;
                    imageScaleFloor = Math.max(imageScaleFloor, Math.min(1, MIN_SIZE_HWP / limit));
                  }
                } catch { /* skip */ }
              }
              if (hasSizeProtected) return;
              if (multiResizeRefs.length > 0) {
                this.isPictureResizeDragging = true;
                this.pictureResizeState = {
                  dir,
                  ref: multiResizeRefs[0] as any,
                  origWidth: Math.round(combinedW * 75), // page px → HWPUNIT
                  origHeight: Math.round(combinedH * 75),
                  startClientX: e.clientX,
                  startClientY: e.clientY,
                  pageIndex: bboxPage,
                  bbox: { x: minX, y: minY, w: combinedW, h: combinedH },
                  multiRefs: multiResizeRefs,
                  imageGroupMinScale: imageCorners && multiResizeRefs.length === refs.length
                    ? imageScaleFloor : undefined,
                };
                document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
                return;
              }
            }
          }

          // (2) BBOX 내부 클릭 → 이동 드래그
          if (minX < Infinity && pi === bboxPage &&
              px >= minX && px <= maxX && py >= minY && py <= maxY) {
            const multiMoveRefs: { sec: number; ppi: number; ci: number; type: string; origHorzOffset: number; origVertOffset: number }[] = [];
            for (const r of refs) {
              try {
                const p = this.getObjectProperties(r);
                if (!p.treatAsChar) multiMoveRefs.push({ ...r, origHorzOffset: p.horzOffset, origVertOffset: p.vertOffset });
              } catch { /* skip */ }
            }
            if (multiMoveRefs.length > 0) {
              e.preventDefault();
              this.isPictureMoveDragging = true;
              this.pictureMoveState = {
                ref: multiMoveRefs[0] as any,
                origHorzOffset: multiMoveRefs[0].origHorzOffset,
                origVertOffset: multiMoveRefs[0].origVertOffset,
                startPageX: px, startPageY: py,
                grabOffsetX: px - minX, grabOffsetY: py - minY,
                bbox: { x: minX, y: minY, w: maxX - minX, h: maxY - minY },
                totalDeltaH: 0, totalDeltaV: 0,
                pageIndex: pi,
                multiRefs: multiMoveRefs,
              };
              this.container.style.cursor = 'move';
              document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
              this.textarea.focus();
              return;
            }
          }
        }
        // BBOX 밖 클릭 → 선택 해제
        this.exitPictureObjectSelectionIfNeeded();
      }
      // Shift+클릭은 아래 findPictureAtClick에서 토글 처리
    } else {

    // 핸들 드래그 리사이즈 / 회전 시작 감지 (수식은 이동/리사이즈/회전 미지원)
    const selRef = this.cursor.getSelectedPictureRef();
    if (e.button === 0 && this.pictureObjectRenderer && selRef?.type !== 'equation') {
      const sc = this.container.querySelector('#scroll-content');
      if (sc) {
        const cr = sc.getBoundingClientRect();
        const cx = e.clientX - cr.left;
        const cy = e.clientY - cr.top;
        const dir = this.pictureObjectRenderer.getHandleAtPoint(cx, cy);
        if (dir) {
          e.preventDefault();
          const ref = this.cursor.getSelectedPictureRef();
          if (ref) {
            const picBbox = this.findPictureBbox(ref);
            if (picBbox) {
              const props = this.getObjectProperties(ref);
              if (props.sizeProtect) return;
              if (dir === 'midpoint') {
                const axis = props.connectorMidAxis;
                if (ref.type !== 'line' || (axis !== 'x' && axis !== 'y')) return;
                this.connectorMidpointDrag = {
                  ref, axis, start: axis === 'x' ? cx : cy,
                  original: axis === 'x' ? props.connectorMidX : props.connectorMidY,
                  zoom: this.viewportManager.getZoom(), applied: 0,
                };
                this.container.style.cursor = axis === 'x' ? 'ew-resize' : 'ns-resize';
                document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
                return;
              }
              // 직선/연결선: 끝점 핸들 드래그 (sw=시작, ne=끝)
              if (ref.type === 'line' && (dir === 'sw' || dir === 'ne')) {
                const zoom = this.viewportManager.getZoom();
                const po = this.virtualScroll.getPageOffset(picBbox.pageIndex);
                const pw = this.virtualScroll.getPageWidth(picBbox.pageIndex);
                const pl = this.virtualScroll.getPageLeftResolved(picBbox.pageIndex, sc.clientWidth);
                this.isLineEndpointDragging = true;
                // [Task #2759] 드래그 시작 시 원래 끝점(글로벌 HWPUNIT)을 캡처해 종료 시
                // Undo 기록의 before 로 쓴다. (x1,y1)=시작점, (x2,y2)=끝점 — 드래그 중
                // 좌표 계산(PX2HWP=75)과 동일. cellPath 는 담지 않는다(잔여: 셀 내 직선 미대응).
                const PX2HWP_LINE = 75;
                this.lineEndpointState = {
                  ref: { sec: ref.sec, ppi: ref.ppi, ci: ref.ci, type: ref.type },
                  endpoint: dir === 'sw' ? 'start' : 'end',
                  pageIndex: picBbox.pageIndex,
                  pageLeft: pl, pageOffset: po, zoom,
                  orig: {
                    sx: Math.round((picBbox.x1 ?? 0) * PX2HWP_LINE),
                    sy: Math.round((picBbox.y1 ?? 0) * PX2HWP_LINE),
                    ex: Math.round((picBbox.x2 ?? 0) * PX2HWP_LINE),
                    ey: Math.round((picBbox.y2 ?? 0) * PX2HWP_LINE),
                  },
                };
                this.container.style.cursor = 'crosshair';
                document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
                return;
              }
              if (dir === 'rotate') {
                // 회전 드래그 시작
                const zoom = this.viewportManager.getZoom();
                const po = this.virtualScroll.getPageOffset(picBbox.pageIndex);
                const pw = this.virtualScroll.getPageWidth(picBbox.pageIndex);
                const pl = this.virtualScroll.getPageLeftResolved(picBbox.pageIndex, sc.clientWidth);
                // 도형 중심 (scroll-content 좌표)
                const objCx = pl + (picBbox.x + picBbox.w / 2) * zoom;
                const objCy = po + (picBbox.y + picBbox.h / 2) * zoom;
                // 현재 회전각
                const origAngle = props.rotationAngle ?? 0;
                // 마우스→중심 각도
                const startAngle = Math.atan2(cy - objCy, cx - objCx);
                this.isPictureRotateDragging = true;
                this.pictureRotateState = {
                  ref: { sec: ref.sec, ppi: ref.ppi, ci: ref.ci, type: ref.type, cellPath: ref.cellPath, headerFooter: ref.headerFooter },
                  origAngle,
                  centerX: objCx,
                  centerY: objCy,
                  startAngle,
                  pageIndex: picBbox.pageIndex,
                };
                this.container.style.cursor = 'grabbing';
                document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
                return;
              }
              // 리사이즈 드래그 시작
              this.isPictureResizeDragging = true;
              this.pictureResizeState = {
                dir,
                ref: { sec: ref.sec, ppi: ref.ppi, ci: ref.ci, type: ref.type, cellPath: ref.cellPath, headerFooter: ref.headerFooter },
                origWidth: props.width,
                origHeight: props.height,
                origHorzOffset: props.horzOffset,
                origVertOffset: props.vertOffset,
                rotationAngle: (props.rotationAngle ?? 0) as number,
                startClientX: e.clientX,
                startClientY: e.clientY,
                pageIndex: picBbox.pageIndex,
                bbox: { x: picBbox.x, y: picBbox.y, w: picBbox.w, h: picBbox.h },
              };
              document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
              return;
            }
          }
        }
      }
    }

    // 핸들 밖 클릭 → 본체 클릭이면 이동 드래그 시작, 아니면 선택 해제 (수식은 이동 미지원)
    if (e.button === 0) {
      const ref = this.cursor.getSelectedPictureRef();
      if (ref && ref.type !== 'equation') {
        const picBbox = this.findPictureBbox(ref);
        if (picBbox) {
          const sc = this.container.querySelector('#scroll-content');
          if (sc) {
            const zoom = this.viewportManager.getZoom();
            const cr = sc.getBoundingClientRect();
            const cx = e.clientX - cr.left;
            const cy = e.clientY - cr.top;
            const pi = this.virtualScroll.getPageAtPoint(cx, cy);
            const po = this.virtualScroll.getPageOffset(pi);
            const pw = this.virtualScroll.getPageWidth(pi);
            const pl = this.virtualScroll.getPageLeftResolved(pi, sc.clientWidth);
            const px = (cx - pl) / zoom;
            const py = (cy - po) / zoom;
            if (!e.shiftKey && pi === picBbox.pageIndex &&
                px >= picBbox.x && px <= picBbox.x + picBbox.w &&
                py >= picBbox.y && py <= picBbox.y + picBbox.h) {
              try {
                const props = this.getObjectProperties(ref);
                const editGroupText = ref.type === 'group'
                  && isGroupTextHit(this, ref, this.wasm.hitTest(pi, px, py), px, py);
                if (ref.type === 'image' && props.treatAsChar && !ref.headerFooter && !ref.noteRef) {
                  startInlineDrag.call(this, e, ref, false);
                  return;
                }
                if (!props.treatAsChar && !editGroupText) {
                  e.preventDefault();
                  this.isPictureMoveDragging = true;
                  this.pictureMoveState = {
                    ref: { sec: ref.sec, ppi: ref.ppi, ci: ref.ci, type: ref.type, cellPath: ref.cellPath, headerFooter: ref.headerFooter },
                    origHorzOffset: props.horzOffset,
                    origVertOffset: props.vertOffset,
                    startPageX: px, startPageY: py,
                    grabOffsetX: px - picBbox.x, grabOffsetY: py - picBbox.y,
                    bbox: { x: picBbox.x, y: picBbox.y, w: picBbox.w, h: picBbox.h },
                    totalDeltaH: 0, totalDeltaV: 0,
                    pageIndex: pi,
                  };
                  this.container.style.cursor = 'move';
                  document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
                  this.textarea.focus();
                  return;
                }
              } catch { /* ignore */ }
            }
          }
        }
      }
    }
    // Shift+클릭: 다중 선택을 위해 선택 유지 (아래 findPictureAtClick에서 처리)
    if (!e.shiftKey) {
      this.exitPictureObjectSelectionIfNeeded();
    }
    } // else (단일 선택) 블록 끝
  }

  // 셀 선택 모드 중 클릭 처리
  if (this.cursor.isInCellSelectionMode()) {
    // 우클릭 → 셀 선택 영역 유지 (컨텍스트 메뉴에서 처리)
    if (e.button === 2) return;
    // Shift+경계 클릭은 아래 셀 범위 선택이 소유한다. 지속 가능한 일반
    // geometry만 drag listener와 marker lifecycle을 시작한다.
    if (shouldStartPersistentTableResize(e.button, e.shiftKey) && this.tableResizeRenderer) {
      const ctx = this.cursor.getCellTableContext();
      if (ctx) {
        try {
          const zoom = this.viewportManager.getZoom();
          const scrollContent = this.container.querySelector('#scroll-content');
          if (scrollContent) {
            const contentRect = scrollContent.getBoundingClientRect();
            const contentX = e.clientX - contentRect.left;
            const contentY = e.clientY - contentRect.top;
            const pageIdx = this.virtualScroll.getPageAtPoint(contentX, contentY);
            // [#4117] 현재 페이지를 hint 로 넘긴다 — 없으면 엔진이 페이지 0부터
            // 렌더 트리를 훑어 뒤쪽 페이지의 표일수록 느려진다.
            // [#7442] 중첩 표 ctx 는 경로 API 로 bbox 를 얻고, 캐시 신원에도
            // 경로를 실어야 finishResizeDrag 가 resizeTableCellsByPath 로 보낸다.
            const nested = (ctx.cellPath?.length ?? 0) > 1;
            const bboxes = nested
              ? this.wasm.getTableCellBboxesByPath(ctx.sec, ctx.ppi, JSON.stringify(ctx.cellPath))
              : this.wasm.getTableCellBboxes(ctx.sec, ctx.ppi, ctx.ci, pageIdx);
            const ref = nested
              ? { sec: ctx.sec, ppi: ctx.ppi, ci: ctx.ci, path: ctx.cellPath }
              : { sec: ctx.sec, ppi: ctx.ppi, ci: ctx.ci };
            cacheTableCellBboxes(this, ref, pageIdx, bboxes);
            const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
            const pageDisplayWidth = this.virtualScroll.getPageWidth(pageIdx);
            const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, scrollContent.clientWidth);
            const pageX = (contentX - pageLeft) / zoom;
            const pageY = (contentY - pageOffset) / zoom;
            const pageBboxes = bboxes.filter((b: any) => b.pageIndex === pageIdx);
            const edge = this.tableResizeRenderer.hitTestBorder(pageX, pageY, pageBboxes);
            if (edge) {
              e.preventDefault();
              this.startResizeDrag(edge, pageX, pageY, pageBboxes);
              this.textarea.focus();
              return;
            }
          }
        } catch { /* bboxes 조회 실패 시 무시 */ }
      }
    }
    if (e.shiftKey || e.ctrlKey || e.metaKey) {
      // 클릭된 셀의 row/col 가져오기
      const cellRC = this.hitTestCellRowCol(e);
      if (cellRC) {
        e.preventDefault();
        if (e.shiftKey) {
          this.cursor.shiftSelectCell(cellRC.row, cellRC.col);
        } else {
          this.cursor.ctrlToggleCell(cellRC.row, cellRC.col);
        }
        this.updateCellSelection();
        this.textarea.focus();
        return;
      }
    }
    if (e.button === 0) {
      const cellRC = this.hitTestCellRowCol(e);
      if (cellRC) {
        e.preventDefault();
        startCellSelectionDrag.call(this, e, cellRC);
        return;
      }
    }
    // 셀 밖 일반 좌클릭 → 셀 선택 모드 종료
    this.cursor.exitCellSelectionMode();
    this.cellSelectionRenderer?.clear();
  }

  // 우클릭 → 텍스트 선택 블록 유지 (컨텍스트 메뉴에서 처리)
  if (e.button === 2) {
    e.preventDefault();
    this.textarea.focus();
    return;
  }

  // 브라우저 기본 포커스 동작을 방지하여 textarea 포커스 유지
  e.preventDefault();

  const zoom = this.viewportManager.getZoom();
  const scrollContent = this.container.querySelector('#scroll-content')!;
  const contentRect = scrollContent.getBoundingClientRect();

  // 클릭 좌표 → scroll-content 내 좌표 (getBoundingClientRect가 스크롤 반영)
  const contentX = e.clientX - contentRect.left;
  const contentY = e.clientY - contentRect.top;

  // 페이지 찾기
  const pageIdx = this.virtualScroll.getPageAtPoint(contentX, contentY);
  const pageOffset = this.virtualScroll.getPageOffset(pageIdx);

  // CSS 중앙 정렬 보정 (left:50%; transform:translateX(-50%))
  const pageDisplayWidth = this.virtualScroll.getPageWidth(pageIdx);
  const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, scrollContent.clientWidth);

  // 페이지 내 좌표 (줌 역산)
  const pageX = (contentX - pageLeft) / zoom;
  const pageY = (contentY - pageOffset) / zoom;

  // 표 경계선 클릭 → 리사이즈 드래그 시작
  if (shouldStartPersistentTableResize(e.button, e.shiftKey) && this.tableResizeRenderer) {
    const resizeHit = resolveTableResizeHit(this, pageIdx, pageX, pageY);
    const edge = resizeHit
      ? this.tableResizeRenderer.hitTestBorder(pageX, pageY, resizeHit.pageBboxes)
      : null;
    if (edge) {
      e.preventDefault();
      this.startResizeDrag(edge, pageX, pageY, resizeHit!.pageBboxes);
      this.textarea.focus();
      return;
    }
  }

  // 머리말/꼬리말 편집 모드에서 본문 영역 클릭 → 편집 모드 탈출
  if (this.cursor.isInHeaderFooter()) {
    try {
      const hfHit = this.wasm.hitTestHeaderFooter(pageIdx, pageX, pageY);
      if (!hfHit.hit) {
        // 본문 영역 클릭 → 편집 모드 탈출 (스크롤 없이 — 이후 hitTest에서 커서 재배치)
        this.cursor.exitHeaderFooterMode();
        emitHeaderFooterModeChanged(this.eventBus, this.cursor);
        // 본문 hitTest로 계속 진행
      } else {
        const clickedIsHeader = hfHit.isHeader ?? (this.cursor.headerFooterMode === 'header');
        const isPreviewSurface = pageIdx === this.cursor.hfPreviewPage
          && clickedIsHeader === (this.cursor.headerFooterMode === 'header');
        const clickedSection = isPreviewSurface
          ? this.cursor.hfSectionIdx
          : (hfHit.sectionIndex ?? this.cursor.hfSectionIdx);
        const clickedApplyTo = isPreviewSurface
          ? this.cursor.hfApplyTo
          : (hfHit.applyTo ?? this.cursor.hfApplyTo);
        const sameTarget = this.cursor.headerFooterMode === (clickedIsHeader ? 'header' : 'footer')
          && this.cursor.hfSectionIdx === clickedSection
          && this.cursor.hfApplyTo === clickedApplyTo;
        if (!sameTarget) {
          this.cursor.switchHeaderFooterTarget(
            clickedIsHeader,
            clickedSection,
            clickedApplyTo,
            pageIdx,
          );
          emitHeaderFooterModeChanged(this.eventBus, this.cursor);
        }

        // [Task #825] 머리말/꼬리말 편집 모드 — 그림 hit-test 우선, miss 시 텍스트 hit.
        // 머리말 그림은 ImageNode 에 header_footer_ref 동반되어 picHit 정상 반환.
        const picHit = isPreviewSurface
          ? null
          : this.findPictureAtClick(pageIdx, pageX, pageY);
        if (picHit && (picHit.type === 'image' || picHit.type === 'shape' || picHit.type === 'line' || picHit.type === 'ole')) {
          // 머리말 안 그림 객체 선택 → context menu 에 "개체 속성" 표시 가능
          this.cursor.clearSelection();
          this.exitPictureObjectSelectionIfNeeded();
          this.cursor.enterPictureObjectSelectionDirect(
            picHit.sec, picHit.ppi, picHit.ci, picHit.type as any,
            picHit.cellIdx, picHit.cellParaIdx,
            (picHit as any).headerFooter,
            (picHit as any).outerTableControlIdx,
            (picHit as any).cellPath,
            undefined,
            (picHit as any).missing,
            (picHit as any).pageIndex,
          );
          this.active = true;
          this.caret.hide();
          this.selectionRenderer.clear();
          this.renderPictureObjectSelection();
          this.eventBus.emit('picture-object-selection-changed', true);
          this.textarea.focus();
          return;
        }
        // 머리말/꼬리말 영역 클릭 → 내부 텍스트 히트테스트로 커서 이동
        try {
          const inHfHit = this.wasm.hitTestInHeaderFooterTarget(
            pageIdx,
            clickedSection,
            clickedIsHeader,
            clickedApplyTo,
            pageX,
            pageY,
          );
          if (
            inHfHit.hit
            && inHfHit.sectionIndex === clickedSection
            && inHfHit.applyTo === clickedApplyTo
            && inHfHit.paraIndex !== undefined
            && inHfHit.charOffset !== undefined
          ) {
            if (e.shiftKey && sameTarget) this.cursor.setHfAnchor();
            else this.cursor.clearSelection();
            this.cursor.setHfCursorPosition(inHfHit.paraIndex, inHfHit.charOffset);
            if (!e.shiftKey || !sameTarget) this.cursor.setHfAnchor();
            this.active = true;
            this.startTextSelectionDrag(e);
            this.updateCaret();
            document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
          }
        } catch { /* 무시 */ }
        this.textarea.focus();
        return;
      }
    } catch { /* 무시 */ }
  }

  // 각주 편집 모드에서 클릭 처리
  if (this.cursor.isInFootnote()) {
    try {
      const fnHit = this.wasm.pageHasFootnoteFootholds(pageIdx)
        ? this.wasm.hitTestFootnote(pageIdx, pageX, pageY)
        : { hit: false };
      if (!fnHit.hit) {
        // 본문 영역 클릭 → 각주 편집 모드 탈출
        this.cursor.exitFootnoteMode();
        this.eventBus.emit('footnoteModeChanged', false);
        // 본문 hitTest로 계속 진행
      } else {
        // 각주 영역 클릭 → 내부 텍스트 히트테스트로 커서 이동
        try {
          const inFnHit = this.wasm.hitTestInFootnote(pageIdx, pageX, pageY);
          if (inFnHit.hit && inFnHit.fnParaIndex !== undefined && inFnHit.charOffset !== undefined) {
            this.cursor.clearSelection();
            this.cursor.setFnCursorPosition(inFnHit.fnParaIndex, inFnHit.charOffset);
            this.cursor.setFnAnchor();
            this.active = true;
            this.startTextSelectionDrag(e);
            this.updateCaret();
            document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
          }
        } catch { /* 무시 */ }
        this.textarea.focus();
        return;
      }
    } catch { /* 무시 */ }
  }

  // 본문 각주 마커 클릭 → 각주 편집 모드 진입
  if (!this.cursor.isInFootnote()) {
    try {
      const markerHit = this.wasm.hitTestBodyFootnoteMarker(pageIdx, pageX, pageY);
      if (
        markerHit.hit &&
        markerHit.sectionIndex !== undefined &&
        markerHit.paragraphIndex !== undefined &&
        markerHit.controlIndex !== undefined &&
        markerHit.footnoteIndex !== undefined
      ) {
        this.cursor.enterFootnoteMode(
          markerHit.sectionIndex,
          markerHit.paragraphIndex,
          markerHit.controlIndex,
          markerHit.footnoteIndex,
          pageIdx,
        );
        this.eventBus.emit('footnoteModeChanged', true);
        this.cursor.setFnCursorPosition(0, 0);
        this.active = true;
        this.updateCaret();
        this.textarea.focus();
        return;
      }
    } catch { /* 무시 */ }
  }

  // 각주 영역 클릭 → 각주 편집 모드 진입
  if (!this.cursor.isInFootnote()) {
    try {
      const fnHit = this.wasm.pageHasFootnoteFootholds(pageIdx)
        ? this.wasm.hitTestFootnote(pageIdx, pageX, pageY)
        : { hit: false };
      if (fnHit.hit) {
        // hitTestInFootnote로 정확한 footnoteIndex와 커서 위치를 얻기
        const inFnHit = this.wasm.hitTestInFootnote(pageIdx, pageX, pageY);
        if (inFnHit.hit && inFnHit.footnoteIndex !== undefined) {
          const pageInfo = this.wasm.getPageFootnoteInfo(pageIdx, inFnHit.footnoteIndex);
          if (pageInfo && pageInfo.sourceType === 'body') {
            this.cursor.enterFootnoteMode(
              pageInfo.sectionIdx, pageInfo.paraIdx, pageInfo.controlIdx,
              inFnHit.footnoteIndex, pageIdx,
            );
            this.eventBus.emit('footnoteModeChanged', true);
            if (inFnHit.fnParaIndex !== undefined && inFnHit.charOffset !== undefined) {
              this.cursor.clearSelection();
              this.cursor.setFnCursorPosition(inFnHit.fnParaIndex, inFnHit.charOffset);
              this.cursor.setFnAnchor();
              this.active = true;
              this.startTextSelectionDrag(e);
              document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
            }
            this.updateCaret();
            this.textarea.focus();
            return;
          }
        }
      }
    } catch { /* 무시 */ }
  }

  const earlyObjectHit = this.findPictureAtClick(pageIdx, pageX, pageY);
  if (earlyObjectHit?.type === 'ole') {
    selectOleObjectFromHit.call(this, earlyObjectHit);
    return;
  }
  if (earlyObjectHit?.type === 'line') {
    selectLineObjectFromHit.call(this, earlyObjectHit);
    return;
  }

  try {
    const hit = this.wasm.hitTest(pageIdx, pageX, pageY);

    // 머리말/꼬리말 마커 para_index(usize::MAX - hf_idx) 감지 → 무시
    if (hit.paragraphIndex >= 0xFFFFFF00) {
      this.textarea.focus();
      return;
    }

    // 표 경계선 클릭 감지 → 표 객체 선택 (셀 내부에서 외곽 클릭)
    if (hit.parentParaIndex !== undefined && hit.controlIndex !== undefined && !hit.isTextBox) {
      // [#7442] hit 의 칸 경로가 중첩 표 안이면 안쪽 표의 외곽 경계를 먼저 본다.
      // 평면 bbox 는 최외곽 표만 돌려줘 안쪽 표 테두리 클릭을 개체 선택으로 못 올렸다.
      const nestedPath = Array.isArray(hit.cellPath) && hit.cellPath.length > 1
        ? hit.cellPath
        : undefined;
      const nestedBorder = nestedPath !== undefined &&
        this.isNestedTableBorderClick(
          pageIdx, pageX, pageY, hit.sectionIndex, hit.parentParaIndex, nestedPath,
        );
      if (nestedBorder ||
          this.isTableBorderClick(pageIdx, pageX, pageY, hit.sectionIndex, hit.parentParaIndex, hit.controlIndex)) {
        this.cursor.clearSelection();
        this.cursor.moveToHit(hit); // 셀 위치로 이동 (유효한 렌더링 위치)
        this.cursor.enterTableObjectSelectionDirect(
          hit.sectionIndex, hit.parentParaIndex, hit.controlIndex,
          nestedBorder ? nestedPath : undefined,
        );
        this.active = true;
        this.caret.hide();
        this.selectionRenderer.clear();
        this.renderTableObjectSelection();
        this.eventBus.emit('table-object-selection-changed', true);
        // [Task #394] 셀 진입 자동 ON 로직 비활성화 — input-handler.ts 의 코멘트 참고.
        // this.checkTransparentBordersTransition();
        this.textarea.focus();
        return;
      }
    }

    // 표 외곽 클릭 감지 → 표 객체 선택 (셀 바깥에서 외곽 근처 클릭)
    if (hit.parentParaIndex === undefined || hit.controlIndex === undefined) {
      const tableHit = this.findTableByOuterClick(pageIdx, pageX, pageY, hit.sectionIndex, hit.paragraphIndex);
      if (tableHit) {
        this.cursor.clearSelection();
        this.cursor.enterTableObjectSelectionDirect(tableHit.sec, tableHit.ppi, tableHit.ci);
        this.active = true;
        this.caret.hide();
        this.selectionRenderer.clear();
        this.renderTableObjectSelection();
        this.eventBus.emit('table-object-selection-changed', true);
        // [Task #394] 셀 진입 자동 ON 로직 비활성화 — input-handler.ts 의 코멘트 참고.
        // this.checkTransparentBordersTransition();
        this.textarea.focus();
        return;
      }
    }

    // 보호 셀은 텍스트 커서를 넣지 않고 셀 선택 상태로 전환한다.
    if (isProtectedCellHit(this, hit)) {
      selectProtectedCell.call(this, hit);
      if (e.button === 0) {
        const cellRC = this.hitTestCellRowCol(e);
        if (cellRC) startCellSelectionDrag.call(this, e, cellRC);
      }
      return;
    }

    // 중첩 셀의 도형 테두리는 글상자 캐럿보다 먼저 선택한다. 그 도형의 전체 주소로
    // 경계를 다시 확인하므로 번호가 같은 형제·본문 개체에는 선택이 가지 않는다.
    // 경계가 아닌 글상자 내부는 아래의 기존 텍스트 편집 분기를 그대로 사용한다.
    if (e.button === 0 && earlyObjectHit?.type === 'shape'
        && earlyObjectHit.cellPath?.length > 1
        && this.isShapeBorderClick(pageX, pageY, earlyObjectHit)) {
      selectPointerObjectFromHit.call(this, earlyObjectHit, e.shiftKey);
      return;
    }

    // [Task #919] 글상자 객체 선택 중 글상자 내부 클릭 → 텍스트 편집 진입.
    // 한컴 UX: 객체 선택 후 다시 클릭 시 텍스트 편집 모드로 전환.
    // 단, 외곽 경계선 (tolerance 5px) 클릭은 객체 선택 유지.
    if (this.cursor.isInPictureObjectSelection() && hit.isTextBox
        && hit.parentParaIndex !== undefined && hit.controlIndex !== undefined) {
      const ref = this.cursor.getSelectedPictureRef();
      if (ref && ref.type === 'shape'
          && ref.sec === hit.sectionIndex
          && ref.ppi === hit.parentParaIndex
          && ref.ci === hit.controlIndex
          && !this.isShapeBorderClickByRef(pageX, pageY, hit.sectionIndex, hit.parentParaIndex, hit.controlIndex)) {
        // 같은 글상자 내부 클릭 → 객체 선택 해제 + 텍스트 편집 진입
        this.cursor.exitPictureObjectSelection();
        this.pictureObjectRenderer?.clear();
        this.eventBus.emit('picture-object-selection-changed', false);
        this.cursor.clearSelection();
        this.cursor.moveToHit(hit);
        this.cursor.resetPreferredX();
        this.cursor.setAnchor();
        this.active = true;
        this.startTextSelectionDrag(e);
        this.updateCaret();
        document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
        this.textarea.focus();
        return;
      }
    }

    // [Task #919] 글상자 외곽 경계선 클릭 (tolerance 5px) → 글상자 객체 선택.
    // hit.isTextBox && hit.parentParaIndex/controlIndex 가 있는 경우 (글상자 안 hit)
    // 만 경계선 검사 — 한컴 UX 정합 (글상자 BBox 테두리만 객체 선택).
    if (hit.isTextBox && hit.parentParaIndex !== undefined && hit.controlIndex !== undefined) {
      if (this.isShapeBorderClickByRef(pageX, pageY, hit.sectionIndex, hit.parentParaIndex, hit.controlIndex)) {
        this.cursor.clearSelection();
        this.exitPictureObjectSelectionIfNeeded();
        this.cursor.enterPictureObjectSelectionDirect(
          hit.sectionIndex, hit.parentParaIndex, hit.controlIndex, 'shape',
          undefined, undefined, undefined, undefined, undefined, undefined, undefined, pageIdx,
        );
        this.active = true;
        this.caret.hide();
        this.selectionRenderer.clear();
        this.renderPictureObjectSelection();
        this.eventBus.emit('picture-object-selection-changed', true);
        this.textarea.focus();
        return;
      }
    }

    // [Task #919] 글상자 외곽 클릭 감지 — 글상자 바깥에서 외곽 근처 클릭
    // hit 가 본문 paragraph 이고 인접 paragraph 에 글상자 컨트롤이 있는 경우.
    if (!hit.isTextBox) {
      const shapeHit = this.findShapeByOuterClick(pageX, pageY, hit.sectionIndex, hit.paragraphIndex);
      if (shapeHit) {
        this.cursor.clearSelection();
        this.exitPictureObjectSelectionIfNeeded();
        this.cursor.enterPictureObjectSelectionDirect(
          shapeHit.sec, shapeHit.ppi, shapeHit.ci, 'shape',
          undefined, undefined, undefined, undefined, undefined, undefined, undefined, pageIdx,
        );
        this.active = true;
        this.caret.hide();
        this.selectionRenderer.clear();
        this.renderPictureObjectSelection();
        this.eventBus.emit('picture-object-selection-changed', true);
        this.textarea.focus();
        return;
      }
    }

    // [Task #1171] 글상자(Shape text_box) 내부 클릭이 아래 텍스트 편집 진입으로 단락되기
    // 전에 글상자 안 picture 를 선제 hit-test 한다. picture 우선(작업지시자 확정): 글상자
    // 안 picture 위 클릭은 항상 picture 객체선택 (표 셀 안 picture 와 동작 일관).
    // cellPath 동반(글상자/셀 중첩) image/equation 만 가로채고, picture 없는 글상자 영역
    // 클릭은 아래 텍스트 편집으로 fall-through.
    if (hit.isTextBox) {
      const tbPic = this.findPictureAtClick(pageIdx, pageX, pageY);
      if (tbPic && (tbPic.type === 'image' || tbPic.type === 'equation') && (tbPic as any).cellPath) {
        selectPointerObjectFromHit.call(this, tbPic);
        return;
      }
    }

    // 글상자 내부 텍스트/빈 영역 직접 히트 → 바로 캐럿 진입 (한컴 UX).
    // [Task #919] hit_test_native 가 글상자 안 빈 영역에서도 isTextBox=true 반환.
    if (hit.isTextBox) {
      this.exitPictureObjectSelectionIfNeeded();
      this.cursor.clearSelection();
      this.cursor.moveToHit(hit);
      this.cursor.resetPreferredX();
      this.cursor.setAnchor();
      this.active = true;
      this.startTextSelectionDrag(e);
      this.updateCaret();
      // [Task #394] 셀 진입 자동 ON 로직 비활성화 — input-handler.ts 의 코멘트 참고.
      // this.checkTransparentBordersTransition();
      document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
      this.textarea.focus();
      return;
    }

    // 그림/글상자 클릭 감지
    {
      const picHit = this.findPictureAtClick(pageIdx, pageX, pageY);
      const editGroupText = picHit?.type === 'group' && e.button === 0 && !e.shiftKey
        && isGroupTextHit(this, picHit, hit, pageX, pageY);
      if (picHit && !editGroupText) {
        // Shift+클릭: 다중 선택 + 맨 앞으로 이동
        if (e.shiftKey && this.cursor.isInPictureObjectSelection()) {
          bringShapeToFront.call(this, picHit);
          const selType = picHit.type === 'shape' ? 'shape' as const : picHit.type as any;
          this.cursor.togglePictureObjectSelection({ ...picHit, type: selType });
          this.caret.hide();
          this.selectionRenderer.clear();
          this.renderPictureObjectSelection();
          this.eventBus.emit('picture-object-selection-changed', this.cursor.isInPictureObjectSelection());
          this.textarea.focus();
          return;
        }

        if (picHit.type === 'line') {
          selectLineObjectFromHit.call(this, picHit);
          return;
        }
        if (picHit.type === 'shape') {
          // 이미 편집 중인 같은 글상자 → hitTest 위치로 커서 이동
          if (this.cursor.isInTextBox()) {
            const pos = this.cursor.getPosition();
            if (pos.parentParaIndex === picHit.ppi && pos.controlIndex === picHit.ci) {
              this.cursor.clearSelection();
              this.cursor.moveToHit(hit);
              this.cursor.resetPreferredX();
              this.cursor.setAnchor();
              this.active = true;
              this.startTextSelectionDrag(e);
              this.updateCaret();
              document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
              this.textarea.focus();
              return;
            }
          }
          // [Task #919] 한컴 UX: 글상자 (Shape with text_box) 의 외곽 경계선만
          // 객체 선택, 내부 클릭은 즉시 텍스트 편집 진입. picHit 의 shape 분기는
          // 이미 hit 가 본문 fall-through 후 도달 — hit.isTextBox=false 상태.
          // 외곽 경계선 검사 → 통과 시 객체 선택, 아니면 본 분기 무시하고 일반
          // 캐럿 배치로 fall-through.
          // (글상자 내부 영역은 위쪽 hit.isTextBox 분기 + isShapeBorderClick 으로
          // 이미 처리됨. 본 분기는 hit_test_native 가 textbox_hit 매칭 못한 케이스
          // 또는 글상자 안 표/이미지 hit 등으로 textbox 처리가 안 된 케이스.)
          if (this.isShapeBorderClickByRef(pageX, pageY, picHit.sec, picHit.ppi, picHit.ci)) {
            bringShapeToFront.call(this, picHit);
            this.cursor.clearSelection();
            this.exitPictureObjectSelectionIfNeeded();
            this.cursor.enterPictureObjectSelectionDirect(
              picHit.sec, picHit.ppi, picHit.ci, 'shape',
              undefined, undefined, (picHit as any).headerFooter,
              undefined, undefined, undefined, undefined, (picHit as any).pageIndex,
            );
            this.active = true;
            this.caret.hide();
            this.selectionRenderer.clear();
            this.renderPictureObjectSelection();
            this.eventBus.emit('picture-object-selection-changed', true);
            this.textarea.focus();
            return;
          }
          // 글상자 내부 클릭이나 hit_test_native 가 textbox 매칭 안 한 케이스
          // → 일반 캐럿 배치로 fall-through (글상자 가로채기 제거)
        }
        // 이미지/방정식/OLE → 객체 선택 (z-order 미지원)
        this.cursor.clearSelection();
        this.exitPictureObjectSelectionIfNeeded();
        this.cursor.enterPictureObjectSelectionDirect(
          picHit.sec, picHit.ppi, picHit.ci, picHit.type,
          picHit.cellIdx, picHit.cellParaIdx, (picHit as any).headerFooter,
          (picHit as any).outerTableControlIdx,
          (picHit as any).cellPath,
          (picHit as any).noteRef,
          (picHit as any).missing,
          (picHit as any).pageIndex,
        );
        this.active = true;
        this.caret.hide();
        this.selectionRenderer.clear();
        this.renderPictureObjectSelection();
        this.eventBus.emit('picture-object-selection-changed', true);
        this.textarea.focus();
        return;
      }
    }

    // 양식 개체 클릭 감지
    {
      const formHit = this.wasm.getFormObjectAt(pageIdx, pageX, pageY);
      if (formHit.found) {
        this.handleFormObjectClick(formHit, pageIdx, zoom);
        this.textarea.focus();
        return;
      }
    }

    if (e.shiftKey) {
      // Shift+클릭: 현재 위치에서 클릭 위치까지 선택 확장
      this.cursor.setAnchor(); // anchor가 없으면 현재 커서 위치를 anchor로
      this.cursor.moveToHit(hit);
      this.active = true;
      this.updateCaret();
      this.textarea.focus();
      return;
    }

    // 일반 클릭: 커서 배치 + 드래그 시작
    this.cursor.clearSelection();
    this.cursor.moveToHit(hit);
    this.cursor.resetPreferredX();
    this.prepareClickHerePointerEntry?.(pageX);
    this.cursor.setAnchor(); // 드래그 시작점(anchor) 설정
    this.active = true;
    if (
      e.button === 0 &&
      hit.parentParaIndex !== undefined &&
      hit.controlIndex !== undefined &&
      !hit.isTextBox
    ) {
      const cellRC = this.hitTestCellRowCol(e);
      if (cellRC) startCellSelectionDragCandidate.call(this, e, cellRC);
    } else {
      this.cellSelectionDragCandidate = null;
    }
    this.startTextSelectionDrag(e);

    const rect = this.cursor.getRect();
    if (rect) {
      this.caret.show(rect, zoom);
    }
    this.selectionRenderer.clear();
    this.emitCursorFormatState();
    // [Task #394] 셀 진입 자동 ON 로직 비활성화 — input-handler.ts 의 코멘트 참고.
    // this.checkTransparentBordersTransition();

    // 필드(누름틀) 마커 표시 + 상태 표시줄 갱신
    this.updateFieldMarkers();

    // 드래그 종료를 위한 mouseup 리스너 (document에 등록)
    document.addEventListener('mouseup', this.onMouseUpBound, { once: true });

    // textarea에 포커스하여 키보드 입력 수신
    this.textarea.focus();
  } catch (err) {
    console.warn('[InputHandler] hitTest 실패:', err);
  }
}

export function onDblClick(this: any, e: MouseEvent): void {
  if (!this.active) return;
  if (this.imagePlacementMode || this.textboxPlacementMode) return;

  // 다각형 그리기 모드: 더블클릭으로 완료
  if (this.polygonDrawingMode) {
    e.preventDefault();
    this.finishPolygonDrawing();
    return;
  }

  const target = e.target as HTMLElement;
  if (target.closest('#menu-bar') || target.closest('#icon-toolbar') || target.closest('#style-bar')) return;

  // 머리말/꼬리말 영역 더블클릭 → 편집 모드 진입
  if (!this.cursor.isInHeaderFooter()) {
    try {
      const zoom = this.viewportManager.getZoom();
      const sc = this.container.querySelector('#scroll-content');
      if (sc) {
        const cr = sc.getBoundingClientRect();
        const contentX = e.clientX - cr.left;
        const contentY = e.clientY - cr.top;
        const pageIdx = this.virtualScroll.getPageAtPoint(contentX, contentY);
        if (pageIdx >= 0) {
          const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
          const pageDisplayWidth = this.virtualScroll.getPageWidth(pageIdx);
          const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, (sc as HTMLElement).clientWidth);
          const pageX = (contentX - pageLeft) / zoom;
          const pageY = (contentY - pageOffset) / zoom;
          const hfHit = this.wasm.hitTestHeaderFooter(pageIdx, pageX, pageY);
          if (hfHit.hit) {
            e.preventDefault();
            const sectionIdx = hfHit.sectionIndex ?? 0;
            const applyTo = hfHit.applyTo ?? 0;
            const isHeader = hfHit.isHeader ?? true;
            // 머리말/꼬리말이 없으면 생성
            const existing = JSON.parse(this.wasm.getHeaderFooter(sectionIdx, isHeader, applyTo));
            if (!existing.exists) {
              this.wasm.createHeaderFooter(sectionIdx, isHeader, applyTo);
            }
            this.cursor.enterHeaderFooterMode(isHeader, sectionIdx, applyTo, pageIdx);
            emitHeaderFooterModeChanged(this.eventBus, this.cursor);
            this.updateCaret();
            this.textarea.focus();
            return;
          }
        }
      }
    } catch { /* hitTest 실패 시 무시 */ }
  }

  // 객체 선택 중 더블클릭
  if (this.cursor.isInPictureObjectSelection()) {
    const ref = this.cursor.getSelectedPictureRef();
    // [Task #2230] 그림 미지정 placeholder → 그림 지정 (파일 선택)
    if (ref && ref.type === 'image' && ref.missing) {
      e.preventDefault();
      this.promptAssignPictureImage(ref);
      return;
    }
    // 수식 객체 → 수식 편집 대화상자
    if (ref && ref.type === 'equation') {
      e.preventDefault();
      this.eventBus.emit('equation-edit-request', { sec: ref.sec, ppi: ref.ppi, ci: ref.ci });
      return;
    }
    // [#4694] 차트(ole) 객체 → 차트 데이터 편집 대화상자 (한컴 더블클릭 UX 동형).
    // 대조 실패(차트 아님·미지원 컨테이너)면 기존처럼 아무 동작 없음.
    if (ref && ref.type === 'ole') {
      let editable = false;
      try {
        const target = chartTargetFromSelection(ref);
        editable = target !== null && matchChartRef(this.wasm.listCharts(), target) !== null;
      } catch { editable = false; }
      if (editable) {
        e.preventDefault();
        this.eventBus.emit('chart-data-edit-request');
        return;
      }
      // 한/글 5.x 수식은 OLE로 저장된다. 차트가 아닌 OLE는 명령 쪽에서 Contents를
      // 검증해 native equation으로 전환한 뒤 수식 편집기를 연다(#7105).
      e.preventDefault();
      this.eventBus.emit('equation-edit-request', { sec: ref.sec, ppi: ref.ppi, ci: ref.ci });
      return;
    }
    // 글상자 객체 → 텍스트 편집 진입
    if (ref && ref.type === 'shape') {
      e.preventDefault();
      const pagePoint = this.pagePointFromClientPoint(e.clientX, e.clientY);
      const hit = this.hitTestFromEvent(e);
      let canEnter = false;
      if (pagePoint && hit?.isTextBox && hit.sectionIndex === ref.sec
          && hit.parentParaIndex === ref.ppi && hit.controlIndex === ref.ci) {
        try {
          const path = hit.cellPath ?? [{ controlIndex: ref.ci, cellIndex: 0, cellParaIndex: hit.cellParaIndex ?? 0 }];
          const target = this.wasm.getCursorRectByPathNear(
            ref.sec, ref.ppi, JSON.stringify(path), hit.charOffset, pagePoint.pageIdx,
          );
          // #686 protects repeated master-page objects whose editable target is
          // on another page. Paragraph 0 alone does not establish that origin.
          canEnter = target.pageIndex === pagePoint.pageIdx;
        } catch {
          // Unresolvable/repeated drawing is not a body TextBox editing target.
        }
      }
      this.cursor.exitPictureObjectSelection();
      this.pictureObjectRenderer?.clear();
      this.eventBus.emit('picture-object-selection-changed', false);
      if (canEnter && hit) {
        this.cursor.clearSelection();
        this.cursor.moveToHit(hit);
        this.cursor.resetPreferredX();
        this.updateCaret();
      }
      this.textarea.focus();
      return;
    }
  }
}

export function onContextMenu(this: any, e: MouseEvent): void {
  e.preventDefault();
  if (!this.active || !this.contextMenu) return;

  // 그림 객체 선택 중 우클릭 → 그림 객체 메뉴 표시 (선택 유지)
  if (this.cursor.isInPictureObjectSelection()) {
    this.contextMenu.show(e.clientX, e.clientY, this.getPictureObjectContextMenuItems());
    return;
  }

  // 표 객체 선택 중 우클릭 → 표 객체 메뉴 표시 (선택 유지)
  if (this.cursor.isInTableObjectSelection()) {
    this.contextMenu.show(e.clientX, e.clientY, this.getTableObjectContextMenuItems());
    return;
  }

  // 머리말/꼬리말 편집 모드 우클릭 → 전용 메뉴 (글자/문단 모양 포함)
  if (this.cursor.isInHeaderFooter()) {
    this.contextMenu.show(e.clientX, e.clientY, this.getDefaultContextMenuItems());
    return;
  }

  // 클릭 좌표 → hitTest로 표 셀 내부/외부 판별
  const zoom = this.viewportManager.getZoom();
  const scrollContent = this.container.querySelector('#scroll-content')!;
  const contentRect = scrollContent.getBoundingClientRect();
  const contentX = e.clientX - contentRect.left;
  const contentY = e.clientY - contentRect.top;
  const pageIdx = this.virtualScroll.getPageAtPoint(contentX, contentY);
  const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
  const pageDisplayWidth = this.virtualScroll.getPageWidth(pageIdx);
  const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, scrollContent.clientWidth);
  const pageX = (contentX - pageLeft) / zoom;
  const pageY = (contentY - pageOffset) / zoom;

  let hit: HitTestResult | null = null;
  try {
    if (pageIdx >= 0 && pageIdx < this.wasm.pageCount) hit = this.wasm.hitTest(pageIdx, pageX, pageY);
  } catch { /* hitTest 실패 시 일반 메뉴를 표시한다. */ }
  const inTable = hit?.parentParaIndex !== undefined && !hit.isTextBox;

  let items: ContextMenuItem[] = inTable
    ? this.getTableContextMenuItems()
    : this.getDefaultContextMenuItems();

  if (hit && this.canEditHyperlink() && !isProtectedCellHit(this, hit)) {
    try {
      const generation = this.wasm.documentGeneration;
      const location = JSON.stringify(hyperlinkTarget(hit));
      const selection = this.getSelection() as { start: DocumentPosition; end: DocumentPosition } | null;
      const sameText = selection && JSON.stringify(hyperlinkTarget(selection.start)) === location
        && JSON.stringify(hyperlinkTarget(selection.end)) === location;
      const spansBodyParagraphs = selection && selection.start.parentParaIndex === undefined
        && selection.end.parentParaIndex === undefined && hit.parentParaIndex === undefined
        && selection.start.sectionIndex === hit.sectionIndex && selection.end.sectionIndex === hit.sectionIndex
        && selection.start.paragraphIndex !== selection.end.paragraphIndex;
      const inside = sameText && hit.charOffset >= selection.start.charOffset && hit.charOffset <= selection.end.charOffset
        || spansBodyParagraphs && hit.paragraphIndex >= selection.start.paragraphIndex
          && hit.paragraphIndex <= selection.end.paragraphIndex
          && (hit.paragraphIndex !== selection.start.paragraphIndex || hit.charOffset >= selection.start.charOffset)
          && (hit.paragraphIndex !== selection.end.paragraphIndex || hit.charOffset <= selection.end.charOffset);
      const memo = (this.wasm.getMemos() as MemoInfo[]).find(candidate => {
        if (candidate.parentId !== null || candidate.sectionIndex !== hit!.sectionIndex
          || candidate.paraIndex !== (hit!.parentParaIndex ?? hit!.paragraphIndex)) return false;
        const target = this.wasm.getMemoTarget(candidate, true);
        if (!target || JSON.stringify(hyperlinkTarget(target.start)) !== location) return false;
        return target.highlight.length
          ? target.highlight.some((r: { pageIndex: number; x: number; y: number; width: number; height: number }) =>
            r.pageIndex === pageIdx && pageX >= r.x && pageX <= r.x + r.width && pageY >= r.y && pageY <= r.y + r.height)
          : target.start.charOffset === hit.charOffset;
      });
      items = [...items, { type: 'separator' },
        { type: 'command', commandId: 'insert:comment', label: t('dialog.memo.insertHere'), params: {
          compose: 'insert', generation, position: hit, selection: inside ? selection : null,
        } }];
      if (memo?.editable) {
        items.push(
          { type: 'command', commandId: 'insert:comment', label: t('dialog.memo.editHere'),
            params: { memoId: memo.id, compose: 'update', generation } },
          { type: 'command', commandId: 'insert:comment', label: t('dialog.memo.delete'),
            params: { memoId: memo.id, compose: 'remove', generation } },
        );
      }
    } catch { /* 주소를 확인할 수 없는 대상에는 메모 명령을 표시하지 않는다. */ }
  }

  const hyperlinkHit = hyperlinkAtPointer(this, e);
  if (hyperlinkHit) {
    this.cursor.clearSelection();
    this.cursor.moveTo(hyperlinkHit.position);
    this.cursor.resetPreferredX();
    this.updateCaret();
    this.selectionRenderer.clear();
    items = [...items, { type: 'separator' },
      { type: 'command', commandId: 'hyperlink:edit', label: t('menu.context.hyperlinkEdit') },
      { type: 'command', commandId: 'hyperlink:remove' }];
    this.contextMenu.show(e.clientX, e.clientY, items);
    return;
  }

  // 누름틀 필드 내부이면 필드 메뉴 항목 추가
  try {
    const fi = this.wasm.getFieldInfoAt(this.cursor.getPosition());
    if (fi.inField) {
      items = [
        ...items,
        { type: 'separator' },
        { type: 'command', commandId: 'field:edit' },
        { type: 'command', commandId: 'field:remove' },
      ];
    }
  } catch { /* 무시 */ }

  this.contextMenu.show(e.clientX, e.clientY, items);
}

function updateConnectorMidpointDrag(this: any, event: MouseEvent): void {
  const drag = this.connectorMidpointDrag;
  const rect = this.container.querySelector('#scroll-content')?.getBoundingClientRect();
  if (!drag || !rect) return;
  const xAxis = drag.axis === 'x';
  const coordinate = xAxis ? event.clientX - rect.left : event.clientY - rect.top;
  const delta = Math.round((coordinate - drag.start) / drag.zoom * (7200 / 96));
  // 두 안쪽 점은 이동 축의 좌표가 같다. 실제 적용량만 기록해 양 끝에서도 되돌릴 수 있다.
  const total = Math.max(-0x7fffffff, -0x80000000 - drag.original,
    Math.min(0x7fffffff, 0x7fffffff - drag.original, delta));
  const step = total - drag.applied;
  if (step === 0) return;
  const { sec, ppi, ci, cellPath } = drag.ref;
  this.wasm.moveConnectorMidpoint(sec, ppi, ci, xAxis ? step : 0, xAxis ? 0 : step, cellPath);
  drag.applied = total;
  this.eventBus.emit('document-changed');
  this.renderPictureObjectSelection();
}

// DOM 이벤트나 hit 결과는 보관하지 않는다. 프레임 실행 시 마지막 좌표를
// 현재 쪽 배치에 투영해 링크, 표 경계, 그림 순서로 검사한다.
export function watchPointerHover(self: any) {
  let pending: { clientX: number; clientY: number; generation: number; frame: number } | null = null;
  let resizeCursor = '';
  function cancelPending(): void {
    if (pending) cancelAnimationFrame(pending.frame);
    pending = null;
    clearHyperlinkHover(self);
    if (self.protectedCellHoverEl?.style.display === 'flex') hideProtectedCellHover(self);
  }

  function reset(): void {
    cancelPending();
    if (resizeCursor && !self.isResizeDragging) {
      self.tableResizeRenderer?.clear();
      if (self.container.style.cursor === resizeCursor) self.container.style.cursor = '';
    }
    resizeCursor = '';
  }

  function schedule({ clientX, clientY }: MouseEvent): void {
    const generation = self.wasm?.documentGeneration;
    if (pending) {
      pending.clientX = clientX;
      pending.clientY = clientY;
      pending.generation = generation;
      return;
    }
    const point = { clientX, clientY, generation, frame: 0 };
    pending = point;
    point.frame = requestAnimationFrame(() => {
      if (pending !== point) return;
      pending = null;
      if (point.generation !== self.wasm?.documentGeneration || self.isDragging || self.isResizeDragging
          || self.cursor.isInPictureObjectSelection() || self.cursor.isInTableObjectSelection()) {
        reset();
        return;
      }
      handleResizeHover.call(self, point);
      const cursor = self.container.style.cursor;
      resizeCursor = cursor === 'row-resize' || cursor === 'col-resize' ? cursor : '';
    });
  }

  const stop = [
    'document-mutated', 'document-changed', 'document-swapped', 'create-new-document',
    'document-layout-refreshed', 'document-view-changed', 'zoom-changed', 'viewport-resize', 'viewport-scroll',
    'picture-object-selection-changed', 'table-object-selection-changed',
  ].map(event => self.eventBus.on(event, reset));
  self.container.addEventListener('mouseleave', reset);
  function dispose(): void {
    self.container.removeEventListener('mouseleave', reset);
    for (const unsubscribe of stop) unsubscribe();
    reset();
  }
  return { schedule, cancelPending, reset, dispose };
}

function startInlineDrag(this: any, e: MouseEvent, ref: any, table: boolean): void {
  e.preventDefault();
  this.active = true;
  this.inlineDrag = { source: inlineSource(ref, table), startX: e.clientX, startY: e.clientY, moved: false, table };
  this.container.style.cursor = 'move';
  document.addEventListener('mouseup', this.onMouseUpBound, { once: true });
  this.textarea.focus();
}

function updateInlineDrag(this: any, e: MouseEvent) {
  const state = this.inlineDrag;
  if (!state.moved && Math.hypot(e.clientX - state.startX, e.clientY - state.startY) < 3) return null;
  state.moved = true;
  const sc = this.container.querySelector('#scroll-content');
  if (!sc) return null;
  const bounds = sc.getBoundingClientRect();
  const cx = e.clientX - bounds.left;
  const cy = e.clientY - bounds.top;
  const page = this.virtualScroll.getPageAtPoint(cx, cy);
  const zoom = this.viewportManager.getZoom();
  const x = (cx - this.virtualScroll.getPageLeftResolved(page, sc.clientWidth)) / zoom;
  const y = (cy - this.virtualScroll.getPageOffset(page)) / zoom;
  // Ctrl(맥은 Cmd)을 누른 채 끌면 한/글처럼 원본을 두고 복사한다.
  this.container.style.cursor = e.ctrlKey || e.metaKey ? 'copy' : 'move';
  this.caret.hide();
  if (x < 0 || y < 0 || x > this.virtualScroll.getPageWidth(page) || y > this.virtualScroll.getPageHeight(page)) return null;
  try {
    const target = previewInlineDrop(this.wasm, this.wasm.hitTest(page, x, y));
    if (!target || target.rect.pageIndex !== page) return null;
    this.caret.show(target.rect, zoom);
    return target.destination;
  } catch {
    return null;
  }
}

export function cancelInlineDrag(this: any): void {
  this.inlineDrag = null;
  this.caret.hide();
  this.container.style.cursor = '';
  document.removeEventListener('mouseup', this.onMouseUpBound);
}

function finishInlineDrag(this: any, e: MouseEvent): void {
  const state = this.inlineDrag;
  const target = updateInlineDrag.call(this, e);
  cancelInlineDrag.call(this);
  const copy = e.ctrlKey || e.metaKey;
  // 옮기기는 자기 칸 안에 놓을 수 없지만, 복사는 원본이 남으므로 한/글처럼 놓을 수 있다.
  if (!target || (!copy && insideSource(state.source, target))) return;
  let moved: import('./inline-control-drag').InlineMove | undefined;
  const operationType = copy ? 'copyInlineControl' : 'moveInlineControl';
  this.executeOperation({ kind: 'snapshot', operationType, operation: (wasm: WasmBridge) => {
    const result = copy
      ? wasm.copyInlineControl(state.source, target)
      : wasm.moveInlineControl(state.source, target);
    if (!result.changed) return null;
    if (state.table) {
      this.cursor.exitTableObjectSelection();
      this.tableObjectRenderer?.clear();
      this.eventBus.emit('table-object-selection-changed', false);
    } else {
      this.exitPictureObjectSelectionIfNeeded();
    }
    moved = result;
    return inlinePosition(result);
  }});
  if (!moved) return;
  const { owner, controlIndex } = moved.address;
  const { sectionIndex: sec, paragraphIndex: ppi } = owner;
  const path = inlinePosition(moved).cellPath ?? [];
  if (state.table) {
    const cellPath = path.length
      ? [...path, { controlIndex, cellIndex: 0, cellParaIndex: 0 }]
      : undefined;
    selectTableObject.call(this, { sec, ppi, ci: path[0]?.controlIndex ?? controlIndex, cellPath });
  } else {
    const cell = path.at(-1);
    selectPointerObjectFromHit.call(this, {
      sec, ppi, ci: controlIndex, type: 'image', cellPath: path.length ? path : undefined,
      outerTableControlIdx: path[0]?.controlIndex, cellIdx: cell?.cellIndex, cellParaIdx: cell?.cellParaIndex,
    });
  }
}

export function onMouseMove(this: any, e: MouseEvent): void {
  if (this.inlineDrag) {
    updateInlineDrag.call(this, e);
    return;
  }
  if (this.connectorMidpointDrag) {
    if (!this.dragRafId) {
      this.dragRafId = requestAnimationFrame(() => {
        this.dragRafId = 0;
        updateConnectorMidpointDrag.call(this, e);
      });
    }
    return;
  }
  // 연결선 드로잉 모드: 연결점 오버레이 + 프리뷰
  if (this.connectorDrawingMode) {
    const sc = this.container.querySelector('#scroll-content');
    if (sc) {
      const zoom = this.viewportManager.getZoom();
      const cr = sc.getBoundingClientRect();
      const cx = e.clientX - cr.left;
      const cy = e.clientY - cr.top;
      const pi = this.virtualScroll.getPageAtPoint(cx, cy);
      const po = this.virtualScroll.getPageOffset(pi);
      const pw = this.virtualScroll.getPageWidth(pi);
      const pl = this.virtualScroll.getPageLeftResolved(pi, sc.clientWidth);
      const pageX = (cx - pl) / zoom;
      const pageY = (cy - po) / zoom;
      _connector.showConnectionPointOverlay.call(this, pi, pageX, pageY);
      if (this.connectorStartRef) {
        _connector.updateConnectorPreview.call(this,
          this.connectorStartRef.x, this.connectorStartRef.y,
          pageX, pageY, this.connectorStartRef.pageIdx ?? pi);
      }
    }
    return;
  }

  // 다각형 그리기 모드: 마우스 이동 시 프리뷰
  if (this.polygonDrawingMode && this.polygonPoints.length > 0) {
    this.updatePolygonOverlay(e.clientX, e.clientY);
    return;
  }

  // 그림 배치 모드 드래그 중
  if (this.imagePlacementMode && this.imagePlacementDrag) {
    this.imagePlacementDrag.currentClientX = e.clientX;
    this.imagePlacementDrag.currentClientY = e.clientY;
    const dx = e.clientX - this.imagePlacementDrag.startClientX;
    const dy = e.clientY - this.imagePlacementDrag.startClientY;
    if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
      this.imagePlacementDrag.isDragging = true;
    }
    this.showImagePlacementOverlay(
      this.imagePlacementDrag.startClientX, this.imagePlacementDrag.startClientY,
      e.clientX, e.clientY,
    );
    return;
  }

  // 글상자 배치 모드 드래그 중
  if (this.textboxPlacementMode && this.textboxPlacementDrag) {
    this.textboxPlacementDrag.currentClientX = e.clientX;
    this.textboxPlacementDrag.currentClientY = e.clientY;
    const dx = e.clientX - this.textboxPlacementDrag.startClientX;
    const dy = e.clientY - this.textboxPlacementDrag.startClientY;
    if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
      this.textboxPlacementDrag.isDragging = true;
    }
    this.showTextboxPlacementOverlay(
      this.textboxPlacementDrag.startClientX, this.textboxPlacementDrag.startClientY,
      e.clientX, e.clientY, e.shiftKey,
    );
    return;
  }

  // 직선 끝점 드래그 중
  if (this.isLineEndpointDragging && this.lineEndpointState) {
    if (this.dragRafId) return;
    this.dragRafId = requestAnimationFrame(() => {
      this.dragRafId = 0;
      if (!this.isLineEndpointDragging || !this.lineEndpointState) return;
      const st = this.lineEndpointState;
      const sc = this.container.querySelector('#scroll-content');
      if (!sc) return;
      const cr = sc.getBoundingClientRect();
      const cx = e.clientX - cr.left;
      const cy = e.clientY - cr.top;
      const px = (cx - st.pageLeft) / st.zoom;
      const py = (cy - st.pageOffset) / st.zoom;
      // page px → HWPUNIT
      const PX2HWP = 75;
      let newX = Math.round(px * PX2HWP);
      let newY = Math.round(py * PX2HWP);

      // Shift: 수평/수직/45도 스냅
      if (e.shiftKey) {
        const bbox = this.findPictureBbox(st.ref);
        if (bbox) {
          const gx1 = Math.round(bbox.x1 * PX2HWP);
          const gy1 = Math.round(bbox.y1 * PX2HWP);
          const gx2 = Math.round(bbox.x2 * PX2HWP);
          const gy2 = Math.round(bbox.y2 * PX2HWP);
          const [fx, fy] = st.endpoint === 'start' ? [gx2, gy2] : [gx1, gy1];
          const ddx = newX - fx, ddy = newY - fy;
          const angle = Math.atan2(ddy, ddx);
          const snapAngle = Math.round(angle / (Math.PI / 4)) * (Math.PI / 4);
          const dist = Math.sqrt(ddx * ddx + ddy * ddy);
          newX = fx + Math.round(dist * Math.cos(snapAngle));
          newY = fy + Math.round(dist * Math.sin(snapAngle));
        }
      }
      // 고정점: 현재 속성에서 가져옴
      try {
        const bbox = this.findPictureBbox(st.ref);
        if (!bbox) return;
        // 현재 시작/끝 글로벌 좌표
        const gx1 = Math.round(bbox.x1 * PX2HWP);
        const gy1 = Math.round(bbox.y1 * PX2HWP);
        const gx2 = Math.round(bbox.x2 * PX2HWP);
        const gy2 = Math.round(bbox.y2 * PX2HWP);
        const [sx, sy, ex, ey] = st.endpoint === 'start'
          ? [newX, newY, gx2, gy2]
          : [gx1, gy1, newX, newY];
        this.wasm.moveLineEndpoint(st.ref.sec, st.ref.ppi, st.ref.ci, sx, sy, ex, ey);
        this.eventBus.emit('document-changed');
        this.renderPictureObjectSelection();
      } catch { /* ignore */ }
    });
    return;
  }

  // [#10403] 표 손잡이 크기 끌기 중: 안내선만
  if (this.tableHandleDragState) {
    updateTableHandleDrag.call(this, e);
    return;
  }

  // 표 이동 드래그 중
  if (this.isMoveDragging && this.moveDragState) {
    if (this.dragRafId) return;
    this.dragRafId = requestAnimationFrame(() => {
      this.dragRafId = 0;
      if (!this.isMoveDragging || !this.moveDragState) return;
      this.updateMoveDrag(e);
    });
    return;
  }

  // 그림 이동 드래그 중
  if (this.isPictureMoveDragging && this.pictureMoveState) {
    if (this.dragRafId) return;
    this.dragRafId = requestAnimationFrame(() => {
      this.dragRafId = 0;
      if (!this.isPictureMoveDragging || !this.pictureMoveState) return;
      this.updatePictureMoveDrag(e);
    });
    return;
  }

  // 그림 회전 드래그 중: 실시간 각도 계산
  if (this.isPictureRotateDragging && this.pictureRotateState) {
    if (this.dragRafId) return;
    this.dragRafId = requestAnimationFrame(() => {
      this.dragRafId = 0;
      if (!this.isPictureRotateDragging || !this.pictureRotateState) return;
      this.updatePictureRotateDrag(e);
    });
    return;
  }

  // 그림 리사이즈 드래그 중: 실시간 피드백
  if (this.isPictureResizeDragging && this.pictureResizeState) {
    if (this.dragRafId) return;
    this.dragRafId = requestAnimationFrame(() => {
      this.dragRafId = 0;
      if (!this.isPictureResizeDragging || !this.pictureResizeState) return;
      this.updatePictureResizeDrag(e);

      // 드래그 중에도 커서 방향 업데이트 (Flipping 대응)
      const state = this.pictureResizeState;
      const angleDeg = (state.rotationAngle ?? 0) as number;
      this.container.style.cursor = getRotatedCursor(state.dir, angleDeg);
    });
    return;
  }

  // 리사이즈 드래그 중: 마커 위치 갱신
  if (this.isResizeDragging && this.resizeDragState) {
    if (this.dragRafId) return;
    this.dragRafId = requestAnimationFrame(() => {
      this.dragRafId = 0;
      if (!this.isResizeDragging || !this.resizeDragState) return;
      this.updateResizeDrag(e);
    });
    return;
  }

  // 셀 블록 선택 드래그 중
  if (this.cellSelectionDragState) {
    updateCellSelectionDrag.call(this, e);
    return;
  }

  // 드래그 중: requestAnimationFrame으로 throttle하여 성능 확보
  if (this.isDragging) {
    if (promoteCellSelectionDragCandidate.call(this, e)) return;
    this.updateTextSelectionDragPointer(e);
    if (this.dragRafId) return; // 이미 예약된 프레임이 있으면 건너뜀
    this.dragRafId = requestAnimationFrame(() => {
      this.dragRafId = 0;
      if (!this.isDragging) return;
      // [Task #661] 포인터 좌표 기반 hit-test (드래그 영역의 자동 스크롤 영역과 동기).
      // PR #693 의 직접 hit + moveTo + updateCaretDuringDrag 영역은 PR #718 의
      // updateTextSelectionDragFromPointer 래퍼 영역에 포함됨 (dragLastClientX/Y 사용).
      // [Issue #669] 셀 가드는 input-handler.ts 의 래퍼 내부에 적용됨.
      this.updateTextSelectionDragFromPointer();
    });
    return;
  }

  // 그림 객체 선택 중 → 핸들 커서 변경
  if (this.cursor.isInPictureObjectSelection() && this.pictureObjectRenderer) {
    const scrollContent = this.container.querySelector('#scroll-content');
    if (!scrollContent) return;
    const contentRect = scrollContent.getBoundingClientRect();
    const x = e.clientX - contentRect.left;
    const y = e.clientY - contentRect.top;
    const dir = this.pictureObjectRenderer.getHandleAtPoint(x, y);
    if (dir) {
      const ref = this.cursor.getSelectedPictureRef();
      if (ref) {
        try {
          const props = this.getObjectProperties(ref);
          if (props.sizeProtect) {
            this.container.style.cursor = '';
            return;
          }
          if (dir === 'midpoint') {
            this.container.style.cursor = props.connectorMidAxis === 'x' ? 'ew-resize' : 'ns-resize';
            return;
          }
        } catch { /* ignore */ }
      }
      if (dir === 'rotate') {
        this.container.style.cursor = 'grab';
      } else {
        // 회전된 도형의 경우 커서 방향도 회전시켜 표시
        let angleDeg = 0;
        if (ref && (ref.type === 'shape' || ref.type === 'ole')) {
          try {
            const props = this.getObjectProperties(ref);
            angleDeg = (props.rotationAngle ?? 0) as number;
          } catch { /* ignore */ }
        }
        this.container.style.cursor = getRotatedCursor(dir, angleDeg);
      }
    } else {
      // 핸들 밖 → 그림 본체 위이면 move 커서
      const ref = this.cursor.getSelectedPictureRef();
      if (ref) {
        const picBbox = this.findPictureBbox(ref);
        if (picBbox) {
          const zoom = this.viewportManager.getZoom();
          const pi = this.virtualScroll.getPageAtPoint(x, y);
          const po = this.virtualScroll.getPageOffset(pi);
          const pw = this.virtualScroll.getPageWidth(pi);
          const pl = this.virtualScroll.getPageLeftResolved(pi, scrollContent.clientWidth);
          const px = (x - pl) / zoom;
          const py = (y - po) / zoom;
          if (pi === picBbox.pageIndex &&
              px >= picBbox.x && px <= picBbox.x + picBbox.w &&
              py >= picBbox.y && py <= picBbox.y + picBbox.h) {
            try {
              const props = this.getObjectProperties(ref);
              this.container.style.cursor = props.treatAsChar ? '' : 'move';
            } catch {
              this.container.style.cursor = '';
            }
          } else {
            this.container.style.cursor = '';
          }
        } else {
          this.container.style.cursor = '';
        }
      } else {
        this.container.style.cursor = '';
      }
    }
    return;
  }

  // 표 객체 선택 중 → 핸들 커서 변경
  if (this.cursor.isInTableObjectSelection() && this.tableObjectRenderer) {
    const scrollContent = this.container.querySelector('#scroll-content');
    if (!scrollContent) return;
    const contentRect = scrollContent.getBoundingClientRect();
    const x = e.clientX - contentRect.left;
    const y = e.clientY - contentRect.top;

    const dir = this.tableObjectRenderer.getHandleAtPoint(x, y);
    if (dir) {
      // [#10403] 한/글 2022: e·s·se 만 크기 조절, 나머지 다섯은 이동(금지 표시)
      this.container.style.cursor = tableHandleCursor(dir, this.tableObjectRenderer.tableSizeProtected);
    } else {
      // 핸들 밖이면 표 내부인지 확인 → move 커서
      const ref = this.cursor.getSelectedTableRef();
      if (ref) {
        const zoom = this.viewportManager.getZoom();
        const pi = this.virtualScroll.getPageAtPoint(x, y);
        const po = this.virtualScroll.getPageOffset(pi);
        const pw = this.virtualScroll.getPageWidth(pi);
        const pl = this.virtualScroll.getPageLeftResolved(pi, scrollContent.clientWidth);
        const px = (x - pl) / zoom;
        const py = (y - po) / zoom;
        try {
          const bbox = this.wasm.getTableBBoxAtPage(ref.sec, ref.ppi, ref.ci, pi);
          if (px >= bbox.x && px <= bbox.x + bbox.width &&
              py >= bbox.y && py <= bbox.y + bbox.height) {
            this.container.style.cursor = 'move';
          } else {
            this.container.style.cursor = '';
          }
        } catch {
          this.container.style.cursor = '';
        }
      } else {
        this.container.style.cursor = '';
      }
    }
    return;
  }

  this.pointerHover.schedule(e);
}

export function handleResizeHover(this: any, e: Pick<MouseEvent, 'clientX' | 'clientY'>): void {
  hideProtectedCellHover(this);
  const point = hoverHyperlink(this, e);
  if (!point || !this.tableResizeRenderer) {
    this.tableResizeRenderer?.clear();
    if (!this.hyperlinkHover) this.container.style.cursor = '';
    return;
  }
  const { page: pageIdx, px: pageX, py: pageY, hit, zoom } = point;

  // hitTest로 표 셀 위인지 확인
  let tableRef: { sec: number; ppi: number; ci: number; path?: any[] } | null = null;
  if (hit && hit.parentParaIndex !== undefined && hit.controlIndex !== undefined && !hit.isTextBox) {
    // [#7189] 셀 경로를 함께 싣는다. `sec/ppi/ci` 는 경로의 첫 마디(= 최외곽 표)라,
    // 중첩 표 위에서도 바깥 표만 가리켜 안쪽 괘선이 캐시에 아예 들어오지 않았다.
    tableRef = {
      sec: hit.sectionIndex,
      ppi: hit.parentParaIndex,
      ci: hit.controlIndex,
      path: Array.isArray(hit.cellPath) ? hit.cellPath : undefined,
    };
  }

  if (!tableRef) {
    // 경계선 바로 위에서는 hitTest가 셀 내부를 못 잡을 수 있다.
    // 직전 표 bbox 캐시로 한 번 더 경계선을 확인해 세로 경계 hover가 끊기지 않게 한다.
    if (this.cachedCellBboxes && this.cachedCellBboxes.length > 0) {
      const pageBboxes = this.cachedCellBboxes.filter((b: any) => b.pageIndex === pageIdx);
      const edge = this.tableResizeRenderer.hitTestBorder(pageX, pageY, pageBboxes);
      if (edge) {
        this.container.style.cursor = edge.type === 'row' ? 'row-resize' : 'col-resize';
        this.tableResizeRenderer.showMarker(edge, pageBboxes, zoom);
        return;
      }
    }
    this.tableResizeRenderer.clear();
    this.cachedTableRef = null;
    this.cachedCellBboxes = null;
    hideProtectedCellHover(this);
    // 개체(도형/연결선) hover 감지: 커서 변경
    const picHit = this.findPictureAtClick(pageIdx, pageX, pageY);
    this.container.style.cursor = picHit ? 'pointer' : '';
    return;
  }

  // 셀 bbox 캐시 확보 (#4117)
  // 예전에는 셀 선택 모드 클릭이 채워 둔 캐시가 있을 때만 marker 를 갱신해,
  // 셀 선택 전에는 리사이즈가 시작되지 않았다. 이제 hover 가 표 진입당 1회
  // (그리고 document-changed 후 첫 hover 에 1회) 캐시를 채운다. 같은 표 위
  // 이동은 캐시만 읽으므로 task 2010 이 막은 "이동마다 표 전체 재계산"은
  // 여전히 일어나지 않는다.
  const bboxes = ensureTableCellBboxCache(this, tableRef, pageIdx);
  if (!bboxes || bboxes.length === 0) {
    this.tableResizeRenderer.clear();
    hideProtectedCellHover(this);
    if (this.container.style.cursor) {
      this.container.style.cursor = '';
    }
    return;
  }

  // 해당 페이지의 셀만 필터
  const pageBboxes = bboxes.filter((b: any) => b.pageIndex === pageIdx);
  if (pageBboxes.length === 0) {
    this.tableResizeRenderer.clear();
    hideProtectedCellHover(this);
    if (this.container.style.cursor) {
      this.container.style.cursor = '';
    }
    return;
  }

  // 경계선 감지
  const edge = this.tableResizeRenderer.hitTestBorder(pageX, pageY, pageBboxes);
  if (edge) {
    hideProtectedCellHover(this);
    this.container.style.cursor = edge.type === 'row' ? 'row-resize' : 'col-resize';
    this.tableResizeRenderer.showMarker(edge, pageBboxes, zoom);
  } else if (hit && isProtectedCellHit(this, hit)) {
    this.tableResizeRenderer.clear();
    showProtectedCellHover(this, e);
  } else {
    this.tableResizeRenderer.clear();
    hideProtectedCellHover(this);
    if (this.container.style.cursor) {
      this.container.style.cursor = '';
    }
  }
}

export function onMouseUp(this: any, e: MouseEvent): void {
  try { finishMouseUp.call(this, e); }
  finally { followHyperlinkClick(this, e); }
}

function finishMouseUp(this: any, _e: MouseEvent): void {
  if (this.inlineDrag) {
    finishInlineDrag.call(this, _e);
    return;
  }
  const midpoint = this.connectorMidpointDrag;
  if (midpoint) {
    if (this.dragRafId) {
      cancelAnimationFrame(this.dragRafId);
      this.dragRafId = 0;
    }
    try {
      updateConnectorMidpointDrag.call(this, _e);
    } finally {
      this.connectorMidpointDrag = null;
      this.container.style.cursor = '';
      if (midpoint.applied) {
        this.executeOperation({
          kind: 'record', command: new MoveConnectorMidpointCommand(midpoint.ref,
            midpoint.axis === 'x' ? midpoint.applied : 0, midpoint.axis === 'y' ? midpoint.applied : 0),
        });
      }
    }
    return;
  }
  // 그림 배치 모드 마우스업 → 삽입 실행
  if (this.imagePlacementMode && this.imagePlacementDrag && this.imagePlacementData) {
    this.finishImagePlacement(_e);
    return;
  }

  // 글상자 배치 모드 마우스업 → 삽입 실행
  if (this.textboxPlacementMode && this.textboxPlacementDrag) {
    this.finishTextboxPlacement(_e);
    return;
  }

  // [#10403] 표 손잡이 크기 끌기 놓기
  if (this.tableHandleDragState) {
    finishTableHandleDrag.call(this, _e);
    return;
  }

  // 표 이동 드래그 종료
  if (this.isMoveDragging) {
    // 마지막 움직임이 아직 그려지지 않았어도 실제로 놓은 쪽을 쓴다.
    if (this.moveDragState?.reorderStandalone || this.moveDragState?.hasMoved) this.updateMoveDrag(_e);
    this.finishMoveDrag();
    return;
  }

  // 그림 이동 드래그 종료
  if (this.isPictureMoveDragging) {
    this.finishPictureMoveDrag(_e);
    return;
  }

  // 그림 회전 드래그 종료
  if (this.isPictureRotateDragging) {
    this.finishPictureRotateDrag(_e);
    return;
  }

  // 직선 끝점 드래그 종료
  if (this.isLineEndpointDragging) {
    this.finishLineEndpointDrag();
    return;
  }

  // 그림 리사이즈 드래그 종료
  if (this.isPictureResizeDragging) {
    this.finishPictureResizeDrag(_e);
    return;
  }

  // 리사이즈 드래그 종료
  if (this.isResizeDragging) {
    this.finishResizeDrag(_e);
    return;
  }

  // 셀 블록 선택 드래그 종료
  if (this.cellSelectionDragState) {
    finishCellSelectionDrag.call(this, _e);
    return;
  }

  if (!this.isDragging) return;
  this.stopTextSelectionDrag();
  if (this.dragRafId) {
    cancelAnimationFrame(this.dragRafId);
    this.dragRafId = 0;
  }

  // anchor와 focus가 같으면 선택 해제 (단순 클릭)
  const sel = this.cursor.getSelectionOrdered();
  if (sel) {
    const { start, end } = sel;
    const samePos =
      start.sectionIndex === end.sectionIndex &&
      start.paragraphIndex === end.paragraphIndex &&
      start.charOffset === end.charOffset &&
      start.cellParaIndex === end.cellParaIndex;
    if (samePos) {
      this.cursor.clearSelection();
    }
  }
  const hfSel = this.cursor.getHeaderFooterSelectionOrdered();
  if (hfSel) {
    const samePos = hfSel.start.paraIdx === hfSel.end.paraIdx
      && hfSel.start.charOffset === hfSel.end.charOffset;
    if (samePos) this.cursor.clearSelection();
  }

  // 연속 형광펜 모드: 드래그로 잡은 블록에 바로 칠한다
  this.applyHighlightPenToSelection();

  // [Task #779] mouseup 영역 의 updateCaret 은 scrollCaretIntoView skip.
  // 본질: cursor 변경 trigger 영역 (mousedown / drag selection move 등) 에서 이미 cursor 위치
  // 갱신 + scroll 호출 영역 동반. mouseup 영역 의 updateCaret 은 selection 종료 영역 의
  // visual cleanup 만 담당 — caret 위치 자체는 변경 부재 영역. scrollCaretIntoView 가 호출 시
  // 사용자 의도적 scrollbar drag (drag-during-scroll 패턴) 영역 의 caret 원본 위치 자동 복귀
  // 결함 발동.
  this.updateCaret(true);

}


/**
 * 회전각을 반영하여 적절한 리사이즈 커서 이름을 반환한다.
 * @param dir 기본 방향 ('nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w')
 * @param angleDeg 회전각 (도)
 */
function bringShapeToFront(this: any, picHit: any): void {
  if (picHit.type === 'shape' || picHit.type === 'line' || picHit.type === 'group' || picHit.type === 'ole') {
    try {
      // [Task #2759 → #5769 후속] 선택 시 z순서 변경도 문서 뮤테이션 — 메뉴 정렬과 같은
      // SetZOrderCommand 역연산 경로로 기록해 undo 가능·스냅샷 슬롯 무소비를 만든다.
      // UI 후처리(선택 진입·재렌더)는 호출부가 기존대로 수행한다. [Task #3351] 캐럿은
      // 클릭된 개체가 놓인 자리를 기록한다 — 이 지점은 선택 진입 전이라 ref 로 위치를 구한다.
      const pos = this.cursor.positionOutsideObject(picHit)
        ?? this.getCursorPosition();
      this.executeOperation({
        kind: 'command',
        command: new SetZOrderCommand(picHit.sec, picHit.ppi, picHit.ci, 'front', pos),
        meta: { refresh: 'full' },
      });
      this.eventBus.emit('document-changed');
    } catch { /* ignore */ }
  }
}

/**
 * [Task #2759] 직선 끝점 드래그 종료 — 드래그 중 이미 문서에 반영된 끝점 이동을 Undo
 * 히스토리에 기록한다. 다른 드래그 종료(finishPictureMoveDrag/finishPictureResizeDrag)와
 * 동형으로 kind:'record' 를 쓴다(after 는 종료 시점 문서에서 읽어 실제 반영값과 정합).
 */
export function finishLineEndpointDrag(this: any): void {
  const st = this.lineEndpointState;
  if (st && st.orig) {
    try {
      const PX2HWP = 75;
      const bbox = this.findPictureBbox(st.ref);
      if (bbox) {
        const after = {
          sx: Math.round((bbox.x1 ?? 0) * PX2HWP),
          sy: Math.round((bbox.y1 ?? 0) * PX2HWP),
          ex: Math.round((bbox.x2 ?? 0) * PX2HWP),
          ey: Math.round((bbox.y2 ?? 0) * PX2HWP),
        };
        const record = computeLineEndpointRecord(st.orig, after);
        if (record) {
          this.executeOperation({
            kind: 'record',
            command: new MoveLineEndpointCommand(
              st.ref.sec, st.ref.ppi, st.ref.ci, record.before, record.after,
            ),
          });
        }
      }
    } catch (err) {
      console.warn('[InputHandler] 직선 끝점 이동 기록 실패:', err);
    }
  }
  this.isLineEndpointDragging = false;
  this.lineEndpointState = null;
  this.container.style.cursor = '';
  if (this.dragRafId) { cancelAnimationFrame(this.dragRafId); this.dragRafId = 0; }
}

function getRotatedCursor(dir: string, angleDeg: number): string {
  const dirs = ['n', 'ne', 'e', 'se', 's', 'sw', 'w', 'nw'];
  const idx = dirs.indexOf(dir);
  if (idx === -1) return '';

  // 45도 단위로 인덱스 시프트 (회전각 정규화)
  const normalizedAngle = ((angleDeg % 360) + 360) % 360;
  const shift = Math.round(normalizedAngle / 45);
  const rotatedDir = dirs[(idx + shift) % 8];

  const cursorMap: Record<string, string> = {
    n: 'ns-resize', s: 'ns-resize',
    e: 'ew-resize', w: 'ew-resize',
    nw: 'nwse-resize', se: 'nwse-resize',
    ne: 'nesw-resize', sw: 'nesw-resize',
  };
  return cursorMap[rotatedDir] ?? '';
}
