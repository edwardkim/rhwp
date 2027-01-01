/**
 * 복사·붙여넣기·잘라내기·삭제(셀 블록 포함) — input-handler에서 순수 이동
 * (#11291 R2). 본문 바이트 불변·로직 무변경. 클래스에는 위임 래퍼만 남는다.
 */
import { log } from '../core/log.ts';
import type { InputHandler } from './input-handler.ts';
import { t } from '@/i18n/index';
import { showToast } from '@/ui/toast';
import { WasmBridge } from '@/core/wasm-bridge';
import type { DocumentPosition } from '@/core/types';
import * as _keyboard from './input-handler-keyboard';
import { tableObjectClipboardTarget } from './table-object-clipboard-target';
import { askCellBlockDelete } from '@/ui/cell-block-delete-dialog';
import { clampedCellAfterDelete } from '@/engine/table-cell-clamp';
import { positionInParentCell, readTableCellInfosByPath } from './cell-block-format';

/** 복사 (커맨드 시스템용 — 컨텍스트 메뉴/도구 상자에서 호출) */
export function performCopy(this: InputHandler): void {
  if (this.cursor.isInPictureObjectSelection() || this.cursor.isInTableObjectSelection()) {
    void this.copySelectedObject().catch((err) => {
      log.warn('[InputHandler] 개체 복사 실패:', err);
    });
    return;
  }
  // 텍스트 선택 → textarea 포커스 후 execCommand
  this.focusTextarea();
  document.execCommand('copy');
}

export async function copySelectedObject(this: InputHandler, isCurrent: () => boolean = () => true): Promise<boolean> {
  // 개체 선택 모드 → 직접 클립보드 기록 (textarea 포커스 불필요)
  if (this.cursor.isInPictureObjectSelection()) {
    const ref = this.cursor.getSelectedPictureRef();
    if (ref) {
      try {
        const cellPathJson = _keyboard.pictureCellPathJson(ref);
        const result = this.wasm.copyControl(ref.sec, ref.ppi, ref.ci, cellPathJson);
        if (JSON.parse(result).ok !== true) return false;
        const text = this.wasm.getClipboardText() || '[그림]';
        let html = '';
        try { html = this.wasm.exportControlHtml(ref.sec, ref.ppi, ref.ci, cellPathJson) || ''; } catch { /* 무시 */ }
        const markedHtml = _keyboard.prepareRhwpInternalClipboardHtml(this, html, text);
        if (!isCurrent()) return false;
        if (ref.type === 'image') {
          await _keyboard.writeImageToClipboard(this.wasm, ref.sec, ref.ppi, ref.ci, text, markedHtml, cellPathJson, isCurrent)
            .catch(() => { if (isCurrent()) return navigator.clipboard.writeText(text); });
        } else {
          await _keyboard.writeTextHtmlToClipboard(text, markedHtml)
            .catch(() => { if (isCurrent()) return navigator.clipboard.writeText(text); });
        }
        return isCurrent();
      } catch (err) {
        log.warn('[InputHandler] 개체 복사 실패:', err);
      }
    }
    return false;
  }
  if (this.cursor.isInTableObjectSelection()) {
    const ref = this.cursor.getSelectedTableRef();
    if (ref) {
      try {
        const target = tableObjectClipboardTarget(ref);
        const result = this.wasm.copyControl(
          ref.sec, ref.ppi, target.controlIndex, target.ownerCellPathJson,
        );
        if (JSON.parse(result).ok !== true) return false;
        const text = this.wasm.getClipboardText() || '[표]';
        let html = '';
        try {
          html = this.wasm.exportControlHtml(
            ref.sec, ref.ppi, target.controlIndex, target.ownerCellPathJson,
          ) || '';
        } catch { /* 무시 */ }
        const markedHtml = _keyboard.prepareRhwpInternalClipboardHtml(this, html, text);
        if (!isCurrent()) return false;
        await _keyboard.writeTextHtmlToClipboard(text, markedHtml)
          .catch(() => { if (isCurrent()) return navigator.clipboard.writeText(text); });
        return isCurrent();
      } catch (err) {
        log.warn('[InputHandler] 표 복사 실패:', err);
      }
    }
    return false;
  }
  return false;
}

