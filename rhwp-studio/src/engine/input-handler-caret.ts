/**
 * 캐럿 갱신·선택 하이라이트·커서 서식 상태 브로드캐스트 — input-handler에서
 * 순수 이동(#11291 R3). 본문 바이트 불변·로직 무변경.
 */
import type { InputHandler } from './input-handler.ts';
import { log } from '../core/log.ts';
import type { CursorRect } from '@/core/types';
import { isCompositionBoxRepresentable } from './line-start-affinity';
import { visibleSelectionRange } from './visible-selection-range';
import { cellAxisPath, cellParaIndexOf } from './command';
import { isSameSelectionCellContainer } from './input-handler-format';

/** 커서 위치 서식 상태를 Toolbar에 알린다 */
export function emitCursorFormatState(this: InputHandler): void {
  if (!this.active) return;
  try {
    const props = this.getCharPropertiesAtCursor();
    this.eventBus.emit('cursor-format-changed', props);
  } catch {
    // 문서 없거나 위치 초과 시 무시
  }
  // 문단 속성 (눈금자 마커용) + 스타일
  try {
    const pos = this.cursor.getPosition();
    const inFootnote = this.cursor.isInFootnote();
    const inCell = !inFootnote && pos.parentParaIndex !== undefined;
    // 문단 모양 대화상자와 같은 리더를 쓴다. 여기에 갈래를 따로 두면 문맥이 하나 빠져도
    // 컴파일이 통과하고, 실제로 머리말/꼬리말 갈래가 빠져 있었다 — 머리말 편집 중 툴바와
    // 눈금자가 본문 문단 값을 보여줬다(대화상자는 머리말 값을 정확히 읽는데).
    const paraProps = this.getParaProperties();
    this.eventBus.emit('cursor-para-changed', paraProps);

    // 스타일 드롭다운 갱신용
    try {
      const styleInfo = inCell && (pos.cellPath?.length ?? 0) > 1
        ? this.wasm.getCellStyleAtByPath(pos.sectionIndex, pos.parentParaIndex!, JSON.stringify(pos.cellPath))
        : inCell
        ? this.wasm.getCellStyleAt(
            pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!,
            pos.cellIndex!, pos.cellParaIndex!,
          )
        : this.wasm.getStyleAt(pos.sectionIndex, pos.paragraphIndex);
      this.eventBus.emit('cursor-style-changed', styleInfo);
    } catch { /* 스타일 조회 실패 시 무시 */ }

    // 셀 영역 정보 (눈금자 셀 너비 표시용)
    // getTableCellBboxes는 대형/중첩 표에서 수 초 동안 main thread를 막을 수 있다.
    // 일반 커서 이동/텍스트 입력 경로에서는 새 bbox 조회를 하지 않고, 표 hover/resize 경로에서
    // 이미 확보한 캐시가 있을 때만 재사용한다.
    if (inCell) {
      const cellKey = `${pos.sectionIndex}:${pos.parentParaIndex}:${pos.controlIndex}:${pos.cellIndex}`;
      if (cellKey !== this.lastCellKey) {
        this.lastCellKey = cellKey;
        const sec = pos.sectionIndex;
        const ppi = pos.parentParaIndex!;
        const ci = pos.controlIndex!;
        const cellIdx = pos.cellIndex!;
        const cached = this.cachedTableRef?.sec === sec
          && this.cachedTableRef.ppi === ppi
          && this.cachedTableRef.ci === ci
          ? this.cachedCellBboxes
          : null;
        const bbox = cached?.find(b => b.cellIdx === cellIdx);
        if (bbox) {
          this.eventBus.emit('cursor-cell-changed', {
            inCell: true, cellX: bbox.x, cellWidth: bbox.w,
          });
        } else {
          this.eventBus.emit('cursor-cell-changed', { inCell: false });
        }
      }
    } else if (this.lastCellKey !== null) {
      this.lastCellKey = null;
      this.eventBus.emit('cursor-cell-changed', { inCell: false });
    }
  } catch {
    // 무시
  }
}

/**
 * 캐럿 위치를 갱신한다.
 *
 * @param skipScroll true 시 `scrollCaretIntoView` 호출 skip — cursor 변경 trigger 가 동반되지 않은
 *                   onMouseUp (예: drag-during-scroll 영역, scrollbar release 영역) 의 자동 scroll back
 *                   결함 차단 영역. (Task #779)
 */
