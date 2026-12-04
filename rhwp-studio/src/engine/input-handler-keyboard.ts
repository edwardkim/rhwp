import { isBodyControl } from './picture-hit-policy';
/** input-handler keyboard methods — extracted from InputHandler class */
/* eslint-disable @typescript-eslint/no-explicit-any */

import { InsertTextCommand, InsertLineBreakCommand, InsertTabCommand, SplitParagraphCommand, SplitParagraphInCellCommand, InsertTextInHeaderFooterCommand, SplitParagraphInHeaderFooterCommand, SplitParagraphInFootnoteCommand, DeleteTextInFootnoteCommand, MergeParagraphInFootnoteCommand, cellParaIndexOf } from './command';
import { matchShortcut, defaultShortcuts } from '@/command/shortcut-map';
import {
  resolveCellBlockCtrlShiftS,
  resolveCellBlockLetterShortcut,
} from '@/command/contextual-shortcut';
import * as _connector from './input-handler-connector';
import {
  detectPlatformKind,
  getCellSelectionArrowAction,
  getNavigationAction,
  shouldSuppressUnmappedNavigation,
  type NavigationAction,
  type NavigationKeyInput,
} from './navigation-keymap';
import type { DocumentPosition, CursorRect, CellBbox, CellPathLike } from '@/core/types';
import type { WasmBridge } from '@/core/wasm-bridge';
import { tableObjectClipboardTarget } from './table-object-clipboard-target';
import { inlineOfficeClipboardImages, liftImagesToBlockLevel, needsRtfImageInlining } from './office-clipboard-images';
import { sanitizeOfficeHtmlForCore } from './office-html-sanitize';
import { scrollByPageStep, type PageScrollDirection } from '@/view/page-scroll';
import { emitHeaderFooterModeChanged } from './header-footer-mode';
import { jumpCellBlock, moveCellBlockEdge, resizeCurrentCellByKeyboard } from './input-handler-cell-block';
import type { ResizeArrowKey } from './table-resize-updates';

const ARROW_KEYS = new Set(['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight']);

const RHWP_CLIPBOARD_MARKER_RE = /<!--\s*rhwp-studio-clipboard:([A-Za-z0-9._:-]+)\s*-->/;
const PAGINATION_BOUNDARY_KEYS = new Set([
  'ArrowLeft',
  'ArrowRight',
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
  'PageUp',
  'PageDown',
  'Enter',
  'Tab',
  'Escape',
]);

/**
 * 머리말/꼬리말·각주처럼 별도 편집 모델을 쓰는 모드에서도 안전하게 실행할 수 있는
 * 전역 편집 명령이다. 이 모드의 문자 입력은 아래 전용 분기가 소유하지만, 되돌리기와
 * 찾아가기는 문서 전체 명령이므로 조기 반환 전에 dispatcher로 전달해야 한다.
 */
/**
 * [Task #6741] 셀 블록 선택을 **유지한 채** 통과시키는 명령.
 *
 * 한컴은 셀 블록에서 되돌리기를 해도 블록을 놓지 않는다(실측: undo 뒤 지우기 전 블록이
 * 되살아난다). 종전 rhwp 는 방향키·Escape 외의 키를 전부 "그 외 키"로 흘려 블록을 먼저
 * 해제했으므로, undo 가 실행될 때는 되살릴 선택이 이미 없었다.
 *
 * 서브모드(머리말/꼬리말·각주)의 우회로보다 좁게 잡는다 — goto·select-all 은 셀 블록을
 * 들고 있을 이유가 없는 조작이라 종전대로 블록을 해제하고 넘긴다.
 */
const CELL_BLOCK_GLOBAL_COMMANDS = new Set([
  'edit:undo',
  'edit:redo',
  'edit:delete',
]);

function dispatchCellBlockGlobalShortcut(this: any, e: KeyboardEvent): boolean {
  if (!this.dispatcher) return false;
  const commandId = matchShortcut(e, defaultShortcuts);
  if (!commandId || !CELL_BLOCK_GLOBAL_COMMANDS.has(commandId)) return false;
  e.preventDefault();
  if (commandId === 'edit:delete' && e.ctrlKey && !e.metaKey) {
    if (!this.cursor.isProtectedCellSelectionMode()) {
      this.clearSelectedCellBlock();
      this.updateCellSelection();
    }
    return true;
  }
  this.dispatcher.dispatch(commandId);
  return true;
}

const SUBMODE_GLOBAL_COMMANDS = new Set([
  'edit:undo',
  'edit:redo',
  'edit:goto',
  'edit:select-all',
]);

/**
 * [#4031] 이 keydown이 아래 switch의 `case 'Enter'`에서 `SplitParagraphInCellCommand`로
 * 확정 실행되는 좁은 조건인지 판정한다. 목록은 flush 지점과 `case 'Enter'` 사이의 모든
 * 조기 분기(모드 가드·단축키 라우팅·선택 삭제)를 보수적으로 배제한다 — 하나라도
 * 확신할 수 없으면 false를 돌려 기존 before-navigation full flush로 fail-closed한다.
 */
function isCommittedCellEnterSplit(this: any, e: KeyboardEvent): boolean {
  return e.key === 'Enter'
    && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey
    && !this.isComposing
    && !this.isFormMode?.()
    && !this.cursor.isInHeaderFooter()
    && !this.cursor.isInFootnote()
    && !this.cursor.isInPictureObjectSelection()
    && !this.cursor.isInTableObjectSelection()
    && !this.cursor.isInBlockSelectionMode()
    && !this.cursor.isInCellSelectionMode()
    && !this.cursor.hasSelection()
    && this.cursor.isInCell();
}

function dispatchSubmodeGlobalShortcut(this: any, e: KeyboardEvent): boolean {
  if (!this.dispatcher) return false;
  const commandId = matchShortcut(e, defaultShortcuts);
  if (!commandId || !SUBMODE_GLOBAL_COMMANDS.has(commandId)) return false;

  e.preventDefault();
  this.dispatcher.dispatch(commandId);
  return true;
}

function dispatchCellBlockCtrlShiftS(this: any, e: KeyboardEvent): boolean {
  if (!this.dispatcher) return false;
  const resolution = resolveCellBlockCtrlShiftS(e, {
    inCellSelectionMode: this.cursor.isInCellSelectionMode(),
    blockSumEnabled: this.dispatcher.isEnabled('table:block-sum'),
    saveAsEnabled: this.dispatcher.isEnabled('file:save-as'),
  });
  if (!resolution) return false;

  e.preventDefault();
  if (resolution.kind === 'dispatch') {
    this.dispatcher.dispatch(resolution.commandId);
  }
  return true;
}

function dispatchCellBlockLetterShortcut(this: any, e: KeyboardEvent): boolean {
  if (!this.dispatcher) return false;
  const resolution = resolveCellBlockLetterShortcut(e, {
    inCellSelectionMode: this.cursor.isInCellSelectionMode(),
  });
  if (!resolution) return false;

  // macOS 한글 IME는 keydown을 막아도 동일 물리 키의 composition/input을 이어서 낼 수 있다.
  // 대화상자를 열기 전에 arm해야 focus 이동 중 발생하는 후속 이벤트도 놓치지 않는다.
  this._cellBlockLetterImeGuard?.arm(e);
  e.preventDefault();
  this.dispatcher.dispatch(resolution.commandId);
  return true;
}

function createRhwpClipboardToken(): string {
  try {
    if (globalThis.crypto?.randomUUID) return globalThis.crypto.randomUUID();
  } catch { /* fallback below */ }
  return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
}

function escapeClipboardHtmlText(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function fallbackClipboardHtml(text: string): string {
  const lines = (text || '').split(/\r?\n/);
  const body = lines.map(line => `<p>${escapeClipboardHtmlText(line)}</p>`).join('\n');
  return `<html><body>\n<!--StartFragment-->\n${body}\n<!--EndFragment-->\n</body></html>`;
}

function markRhwpClipboardHtml(html: string, token: string): string {
  const marker = `<!--rhwp-studio-clipboard:${token}-->`;
  const base = html || fallbackClipboardHtml('');
  if (RHWP_CLIPBOARD_MARKER_RE.test(base)) {
    return base.replace(RHWP_CLIPBOARD_MARKER_RE, marker);
  }
  if (base.includes('<!--StartFragment-->')) {
    return base.replace('<!--StartFragment-->', `${marker}\n<!--StartFragment-->`);
  }
  return `${marker}\n${base}`;
}

function readRhwpClipboardToken(html: string): string | null {
  return RHWP_CLIPBOARD_MARKER_RE.exec(html)?.[1] ?? null;
}

function hasCurrentRhwpClipboardMarker(self: any, html: string): boolean {
  const token = readRhwpClipboardToken(html);
  return !!token && token === self.rhwpClipboardToken;
}

function isNestedCellPosition(pos: DocumentPosition): boolean {
  return pos.parentParaIndex !== undefined && (pos.cellPath?.length ?? 0) > 1;
}

function uniqueCellsInReadingOrder(bboxes: CellBbox[]): CellBbox[] {
  const seen = new Set<number>();
  const unique: CellBbox[] = [];
  for (const bbox of bboxes) {
    if (seen.has(bbox.cellIdx)) continue;
    seen.add(bbox.cellIdx);
    unique.push(bbox);
  }
  unique.sort((a, b) => a.row !== b.row ? a.row - b.row : a.col - b.col);
  return unique;
}

function tableCellStartPosition(pos: DocumentPosition, cellIndex: number): DocumentPosition {
  return {
    sectionIndex: pos.sectionIndex,
    paragraphIndex: 0,
    charOffset: 0,
    parentParaIndex: pos.parentParaIndex,
    controlIndex: pos.controlIndex,
    cellIndex,
    cellParaIndex: 0,
  };
}

function insertRowAfterLastTableCellByTab(this: any): boolean {
  const pos = this.cursor.getPosition() as DocumentPosition;
  const sec = pos.sectionIndex;
  const ppi = pos.parentParaIndex;
  const ci = pos.controlIndex;
  const currentCellIdx = pos.cellIndex;
  if (ppi === undefined || ci === undefined || currentCellIdx === undefined) return false;
  if (isNestedCellPosition(pos)) return false;

  try {
    const order = uniqueCellsInReadingOrder(this.wasm.getTableCellBboxes(sec, ppi, ci));
    if (order.length === 0 || order[order.length - 1].cellIdx !== currentCellIdx) {
      return false;
    }

    const info = this.wasm.getCellInfo(sec, ppi, ci, currentCellIdx);
    const insertAfterRow = info.row + Math.max(1, info.rowSpan || 1) - 1;
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'insertTableRow',
      operation: (wasm: WasmBridge) => {
        wasm.insertTableRow(sec, ppi, ci, insertAfterRow, true);
        const nextOrder = uniqueCellsInReadingOrder(wasm.getTableCellBboxes(sec, ppi, ci));
        const insertedRow = insertAfterRow + 1;
        const nextCell = nextOrder.find(cell => cell.row === insertedRow)
          ?? nextOrder.find(cell => cell.row > insertAfterRow)
          ?? nextOrder[nextOrder.length - 1];
        return tableCellStartPosition(pos, nextCell?.cellIdx ?? currentCellIdx);
      },
    });
    return true;
  } catch (error) {
    console.warn('[InputHandler] 마지막 셀 Tab 행 추가 실패:', error);
    return false;
  }
}

/** 본문 표 칸 안 편집 상태(글상자·양식 모드 제외)인가 — 한/글 표 단축키가 동작하는 문맥. */
function isEditingTableCell(this: any): boolean {
  return this.cursor.isInCell()
    && !this.cursor.isInTextBox()
    && !this.cursor.isInCellSelectionMode()
    && !this.isFormMode?.();
}

/**
 * 한/글 Ctrl+Enter 줄 추가 — 캐럿이 있는 줄 아래에 새 줄을 넣고 캐럿을 새 줄의 같은
 * 칸으로 옮긴다. 병합 칸이면 그 칸이 걸친 마지막 줄 아래에 넣는다.
 */
function insertTableRowBelowByKeyboard(this: any): boolean {
  const pos = this.cursor.getPosition() as DocumentPosition;
  const sec = pos.sectionIndex;
  const ppi = pos.parentParaIndex;
  const ci = pos.controlIndex;
  const currentCellIdx = pos.cellIndex;
  if (ppi === undefined || ci === undefined || currentCellIdx === undefined) return false;
  // 중첩 표의 줄 추가 API 는 아직 경로 기반이 아니다 — 바깥 표를 건드리지 않게 막는다.
  if (isNestedCellPosition(pos)) return false;

  try {
    const info = this.wasm.getCellInfo(sec, ppi, ci, currentCellIdx);
    const insertAfterRow = info.row + Math.max(1, info.rowSpan || 1) - 1;
    const col = info.col;
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'insertTableRow',
      operation: (wasm: WasmBridge) => {
        wasm.insertTableRow(sec, ppi, ci, insertAfterRow, true);
        const cells = uniqueCellsInReadingOrder(wasm.getTableCellBboxes(sec, ppi, ci));
        const insertedRow = insertAfterRow + 1;
        const target = cells.find(c => insertedRow >= c.row && insertedRow < c.row + c.rowSpan
            && col >= c.col && col < c.col + c.colSpan)
          ?? cells.find(c => c.row === insertedRow)
          ?? cells[cells.length - 1];
        return tableCellStartPosition(pos, target?.cellIdx ?? currentCellIdx);
      },
    });
    return true;
  } catch (error) {
    console.warn('[InputHandler] Ctrl+Enter 줄 추가 실패:', error);
    return false;
  }
}

/**
 * 표 칸 안의 한/글 Ctrl 조합 단축키. 처리했으면 true.
 * - Ctrl+Enter 줄 추가 (본문에서는 쪽 나누기 그대로)
 * - Ctrl+Backspace 줄 지우기 (본문에서는 앞 단어 지우기 그대로)
 * - Ctrl+Tab 칸 안에 탭 넣기 (Tab 은 다음 칸 이동)
 */