/** 붙이기 (커맨드 시스템용 — 컨텍스트 메뉴/도구 상자에서 호출) */
export function performPaste(this: InputHandler): boolean {
  if (this.editMode === 'form') return false;
  this.focusTextarea();
  if (document.execCommand('paste')) return true;
  // 웹 페이지에서는 브라우저가 execCommand('paste')를 막아 늘 false다.
  // 클립보드 읽기 API로 받은 내용을 Ctrl+V와 같은 paste 처리로 넘긴다.
  void this.pasteFromClipboardApi();
  return true;
}

/**
 * 클립보드 읽기 API로 글·HTML·그림을 받아 textarea에 paste 이벤트로 넘긴다.
 * 읽기 권한이 없으면 편집기 안에서 복사한 내용을 붙이고, 그것도 없으면 Ctrl+V를 안내한다.
 */
export async function pasteFromClipboardApi(this: InputHandler): Promise<void> {
  const generation = this.wasm.documentGeneration;
  const data = new DataTransfer();
  let readable = false;
  try {
    const items = await navigator.clipboard.read();
    readable = true;
    for (const item of items) {
      for (const type of item.types) {
        if (type === 'text/plain' || type === 'text/html') {
          data.setData(type, await (await item.getType(type)).text());
        } else if (type.startsWith('image/')) {
          data.items.add(new File([await item.getType(type)], 'clipboard', { type }));
        }
      }
    }
  } catch (error) {
    log.warn('[InputHandler] 클립보드 읽기 실패:', error);
  }
  // 클립보드 권한 응답을 기다리는 사이 문서가 바뀔 수 있다.
  if (!this.active || this.isFormMode() || this.wasm.documentGeneration !== generation) return;
  this.focusTextarea();
  if (data.items.length > 0) {
    this.textarea.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
  } else if (!readable && this.wasm.hasInternalClipboard()) {
    // 읽기는 됐는데 붙일 내용이 없으면(파일 복사 등) 예전에 복사한 내용을 대신 붙이지 않는다.
    this.textarea.dispatchEvent(new ClipboardEvent('paste', { bubbles: true, cancelable: true }));
  } else {
    showToast({ message: t('editor.pasteWithShortcut') });
  }
}

/** 잘라내기 (커맨드 시스템용 — 컨텍스트 메뉴/도구 상자에서 호출) */
export function performCut(this: InputHandler): void {
  if (this.editMode === 'form') return;
  if (this.cursor.isInPictureObjectSelection() || this.cursor.isInTableObjectSelection()) {
    void this.cutSelectedObject().catch((err) => {
      log.warn('[InputHandler] 개체 잘라내기 실패:', err);
    });
    return;
  }
  // 텍스트 선택 → textarea 포커스 후 execCommand
  this.focusTextarea();
  document.execCommand('cut');
}