export function updateCaret(this: InputHandler, skipScroll: boolean = false): void {
  const rect = this.cursor.getRect();
  if (rect) {
    const zoom = this.viewportManager.getZoom();
    const caretRect = this.adjustExitedFieldEndCaretRect(rect);

    // IME 조합 중: 블랙박스 캐럿 표시
    if (this.isComposing && this.compositionAnchor && this.compositionLength > 0) {
      try {
        const anchor = this.compositionAnchor;
        let startRect: CursorRect;
        if (this.cursor.isInHeaderFooter()) {
          const isHeader = this.cursor.headerFooterMode === 'header';
          startRect = this.wasm.getCursorRectInHeaderFooter(
            this.cursor.hfSectionIdx, isHeader, this.cursor.hfApplyTo,
            this.cursor.hfParaIdx, anchor.charOffset, this.cursor.hfPreviewPage,
          )!;
        } else if (this.cursor.isInFootnote()) {
          startRect = this.wasm.getCursorRectInFootnote(
            this.cursor.fnPageNum, this.cursor.fnFootnoteIndex,
            this.cursor.fnInnerParaIdx, anchor.charOffset,
          )!;
        } else if ((anchor.cellPath?.length ?? 0) > 1 && anchor.parentParaIndex !== undefined) {
          startRect = this.wasm.getCursorRectByPath(
            anchor.sectionIndex, anchor.parentParaIndex,
            JSON.stringify(anchor.cellPath), anchor.charOffset,
          );
        } else if (anchor.parentParaIndex !== undefined) {
          startRect = this.cursor.getFocusedCompositionStart(anchor) ?? this.wasm.getCursorRectInCell(
            anchor.sectionIndex, anchor.parentParaIndex,
            anchor.controlIndex!, anchor.cellIndex!,
            anchor.cellParaIndex!, anchor.charOffset,
          );
        } else {
          startRect = this.wasm.getCursorRect(
            anchor.sectionIndex, anchor.paragraphIndex, anchor.charOffset,
          );
        }
        startRect = this.compositionOverlayStartRect(anchor, startRect);
        if (!isCompositionBoxRepresentable(startRect, rect)) {
          // [Issue #6738] 머리말/꼬리말·각주·2단계 이상 중첩 셀에는 줄 affinity 를 물을
          // API 가 없어, 조합 글자가 줄이나 쪽을 넘어가도 시작 좌표를 바로잡을 수 없다.
          // 틀린 자리에 박스를 그리는 대신 조회 실패와 같은 경로로 일반 캐럿을 보여준다.
          this.caret.hideComposition();
          this.caret.update(rect, zoom);
        } else {
          const charWidth = rect.x - startRect.x;
          this.caret.showComposition(startRect, charWidth, zoom);
        }
      } catch {
        // getCursorRect 실패 시 일반 캐럿
        this.caret.hideComposition();
        this.caret.update(rect, zoom);
      }
    } else {
      this.caret.hideComposition();
      this.caret.update(caretRect, zoom);
    }
    if (!skipScroll) {
      this.scrollCaretIntoView(caretRect);
    }
  }
  this.updateSelection();
  this.emitCursorFormatState();
  // [Task #394] 셀 진입 자동 ON 로직 비활성화 — 한컴 출력 정합성을 위해 OFF 기본값 유지.
  // 되돌리려면 아래 호출 + line ~1520 의 동일 호출 + 메서드 본체 / 상태 변수 / 이벤트 핸들러
  // 의 주석을 동시에 풀면 이전 동작 복원.
  // this.checkTransparentBordersTransition();
  this.updateFieldMarkers();
  // 눈금자 다단 영역 표시용 커서 좌표 전달
  const cursorRect = this.cursor.getRect();
  if (cursorRect) {
    const adjustedCursorRect = this.adjustExitedFieldEndCaretRect(cursorRect);
    this.eventBus.emit('cursor-rect-updated', {
      pageIndex: adjustedCursorRect.pageIndex,
      x: adjustedCursorRect.x,
      y: adjustedCursorRect.y,
    });
  }
}