export function dispatchTableCellCtrlShortcut(this: any, e: KeyboardEvent): boolean {
  if (!e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return false;
  if (e.isComposing || !isEditingTableCell.call(this)) return false;
  const pos = this.cursor.getPosition() as DocumentPosition;
  switch (e.key) {
    case 'Enter':
      e.preventDefault();
      if (this.cursor.hasSelection()) this.cursor.clearSelection();
      if (insertTableRowBelowByKeyboard.call(this)) {
        this.updateCaret();
        this.textarea?.focus();
      }
      return true;
    case 'Backspace':
      if (this.cursor.hasSelection() || isNestedCellPosition(pos) || !this.dispatcher) return false;
      e.preventDefault();
      this.dispatcher.dispatch('table:delete-row');
      return true;
    case 'Tab':
      e.preventDefault();
      this.executeOperation({ kind: 'command', command: new InsertTabCommand(this.cursor.getPosition()) });
      return true;
    default:
      return false;
  }
}

/** 한/글 Alt+방향키 — 표 안에서 칸 단위로 캐럿을 옮긴다(병합 칸 고려). */
function moveTableCellByAltArrow(this: any, e: KeyboardEvent): boolean {
  if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return false;
  if (!['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(e.key)) return false;
  // macOS Option+←/→ 는 단어 이동이 표준이다.
  if (detectPlatformKind() === 'mac') return false;
  if (!isEditingTableCell.call(this)) return false;
  e.preventDefault();
  const dr = e.key === 'ArrowUp' ? -1 : e.key === 'ArrowDown' ? 1 : 0;
  const dc = e.key === 'ArrowLeft' ? -1 : e.key === 'ArrowRight' ? 1 : 0;
  this.cursor.clearSelection();
  // 셀 블록 이동 로직(병합 칸 경계 처리, 캐럿을 대상 칸 첫 위치로)을 그대로 쓴다.
  if (this.cursor.enterCellSelectionMode()) {
    this.cursor.moveCellSelection(dr, dc);
    this.cursor.exitCellSelectionMode();
  }
  this.updateCaret();
  return true;
}

/** 한/글 Shift+Esc 표 빠져나가기 — 캐럿을 표 다음 위치(중첩 표면 바깥 칸)로 옮긴다. */
function exitTableByShiftEsc(this: any): void {
  if (!this.cursor.isInCell()) return;
  if (this.cursor.isInTextBox() && this.cursor.nestingDepth() < 2) return;
  if (this.cursor.enterTableObjectSelection()) {
    this.cursor.moveOutOfSelectedTable();
    this.cursor.exitTableObjectSelection();
  }
}

/** 셀 블록 F7 칸 전체 / F8 줄 전체 블록 — 현재 칸이 속한 세로 칸·가로 줄을 모두 잡는다. */
function selectCellBlockLine(this: any, axis: 'col' | 'row'): void {
  // 기준은 캐럿이 있는 칸이다 — 블록 범위를 쓰면 F7 뒤 F8 이 표 전체가 된다.
  const pos = this.cursor.getPosition() as DocumentPosition;
  let cell: { row: number; col: number; rowSpan: number; colSpan: number };
  try {
    cell = (pos.cellPath?.length ?? 0) > 0
      ? this.wasm.getCellInfoByPath(pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath))
      : this.wasm.getCellInfo(pos.sectionIndex, pos.parentParaIndex, pos.controlIndex, pos.cellIndex);
  } catch {
    return;
  }
  const BIG = Number.MAX_SAFE_INTEGER;
  const lastRow = cell.row + Math.max(1, cell.rowSpan || 1) - 1;
  const lastCol = cell.col + Math.max(1, cell.colSpan || 1) - 1;
  if (axis === 'col') {
    this.cursor.setCellSelectionAnchor(0, cell.col);
    this.cursor.setCellSelectionFocus(BIG, lastCol);
  } else {
    this.cursor.setCellSelectionAnchor(cell.row, 0);
    this.cursor.setCellSelectionFocus(lastRow, BIG);
  }
  // 범위 단계(2)로 두어 이어지는 방향키가 블록을 넓힌다.
  this.cursor.advanceCellSelectionPhase();
  this.updateCellSelection();
}

/** ClipboardEvent cut 경로가 쓰는 개체 삭제 helper. keydown은 edit:delete로 라우팅한다. */
type PictureDeleteRef = {
  sec: number;
  ppi: number;
  ci: number;
  type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole';
  cellPath?: CellPathLike;
};

function deleteSelectedObject(wasm: WasmBridge, ref: PictureDeleteRef): void {
  if (ref.type === 'image') {
    if (ref.cellPath && ref.cellPath.length > 0) {
      wasm.deleteCellPictureControlByPath(ref.sec, ref.ppi, ref.cellPath, ref.ci);
    } else {
      wasm.deletePictureControl(ref.sec, ref.ppi, ref.ci);
    }
  } else if (ref.type === 'equation') {
    wasm.deleteEquationControl(ref.sec, ref.ppi, ref.ci);
  } else if (ref.cellPath && ref.cellPath.length > 0) {
    wasm.deleteCellShapeControlByPath(ref.sec, ref.ppi, ref.cellPath, ref.ci);
  } else {
    wasm.deleteShapeControl(ref.sec, ref.ppi, ref.ci);
  }
}

function toNavigationKeyInput(e: KeyboardEvent): NavigationKeyInput {
  return {
    key: e.key,
    code: e.code,
    shiftKey: e.shiftKey,
    ctrlKey: e.ctrlKey,
    metaKey: e.metaKey,
    altKey: e.altKey,
  };
}

function executeNavigationAction(this: any, action: NavigationAction, shiftKey: boolean): void {
  if (shiftKey) this.cursor.setAnchor();
  else this.cursor.clearSelection();

  switch (action) {
    case 'wordBackward':
      this.cursor.moveToWordBoundary(-1);
      break;
    case 'wordForward':
      this.cursor.moveToWordBoundary(1);
      break;
    case 'lineStart':
      this.cursor.moveToLineStart();
      this.markCurrentFieldStartOutside?.();
      break;
    case 'lineEnd':
      this.cursor.moveToLineEnd();
      this.markCurrentFieldEndOutside?.();
      break;
    case 'paragraphBackward':
      this.cursor.moveToParagraphBoundary(-1);
      break;
    case 'paragraphForward':
      this.cursor.moveToParagraphBoundary(1);
      break;
  }

  this.updateCaret();
  if (shiftKey) this.updateSelection();
}

function handleNavigationShortcut(this: any, e: KeyboardEvent): boolean {
  const input = toNavigationKeyInput(e);
  const platform = detectPlatformKind();
  const action = getNavigationAction(input, platform);
  if (action) {
    e.preventDefault();
    executeNavigationAction.call(this, action, e.shiftKey);
    return true;
  }
  if (shouldSuppressUnmappedNavigation(input, platform)) {
    e.preventDefault();
    return true;
  }
  return false;
}

function executeHeaderFooterNavigationAction(
  this: any,
  action: NavigationAction,
  shiftKey: boolean,
): void {
  if (shiftKey) this.cursor.setHfAnchor();
  else this.cursor.clearSelection();

  switch (action) {
    case 'wordBackward':
      this.cursor.moveToWordBoundaryInHf(-1);
      break;
    case 'wordForward':
      this.cursor.moveToWordBoundaryInHf(1);
      break;
    case 'lineStart':
      this.cursor.moveToParagraphEdgeInHf(-1);
      break;
    case 'lineEnd':
      this.cursor.moveToParagraphEdgeInHf(1);
      break;
    case 'paragraphBackward':
      this.cursor.moveToParagraphBoundaryInHf(-1);
      break;
    case 'paragraphForward':
      this.cursor.moveToParagraphBoundaryInHf(1);
      break;
  }

  this.updateCaret();
}

/** 본문과 같은 플랫폼별 탐색 규칙을 머리말/꼬리말 좌표계에 적용한다. */
function handleHeaderFooterNavigationShortcut(this: any, e: KeyboardEvent): boolean {
  const input = toNavigationKeyInput(e);
  const platform = detectPlatformKind();
  const action = getNavigationAction(input, platform);
  if (action) {
    e.preventDefault();
    executeHeaderFooterNavigationAction.call(this, action, e.shiftKey);
    return true;
  }

  const isTargetBoundary =
    ((e.metaKey && !e.ctrlKey && !e.altKey)
      && (e.key === 'ArrowUp' || e.key === 'ArrowDown'))
    || (((e.ctrlKey || e.metaKey) && !e.altKey)
      && (e.key === 'Home' || e.key === 'End'));
  if (isTargetBoundary) {
    e.preventDefault();
    if (e.shiftKey) this.cursor.setHfAnchor();
    else this.cursor.clearSelection();
    const towardStart = e.key === 'ArrowUp' || e.key === 'Home';
    this.cursor.moveToHeaderFooterBoundary(towardStart ? -1 : 1);
    this.updateCaret();
    return true;
  }

  if (shouldSuppressUnmappedNavigation(input, platform)) {
    e.preventDefault();
    return true;
  }
  return false;
}

function positionAfterPasteResult(pos: DocumentPosition, parsed: any): DocumentPosition {
  const newPos: DocumentPosition = {
    sectionIndex: pos.sectionIndex,
    paragraphIndex: parsed.paraIdx ?? pos.paragraphIndex,
    charOffset: parsed.charOffset ?? pos.charOffset,
  };

  if (pos.parentParaIndex !== undefined) {
    const nextCellParaIndex = parsed.cellParaIdx ?? parsed.cellParaIndex ?? pos.cellParaIndex;
    newPos.parentParaIndex = pos.parentParaIndex;
    newPos.controlIndex = pos.controlIndex;
    newPos.cellIndex = pos.cellIndex;
    newPos.cellParaIndex = nextCellParaIndex;
    if (pos.cellPath) {
      newPos.cellPath = pos.cellPath.map((entry, index) =>
        index === pos.cellPath!.length - 1
          ? { ...entry, cellParaIndex: nextCellParaIndex ?? entry.cellParaIndex }
          : entry,
      );
    }
  }

  return newPos;
}

function pastePlainText(this: any, text: string, hasSelection: boolean): void {
  if (hasSelection) {
    this.deleteSelection({ deferRecord: true });
  }
  if (!text) return;

  const lines = text.split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    if (lines[i]) {
      this.executeOperation({ kind: 'command', command: new InsertTextCommand(this.cursor.getPosition(), lines[i]) });
    }
    if (i < lines.length - 1) {
      const position = this.cursor.getPosition();
      const command = this.cursor.isInCell()
        ? new SplitParagraphInCellCommand(position)
        : new SplitParagraphCommand(position);
      this.executeOperation({ kind: 'command', command });
    }
  }
}

export function prepareRhwpInternalClipboardHtml(self: any, html: string, text = ''): string {
  const token = createRhwpClipboardToken();
  self.rhwpClipboardToken = token;
  return markRhwpClipboardHtml(html || fallbackClipboardHtml(text), token);
}

export async function writeTextHtmlToClipboard(text: string, html: string): Promise<void> {
  if (typeof ClipboardItem === 'undefined' || !navigator.clipboard?.write) {
    await navigator.clipboard.writeText(text);
    return;
  }
  const item = new ClipboardItem({
    'text/plain': new Blob([text], { type: 'text/plain' }),
    'text/html': new Blob([html], { type: 'text/html' }),
  });
  await navigator.clipboard.write([item]);
}

/** 비-PNG 이미지를 PNG Blob으로 변환한다. PNG는 그대로 반환. */
async function convertToPngBlob(data: Uint8Array, mime: string): Promise<Blob> {
  // new Uint8Array(data)로 ArrayBuffer 기반 복사 — WASM 반환 Uint8Array의 SharedArrayBuffer 호환 문제 방지
  const buf = new Uint8Array(data);
  if (mime === 'image/png') return new Blob([buf], { type: 'image/png' });
  const img = new Image();
  const url = URL.createObjectURL(new Blob([buf], { type: mime }));
  try {
    img.src = url;
    await img.decode();
    const canvas = document.createElement('canvas');
    canvas.width = img.naturalWidth;
    canvas.height = img.naturalHeight;
    canvas.getContext('2d')!.drawImage(img, 0, 0);
    return new Promise<Blob>((resolve, reject) =>
      canvas.toBlob(b => b ? resolve(b) : reject(new Error('toBlob failed')), 'image/png'));
  } finally {
    URL.revokeObjectURL(url);
  }
}

/** [Task #1161] 선택된 picture ref 의 cellPath 를 native cellPathJson 인자로 변환.
 * 셀/글상자 밖 picture(본문)는 빈 문자열 → native 가 본문 경로로 처리. */
export function pictureCellPathJson(
  ref: { cellPath?: Array<{ controlIndex: number; cellIndex: number; cellParaIndex: number }> } | null,
): string {
  return ref && ref.cellPath && ref.cellPath.length > 0 ? JSON.stringify(ref.cellPath) : '';
}

/** 이미지 컨트롤의 바이너리를 포함하여 시스템 클립보드에 기록한다. */
export async function writeImageToClipboard(
  wasm: WasmBridge, sec: number, ppi: number, ci: number,
  text: string, html: string, cellPathJson = '',
  isCurrent: () => boolean = () => true,
): Promise<void> {
  const imageData = wasm.getControlImageData(sec, ppi, ci, cellPathJson);
  const mime = wasm.getControlImageMime(sec, ppi, ci, cellPathJson);
  const pngBlob = await convertToPngBlob(imageData, mime);
  if (!isCurrent()) return;
  const item = new ClipboardItem({
    'text/plain': new Blob([text], { type: 'text/plain' }),
    'text/html': new Blob([html], { type: 'text/html' }),
    'image/png': pngBlob,
  });
  await navigator.clipboard.write([item]);
}

/** 코드 단축키 → 커맨드 ID 매핑 (Ctrl+K,? 형태) */
const chordMapK: Record<string, string> = {
  h: 'insert:hyperlink',
  ㅗ: 'insert:hyperlink', // 한글 IME 상태
  b: 'insert:bookmark',
  ㅠ: 'insert:bookmark', // 한글 IME 상태
  n: 'format:para-num-shape',
  ㅜ: 'format:para-num-shape', // 한글 IME 상태
  e: 'insert:field',           // 한컴 Ctrl+K,E 필드 입력
  ㄷ: 'insert:field',
};

/**
 * 한컴 원래 Ctrl+N,? 코드 단축키 (한/글 공식 단축키 표).
 *
 * 브라우저 판은 Chrome 이 Ctrl+N(새 창)을 가로채 Ctrl+M,? 로 옮겨 두었지만, 데스크톱 앱과
 * Ctrl+N 을 페이지에 넘겨주는 환경에서는 원래 키가 그대로 동작한다. 두 번째 키는
 * `chordLetter()` 가 물리 키 코드로 정규화하므로 영문 글자만 둔다.
 */
const chordMapN: Record<string, string> = {
  t: 'table:create',             // 표 만들기
  a: 'table:split',              // 표 나누기
  z: 'table:attach',             // 표 붙이기
  f: 'table:formula',            // 계산식
  n: 'insert:footnote',          // 각주
  e: 'insert:endnote',           // 미주
  i: 'insert:image',             // 그림
  b: 'insert:textbox',           // 글상자
  m: 'insert:equation',          // 수식
  h: 'page:header-create',       // 머리말/꼬리말
  s: 'page:hide',                // 감추기
  g: 'page:section-settings',    // 구역 설정
};

/** 한컴 Ctrl+Q,? 코드 단축키 (찾기 계열). */
const chordMapQ: Record<string, string> = {
  f: 'edit:find',          // 찾기
  a: 'edit:find-replace',  // 찾아 바꾸기
};

/**
 * 코드 단축키 두 번째 키를 영문 소문자로 정규화한다. 한글 IME 가 켜져 있으면 e.key 가
 * 'ㅅ' 이나 조합 중 'Process' 가 되므로 물리 키 코드(KeyT → 't')를 우선한다.
 */
function chordLetter(e: KeyboardEvent): string {
  const code = e.code ?? '';
  if (/^Key[A-Z]$/.test(code)) return code.slice(3).toLowerCase();
  return e.key.toLowerCase();
}

/** Ctrl+N,C 캡션 넣기 — 표 안이면 표 캡션, 개체 선택 중이면 개체 캡션. */
function dispatchCaptionChord(this: any): boolean {
  for (const id of ['table:caption-toggle', 'insert:caption-toggle']) {
    if (this.dispatcher.isEnabled(id)) {
      this.dispatcher.dispatch(id);
      return true;
    }
  }
  return false;
}

/** Ctrl+N / Ctrl+Q 를 누른 뒤 두 번째 키를 기다리는 시간(ms). */
export const HANCOM_CHORD_TIMEOUT_MS = 2000;

/** Ctrl+N / Ctrl+Q 코드 단축키의 두 번째 키를 처리한다. 소비했으면 true. */
function dispatchHancomChord(this: any, e: KeyboardEvent): boolean {
  const pendingN = this._pendingChordN;
  const pendingQ = this._pendingChordQ;
  if (!pendingN && !pendingQ) return false;
  // modifier 단독 keydown(Shift 등)은 chord 를 끊지 않는다.
  if (['Shift', 'Control', 'Alt', 'Meta', 'HangulMode', 'Process'].includes(e.key) && !/^Key[A-Z]$/.test(e.code ?? '')) {
    return false;
  }
  this._pendingChordN = false;
  this._pendingChordQ = false;
  // 실수로 누른 Ctrl+N 이 한참 뒤 글자를 명령으로 바꾸지 않도록 대기 시간을 둔다.
  if (Date.now() - (this._pendingChordAt ?? 0) > HANCOM_CHORD_TIMEOUT_MS) return false;
  if (!this.dispatcher) return false;
  const letter = chordLetter(e);
  const cmdId = pendingN && letter === 'c' ? 'caption' : (pendingN ? chordMapN : chordMapQ)[letter];
  if (!cmdId) return false;
  // 한글 IME 가 켜져 있으면 keydown 을 막아도 같은 키의 조합 글자가 들어올 수 있다.
  // 명령(대화상자) 실행 전에 그 조합 한 번을 문서 입력에서 걸러 낸다.
  this._cellBlockLetterImeGuard?.arm(e);
  e.preventDefault();
  if (cmdId === 'caption') {
    dispatchCaptionChord.call(this);
    return true;
  }
  this.dispatcher.dispatch(cmdId, cmdId === 'table:create' ? { detailed: true } : undefined);
  return true;
}

/** Ctrl+N / Ctrl+Q 첫 번째 키면 chord 대기 상태로 두고 true. */
function startHancomChord(this: any, e: KeyboardEvent): boolean {
  if (!(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey) return false;
  if (e.code === 'KeyN' || e.key === 'n' || e.key === 'N' || e.key === 'ㅜ') {
    e.preventDefault();
    this._pendingChordN = true;
    this._pendingChordAt = Date.now();
    return true;
  }
  if (e.code === 'KeyQ' || e.key === 'q' || e.key === 'Q' || e.key === 'ㅂ') {
    e.preventDefault();
    this._pendingChordQ = true;
    this._pendingChordAt = Date.now();
    return true;
  }
  return false;
}

/** 코드 단축키 → 커맨드 ID 매핑 (Ctrl+M,? 형태)
 *
 * 한컴 표준 영역 영역 Ctrl+N 영역 영역 chord 시작 영역 영역 Chrome 영역 영역 reserved shortcut
 * (새 창) 영역 영역 JS 차단 불가 영역 영역 Ctrl+M 영역 영역 변경 (PR #786 후속 정정).
 */
const chordMapM: Record<string, string> = {
  a: 'table:split',   // 한컴 Ctrl+N,A — Chrome 이 Ctrl+N 을 차단해 Ctrl+M 계열로 이관
  ㅁ: 'table:split',  // 한글 IME
  z: 'table:attach',  // 한컴 Ctrl+N,Z
  ㅋ: 'table:attach', // 한글 IME
  n: 'insert:footnote',
  ㅜ: 'insert:footnote', // 한글 IME
  s: 'page:hide',
  ㄴ: 'page:hide', // 한글 IME
  m: 'insert:equation',
  ㅡ: 'insert:equation', // 한글 IME
};

/** 코드 단축키 → 커맨드 ID 매핑 (Alt+V,? 형태 — 보기 메뉴) */
const chordMapV: Record<string, string> = {
  t: 'view:border-transparent',
  ㅅ: 'view:border-transparent', // 한글 IME
};

/** 코드 단축키 → 커맨드 ID 매핑 (Ctrl+G,? 형태 — 보기/조판 메뉴) */
const chordMapG: Record<string, string> = {
  c: 'view:ctrl-mark',        // 조판 부호
  ㅊ: 'view:ctrl-mark',       // 한글 IME
  t: 'view:para-mark',        // 문단 부호
  ㅅ: 'view:para-mark',       // 한글 IME
  p: 'view:zoom-fit-page',    // 쪽 맞춤
  ㅍ: 'view:zoom-fit-page',   // 한글 IME
  w: 'view:zoom-fit-width',   // 폭 맞춤
  ㅈ: 'view:zoom-fit-width',  // 한글 IME
  q: 'view:zoom-100',         // 100%
  ㅂ: 'view:zoom-100',        // 한글 IME
};

/**
 * PgUp/PgDn 처리 — 화면을 쪽 단위로 옮기고, 캐럿을 **화면상 같은 자리**에 남긴다.
 *
 * 한글은 PgUp/PgDn 이 캐럿도 함께 옮긴다. 화면만 옮기면 다음 방향키·타이핑 한 번에
 * 원래 쪽으로 되튀어, 사용자 눈에는 이동이 취소된 것처럼 보인다.
 *
 * 캐럿이 없거나(문서 미배치) 캐럿 소유자가 본문이 아닌 하위 모드(머리말/꼬리말·각주·
 * 개체/셀 선택·서식 모드)일 때는 화면만 옮긴다 — 그 모드들의 캐럿은 본문 좌표계로
 * hit-test 할 수 없고, 옮기면 편집 문맥이 바뀌어 버린다.
 *
 * @returns 실제로 스크롤이 일어났으면 true.
 */
export function scrollByPageKey(
  this: any,
  direction: PageScrollDirection,
  extendSelection: boolean,
): boolean {
  const beforeRect: CursorRect | null = caretRectForPageScroll.call(this);
  const result = scrollByPageStep(this.virtualScroll, this.viewportManager, direction);
  if (!result.moved) return false;
  if (beforeRect) {
    moveCaretWithPageScroll.call(
      this,
      beforeRect,
      result.deltaX,
      result.deltaY,
      extendSelection,
    );
  }
  return true;
}

/**
 * Ctrl+Home/Ctrl+End 뒤 화면을 문서 처음/끝에 붙인다.
 *
 * `updateCaret` 의 caret-into-view 는 캐럿이 보이기만 하면 멈추므로, 문서 처음으로
 * 갔는데도 첫 쪽 위 여백이 잘린 채(실측 122px 내려간 채) 남는다. 사용자가 Ctrl+Home 에
 * 기대하는 것은 "문서 맨 위" 지 "첫 줄이 어딘가 보이는 화면" 이 아니다.
 *
 * 단, 끝 화면에 캐럿이 들어올 때만 붙인다 — 확대해서 첫 줄이 한 화면 아래에 있는
 * 경우까지 맨 위로 붙이면 방금 옮긴 캐럿을 화면 밖으로 밀어낸다.
 */
function snapViewToDocumentEdge(this: any, edge: -1 | 1): void {
  const rect: CursorRect | null = this.cursor.getRect?.() ?? null;
  if (!rect) return;

  const zoom = this.viewportManager.getZoom();
  const viewportHeight = this.viewportManager.getViewportSize().height;
  const limit = Math.max(0, this.virtualScroll.getTotalHeight() - viewportHeight);
  const caretTop = this.virtualScroll.getPageOffset(rect.pageIndex) + rect.y * zoom;

  if (edge < 0) {
    if (caretTop + rect.height * zoom <= viewportHeight) this.viewportManager.setScrollTop(0);
  } else if (caretTop >= limit) {
    this.viewportManager.setScrollTop(limit);
  }
}

/** 화면과 함께 옮겨도 되는 캐럿이면 그 rect 를, 아니면 null 을 준다. */
function caretRectForPageScroll(this: any): CursorRect | null {
  const cursor = this.cursor;
  if (this.isFormMode?.()) return null;
  if (cursor.isInHeaderFooter?.() || cursor.isInFootnote?.()) return null;
  if (cursor.isInPictureObjectSelection?.() || cursor.isInTableObjectSelection?.()) return null;
  if (cursor.isInBlockSelectionMode?.() || cursor.isInCellSelectionMode?.()) return null;
  return cursor.getRect?.() ?? null;
}

/**
 * 스크롤 뒤, 스크롤 전 캐럿이 있던 **화면 위치**에 해당하는 문서 위치로 캐럿을 옮긴다.
 * 내용이 `deltaX`/`deltaY` 만큼 왼쪽/위로 흘렀으니, 같은 화면 자리는 문서 좌표로
 * 각각 그 변화량만큼 오른쪽/아래다.
 */
function moveCaretWithPageScroll(
  this: any,
  beforeRect: CursorRect,
  deltaX: number,
  deltaY: number,
  extendSelection: boolean,
): void {
  const hit = hitTestAfterPageScroll.call(this, beforeRect, deltaX, deltaY);
  // hit 이 없으면(여백·빈 쪽에 떨어짐) 캐럿을 그대로 둔다 — 화면 이동만으로도
  // 읽기는 되고, 엉뚱한 위치로 옮기는 것보다 낫다.
  if (!hit) return;

  if (extendSelection) {
    this.cursor.setAnchor();
  } else {
    this.cursor.clearSelection();
  }
  this.cursor.moveToHit(hit);
  this.cursor.resetPreferredX();
  // 캐럿은 이미 화면 안(스크롤 전과 같은 자리)이라 다시 스크롤할 이유가 없다.
  // updateCaret() 을 쓰면 caret-into-view 가 방금 맞춘 화면을 흔든다.
  this.updateCaretNoScroll();
  if (extendSelection) this.updateSelection();
}

/** 스크롤 전 캐럿 rect + X/Y 스크롤 변화량 → 스크롤 후 같은 화면 자리의 문서 위치. */
function hitTestAfterPageScroll(
  this: any,
  beforeRect: CursorRect,
  deltaX: number,
  deltaY: number,
): DocumentPosition | null {
  const scrollContent = this.container.querySelector('#scroll-content');
  if (!scrollContent) return null;

  const zoom = this.viewportManager.getZoom();
  const pageLeft = this.virtualScroll.getPageLeftResolved(
    beforeRect.pageIndex,
    scrollContent.clientWidth,
  );
  const contentX = pageLeft + beforeRect.x * zoom;
  // 캐럿 세로 중앙을 기준점으로 삼는다 — 줄 경계에 딱 걸려 이웃 줄로 새지 않게.
  const contentY = this.virtualScroll.getPageOffset(beforeRect.pageIndex)
    + (beforeRect.y + beforeRect.height / 2) * zoom;

  // scroll-content 의 화면 좌표는 이미 스크롤이 반영된 값이라, 문서 좌표에 그대로 더하면
  // 스크롤 후의 화면 좌표가 된다.
  const contentRect = scrollContent.getBoundingClientRect();
  return this.hitTestFromClientPoint(
    contentRect.left + contentX + deltaX,
    contentRect.top + contentY + deltaY,
  );
}

/**
 * 키보드 이벤트 처리 순서:
 *

 * 1. 코드 단축키 2번째 키 (Ctrl+K → ? / Ctrl+M → ?)
 * 2. 특수 모드 탈출 (연결선/다각형/이미지/글상자 배치 모드 → Escape)
 * 3. IME 조합 중 네비게이션 키 보류
 * 4. PgUp/PgDn 화면 이동 — 아래 편집 모드 분기(5~8)가 삼키기 전에 먼저 소비한다
 * 5. 편집 모드별 키 처리 (머리말꼬리말 / 각주)
 * 6. F5 셀 선택 모드
 * 7. 셀 선택 모드 키 처리
 * 8. 그림/표 객체 선택 모드 키 처리
 * 9. 플랫폼별 navigation shortcut 처리
 * 10. Ctrl/Meta 조합 → handleCtrlKey() → shortcut-map.ts 단축키 테이블 경유
 * 11. Alt 조합 → shortcut-map.ts 단축키 테이블 경유
 * 12. 본문 키 처리 (Esc, Backspace, Enter, Arrow 등)
 *
 * 새 단축키 추가 시: shortcut-map.ts의 defaultShortcuts 테이블에 등록
 */
export function onKeyDown(this: any, e: KeyboardEvent): void {
  if (!this.active) return;
  if (['Delete', 'Backspace', 'Enter', 'Tab'].includes(e.key)
    && !(e.key === 'Tab' && this.isFormMode?.())
    && this.cursor.hasSelection()
    && this.canDeleteSelectionInFormMode?.() === false) {
    e.preventDefault();
    return;
  }

  // fcitx forwards the same physical key after its Process/compositionend sequence.
  if (this._imeNavigationGuard?.consume(e)) {
    e.preventDefault();
    return;
  }

  // 이전 셀 문자 단축키의 compositionend가 브라우저 focus 이동으로 누락됐더라도 다음
  // 물리 입력까지 억제 상태가 새지 않게 한다. 현재 S/M이면 아래 resolver가 다시 arm한다.
  this._cellBlockLetterImeGuard?.reset();

  // ─── 1. 코드 단축키 2번째 키 처리 (Ctrl+K → ? / Ctrl+M → ?) ───
  if (dispatchHancomChord.call(this, e)) return;
  if (this._pendingChordK) {
    this._pendingChordK = false;
    const key = e.key.toLowerCase();
    const cmdId = chordMapK[key];
    if (cmdId && this.dispatcher) {
      e.preventDefault();
      this.dispatcher.dispatch(cmdId);
      return;
    }
  }
  // 한글 IME 조합 중이면 e.key 가 'Process' 라 여기서 chord 를 판별할 수 없다.
  // flag 를 소모하지 않고 아래 IME 전용 분기(e.code 기반)로 넘긴다 — 종전에는
  // 여기서 flag 를 지워 버려 IME 분기가 도달 불가였다. (M chord 만 IME 전용
  // 분기를 갖고 있어 예외도 M 에만 둔다 — K/V/G 는 IME 경로 자체가 없다.)
  if (this._pendingChordM && !(e.isComposing || e.keyCode === 229)) {
    this._pendingChordM = false;
    const key = e.key.toLowerCase();
    const cmdId = chordMapM[key];
    if (cmdId && this.dispatcher) {
      e.preventDefault();
      this.dispatcher.dispatch(cmdId);
      return;
    }
  }
  if (this._pendingChordV) {
    this._pendingChordV = false;
    const key = e.key.toLowerCase();
    const cmdId = chordMapV[key];
    if (cmdId && this.dispatcher) {
      e.preventDefault();
      this.dispatcher.dispatch(cmdId);
      return;
    }
  }
  if (this._pendingChordG) {
    this._pendingChordG = false;
    const key = e.key.toLowerCase();
    const cmdId = chordMapG[key];
    if (cmdId && this.dispatcher) {
      e.preventDefault();
      this.dispatcher.dispatch(cmdId);
      return;
    }
  }

  // 연결선 드로잉 모드
  if (this.connectorDrawingMode) {
    if (e.key === 'Escape') {
      e.preventDefault();
      _connector.exitConnectorDrawingMode.call(this);
      return;
    }
    return; // 다른 키 무시
  }

  // 다각형 그리기 모드
  if (this.polygonDrawingMode) {
    if (e.key === 'Escape') {
      e.preventDefault();
      if (this.polygonPoints.length >= 2) {
        this.finishPolygonDrawing(); // 현재까지 그린 다각형 확정
      } else {
        this.cancelPolygonDrawing();
      }
      return;
    }
    if (e.key === 'Backspace') {
      e.preventDefault();
      this.polygonPoints.pop();
      if (this.polygonPoints.length === 0) {
        this.cancelPolygonDrawing();
      } else {
        const last = this.polygonPoints[this.polygonPoints.length - 1];
        this.updatePolygonOverlay(this.polygonMousePos?.x ?? last.x, this.polygonMousePos?.y ?? last.y);
      }
      return;
    }
    return; // 다른 키 무시
  }

  // 연속 형광펜 모드에서 Escape → 종료
  if (this.highlightPenColor && e.key === 'Escape') {
    e.preventDefault();
    this.setHighlightPen(null);
    return;
  }

  // 그림 배치 모드에서 Escape → 취소
  if (this.imagePlacementMode && e.key === 'Escape') {
    e.preventDefault();
    this.cancelImagePlacement();
    return;
  }

  // 글상자 배치 모드에서 Escape → 취소
  if (this.textboxPlacementMode && e.key === 'Escape') {
    e.preventDefault();
    this.cancelTextboxPlacement();
    return;
  }

  if (dispatchCellBlockCtrlShiftS.call(this, e)) return;
  if (dispatchCellBlockLetterShortcut.call(this, e)) return;

  // IME 조합 중 처리 (한국어 IME에서 e.key는 항상 'Process'이므로 e.code로 판별)
  if (e.isComposing || e.keyCode === 229) {
    // [PR #786 후속] Ctrl+M chord 1번째/2번째 키 영역 영역 IME 합성 중 영역 영역도 활성화.
    // 한글 IME 영역 영역 e.key === 'Process' 영역 영역, e.code (KeyM/KeyN/KeyS/KeyF/KeyK 등) 영역 영역 판별.
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.code === 'KeyM') {
      e.preventDefault();
      this._pendingChordM = true;
      return;
    }
    if (startHancomChord.call(this, e)) return;
    // chord 2번째 키 — _pendingChordM 활성화 시 e.code 영역 영역 chordMapM lookup
    if (this._pendingChordM) {
      this._pendingChordM = false;
      const codeToKey: Record<string, string> = {
        KeyM: 'm', KeyN: 'n', KeyS: 's', KeyF: 'f', KeyK: 'k',
        KeyA: 'a', KeyZ: 'z', // 표 나누기/붙이기 (Ctrl+M,A / Ctrl+M,Z)
      };
      const key = codeToKey[e.code];
      if (key && this.dispatcher) {
        const cmdId = chordMapM[key];
        if (cmdId) {
          e.preventDefault();
          this.dispatcher.dispatch(cmdId);
          return;
        }
      }
    }
    // 조합 중에도 e.code로 판별 가능한 기본 Ctrl/Meta 단축키는 일반 경로와 같은 dispatcher로 보낸다.
    // Ctrl+M chord는 위에서 먼저 소비하고, 매칭되지 않는 키는 기존 조합 처리로 계속 진행한다.
    if ((e.ctrlKey || e.metaKey) && this.dispatcher) {
      const cmdId = matchShortcut(e, defaultShortcuts);
      if (cmdId) {
        e.preventDefault();
        if (cmdId === 'edit:delete' && this.cursor.isInCellSelectionMode() && e.ctrlKey && !e.metaKey) {
          if (!this.cursor.isProtectedCellSelectionMode()) {
            this.clearSelectedCellBlock();
            this.updateCellSelection();
          }
          return;
        }
        this.dispatcher.dispatch(cmdId);
        return;
      }
    }
    const navCodes = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown',
                      'Home', 'End', 'Escape', 'Enter', 'Tab',
                      'PageUp', 'PageDown'];
    if (navCodes.includes(e.code)) {
      // 브라우저가 조합을 자연스럽게 종료하도록 두고,
      // compositionEnd 후 탐색 키를 처리하도록 예약
      this._pendingNavAfterIME = {
        key: e.key, code: e.code, shiftKey: e.shiftKey,
        ctrlKey: e.ctrlKey, metaKey: e.metaKey, altKey: e.altKey,
      };
      this._imeNavigationGuard?.queue(this._pendingNavAfterIME);
    }
    return;
  }

  // [#4031] 셀 Enter는 `SplitParagraphInCellCommand`의 동기 full pagination이 확정이라,
  // 곧 폐기될 분할 전 pagination을 flush로 완주하는 대신 stale deferred job만 취소한다.
  // admission 미충족 시 기존 full barrier 그대로다.
  const committedCellEnterSplit = PAGINATION_BOUNDARY_KEYS.has(e.key)
    && isCommittedCellEnterSplit.call(this, e);
  if (PAGINATION_BOUNDARY_KEYS.has(e.key)) {
    if (committedCellEnterSplit) {
      this.cancelDeferredPaginationForOwnedMutation();
    } else {
      this.flushDeferredPaginationIfNeeded('before-navigation', false);
    }
  }

  // ─── 4. PgUp/PgDn 화면 이동 ───────────────────────────────
  // 편집 위치가 아니라 화면을 옮기는 키다. 아래 모드별 분기(머리말/꼬리말·각주·개체
  // 선택·셀 선택 등)가 키를 삼켜 무동작이 되지 않도록 여기서 먼저 처리한다.
  // 단, 한/글 셀 블록에서는 PgUp/PgDn 이 블록을 첫/마지막 줄로 옮긴다(셀 블록 분기에서 처리).
  if ((e.key === 'PageUp' || e.key === 'PageDown') && !e.ctrlKey && !e.metaKey && !e.altKey
    && !(this.cursor.isInCellSelectionMode() && !e.shiftKey)) {
    e.preventDefault();
    scrollByPageKey.call(this, e.key === 'PageUp' ? -1 : 1, e.shiftKey);
    return;
  }

  // ─── 머리말/꼬리말 편집 모드 키보드 처리 ──────────────────
  if (this.cursor.isInHeaderFooter()) {
    if (dispatchSubmodeGlobalShortcut.call(this, e)) return;

    // 선택이 있는 Esc는 선택만 해제한다. Shift+Esc 또는 선택 없는 Esc는 모드 탈출.
    if (e.key === 'Escape') {
      e.preventDefault();
      if (!e.shiftKey && this.cursor.hasHeaderFooterSelection()) {
        this.cursor.clearSelection();
        this.updateCaret();
        return;
      }
      // 현재 보고 있는 페이지 기억
      const hfPage = this.cursor.rect?.pageIndex ?? 0;
      this.cursor.exitHeaderFooterMode();
      emitHeaderFooterModeChanged(this.eventBus, this.cursor);
      // 해당 페이지의 본문 첫 문단 시작점으로 커서 이동
      try {
        const pageInfo = this.wasm.getPageInfo(hfPage);
        const bodyX = pageInfo.marginLeft + 1;
        const bodyY = pageInfo.marginTop + pageInfo.marginHeader + 1;
        const hit = this.wasm.hitTest(hfPage, bodyX, bodyY);
        if (hit.paragraphIndex < 0xFFFFFF00) {
          this.cursor.moveTo(hit);
        }
      } catch { /* hitTest 실패 시 기존 위치 유지 */ }
      this.afterEdit();
      this.textarea?.focus();
      return;
    }

    if (handleHeaderFooterNavigationShortcut.call(this, e)) return;

    // 수정자에 별도 의미가 없는 방향키 → 머리말/꼬리말 내 시각 이동.
    // Shift는 현재 위치를 HF anchor로 고정해 범위를 확장한다.
    if (
      e.key === 'ArrowLeft'
      || e.key === 'ArrowRight'
      || e.key === 'ArrowUp'
      || e.key === 'ArrowDown'
    ) {
      e.preventDefault();
      if (e.shiftKey) this.cursor.setHfAnchor();
      else this.cursor.clearSelection();
      if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
        this.cursor.moveHorizontalInHf(e.key === 'ArrowLeft' ? -1 : 1);
      } else {
        this.cursor.moveVerticalInHf(e.key === 'ArrowUp' ? -1 : 1);
      }
      this.updateCaret();
      return;
    }

    // Shift+Enter → 머리말/꼬리말 내 강제 줄바꿈
    if (e.key === 'Enter' && e.shiftKey) {
      e.preventDefault();
      const isHeader = this.cursor.headerFooterMode === 'header';
      try {
        const target = {
          sectionIdx: this.cursor.hfSectionIdx, isHeader, applyTo: this.cursor.hfApplyTo,
          previewPage: this.cursor.hfPreviewPage,
        };
        const paraIdx = this.cursor.hfParaIdx;
        const charOffset = this.cursor.hfCharOffset;
        this.wasm.insertTextInHeaderFooter(target.sectionIdx, isHeader, target.applyTo, paraIdx, charOffset, '\n');
        this.executeOperation({ kind: 'record', command: new InsertTextInHeaderFooterCommand(target, paraIdx, charOffset, '\n') });
        this.cursor.setHfCursorPosition(paraIdx, charOffset + 1);
        this.afterEdit();
      } catch { /* ignore */ }
      return;
    }

    // Enter → 머리말/꼬리말 내 문단 분할
    if (e.key === 'Enter') {
      e.preventDefault();
      const isHeader = this.cursor.headerFooterMode === 'header';
      try {
        const target = {
          sectionIdx: this.cursor.hfSectionIdx, isHeader, applyTo: this.cursor.hfApplyTo,
          previewPage: this.cursor.hfPreviewPage,
        };
        const paraIdx = this.cursor.hfParaIdx;
        const charOffset = this.cursor.hfCharOffset;
        const result = JSON.parse(this.wasm.splitParagraphInHeaderFooter(target.sectionIdx, isHeader, target.applyTo, paraIdx, charOffset));
        this.executeOperation({ kind: 'record', command: new SplitParagraphInHeaderFooterCommand(target, paraIdx, charOffset, result.hfParaIndex) });
        this.cursor.setHfCursorPosition(result.hfParaIndex, 0);
        this.afterEdit();
      } catch { /* ignore */ }
      return;
    }

    // Backspace / Delete는 handleBackspace/handleDelete에서 처리
    if (e.key === 'Backspace' || e.key === 'Delete') {
      e.preventDefault();
      if (this.getNonEmptyHeaderFooterSelection()) {
        this.deleteSelection();
        return;
      }
      const pos = this.cursor.getPosition();
      if (e.key === 'Backspace') {
        this.handleBackspace(pos, false);
      } else {
        this.handleDelete(pos, false);
      }
      return;
    }

    // 기타 키 (문자 입력)는 기본 처리로 전달 (textarea의 input 이벤트로 처리)
    return;
  }

  // ─── 각주 편집 모드 키보드 처리 ──────────────────────────
  if (this.cursor.isInFootnote()) {
    if (dispatchSubmodeGlobalShortcut.call(this, e)) return;

    // Shift+Esc 또는 Escape → 주석 편집 모드 탈출
    if (e.key === 'Escape') {
      e.preventDefault();
      this.cursor.exitFootnoteMode();
      this.eventBus.emit('footnoteModeChanged', false);
      this.afterEdit();
      this.textarea?.focus();
      return;
    }

    // 방향키 → 각주 내 이동
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault();
      const delta = e.key === 'ArrowLeft' ? -1 : 1;
      this.cursor.moveHorizontalInFn(delta);
      this.updateCaret();
      return;
    }

    // Home/End → 각주 내 줄 처음·끝. 머리말/꼬리말과 같은 이유로 여기서 처리한다.
    if ((e.key === 'Home' || e.key === 'End') && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      this.cursor.moveToParagraphEdgeInFn(e.key === 'Home' ? -1 : 1);
      this.updateCaret();
      return;
    }

    // Enter → 각주 내 문단 분할
    if (e.key === 'Enter') {
      e.preventDefault();
      try {
        const target = { sectionIdx: this.cursor.fnSectionIdx, paraIdx: this.cursor.fnParaIdx, controlIdx: this.cursor.fnControlIdx, footnoteIndex: this.cursor.fnFootnoteIndex, pageNum: this.cursor.fnPageNum };
        const innerParaIdx = this.cursor.fnInnerParaIdx;
        const charOffset = this.cursor.fnCharOffset;
        const result = this.wasm.splitParagraphInFootnote(target.sectionIdx, target.paraIdx, target.controlIdx, innerParaIdx, charOffset);
        this.executeOperation({ kind: 'record', command: new SplitParagraphInFootnoteCommand(target, innerParaIdx, charOffset, result.fnParaIndex) });
        this.cursor.setFnCursorPosition(result.fnParaIndex, 0);
        this.afterEdit();
      } catch { /* ignore */ }
      return;
    }

    // Backspace / Delete
    if (e.key === 'Backspace' || e.key === 'Delete') {
      e.preventDefault();
      const target = { sectionIdx: this.cursor.fnSectionIdx, paraIdx: this.cursor.fnParaIdx, controlIdx: this.cursor.fnControlIdx, footnoteIndex: this.cursor.fnFootnoteIndex, pageNum: this.cursor.fnPageNum };
      const innerParaIdx = this.cursor.fnInnerParaIdx;
      const fnOff = this.cursor.fnCharOffset;
      if (e.key === 'Backspace') {
        if (fnOff > 0) {
          try {
            // [Task #2337] 삭제 텍스트를 반환에서 확보해 역연산 기록. Backspace → undo 후 커서 fnOff.
            const res = this.wasm.deleteTextInFootnote(target.sectionIdx, target.paraIdx, target.controlIdx, innerParaIdx, fnOff - 1, 1);
            this.executeOperation({ kind: 'record', command: new DeleteTextInFootnoteCommand(target, innerParaIdx, fnOff - 1, res.deletedText ?? '', fnOff) });
            this.cursor.setFnCursorPosition(innerParaIdx, fnOff - 1);
            this.afterEdit();
          } catch { /* ignore */ }
        } else if (innerParaIdx > 0) {
          // 문단 시작에서 Backspace → 이전 문단과 병합. 병합 전 커서 (innerParaIdx, 0).
          try {
            const result = this.wasm.mergeParagraphInFootnote(target.sectionIdx, target.paraIdx, target.controlIdx, innerParaIdx);
            this.executeOperation({ kind: 'record', command: new MergeParagraphInFootnoteCommand(target, innerParaIdx, result.fnParaIndex, result.charOffset, innerParaIdx, 0, result.removedParaMeta) });
            this.cursor.setFnCursorPosition(result.fnParaIndex, result.charOffset);
            this.afterEdit();
          } catch { /* ignore */ }
        }
      } else {
        // Delete(forward): 커서는 fnOff 유지 → undo 후에도 fnOff.
        try {
          const res = this.wasm.deleteTextInFootnote(target.sectionIdx, target.paraIdx, target.controlIdx, innerParaIdx, fnOff, 1);
          // 문단 끝(삭제 대상 없음)에서는 clamp 로 실삭제 0 → 유령 undo 엔트리를 만들지
          // 않도록 실제로 삭제됐을 때만 기록한다(HF Delete 의 charCount 가드와 동형).
          if (res.deletedText) {
            this.executeOperation({ kind: 'record', command: new DeleteTextInFootnoteCommand(target, innerParaIdx, fnOff, res.deletedText, fnOff) });
          }
          this.afterEdit();
        } catch { /* ignore */ }
      }
      return;
    }

    // 기타 키 (문자 입력)는 textarea의 input 이벤트로 처리
    return;
  }

  // ─── F5 블록 선택 모드 진입/해제 ────────────────────────────────
  if (e.key === 'F5') {
    e.preventDefault();
    if (this.cursor.isInCell() && !this.cursor.isInTextBox()) {
      if (this.cursor.isInCellSelectionMode()) {
        this.cursor.advanceCellSelectionPhase();
        this.updateCellSelection();
      } else {
        if (this.cursor.enterCellSelectionMode()) {
          // 한/글 Shift+F5 — 현재 칸을 잡고 방향키로 블록을 넓히는 단계로 바로 들어간다.
          if (e.shiftKey) this.cursor.advanceCellSelectionPhase();
          this.caret.hide();
          this.selectionRenderer.clear();
          this.updateCellSelection();
        }
      }
    } else {
      // 본문 블록 선택 모드 (#220)
      if (this.cursor.isInBlockSelectionMode()) {
        this.cursor.exitBlockSelectionMode();
        this.selectionRenderer.clear();
        this.updateCaret();
      } else {
        this.cursor.enterBlockSelectionMode();
        this.updateSelection();
      }
    }
    return;
  }

  // ─── F3 선택 영역 확장 (#220) ──────────────────────────
  if (e.key === 'F3') {
    e.preventDefault();
    if (!this.cursor.isInBlockSelectionMode()) {
      this.cursor.enterBlockSelectionMode();
    }
    this.cursor.expandSelection();
    this.updateSelection();
    return;
  }

  // ─── 그림/글상자 객체 선택 모드 중 키 처리 ──────────────────────────
  if (this.cursor.isInPictureObjectSelection()) {
    if (e.key === 'Escape') {
      e.preventDefault();
      this.cursor.returnToSelectedObjectOwner();
      this.pictureObjectRenderer?.clear();
      this.eventBus.emit('picture-object-selection-changed', false);
      this.updateCaret();
      return;
    }
    // Enter → 글상자 내부 텍스트 편집 진입
    if (e.key === 'Enter') {
      const ref = this.cursor.getSelectedPictureRef();
      if (ref && ref.type === 'shape') {
        e.preventDefault();
        this.cursor.exitPictureObjectSelection();
        this.pictureObjectRenderer?.clear();
        this.eventBus.emit('picture-object-selection-changed', false);
        this.enterTextboxEditing(ref.sec, ref.ppi, ref.ci);
        return;
      }
    }
    if (e.key === 'Delete' || e.key === 'Backspace') {
      e.preventDefault();
      this.dispatcher?.dispatch('edit:delete');
      return;
    }
    // Ctrl+C/X는 메뉴·컨텍스트 메뉴와 같은 edit command로 실행한다.
    if ((e.ctrlKey || e.metaKey) && e.key === 'c') {
      e.preventDefault();
      this.dispatcher?.dispatch('edit:copy');
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key === 'x') {
      e.preventDefault();
      this.dispatcher?.dispatch('edit:cut');
      return;
    }
    // Ctrl+V → 개체 선택 해제 후 붙여넣기 (paste 이벤트로 처리)
    if ((e.ctrlKey || e.metaKey) && e.key === 'v') {
      this.cursor.moveOutOfSelectedPicture();
      this.pictureObjectRenderer?.clear();
      this.eventBus.emit('picture-object-selection-changed', false);
      // paste 이벤트에서 처리되도록 폴스루 (preventDefault 하지 않음)
      return;
    }
    // 방향키 → 개체 위치 이동, Shift+방향키 → 개체 크기 조절 (#1231 한컴 정합)
    if (e.key === 'ArrowUp' || e.key === 'ArrowDown' ||
        e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault();
      const arrow = e.key as 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight';
      if (e.shiftKey) {
        this.resizeSelectedPicture(arrow);
      } else {
        this.moveSelectedPicture(arrow);
      }
      return;
    }
    // Shift/Ctrl/Alt/Meta 키만 누름 → 무시
    if (['Shift', 'Control', 'Alt', 'Meta'].includes(e.key)) return;
    // [#3682] 개체 선택 상태를 요구하는 커맨드(예: 'P' 개체 속성)를 먼저 시도한다.
    // 아래 폴스루는 선택을 해제하므로, 그 뒤 일반 단축키 경로에 도달할 때는 이미
    // canExecute(inPictureObjectSelection) 가 거짓이 되어 영영 실행되지 않았다
    // — 차트뿐 아니라 그림·도형 공통으로 개체 속성이 열리지 않던 원인.
    {
      const cmdId = matchShortcut(e, defaultShortcuts);
      if (cmdId && this.dispatcher?.isEnabled?.(cmdId)) {
        e.preventDefault();
        this.dispatcher.dispatch(cmdId);
        return;
      }
    }
    // 기타 키 → 개체 선택 해제 후 일반 처리로 폴스루
    this.exitPictureObjectSelectionIfNeeded();
  }

  // ─── 표 객체 선택 모드 중 키 처리 ──────────────────────────
  if (this.cursor.isInTableObjectSelection()) {
    if (e.key === 'Escape') {
      e.preventDefault();
      // 표 객체 선택 → 표 밖으로 커서 이동
      this.cursor.moveOutOfSelectedTable();
      this.eventBus.emit('table-object-selection-changed', false);
      this.updateCaret();
      // [Task #394] 셀 진입 자동 ON 로직 비활성화 — input-handler.ts 의 코멘트 참고.
      // this.checkTransparentBordersTransition();
      return;
    }
    if (e.key === 'Enter') {
      e.preventDefault();
      // 표 객체 선택 → 셀 편집 복귀
      this.cursor.exitTableObjectSelection();
      this.eventBus.emit('table-object-selection-changed', false);
      this.updateCaret();
      return;
    }
    if (e.key === 'Delete' || e.key === 'Backspace') {
      e.preventDefault();
      this.dispatcher?.dispatch('edit:delete');
      return;
    }
    // Ctrl+C/X는 그림 선택과 마찬가지로 canonical edit command를 사용한다.
    if ((e.ctrlKey || e.metaKey) && e.key === 'c') {
      e.preventDefault();
      this.dispatcher?.dispatch('edit:copy');
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key === 'x') {
      e.preventDefault();
      this.dispatcher?.dispatch('edit:cut');
      return;
    }
    // Ctrl+V → 표 선택 해제 후 붙여넣기 (paste 이벤트로 위임)
    if ((e.ctrlKey || e.metaKey) && e.key === 'v') {
      this.cursor.moveOutOfSelectedTable();
      this.eventBus.emit('table-object-selection-changed', false);
      return;
    }
    // 방향키 → 표 위치 이동
    if (e.key === 'ArrowUp' || e.key === 'ArrowDown' ||
        e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault();
      this.moveSelectedTable(e.key as 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight');
      return;
    }
    // 수정자 키만 누른 경우 무시
    if (e.key === 'Shift' || e.key === 'Control' || e.key === 'Alt' || e.key === 'Meta') return;
    // 그 외 키 → 표 객체 선택 해제 후 기본 키 처리
    this.cursor.exitTableObjectSelection();
    this.eventBus.emit('table-object-selection-changed', false);
    // fall through
  }

  // ─── 본문 블록 선택 모드 해제 (#220) ──────────────────────
  if (this.cursor.isInBlockSelectionMode() && e.key === 'Escape') {
    e.preventDefault();
    this.cursor.exitBlockSelectionMode();
    this.selectionRenderer.clear();
    this.updateCaret();
    return;
  }

  // ─── 셀 선택 모드 중 키 처리 ────────────────────────────
  if (this.cursor.isInCellSelectionMode()) {
    if (e.key === 'Escape') {
      e.preventDefault();
      // F5 셀 선택 모드 → 마지막 선택 셀의 편집 상태
      this.cursor.exitCellSelectionMode();
      this.cellSelectionRenderer?.clear();
      // 한/글 Shift+Esc — 블록 상태에서도 표를 빠져나간다.
      if (e.shiftKey) exitTableByShiftEsc.call(this);
      this.updateCaret();
      return;
    }

    // [Task #6741] 되돌리기/다시실행은 블록을 놓지 않고 통과시킨다. 히스토리 점프가
    // 파생 상태를 해제하면(#2339) undo 쪽은 커맨드가 실어 둔 셀 블록으로 다시 세워진다.
    if (dispatchCellBlockGlobalShortcut.call(this, e)) return;

    // [Task #6741] 선택한 칸들의 내용을 한 번에 지우고 블록을 유지한다 — 한컴과 같다.
    // 종전에는 아래 "그 외 키"로 떨어져 블록이 풀리고 캐럿에서 한 글자만 지워졌다.
    if ((e.key === 'Delete' || e.key === 'Backspace') && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      if (!this.cursor.isProtectedCellSelectionMode()) {
        this.clearSelectedCellBlock();
        this.updateCellSelection();
      }
      return;
    }
    if ((e.key === 'Backspace' || e.key === 'Delete') && e.metaKey && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      this.dispatcher?.dispatch('edit:delete');
      return;
    }
    // 한/글 셀 블록 F7 칸 전체 / F8 줄 전체 블록
    if ((e.key === 'F7' || e.key === 'F8') && !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey) {
      e.preventDefault();
      selectCellBlockLine.call(this, e.key === 'F7' ? 'col' : 'row');
      return;
    }
    // 한/글 셀 블록 Shift+방향키: 현재 셀(블록) 크기만, Alt+방향키: 표 크기를 고정한 채
    // 줄/칸 전체 크기를 바꾼다. 표 끝 칸의 Shift 는 표 크기가 바뀌는 Ctrl 동작으로 대신한다.
    if (ARROW_KEYS.has(e.key) && !e.ctrlKey && !e.metaKey && e.shiftKey !== e.altKey
      && this.cursor.getCellSelectionPhase() !== 3) {
      e.preventDefault();
      const key = e.key as ResizeArrowKey;
      if (!moveCellBlockEdge.call(this, key, e.shiftKey ? 'cell' : 'line') && e.shiftKey) {
        this.resizeCellByKeyboard(key);
      }
      return;
    }
    // PageUp/PageDown/Home/End: 첫/마지막 줄·칸으로 블록을 옮기거나(확장 단계는) 넓힌다.
    if (!e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey && jumpCellBlock.call(this, e.key)) {
      e.preventDefault();
      return;
    }
    // Enter: 블록을 풀고 현재 셀 편집으로 돌아간다(문단을 나누지 않는다).
    if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey) {
      e.preventDefault();
      this.cursor.exitCellSelectionMode();
      this.cellSelectionRenderer?.clear();
      this.updateCaret();
      return;
    }
    const cellArrowAction = getCellSelectionArrowAction(e);
    if (cellArrowAction === 'resize') {
      e.preventDefault();
      const phase = this.cursor.getCellSelectionPhase();
      if (phase === 3) {
        // phase 3: 전체 표 비율 리사이즈 (모든 셀에 동일 delta)
        this.resizeTableProportional(e.key as 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight');
      } else {
        // phase 1, 2: 선택 칸/줄 전체 크기 조절
        this.resizeCellByKeyboard(e.key as 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight');
      }
      return;
    }
    if (cellArrowAction === 'navigate') {
      e.preventDefault();
      const dr = e.key === 'ArrowUp' ? -1 : e.key === 'ArrowDown' ? 1 : 0;
      const dc = e.key === 'ArrowLeft' ? -1 : e.key === 'ArrowRight' ? 1 : 0;
      const phase = this.cursor.getCellSelectionPhase();
      if (phase === 2) {
        // phase 2: 범위 확장 (anchor 고정, focus만 이동)
        this.cursor.expandCellSelection(dr, dc);
      } else if (phase === 3) {
        // phase 3: 전체 선택 상태에서 방향키 → 무시 (Ctrl+방향키는 위에서 리사이즈 처리)
      } else {
        // phase 1: 단일 셀 이동
        this.cursor.moveCellSelection(dr, dc);
        // 문서 입력 위치는 CursorState가 새 셀로 갱신하지만, F5 셀 선택 중에는
        // 한컴처럼 텍스트 캐럿을 노출하지 않는다.
        this.caret.hide();
      }
      this.updateCellSelection();
      return;
    }
    // M/S 셀 명령은 한글 IME의 Process/물리 code를 보존하기 위해 조기 resolver가 소유한다.
    if (e.altKey && !e.ctrlKey && !e.metaKey) {
      const cmdId = matchShortcut(e, defaultShortcuts);
      if (cmdId === 'edit:format-copy') {
        e.preventDefault();
        this.dispatcher?.dispatch(cmdId);
        return;
      }
    }
    if (this.cursor.isProtectedCellSelectionMode()) {
      e.preventDefault();
      this.textarea.focus();
      return;
    }
    // 수정자 키(Shift/Ctrl/Alt/Meta)만 누른 경우 무시
    if (e.key === 'Shift' || e.key === 'Control' || e.key === 'Alt' || e.key === 'Meta') {
      return;
    }
    // 그 외 키 → 셀 선택 모드 종료 후 기존 처리로 넘김
    this.cursor.exitCellSelectionMode();
    this.cellSelectionRenderer?.clear();
    this.updateCaret();
    // fall through: 아래 기존 키 처리 계속 진행
  }

  // 한/글 셀 안 Ctrl+Alt+방향키 — 현재 셀 크기 조절.
  if (ARROW_KEYS.has(e.key) && e.ctrlKey && e.altKey && !e.shiftKey && !e.metaKey
    && isEditingTableCell.call(this) && resizeCurrentCellByKeyboard.call(this, e.key as ResizeArrowKey)) {
    e.preventDefault();
    return;
  }
  if (moveTableCellByAltArrow.call(this, e)) return;
  if (handleNavigationShortcut.call(this, e)) return;

  // Ctrl/Meta 조합 처리 (Ctrl+Enter, Ctrl+C 등 모두 shortcut-map.ts에서 정의)
  if (e.ctrlKey || e.metaKey) {
    this.handleCtrlKey(e);
    return;
  }

  // Alt 조합 단축키 처리
  // - Alt+Backspace → 이전 단어 삭제 (아래 Backspace/Delete case)
  // - Alt+Delete → 표 안 영역은 'table:delete-row-col' 대화상자,
  //                표 외 영역 영역 다음 단어 삭제 (아래 Backspace/Delete case)
  const isAltWordKey = e.altKey && (
    e.key === 'Backspace' ||
    (e.key === 'Delete' && !this.cursor.isInCell())
  );
  if (e.altKey && !isAltWordKey && this.dispatcher) {
    // Alt+V → Chord 대기 (보기 메뉴 단축키, 한컴 Alt+V,T 계승)
    if ((e.key === 'v' || e.key === 'V' || e.key === 'ㅍ') && !e.shiftKey && !e.ctrlKey) {
      e.preventDefault();
      this._pendingChordV = true;
      return;
    }
    const cmdId = matchShortcut(e, defaultShortcuts);
    if (cmdId) {
      e.preventDefault();
      this.dispatcher.dispatch(cmdId);
      return;
    }
  }

  // ─── Esc: 가장 안쪽 컨테이너부터 escape ──
  //  - 글상자 안 표 셀 → 표 객체 선택 (안 표가 가장 안쪽)
  //  - 글상자 안 (안 표 외 위치) → 글상자 객체 선택
  //  - 본문 표 셀 → 표 객체 선택
  //  한컴 UX 정합 (`feedback_visual_judgment_authority`).
  if (e.key === 'Escape') {
    e.preventDefault();
    const inCell = this.cursor.isInCell();
    const inTextBox = this.cursor.isInTextBox();
    // 한/글 Shift+Esc 표 빠져나가기 — 표를 고르지 않고 바로 표 다음 위치로 캐럿을 옮긴다.
    if (e.shiftKey && inCell && (!inTextBox || this.cursor.nestingDepth() >= 2)) {
      exitTableByShiftEsc.call(this);
      this.updateCaret();
      return;
    }
    const nestingDepth = this.cursor.nestingDepth();
    // [Task #919] 글상자 안 표 셀 (cellPath.length >= 2 + isTextBox) → 표 객체 선택.
    // enterTableObjectSelection 이 가장 안쪽 셀 (innermost) 의 표를 선택.
    const inNestedTableInTextBox = inTextBox && nestingDepth >= 2;
    if (inNestedTableInTextBox) {
      // 글상자 안 표 → 표 객체 선택 (가장 안쪽)
      const entered = this.cursor.enterTableObjectSelection();
      if (entered) {
        this.caret.hide();
        this.selectionRenderer.clear();
        // event subscriber가 선택 외곽선을 한 번 렌더링한다. 여기서 직접 호출하면
        // 다중 페이지 bbox 조회가 키다운 한 번에 중복 실행된다 (#4252).
        this.eventBus.emit('table-object-selection-changed', true);
      }
    } else if (inTextBox) {
      // 글상자 편집 (안 표 외 영역) → 글상자 객체 선택
      const pos = this.cursor.getPosition();
      const sec = pos.sectionIndex;
      const ppi = pos.parentParaIndex!;
      const ci = pos.controlIndex!;
      // 컨트롤 타입 판별: getPictureProperties 성공 → image, 아니면 shape
      let objType: 'image' | 'shape' = 'shape';
      try { this.wasm.getPictureProperties(sec, ppi, ci); objType = 'image'; } catch { /* shape */ }
      this.cursor.clearSelection();
      this.cursor.enterPictureObjectSelectionDirect(sec, ppi, ci, objType);
      this.caret.hide();
      this.selectionRenderer.clear();
      this.renderPictureObjectSelection();
      this.eventBus.emit('picture-object-selection-changed', true);
    } else if (inCell) {
      // 본문 셀 편집 모드 → 표 객체 선택
      const entered = this.cursor.enterTableObjectSelection();
      if (entered) {
        this.caret.hide();
        this.selectionRenderer.clear();
        // event subscriber가 선택 외곽선을 한 번 렌더링한다 (#4252).
        this.eventBus.emit('table-object-selection-changed', true);
      }
    }
    return;
  }

  // F11은 onF11Intercept(capture)에서 handleF11()로 직접 호출됨

  const pos = this.cursor.getPosition();
  const inCell = this.cursor.isInCell();

  switch (e.key) {
    case 'Backspace':
    case 'Delete': {
      e.preventDefault();
      if (this.isFormMode?.() && e.altKey) return;
      if (this.cursor.hasSelection()) {
        this.deleteSelection();
      } else if (e.altKey) {
        // Alt/Option+Backspace/Delete: 단어 삭제 (macOS standard)
        this.cursor.setAnchor();
        this.cursor.moveToWordBoundary(e.key === 'Backspace' ? -1 : 1);
        if (this.cursor.hasSelection()) this.deleteSelection();
      } else if (e.key === 'Backspace') {
        this.handleBackspace(pos, inCell);
      } else {
        this.handleDelete(pos, inCell);
      }
      break;
    }
    case 'Enter': {
      e.preventDefault();
      if (this.isFormMode?.()) return;
      if (this.cursor.hasSelection()) this.deleteSelection();
      if (e.shiftKey) {
        // Shift+Enter: 강제 줄바꿈 (문단 유지, 줄만 바꿈)
        this.executeOperation({ kind: 'command', command: new InsertLineBreakCommand(this.cursor.getPosition()) });
      } else if (inCell) {
        try {
          // [#4031] 성공한 split은 IMMEDIATE_TEXT_MUTATION_EFFECTS를 선언해
          // executeOperation의 effects 경로가 pending 해소·runner 취소·geometry
          // invalidation(완료 소유)을 수행한다.
          this.executeOperation({ kind: 'command', command: new SplitParagraphInCellCommand(this.cursor.getPosition()) });
        } catch (err) {
          // [#4031] structural command 실패 — 기존 full-flush barrier로 fail-closed 복귀.
          if (committedCellEnterSplit) this.flushDeferredPaginationIfNeeded('cell-enter-split-fallback', false);
          throw err;
        }
      } else {
        this.executeOperation({ kind: 'command', command: new SplitParagraphCommand(this.cursor.getPosition()) });
      }
      break;
    }
    case 'ArrowLeft':
    case 'ArrowRight':
    case 'ArrowUp':
    case 'ArrowDown': {
      e.preventDefault();
      const vertical = this.cursor.isInVerticalCell();
      // 세로쓰기 셀: ↑↓=글자이동(horizontal), ←→=줄이동(vertical)
      // 가로쓰기:    ←→=글자이동(horizontal), ↑↓=줄이동(vertical)
      let moveH: number | null = null;
      let moveV: number | null = null;
      if (e.key === 'ArrowLeft') {
        if (vertical) moveV = -1; else moveH = -1;
      } else if (e.key === 'ArrowRight') {
        if (vertical) moveV = 1; else moveH = 1;
      } else if (e.key === 'ArrowUp') {
        if (vertical) moveH = -1; else moveV = -1;
      } else { // ArrowDown
        if (vertical) moveH = 1; else moveV = 1;
      }
      if (e.shiftKey) {
        this.cursor.setAnchor();
      } else {
        this.cursor.clearSelection();
      }
      if (!e.shiftKey && moveH === 1 && this.tryEnterExitedFieldStart?.()) {
        this.updateCaret();
        break;
      }
      if (!e.shiftKey && moveH === -1 && this.tryEnterExitedFieldEnd?.()) {
        this.updateCaret();
        break;
      }
      if (!e.shiftKey && moveH === -1 && this.tryExitCurrentFieldStart?.()) {
        this.updateCaret();
        break;
      }
      if (!e.shiftKey && moveH === 1 && this.tryExitCurrentFieldEnd?.()) {
        this.updateCaret();
        break;
      }
      if (moveH !== null) this.cursor.moveHorizontal(moveH);
      if (moveV !== null) this.cursor.moveVertical(moveV);
      this.updateCaret();
      if (e.shiftKey) this.updateSelection();
      break;
    }
    case 'Home': {
      e.preventDefault();
      if (e.shiftKey) {
        this.cursor.setAnchor();
        this.cursor.moveToLineStart();
      } else {
        this.cursor.clearSelection();
        this.cursor.moveToLineStart();
      }
      this.markCurrentFieldStartOutside?.();
      this.updateCaret();
      if (e.shiftKey) this.updateSelection();
      break;
    }
    case 'End': {
      e.preventDefault();
      if (e.shiftKey) {
        this.cursor.setAnchor();
        this.cursor.moveToLineEnd();
      } else {
        this.cursor.clearSelection();
        this.cursor.moveToLineEnd();
      }
      this.markCurrentFieldEndOutside?.();
      this.updateCaret();
      if (e.shiftKey) this.updateSelection();
      break;
    }
    case 'Tab': {
      e.preventDefault();
      if (this.isFormMode?.()) {
        this.moveToAdjacentFormField?.(e.shiftKey ? -1 : 1);
        return;
      }
      if (this.cursor.isInCell() && !this.cursor.isInTextBox()) {
        if (e.shiftKey) {
          this.cursor.moveToCellPrev();
        } else if (insertRowAfterLastTableCellByTab.call(this)) {
          // 마지막 셀 Tab은 한컴처럼 새 줄을 자동 추가하고 새 줄 첫 셀로 이동한다.
        } else {
          this.cursor.moveToCellNext();
        }
        this.updateCaret();
        break;
      }
      if (e.shiftKey) {
        this.applyHangingIndentAtCursor();
        break;
      }
      // 탭 문자 삽입 (본문·글상자 공통)
      this.executeOperation({ kind: 'command', command: new InsertTabCommand(this.cursor.getPosition()) });
      break;
    }
    case 'Insert': {
      e.preventDefault();
      this.insertMode = !this.insertMode;
      this.eventBus.emit('insert-mode-changed', this.insertMode);
      break;
    }
    default: {
      // Function 키(F1~F12) 등 Ctrl 없는 단축키 처리
      if (this.dispatcher) {
        const cmdId = matchShortcut(e, defaultShortcuts);
        if (cmdId) {
          // 실행된 키만 삼킨다. modifier 없는 글자 단축키('P' 개체 속성, #3682)는 개체 선택
          // 상태에서만 실행되는데, 무조건 preventDefault 하면 **본문 타이핑의 'p'/'ㅔ' 가
          // 문서에 들어가지 못한다** — canExecute 는 실행을 막을 뿐 키 소비를 막지 못한다.
          // 비활성·차단으로 실행되지 않았으면 키를 그대로 흘려보내 글자로 입력되게 한다.
          const result = this.dispatcher.dispatchWithResult(cmdId);
          if (result.ok || result.reason === 'threw') e.preventDefault();
        }
      }
      break;
    }
  }
}

export function handleCtrlKey(this: any, e: KeyboardEvent): void {
  // Ctrl+/ → 커맨드 팔레트 열기
  if (e.key === '/' && !e.shiftKey && !e.altKey) {
    e.preventDefault();
    this.commandPalette?.open();
    return;
  }

  // 표 칸 안 한/글 Ctrl+Enter / Ctrl+Backspace / Ctrl+Tab
  if (dispatchTableCellCtrlShortcut.call(this, e)) return;

  // 커맨드 시스템 경유 단축키 처리
  if (this.dispatcher) {
    const cmdId = matchShortcut(e, defaultShortcuts);
    if (cmdId) {
      e.preventDefault();
      this.dispatcher.dispatch(cmdId);
      return;
    }
  }

  // ─── 코드 단축키 1번째 키 (Ctrl+K / Ctrl+M) ───
  if ((e.key === 'k' || e.key === 'K' || e.key === 'ㅏ') && !e.shiftKey && !e.altKey) {
    e.preventDefault();
    this._pendingChordK = true;
    return;
  }
  // [PR #786 후속] Ctrl+N 영역 영역 Chrome reserved shortcut (새 창) 영역 영역 JS 차단 불가
  // 영역 영역 Ctrl+M 영역 영역 chord 1번째 키 영역 영역 변경.
  if ((e.key === 'm' || e.key === 'M' || e.key === 'ㅡ') && !e.shiftKey && !e.altKey) {
    e.preventDefault();
    this._pendingChordM = true;
    return;
  }
  if ((e.key === 'g' || e.key === 'G' || e.key === 'ㅎ') && !e.shiftKey && !e.altKey) {
    e.preventDefault();
    this._pendingChordG = true;
    return;
  }
  // 한컴 원래 Ctrl+N,? / Ctrl+Q,? 코드 단축키
  if (startHancomChord.call(this, e)) return;

  // 커맨드 시스템에 없는 직접 처리 (Ctrl/Cmd+Backspace, Ctrl+Home/End, Ctrl/Cmd+Arrow 등)
  switch (e.key.toLowerCase()) {
    case 'backspace': {
      e.preventDefault();
      if (this.isFormMode?.()) return;
      if (this.cursor.hasSelection()) {
        this.deleteSelection();
      } else if (e.metaKey && !e.ctrlKey) {
        // Cmd+Backspace (macOS): 줄 시작까지 삭제
        this.cursor.setAnchor();
        this.cursor.moveToLineStart();
        if (this.cursor.hasSelection()) this.deleteSelection();
      } else {
        // Ctrl+Backspace (Win/Linux): 이전 단어 경계까지 삭제
        this.cursor.setAnchor();
        this.cursor.moveToWordBoundary(-1);
        if (this.cursor.hasSelection()) this.deleteSelection();
      }
      break;
    }
    case 'delete': {
      if (!e.ctrlKey) break;
      e.preventDefault();
      if (this.isFormMode?.()) return;
      if (this.cursor.hasSelection()) {
        this.deleteSelection();
      } else {
        // Ctrl+Delete (Win/Linux): 다음 단어 경계까지 삭제
        this.cursor.setAnchor();
        this.cursor.moveToWordBoundary(1);
        if (this.cursor.hasSelection()) this.deleteSelection();
      }
      break;
    }
    case 'home': {
      e.preventDefault();
      if (e.shiftKey) {
        this.cursor.setAnchor();
        this.cursor.moveToDocumentStart();
      } else {
        this.cursor.clearSelection();
        this.cursor.moveToDocumentStart();
      }
      this.updateCaret();
      snapViewToDocumentEdge.call(this, -1);
      break;
    }
    case 'end': {
      e.preventDefault();
      if (e.shiftKey) {
        this.cursor.setAnchor();
        this.cursor.moveToDocumentEnd();
      } else {
        this.cursor.clearSelection();
        this.cursor.moveToDocumentEnd();
      }
      this.updateCaret();
      snapViewToDocumentEdge.call(this, 1);
      break;
    }
    case 'arrowleft': {
      e.preventDefault();
      if (e.shiftKey) this.cursor.setAnchor();
      else this.cursor.clearSelection();
      this.cursor.moveToLineStart();
      this.updateCaret();
      break;
    }
    case 'arrowright': {
      e.preventDefault();
      if (e.shiftKey) this.cursor.setAnchor();
      else this.cursor.clearSelection();
      this.cursor.moveToLineEnd();
      this.updateCaret();
      break;
    }
    case 'arrowup': {
      e.preventDefault();
      if (e.shiftKey) this.cursor.setAnchor();
      else this.cursor.clearSelection();
      // [Issue #784 후속] macOS Cmd+↑ = 문서 시작 (macOS 표준).
      // Windows/Linux Ctrl+↑ = 이전 문단 (한컴 표준).
      if (e.metaKey && !e.ctrlKey) {
        this.cursor.moveToDocumentStart();
      } else {
        this.cursor.moveToParagraphBoundary(-1);
      }
      this.updateCaret();
      break;
    }
    case 'arrowdown': {
      e.preventDefault();
      if (e.shiftKey) this.cursor.setAnchor();
      else this.cursor.clearSelection();
      // [Issue #784 후속] macOS Cmd+↓ = 문서 끝 (macOS 표준).
      // Windows/Linux Ctrl+↓ = 다음 문단 (한컴 표준).
      if (e.metaKey && !e.ctrlKey) {
        this.cursor.moveToDocumentEnd();
      } else {
        this.cursor.moveToParagraphBoundary(1);
      }
      this.updateCaret();
      break;
    }
    // 그 외 Ctrl 조합 (줌 등)은 브라우저 기본 동작 허용
  }
}

export function handleSelectAll(this: any): void {
  // ⌘A는 선택 범위만 바꾼다. 캐럿이 범위 끝(문서·셀 끝)으로 가더라도 화면을 그쪽으로
  // 스크롤하지 않는다 — 보던 위치가 문서 맨 아래로 튀는 결함을 막는다.
  if (this.cursor.isInHeaderFooter()) {
    this.cursor.selectAllInHeaderFooter();
    this.updateCaret(true);
    return;
  }

  // 한컴 정합: 셀 블록(F5) 상태의 ⌘A 는 블록을 풀고 캐럿이 있는 셀 내용만 선택한다.
  // 키 경로는 셀 선택 분기의 fallthrough 가 블록을 먼저 해제하지만, 메뉴 등 다른
  // 경로로 들어와도 여기서 블록을 풀어 셀 선택이 되도록 방어적으로 처리한다.
  if (this.cursor.isInCellSelectionMode()) {
    this.cursor.exitCellSelectionMode();
    this.cellSelectionRenderer?.clear();
  }
  // 셀·글상자 안의 ⌘A 는 그 컨테이너 내용만 선택한다 (본문 전체가 아니다).
  if (this.cursor.isInCell()) {
    if (this.cursor.selectAllInCell()) {
      this.updateCaret(true);
      return;
    }
  }

  // anchor를 문서 시작, focus를 문서 끝으로 설정
  // (기존 부분 선택의 anchor가 남지 않도록 먼저 비운다)
  this.cursor.clearSelection();
  this.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 });
  this.cursor.setAnchor();
  this.cursor.moveToDocumentEnd();
  this.updateCaret(true);
}