export async function cutSelectedObject(this: InputHandler): Promise<void> {
  if (!this.active || this.editMode === 'form' || this.isComposing || this.cancelPendingObjectCut) return;
  const picture = this.cursor.isInPictureObjectSelection() ? this.cursor.getSelectedPictureRef() : null;
  const table = !picture && this.cursor.isInTableObjectSelection() ? this.cursor.getSelectedTableRef() : null;
  const ref = picture ?? table;
  if (!ref) return;
  // 중첩 표 잘라내기는 지원하지 않는다. keydown 경로도 같은 선택 상태를 유지한다.
  if (table?.cellPath && table.cellPath.length > 1) return;
  const handle = this.wasm.borrowDocumentHandle();
  if (!handle) return;
  const generation = this.wasm.documentGeneration;
  const undoTop = this.history.peekUndoTop();
  const section = ref.sec;
  const paragraph = ref.ppi;
  const type = picture?.type;
  const target = picture
    ? { controlIndex: picture.ci, ownerCellPathJson: _keyboard.pictureCellPathJson(picture) }
    : tableObjectClipboardTarget(table!);
  // 복사를 기다리는 동안 편집된 개체를 오래된 클립보드로 지우지 않는다.
  let invalidated = false;
  const stopMutation = this.eventBus.on('document-mutated', () => { invalidated = true; });
  const stopChange = this.eventBus.on('document-changed', () => { invalidated = true; });
  const cancel = () => {
    invalidated = true;
    stopMutation();
    stopChange();
  };
  this.cancelPendingObjectCut = cancel;
  const isCurrent = () => {
    if (invalidated || this.cancelPendingObjectCut !== cancel
      || !this.active || this.isFormMode() || this.isComposing
      || this.wasm.documentGeneration !== generation || this.wasm.borrowDocumentHandle() !== handle
      || this.history.peekUndoTop() !== undoTop) return false;
    if (picture
      ? !this.cursor.isInPictureObjectSelection() || this.cursor.getSelectedPictureRef() !== picture
      : !this.cursor.isInTableObjectSelection() || this.cursor.getSelectedTableRef() !== table) return false;
    const currentTarget = picture
      ? { controlIndex: picture.ci, ownerCellPathJson: _keyboard.pictureCellPathJson(picture) }
      : tableObjectClipboardTarget(table!);
    return ref.sec === section && ref.ppi === paragraph && picture?.type === type
      && currentTarget.controlIndex === target.controlIndex
      && currentTarget.ownerCellPathJson === target.ownerCellPathJson;
  };
  try {
    if (!await this.copySelectedObject(isCurrent) || !isCurrent()) return;
    if (picture) {
      this.cursor.moveOutOfSelectedPicture();
      this.pictureObjectRenderer?.clear();
      this.executeOperation({ kind: 'snapshot', operationType: 'cutObject', operation: () => {
        this.deleteObjectControl(picture);
        return this.cursor.getPosition();
      }});
      this.eventBus.emit('picture-object-selection-changed', false);
    } else {
      this.cursor.moveOutOfSelectedTable();
      this.executeOperation({ kind: 'snapshot', operationType: 'cutTable', operation: (wasm: WasmBridge) => {
        if (ref.cellPath && ref.cellPath.length > 1) {
          const innerCtrl = ref.cellPath[ref.cellPath.length - 1].controlIndex;
          wasm.deleteCellTableControlByPath(ref.sec, ref.ppi, ref.cellPath.slice(0, -1), innerCtrl);
        } else {
          wasm.deleteTableControl(ref.sec, ref.ppi, ref.ci);
        }
        return this.cursor.getPosition();
      }});
      this.eventBus.emit('table-object-selection-changed', false);
    }
  } finally {
    cancel();
    if (this.cancelPendingObjectCut === cancel) this.cancelPendingObjectCut = null;
  }
}

/** 선택 영역 삭제 (커맨드 시스템용 — 편집 > 지우기) */
export function performDelete(this: InputHandler): void {
  if (this.editMode === 'form') return;
  if (this.cursor.isInPictureObjectSelection()) {
    const ref = this.cursor.getSelectedPictureRef();
    if (ref) {
      this.cursor.moveOutOfSelectedPicture();
      this.pictureObjectRenderer?.clear();
      this.eventBus.emit('picture-object-selection-changed', false);
      this.executeOperation({ kind: 'snapshot', operationType: 'deleteObject', operation: (_wasm: WasmBridge) => {
        this.deleteObjectControl(ref);
        return this.cursor.getPosition();
      }});
    }
    return;
  }
  if (this.cursor.isInTableObjectSelection()) {
    const ref = this.cursor.getSelectedTableRef();
    if (!ref) return;
    if (ref.cellPath && ref.cellPath.length > 1) {
      const outerPath = ref.cellPath.slice(0, -1);
      const innerCtrl = ref.cellPath[ref.cellPath.length - 1].controlIndex;
      this.cursor.moveOutOfSelectedTable();
      this.eventBus.emit('table-object-selection-changed', false);
      this.executeOperation({ kind: 'snapshot', operationType: 'deleteTable', operation: (wasm: WasmBridge) => {
        wasm.deleteCellTableControlByPath(ref.sec, ref.ppi, outerPath, innerCtrl);
        return this.cursor.getPosition();
      }});
      this.updateCaret();
      return;
    }
    this.cursor.moveOutOfSelectedTable();
    this.eventBus.emit('table-object-selection-changed', false);
    this.executeOperation({ kind: 'snapshot', operationType: 'deleteTable', operation: (wasm: WasmBridge) => {
      wasm.deleteTableControl(ref.sec, ref.ppi, ref.ci);
      return this.cursor.getPosition();
    }});
    return;
  }
  if (this.cursor.isInCellSelectionMode()) {
    void this.deleteSelectedCellBlock().catch((err) => {
      log.warn('[InputHandler] 셀 블록 지우기 실패:', err);
    });
    return;
  }
  if (this.cursor.hasSelection()) {
    this.deleteSelection();
  }
}