/** 선택 영역 하이라이트를 갱신한다 */
export function updateSelection(this: InputHandler): void {
  const hfSel = this.cursor.getHeaderFooterSelectionOrdered();
  if (hfSel) {
    const { start, end } = hfSel;
    const zoom = this.viewportManager.getZoom();
    const pages = this.getVisiblePages();
    try {
      const rects = pages.flatMap((pageNum) => this.wasm.getSelectionRectsInHeaderFooter(
        start.sectionIdx,
        start.isHeader,
        start.applyTo,
        pageNum,
        start.paraIdx,
        start.charOffset,
        end.paraIdx,
        end.charOffset,
      ));
      this.selectionRenderer.render(rects, zoom);
    } catch (e) {
      log.warn('[InputHandler] getSelectionRectsInHeaderFooter 실패:', e);
      this.selectionRenderer.clear();
    }
    return;
  }

  const fnSel = this.cursor.getFootnoteSelectionOrdered();
  if (fnSel) {
    const { start, end, pageNum, footnoteIndex } = fnSel;
    const zoom = this.viewportManager.getZoom();
    try {
      const rects = this.wasm.getSelectionRectsInFootnote(
        pageNum,
        footnoteIndex,
        start.fnParaIdx,
        start.charOffset,
        end.fnParaIdx,
        end.charOffset,
      );
      this.selectionRenderer.render(rects, zoom);
    } catch (e) {
      log.warn('[InputHandler] getSelectionRectsInFootnote 실패:', e);
      this.selectionRenderer.clear();
    }
    return;
  }

  const sel = this.cursor.getSelectionOrdered();
  if (!sel) {
    this.selectionRenderer.clear();
    return;
  }

  const { start, end } = sel;
  const zoom = this.viewportManager.getZoom();

  try {
    let rects;
    const startInCell = start.parentParaIndex !== undefined;
    const endInCell = end.parentParaIndex !== undefined;

    if (startInCell && endInCell && isSameSelectionCellContainer(start, end)) {
      // 같은 셀 내부 선택
      const pageHints = start.cursorRect && end.cursorRect
        ? {
          startPageHint: start.cursorRect.pageIndex,
          endPageHint: end.cursorRect.pageIndex,
        }
        : undefined;
      const cellPath = cellAxisPath(start);
      if (cellPath.length > 1) {
        rects = this.wasm.getSelectionRectsInCellByPath(
          start.sectionIndex,
          start.parentParaIndex!,
          JSON.stringify(cellPath),
          cellParaIndexOf(start),
          start.charOffset,
          cellParaIndexOf(end),
          end.charOffset,
          pageHints,
        );
      } else {
        rects = this.wasm.getSelectionRectsInCell(
          start.sectionIndex, start.parentParaIndex!, start.controlIndex!, start.cellIndex!,
          start.cellParaIndex!, start.charOffset,
          end.cellParaIndex!, end.charOffset,
          pageHints,
        );
      }
    } else if (!startInCell && !endInCell) {
      // 본문 선택 — 긴 선택은 보이는 쪽 주변만 계산한다. 나머지는 스크롤할 때 다시 계산한다.
      const visible = visibleSelectionRange(start, end, this.getVisiblePages(), this.wasm.pageCount, page => {
        const at = this.wasm.getPositionOfPage(page);
        return at.ok && at.sec !== undefined && at.para !== undefined
          ? { sectionIndex: at.sec, paragraphIndex: at.para } : null;
      }, paragraph => this.firstPageOfParagraph(start.sectionIndex, paragraph));
      if (!visible.range) {
        this.selectionRenderer.render([], zoom, visible.pages);
        return;
      }
      const { start: from, end: to } = visible.range;
      rects = this.wasm.getSelectionRects(
        from.sectionIndex,
        from.paragraphIndex, from.charOffset,
        to.paragraphIndex, to.charOffset,
      );
      // getSelectionRects 는 텍스트 run만 뒤집어 선택 범위 안의 표가 통째로 빠진다.
      // 한컴은 범위에 든 표를 뒤집으므로 표 bbox의 페이지별 합집합을 얹는다.
      rects = rects.concat(this.bodyTableRectsInRange(from, to, visible.pages));
      this.selectionRenderer.render(rects, zoom, visible.pages);
      return;
    } else {
      // 셀↔본문 또는 셀↔다른 셀 혼합 선택: 렌더링 생략
      this.selectionRenderer.clear();
      return;
    }
    this.selectionRenderer.render(rects, zoom);
  } catch (e) {
    log.warn('[InputHandler] getSelectionRects 실패:', e);
    this.selectionRenderer.clear();
  }
}