function copyHeaderFooterSelection(this: any, e: ClipboardEvent): boolean {
  const selection = this.getNonEmptyHeaderFooterSelection();
  if (!selection) return false;
  e.preventDefault();
  if (!e.clipboardData) return false;
  try {
    const result = this.wasm.copySelectionInHeaderFooter(
      selection.start.sectionIdx,
      selection.start.isHeader,
      selection.start.applyTo,
      selection.start.paraIdx,
      selection.start.charOffset,
      selection.end.paraIdx,
      selection.end.charOffset,
    );
    if (result.ok !== true) return false;
    e.clipboardData.setData('text/plain', result.text);
    e.clipboardData.setData(
      'text/html',
      prepareRhwpInternalClipboardHtml(this, '', result.text),
    );
    return true;
  } catch (err) {
    console.warn('[InputHandler] HF 선택 복사 실패:', err);
    return false;
  }
}

export function onCopy(this: any, e: ClipboardEvent): boolean {
  if (!this.active) return false;

  if (this.cursor.isInHeaderFooter() && this.getNonEmptyHeaderFooterSelection()) {
    return copyHeaderFooterSelection.call(this, e);
  }

  // 개체(글상자/그림) 선택 모드 → 개체 복사
  if (this.cursor.isInPictureObjectSelection()) {
    const ref = this.cursor.getSelectedPictureRef();
    if (ref) {
      e.preventDefault();
      if (!e.clipboardData) return false;
      try {
        const cellPathJson = pictureCellPathJson(ref);
        const result = this.wasm.copyControl(ref.sec, ref.ppi, ref.ci, cellPathJson);
        if (JSON.parse(result).ok !== true) return false;
        const text = this.wasm.getClipboardText() || '[그림]';
        let html = '';
        try { html = this.wasm.exportControlHtml(ref.sec, ref.ppi, ref.ci, cellPathJson) || ''; } catch { /* HTML 내보내기 실패는 fallback */ }
        const markedHtml = prepareRhwpInternalClipboardHtml(this, html, text);
        e.clipboardData.setData('text/plain', text);
        e.clipboardData.setData('text/html', markedHtml);
        // 이미지 컨트롤이면 image/png Blob 포함 클립보드 기록
        if (ref.type === 'image') {
          writeImageToClipboard(this.wasm, ref.sec, ref.ppi, ref.ci, text, markedHtml, cellPathJson)
            .catch(() => {});
        }
        return true;
      } catch (err) {
        console.warn('[InputHandler] 개체 복사 실패:', err);
      }
    }
    return false;
  }

  if (!this.cursor.hasSelection()) return false;
  e.preventDefault();
  if (!e.clipboardData) return false;

  const sel = this.cursor.getSelectionOrdered();
  if (!sel) return false;
  const { start, end } = sel;

  try {
    // WASM 내부 클립보드에 복사 (서식 보존)
    let result: string;
    if (isNestedCellPosition(start)) {
      result = this.wasm.copySelectionInCellByPath(
        start.sectionIndex, start.parentParaIndex!, JSON.stringify(start.cellPath),
        cellParaIndexOf(start), start.charOffset,
        cellParaIndexOf(end), end.charOffset,
      );
    } else if (start.parentParaIndex !== undefined) {
      result = this.wasm.copySelectionInCell(
        start.sectionIndex, start.parentParaIndex, start.controlIndex!, start.cellIndex!,
        start.cellParaIndex!, start.charOffset,
        end.cellParaIndex!, end.charOffset,
      );
    } else {
      result = this.wasm.copySelection(
        start.sectionIndex,
        start.paragraphIndex, start.charOffset,
        end.paragraphIndex, end.charOffset,
      );
    }
    if (JSON.parse(result).ok !== true) return false;

    // 시스템 클립보드에 플레인 텍스트 + HTML 설정
    const text = this.wasm.getClipboardText();
    if (e.clipboardData) {
      e.clipboardData.setData('text/plain', text);
      // HTML 내보내기 (표/서식 보존)
      let html = '';
      try {
        if (isNestedCellPosition(start)) {
          html = this.wasm.exportSelectionInCellHtmlByPath(
            start.sectionIndex, start.parentParaIndex!, JSON.stringify(start.cellPath),
            cellParaIndexOf(start), start.charOffset,
            cellParaIndexOf(end), end.charOffset,
          );
        } else if (start.parentParaIndex !== undefined) {
          html = this.wasm.exportSelectionInCellHtml(
            start.sectionIndex, start.parentParaIndex, start.controlIndex!, start.cellIndex!,
            start.cellParaIndex!, start.charOffset,
            end.cellParaIndex!, end.charOffset,
          );
        } else {
          html = this.wasm.exportSelectionHtml(
            start.sectionIndex,
            start.paragraphIndex, start.charOffset,
            end.paragraphIndex, end.charOffset,
          );
        }
      } catch { /* HTML 내보내기 실패는 fallback HTML 사용 */ }
      const markedHtml = prepareRhwpInternalClipboardHtml(this, html, text);
      e.clipboardData.setData('text/html', markedHtml);
    }
    return true;
  } catch (err) {
    console.warn('[InputHandler] 복사 실패:', err);
    return false;
  }
}