/** Delete selected cells, asking before structurally removing complete rows or columns. */
export async function deleteSelectedCellBlock(this: InputHandler): Promise<void> {
  if (this.cursor.isProtectedCellSelectionMode()) return;
  const ctx = this.cursor.getCellTableContext();
  const range = this.cursor.getCellSelectionAnchorRange();
  if (!ctx || !range) return;

  const clearContents = () => {
    this.clearSelectedCellBlock();
    this.updateCellSelection();
  };

  const nestedPath = ctx.cellPath && ctx.cellPath.length > 1 ? ctx.cellPath : undefined;
  let structural: 'table' | 'rows' | 'cols' | null = null;
  if (this.cursor.getExcludedCells().size === 0) {
    const dims = nestedPath
      ? this.wasm.getTableDimensionsByPath(ctx.sec, ctx.ppi, JSON.stringify(nestedPath))
      : this.wasm.getTableDimensions(ctx.sec, ctx.ppi, ctx.ci);
    const fullRows = range.startCol === 0 && range.endCol === dims.colCount - 1;
    const fullCols = range.startRow === 0 && range.endRow === dims.rowCount - 1;
    if (fullRows || fullCols) {
      const cells = nestedPath
        ? readTableCellInfosByPath(this.wasm, ctx.sec, ctx.ppi, nestedPath)
        : this.wasm.getTableCellBboxes(ctx.sec, ctx.ppi, ctx.ci);
      const straddles = cells.some((b) => {
        if (fullRows) {
          const inside = b.row >= range.startRow && b.row + b.rowSpan - 1 <= range.endRow;
          const touches = b.row <= range.endRow && b.row + b.rowSpan - 1 >= range.startRow;
          return touches && !inside;
        }
        const inside = b.col >= range.startCol && b.col + b.colSpan - 1 <= range.endCol;
        const touches = b.col <= range.endCol && b.col + b.colSpan - 1 >= range.startCol;
        return touches && !inside;
      });
      if (!straddles) structural = fullRows && fullCols ? 'table' : fullRows ? 'rows' : 'cols';
    }
  }

  if (!structural) {
    clearContents();
    return;
  }

  const answer = await askCellBlockDelete();
  this.focusTextarea();
  if (answer === 'cancel') return;
  if (answer === 'keep') {
    clearContents();
    return;
  }

  const selection = this.cursor.captureCellSelection();
  const pos = this.cursor.getPosition();
  const fallbackPos: DocumentPosition = nestedPath
    ? positionInParentCell(ctx.sec, ctx.ppi, nestedPath, pos.isTextBox)
    : { sectionIndex: ctx.sec, paragraphIndex: ctx.ppi, charOffset: 0 };
  this.executeOperation({
    kind: 'snapshot',
    operationType: 'deleteCellBlock',
    operation: (wasm: WasmBridge) => {
      if (structural === 'table') {
        if (nestedPath) {
          const innerCtrl = nestedPath[nestedPath.length - 1].controlIndex;
          wasm.deleteCellTableControlByPath(ctx.sec, ctx.ppi, nestedPath.slice(0, -1), innerCtrl);
        } else {
          wasm.deleteTableControl(ctx.sec, ctx.ppi, ctx.ci);
        }
        return fallbackPos;
      }
      let result: { ok: boolean; rowCount: number; colCount: number } | null = null;
      if (structural === 'rows') {
        for (let r = range.endRow; r >= range.startRow; r -= 1) {
          result = nestedPath
            ? wasm.deleteTableRowByPath(ctx.sec, ctx.ppi, nestedPath, r)
            : wasm.deleteTableRow(ctx.sec, ctx.ppi, ctx.ci, r);
          if (!result?.ok) throw new Error('셀 블록 행 삭제 실패');
        }
      } else {
        for (let c = range.endCol; c >= range.startCol; c -= 1) {
          result = nestedPath
            ? wasm.deleteTableColumnByPath(ctx.sec, ctx.ppi, nestedPath, c)
            : wasm.deleteTableColumn(ctx.sec, ctx.ppi, ctx.ci, c);
          if (!result?.ok) throw new Error('셀 블록 열 삭제 실패');
        }
      }
      const corrected = result && clampedCellAfterDelete(
        wasm, ctx.sec, ctx.ppi, ctx.ci,
        range.startRow, range.startCol, result.rowCount, result.colCount,
        nestedPath ?? pos.cellPath,
      );
      if (!corrected) return fallbackPos;
      return { ...pos, charOffset: 0, ...corrected };
    },
    selectionBefore: selection ? { mode: 'cellBlock', state: selection } : null,
  });
  this.cursor.exitCellSelectionMode();
  this.cellSelectionRenderer?.clear();
  this.updateCaret();
}
