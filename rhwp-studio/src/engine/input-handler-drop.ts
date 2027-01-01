/**
 * 외부 파일 드롭 그림 삽입 — input-handler에서 순수 이동(#11291 S2). 로직 무변경.
 */
import { log } from '../core/log.ts';
import { t } from '@/i18n/index';
import type { WasmBridge } from '@/core/wasm-bridge';
import type { InputHandler } from './input-handler.ts';
import type { PageInfo, DocumentPosition } from '@/core/types';

const PX_TO_HWPUNIT = 75;

export function availableDropWidthPx(pageInfo: PageInfo, pageX: number): number {
  const bodyWidth = Math.max(1, pageInfo.bodyRight - pageInfo.bodyLeft);
  const columns = pageInfo.columns?.filter((column) => column.width > 0) ?? [];
  if (columns.length === 0) return bodyWidth;

  const containing = columns.find((column) => pageX >= column.x && pageX <= column.x + column.width);
  if (containing) return Math.min(containing.width, bodyWidth);

  const nearest = columns.reduce((best, column) => {
    const bestCenter = best.x + best.width / 2;
    const columnCenter = column.x + column.width / 2;
    return Math.abs(columnCenter - pageX) < Math.abs(bestCenter - pageX) ? column : best;
  }, columns[0]);
  return Math.min(nearest.width, bodyWidth);
}

export function fitDroppedImageSizeRaw(
  naturalWidth: number,
  naturalHeight: number,
  pageInfo: PageInfo | null,
  pageX: number,
): { width: number; height: number } {
  const originalWidth = Math.round(naturalWidth * PX_TO_HWPUNIT);
  const originalHeight = Math.round(naturalHeight * PX_TO_HWPUNIT);
  if (!pageInfo || originalWidth <= 0 || originalHeight <= 0) {
    return { width: originalWidth, height: originalHeight };
  }

  const maxWidth = Math.floor(availableDropWidthPx(pageInfo, pageX) * PX_TO_HWPUNIT);
  const maxHeight = Math.floor(
    Math.max(1, pageInfo.height - pageInfo.marginTop - pageInfo.marginBottom) * PX_TO_HWPUNIT,
  );
  const scale = Math.min(1, maxWidth / originalWidth, maxHeight / originalHeight);
  if (!Number.isFinite(scale) || scale <= 0) {
    return { width: originalWidth, height: originalHeight };
  }
  return {
    width: Math.max(1, Math.round(originalWidth * scale)),
    height: Math.max(1, Math.round(originalHeight * scale)),
  };
}

/** 외부 파일 드롭 그림 삽입: 한컴처럼 원본 크기, 글자처럼 취급으로 바로 넣는다. */
export function insertDroppedImageAtClientPoint(this: InputHandler,
  data: Uint8Array,
  ext: string,
  naturalWidth: number,
  naturalHeight: number,
  fileName: string,
  clientX: number,
  clientY: number,
): { ok: boolean; error?: string } {
  const pagePoint = this.pagePointFromClientPoint(clientX, clientY);
  if (!pagePoint) {
    return { ok: false, error: t('ui.image.noParagraph') };
  }
  if (naturalWidth <= 0 || naturalHeight <= 0) {
    return { ok: false, error: t('ui.image.noSize') };
  }

  let hit: DocumentPosition | null = null;
  try {
    hit = this.wasm.hitTest(pagePoint.pageIdx, pagePoint.pageX, pagePoint.pageY);
  } catch {
    hit = null;
  }
  if (!hit) {
    return { ok: false, error: t('ui.image.noParagraph') };
  }

  const sec = hit.sectionIndex;
  const isTextBoxHit = hit.isTextBox === true;
  const hasPath = (hit.cellPath?.length ?? 0) > 0 && hit.parentParaIndex !== undefined;
  const inCell = hasPath && !isTextBoxHit;
  const inTextBox = hasPath && isTextBoxHit;
  const paraIdx = (inCell || inTextBox) && hit.parentParaIndex !== undefined
    ? hit.parentParaIndex
    : hit.paragraphIndex;
  const cellPath = (inCell || inTextBox) ? hit.cellPath ?? [] : [];
  const cellPathJson = cellPath.length > 0 ? JSON.stringify(cellPath) : '';
  const pageInfo = this.getPageInfoForDrop(pagePoint.pageIdx);
  const { width, height } = fitDroppedImageSizeRaw(naturalWidth, naturalHeight, pageInfo, pagePoint.pageX);
  const desc =
    `그림입니다.\r\n원본 그림의 이름: ${fileName}\r\n원본 그림의 크기: 가로 ${naturalWidth}pixel, 세로 ${naturalHeight}pixel`;

  try {
    // 삽입 + 인라인 전환을 하나의 스냅샷으로 기록 (Undo 지원, pasteImage 경로와 동일 패턴)
    let insertError: string | null = null;
    this.executeOperation({ kind: 'snapshot', operationType: 'insertPicture', operation: (wasm: WasmBridge) => {
      const result = wasm.insertPicture(
        sec,
        paraIdx,
        hit.charOffset,
        cellPathJson,
        data,
        width,
        height,
        naturalWidth,
        naturalHeight,
        ext,
        desc,
        undefined,
        undefined,
      );
      if (!result.ok) {
        insertError = (result as any).error || '삽입 위치 또는 이미지 정보를 확인할 수 없습니다.';
        return hit;
      }

      const logicalOffset = typeof result.logicalOffset === 'number'
        ? result.logicalOffset
        : hit.charOffset + 1;
      const cursorAfter: DocumentPosition = inTextBox
        ? { ...hit, charOffset: logicalOffset }
        : {
            sectionIndex: sec,
            paragraphIndex: result.paraIdx ?? paraIdx,
            charOffset: logicalOffset,
          };

      if (inTextBox && cellPath.length > 0) {
        wasm.setCellPicturePropertiesByPath(
          sec,
          paraIdx,
          cellPath,
          result.controlIdx,
          { treatAsChar: true },
        );
      } else {
        wasm.setPictureProperties(
          sec,
          result.paraIdx ?? paraIdx,
          result.controlIdx,
          { treatAsChar: true },
        );
      }
      this.cursor.clearSelection();
      return cursorAfter;
    }});
    if (insertError) {
      return { ok: false, error: insertError };
    }
    this.active = true;
    this.focusTextarea();
    return { ok: true };
  } catch (err) {
    log.warn('[InputHandler] 드롭 그림 삽입 실패:', err);
    return { ok: false, error: err instanceof Error ? err.message : String(err) };
  }
}

export function getPageInfoForDrop(this: InputHandler, pageIdx: number): PageInfo | null {
  try {
    return this.wasm.getPageInfo(pageIdx);
  } catch {
    return null;
  }
}