export function onCut(this: any, e: ClipboardEvent): void {
  if (!this.active) return;
  if (this.cursor.hasSelection() && this.canDeleteSelectionInFormMode?.() === false) {
    e.preventDefault();
    return;
  }
  if (this.isFormMode?.()) {
    e.preventDefault();
    return;
  }

  if (this.cursor.isInHeaderFooter() && this.getNonEmptyHeaderFooterSelection()) {
    if (copyHeaderFooterSelection.call(this, e)) this.deleteSelection();
    return;
  }

  // 개체 선택 모드 → 개체 잘라내기 (복사 후 삭제)
  if (this.cursor.isInPictureObjectSelection()) {
    const ref = this.cursor.getSelectedPictureRef();
    if (ref) {
      if (!this.onCopy(e)) return;
      this.cursor.moveOutOfSelectedPicture();
      this.pictureObjectRenderer?.clear();
      this.executeOperation({ kind: 'snapshot', operationType: 'cutObject', operation: (wasm: WasmBridge) => {
        deleteSelectedObject(wasm, ref);
        return this.cursor.getPosition();
      }});
      // 알림 수신자가 문서를 교체할 수 있으므로 복사한 문서의 삭제를 먼저 끝낸다.
      this.eventBus.emit('picture-object-selection-changed', false);
    }
    return;
  }

  if (!this.cursor.hasSelection()) return;
  // 복사 실패로 원문을 잃지 않도록 이번 클립보드 기록이 끝난 뒤에만 지운다.
  if (this.onCopy(e)) this.deleteSelection();
}



export function onPaste(this: any, e: ClipboardEvent): void {
  if (!this.active) return;
  e.preventDefault();
  if (this.cursor.hasSelection() && this.canDeleteSelectionInFormMode?.() === false) return;
  if (this.isFormMode?.()) return;

  // 개체/표 선택 모드 해제 후 붙여넣기 진행
  if (this.cursor.isInPictureObjectSelection()) {
    this.cursor.moveOutOfSelectedPicture();
    this.pictureObjectRenderer?.clear();
    this.eventBus.emit('picture-object-selection-changed', false);
  }
  if (this.cursor.isInTableObjectSelection()) {
    this.cursor.moveOutOfSelectedTable();
    this.eventBus.emit('table-object-selection-changed', false);
  }

  // 선택 영역 삭제 여부 캡처 (스냅샷 내부에서 처리)
  const hasSelection = this.cursor.hasSelection();

  const pos = this.cursor.getPosition();
  const clipboardData = e.clipboardData;
  const html = clipboardData?.getData('text/html') || '';
  const text = clipboardData?.getData('text/plain') || '';
  const rtf = clipboardData?.getData('text/rtf') || '';
  // HF는 이번 이슈에서 rich clipboard round-trip을 만들지 않는다. 내부 marker/HTML이
  // 있어도 시스템 plain text를 코어의 원자 범위 primitive로 삽입·치환한다.
  if (this.cursor.isInHeaderFooter()) {
    if (text) {
      this.replaceHeaderFooterSelection(text, {
        operationType: 'pastePlainTextInHeaderFooter',
        allowCollapsed: true,
      });
    }
    return;
  }
  const hasCurrentInternalMarker = hasCurrentRhwpClipboardMarker(this, html);
  const internalClipboardText = this.wasm.getClipboardText?.() || '';
  const hasMatchingInternalControlText =
    this.wasm.clipboardHasControl?.() === true &&
    !!internalClipboardText &&
    text === internalClipboardText;
  const useInternalClipboard =
    this.wasm.hasInternalClipboard() &&
    (!clipboardData || hasCurrentInternalMarker || hasMatchingInternalControlText);

  // 내부 복사 marker가 있으면 내부 클립보드를 사용한다.
  // 이미지 컨트롤은 브라우저가 marker 없는 plain text만 paste 이벤트에 넘기는 경우가 있어
  // 현재 내부 컨트롤의 표시 텍스트와 일치하면 같은 rhwp 복사로 판단한다.
  if (useInternalClipboard) {
    // 컨트롤(개체) 붙여넣기 — 본문에서만 허용
    if (this.wasm.clipboardHasControl() && pos.parentParaIndex === undefined) {
      this.executeOperation({ kind: 'snapshot', operationType: 'pasteControl', operation: (wasm: WasmBridge) => {
        if (hasSelection) this.deleteSelection({ deferRecord: true });
        const p = this.cursor.getPosition();
        const result = wasm.pasteControl(p.sectionIndex, p.paragraphIndex, p.charOffset);
        const parsed = JSON.parse(result);
        if (parsed.ok) {
          const newParaIdx = (parsed.paraIdx ?? p.paragraphIndex) + 1;
          return {
            sectionIndex: p.sectionIndex,
            paragraphIndex: newParaIdx,
            charOffset: 0,
          } as DocumentPosition;
        }
        return p;
      }});
      return;
    }

    // 내부 클립보드 텍스트 붙여넣기 (서식 보존)
    this.executeOperation({ kind: 'snapshot', operationType: 'pasteInternal', operation: (wasm: WasmBridge) => {
      this.pastedFieldEndOutsidePending = false;
      if (hasSelection) this.deleteSelection({ deferRecord: true });
      const p = this.cursor.getPosition();
      let result: string;
      if (isNestedCellPosition(p)) {
        result = wasm.pasteInternalInCellByPath(
          p.sectionIndex, p.parentParaIndex!, JSON.stringify(p.cellPath), p.charOffset,
        );
      } else if (p.parentParaIndex !== undefined) {
        result = wasm.pasteInternalInCell(
          p.sectionIndex, p.parentParaIndex, p.controlIndex!,
          p.cellIndex!, p.cellParaIndex!, p.charOffset,
        );
      } else {
        result = wasm.pasteInternal(p.sectionIndex, p.paragraphIndex, p.charOffset);
      }
      const parsed = JSON.parse(result);
      if (parsed.ok) {
        if (parsed.containsField === true) {
          this.pastedFieldEndOutsidePending = true;
        }
        return positionAfterPasteResult(p, parsed);
      }
      return p;
    }});
    return;
  }

  // 외부 클립보드: 이미지 파일이 있으면 그림으로 삽입
  const items = clipboardData?.items;
  if (items) {
    for (let i = 0; i < items.length; i++) {
      const item = items[i];
      if (item.kind === 'file' && item.type.startsWith('image/')) {
        const file = item.getAsFile();
        if (file) {
          pasteImageFile.call(this, file, hasSelection);
          return;
        }
      }
    }
  }

  // 외부 클립보드: HTML이 있으면 pasteHtml로 표/서식 보존 붙여넣기
  if (html) {
    // 🔴 한글에서 복사한 것이면 **문서 모델**을 먼저 쓴다.
    //
    // 한글은 클립보드 HTML 끝 주석 `[data-hwpjson]` 에 문서 모델 전체를 싣는다(실측 1.08MB).
    // HTML 에는 글꼴 등록·문단모양 정의·쪽 설정·셀 속성이 없어, HTML 만 읽으면 대상 문서의
    // 기본 글꼴로 떨어지고 줄바꿈·쪽수가 어긋난다(표 셀 글자가 행 높이에 잘려 보이던 원인).
    // 실패하면 조용히 종전 HTML 경로로 되돌아간다 — 워드·엑셀·파워포인트에는 이 주석이 없다.
    const model = extractHwpJsonModel(html);
    if (model && pasteHwpJsonModel.call(this, model, hasSelection)) return;
    // 한글은 그림을 HTML 에 file:/// 로만 적고 실제 픽셀은 같은 클립보드의
    // text/rtf 안에 둔다. 그 경우에만 RTF 에서 그림을 꺼내 data URI 로 채운 뒤 붙여넣는다.
    if (needsRtfImageInlining(html, rtf)) {
      void (async () => {
        let merged = html;
        try {
          merged = await inlineOfficeClipboardImages(html, rtf);
        } catch (error) {
          console.warn('[paste] RTF 그림 삽입 실패 — 그림 없이 붙여넣기:', error);
        }
        pasteExternalHtml.call(this, merged, text, hasSelection);
      })();
      return;
    }
    pasteExternalHtml.call(this, liftImagesToBlockLevel(html), text, hasSelection);
    return;
  }

  // 플레인 텍스트 붙여넣기 (fallback — 기존 InsertTextCommand 사용, 정밀 undo 유지)
  pastePlainText.call(this, text, hasSelection);
}


/**
 * 한글 클립보드 HTML 에서 문서 모델 JSON 을 꺼낸다.
 *
 * 형태는 `<!--[data-hwpjson]{ … }-->` 이고, 주석 안이 통째로 JSON 이다.
 * 없으면 한글이 아닌 곳(워드·엑셀·브라우저)에서 온 것이므로 null 을 준다.
 */
export function extractHwpJsonModel(html: string): string | null {
  const marker = html.indexOf('[data-hwpjson]');
  if (marker < 0) return null;
  const start = html.indexOf('{', marker);
  if (start < 0) return null;
  const end = html.indexOf('-->', start);
  const raw = (end < 0 ? html.slice(start) : html.slice(start, end)).trim();
  if (raw.length < 2 || raw[0] !== '{') return null;
  return raw;
}

/**
 * 문서 모델 붙여넣기. 코어가 이 경로를 못 다루면 false 를 돌려
 * 호출한 쪽이 종전 HTML 경로로 되돌아가게 한다.
 */
function pasteHwpJsonModel(this: any, model: string, hasSelection: boolean): boolean {
  let ok = false;
  try {
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'pasteHwpJson',
      operation: (wasm: WasmBridge) => {
        const p = this.cursor.getPosition();
        // 표 칸 안은 아직 HTML 경로가 담당한다(코어에 셀 진입점이 없다).
        if (p.parentParaIndex !== undefined) return undefined;
        if (hasSelection) this.deleteSelection({ deferRecord: true });
        const result = wasm.pasteHwpJson(p.sectionIndex, p.paragraphIndex, p.charOffset, model);
        console.debug('[paste] pasteHwpJson 결과:', String(result).slice(0, 200));
        const parsed = JSON.parse(result);
        if (!parsed.ok) return undefined;
        ok = true;
        return positionAfterPasteResult(p, parsed);
      },
    });
  } catch (error) {
    console.warn('[paste] 문서모델 붙여넣기 실패 — HTML 경로로 되돌아감:', error);
    return false;
  }
  if (!ok) console.debug('[paste] 문서모델 경로 미적용 — HTML 경로로 되돌아감');
  return ok;
}

/** jb: 외부 HTML 붙여넣기 본체 — 코어 정리 → pasteHtml → 실패 시 text/plain 폴백. */
function pasteExternalHtml(this: any, html: string, text: string, hasSelection: boolean): void {
  const htmlForCore = sanitizeOfficeHtmlForCore(html);
  console.debug(`[paste] HTML 붙여넣기 시작: 원본 ${html.length}자 → 정리 ${htmlForCore.length}자, img ${(htmlForCore.match(/<img\b/gi) ?? []).length}개`);
  let htmlPasted = false;
  let selectionConsumed = false;
  try {
    this.executeOperation({ kind: 'snapshot', operationType: 'pasteHtml', operation: (wasm: WasmBridge) => {
      if (hasSelection) {
        this.deleteSelection({ deferRecord: true });
        selectionConsumed = true;
      }
      const p = this.cursor.getPosition();
      let result: string;
      if (isNestedCellPosition(p)) {
        result = wasm.pasteHtmlInCellByPath(
          p.sectionIndex, p.parentParaIndex!, JSON.stringify(p.cellPath), p.charOffset, htmlForCore,
        );
      } else if (p.parentParaIndex !== undefined) {
        result = wasm.pasteHtmlInCell(
          p.sectionIndex, p.parentParaIndex, p.controlIndex!,
          p.cellIndex!, p.cellParaIndex!, p.charOffset, htmlForCore,
        );
      } else {
        result = wasm.pasteHtml(p.sectionIndex, p.paragraphIndex, p.charOffset, htmlForCore);
      }
      const parsed = JSON.parse(result);
      console.debug('[paste] pasteHtml 결과:', String(result).slice(0, 200));
      if (parsed.ok) {
        htmlPasted = true;
        return positionAfterPasteResult(p, parsed);
      }
      console.warn('[paste] HTML 가져오기 거절(ok=false) — 텍스트로 폴백:', parsed.error ?? parsed);
      return p;
    }});
  } catch (error) {
    console.warn('[paste] HTML 붙여넣기 실패 — 텍스트로 폴백:', error);
  }
  if (!htmlPasted && text) {
    pastePlainText.call(this, text, hasSelection && !selectionConsumed);
  }
}

/** 클립보드의 이미지 파일을 커서 위치에 삽입한다. */
async function pasteImageFile(this: any, file: File, hasSelection: boolean): Promise<void> {
  try {
    const data = new Uint8Array(await file.arrayBuffer());
    const ext = (file.type.split('/')[1] || 'png').replace('jpeg', 'jpg');

    // 이미지 크기 측정
    const img = new Image();
    const url = URL.createObjectURL(file);
    try {
      img.src = url;
      await img.decode();
    } finally {
      URL.revokeObjectURL(url);
    }

    // px → HWPUNIT (1px = 75 HWPUNIT at 96 DPI)
    let wHwp = Math.round(img.naturalWidth * 75);
    let hHwp = Math.round(img.naturalHeight * 75);

    // 열 폭 초과 시 비례 축소
    const pos = this.cursor.getPosition();
    try {
      const pageDef = this.wasm.getPageDef(pos.sectionIndex);
      const colWidth = pageDef.width - pageDef.marginLeft - pageDef.marginRight;
      if (wHwp > colWidth) {
        const ratio = colWidth / wHwp;
        wHwp = Math.round(colWidth);
        hHwp = Math.round(hHwp * ratio);
      }
    } catch { /* 페이지 정보 없으면 그대로 */ }

    const natW = img.naturalWidth;
    const natH = img.naturalHeight;

    // 스냅샷으로 삽입 (Undo 지원)
    this.executeOperation({ kind: 'snapshot', operationType: 'pasteImage', operation: (wasm: WasmBridge) => {
      if (hasSelection) this.deleteSelection();
      const p = this.cursor.getPosition();
      // 표 셀 안 paste (#1151): floating picture 분기 — parentParaIndex + cellPath 전달.
      const inCell = (p.cellPath?.length ?? 0) > 0 && p.parentParaIndex !== undefined;
      const paraForCall = inCell ? p.parentParaIndex! : p.paragraphIndex;
      const cellPathJson = inCell ? JSON.stringify(p.cellPath) : '';
      const result = wasm.insertPicture(
        p.sectionIndex, paraForCall, p.charOffset,
        cellPathJson, data, wHwp, hHwp, natW, natH, ext, '',
      );
      if (result.ok) {
        return {
          sectionIndex: p.sectionIndex,
          paragraphIndex: result.paraIdx + 1,
          charOffset: 0,
        } as DocumentPosition;
      }
      return p;
    }});
  } catch (err) {
    console.warn('[InputHandler] 클립보드 이미지 삽입 실패:', err);
  }
}

/** 기존 컨트롤 선택 상태를 모두 해제한다 */
function clearAllControlSelection(self: any): void {
  if (self.cursor.isInTableObjectSelection()) {
    self.cursor.exitTableObjectSelection();
    self.tableObjectRenderer?.clear();
  }
  if (self.cursor.isInPictureObjectSelection()) {
    self.cursor.exitPictureObjectSelection();
    self.pictureObjectRenderer?.clear();
  }
  if (self.cursor.hasSelection()) {
    self.cursor.clearSelection();
  }
}

/** F11: 이전 방향 가장 가까운 컨트롤 선택 */
export function handleF11(this: any): void {
  try {
    // 현재 선택 상태에 따라 검색 시작점 결정
    // - 필드 텍스트 선택 중: anchor(선택 시작점)에서 검색 → 같은 필드 재선택 방지
    // - 표/그림 객체 선택 중: 선택된 컨트롤 위치에서 검색
    // - 그 외: 현재 커서 위치
    let searchSec: number, searchPara: number, searchCharOffset: number;

    if (this.cursor.isInTableObjectSelection()) {
      const ref = this.cursor.getSelectedTableRef();
      searchSec = ref!.sec; searchPara = ref!.ppi; searchCharOffset = 0;
    } else if (this.cursor.isInPictureObjectSelection()) {
      const ref = this.cursor.getSelectedPictureRef();
      searchSec = ref!.sec; searchPara = ref!.ppi;
      // 선택된 도형의 텍스트 위치를 검색 시작점으로 사용
      const ctrlPositions = this.wasm.getControlTextPositions?.(ref!.sec, ref!.ppi);
      searchCharOffset = ctrlPositions?.[ref!.ci] ?? 0;
    } else if (this.cursor.hasSelection()) {
      const sel = this.cursor.getSelection()!;
      searchSec = sel.anchor.sectionIndex;
      searchPara = sel.anchor.paragraphIndex;
      searchCharOffset = sel.anchor.charOffset;
    } else {
      const pos = this.cursor.getPosition();
      searchSec = pos.sectionIndex; searchPara = pos.paragraphIndex; searchCharOffset = pos.charOffset;
    }

    const result = this.wasm.findNearestControlBackward(searchSec, searchPara, searchCharOffset);

    if (result.type === 'none') {
      // 더 이상 이전 컨트롤 없음 → 현재 선택 해제
      // 선택 해제 후 커서를 원래 검색 위치에 두어 다시 F11 시 재선택 가능
      const hadSelection = this.cursor.isInTableObjectSelection()
        || this.cursor.isInPictureObjectSelection()
        || this.cursor.hasSelection();
      clearAllControlSelection(this);
      if (hadSelection) {
        // 커서를 검색 시작 위치의 다음 문단으로 이동 (컨트롤 문단 다음)
        const paraCount = this.wasm.getParagraphCount(searchSec);
        const nextPara = Math.min(searchPara + 1, paraCount - 1);
        try { this.cursor.moveTo({ sectionIndex: searchSec, paragraphIndex: nextPara, charOffset: 0 }); } catch {}
      }
      this.updateCaret();
      return;
    }

    // 새 컨트롤 선택 전 기존 선택 모두 해제
    clearAllControlSelection(this);

    if (result.type === 'table') {
      // 표 전용 문단은 커서를 놓을 수 없으므로 표 다음 문단으로 커서 이동
      const paraCount = this.wasm.getParagraphCount(result.sec);
      const cursorPara = Math.min(result.para + 1, paraCount - 1);
      try { this.cursor.moveTo({ sectionIndex: result.sec, paragraphIndex: cursorPara, charOffset: 0 }); } catch {}
      this.cursor.enterTableObjectSelectionDirect(result.sec, result.para, result.ci);
      this.updateCaret();
      this.renderTableObjectSelection();
    } else if (result.type === 'shape' || result.type === 'picture' || result.type === 'equation') {
      // 개체 문단도 커서 위치 오류 가능 → try/catch
      try { this.cursor.moveTo({ sectionIndex: result.sec, paragraphIndex: result.para, charOffset: 0 }); } catch {}
      // 도형 타입 세분화: 직선은 'line' (2점 핸들용)
      let ctrlType: string = result.type === 'picture' ? 'image'
        : result.type === 'equation' ? 'equation'
        : 'shape';
      if (ctrlType === 'shape') {
        // getPageControlLayout에서 line 타입 확인
        try {
          const pageCount = this.wasm.pageCount;
          for (let p = 0; p < pageCount; p++) {
            const layout = { controls: this.wasm.getPageControlLayout(p).controls.filter(isBodyControl) };
            for (const ctrl of layout.controls) {
              if (ctrl.type === 'line' && ctrl.secIdx === result.sec && ctrl.paraIdx === result.para && ctrl.controlIdx === result.ci) {
                ctrlType = 'line';
                break;
              }
            }
            if (ctrlType === 'line') break;
          }
        } catch { /* ignore */ }
      }
      this.cursor.enterPictureObjectSelectionDirect(
        result.sec, result.para, result.ci, ctrlType as any,
      );
      this.updateCaret();
      this.renderPictureObjectSelection();
    } else if (result.type === 'bookmark') {
      // 책갈피: 해당 위치로 커서 이동
      const charPos = result.charPos ?? 0;
      try { this.cursor.moveTo({ sectionIndex: result.sec, paragraphIndex: result.para, charOffset: charPos }); } catch {}
      this.updateCaret();
      // 책갈피 대화상자를 열어 수정/삭제 가능하게
      this.dispatcher?.dispatch('insert:bookmark');
    } else if (result.type === 'field') {
      // 누름틀: 필드 텍스트 블록 선택 (charPos = 필드의 텍스트 내 위치)
      const fieldPos = { sectionIndex: result.sec, paragraphIndex: result.para, charOffset: result.charPos ?? 0 };
      const fi = this.wasm.getFieldInfoAt(fieldPos);
      if (fi.inField && fi.startCharIdx !== undefined && fi.endCharIdx !== undefined) {
        const startPos = { sectionIndex: result.sec, paragraphIndex: result.para, charOffset: fi.startCharIdx };
        const endPos = { sectionIndex: result.sec, paragraphIndex: result.para, charOffset: fi.endCharIdx };
        // anchor를 끝에, focus(커서)를 시작에 → 캐럿이 입력시작위치에 표시
        this.cursor.moveTo(endPos);
        this.cursor.setAnchor();
        this.cursor.moveTo(startPos);
        this.updateCaret();
        this.eventBus.emit('field-info-changed', {
          fieldId: fi.fieldId, fieldType: fi.fieldType, guideName: fi.guideName,
        });
      }
    }
  } catch (err) {
    console.warn('[F11] error:', err);
  }
}

/** Shift+F11: 순방향(→) 가장 가까운 컨트롤 선택 */
export function handleShiftF11(this: any): void {
  try {
    let searchSec: number, searchPara: number, searchCharOffset: number;

    if (this.cursor.isInTableObjectSelection()) {
      const ref = this.cursor.getSelectedTableRef();
      searchSec = ref!.sec; searchPara = ref!.ppi;
      const ctrlPositions = this.wasm.getControlTextPositions?.(ref!.sec, ref!.ppi);
      searchCharOffset = ctrlPositions?.[ref!.ci] ?? 0;
    } else if (this.cursor.isInPictureObjectSelection()) {
      const ref = this.cursor.getSelectedPictureRef();
      searchSec = ref!.sec; searchPara = ref!.ppi;
      const ctrlPositions = this.wasm.getControlTextPositions?.(ref!.sec, ref!.ppi);
      searchCharOffset = ctrlPositions?.[ref!.ci] ?? 0;
    } else {
      const pos = this.cursor.getPosition();
      searchSec = pos.sectionIndex; searchPara = pos.paragraphIndex; searchCharOffset = pos.charOffset;
    }

    const result = this.wasm.findNearestControlForward(searchSec, searchPara, searchCharOffset);

    if (result.type === 'none') {
      const hadSelection = this.cursor.isInTableObjectSelection()
        || this.cursor.isInPictureObjectSelection();
      clearAllControlSelection(this);
      if (hadSelection) {
        const paraCount = this.wasm.getParagraphCount(searchSec);
        const nextPara = Math.min(searchPara + 1, paraCount - 1);
        try { this.cursor.moveTo({ sectionIndex: searchSec, paragraphIndex: nextPara, charOffset: 0 }); } catch {}
      }
      this.updateCaret();
      return;
    }

    clearAllControlSelection(this);

    if (result.type === 'table') {
      const paraCount = this.wasm.getParagraphCount(result.sec);
      const cursorPara = Math.min(result.para + 1, paraCount - 1);
      try { this.cursor.moveTo({ sectionIndex: result.sec, paragraphIndex: cursorPara, charOffset: 0 }); } catch {}
      this.cursor.enterTableObjectSelectionDirect(result.sec, result.para, result.ci);
      this.updateCaret();
      this.renderTableObjectSelection();
    } else if (result.type === 'shape' || result.type === 'picture' || result.type === 'equation') {
      try { this.cursor.moveTo({ sectionIndex: result.sec, paragraphIndex: result.para, charOffset: 0 }); } catch {}
      let ctrlType: string = result.type === 'picture' ? 'image'
        : result.type === 'equation' ? 'equation'
        : 'shape';
      if (ctrlType === 'shape') {
        try {
          const pageCount = this.wasm.pageCount;
          for (let p = 0; p < pageCount; p++) {
            const layout = { controls: this.wasm.getPageControlLayout(p).controls.filter(isBodyControl) };
            for (const ctrl of layout.controls) {
              if (ctrl.type === 'line' && ctrl.secIdx === result.sec && ctrl.paraIdx === result.para && ctrl.controlIdx === result.ci) {
                ctrlType = 'line';
                break;
              }
            }
            if (ctrlType === 'line') break;
          }
        } catch { /* ignore */ }
      }
      this.cursor.enterPictureObjectSelectionDirect(
        result.sec, result.para, result.ci, ctrlType as any,
      );
      this.updateCaret();
      this.renderPictureObjectSelection();
    }
  } catch (err) {
    console.warn('[Shift+F11] error:', err);
  }
}
