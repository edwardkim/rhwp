import { log } from '../core/log.ts';
import { t as uiText } from '../i18n/index.ts';
import { executeFormButton, applyFormActionPlan } from './input-handler-form-action';
import { assertFormActionsEnabled } from '../core/form-action-policy.ts';
import type { FormActionPlan } from '../../../rhwp-shared/forms/action-runtime';
import { CommandErrorBoundary, type CommandErrorV1 } from '../core/command-error';
import { isBodyControl } from './picture-hit-policy';
import { showToast } from '@/ui/toast';
import { t } from '@/i18n/index';
import { WasmBridge } from '@/core/wasm-bridge';
import type { BodyParagraphAddress } from '@/core/canvas-metric-session';
import { isCharFormatError, CharFormatRecoveryError } from '@/core/char-format-error';
import { EventBus } from '@/core/event-bus';
import { CursorState, type CellBlockSelectionState } from './cursor';
import { CaretRenderer } from './caret-renderer';
import { resolveGlyphStartRect, isCompositionBoxRepresentable } from './line-start-affinity';
import { FieldMarkerRenderer } from './field-marker-renderer';
import { SelectionRenderer } from './selection-renderer';
import { dropCoveredRects } from './covered-rects';
import { pageSpanCovers, visibleSelectionRange, type BodySelectionPoint, type PageSpan } from './visible-selection-range';
import { CommandHistory } from './history';
import { InsertTextCommand, SplitParagraphCommand, DeleteSelectionCommand, ApplyCharFormatCommand, ApplyParaFormatCommand, SnapshotCommand, SubmodeSnapshotCommand, SubmodeSelectionSnapshotCommand, SetFormValueCommand, TextMutationEffectAccumulator, IMMEDIATE_TEXT_MUTATION_EFFECTS, applyCharShapeModsToRange, cellAxisPath, cellParaIndexOf, cellParagraphPosition, cellPathJsonForPara } from './command';
import type { OperationDescriptor, ParaFormatTarget, RefreshPolicy, TextMutationEffects, EditCommand, EditContext, HeaderFooterSelectionSnapshot, FormValueTarget } from './command';
import { excludedCellKey, paraFormatTargetsForCellBlock, positionInParentCell, readTableCellInfosByPath, withCellPathTarget } from './cell-block-format';
import type { SelectedCellBlock } from './cell-block-format';
import { chartTargetFromSelection, matchChartRef } from '@/core/chart-data-target';
import type { SelectedOleRefLike } from '@/core/chart-data-target';
import { VirtualScroll } from '@/view/virtual-scroll';
import { ViewportManager } from '@/view/viewport-manager';
import type { CellPathEntry,
  DocumentPosition,
  CharProperties,
  ParaProperties,
  CursorRect,
  CellProperties,
  FormObjectHitResult,
  LayerNode,
  LayerTextRunOp,
  PageInfo,
} from '@/core/types';
import type { CommandDispatcher } from '@/command/dispatcher';
import type { EditorEditMode } from '@/command/types';
import { matchShortcut, defaultShortcuts } from '@/command/shortcut-map';
import type { ContextMenu, ContextMenuItem } from '@/ui/context-menu';
import type { CommandPalette } from '@/ui/command-palette';
import type { CellSelectionRenderer } from './cell-selection-renderer';
import type { TableObjectRenderer } from './table-object-renderer';
import type { TableResizeRenderer, BorderEdge } from './table-resize-renderer';
import type { CellBbox, CellPathLike } from '@/core/types';
import { showConfirm } from '@/ui/confirm-dialog';
import { askCellBlockDelete } from '@/ui/cell-block-delete-dialog';
import { clampedCellAfterDelete } from '@/engine/table-cell-clamp';
import * as _mouse from './input-handler-mouse';
import * as _table from './input-handler-table';
import * as _keyboard from './input-handler-keyboard';
import * as _text from './input-handler-text';
import * as _picture from './input-handler-picture';
import { computeHangingIndentFormat } from './hanging-indent';
import { isPageLocalTextEditCommand, type PageLocalTextEditOptions } from './input-edit-invalidation';
import type { NavigationKeyInput } from './navigation-keymap';
import { isPointNearBoxBorder } from './table-border-hit';
import { isSameNestedTablePath } from './table-bbox-cache';
import { DeferredPaginationRunner } from './deferred-pagination-runner';
import { tableObjectClipboardTarget } from './table-object-clipboard-target';
import { clearObjectEditingPage } from './object-selection-page';
import { showInitialCaretAndPublishFocus } from './initial-caret-focus';
import { CaretLayoutReveal } from './caret-layout-reveal';
import { emitHeaderFooterModeChanged } from './header-footer-mode';
import { CellBlockLetterImeGuard } from '@/command/contextual-shortcut';
import { ImeNavigationGuard } from './ime-navigation-guard';
import { atOtherSelectedField, fieldInfoAt, selectedFieldAt, type F11Field } from './control-place';
import type { PictureObjectRef } from './input-handler-picture.ts';

const SVG_NS = 'http://www.w3.org/2000/svg';
const DRAG_SCROLL_EDGE_PX = 48;
const DRAG_SCROLL_MIN_STEP_PX = 2;
const DRAG_SCROLL_MAX_STEP_PX = 20;
const PX_TO_HWPUNIT = 75;
const DOCUMENT_PAGINATION_IDLE_FLUSH_DELAY_MS = 120;
// 최초 입력의 paint 기회를 확보하고 반복 입력이 이 추가 예약 지연을 연장하지 않게 한다.
const DOCUMENT_PAGINATION_INITIAL_START_DELAY_MS = 100;
// #3794: 250ms cadence의 obsolete work를 줄이되 최신 job 완료의 10% 회귀 상한 안에 둔다.
const DOCUMENT_PAGINATION_RESTART_COALESCE_DELAY_MS = 200;
// 첫 fragment 하나 뒤 다음 입력과 후속 step이 겹치지 않게 하는 짧은 settle gap.
const DOCUMENT_PAGINATION_POST_FIRST_STEP_DELAY_MS = 25;

export class DocumentAgentRenderCommitError extends Error {
  readonly code = 'RENDER_FAILED';
  readonly recovered: boolean;
  override readonly cause: unknown;

  constructor(cause: unknown, recovered: boolean) {
    super(recovered
      ? 'document-agent render 실패 후 snapshot을 복구했습니다.'
      : 'document-agent render 실패 후 snapshot 복구도 실패했습니다.');
    this.name = 'DocumentAgentRenderCommitError';
    this.recovered = recovered;
    this.cause = cause;
  }
}
/**
 * [#3412] idle 자동 flush 대상 문서 크기 상한.
 *
 * #3248 이 idle 병합을 도입하면서 이 게이트(#2010 의 30쪽 상한)를 함께 지워 모든 문서가
 * 120ms 정지마다 동기 전체 pagination 을 하게 됐다. 대형 문서에서는 그 flush 자체가
 * 결함이다 — 115쪽 문서 실측으로 메인 스레드를 839ms 막고, #2214 의 재개형 러너를
 * 취소해 페이지-로컬 리페인트 계약(flush 0)을 깬다. 큰 문서는 러너와 명시 boundary
 * flush(undo/redo/navigation/blur/저장·인쇄)로 마감한다.
 */
const DOCUMENT_PAGINATION_IDLE_FLUSH_PAGE_LIMIT = 30;

/**
 * 두 위치가 같은 셀 컨테이너에 있는지 전체 경로로 판정한다(#4272).
 * 마지막 cellParaIndex는 컨테이너 안의 현재 문단 축이므로 달라도 같은 셀이다.
 */
function isSameSelectionCellContainer(a: DocumentPosition, b: DocumentPosition): boolean {
  if (a.sectionIndex !== b.sectionIndex || a.parentParaIndex !== b.parentParaIndex) return false;
  const left = cellAxisPath(a);
  const right = cellAxisPath(b);
  if (left.length !== right.length || left.length === 0) return false;
  return left.every((entry, index) => {
    const other = right[index];
    return entry.controlIndex === other.controlIndex
      && entry.cellIndex === other.cellIndex
      && (index + 1 === left.length || entry.cellParaIndex === other.cellParaIndex);
  });
}

type FormatCopyState = {
  charProps: Partial<CharProperties>;
  paraProps: Partial<ParaProperties>;
  cellProps?: Partial<CellProperties>;
};

type PagePoint = {
  pageIdx: number;
  pageX: number;
  pageY: number;
};


const FORMAT_COPY_CHAR_KEYS: Array<keyof CharProperties> = [
  'fontSize',
  'bold',
  'italic',
  'underline',
  'strikethrough',
  'textColor',
  'shadeColor',
  'emboss',
  'engrave',
  'fontId',
  'fontIds',
  'underlineType',
  'underlineColor',
  'outlineType',
  'shadowType',
  'shadowColor',
  'shadowOffsetX',
  'shadowOffsetY',
  'strikeColor',
  'subscript',
  'superscript',
  'ratios',
  'spacings',
  'relativeSizes',
  'charOffsets',
  'emphasisDot',
  'underlineShape',
  'strikeShape',
  'kerning',
];

const FORMAT_COPY_PARA_KEYS: Array<keyof ParaProperties> = [
  'alignment',
  'lineSpacing',
  'lineSpacingType',
  'headType',
  'paraLevel',
  'numberingId',
  'widowOrphan',
  'keepWithNext',
  'keepLines',
  'pageBreakBefore',
  'fontLineHeight',
  'singleLine',
  'autoSpaceKrEn',
  'autoSpaceKrNum',
  'verticalAlign',
  'englishBreakUnit',
  'koreanBreakUnit',
  'borderConnect',
  'borderIgnoreMargin',
];

const FORMAT_COPY_CELL_KEYS: Array<keyof CellProperties> = [
  'paddingLeft',
  'paddingRight',
  'paddingTop',
  'paddingBottom',
  'applyInnerMargin',
  'verticalAlign',
  'textDirection',
  'isHeader',
  'cellProtect',
  'fieldName',
  'editableInForm',
  'borderFillId',
];

function pickDefined<T extends object, K extends keyof T>(source: T, keys: K[]): Partial<T> {
  const result: Partial<T> = {};
  for (const key of keys) {
    if (source[key] !== undefined) result[key] = source[key];
  }
  return result;
}

function availableDropWidthPx(pageInfo: PageInfo, pageX: number): number {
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

function fitDroppedImageSizeRaw(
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

function normalizeFormatCopyParaProps(props: Partial<ParaProperties>): Partial<ParaProperties> {
  const normalized = pickDefined(props, FORMAT_COPY_PARA_KEYS);
  // 구 엔진의 반올림된 px는 단위 비트를 잃는다. 확인된 저장값만 복사한다.
  if (props.marginLeftRaw !== undefined) normalized.marginLeft = props.marginLeftRaw;
  if (props.marginRightRaw !== undefined) normalized.marginRight = props.marginRightRaw;
  if (props.indentRaw !== undefined) normalized.indent = props.indentRaw;
  if (props.spacingBeforeRaw !== undefined) normalized.spacingBefore = props.spacingBeforeRaw;
  if (props.spacingAfterRaw !== undefined) normalized.spacingAfter = props.spacingAfterRaw;
  return normalized;
}

function createOverlaySvg(): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, 'svg');
  svg.style.width = '100%';
  svg.style.height = '100%';
  svg.style.overflow = 'visible';
  return svg;
}

function setSvgAttrs(el: SVGElement, attrs: Record<string, string | number>): void {
  for (const [key, value] of Object.entries(attrs)) {
    el.setAttribute(key, String(value));
  }
}

function appendOverlayLine(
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

function createOverlayLabel(x: number, y: number, text: string): HTMLDivElement {
  const label = document.createElement('div');
  label.style.cssText =
    `position:fixed;left:${x}px;top:${y}px;` +
    'background:rgba(0,0,0,0.75);color:#fff;font-size:11px;padding:2px 6px;' +
    'border-radius:3px;white-space:nowrap;pointer-events:none';
  label.textContent = text;
  return label;
}

/** 연속 형광펜 모드 커서: 펜 몸통을 선택한 색으로 칠한 SVG (핫스팟 = 펜촉) */
function highlightPenCursor(color: string): string {
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' width='20' height='20' viewBox='0 0 20 20'>`
    + `<path d='M13 2l5 5-9 9H4v-5z' fill='${color}' stroke='#333' stroke-width='1.2'/>`
    + `<path d='M2 18h7' stroke='${color}' stroke-width='2.5'/></svg>`;
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}") 2 18, text`;
}

/** 클릭 커서 배치 + 키보드 입력을 처리한다 */
export class InputHandler {
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cursor: CursorState;
  private formActionOnly = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public caret: CaretRenderer;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public fieldMarker: FieldMarkerRenderer;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public selectionRenderer: SelectionRenderer;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public history: CommandHistory;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public textarea: HTMLTextAreaElement;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public active = false;
  private cancelPendingObjectCut: (() => void) | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public insertMode = true;  // true=삽입, false=수정(덮어쓰기)
  private editMode: EditorEditMode = 'normal';
  /** 마지막 셀 키 (눈금자 셀 bbox 중복 조회 방지) */
  private lastCellKey: string | null = null;
  /** [#4162] 선택 없이 지정한 글자 서식 — 다음 삽입 런에 적용 예약(캐럿 대기 글자 모양) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public pendingCharShape: Partial<CharProperties> | null = null;
  /** pendingCharShape 를 예약·연장한 캐럿 위치. 여기서 벗어나면(진짜 이동) 예약을 버린다. */
  private pendingCharShapeAnchor: DocumentPosition | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public dispatcher: CommandDispatcher | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public contextMenu: ContextMenu | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public commandPalette: CommandPalette | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cellSelectionRenderer: CellSelectionRenderer | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public tableObjectRenderer: TableObjectRenderer | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public tableResizeRenderer: TableResizeRenderer | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public pictureObjectRenderer: TableObjectRenderer | null = null;
  /** 마지막 rhwp-studio 내부 복사의 시스템 클립보드 marker token */
  private rhwpClipboardToken: string | null = null;
  /** 누름틀 시작 경계에서 왼쪽/Home 이동으로 필드 밖에 머문 상태 */
  private fieldStartExitKey: string | null = null;
  /** 누름틀 끝 경계에서 오른쪽 이동으로 필드 밖에 머문 상태 */
  private fieldEndExitKey: string | null = null;
  /** F11로 고른 누름틀. 같은 글자 자리의 누름틀은 자리로 가릴 수 없어 컨트롤 번호로 붙든다. */
  f11Field: F11Field | null = null;
  /** 누름틀을 포함한 붙여넣기 직후 마지막 필드 끝을 바깥 위치로 고정한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public pastedFieldEndOutsidePending = false;
  /** 모양 복사로 기억한 글자/문단 모양 */
  private formatCopyState: FormatCopyState | null = null;

  // 마우스 드래그 선택 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isDragging = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public dragRafId = 0; // requestAnimationFrame throttle용
  private dragAutoScrollRafId = 0;
  private dragLastClientX = 0;
  private dragLastClientY = 0;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cellSelectionDragState: {
    startClientX: number;
    startClientY: number;
    lastClientX: number;
    lastClientY: number;
    startRow: number;
    startCol: number;
    lastRow: number;
    lastCol: number;
    isDragging: boolean;
  } | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cellSelectionDragCandidate: {
    startClientX: number;
    startClientY: number;
    startRow: number;
    startCol: number;
  } | null = null;

  // 표 경계선 hover 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public readonly pointerHover: ReturnType<typeof _mouse.watchPointerHover>;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cachedTableRef: {
    sec: number;
    ppi: number;
    ci: number;
    pageHint?: number;
    pageIndexes?: ReadonlySet<number>;
  } | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cachedCellBboxes: CellBbox[] | null = null;
  // [#4117] hover 캐시 채움(ensureTableCellBboxCache) 실패 메모 — 같은 (표, 페이지)
  // 조회를 마우스 이동마다 재시도하지 않기 위한 표식. 문서 변경 시 함께 비운다.
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public tableBboxFetchFailures = new Set<string>();
  private protectedCellHitCache: { key: string; protected: boolean } | null = null;
  private protectedCellHoverEl: HTMLDivElement | null = null;
  private deferredPaginationFlushTimer: ReturnType<typeof setTimeout> | null = null;
  private deferredPaginationPending = false;
  private readonly deferredPaginationRunner: DeferredPaginationRunner;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public rawTextMutationEffects = new TextMutationEffectAccumulator();
  private pendingTextEditDamage: TextMutationEffects | null = null;
  /** 쪽/단 나누기 뒤 CanvasView의 새 page offset이 준비되면 캐럿을 다시 드러낸다. */
  private readonly caretLayoutReveal = new CaretLayoutReveal();

  // 표 경계선 리사이즈 드래그 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isResizeDragging = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public resizeDragState: {
    edge: BorderEdge;
    /** path: 생산자(input-handler-mouse)가 hit.cellPath를 싣는다(#7189 중첩 표 경로). */
    tableRef: { sec: number; ppi: number; ci: number; path?: CellPathEntry[] };
    bboxes: CellBbox[];
    pageBboxes: CellBbox[];
    affectedCellIndices: number[];
    borderOriginalPos: number;
    minResizePos: number;
    maxResizePos: number;
  } | null = null;

  // 표 이동 드래그 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public inlineDrag: import('./inline-control-drag').InlineDrag | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isMoveDragging = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public moveDragState: {
    tableRef: { sec: number; ppi: number; ci: number };
    /** 무이동 클릭이면 이 hit으로 셀 진입(생산자 input-handler-mouse, any 유래 hit 결과). */
    pendingEnterCellHit?: any;
    startPpi: number;  // 드래그 시작 시 ppi (Undo용)
    startPageX: number;
    startPageY: number;
    lastPageX: number;
    lastPageY: number;
    totalDeltaH: number;  // 누적 HWPUNIT 델타 (Undo용)
    totalDeltaV: number;
    reorderStandalone?: boolean;
    beforePara?: number;
    hasMoved?: boolean;
    /** 끌기를 시작한 쪽과 그때의 표 상자(px). 다른 쪽에 놓을 때 자리를 셈한다. */
    startPageIndex: number;
    startBox: { x: number; y: number; width: number; height: number };
    /** 표 안의 표는 놓은 쪽으로 옮겨 붙이지 않는다. */
    nested: boolean;
    /** 마우스가 다른 쪽에 있으면 그 쪽과 표 왼쪽 위가 놓일 자리(px). */
    drop?: { pageIndex: number; x: number; y: number };
  } | null = null;

  /**
   * [#10403] 표 개체 손잡이(e·s·se) 크기 끌기 — 누른 뒤 3px 넘게 움직이면 `started`.
   * 끄는 동안은 안내선만, 놓으면 엔진 `scaleTableByPath` 한 번(table-handle-resize.ts).
   */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public tableHandleDragState: {
    handle: 'e' | 's' | 'se';
    sec: number;
    ppi: number;
    /** 표까지의 칸 경로(깊이 1 이면 본문 표 `[{controlIndex, 0, 0}]`). */
    pathJson: string;
    startClientX: number;
    startClientY: number;
    /** 끌기 전 표 선언 크기(HWPUNIT). */
    startWidth: number;
    startHeight: number;
    started: boolean;
  } | null = null;

  // 그림 삽입 배치 모드 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public imagePlacementMode = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public imagePlacementData: {
    data: Uint8Array; ext: string; fileName: string;
    naturalWidth: number; naturalHeight: number;
  } | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public imagePlacementDrag: {
    startClientX: number; startClientY: number;
    currentClientX: number; currentClientY: number;
    isDragging: boolean;
  } | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public imagePlacementOverlay: HTMLDivElement | null = null;

  // 도형/글상자 삽입 배치 모드 상태
  private shapePlacementType: string = 'rectangle'; // 'rectangle' | 'ellipse' | 'line' | 'arc' | 'polygon' | 'textbox' | 'connector-*'
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public textboxPlacementMode = false;
  /** 연속 형광펜 모드 색 (null 이면 비활성). 드래그로 블록을 잡을 때마다 이 색을 칠한다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public highlightPenColor: string | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public textboxPlacementDrag: {
    startClientX: number; startClientY: number;
    currentClientX: number; currentClientY: number;
    isDragging: boolean;
  } | null = null;
  private textboxPlacementOverlay: HTMLDivElement | null = null;

  // 연결선 드로잉 모드 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public connectorDrawingMode = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public connectorType: string = 'connector-straight';
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public connectorStartRef: { sec: number; ppi: number; ci: number; index: number; x: number; y: number; pageIdx?: number } | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public connectorOverlay: HTMLDivElement | null = null;

  // 다각형 그리기 모드 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public polygonDrawingMode = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public polygonPoints: { x: number; y: number }[] = [];
  private polygonOverlay: HTMLDivElement | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public polygonMousePos: { x: number; y: number } | null = null;

  // 그림/글상자 핸들 드래그 리사이즈 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isPictureResizeDragging = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public pictureResizeState: {
    dir: string;
    ref: { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole'; cellPath?: CellPathLike; headerFooter?: { kind: 'header' | 'footer'; outerParaIdx: number; outerControlIdx: number } };
    origWidth: number;
    origHeight: number;
    origHorzOffset?: number;
    origVertOffset?: number;
    pointerMoved?: boolean;
    startClientX: number;
    startClientY: number;
    pageIndex: number;
    bbox: { x: number; y: number; w: number; h: number };
    /** 같은 쪽의 회전 없는 본문 그림을 함께 비례 조절할 때의 배율 하한 */
    imageGroupMinScale?: number;
    /** 다중 선택 리사이즈 시 각 개체의 원래 크기/위치 */
    multiRefs?: { sec: number; ppi: number; ci: number; type: PictureObjectRef['type']; origWidth: number; origHeight: number; origHorzOffset: number; origVertOffset: number; bboxX: number; bboxY: number }[];
    /** 드래그 시작 시 개체 회전각(생산자 input-handler-mouse, 회전 리사이즈 프레임 계산). */
    rotationAngle?: number;
    /** 리사이즈 Undo 저널(input-handler-picture가 capture 후 record 시 소진). */
    resizeTransformJournal?: import('./picture-resize-journal').PictureResizeJournal | null;
  } | null = null;

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _oleSelectionLayerStabilizeKey?: string;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  /** 하이퍼링크 hover 상태(생산 input-handler-hyperlink). */
  public hyperlinkHover?: boolean;

  // 그림/글상자 이동 드래그 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isPictureMoveDragging = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public pictureMoveState: {
    ref: { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole'; cellPath?: CellPathLike; headerFooter?: { kind: 'header' | 'footer'; outerParaIdx: number; outerControlIdx: number } };
    origHorzOffset: number;
    origVertOffset: number;
    startPageX: number;
    startPageY: number;
    grabOffsetX: number;
    grabOffsetY: number;
    bbox: { x: number; y: number; w: number; h: number };
    totalDeltaH: number;
    totalDeltaV: number;
    pageIndex: number;
    /** 다중 선택 이동 시 각 개체의 원래 offset 기록 */
    multiRefs?: { sec: number; ppi: number; ci: number; type: PictureObjectRef['type']; origHorzOffset: number; origVertOffset: number }[];
    /** 페이지 간 이동 드롭 좌표(생산 input-handler-picture.updatePictureMoveDrag). */
    dropPage?: number;
    dropX?: number;
    dropY?: number;
  } | null = null;

  // 그림/글상자 회전 드래그 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isPictureRotateDragging = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public pictureRotateState: {
    ref: { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole'; cellPath?: CellPathLike; headerFooter?: { kind: 'header' | 'footer'; outerParaIdx: number; outerControlIdx: number } };
    origAngle: number;      // 드래그 시작 시 원래 회전각 (도)
    centerX: number;        // 도형 중심 (scroll-content 좌표, px)
    centerY: number;
    startAngle: number;     // 드래그 시작 시 마우스→중심 각도 (rad)
    pageIndex: number;
  } | null = null;

  // 직선 끝점 드래그 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isLineEndpointDragging = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public connectorMidpointDrag: {
    ref: { sec: number; ppi: number; ci: number; cellPath?: CellPathLike };
    axis: 'x' | 'y';
    start: number;
    original: number;
    zoom: number;
    applied: number;
  } | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public lineEndpointState: {
    ref: { sec: number; ppi: number; ci: number; type: PictureObjectRef['type'] };
    endpoint: 'start' | 'end';
    pageIndex: number;
    pageLeft: number;
    pageOffset: number;
    zoom: number;
    // [Task #2759] 드래그 시작 시 캡처한 원래 끝점(글로벌 HWPUNIT) — 종료 시 Undo 기록의 before.
    orig: { sx: number; sy: number; ex: number; ey: number };
  } | null = null;

  // 양식 개체 오버레이
  private formOverlay: HTMLElement | null = null;

  // [Task #394] 셀 진입 자동 ON 로직 비활성화 — checkTransparentBordersTransition 와 동시 주석 처리.
  // 되돌리려면 아래 3 개 변수 + 호출 지점 + 메서드 본체의 주석을 동시에 해제.
  // // 투명선 자동 활성화 상태
  // private wasInCell = false;
  // private manualTransparentBorders = false;
  // private autoTransparentBorders = false;

  // IME 조합 상태
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isComposing = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public compositionAnchor: DocumentPosition | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public compositionLength = 0; // 문서에 삽입된 조합 텍스트 길이
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public compositionBodyLogical = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public compositionAreaTextStart: number | null = null;
  /** [#7489] 수정 모드에서 이번 조합이 덮어쓴 글자. null 이면 첫 조합 글자에서 정한다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _compositionCovered: string | null = '';
  /** [#7489] 이번 조합이 덮기 직전 문단 조각. 조합 취소면 되살리고, 확정이면 기록에 넘긴다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _compositionFragment: number | null = null;
  /** [#7489] 덮은 조합의 앵커가 누름틀 밖(빠져나온 끝 포함)인가. 덮을 글자를 정할 때 함께 정한다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _compositionOutsideField = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _lastCompositionText = '';
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _lastComposedText = '';
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _pendingEarlyCompositionEnd = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _earlyCommittedComposition: {
    anchor: DocumentPosition;
    text: string;
    command: InsertTextCommand | null;
    followupCommand: EditCommand | null;
    charFormat: Partial<CharProperties> | undefined;
    allowUpgrade: boolean;
  } | null = null;
  private _capturingEarlyFollowup = false;
  /** HF 선택 위 IME는 선택 삭제와 최종 조합 문자열을 하나의 snapshot으로 기록한다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public headerFooterSelectionComposition = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _pendingNavAfterIME: NavigationKeyInput | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _imeNavigationGuard = new ImeNavigationGuard();
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _cellBlockLetterImeGuard = new CellBlockLetterImeGuard();
  // iOS 폴백: composition 이벤트 없이 input만으로 한글 조합 처리
  private _iosComposing = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _iosAnchor: DocumentPosition | null = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _iosBeforePageIndex: number | undefined = undefined;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _iosLength = 0;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _iosPrevText = '';
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _iosCommittedText = '';
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _iosRequestedOffset: number | undefined;
  private _iosInputTimer: any = null;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _iosRequiresFullRefresh = false;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public _isIOS = /iPad|iPhone|iPod/.test(navigator.userAgent) ||
    (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);

  private onClickBound: (e: MouseEvent) => void;
  private onDblClickBound: (e: MouseEvent) => void;
  private onKeyDownBound: (e: KeyboardEvent) => void;
  private onKeyUpBound: (e: KeyboardEvent) => void;
  private onIMEWindowBlurBound: () => void;
  private onInputBound: (e?: Event) => void;
  private onCompositionStartBound: () => void;
  private onCompositionEndBound: (event: CompositionEvent) => void;
  private onInputBlurBound: () => void;
  private onCopyBound: (e: ClipboardEvent) => void;
  private onCutBound: (e: ClipboardEvent) => void;
  private onPasteBound: (e: ClipboardEvent) => void;
  private onContextMenuBound: (e: MouseEvent) => void;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public onMouseMoveBound: (e: MouseEvent) => void;
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public onMouseUpBound: (e: MouseEvent) => void;
  private onF11InterceptBound: (e: KeyboardEvent) => void;

  constructor(
    /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
    public container: HTMLElement,
    /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
    public wasm: WasmBridge,
    /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
    public eventBus: EventBus,
    /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
    public virtualScroll: VirtualScroll,
    /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
    public viewportManager: ViewportManager,
  ) {
    this.cursor = new CursorState(wasm);
    this.caret = new CaretRenderer(container, virtualScroll);
    this.fieldMarker = new FieldMarkerRenderer(container, virtualScroll);
    this.selectionRenderer = new SelectionRenderer(container, virtualScroll);
    this.history = new CommandHistory();
    this.deferredPaginationRunner = new DeferredPaginationRunner(
      wasm,
      (result) => this.completeResumablePagination(result.pageCount),
      () => this.fallbackFromResumablePagination(),
    );

    // Hidden input 요소 생성
    // iOS WebKit에서는 <textarea>로 composition 이벤트가 발생하지 않으므로
    // contentEditable <div>를 사용하고 .value 프록시를 추가한다.
    const isIOS = /iPad|iPhone|iPod/.test(navigator.userAgent) ||
      (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
    const inputHost = this.container.closest('main') ?? document.body;

    if (isIOS) {
      const div = document.createElement('div');
      div.contentEditable = 'true';
      div.style.cssText =
        'position:absolute;left:0;top:0;width:2em;height:1.5em;' +
        'color:transparent;background:transparent;caret-color:transparent;' +
        'border:none;outline:none;overflow:hidden;white-space:nowrap;' +
        'z-index:10;font-size:16px;padding:0;margin:0;';
      div.setAttribute('autocomplete', 'off');
      div.setAttribute('autocorrect', 'off');
      div.setAttribute('autocapitalize', 'off');
      div.setAttribute('spellcheck', 'false');
      div.setAttribute('inputmode', 'text');
      div.setAttribute('aria-label', uiText('ui.input.handler.x61548ad8a'));
      div.setAttribute('data-i18n-aria-label', 'ui.input.handler.x61548ad8a');
      inputHost.appendChild(div);
      // textarea 인터페이스 호환을 위한 프록시
      Object.defineProperty(div, 'value', {
        get() { return div.textContent || ''; },
        set(v: string) { div.textContent = v; },
      });
      this.textarea = div as unknown as HTMLTextAreaElement;
    } else {
      this.textarea = document.createElement('textarea');
      this.textarea.style.cssText =
        'position:fixed;left:-9999px;top:0;width:1px;height:1px;opacity:0;';
      this.textarea.setAttribute('autocomplete', 'off');
      this.textarea.setAttribute('autocorrect', 'off');
      this.textarea.setAttribute('autocapitalize', 'off');
      this.textarea.setAttribute('spellcheck', 'false');
      this.textarea.setAttribute('aria-label', uiText('ui.input.handler.x61548ad8a'));
      this.textarea.setAttribute('data-i18n-aria-label', 'ui.input.handler.x61548ad8a');
      inputHost.appendChild(this.textarea);
    }

    this.onClickBound = this.onClick.bind(this);
    this.onDblClickBound = this.onDblClick.bind(this);
    this.onKeyDownBound = this.onKeyDown.bind(this);
    this.onKeyUpBound = e => this._imeNavigationGuard.release(e);
    this.onIMEWindowBlurBound = () => {
      this._imeNavigationGuard.reset();
      this._earlyCommittedComposition = null;
      _keyboard.clearPendingChords(this);
    };
    this.onInputBound = this.onInput.bind(this);
    this.onCompositionStartBound = this.onCompositionStart.bind(this);
    this.onCompositionEndBound = this.onCompositionEnd.bind(this);
    this.onInputBlurBound = () => {
      this.finishIOSInput();
      this._imeNavigationGuard.reset();
      this._earlyCommittedComposition = null;
      _keyboard.clearPendingChords(this);
      this.flushDeferredPaginationIfNeeded('input-blur', false);
    };
    this.onCopyBound = this.onCopy.bind(this);
    this.onCutBound = this.onCut.bind(this);
    this.onPasteBound = this.onPaste.bind(this);
    this.onContextMenuBound = this.onContextMenu.bind(this);
    this.onMouseMoveBound = this.onMouseMove.bind(this);
    this.onMouseUpBound = this.onMouseUp.bind(this);

    // F11 브라우저 fullscreen 방지 (capture 단계에서 차단) + 컨트롤 선택 실행
    this.onF11InterceptBound = (e: KeyboardEvent) => {
      if (e.key === 'F11') {
        this.finishIOSInput();
        e.preventDefault();
        e.stopPropagation();
        if (e.shiftKey) {
          _keyboard.handleShiftF11.call(this);
        } else {
          _keyboard.handleF11.call(this);
        }
      }
    };
    document.addEventListener('keydown', this.onF11InterceptBound, true);

    container.addEventListener('mousedown', this.onClickBound);
    container.addEventListener('dblclick', this.onDblClickBound);
    container.addEventListener('contextmenu', this.onContextMenuBound);
    container.addEventListener('mousemove', this.onMouseMoveBound);
    this.pointerHover = _mouse.watchPointerHover(this);
    this.textarea.addEventListener('keydown', this.onKeyDownBound);
    // Capture keyup even when a replayed Tab/Escape moves focus away from the textarea.
    document.addEventListener('keyup', this.onKeyUpBound, true);
    window.addEventListener('blur', this.onIMEWindowBlurBound);
    this.textarea.addEventListener('input', this.onInputBound);
    this.textarea.addEventListener('compositionstart', this.onCompositionStartBound);
    this.textarea.addEventListener('compositionend', this.onCompositionEndBound);
    this.textarea.addEventListener('blur', this.onInputBlurBound);
    this.textarea.addEventListener('copy', this.onCopyBound);
    this.textarea.addEventListener('cut', this.onCutBound);
    this.textarea.addEventListener('paste', this.onPasteBound);

    // 배율이나 자동 열 수가 바뀌면 페이지 기준 오버레이도 같은 확정 좌표로 옮긴다.
    eventBus.on('zoom-changed', () => this.updateViewportOverlayPositions());

    eventBus.on('document-view-changed', () => {
      if (!this.active) return;
      requestAnimationFrame(() => this.updateCaret(true));
    });

    // mutation 직후에는 VirtualScroll이 이전 쪽 배치일 수 있다. 완료 시점의 현재 선택을
    // 다시 투영한다. 선택 삭제 undo도 포함하되, 캐럿 자동 스크롤 예약과는 분리한다.
    eventBus.on('document-layout-refreshed', () => {
      const revealCaret = this.caretLayoutReveal.consume();
      if (!this.active) return;
      if (revealCaret) {
        this.cursor.updateRect();
        this.updateCaret();
      } else {
        // 비동기 시작 시의 선택을 보관하지 않는다. 그동안 변경·해제된 선택도 반영하며
        // anchor/focus와 사용자가 스크롤한 위치는 바꾸지 않는다.
        this.caret.updatePosition(this.viewportManager.getZoom());
        this.updateSelection();
      }
    });

    // HF 선택은 같은 정의를 쓰는 visible page마다 투영한다. ViewportManager가 scroll
    // 이벤트를 rAF당 한 번으로 합치므로 여기서는 추가 프레임을 중첩하지 않는다.
    eventBus.on('viewport-scroll', () => {
      const span = this.selectionRenderer.paintedSpan;
      if (this.cursor.getHeaderFooterSelectionOrdered()
        // 일부 쪽만 그린 긴 본문 선택은 보이는 쪽이 그 범위를 벗어날 때만 다시 계산한다.
        || (span && !pageSpanCovers(span, this.getVisiblePages()))) this.updateSelection();
    });
    eventBus.on('viewport-resize', () => {
      // CanvasView가 같은 이벤트에서 VirtualScroll을 먼저 확정한 다음 그 좌표를 읽는다.
      window.setTimeout(() => this.updateViewportOverlayPositions(), 0);
    });

    // 표 객체 선택 변경 시 렌더링
    eventBus.on('table-object-selection-changed', (selected) => {
      if (selected) {
        this.renderTableObjectSelection();
      } else {
        this.tableObjectRenderer?.clear();
      }
    });

    // 문서 변경 후 그림/표 선택 마커 재렌더링
    eventBus.on('document-changed', () => {
      this.protectedCellHitCache = null;
      this.protectedCellHoverEl?.remove();
      this.protectedCellHoverEl = null;
      requestAnimationFrame(() => {
        if (this.cursor.isInPictureObjectSelection()) {
          this.renderPictureObjectSelection();
        }
        if (this.cursor.isInTableObjectSelection()) {
          this.renderTableObjectSelection();
        }
      });
    });
    eventBus.on('create-new-document', () => {
      this.clearTableResizeRuntimeCache();
    });
    // [#7194] 문서 교체는 `open-document-bytes` 가 아니라 **공통 깔때기**에서 듣는다.
    // 그 이벤트를 거치는 열기 경로는 여섯 중 하나뿐이라, 드롭·파일 input·`?url=`·
    // 자동저장 복구·호스트 API 로 연 문서에서는 이전 문서의 칸 좌표가 그대로 남았다.
    // `main.ts loadBytes()` 가 문서를 갈아치운 직후 이 이벤트를 낸다.
    eventBus.on('document-swapped', () => {
      this.clearTableResizeRuntimeCache();
    });

    // 형광펜 색 선택: 블록이 있으면 즉시 칠하고, 없으면 연속 형광펜 모드로 진입한다.
    eventBus.on('highlight-pick', (color) => {
      if (!this.active) return;
      if (this.editMode === 'form') return;
      // 셀 블록은 텍스트 anchor와 별개이며, 빈 길이 anchor는 선택한 글자가 아니다.
      // 각주의 기존 서식 지원 경계는 유지하고 지원하는 범위의 공통 판정을 재사용한다.
      const hasSelectedText = this.cursor.isInFootnote()
        ? this.cursor.hasSelection()
        : this.getNonEmptySelection() !== null || this.getNonEmptyHeaderFooterSelection() !== null;
      if (hasSelectedText || this.getSelectedCellBlock()) {
        this.applyHighlight(color as string);
      } else {
        this.setHighlightPen(color as string);
      }
      this.focusTextarea();
    });
    eventBus.on('highlight-pen-exit', () => {
      this.setHighlightPen(null);
      this.focusTextarea();
    });

    // Toolbar에서 서식 적용 요청 수신 (글꼴명, 크기, 색상 — 커맨드 시스템 미경유)
    eventBus.on('format-char', (props) => {
      if (!this.active) return;
      if (this.editMode === 'form') return;
      // [#4162] 선택이 없어도(캐럿만) applyCharFormat 이 캐럿 대기 서식으로 예약한다 —
      // 여기서 선택 유무로 걸러내면 글꼴/크기/색 피커가 다시 무언 no-op 이 된다.
      this.applyCharFormat(props as Partial<CharProperties>);
      // 서식바 조작으로 빠진 포커스를 항상 복원
      this.focusTextarea();
    });
  }

  /** 연속 형광펜 모드 진입(color)/종료(null) */
  setHighlightPen(color: string | null): void {
    if (this.highlightPenColor === color) return;
    this.highlightPenColor = color;
    this.container.classList.toggle('highlight-pen-mode', color != null);
    if (color) {
      this.container.style.setProperty('--highlight-pen-cursor', highlightPenCursor(color));
    } else {
      this.container.style.removeProperty('--highlight-pen-cursor');
    }
    this.eventBus.emit('highlight-pen-changed', color);
  }

  /** 연속 형광펜 모드에서 드래그로 잡은 블록에 형광펜을 칠하고 블록을 해제한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public applyHighlightPenToSelection(): void {
    if (!this.highlightPenColor || !this.cursor.hasSelection()) return;
    this.applyHighlight(this.highlightPenColor);
    this.cursor.clearSelection();
  }

  /**
   * 한컴 형광펜 동작: 선택 범위 전체가 이미 같은 색으로 칠해져 있으면 형광펜을 지우고,
   * 칠해지지 않은 글자가 하나라도 섞여 있으면(더 넓게 잡은 경우 등) 범위 전체를 칠한다.
   */
  private applyHighlight(color: string): void {
    const NONE = '#ffffff';
    const target = color.toLowerCase();
    let next = color;
    if (target !== NONE) {
      try {
        if (this.isSelectionFullyShaded(target)) next = NONE;
      } catch {
        // 조회 실패 시 기존처럼 칠한다.
      }
    }
    this.applyCharFormat({ shadeColor: next });
  }

  /** 본문/셀 안 텍스트 선택의 모든 글자 음영색이 color 인지 확인한다. 그 외 선택은 false. */
  private isSelectionFullyShaded(color: string): boolean {
    if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return false;
    if (this.getSelectedCellBlock()) return false;
    const sel = this.getNonEmptySelection();
    if (!sel) return false;
    const { start, end } = sel;
    const cell = start.parentParaIndex !== undefined;
    const first = cell ? cellParaIndexOf(start) : start.paragraphIndex;
    const last = cell ? cellParaIndexOf(end) : end.paragraphIndex;
    let checked = 0;
    for (let p = first; p <= last; p++) {
      const pathJson = cell ? cellPathJsonForPara(start, p) : undefined;
      const caretFrom = p === first ? start.charOffset : 0;
      const textPara = pathJson !== undefined ? start.parentParaIndex! : p;
      const from = this.wasm.textOffsetAtCaret(start.sectionIndex, textPara, caretFrom, pathJson);
      const to = p === last
        ? this.wasm.textOffsetAtCaret(start.sectionIndex, textPara, end.charOffset, pathJson)
        : (pathJson !== undefined
          ? this.wasm.getCellParagraphLengthByPath(start.sectionIndex, textPara, pathJson)
          : this.wasm.getParagraphLength(start.sectionIndex, p));
      if (to <= from) continue;
      const runs = pathJson !== undefined
        ? this.wasm.getCharShapeRunsInCellByPath(start.sectionIndex, start.parentParaIndex!, pathJson, from, to)
        : this.wasm.getCharShapeRuns(start.sectionIndex, p, from, to);
      for (const run of runs) {
        if (run.endOffset <= run.startOffset) continue;
        const props = pathJson !== undefined
          ? this.wasm.getCellCharPropertiesAtByPath(start.sectionIndex, start.parentParaIndex!, pathJson, run.startOffset)
          : this.wasm.getCharPropertiesAt(start.sectionIndex, p, run.startOffset);
        if ((props.shadeColor ?? '').toLowerCase() !== color) return false;
        checked++;
      }
    }
    return checked > 0;
  }

  /** 줌·resize 뒤 VirtualScroll 확정 좌표에 캐럿과 선택 오버레이를 다시 투영한다. */
  private updateViewportOverlayPositions(): void {
    // updatePosition은 CaretRenderer가 현재 rect를 보유하지 않으면 no-op이고 display도 바꾸지
    // 않는다. textarea focus가 순간 빠진 상태에서도 화면에 남은 캐럿은 새 쪽 슬롯을 따라야 한다.
    this.caret.updatePosition(this.viewportManager.getZoom());
    if (this.active && this.fieldMarker.isVisible) this.updateFieldMarkers();
    if (this.cursor.hasSelection()) this.updateSelection();
    if (this.cursor.isInCellSelectionMode()) this.updateCellSelection();
    if (this.cursor.isInPictureObjectSelection()) this.renderPictureObjectSelection();
    if (this.cursor.isInTableObjectSelection()) this.renderTableObjectSelection();
  }

  /** 클릭 이벤트 처리 — hitTest로 커서 배치 */
  private onClick(e: MouseEvent): void {
    this.finishIOSInput();
    _mouse.onClick.call(this, e);
  }

  /** 우클릭 컨텍스트 메뉴 처리 */
  private onContextMenu(e: MouseEvent): void {
    this.finishIOSInput();
    _mouse.onContextMenu.call(this, e);
  }

  /** 더블클릭: 글상자 객체 선택 → 텍스트 편집 진입 */
  private onDblClick(e: MouseEvent): void {
    this.finishIOSInput();
    _mouse.onDblClick.call(this, e);
  }

  /** 마우스 이동: 드래그 선택 또는 표 객체 선택 중 핸들 위 커서 변경 */
  private onMouseMove(e: MouseEvent): void {
    _mouse.onMouseMove.call(this, e);
  }

  /** 리사이즈 드래그를 시작한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public startResizeDrag(
    edge: BorderEdge,
    pageX: number, pageY: number,
    pageBboxes: CellBbox[],
  ): void {
    _table.startResizeDrag.call(this, edge, pageX, pageY, pageBboxes);
  }

  /** 리사이즈 드래그 중 마커 위치를 갱신한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateResizeDrag(e: MouseEvent): void {
    _table.updateResizeDrag.call(this, e);
  }

  /** 리사이즈 드래그를 완료하고 셀 크기를 적용한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishResizeDrag(e: MouseEvent): void {
    _table.finishResizeDrag.call(this, e);
  }

  /** 리사이즈 드래그 상태를 초기화한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cleanupResizeDrag(): void {
    _table.cleanupResizeDrag.call(this);
  }

  // ─── 격자 이동 크기 (mm) ───────────────────────────────
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public gridStepMm = 3; // 기본 3mm

  /** 격자 간격 설정 (mm 단위) */
  setGridStep(mm: number): void { this.gridStepMm = mm; }

  /** 현재 격자 간격 반환 (mm 단위) */
  getGridStepMm(): number { return this.gridStepMm; }

  /** 문서 스냅샷 전환 뒤 표 resize 런타임 캐시를 비운다. */
  private clearTableResizeRuntimeCache(): void {
    this.cursor.invalidateSelectionCellCache();
    this.cachedTableRef = null;
    this.cachedCellBboxes = null;
    // 본문 표 앵커(선택 하이라이트용)도 문서 순서가 바뀌면 무효다.
    this.bodyTableAnchorCache = null;
    // [#4117] hover 채움 실패 메모도 함께 비운다 — 문서가 바뀌면 실패했던
    // (표, 페이지) 조회가 성공할 수 있다.
    this.tableBboxFetchFailures.clear();
    this.tableResizeRenderer?.clear();
  }

  // ─── 그림 삽입 배치 모드 ───────────────────────────────

  /** 그림 배치 모드 진입: 파일 선택 후 호출. 마우스로 영역 지정 대기 */
  enterImagePlacementMode(data: Uint8Array, ext: string, naturalWidth: number, naturalHeight: number, fileName: string = ''): void {
    this.imagePlacementMode = true;
    this.imagePlacementData = { data, ext, fileName, naturalWidth, naturalHeight };
    this.imagePlacementDrag = null;
    this.container.style.cursor = 'crosshair';
  }

  /** 외부 파일 드롭 그림 삽입: 한컴처럼 원본 크기, 글자처럼 취급으로 바로 넣는다. */
  insertDroppedImageAtClientPoint(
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

  /** 그림 배치 모드 취소 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cancelImagePlacement(): void {
    _table.cancelImagePlacement.call(this);
  }

  /** 그림 배치 사각형 오버레이 표시/갱신 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public showImagePlacementOverlay(x1: number, y1: number, x2: number, y2: number): void {
    _table.showImagePlacementOverlay.call(this, x1, y1, x2, y2);
  }

  /** 그림 배치 오버레이 제거 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public hideImagePlacementOverlay(): void {
    _table.hideImagePlacementOverlay.call(this);
  }

  /** 그림 배치 완료: 마우스업 시 호출 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishImagePlacement(e: MouseEvent): void {
    _table.finishImagePlacement.call(this, e);
  }

  // ─── 글상자 삽입 배치 모드 ───────────────────────────────

  /** 글상자 배치 모드 진입: 메뉴에서 호출. 마우스로 영역 지정 대기 */
  enterTextboxPlacementMode(): void {
    // 글상자는 백엔드에서 text_box(내부 문단)를 가진 도형으로 생성되어야 한다.
    // 'rectangle'을 전달하면 text_box 없는 Rectangle이 만들어져 커서 진입·타이핑·붙여넣기가 모두 실패한다(#1280).
    this.shapePlacementType = 'textbox';
    this.textboxPlacementMode = true;
    this.textboxPlacementDrag = null;
    this.container.style.cursor = 'crosshair';
  }

  /** 도형 배치 모드 진입 (도형 타입 지정) */
  enterShapePlacementMode(shapeType: string): void {
    this.shapePlacementType = shapeType;
    if (shapeType.startsWith('connector-')) {
      // 연결선: 개체 연결점 클릭→드래그→연결점 모드
      this.connectorDrawingMode = true;
      this.connectorType = shapeType;
      this.connectorStartRef = null;
      this.container.style.cursor = 'crosshair';
    } else if (shapeType === 'polygon') {
      // 다각형: 클릭-클릭-더블클릭 모드
      this.polygonDrawingMode = true;
      this.polygonPoints = [];
      this.polygonMousePos = null;
      this.container.style.cursor = 'crosshair';
    } else {
      this.textboxPlacementMode = true;
      this.textboxPlacementDrag = null;
      this.container.style.cursor = 'crosshair';
    }
  }

  /** 다각형 그리기: 꼭짓점 추가 (클릭) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public polygonAddPoint(clientX: number, clientY: number): void {
    this.polygonPoints.push({ x: clientX, y: clientY });
    this.updatePolygonOverlay(clientX, clientY);
  }

  /** 다각형 그리기: 마우스 이동 시 프리뷰 갱신 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updatePolygonOverlay(mx: number, my: number): void {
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
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishPolygonDrawing(): void {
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
    const pageDisplayWidth = this.virtualScroll.getPageWidth(pageIdx);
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
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cancelPolygonDrawing(): void {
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
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cancelTextboxPlacement(): void {
    this.textboxPlacementMode = false;
    this.textboxPlacementDrag = null;
    this.hideTextboxPlacementOverlay();
    this.container.style.cursor = '';
  }

  /** 도형 배치 오버레이 표시/갱신 (도형 타입별 SVG) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public showTextboxPlacementOverlay(x1: number, y1: number, x2: number, y2: number, shiftKey = false): void {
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
  private hideTextboxPlacementOverlay(): void {
    if (this.textboxPlacementOverlay) {
      this.textboxPlacementOverlay.remove();
      this.textboxPlacementOverlay = null;
    }
  }

  /** 글상자 배치 완료: 마우스업 시 호출 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishTextboxPlacement(e: MouseEvent): void {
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

  /** 표 객체 선택 모드에서 방향키로 표 위치 이동 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public moveSelectedTable(key: 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight'): void {
    _table.moveSelectedTable.call(this, key);
  }

  /** 그림 객체 선택 모드에서 방향키로 그림 위치 이동 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public moveSelectedPicture(key: 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight'): void {
    _table.moveSelectedPicture.call(this, key);
  }

  /** 그림 객체 선택 모드에서 Shift+방향키로 개체 크기 조절 (#1231) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public resizeSelectedPicture(key: 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight'): void {
    _picture.resizeSelectedPicture.call(this, key);
  }

  /** 마우스 드래그로 표 이동 — 드래그 중 갱신 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateMoveDrag(e: MouseEvent): void {
    _table.updateMoveDrag.call(this, e);
  }

  /** 마우스 드래그로 표 이동 — 드래그 종료 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishMoveDrag(): void {
    _table.finishMoveDrag.call(this);
  }

  /** 셀 선택 모드에서 Ctrl+방향키로 셀 크기 조절 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public resizeCellByKeyboard(key: 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight'): void {
    _table.resizeCellByKeyboard.call(this, key);
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public resizeTableProportional(key: 'ArrowUp' | 'ArrowDown' | 'ArrowLeft' | 'ArrowRight'): void {
    _table.resizeTableProportional.call(this, key);
  }

  /** 마우스 버튼 놓기: 드래그 선택 종료 */
  private onMouseUp(_e: MouseEvent): void {
    _mouse.onMouseUp.call(this, _e);
  }

  /** [Task #2759] 직선 끝점 드래그 종료 — 끝점 이동을 Undo 히스토리에 기록 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishLineEndpointDrag(): void {
    _mouse.finishLineEndpointDrag.call(this);
  }

  /** [#10403] 표 손잡이 크기 끌기 취소(Esc) — 문서는 그대로, 표 개체 선택은 유지. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cancelTableHandleDrag(): void {
    _mouse.cancelTableHandleDrag.call(this);
  }

  /** 마우스 이벤트에서 hitTest 결과를 반환한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public hitTestFromEvent(e: MouseEvent): DocumentPosition | null {
    return this.hitTestFromClientPoint(e.clientX, e.clientY);
  }

  /** 화면 좌표에서 hitTest 결과를 반환한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public hitTestFromClientPoint(clientX: number, clientY: number): DocumentPosition | null {
    const pagePoint = this.pagePointFromClientPoint(clientX, clientY);
    if (!pagePoint) return null;
    try {
      return this.wasm.hitTest(pagePoint.pageIdx, pagePoint.pageX, pagePoint.pageY);
    } catch {
      return null;
    }
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public pagePointFromClientPoint(clientX: number, clientY: number): PagePoint | null {
    const zoom = this.viewportManager.getZoom();
    const scrollContent = this.container.querySelector('#scroll-content');
    if (!scrollContent) return null;
    const contentRect = scrollContent.getBoundingClientRect();
    // [Task #661 + #685+#689 통합] PR #718 영역 의 clientX/Y parameter 영역 +
    // PR #693 영역 의 getPageAtPoint (그리드 모드 click 좌표 정합) 보존.
    const contentX = clientX - contentRect.left;
    const contentY = clientY - contentRect.top;
    const pageIdx = this.virtualScroll.getPageAtPoint(contentX, contentY);
    const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
    const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, scrollContent.clientWidth);
    const pageX = (contentX - pageLeft) / zoom;
    const pageY = (contentY - pageOffset) / zoom;
    return { pageIdx, pageX, pageY };
  }

  private getPageInfoForDrop(pageIdx: number): PageInfo | null {
    try {
      return this.wasm.getPageInfo(pageIdx);
    } catch {
      return null;
    }
  }

  /** 화면 좌표에서 각주/미주 내부 hitTest 결과를 반환한다. */
  private footnoteHitTestFromClientPoint(clientX: number, clientY: number): {
    pageIdx: number;
    hit: {
      hit: boolean;
      fnParaIndex?: number;
      charOffset?: number;
      footnoteIndex?: number;
      cursorRect?: { pageIndex: number; x: number; y: number; height: number };
    };
  } | null {
    const zoom = this.viewportManager.getZoom();
    const scrollContent = this.container.querySelector('#scroll-content');
    if (!scrollContent) return null;
    const contentRect = scrollContent.getBoundingClientRect();
    const contentX = clientX - contentRect.left;
    const contentY = clientY - contentRect.top;
    const pageIdx = this.virtualScroll.getPageAtPoint(contentX, contentY);
    const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
    const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, scrollContent.clientWidth);
    const pageX = (contentX - pageLeft) / zoom;
    const pageY = (contentY - pageOffset) / zoom;
    try {
      return { pageIdx, hit: this.wasm.hitTestInFootnote(pageIdx, pageX, pageY) };
    } catch {
      return null;
    }
  }

  /** 화면 좌표에서 현재 머리말/꼬리말 내부 hitTest 결과를 반환한다. */
  private headerFooterHitTestFromClientPoint(clientX: number, clientY: number): {
    pageIdx: number;
    hit: {
      hit: boolean;
      sectionIndex?: number;
      applyTo?: number;
      paraIndex?: number;
      charOffset?: number;
      cursorRect?: { pageIndex: number; x: number; y: number; height: number };
    };
  } | null {
    if (!this.cursor.isInHeaderFooter()) return null;
    const pagePoint = this.pagePointFromClientPoint(clientX, clientY);
    if (!pagePoint) return null;
    try {
      return {
        pageIdx: pagePoint.pageIdx,
        hit: this.wasm.hitTestInHeaderFooterTarget(
          pagePoint.pageIdx,
          this.cursor.hfSectionIdx,
          this.cursor.headerFooterMode === 'header',
          this.cursor.hfApplyTo,
          pagePoint.pageX,
          pagePoint.pageY,
        ),
      };
    } catch {
      return null;
    }
  }

  /** 텍스트 선택 드래그를 시작한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public startTextSelectionDrag(e: MouseEvent): void {
    this.isDragging = true;
    this.dragLastClientX = e.clientX;
    this.dragLastClientY = e.clientY;
    document.addEventListener('mousemove', this.onMouseMoveBound);
  }

  /** 텍스트 선택 드래그 포인터 좌표를 갱신한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateTextSelectionDragPointer(e: MouseEvent): void {
    this.dragLastClientX = e.clientX;
    this.dragLastClientY = e.clientY;
    this.updateTextSelectionDragAutoScroll();
  }

  /** 마지막 포인터 좌표 기준으로 드래그 선택 focus를 갱신한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateTextSelectionDragFromPointer(): void {
    if (!this.isDragging) return;

    if (this.cursor.isInHeaderFooter()) {
      const hfHit = this.headerFooterHitTestFromClientPoint(
        this.dragLastClientX,
        this.dragLastClientY,
      );
      if (
        hfHit?.hit.hit
        && hfHit.hit.sectionIndex === this.cursor.hfSectionIdx
        && hfHit.hit.applyTo === this.cursor.hfApplyTo
        && hfHit.hit.paraIndex !== undefined
        && hfHit.hit.charOffset !== undefined
      ) {
        this.cursor.setHfCursorPosition(
          hfHit.hit.paraIndex,
          hfHit.hit.charOffset,
        );
        this.updateCaretDuringDrag();
      }
      return;
    }

    if (this.cursor.isInFootnote()) {
      const fnHit = this.footnoteHitTestFromClientPoint(this.dragLastClientX, this.dragLastClientY);
      if (
        fnHit?.hit.hit &&
        fnHit.hit.footnoteIndex === this.cursor.fnFootnoteIndex &&
        fnHit.hit.fnParaIndex !== undefined &&
        fnHit.hit.charOffset !== undefined
      ) {
        this.cursor.setFnCursorPosition(fnHit.hit.fnParaIndex, fnHit.hit.charOffset);
        this.updateCaretDuringDrag();
      }
      return;
    }

    const hit = this.hitTestFromClientPoint(this.dragLastClientX, this.dragLastClientY);
    if (hit && hit.paragraphIndex < 0xFFFFFF00) {
      // [Issue #669] 셀 내부 드래그: anchor와 같은 셀 컨텍스트인 경우만 커서 이동.
      // 셀↔본문 혼합은 선택 렌더링 불가이므로 무시 (셀 내 선택 유지).
      const sel = this.cursor.getSelection();
      if (sel) {
        const anchorInCell = sel.anchor.parentParaIndex !== undefined;
        const hitInSameCell = anchorInCell &&
          hit.parentParaIndex === sel.anchor.parentParaIndex &&
          hit.controlIndex === sel.anchor.controlIndex &&
          hit.cellIndex === sel.anchor.cellIndex;
        if (anchorInCell && !hitInSameCell) {
          return;
        }
      }
      this.cursor.moveToHit(hit);
      this.updateCaretDuringDrag();
    }
  }

  /** 텍스트 선택 드래그를 종료한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public stopTextSelectionDrag(): void {
    this.isDragging = false;
    this.cellSelectionDragCandidate = null;
    document.removeEventListener('mousemove', this.onMouseMoveBound);
    this.stopTextSelectionDragAutoScroll();
  }

  private getTextSelectionDragScrollDeltaY(): number {
    const rect = this.container.getBoundingClientRect();
    const topEdge = rect.top + DRAG_SCROLL_EDGE_PX;
    const bottomEdge = rect.top + this.container.clientHeight - DRAG_SCROLL_EDGE_PX;
    const clientY = this.dragLastClientY;

    if (clientY < topEdge) {
      return -this.scaleTextSelectionDragScrollStep(topEdge - clientY);
    }
    if (clientY > bottomEdge) {
      return this.scaleTextSelectionDragScrollStep(clientY - bottomEdge);
    }
    return 0;
  }

  private scaleTextSelectionDragScrollStep(distance: number): number {
    const ratio = Math.min(1, Math.max(0, distance / DRAG_SCROLL_EDGE_PX));
    return Math.round(DRAG_SCROLL_MIN_STEP_PX + (DRAG_SCROLL_MAX_STEP_PX - DRAG_SCROLL_MIN_STEP_PX) * ratio);
  }

  private updateTextSelectionDragAutoScroll(): void {
    if (!this.isDragging) {
      this.stopTextSelectionDragAutoScroll();
      return;
    }
    if (this.getTextSelectionDragScrollDeltaY() === 0) {
      this.stopTextSelectionDragAutoScroll();
      return;
    }
    if (!this.dragAutoScrollRafId) {
      this.dragAutoScrollRafId = requestAnimationFrame(() => this.runTextSelectionDragAutoScroll());
    }
  }

  private runTextSelectionDragAutoScroll(): void {
    this.dragAutoScrollRafId = 0;
    if (!this.isDragging) return;

    const deltaY = this.getTextSelectionDragScrollDeltaY();
    if (deltaY === 0) return;

    const before = this.container.scrollTop;
    const maxScrollTop = Math.max(0, this.container.scrollHeight - this.container.clientHeight);
    this.container.scrollTop = Math.max(0, Math.min(maxScrollTop, before + deltaY));

    if (this.container.scrollTop === before) return;

    this.updateTextSelectionDragFromPointer();
    this.dragAutoScrollRafId = requestAnimationFrame(() => this.runTextSelectionDragAutoScroll());
  }

  private stopTextSelectionDragAutoScroll(): void {
    if (this.dragAutoScrollRafId) {
      cancelAnimationFrame(this.dragAutoScrollRafId);
      this.dragAutoScrollRafId = 0;
    }
  }

  /** 클릭 좌표가 표 외곽 경계선 위인지 판별한다 (페이지 좌표 기준) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isTableBorderClick(
    pageIdx: number,
    pageX: number, pageY: number,
    sec: number, ppi: number, ci: number,
  ): boolean {
    try {
      const bbox = this.wasm.getTableBBoxAtPage(sec, ppi, ci, pageIdx);
      return isPointNearBoxBorder(pageX, pageY, bbox);
    } catch {
      return false;
    }
  }

  /**
   * [#7442] 클릭 좌표가 중첩 표 외곽 경계선 위인지 판별한다 (페이지 좌표 기준).
   * `cellPath`(깊이 ≥2)가 가리키는 안쪽 표의 칸 bbox 합집합에 같은 테두리
   * 임계값을 적용한다 — 평면 `getTableBBoxAtPage` 는 최외곽 표만 돌려줘
   * 안쪽 표 외곽을 못 잡는다.
   */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isNestedTableBorderClick(
    pageIdx: number,
    pageX: number, pageY: number,
    sec: number, ppi: number,
    cellPath: { controlIndex: number; cellIndex: number; cellParaIndex: number }[],
  ): boolean {
    try {
      const bboxes = this.wasm.getTableCellBboxesByPath(sec, ppi, JSON.stringify(cellPath));
      const cells = bboxes.filter((b: { pageIndex: number }) => b.pageIndex === pageIdx);
      if (cells.length === 0) return false;
      let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
      for (const c of cells) {
        minX = Math.min(minX, c.x);
        minY = Math.min(minY, c.y);
        maxX = Math.max(maxX, c.x + c.w);
        maxY = Math.max(maxY, c.y + c.h);
      }
      return isPointNearBoxBorder(pageX, pageY, { x: minX, y: minY, width: maxX - minX, height: maxY - minY });
    } catch {
      return false;
    }
  }

  /** [Task #919] 클릭 좌표가 (sec, ppi, ci) 글상자의 외곽 경계선 위인지 판정.
   *  isShapeBorderClick(picture 모듈) 의 sec/ppi/ci 변형 — getShapeBBox API 사용
   *  tolerance 5px 한컴 정합 (Native bbox + 5px 안). */
  isShapeBorderClickByRef(
    pageX: number, pageY: number,
    sec: number, ppi: number, ci: number,
  ): boolean {
    try {
      const bbox = this.wasm.getShapeBBox(sec, ppi, ci);
      const tolerance = 5;
      const nearLeft = Math.abs(pageX - bbox.x) <= tolerance;
      const nearRight = Math.abs(pageX - (bbox.x + bbox.width)) <= tolerance;
      const nearTop = Math.abs(pageY - bbox.y) <= tolerance;
      const nearBottom = Math.abs(pageY - (bbox.y + bbox.height)) <= tolerance;
      const inVertRange = pageY >= bbox.y - tolerance && pageY <= bbox.y + bbox.height + tolerance;
      const inHorzRange = pageX >= bbox.x - tolerance && pageX <= bbox.x + bbox.width + tolerance;
      return (nearLeft && inVertRange) || (nearRight && inVertRange) ||
             (nearTop && inHorzRange) || (nearBottom && inHorzRange);
    } catch {
      return false;
    }
  }

  /** [Task #919] 클릭 좌표 근처에 글상자가 있는지 확인 (글상자 바깥에서 외곽 근처 클릭) */
  findShapeByOuterClick(
    pageX: number, pageY: number,
    sec: number, paragraphIndex: number,
  ): { sec: number; ppi: number; ci: number } | null {
    // 현재 문단 및 인접 문단 (±2) 검사 — findTableByOuterClick 동일 패턴
    for (let offset = 0; offset <= 2; offset++) {
      const candidates = offset === 0
        ? [paragraphIndex]
        : [paragraphIndex - offset, paragraphIndex + offset];
      for (const ppi of candidates) {
        if (ppi < 0) continue;
        // Shape 컨트롤은 paragraph 의 어느 위치든 있을 수 있으므로 0..N 시도
        for (let ci = 0; ci < 10; ci++) {
          if (this.isShapeBorderClickByRef(pageX, pageY, sec, ppi, ci)) {
            return { sec, ppi, ci };
          }
        }
      }
    }
    return null;
  }

  /**
   * 클릭 좌표 근처에 표가 있는지 확인한다 (표 바깥에서 클릭한 경우).
   * 페이지 레이아웃의 실제 표 컨트롤 인덱스를 우선 사용하고, 보조로 주변 문단을 검사한다.
   */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public findTableByOuterClick(
    pageIdx: number,
    pageX: number, pageY: number,
    sec: number, paragraphIndex: number,
  ): { sec: number; ppi: number; ci: number } | null {
    try {
      const layout = { controls: this.wasm.getPageControlLayout(pageIdx).controls.filter(isBodyControl) };
      const isNearBorder = (x: number, y: number, w: number, h: number): boolean => {
        return isPointNearBoxBorder(pageX, pageY, { x, y, width: w, height: h });
      };

      for (const item of layout.controls) {
        if (item.type !== 'table') continue;
        if (item.paraIdx === undefined || item.controlIdx === undefined) continue;
        if ((item.secIdx ?? sec) !== sec) continue;
        if (Math.abs(item.paraIdx - paragraphIndex) > 2) continue;
        if (isNearBorder(item.x, item.y, item.w, item.h)) {
          return { sec: item.secIdx ?? sec, ppi: item.paraIdx, ci: item.controlIdx };
        }
      }
    } catch { /* 레이아웃 조회 실패 시 주변 문단 스캔으로 보조 */ }

    // 현재 문단 및 인접 문단 (±2) 검사. 컨트롤 인덱스는 0 고정이 아니므로 일부 범위를 시도한다.
    for (let offset = 0; offset <= 2; offset++) {
      const candidates = offset === 0
        ? [paragraphIndex]
        : [paragraphIndex - offset, paragraphIndex + offset];
      for (const ppi of candidates) {
        if (ppi < 0) continue;
        for (let ci = 0; ci < 10; ci++) {
          if (this.isTableBorderClick(pageIdx, pageX, pageY, sec, ppi, ci)) {
            return { sec, ppi, ci };
          }
        }
      }
    }
    return null;
  }

  /** 표 객체 선택 상태 컨텍스트 메뉴 항목 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public getTableObjectContextMenuItems(): ContextMenuItem[] {
    return [
      { type: 'command', commandId: 'edit:cut' },
      { type: 'command', commandId: 'edit:copy' },
      { type: 'command', commandId: 'edit:paste' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:caption-toggle', label: t('menu.context.caption') },
      { type: 'separator' },
      { type: 'command', commandId: 'table:cell-props', label: t('menu.context.tableProperties') },
      { type: 'separator' },
      // 표 나누기는 커서 행이 분할 기준이라 셀 내부 메뉴에만 둔다 —
      // 객체 선택 상태에는 기준 행이 없다.
      { type: 'command', commandId: 'table:attach' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:delete' },
    ];
  }

  /** [#4694] 선택된 ole 이 데이터 편집 가능한 차트로 해석되는가 — 우클릭당 1회 열거. */
  private isChartDataEditable(ref: SelectedOleRefLike): boolean {
    try {
      const target = chartTargetFromSelection(ref);
      return target !== null && matchChartRef(this.wasm.listCharts(), target) !== null;
    } catch {
      return false;
    }
  }

  /** 그림 객체 선택 컨텍스트 메뉴 항목 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public getPictureObjectContextMenuItems(): ContextMenuItem[] {
    const ref = this.cursor.getSelectedPictureRef();

    // 다중 선택: 개체 묶기 메뉴
    if (this.cursor.isMultiPictureSelection()) {
      return [
        { type: 'command', commandId: 'insert:group-shapes', label: t('menu.context.groupObjects') },
        { type: 'separator' },
        { type: 'command', commandId: 'insert:picture-delete', label: t('menu.context.objectDelete') },
      ];
    }

    const items: ContextMenuItem[] = [
      { type: 'command', commandId: 'edit:cut' },
      { type: 'command', commandId: 'edit:copy' },
      { type: 'command', commandId: 'edit:paste' },
      { type: 'separator' },
    ];
    // native 수식과 레거시 hwpeq5 OLE 모두 편집기로 연다. 후자는 클릭 시 native
    // equation으로 변환되며, 다른 OLE은 코어가 명시적 오류로 거부한다.
    if (ref?.type === 'equation' || ref?.type === 'ole') {
      items.push(
        {
          type: 'command',
          commandId: 'insert:equation-edit',
          label: ref.type === 'ole' ? t('menu.context.equationConvertEdit') : t('menu.context.equationEdit'),
        },
        { type: 'separator' },
      );
    }
    // [#4694] 차트(ole) 객체: 열거·대조가 성공하는 선택에만 데이터 편집 항목을 노출한다.
    if (ref?.type === 'ole' && this.isChartDataEditable(ref)) {
      items.push(
        { type: 'command', commandId: 'insert:chart-data-edit', label: t('menu.context.chartDataEdit') },
        { type: 'separator' },
      );
    }
    items.push(
      { type: 'command', commandId: 'insert:arrange-front' },
      { type: 'command', commandId: 'insert:arrange-forward' },
      { type: 'command', commandId: 'insert:arrange-backward' },
      { type: 'command', commandId: 'insert:arrange-back' },
      { type: 'separator' },
    );
    // 그룹 개체: 개체 풀기
    if (ref?.type === 'group') {
      items.push(
        { type: 'command', commandId: 'insert:ungroup-shapes', label: t('menu.context.ungroupObjects') },
        { type: 'separator' },
      );
    }
    // 그림/도형 객체: 캡션 넣기
    if (ref?.type === 'image' || ref?.type === 'shape') {
      items.push(
        { type: 'command', commandId: 'insert:caption-toggle', label: t('menu.context.caption') },
      );
    }
    items.push(
      { type: 'command', commandId: 'insert:picture-props', label: t('menu.context.objectProperties') },
      { type: 'separator' },
      { type: 'command', commandId: 'insert:picture-delete', label: t('menu.context.objectDelete') },
    );
    return items;
  }

  /** 표 셀 내부 컨텍스트 메뉴 항목 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public getTableContextMenuItems(): ContextMenuItem[] {
    return [
      { type: 'command', commandId: 'edit:cut' },
      { type: 'command', commandId: 'edit:copy' },
      { type: 'command', commandId: 'edit:paste' },
      { type: 'command', commandId: 'edit:format-copy' },
      { type: 'command', commandId: 'edit:format-paste' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:cell-props', label: t('menu.context.cellProperties') },
      { type: 'separator' },
      { type: 'command', commandId: 'table:insert-row-col' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:delete-row-col' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:cell-height-equal' },
      { type: 'command', commandId: 'table:cell-width-equal' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:cell-merge' },
      { type: 'command', commandId: 'table:cell-split' },
      { type: 'command', commandId: 'table:transpose-copy' },
      { type: 'command', commandId: 'table:transpose-paste' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:border-each', label: t('menu.context.borderEach') },
      { type: 'command', commandId: 'table:border-one', label: t('menu.context.borderOne') },
      { type: 'separator' },
      { type: 'command', commandId: 'table:caption-toggle', label: t('menu.context.caption') },
      { type: 'separator' },
      { type: 'command', commandId: 'table:formula' },
      { type: 'separator' },
      { type: 'command', commandId: 'table:split' },
      { type: 'command', commandId: 'table:attach' },
      { type: 'command', commandId: 'table:delete' },
    ];
  }

  /** 일반 컨텍스트 메뉴 항목 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public getDefaultContextMenuItems(): ContextMenuItem[] {
    return [
      { type: 'command', commandId: 'edit:cut' },
      { type: 'command', commandId: 'edit:copy' },
      { type: 'command', commandId: 'edit:paste' },
      { type: 'command', commandId: 'edit:format-copy' },
      { type: 'command', commandId: 'edit:format-paste' },
      { type: 'command', commandId: 'table:transpose-paste' },
      { type: 'separator' },
      { type: 'command', commandId: 'format:char-shape' },
      { type: 'command', commandId: 'format:para-shape' },
      { type: 'separator' },
      { type: 'command', commandId: 'format:para-num-shape', label: t('menu.context.paraNumShape') },
    ];
  }

  /** 특수 키 처리 (Backspace, Enter, 화살표, Ctrl+Z/Y) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public onKeyDown(e: KeyboardEvent): void {
    _keyboard.onKeyDown.call(this, e);
  }

  /**
   * PgUp/PgDn·Home/End 를 포커스 주인과 무관하게 편집기 경로로 처리한다.
   *
   * 편집기 textarea 가 포커스를 잃으면(툴바 버튼·서식 콤보) keydown 이 오지 않아 이
   * 키들이 통째로 무동작이 된다. 전역 폴백(main.ts)이 그때 keydown 을 그대로 넘기는
   * 진입점이다 — 분기 로직을 복제하지 않고 같은 경로를 태워 동작을 하나로 유지한다.
   */
  handleDocumentNavigationKey(e: KeyboardEvent): void {
    if (!this.active) return;
    _keyboard.onKeyDown.call(this, e);
  }

  /** Ctrl/Meta 단축키 처리 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public handleCtrlKey(e: KeyboardEvent): void {
    _keyboard.handleCtrlKey.call(this, e);
  }

  /** Ctrl+A: 전체 선택 */
  private handleSelectAll(): void {
    _keyboard.handleSelectAll.call(this);
  }

  // ─── 클립보드 이벤트 처리 ─────────────────────────────

  /** 복사 이벤트 처리 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public onCopy(e: ClipboardEvent): boolean {
    return _keyboard.onCopy.call(this, e);
  }

  /** 잘라내기 이벤트 처리 */
  private onCut(e: ClipboardEvent): void {
    this.finishIOSInput();
    _keyboard.onCut.call(this, e);
  }

  /** 붙여넣기 이벤트 처리 */
  private onPaste(e: ClipboardEvent): void {
    this.finishIOSInput();
    _keyboard.onPaste.call(this, e);
  }

  // ─── 서식 적용 ─────────────────────────────────────────

  /** 선택 범위에 글자 서식을 적용한다. 선택이 없으면 캐럿 대기 서식으로 예약한다. */
  private applyCharFormat(props: Partial<CharProperties>): void {
    // [#4271 리뷰] cursor.getPosition() 은 머리말/꼬리말·각주 모드 진입 전 본문 위치에
    // 고정돼(Cursor 편집 위치는 hfCharOffset/fnCharOffset 로 별도 추적) 예약 앵커로 쓸 수
    // 없고, 전용 삽입 분기(insertTextInHeaderFooter/insertTextInFootnote)도 예약을 소비하지
    // 않는다 — 그대로 두면 이 모드에서 고른 서식이 모드를 나온 뒤 본문으로 샌다. 아직 지원
    // HF는 Stage 1의 전용 범위 API로 선택된 기존 텍스트만 바꾼다. 선택 없는 다음 입력
    // 서식 예약은 이번 이슈 범위 밖이라 그대로 no-op이다.
    if (this.cursor.isInHeaderFooter()) {
      this.applyCharFormatInHeaderFooterSelection(props);
      return;
    }
    // 각주는 아직 전용 범위 API가 없어 예약 자체를 차단한다.
    if (this.cursor.isInFootnote()) return;
    const block = this.getSelectedCellBlock();
    if (block) {
      // F5 블록에서 Ctrl+클릭으로 모든 셀을 제외한 경우다. 빈 블록을 일반 텍스트
      // 선택 없음으로 fallback하면 앵커 셀 하나를 바꾸므로, history도 만들지 않고 끝낸다.
      if (block.cellIndices.length === 0) return;
      this.applyCharFormatToCellBlock(block, props);
      return;
    }
    // [#4162] getSelectionOrdered() 는 anchor 만 있어도(빈 range) non-null 을 돌려줘
    // ApplyCharFormatCommand 가 to<=from 으로 조용히 no-op 됐다. 실제 범위가 있을 때만
    // 즉시 적용하고, 그 외(선택 없음/빈 선택)는 한컴처럼 다음 삽입 런에 예약한다.
    const sel = this.getNonEmptySelection();
    if (!sel) {
      this.stagePendingCharShape(props);
      return;
    }
    const cmd = new ApplyCharFormatCommand(sel.start, sel.end, props);
    this.executeOperation({ kind: 'command', command: cmd });
  }

  private applyCharFormatInHeaderFooterSelection(props: Partial<CharProperties>): boolean {
    const ordered = this.getNonEmptyHeaderFooterSelection();
    if (!ordered) return false;
    const selection = this.headerFooterSelectionSnapshot(ordered);
    const context: EditContext = {
      mode: 'headerFooter',
      sectionIdx: ordered.end.sectionIdx,
      isHeader: ordered.end.isHeader,
      applyTo: ordered.end.applyTo,
      paraIdx: this.cursor.hfParaIdx,
      charOffset: this.cursor.hfCharOffset,
      previewPage: ordered.previewPage,
    };
    const bodyPosition = this.cursor.getPosition();
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'applyCharFormatInHeaderFooter',
      editContext: context,
      editContextAfter: context,
      selectionBefore: selection,
      selectionAfter: selection,
      operation: (wasm) => {
        wasm.applyCharFormatInHeaderFooter(
          ordered.start.sectionIdx,
          ordered.start.isHeader,
          ordered.start.applyTo,
          ordered.start.paraIdx,
          ordered.start.charOffset,
          ordered.end.paraIdx,
          ordered.end.charOffset,
          JSON.stringify(props),
        );
        return { ...bodyPosition };
      },
    });
    return true;
  }

  /** [#4162][#4271 리뷰] 선택 없이 지정한 글자 서식을 다음 삽입 런에 적용하도록 예약한다.
   *
   * 새 props 를 병합하기 전에 getPendingCharShape() 로 낡은 예약을 먼저 걷어낸다 — 안 그러면
   * A 에서 예약한 서식이 B 로 캐럿이 실제로 이동한 뒤에도 raw 필드에 남아 있다가, B 에서
   * 새로 예약할 때 그대로 병합돼(굵게@A + 색@B) 요청한 적 없는 서식이 B 로 샌다. */
  private stagePendingCharShape(props: Partial<CharProperties>): void {
    this.getPendingCharShape();
    const pending = { ...this.pendingCharShape, ...props };
    if (props.fontIds || props.fontId !== undefined) delete pending.fontSlotIds;
    if (props.fontSlotIds) {
      pending.fontSlotIds = props.fontSlotIds.map((id, slot) => id ?? this.pendingCharShape?.fontSlotIds?.[slot] ?? null);
    }
    this.pendingCharShape = pending;
    this.pendingCharShapeAnchor = this.cursor.getPosition();
  }

  /**
   * 예약된 캐럿 대기 서식을 반환한다. 캐럿이 예약 지점에서 실제로 벗어났으면(탐색·클릭 등
   * 진짜 이동) 예약을 버리고 undefined 를 돌려준다 — 매 이동 지점을 일일이 후킹하는 대신
   * 조회 시점에 위치를 대조하는 지연 검증이다.
   *
   * [#4271 리뷰 후속] 머리말/꼬리말·각주 모드 중에는 앵커가 그대로 유효해도(진입 전 본문
   * 위치와 cursor.getPosition() 이 여전히 같으므로) undefined 를 돌려준다. IME 조합 소비
   * 경로(applyPendingCharShapeToRange)는 모드를 가리지 않고 이 값을 그대로 실제 wasm 범위
   * 적용에 쓰는데, 그 범위는 hfCharOffset/fnCharOffset(모드 내부 오프셋)을 본문 charOffset
   * 인 것처럼 anchor 에 실어 온다 — 걸러내지 않으면 모드 진입 직전 본문에서 예약한 서식이
   * 엉뚱한 본문 오프셋에 실제로 적용된다. 예약 자체는 지우지 않으므로, 모드에 들어갔다
   * 나오기만 하고 진짜 이동이 없었으면(캐럿이 예약 지점 그대로면) 본문 삽입에는 여전히
   * 정상 적용된다.
   */
  getPendingCharShape(): Partial<CharProperties> | undefined {
    if (!this.pendingCharShape || !this.pendingCharShapeAnchor) return undefined;
    if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return undefined;
    if (CursorState.comparePositions(this.cursor.getPosition(), this.pendingCharShapeAnchor) !== 0) {
      this.pendingCharShape = null;
      this.pendingCharShapeAnchor = null;
      return undefined;
    }
    return this.pendingCharShape;
  }

  /** [#4162] Command 를 거치지 않는 삽입(IME 조합)에 예약 서식을 직접 적용한다. */
  applyPendingCharShapeToRange(anchor: DocumentPosition, count: number): boolean {
    const props = this.getPendingCharShape();
    if (!props || count <= 0) return false;
    const textAnchor = this.compositionBodyLogical ? {
      ...anchor,
      charOffset: this.wasm.logicalToTextOffset(anchor.sectionIndex, anchor.paragraphIndex, anchor.charOffset),
    } : anchor;
    // 서식 범위는 텍스트 자리지만 예약은 갱신 전후의 논리 캐럿을 따른다.
    const previous = this.cursor.getPosition();
    applyCharShapeModsToRange(this.wasm, textAnchor, textAnchor.charOffset, textAnchor.charOffset + count, props);
    this.advancePendingCharShapeAnchor(previous, { ...anchor, charOffset: anchor.charOffset + count });
    return true;
  }

  /**
   * [#4162][#4271 리뷰 후속] 삽입으로 캐럿이 전진한 것은 "이동"이 아니므로 예약을 새
   * 위치로 이어간다 — 단, 이번 삽입이 실제로 예약 지점(oldPos)에서 시작했을 때만이다.
   *
   * `desc.command.type === 'insertText'`이기만 하면 호출부(executeOperation)가 무조건
   * 이 메서드를 부르는데, 붙여넣기(pastePlainText)처럼 예약 서식과 무관한 삽입도
   * `insertText` 타입이다. raw `pendingCharShape` 필드만 보고(옛 구현) 무조건 새 위치로
   * 옮기면, A 에서 예약한 뒤 커서가 실제로 C 로 이동해(예약은 이미 낡았지만 아직
   * getPendingCharShape() 로 걸러진 적 없어 필드엔 남아 있는 상태) C 에서 서식과 무관한
   * 삽입(붙여넣기 등)을 해도 그 예약이 삽입 뒤 캐럿 위치로 그대로 딸려가 살아난다.
   * oldPos 가 예약 지점과 다르면 이미 낡은 것이므로 이어가지 않고 버린다.
   */
  private advancePendingCharShapeAnchor(oldPos: DocumentPosition, newPos: DocumentPosition): void {
    if (!this.pendingCharShape || !this.pendingCharShapeAnchor) return;
    if (CursorState.comparePositions(oldPos, this.pendingCharShapeAnchor) !== 0) {
      this.pendingCharShape = null;
      this.pendingCharShapeAnchor = null;
      return;
    }
    this.pendingCharShapeAnchor = { ...newPos };
  }

  /**
   * 셀 블록 안 모든 셀의 모든 문단 전체 범위에 글자 서식을 적용한다.
   *
   * ApplyCharFormatCommand 는 한 셀 안의 문단만 순회한다(cellPathJsonForPara 가 start 의
   * 셀 경로를 재사용). 여러 셀에 걸친 글자 서식 커맨드가 없어서, 같은 블록을 대상으로 하는
   * applyCopiedCellPropsToSelection 과 같은 스냅샷 경로를 쓴다.
   * 근본 해결: ParaFormatEntry 에 셀 좌표를 실어 ApplyCharFormatCommand 가 셀 목록을
   * 받게 하면 셀별 charShapeId 되돌리기가 되고 스냅샷이 필요 없어진다.
   *
   * 빈 문단(len 0)은 건너뛴다 — 본문 텍스트 선택에서도 ApplyCharFormatCommand 가 같은
   * 조건(to <= from)으로 건너뛴다.
   */
  private applyCharFormatToCellBlock(block: SelectedCellBlock, props: Partial<CharProperties>): void {
    const propsJson = JSON.stringify(props);
    const cursorBefore = this.cursor.getPosition();
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'applyCharFormatCellBlock',
      operation: (wasm) => {
        // 셀 수만큼 뮤테이터를 호출하므로 재페이지네이션을 묶는다(#4118).
        wasm.runInBatch(() => {
          for (const cellIdx of block.cellIndices) {
            if (block.cellPath) {
              const path = block.cellPath;
              const paraCount = wasm.getCellParagraphCountByPath(block.sec, block.ppi, JSON.stringify(withCellPathTarget(path, cellIdx)));
              for (let cellParaIdx = 0; cellParaIdx < paraCount; cellParaIdx++) {
                const pathJson = JSON.stringify(withCellPathTarget(path, cellIdx, cellParaIdx));
                const len = wasm.getCellParagraphLengthByPath(block.sec, block.ppi, pathJson);
                if (len <= 0) continue;
                wasm.applyCharFormatInCellByPath(block.sec, block.ppi, pathJson, 0, len, propsJson);
              }
              continue;
            }
            const paraCount = wasm.getCellParagraphCount(block.sec, block.ppi, block.ci, cellIdx);
            for (let cellParaIdx = 0; cellParaIdx < paraCount; cellParaIdx++) {
              const len = wasm.getCellParagraphLength(block.sec, block.ppi, block.ci, cellIdx, cellParaIdx);
              if (len <= 0) continue;
              wasm.applyCharFormatInCell(block.sec, block.ppi, block.ci, cellIdx, cellParaIdx, 0, len, propsJson);
            }
          }
        });
        return { ...cursorBefore };
      },
    });
    // [#4151] 블록 적용 경로는 텍스트 선택 경로의 "적용 → 상태 재조회·방출" 후처리를 타지
    // 않아 툴바 눌림 상태가 이전 값으로 남는다. 적용 직후 앵커 셀 기준으로 방출해 동기화한다.
    try {
      this.eventBus.emit('cursor-format-changed', this.getCharPropertiesAtCellBlockAnchor(block));
    } catch {
      // 문서 상태 경합 시 다음 캐럿 이동에서 자연 동기화
    }
  }

  /** [#4151] 셀 블록 서식의 토글 방향·툴바 상태 기준: 블록 첫 셀의 첫 글자 서식. */
  private getCharPropertiesAtCellBlockAnchor(block: SelectedCellBlock): CharProperties {
    if (block.cellPath) {
      const pathJson = JSON.stringify(withCellPathTarget(block.cellPath, block.cellIndices[0], 0));
      return this.wasm.getCellCharPropertiesAtByPath(block.sec, block.ppi, pathJson, 0);
    }
    return this.wasm.getCellCharPropertiesAt(block.sec, block.ppi, block.ci, block.cellIndices[0], 0, 0);
  }

  /** 토글 서식 적용 (상호 배타 처리 포함) */
  private applyToggleFormat(prop: 'bold' | 'italic' | 'underline' | 'strikethrough' | 'emboss' | 'engrave' | 'outline' | 'superscript' | 'subscript'): void {
    // [#4162] 선택·셀 블록이 없어도(캐럿만) applyCharFormat 이 캐럿 대기 서식으로 예약한다 —
    // 여기서 조기 종료하면 Ctrl+B 등이 다시 무언 no-op 이 된다.
    // 셀 블록에서는 앵커 셀 텍스트의 현재 값이 토글 방향을 정한다. 칸마다 값이 다를 때
    // 블록 전체를 한 방향으로 맞추려면 기준이 하나여야 하고, 텍스트 선택도 같은 기준이다.
    // [#4151] 커서 위치 조회는 셀 블록 모드에서 블록 밖(호스트 문단 등)을 읽어 방금 적용한
    // 서식이 보이지 않는다 — 두 번째 클릭이 해제가 아니라 재적용이 되는 원인. 블록 모드에선
    // 블록 첫 셀의 첫 글자 서식을 기준으로 삼는다. 빈 블록(전 셀 Ctrl+클릭 제외)은 앵커
    // 셀이 없으므로 커서 기준 폴백 — applyCharFormat 이 어차피 빈 블록에서 조기 종료한다.
    const toggleBlock = this.getSelectedCellBlock();
    const current = toggleBlock && toggleBlock.cellIndices.length > 0
      ? this.getCharPropertiesAtCellBlockAnchor(toggleBlock)
      : this.getCharPropertiesAtCursor();

    if (prop === 'emboss') {
      const newVal = !current.emboss;
      const mods: Partial<CharProperties> = { emboss: newVal };
      if (newVal) mods.engrave = false;
      this.applyCharFormat(mods);
    } else if (prop === 'engrave') {
      const newVal = !current.engrave;
      const mods: Partial<CharProperties> = { engrave: newVal };
      if (newVal) mods.emboss = false;
      this.applyCharFormat(mods);
    } else if (prop === 'outline') {
      const curOutline = current.outlineType ?? 0;
      this.applyCharFormat({ outlineType: curOutline ? 0 : 1 });
    } else if (prop === 'superscript') {
      const newVal = !current.superscript;
      const mods: Partial<CharProperties> = { superscript: newVal };
      if (newVal) mods.subscript = false;
      this.applyCharFormat(mods);
    } else if (prop === 'subscript') {
      const newVal = !current.subscript;
      const mods: Partial<CharProperties> = { subscript: newVal };
      if (newVal) mods.superscript = false;
      this.applyCharFormat(mods);
    } else {
      this.applyCharFormat({ [prop]: !current[prop] });
    }
  }

  /**
   * [#4162] 실제로 문자가 선택된 범위만 돌려준다. anchor 만 있고 focus 와 같은 위치
   * (빈 선택, 드래그 없이 클릭만 한 상태)는 선택 없음으로 접는다 — getSelectionOrdered()
   * 는 anchor 유무만 보고 non-null 을 돌려줘, 그대로 쓰면 서식 커맨드가 빈 range 로
   * 조용히 no-op 된다.
   */
  private getNonEmptySelection(): { start: DocumentPosition; end: DocumentPosition } | null {
    const sel = this.cursor.getSelectionOrdered();
    if (!sel) return null;
    if (CursorState.comparePositions(sel.start, sel.end) === 0) return null;
    return sel;
  }

  /** 커서 위치의 글자 서식을 조회한다. 선택이 있으면 선택 첫 글자, 없으면 캐럿 앞 글자 기준. */
  private getCharPropertiesAtCursor(): CharProperties {
    if (this.cursor.isInHeaderFooter()) {
      const selection = this.getNonEmptyHeaderFooterSelection();
      const paraIdx = selection?.start.paraIdx ?? this.cursor.hfParaIdx;
      const charOffset = selection
        ? selection.start.charOffset
        : (this.cursor.hfCharOffset > 0 ? this.cursor.hfCharOffset - 1 : 0);
      return this.wasm.getCharPropertiesInHeaderFooter(
        this.cursor.hfSectionIdx,
        this.cursor.headerFooterMode === 'header',
        this.cursor.hfApplyTo,
        paraIdx,
        charOffset,
      );
    }
    const sel = this.getNonEmptySelection();
    const pos = sel ? sel.start : this.cursor.getPosition();
    // 선택 시작 offset 은 그 자리 글자가 곧 선택 첫 글자다(offset-1 이면 선택 밖을 읽는다).
    // 선택이 없으면 offset이 0인 경우만 그 위치, 아니면 offset-1 위치(커서 앞 글자 기준).
    const queryOffset = sel ? pos.charOffset : (pos.charOffset > 0 ? pos.charOffset - 1 : 0);
    if (pos.parentParaIndex !== undefined) {
      // [#2756] 중첩 표는 최내곽 셀 대상 ...ByPath 로 조회한다. flat controlIndex/cellIndex/
      // cellParaIndex 는 hit-test 가 cellPath[0](최외곽)에서 채우므로 그대로 넘기면 **바깥
      // 셀**의 서식을 읽는다. applyToggleFormat 이 이 값에서 !current[prop] 로 토글 방향을
      // 정하므로(그리고 실제 적용 ApplyCharFormatCommand 는 이미 ...ByPath 로 안쪽 셀에
      // 적용) 방향이 어긋나 Ctrl+B/I 가 거꾸로 동작하고 툴바 표시도 오답이 된다.
      if ((pos.cellPath?.length ?? 0) > 0) {
        return this.wasm.getCellCharPropertiesAtByPath(
          pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath), queryOffset,
        );
      }
      return this.wasm.getCellCharPropertiesAt(
        pos.sectionIndex, pos.parentParaIndex, pos.controlIndex!,
        pos.cellIndex!, pos.cellParaIndex!, queryOffset,
      );
    }
    return this.wasm.getCharPropertiesAt(pos.sectionIndex, pos.paragraphIndex, queryOffset);
  }

  /** 커서 위치 문단에 문단 서식을 적용한다 */
  private applyParaFormat(props: Record<string, unknown>): void {
    try {
      if (this.applyParaFormatInNoteOrHeader(props)) return;
      const targets = this.getParaFormatTargetsAtCursor();
      this.executeParaFormatCommand(targets, props);
    } catch (err) {
      log.warn('[InputHandler] applyParaFormat 실패:', err);
    }
  }

  /**
   * 머리말/꼬리말·각주 문단에 문단 서식을 적용한다. 해당 문맥이 아니면 false.
   *
   * 코어에는 `applyParaFormatInHf` / `applyParaFormatInFootnote` 가 이미 있는데 호출하는
   * 곳이 없었다 — `getParaFormatTargetsForRange` 가 두 문맥에서 빈 배열을 반환해 정렬·줄
   * 간격이 아무 반응 없이 끝났다. 조회 쪽(`getParaProperties`)은 두 문맥을 정확히 분기하고
   * 있어 툴바 표시만 맞고 적용은 안 되는 상태였다.
   *
   * `ApplyParaFormatCommand` 의 되돌리기는 문단 모양 ID 를 `setParaShapeId` /
   * `setCellParaShapeId` 로 복원하는데 이 두 문맥용 setter 가 코어에 없다. 되돌리기를
   * 포기하지 않으려고 표 구조 변경과 같은 스냅샷 경로를 쓴다.
   * 근본 해결: 코어에 `setParaShapeIdInHf` / `setParaShapeIdInFootnote` 를 추가하고
   * `ParaFormatTarget` 에 두 갈래를 넣어 네 문맥(본문/셀/머리말/각주)을 한 커맨드로 통일한다.
   */
  private applyParaFormatInNoteOrHeader(props: Record<string, unknown>): boolean {
    const cur = this.cursor;
    const propsJson = JSON.stringify(props);
    const cursorBefore = cur.getPosition();

    if (cur.isInHeaderFooter()) {
      const isHeader = cur.headerFooterMode === 'header';
      const sectionIdx = cur.hfSectionIdx;
      const applyTo = cur.hfApplyTo;
      const hfParaIdx = cur.hfParaIdx;
      const hfCharOffset = cur.hfCharOffset;
      this.executeOperation({
        kind: 'snapshot',
        operationType: 'applyParaFormatInHf',
        editContext: {
          mode: 'headerFooter',
          sectionIdx,
          isHeader,
          applyTo,
          paraIdx: hfParaIdx,
          charOffset: hfCharOffset,
          previewPage: cur.hfPreviewPage,
        },
        operation: (wasm) => {
          wasm.applyParaFormatInHf(sectionIdx, isHeader, applyTo, hfParaIdx, propsJson);
          return { ...cursorBefore };
        },
      });
      return true;
    }

    if (cur.isInFootnote()) {
      // 인자 축은 조회 쪽(getParaProperties)과 같다 — sec / para / controlIdx / innerParaIdx.
      const sectionIdx = cur.fnSectionIdx;
      const paraIdx = cur.fnParaIdx;
      const controlIdx = cur.fnControlIdx;
      const innerParaIdx = cur.fnInnerParaIdx;
      const charOffset = cur.fnCharOffset;
      const footnoteIndex = cur.fnFootnoteIndex;
      const pageNum = cur.fnPageNum;
      this.executeOperation({
        kind: 'snapshot',
        operationType: 'applyParaFormatInFootnote',
        editContext: {
          mode: 'footnote',
          sectionIdx,
          paraIdx,
          controlIdx,
          footnoteIndex,
          pageNum,
          innerParaIdx,
          charOffset,
        },
        operation: (wasm) => {
          wasm.applyParaFormatInFootnote(sectionIdx, paraIdx, controlIdx, innerParaIdx, propsJson);
          return { ...cursorBefore };
        },
      });
      return true;
    }

    return false;
  }

  private executeParaFormatCommand(targets: ParaFormatTarget[], props: Record<string, unknown>): boolean {
    if (targets.length === 0) {
      log.info('[InputHandler] 문단 서식 Undo/Redo: unsupported context');
      return false;
    }
    const cmd = new ApplyParaFormatCommand(targets, props as Partial<ParaProperties>, this.cursor.getPosition());
    this.executeOperation({ kind: 'command', command: cmd });
    return true;
  }

  /**
   * F5 셀 블록 선택에 든 셀 목록을 만든다. 블록 선택이 아니면 null.
   *
   * 셀 블록 선택은 cellAnchor/cellFocus 축이라 텍스트 선택(anchor)을 만들지 않는다.
   * 그래서 서식 경로가 getSelectionOrdered() 만 보면 커서가 있는 앵커 셀 하나만 대상이
   * 된다 — 여러 칸을 골라도 첫 칸만 바뀌는 증상.
   */
  private getSelectedCellBlock(): SelectedCellBlock | null {
    const ctx = this.cursor.getCellTableContext();
    const selection = this.cursor.getResolvedCellSelection();
    if (!ctx || !selection) return null;
    const cellPath = ctx.cellPath && ctx.cellPath.length > 1 ? ctx.cellPath : undefined;
    return { sec: ctx.sec, ppi: ctx.ppi, ci: ctx.ci, cellIndices: selection.cellIndices, cellPath };
  }

  /**
   * [Task #6741] 선택한 셀 블록의 내용을 한 번에 지운다.
   *
   * 한컴은 셀 블록에서 `Delete` 를 누르면 선택한 칸들의 글자를 모두 지우고 블록을 유지한다
   * (#6741 실측). 종전 rhwp 에는 이 조작 자체가 없어 `Delete` 가 블록을 해제하고 캐럿에서
   * 한 글자만 지웠다.
   *
   * 지우는 것이 글자만이 아니라 문단·서식·인라인 컨트롤까지라 역연산으로 되돌릴 수 없다 →
   * 스냅샷으로 기록한다(#3230 로드맵의 "내용 보관이 필요한 조작" 분류).
   * 지우기 전 셀 블록을 함께 실어 undo 뒤 복원되게 한다.
   */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public clearSelectedCellBlock(): boolean {
    const block = this.getSelectedCellBlock();
    if (!block || block.cellIndices.length === 0) return false;
    const selection = this.cursor.captureCellSelection();
    const cursorBefore = this.cursor.getPosition();

    this.executeOperation({
      kind: 'snapshot',
      operationType: 'clearCellBlock',
      operation: (wasm) => {
        let changed = false;
        for (const cellIdx of block.cellIndices) {
          // A block can start in an editable cell and span protected cells.
          const properties = block.cellPath
            ? wasm.getCellPropertiesByPath(block.sec, block.ppi, JSON.stringify(block.cellPath), cellIdx)
            : wasm.getCellProperties(block.sec, block.ppi, block.ci, cellIdx);
          if (properties.cellProtect) continue;
          if (block.cellPath) {
            const headJson = JSON.stringify(withCellPathTarget(block.cellPath, cellIdx));
            const paraCount = wasm.getCellParagraphCountByPath(block.sec, block.ppi, headJson);
            const lastPara = Math.max(0, paraCount - 1);
            const lastJson = JSON.stringify(withCellPathTarget(block.cellPath, cellIdx, lastPara));
            const lastLen = wasm.getCellParagraphLengthByPath(block.sec, block.ppi, lastJson);
            if (paraCount <= 1 && lastLen === 0) continue;
            wasm.deleteRangeInCellByPath(block.sec, block.ppi, headJson, 0, 0, lastPara, lastLen);
          } else {
            const paraCount = wasm.getCellParagraphCount(block.sec, block.ppi, block.ci, cellIdx);
            const lastPara = Math.max(0, paraCount - 1);
            const lastLen = wasm.getCellParagraphLength(block.sec, block.ppi, block.ci, cellIdx, lastPara);
            if (paraCount <= 1 && lastLen === 0) continue;
            wasm.deleteRangeInCell(block.sec, block.ppi, block.ci, cellIdx, 0, 0, lastPara, lastLen);
          }
          changed = true;
        }
        // [Task #2370] 이미 빈 칸만 골랐으면 문서가 그대로다 → 기록하지 않는다.
        if (!changed) return null;
        const caretCell = cellAxisPath(cursorBefore).at(-1);
        if (cursorBefore.cellIndex === undefined || !caretCell || !block.cellIndices.includes(caretCell.cellIndex)) {
          return cursorBefore;
        }
        const target: DocumentPosition = {
          ...cursorBefore,
          sectionIndex: block.sec,
          parentParaIndex: block.ppi,
          controlIndex: block.ci,
          cellIndex: caretCell.cellIndex,
          cellPath: block.cellPath && withCellPathTarget(block.cellPath, caretCell.cellIndex),
        };
        return isSameSelectionCellContainer(cursorBefore, target)
          ? cellParagraphPosition(cursorBefore, 0, 0) : cursorBefore;
      },
      selectionBefore: selection ? { mode: 'cellBlock', state: selection } : null,
    });
    return true;
  }

  private getParaFormatTargetsAtCursor(): ParaFormatTarget[] {
    const block = this.getSelectedCellBlock();
    if (block) return this.getParaFormatTargetsForCellBlock(block);
    const sel = this.cursor.getSelectionOrdered();
    if (sel) return this.getParaFormatTargetsForRange(sel.start, sel.end);
    const pos = this.cursor.getPosition();
    return this.getParaFormatTargetsForRange(pos, pos);
  }

  /** 셀 블록 안 모든 셀의 모든 문단을 문단 서식 대상으로 만든다 */
  private getParaFormatTargetsForCellBlock(block: SelectedCellBlock): ParaFormatTarget[] {
    return paraFormatTargetsForCellBlock(
      block,
      (cellIdx) => block.cellPath
        ? this.wasm.getCellParagraphCountByPath(
            block.sec, block.ppi, JSON.stringify(withCellPathTarget(block.cellPath, cellIdx)),
          )
        : this.wasm.getCellParagraphCount(block.sec, block.ppi, block.ci, cellIdx),
    );
  }

  private getParaFormatTargetsForRange(start: DocumentPosition, end: DocumentPosition): ParaFormatTarget[] {
    if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return [];
    if (start.isTextBox || end.isTextBox) return [];
    if ((start.cellPath?.length ?? 0) > 1 || (end.cellPath?.length ?? 0) > 1) {
      if (start.parentParaIndex === undefined || !isSameSelectionCellContainer(start, end)) return [];
      const path = start.cellPath!;
      const first = path[path.length - 1];
      const last = end.cellPath![end.cellPath!.length - 1];
      const targets: ParaFormatTarget[] = [];
      for (let para = Math.min(first.cellParaIndex, last.cellParaIndex);
        para <= Math.max(first.cellParaIndex, last.cellParaIndex); para++) {
        targets.push({
          kind: 'cellPath', sec: start.sectionIndex, parentPara: start.parentParaIndex,
          path: withCellPathTarget(path, first.cellIndex, para),
        });
      }
      return targets;
    }

    const startInCell = start.parentParaIndex !== undefined;
    const endInCell = end.parentParaIndex !== undefined;
    if (startInCell || endInCell) {
      if (!startInCell || !endInCell) return [];
      if (start.sectionIndex !== end.sectionIndex) return [];
      if (start.parentParaIndex !== end.parentParaIndex) return [];
      const startPath = start.cellPath?.[0];
      const endPath = end.cellPath?.[0];
      const startControl = startPath?.controlIndex ?? start.controlIndex;
      const endControl = endPath?.controlIndex ?? end.controlIndex;
      const startCell = startPath?.cellIndex ?? start.cellIndex;
      const endCell = endPath?.cellIndex ?? end.cellIndex;
      const startCellPara = startPath?.cellParaIndex ?? start.cellParaIndex;
      const endCellPara = endPath?.cellParaIndex ?? end.cellParaIndex;
      if (
        startControl === undefined ||
        endControl === undefined ||
        startCell === undefined ||
        endCell === undefined ||
        startCellPara === undefined ||
        endCellPara === undefined ||
        startControl !== endControl ||
        startCell !== endCell
      ) {
        return [];
      }
      const from = Math.min(startCellPara, endCellPara);
      const to = Math.max(startCellPara, endCellPara);
      const targets: ParaFormatTarget[] = [];
      for (let cp = from; cp <= to; cp++) {
        targets.push({
          kind: 'cell',
          sec: start.sectionIndex,
          parentPara: start.parentParaIndex!,
          controlIdx: startControl,
          cellIdx: startCell,
          cellParaIdx: cp,
        });
      }
      return targets;
    }

    if (start.sectionIndex !== end.sectionIndex) return [];
    const from = Math.min(start.paragraphIndex, end.paragraphIndex);
    const to = Math.max(start.paragraphIndex, end.paragraphIndex);
    const targets: ParaFormatTarget[] = [];
    for (let p = from; p <= to; p++) {
      targets.push({ kind: 'body', sec: start.sectionIndex, para: p });
    }
    return targets;
  }

  /** 한컴식 Shift+Tab: 첫 줄 시작 위치를 기준으로 문단 내어쓰기를 설정한다. */
  applyHangingIndentAtCursor(): boolean {
    if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) {
      log.info('[InputHandler] Shift+Tab hanging indent: unsupported note/header context');
      return false;
    }

    const pos = this.cursor.getPosition();
    if (pos.isTextBox || (pos.cellPath?.length ?? 0) > 1) {
      log.info('[InputHandler] Shift+Tab hanging indent: unsupported nested/textbox context');
      return false;
    }

    try {
      let cursorRect: CursorRect | null = this.cursor.getRect();
      let firstLineStartRect: CursorRect;

      if (pos.parentParaIndex !== undefined) {
        const pathEntry = pos.cellPath?.[0];
        const controlIndex = pathEntry?.controlIndex ?? pos.controlIndex;
        const cellIndex = pathEntry?.cellIndex ?? pos.cellIndex;
        const cellParaIndex = pathEntry?.cellParaIndex ?? pos.cellParaIndex;

        if (controlIndex === undefined || cellIndex === undefined || cellParaIndex === undefined) {
          log.warn('[InputHandler] Shift+Tab hanging indent: incomplete cell position', pos);
          return false;
        }

        const firstLineInfo = this.wasm.getLineInfoInCell(
          pos.sectionIndex,
          pos.parentParaIndex,
          controlIndex,
          cellIndex,
          cellParaIndex,
          0,
        );

        if (pos.cellPath?.length === 1) {
          const pathJson = JSON.stringify(pos.cellPath);
          firstLineStartRect = this.wasm.getCursorRectByPath(
            pos.sectionIndex,
            pos.parentParaIndex,
            pathJson,
            firstLineInfo.charStart,
          );
          cursorRect ??= this.wasm.getCursorRectByPath(
            pos.sectionIndex,
            pos.parentParaIndex,
            pathJson,
            pos.charOffset,
          );
        } else {
          firstLineStartRect = this.wasm.getCursorRectInCell(
            pos.sectionIndex,
            pos.parentParaIndex,
            controlIndex,
            cellIndex,
            cellParaIndex,
            firstLineInfo.charStart,
          );
          cursorRect ??= this.wasm.getCursorRectInCell(
            pos.sectionIndex,
            pos.parentParaIndex,
            controlIndex,
            cellIndex,
            cellParaIndex,
            pos.charOffset,
          );
        }

        const format = computeHangingIndentFormat(
          cursorRect.x,
          firstLineStartRect.x,
          pos.cellPath?.length === 1
            ? this.wasm.getCellParaPropertiesAtByPath(
              pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath), 'spacing')
            : this.wasm.getCellParaPropertiesAt(
              pos.sectionIndex, pos.parentParaIndex, controlIndex, cellIndex, cellParaIndex, 'spacing'),
        );
        if (format) {
          this.executeParaFormatCommand(
            [{
              kind: 'cell',
              sec: pos.sectionIndex,
              parentPara: pos.parentParaIndex,
              controlIdx: controlIndex,
              cellIdx: cellIndex,
              cellParaIdx: cellParaIndex,
            }],
            { ...format },
          );
        }
        return true;
      }

      const firstLineInfo = this.wasm.getLineInfo(pos.sectionIndex, pos.paragraphIndex, 0);
      firstLineStartRect = this.wasm.getCursorRect(
        pos.sectionIndex,
        pos.paragraphIndex,
        firstLineInfo.charStart,
      );
      cursorRect ??= this.wasm.getCursorRect(pos.sectionIndex, pos.paragraphIndex, pos.charOffset);

      const format = computeHangingIndentFormat(
        cursorRect.x,
        firstLineStartRect.x,
        this.wasm.getParaPropertiesAt(pos.sectionIndex, pos.paragraphIndex, 'spacing'),
      );
      if (format) {
        this.executeParaFormatCommand(
          [{ kind: 'body', sec: pos.sectionIndex, para: pos.paragraphIndex }],
          { ...format },
        );
      }
      return true;
    } catch (err) {
      log.warn('[InputHandler] Shift+Tab hanging indent 실패:', err);
      return false;
    }
  }

  /** 커서 위치 서식 상태를 Toolbar에 알린다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public emitCursorFormatState(): void {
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
   * 선택 영역을 삭제한다.
   *
   * @param options.deferRecord true 이면 히스토리 기록 없이 직접 실행만 한다 —
   *   붙여넣기 등에서 스냅샷 콜백 안에 들어갈 때 사용. 호출자가 SnapshotCommand 로
   *   기록하므로 중복 엔트리를 방지한다.
   */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public getNonEmptyHeaderFooterSelection(): ReturnType<CursorState['getHeaderFooterSelectionOrdered']> {
    const selection = this.cursor.getHeaderFooterSelectionOrdered();
    if (!selection) return null;
    return CursorState.compareHeaderFooterPositions(selection.start, selection.end) === 0
      ? null
      : selection;
  }

  private headerFooterSelectionSnapshot(
    selection: NonNullable<ReturnType<CursorState['getHeaderFooterSelectionOrdered']>>,
  ): HeaderFooterSelectionSnapshot {
    return {
      mode: 'headerFooter',
      start: { ...selection.start },
      end: { ...selection.end },
      previewPage: selection.previewPage,
    };
  }

  /**
   * 현재 HF 선택(없으면 접힌 캐럿)을 코어의 원자 범위 primitive로 치환한다.
   * typing/IME/paste는 선택을 복원하지 않고, delete/cut만 undo용 선택을 보관한다.
   */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public replaceHeaderFooterSelection(
    replacementText: string,
    options: {
      operationType: string;
      restoreSelectionOnUndo?: boolean;
      allowCollapsed?: boolean;
    },
  ): boolean {
    if (!this.cursor.isInHeaderFooter()) return false;
    const ordered = this.getNonEmptyHeaderFooterSelection();
    if (!ordered && options.allowCollapsed !== true) return false;
    if (!ordered && replacementText.length === 0) return false;

    const isHeader = this.cursor.headerFooterMode === 'header';
    const target = {
      sectionIdx: this.cursor.hfSectionIdx,
      isHeader,
      applyTo: this.cursor.hfApplyTo,
    };
    const collapsed = {
      sectionIdx: target.sectionIdx,
      isHeader: target.isHeader,
      applyTo: target.applyTo,
      paraIdx: this.cursor.hfParaIdx,
      charOffset: this.cursor.hfCharOffset,
    };
    const start = ordered?.start ?? collapsed;
    const end = ordered?.end ?? collapsed;
    const previewPage = this.cursor.hfPreviewPage;
    const contextBefore: EditContext = {
      mode: 'headerFooter',
      ...target,
      paraIdx: this.cursor.hfParaIdx,
      charOffset: this.cursor.hfCharOffset,
      previewPage,
    };
    const selectionBefore = ordered && options.restoreSelectionOnUndo
      ? this.headerFooterSelectionSnapshot(ordered)
      : null;
    const bodyPosition = this.cursor.getPosition();
    let result: { ok: boolean; hfParaIndex: number; charOffset: number } | null = null;
    let succeeded = false;

    this.cursor.clearSelection();
    try {
      this.executeOperation({
        kind: 'snapshot',
        operationType: options.operationType,
        editContext: contextBefore,
        editContextAfter: () => {
          if (!result?.ok) throw new Error('HF 범위 치환 결과가 없습니다');
          return {
            mode: 'headerFooter',
            ...target,
            paraIdx: result.hfParaIndex,
            charOffset: result.charOffset,
            previewPage,
          };
        },
        selectionBefore,
        operation: (wasm) => {
          result = wasm.replaceRangeInHeaderFooter(
            target.sectionIdx,
            target.isHeader,
            target.applyTo,
            start.paraIdx,
            start.charOffset,
            end.paraIdx,
            end.charOffset,
            replacementText,
          );
          if (!result.ok) throw new Error('HF 범위 치환을 코어가 거부했습니다');
          succeeded = true;
          return { ...bodyPosition };
        },
      });
      return succeeded;
    } catch (err) {
      if (ordered) {
        this.cursor.selectHeaderFooterRange(
          ordered.start,
          ordered.end,
          ordered.previewPage,
        );
      }
      log.warn('[InputHandler] HF 범위 치환 실패:', err);
      return false;
    }
  }

  /** IME 조합 시작 전 선택 삭제를 최종 조합 문자열과 같은 snapshot에 묶는다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public beginHeaderFooterSelectionComposition(): boolean {
    const started = this.replaceHeaderFooterSelection('', {
      operationType: 'replaceSelectionInHeaderFooter',
      restoreSelectionOnUndo: false,
    });
    this.headerFooterSelectionComposition = started;
    return started;
  }

  /** 조합 raw mutation이 끝난 뒤 snapshot의 redo 문맥을 최종 HF 캐럿으로 확정한다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishHeaderFooterSelectionComposition(): boolean {
    if (!this.headerFooterSelectionComposition) return false;
    this.headerFooterSelectionComposition = false;
    const cmd = this.history.peekUndoTop();
    if (!(cmd instanceof SubmodeSelectionSnapshotCommand)) return true;
    cmd.updateContextAfter({
      mode: 'headerFooter',
      sectionIdx: this.cursor.hfSectionIdx,
      isHeader: this.cursor.headerFooterMode === 'header',
      applyTo: this.cursor.hfApplyTo,
      paraIdx: this.cursor.hfParaIdx,
      charOffset: this.cursor.hfCharOffset,
      previewPage: this.cursor.hfPreviewPage,
    });
    return true;
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public deleteSelection(options?: { deferRecord?: boolean }): void {
    const hfSelection = this.getNonEmptyHeaderFooterSelection();
    if (hfSelection) {
      // HF paste는 별도 원자 치환 경로를 사용하므로 deferRecord로 분리 삭제하지 않는다.
      if (options?.deferRecord) return;
      this.replaceHeaderFooterSelection('', {
        operationType: 'deleteSelectionInHeaderFooter',
        restoreSelectionOnUndo: true,
      });
      return;
    }
    const sel = this.cursor.getSelectionOrdered();
    if (!sel) return;
    if (!this.canDeleteSelectionInFormMode()) return;

    // [Task #3416] F3 블록이면 확장 단계도 함께 기록한다 — 한컴은 undo 뒤 단계까지 되돌린다.
    const cmd = new DeleteSelectionCommand(sel.start, sel.end, this.cursor.blockSelectionPhase());
    this.cursor.clearSelection();
    if (options?.deferRecord) {
      // 붙여넣기 등 스냅샷 콜백에서 호출될 때 — 히스토리 기록 없이 직접 실행만.
      // 호출자의 SnapshotCommand 가 before-snapshot 으로 전체 undo 를 커버한다.
      //
      // 반환값을 반드시 소비해 JS 커서를 옮긴다 — getPosition() 은 내부 캐시
      // (`{ ...this.position }`)라 WASM 캐럿이 움직여도 갱신되지 않는다. 놓치면
      // 이어지는 붙여넣기가 삭제 **전** 좌표(선택 끝)에 삽입된다(실측:
      // "AAAABBBBCCCC" 에서 BBBB 선택+붙여넣기 → XYZ 가 끝에 붙는다).
      // executeOperation('command') 의 moveTo·resetPreferredX 에 해당하는 최소 배선.
      const newPos = cmd.execute(this.wasm);
      this.cursor.moveTo(newPos);
      this.cursor.resetPreferredX();
    } else {
      this.executeOperation({ kind: 'command', command: cmd });
    }
  }

  /** Undo 처리 */
  private handleUndo(): void {
    this.finishIOSInput();
    if (this.isComposing) {
      this.finalizeCompositionBeforeCommand({ allowSyllableUpgrade: false });
    }
    if (this._earlyCommittedComposition) {
      this._earlyCommittedComposition.allowUpgrade = false;
    }
    this.withCommandErrorBoundary('undo', () => {
      this.flushDeferredPaginationIfNeeded('before-undo', false);
      let newPos: DocumentPosition | null;
      try { newPos = this.history.undo(this.wasm); }
      catch (error) { this.handleCharFormatError(error); return; }
      if (newPos) {
        this.prepareTextMutationBeforeCursor(IMMEDIATE_TEXT_MUTATION_EFFECTS);
        this.clearTableResizeRuntimeCache();
        this.resetDerivedStateAfterHistoryJump();
        // [Task #2337] 방금 되돌린 커맨드가 HF/FN 편집이면 그 커서 모드로 복원(본문 moveTo 대신).
        this.restoreEditContextAfterHistory(this.history.peekRedoTop(), newPos);
        // [Task #3416] 그 위에 "지우기 전 선택" 을 되살린다 — 커서 위치가 정해진 뒤라야
        // anchor 만 더해 범위가 완성된다. redo 쪽에는 두지 않는다(한컴도 redo 는 해제).
        this.restoreSelectionAfterUndo(this.history.peekRedoTop());
        this.caretLayoutReveal.requestFor(this.history.peekRedoTop()?.type ?? '');
        this.afterEdit();
      }
    });
  }

  /** Redo 처리 */
  private handleRedo(): void {
    this.finishIOSInput();
    if (this.isComposing) {
      this.finalizeCompositionBeforeCommand({ allowSyllableUpgrade: true });
    }
    this.withCommandErrorBoundary('redo', () => {
      this.flushDeferredPaginationIfNeeded('before-redo', false);
      let newPos: DocumentPosition | null;
      try { newPos = this.history.redo(this.wasm); }
      catch (error) { this.handleCharFormatError(error); return; }
      if (newPos) {
        if (this._earlyCommittedComposition) {
          this._earlyCommittedComposition.allowUpgrade = false;
        }
        const boundaryHandled = this.prepareTextMutationBeforeCursor(
          this.history.consumeLastExecutionEffects(),
        );
        this.clearTableResizeRuntimeCache();
        this.resetDerivedStateAfterHistoryJump();
        // [Task #2337] 방금 다시 실행한 커맨드가 HF/FN 편집이면 그 커서 모드로 복원.
        this.restoreEditContextAfterHistory(this.history.peekUndoTop(), newPos);
        // HF 부분 서식은 redo 뒤에도 같은 논리 선택을 유지한다. 삭제·치환은 metadata가 없어
        // 해제된 상태로 남는다.
        this.restoreSelectionAfterRedo(this.history.peekUndoTop());
        this.caretLayoutReveal.requestFor(this.history.peekUndoTop()?.type ?? '');
        this.afterEdit(!boundaryHandled);
      }
    });
  }

  /**
   * [Task #2337] undo/redo 후 편집 컨텍스트(본문 vs HF/FN) 복원.
   *
   * 본문 커맨드(editContext 없음)는 기존대로 HF/FN 모드를 빠져나오고 본문 커서를
   * 이동한다. HF/FN 편집 커맨드는 해당 모드로 (재)진입해 커서 오프셋을 복원하며,
   * 이때 본문 moveTo 는 건너뛴다(HF/FN 커서는 별도 상태라 본문 위치 이동이 부적합).
   * 모드 전환 시 mode-change 이벤트를 emit 해 툴바/오버레이가 따라오게 한다.
   * enterHeaderFooterMode/enterFootnoteMode 는 _savedBodyPosition 을 덮어쓰므로 이미
   * 같은 모드일 때는 재진입하지 않고 switch/set 만 한다.
   */
  private restoreEditContextAfterHistory(cmd: EditCommand | null, bodyPos: DocumentPosition): void {
    const ctx: EditContext | null = cmd?.editContext?.() ?? null;

    if (ctx?.mode === 'headerFooter') {
      if (this.cursor.isInFootnote()) {
        this.cursor.exitFootnoteMode();
        this.eventBus.emit('footnoteModeChanged', false);
      }
      const sameTarget = this.cursor.isInHeaderFooter()
        && this.cursor.hfSectionIdx === ctx.sectionIdx
        && (this.cursor.headerFooterMode === 'header') === ctx.isHeader
        && this.cursor.hfApplyTo === ctx.applyTo;
      if (!sameTarget) {
        if (this.cursor.isInHeaderFooter()) {
          this.cursor.switchHeaderFooterTarget(
            ctx.isHeader,
            ctx.sectionIdx,
            ctx.applyTo,
            ctx.previewPage,
          );
        } else {
          this.cursor.enterHeaderFooterMode(
            ctx.isHeader,
            ctx.sectionIdx,
            ctx.applyTo,
            ctx.previewPage,
          );
        }
        // 진입/전환 양쪽 모두 mode-change 를 알려 툴바/오버레이가 stale 하지 않게 한다.
        emitHeaderFooterModeChanged(this.eventBus, this.cursor);
      }
      this.cursor.setHfCursorPosition(ctx.paraIdx, ctx.charOffset);
      return;
    }

    if (ctx?.mode === 'footnote') {
      if (this.cursor.isInHeaderFooter()) {
        this.cursor.exitHeaderFooterMode();
        emitHeaderFooterModeChanged(this.eventBus, this.cursor);
      }
      const sameTarget = this.cursor.isInFootnote()
        && this.cursor.fnSectionIdx === ctx.sectionIdx
        && this.cursor.fnParaIdx === ctx.paraIdx
        && this.cursor.fnControlIdx === ctx.controlIdx;
      if (!sameTarget) {
        if (this.cursor.isInFootnote()) this.cursor.exitFootnoteMode();
        this.cursor.enterFootnoteMode(ctx.sectionIdx, ctx.paraIdx, ctx.controlIdx, ctx.footnoteIndex, ctx.pageNum);
        this.eventBus.emit('footnoteModeChanged', true);
      }
      this.cursor.setFnCursorPosition(ctx.innerParaIdx, ctx.charOffset);
      return;
    }

    // 본문 커맨드 — HF/FN 모드였으면 빠져나오고 본문 커서 이동.
    if (this.cursor.isInHeaderFooter()) {
      this.cursor.exitHeaderFooterMode();
      emitHeaderFooterModeChanged(this.eventBus, this.cursor);
    }
    if (this.cursor.isInFootnote()) {
      this.cursor.exitFootnoteMode();
      this.eventBus.emit('footnoteModeChanged', false);
    }
    this.cursor.moveTo(bodyPos);
  }

  /**
   * [Task #2303 → #2339] 히스토리 점프(undo/redo)는 문단/컨트롤 구성을 되돌리므로,
   * 위치 기반 파생 상태가 이전 문서를 가리킨 채 stale 로 남아 다음 조작에서 WASM 예외나
   * 무언 오편집을 일으킨다. 커서-소유 파생 상태(개체/표 선택·텍스트 선택·셀 블록 선택)를
   * 여기서 일괄 해제하고, 외부 모듈(find-dialog 등)이 정리할 수 있도록 'history-jumped'
   * 를 emit 한다. 이후 stale 파생 상태는 handleUndo/Redo 수정 없이 이 이벤트를 구독만
   * 하면 된다(계급 2 근절·확장점). 비선택/비활성 항목은 no-op.
   */
  private resetDerivedStateAfterHistoryJump(): void {
    this.f11Field = null;
    // [#2303] 위치 기반 개체/표 선택 ref({sec, ppi, ci})는 undo 로 어긋나 이후 개체 속성
    // 커맨드가 WASM 예외("지정된 컨트롤이 그림이 아닙니다")로 실패 → 선택 모드 해제.
    if (this.cursor.isInPictureObjectSelection()) {
      this.cursor.exitPictureObjectSelection();
      this.pictureObjectRenderer?.clear();
      this.eventBus.emit('picture-object-selection-changed', false);
    }
    if (this.cursor.isInTableObjectSelection()) {
      this.cursor.exitTableObjectSelection();
      this.eventBus.emit('table-object-selection-changed', false);
    }
    // [#2339] 텍스트 선택 anchor/focus 는 undo 로 축소된 문서에서 유령 범위가 되어 이후
    // Bold/Backspace 시 WASM 예외·본 적 없는 범위 무언 삭제를 유발한다. 본문 블록 선택
    // (F3 확장 단계·F5)도 _blockSelectionMode/_expandPhase 가 stale 로 남으면 이후 F5 첫
    // 입력이 모드 종료에만 소비되고 F3 이 미처리 단계로 넘어가므로, 선택만이 아니라 단계까지
    // 초기화하는 exitBlockSelectionMode 로 해제(내부에서 clearSelection 수행 — 안전 최소).
    this.cursor.exitBlockSelectionMode();
    // [#2339] F5 셀 블록 선택은 커서 ctx 해제만으로 stale 병합을 막지만, 하이라이트 DIV 는
    // 렌더러 clear 까지 해야 사라진다(afterEdit·document-changed 경로가 셀 렌더러 미처리) →
    // 고스트 오버레이 제거를 위해 렌더러도 함께 clear.
    this.cursor.exitCellSelectionMode();
    this.cellSelectionRenderer?.clear();
    // [#2339] 외부 위치-기반 파생 상태(find currentHit 등)를 구독으로 정리하는 확장점.
    this.eventBus.emit('history-jumped');
  }

  /**
   * [Task #3416] undo 뒤 "지우기 전 선택" 을 되살린다.
   *
   * 한컴 2024 실측 — 선택을 지우고 undo 하면 지우기 전 범위가 그대로 복원되고(캐럿은 선택 끝),
   * redo 하면 해제된다. 선택 위에 타이핑해 대체한 경우의 undo 는 복원하지 않는다. 그래서 이
   * 복원은 `selectionBefore()` 를 구현한 커맨드(선택 삭제)에만 걸리고, 나머지는
   * `resetDerivedStateAfterHistoryJump` 의 해제가 그대로 최종 상태다.
   *
   * **복원 전에 현재 문서에서 유효한 범위인지 반드시 확인한다.** #2339 가 해제를 넣은 이유가
   * 유령 범위이기 때문이다 — 문서에 없는 anchor/focus 를 세우면 이후 Bold·Backspace 가 본 적
   * 없는 범위를 만진다. 유효하지 않으면 해제된 상태로 둔다(종전 동작).
   */
  private restoreSelectionAfterUndo(cmd: EditCommand | null): void {
    const range = cmd?.selectionBefore?.();
    if (!range) return;
    if ('mode' in range) {
      if (range.mode === 'headerFooter') {
        this.cursor.selectHeaderFooterRange(range.start, range.end, range.previewPage);
      } else if (range.mode === 'cellBlock') {
        // [Task #6741] 한컴은 셀 블록에서 지운 뒤 되돌리면 지우기 전 블록을 되살린다(실측).
        // `resetDerivedStateAfterHistoryJump` 가 방금 해제한 것을 여기서 다시 세운다 —
        // F3 확장 단계를 본문 범위와 같은 호출로 되살리는 것과 같은 자리다.
        // 표가 사라졌거나 범위가 밖으로 나가면 `restoreCellSelection` 이 거절한다(#2339 규약).
        if (this.cursor.restoreCellSelection(range.state)) {
          this.caret.hide();
          this.selectionRenderer.clear();
          this.updateCellSelection();
        }
      }
      return;
    }
    // 구역을 걸치는 범위는 되살리지 않는다 — 한컴 실측을 한 구역 안에서만 했다. 이건 실재
    // 여부가 아니라 "어디까지 맞출지" 의 판단이라 여기 남는다.
    if (range.start.sectionIndex !== range.end.sectionIndex) return;
    // 범위가 현재 문서에 실재하는지는 `selectRange` 가 판정하고 거절한다(#2339 유령 범위
    // 차단은 anchor/focus 소유자의 계약이다). 거절되면 해제된 상태 그대로 둔다.
    // 블록 단계는 범위와 같은 호출로 세운다 — `resetDerivedStateAfterHistoryJump` 의
    // `exitBlockSelectionMode()` 가 방금 0 으로 되돌린 것을 여기서 되살린다.
    this.cursor.selectRange(range.start, range.end, range.blockPhase);
  }

  /** redo 뒤 선택 유지가 명시된 명령(HF 부분 서식)의 범위를 복원한다. */
  private restoreSelectionAfterRedo(cmd: EditCommand | null): void {
    const range = cmd?.selectionAfter?.();
    if (!range) return;
    if ('mode' in range && range.mode === 'headerFooter') {
      this.cursor.selectHeaderFooterRange(range.start, range.end, range.previewPage);
    }
  }

  /**
   * 편집 작업 통합 라우터.
   * 호출부는 OperationDescriptor로 "무엇을 하려는가"만 서술하고,
   * 라우터가 적절한 Undo 전략을 자동 선택한다.
   */
  private commandErrors: CommandErrorBoundary | null = null;
  private readCommandDirty: (() => boolean) | null = null;
  private insideCommandBoundary = false;

  configureCommandErrors(options: { isDirty(): boolean; render(): Promise<void>; publish(payload: CommandErrorV1): void }): void {
    this.readCommandDirty = options.isDirty;
    this.commandErrors = new CommandErrorBoundary({
      generation: () => this.wasm.documentGeneration,
      refresh: async () => {
        await options.render();
        this.updateCaret();
        this.updateViewportOverlayPositions();
      },
      probe: () => {
        if (this.wasm.pageCount < 1 || this.wasm.getSectionCount() < 1) throw new Error('Document unavailable');
        this.cursor.updateRect(true);
        if (!this.cursor.getRect()) throw new Error('Cursor geometry unavailable');
      },
      publish: options.publish,
    });
  }

  getCommandErrorState() { return this.commandErrors?.state() ?? null; }

  private withCommandErrorBoundary(operation: string, run: () => void): void {
    if (!this.commandErrors || this.insideCommandBoundary) { run(); return; }
    const boundary = this.commandErrors;
    boundary.assertReady();
    const sessionId = boundary.sessionId();
    const cursor = this.cursor.recoveryCheckpoint();
    const historyUnchanged = this.history.recoveryCheckpoint();
    const dirty = this.readCommandDirty!();
    const readEditing = () => ({
      pendingCharShape: this.pendingCharShape, pendingCharShapeAnchor: this.pendingCharShapeAnchor,
      fieldStartExitKey: this.fieldStartExitKey, fieldEndExitKey: this.fieldEndExitKey,
      pastedFieldEndOutsidePending: this.pastedFieldEndOutsidePending,
    });
    const editing = structuredClone(readEditing());
    // IME와 지연 pagination의 실행 중 상태는 v1의 성공 증거에 포함되지 않는다.
    const eligible = !this.isComposing && !this.deferredPaginationPending;
    this.history.lastFailureRecovery = 'unknown';
    this.insideCommandBoundary = true;
    try { run(); }
    catch (cause) {
      throw boundary.fail(operation, cause, eligible ? this.history.lastFailureRecovery : 'unknown', {
        restoreEditing: () => {
          cursor.restore();
          Object.assign(this, structuredClone(editing));
          this.pendingTextEditDamage = null;
          this.lastCellKey = null;
          this.protectedCellHitCache = null;
          this.clearTableResizeRuntimeCache();
        },
        editingUnchanged: () => cursor.unchanged() && JSON.stringify(readEditing()) === JSON.stringify(editing),
        historyUnchanged,
        dirtyUnchanged: () => this.readCommandDirty!() === dirty,
      }, sessionId);
    } finally { this.insideCommandBoundary = false; }
  }

  private handleCharFormatError(error: unknown): void {
    if (this.commandErrors) throw error;
    if (!isCharFormatError(error)) throw error;
    log.error(error);
    if (error instanceof CharFormatRecoveryError) {
      // 실패하더라도 부분 변경은 실제 상태다. 화면과 dirty/history UI를 갱신한다.
      this.prepareTextMutationBeforeCursor(IMMEDIATE_TEXT_MUTATION_EFFECTS);
      this.resetDerivedStateAfterHistoryJump();
      this.afterEdit();
    }
    alert(error.message);
  }

  /**
   * 한 단의 일반 본문에서는 중간 페이지 배치가 다음 명령의 입력이 되지 않는다.
   * 개체·필드·단 전환이 있는 문서는 기존 붙여넣기 경로에서 배치를 확정한다.
   */
  private canBatchBodyPaste(): boolean {
    if (this.isFormMode() || this.isComposing || this.pendingCharShape
      || this.hasDeferredPaginationPending() || this.cursor.isInCell()
      || this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return false;
    try {
      if (this.wasm.getSectionCount() !== 1 || this.wasm.getColumnDef(0).columnCount !== 1) return false;
      const controls = this.wasm.getControls();
      return controls.every(({ ctrlId, para }) => para === 0 && (ctrlId === 'secd' || ctrlId === 'cold'))
        && controls.filter(({ ctrlId }) => ctrlId === 'cold').length <= 1;
    } catch {
      // 구조 조회를 지원하지 않는 브리지에서는 기존 경로를 사용한다.
      return false;
    }
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public tryPasteBodyParagraphs(lines: readonly string[]): boolean {
    if (!this.canBatchBodyPaste()) return false;

    this.withCommandErrorBoundary('pastePlainText', () => {
      const commands: EditCommand[] = [];
      let position = this.cursor.getPosition();
      const apply = (command: EditCommand) => {
        position = command.execute(this.wasm);
        command.consumeTextMutationEffects?.();
        commands.push(command);
      };

      // 배치가 실패하면 문서 전체를 되돌린다. 그 전까지 history와 dirty 상태는 건드리지 않는다.
      const checkpoint = this.wasm.saveSnapshot();
      try {
        this.wasm.runInBatch(() => {
          for (const [index, line] of lines.entries()) {
            if (line) apply(new InsertTextCommand(position, line));
            if (index < lines.length - 1) apply(new SplitParagraphCommand(position));
          }
        });
      } catch (error) {
        try {
          this.wasm.restoreSnapshot(checkpoint);
          this.history.lastFailureRecovery = 'restored';
        } catch (rollbackError) {
          this.history.lastFailureRecovery = 'failed';
          throw new AggregateError([error, rollbackError], '평문 붙여넣기 복구 실패');
        }
        throw error;
      } finally {
        this.wasm.discardSnapshot(checkpoint);
      }

      // 기존 삽입·분할의 병합 규칙과 되돌리기 순서를 그대로 사용한다.
      for (const command of commands) this.history.recordWithoutExecute(command, this.wasm);
      this.prepareTextMutationBeforeCursor(IMMEDIATE_TEXT_MUTATION_EFFECTS);
      this.cursor.moveTo(position);
      this.cursor.resetPreferredX();
      this.caretLayoutReveal.requestFor(commands.at(-1)!.type);
      this.afterEdit();
    });
    return true;
  }

  executeOperation(desc: OperationDescriptor): void {
    if (desc.kind !== 'record') this.finishIOSInput();
    this.withCommandErrorBoundary(desc.kind === 'snapshot' ? desc.operationType : desc.command.type, () => {
      if (!this.isOperationAllowedInEditMode(desc)) {
        if (!this.commandErrors) return;
        this.history.lastFailureRecovery = 'rejected';
        throw new Error('현재 편집 모드에서는 명령을 실행할 수 없습니다.');
      }
      switch (desc.kind) {
        case 'command': {
          const beforePos = this.cursor.getPosition();
          const beforePageIndex = this.cursor.getRect()?.pageIndex;
          const keepFieldStartOutside = (desc.command.type === 'insertText' || desc.command.type === 'deleteText')
            && this.isExitedFieldStartPosition(beforePos);
          if (keepFieldStartOutside) {
            this.wasm.clearActiveField();
          }
          let newPos: DocumentPosition;
          try { newPos = this.history.execute(desc.command, this.wasm); }
          catch (error) { this.handleCharFormatError(error); return; }
          this.noteHistoryMutationForEarlyComposition(this.history.peekUndoTop());
          const boundaryHandled = this.prepareTextMutationBeforeCursor(
            this.history.consumeLastExecutionEffects(),
          );
          // 글자/문단 서식 변경은 문서 구조 불변 → 선택 영역 유지
          if (desc.command.type !== 'applyCharFormat' && desc.command.type !== 'applyParaFormat') {
            this.cursor.moveTo(newPos);
            this.cursor.resetPreferredX();
          }
          // [#4162] 삽입으로 캐럿이 전진한 것은 "이동"이 아니므로 예약을 이어간다.
          if (desc.command.type === 'insertText' || desc.command.type === 'splitParagraph'
            || desc.command.type === 'splitParagraphInCell') {
            this.advancePendingCharShapeAnchor(beforePos, newPos);
          }
          if (keepFieldStartOutside) {
            this.markCurrentFieldStartOutside();
          }
          this.caretLayoutReveal.requestFor(desc.command.type);
          this.refreshAfterOperation(desc.meta?.refresh, 'auto', desc.command.type, beforePos, newPos, {
            ...desc.command.getPageLocalTextEditOptions?.(),
            beforePageIndex,
            afterPageIndex: this.cursor.getRect()?.pageIndex,
          }, boundaryHandled);
          break;
        }
        case 'snapshot': {
          const cursorBefore = this.cursor.getPosition();
          // 일반 snapshot은 구조 편집의 본문 복귀 의미를 유지한다. HF/FN 안에서만
          // 문맥을 보존하는 전용 명령을 써서 undo/redo의 대상 범위를 호출부가 드러낸다.
          const hasSelectionContext = desc.editContext !== undefined
            && (
              desc.editContextAfter !== undefined
              || desc.selectionBefore !== undefined
              || desc.selectionAfter !== undefined
            );
          const cmd = desc.editContext
            ? hasSelectionContext
              ? new SubmodeSelectionSnapshotCommand(
                  desc.operationType,
                  cursorBefore,
                  cursorBefore,
                  desc.operation,
                  desc.editContext,
                  desc.editContextAfter ?? desc.editContext,
                  desc.selectionBefore ?? null,
                  desc.selectionAfter ?? null,
                )
              : new SubmodeSnapshotCommand(
                  desc.operationType,
                  cursorBefore,
                  cursorBefore,
                  desc.operation,
                  desc.editContext,
                )
            : new SnapshotCommand(
                desc.operationType,
                cursorBefore,
                cursorBefore,
                desc.operation,
                desc.selectionBefore ?? null,
              );
          const newPos = this.history.execute(cmd, this.wasm);
          const markPastedFieldEndOutside = this.pastedFieldEndOutsidePending;
          // 무변경 경로에서도 pending 플래그는 소비한다 — 남겨 두면 다음 연산으로 샌다.
          this.pastedFieldEndOutsidePending = false;
          // [Task #2370] operation 이 무변경(null)을 알리면 기록도 리프레시도 없다.
          // 문서가 그대로이므로 다시 그릴 것이 없고, 커서도 움직이지 않았다.
          if (cmd.isNoOp()) break;
          this.noteHistoryMutationForEarlyComposition(this.history.peekUndoTop());
          if (cmd instanceof SubmodeSelectionSnapshotCommand) {
            this.restoreEditContextAfterHistory(cmd, newPos);
            this.restoreSelectionAfterRedo(cmd);
          } else {
            this.cursor.moveTo(newPos);
            this.cursor.resetPreferredX();
          }
          this.caretLayoutReveal.requestFor(desc.operationType);
          if (markPastedFieldEndOutside) {
            this.markCurrentFieldEndOutside();
          }
          this.refreshAfterOperation(desc.meta?.refresh, 'full', desc.operationType, cursorBefore, newPos);
          break;
        }
        case 'record': {
          const pos = this.cursor.getPosition();
          this.history.recordWithoutExecute(desc.command, this.wasm);
          this.noteHistoryMutationForEarlyComposition(this.history.peekUndoTop());
          this.refreshAfterOperation(desc.meta?.refresh, 'none', desc.command.type, pos, pos);
          break;
        }
      }
    });
  }

  /**
   * document-agent 전용 two-phase snapshot 경로.
   *
   * 기존 executeOperation은 history commit 직후 document event로 비동기 render를 예약한다.
   * exact command는 host 응답 전에 실제 visible page render가 성공해야 하므로, snapshot을
   * history에 올린 뒤 strict render를 먼저 기다리고 성공할 때만 mutation event를 commit한다.
   */
  async executeDocumentAgentOperation(
    desc: Extract<OperationDescriptor, { kind: 'snapshot' }>,
    render: () => Promise<void>,
  ): Promise<void> {
    if (this._earlyCommittedComposition) {
      this._earlyCommittedComposition.allowUpgrade = false;
    }
    if (!this.isOperationAllowedInEditMode(desc)) {
      throw new Error('현재 편집 모드에서는 document-agent snapshot을 실행할 수 없습니다.');
    }
    const cursorBefore = this.cursor.getPosition();
    const command = new SnapshotCommand(
      desc.operationType,
      cursorBefore,
      cursorBefore,
      desc.operation,
    );
    const newPos = this.history.execute(command, this.wasm);
    if (command.isNoOp()) {
      throw new Error('document-agent snapshot이 mutation 없이 종료되었습니다.');
    }
    this.cursor.moveTo(newPos);
    this.cursor.resetPreferredX();
    this.pendingTextEditDamage = null;
    this.lastCellKey = null;
    this.protectedCellHitCache = null;
    this.clearTableResizeRuntimeCache();

    try {
      await render();
      this.updateCaret();
    } catch (renderError) {
      try {
        const restored = this.history.rollbackUncommittedSnapshot(command.type, this.wasm);
        if (!restored) throw new Error('복구할 최신 snapshot을 찾을 수 없습니다.');
        this.cursor.moveTo(restored);
        this.cursor.resetPreferredX();
        await render();
        this.updateCaret();
      } catch (rollbackError) {
        throw new DocumentAgentRenderCommitError(
          new AggregateError([renderError, rollbackError]),
          false,
        );
      }
      throw new DocumentAgentRenderCommitError(renderError, true);
    }

    // commit 통지는 strict render 뒤에만 낸다. EventBus는 모든 subscriber를 실행한 뒤 첫
    // 예외를 되던지므로, 개별 observer 실패가 이미 성공한 문서 transaction을 뒤집지 않게 한다.
    try {
      this.eventBus.emit('document-mutated', 'document-agent');
    } catch (error) {
      log.error('[InputHandler] document-agent mutation observer 실패:', error);
    }
    try {
      this.eventBus.emit('document-changed', 'document-agent-rendered');
    } catch (error) {
      log.error('[InputHandler] document-agent change observer 실패:', error);
    }
  }

  /** Backspace 처리 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public handleBackspace(pos: DocumentPosition, inCell: boolean): void {
    _text.handleBackspace.call(this, pos, inCell);
  }

  /** Delete 처리 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public handleDelete(pos: DocumentPosition, inCell: boolean): void {
    _text.handleDelete.call(this, pos, inCell);
  }

  /** iOS 폴백 조합 확정 */
  finishIOSInput(): void {
    _text.finishIOSInput.call(this);
  }

  /** IME 조합 시작 */
  private onCompositionStart(): void {
    _text.finishIOSInput.call(this);
    _text.onCompositionStart.call(this);
  }

  /** IME 조합 완료 — 조합 텍스트를 Command로 기록 */
  private onCompositionEnd(event: CompositionEvent): void {
    _text.onCompositionEnd.call(this, event);
  }

  /** 위치에서 텍스트를 읽는다 (본문/셀 자동 분기) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public getTextAt(pos: DocumentPosition, count: number): string {
    return _text.getTextAt.call(this, pos, count);
  }

  /** 텍스트 입력 처리 (textarea input 이벤트) */
  private onInput(e?: Event): void {
    _text.onInput.call(this, e as InputEvent);
  }

  /** 현재 편집 문맥(본문·셀·글상자·머리말/꼬리말·각주)에 확정 텍스트를 삽입한다 */
  insertPlainText(text: string): boolean {
    return _text.insertCommittedText.call(this, text);
  }

  /** 단축키·코드 실행 전 진행 중인 IME 조합을 현재 문맥에서 확정한다 */
  finalizeCompositionBeforeCommand(opts?: { allowSyllableUpgrade?: boolean }): boolean {
    return _text.finalizeCompositionBeforeCommand.call(this, opts);
  }

  /** 조기 확정 직후 실행되는 단일 후속 커맨드를 추적해 #10395 지연 승격 대상을 정확히 한정한다 */
  captureEarlyCompositionFollowup<T>(fn: () => T): T {
    const early = this._earlyCommittedComposition;
    if (!early || !early.allowUpgrade) return fn();
    const prev = this._capturingEarlyFollowup;
    this._capturingEarlyFollowup = true;
    try {
      return fn();
    } finally {
      this._capturingEarlyFollowup = prev;
    }
  }

  private noteHistoryMutationForEarlyComposition(top: EditCommand | null): void {
    const early = this._earlyCommittedComposition;
    if (!early) return;
    if (this._capturingEarlyFollowup
      && early.allowUpgrade
      && early.followupCommand === null
      && top
      && top !== early.command) {
      early.followupCommand = top;
    } else {
      early.allowUpgrade = false;
    }
  }

  /** 위치에 텍스트를 삽입한다 (WASM 직접 호출, IME 조합용) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public insertTextAtRaw(pos: DocumentPosition, text: string): void {
    this.rawTextMutationEffects.add(_text.insertTextAtRaw.call(this, pos, text));
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public replaceTextAtRaw(pos: DocumentPosition, deleteCount: number, text: string): void {
    this.rawTextMutationEffects.add(
      _text.replaceTextAtRaw.call(this, pos, deleteCount, text),
    );
  }

  /** 위치에서 텍스트를 삭제한다 (WASM 직접 호출, IME 조합용) */
  private deleteTextAt(pos: DocumentPosition, count: number): void {
    this.rawTextMutationEffects.add(_text.deleteTextAt.call(this, pos, count));
  }

  /** textarea에 포커스를 설정한다 (iOS 호환) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public focusTextarea(): void {
    if (document.querySelector('.modal-overlay')) return;
    this.textarea.focus();
  }

  /** 편집 후 처리: 재렌더링 + 캐럿 갱신 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public afterEdit(flushDeferredPagination = true, bodyParagraph?: BodyParagraphAddress): void {
    this.pendingTextEditDamage = null;
    if (flushDeferredPagination) {
      this.flushDeferredPaginationIfNeeded('before-full-edit', false);
    } else if (this.deferredPaginationPending) {
      // 가시 쪽을 다시 그린 뒤 기존 idle 정책으로 남은 조판을 마무리한다.
      this.scheduleDeferredPaginationFlush();
    }
    this.lastCellKey = null; // 편집 후 셀 bbox 캐시 무효화
    this.protectedCellHitCache = null;
    // 표 구조 편집(줄/칸 삽입·삭제, 셀 합치기·나누기)은 cachedCellBboxes 의 기하와 cellIdx
    // 번호를 모두 바꾸지만, cachedTableRef 는 {sec, ppi, ci} 라 표 "정체성"만 담아 신선도
    // 검사를 그대로 통과한다. 지우지 않으면 hover marker 가 옛 경계에 그려지고
    // resolveTableResizeHit → startResizeDrag 가 옛 번호의 cellIdx 로 엉뚱한 행을 리사이즈한다.
    // undo/redo 경로가 이미 같은 이유로 이 루틴을 부른다.
    this.clearTableResizeRuntimeCache();
    this.eventBus.emit('document-mutated', 'input-handler-edit');
    this.eventBus.emit('document-changed', undefined, bodyParagraph);
    this.updateCaret();
  }

  /** 국소 텍스트 편집으로 바뀐 페이지 canvas를 갱신한다. */
  private afterPageLocalEdit(bodyParagraph?: BodyParagraphAddress): void {
    const { affectedPageIndex, focusedPagePatch, documentPaginationPending } = this.pendingTextEditDamage ?? {};
    this.pendingTextEditDamage = null;
    if (this.flushDeferredPaginationForCellOverflow()) return;

    const pageIndex = affectedPageIndex ?? this.cursor.getRect()?.pageIndex;
    if (bodyParagraph && documentPaginationPending && affectedPageIndex === undefined
      && !this.bodyParagraphFitsPage(bodyParagraph, pageIndex)) {
      // 쪽 경계가 유지돼도 다음 쪽의 문단 조각이 새로운 글자를 그려야 할 수 있다.
      this.afterEdit(false, bodyParagraph);
      return;
    }

    // 텍스트 입력은 셀 폭을 바꾸지 않으므로 눈금자 셀 bbox 캐시를 무효화하지 않는다.
    this.protectedCellHitCache = null;
    this.eventBus.emit('document-mutated', 'input-handler-edit');
    if (typeof pageIndex === 'number' && Number.isInteger(pageIndex) && pageIndex >= 0) {
      this.eventBus.emit('document-page-invalidated', {
        pageIndex,
        reason: 'text-edit',
        ...(bodyParagraph ? { bodyParagraph } : {}),
        ...(focusedPagePatch?.pageIndex === pageIndex ? { focusedPagePatch } : {}),
      });
    } else {
      this.eventBus.emit('document-changed');
    }
    if (this.deferredPaginationPending) {
      this.scheduleDeferredPaginationFlush();
    }
    this.updateCaret();
  }

  private bodyParagraphFitsPage({ sectionIndex, paragraphIndex }: BodyParagraphAddress, pageIndex?: number): boolean {
    if (pageIndex === undefined) return false;
    try {
      const length = this.wasm.getParagraphLength(sectionIndex, paragraphIndex);
      return this.wasm.getCursorRect(sectionIndex, paragraphIndex, 0).pageIndex === pageIndex
        && this.wasm.getCursorRect(sectionIndex, paragraphIndex, length).pageIndex === pageIndex;
    } catch {
      return false;
    }
  }

  /** 셀 안 새 줄이 기존 가시 높이를 넘으면 즉시 전체 표 레이아웃을 다시 계산한다. */
  private flushDeferredPaginationForCellOverflow(): boolean {
    if (!this.cursor.getRect()?.cellOverflowed) return false;

    this.cancelDeferredPaginationFlush();
    this.deferredPaginationRunner.cancel();
    try {
      this.wasm.flushDeferredPagination();
      this.deferredPaginationPending = false;
      this.cursor.invalidateFocusedCellCursorGeometry();
      this.lastCellKey = null;
      this.protectedCellHitCache = null;
      this.eventBus.emit('document-mutated', 'input-handler-cell-overflow');
      this.eventBus.emit('document-changed', 'cell-overflow-pagination');
      this.cursor.moveTo(this.cursor.getPosition());
      this.updateCaret();
      return true;
    } catch (err) {
      log.warn('[InputHandler] 셀 overflow 페이지네이션 flush 실패:', err);
      return false;
    }
  }

  private scheduleDeferredPaginationFlush(): void {
    this.cancelDeferredPaginationFlush();
    this.deferredPaginationPending = true;
    if (!this.shouldAutoFlushDeferredPagination()) return;
    this.deferredPaginationFlushTimer = setTimeout(() => {
      this.flushDeferredPaginationIfNeeded('idle-auto');
    }, DOCUMENT_PAGINATION_IDLE_FLUSH_DELAY_MS);
  }

  /**
   * [#3412] idle 자동 flush 대상 여부.
   *
   * 전진 중인 재개형 잡이 있으면 idle flush 는 그 잡을 취소하고 같은 일을 동기로 다시
   * 하는 셈이라 예약하지 않는다. 문서 크기 상한은 위 상수 주석 참조.
   */
  private shouldAutoFlushDeferredPagination(): boolean {
    if (this.deferredPaginationRunner.hasPendingWork()) return false;
    return this.wasm.pageCount <= DOCUMENT_PAGINATION_IDLE_FLUSH_PAGE_LIMIT;
  }

  private cancelDeferredPaginationFlush(): void {
    if (this.deferredPaginationFlushTimer) {
      clearTimeout(this.deferredPaginationFlushTimer);
      this.deferredPaginationFlushTimer = null;
    }
  }

  /** deferred mutation을 cursor lookup 전에 등록하고 flow 경계에서는 resumable job을 시작한다. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public prepareTextMutationBeforeCursor(effects: TextMutationEffects): boolean {
    this.pendingTextEditDamage = effects;
    const hasTextMutation = effects.documentPaginationPending
      || effects.flowChanged
      || effects.paginationCompleted;
    if (effects.focusedCursorGeometry) {
      this.cursor.prepareFocusedCellCursorGeometry(
        effects.focusedCursorGeometry, this.isComposing ? this.compositionAnchor : null,
      );
    } else if (hasTextMutation) {
      this.cursor.invalidateFocusedCellCursorGeometry();
    }

    if (effects.paginationCompleted) {
      this.cancelDeferredPaginationFlush();
      this.deferredPaginationRunner.cancel();
      this.deferredPaginationPending = false;
    }
    if (effects.flowChanged && effects.paginationCompleted) return true;
    if (!effects.documentPaginationPending) return false;

    const replacesPendingJob = this.deferredPaginationRunner.hasPendingWork();
    this.cancelDeferredPaginationFlush();
    this.deferredPaginationPending = true;
    if (!effects.flowChanged && !replacesPendingJob) return false;

    // 최초 admission은 고정 timer target을 유지하고, active restart만 마지막 입력까지 합친다.
    this.deferredPaginationRunner.requestStart(
      DOCUMENT_PAGINATION_RESTART_COALESCE_DELAY_MS,
      DOCUMENT_PAGINATION_INITIAL_START_DELAY_MS,
      DOCUMENT_PAGINATION_POST_FIRST_STEP_DELAY_MS,
    );
    return true;
  }

  private completeResumablePagination(_pageCount: number): void {
    this.cancelDeferredPaginationFlush();
    this.deferredPaginationPending = false;
    this.lastCellKey = null;
    this.protectedCellHitCache = null;
    this.eventBus.emit('document-mutated', 'input-handler-resumable-pagination');
    this.eventBus.emit('document-changed', 'deferred-pagination-complete');
    const position = this.cursor.getPosition();
    this.cursor.invalidateFocusedCellCursorGeometry();
    this.cursor.moveTo(position);
    this.updateCaret();
  }

  private fallbackFromResumablePagination(): void {
    // 구버전 WASM 또는 fast-path 비대상 문서는 기존 동기 barrier 의미론을 유지한다.
    this.flushDeferredPaginationIfNeeded('resumable-fallback');
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public resetRawTextMutationEffects(): void {
    this.rawTextMutationEffects.clear();
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public consumeRawTextMutationBeforeCursor(characterFormatApplied = false): boolean {
    const effects = this.rawTextMutationEffects.consume();
    if (!characterFormatApplied) return this.prepareTextMutationBeforeCursor(effects);
    // 글자 모양은 원문 치환 뒤에 적용된다. 치환 때 받은 캐럿과 조합 시작의 상자는
    // 이전 글꼴의 기준선과 크기이므로 버리고 새 조판에서 다시 읽는다. 다시 그릴 범위도
    // 이전 줄 높이라 커진 글자가 잘리므로 쪽 전체를 그린다.
    return this.prepareTextMutationBeforeCursor(
      effects.affectedPageIndex !== undefined
        ? IMMEDIATE_TEXT_MUTATION_EFFECTS
        : { ...effects, bodyParagraph: undefined, focusedCursorGeometry: undefined, focusedPagePatch: undefined },
    );
  }

  hasDeferredPaginationPending(): boolean {
    return this.deferredPaginationPending;
  }

  flushDeferredPaginationIfNeeded(reason = 'manual', emitChange = true): boolean {
    const shouldFlush = this.deferredPaginationPending
      || this.deferredPaginationFlushTimer !== null
      || this.deferredPaginationRunner.hasPendingWork();
    this.cancelDeferredPaginationFlush();
    if (!shouldFlush) return false;

    try {
      this.deferredPaginationRunner.cancel();
      this.wasm.flushDeferredPagination();
      this.deferredPaginationPending = false;
      this.cursor.invalidateFocusedCellCursorGeometry();
      if (emitChange) {
        this.eventBus.emit('document-changed', `deferred-pagination-flush:${reason}`);
      }
      return true;
    } catch (err) {
      this.deferredPaginationPending = true;
      log.warn('[InputHandler] 지연 페이지네이션 flush 실패:', err);
      return false;
    }
  }

  /**
   * [#4031] 동기 full pagination을 소유하는 structural command(셀 Enter 분할)가 확정된
   * 경로에서, 곧 폐기될 stale deferred job을 계산 완료 없이 취소한다.
   * `wasm.flushDeferredPagination()`을 호출하지 않는 것이 flush 경로와의 유일한 차이다.
   * runner.cancel()이 전진 중인 WASM resumable job까지 취소한다.
   * `deferredPaginationPending`은 유지한다 — mutation이 실패하면 다음 boundary flush가
   * 기존 barrier 의미론으로 복구하도록 fail-closed로 남긴다.
   */
  cancelDeferredPaginationForOwnedMutation(): void {
    this.cancelDeferredPaginationFlush();
    this.deferredPaginationRunner.cancel();
  }

  /** raw IME/iOS 텍스트 입력처럼 command를 거치지 않는 경로의 갱신 라우터. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public afterTextInputEdit(
    beforePos: DocumentPosition,
    afterPos: DocumentPosition,
    pageLocalOptions: PageLocalTextEditOptions = {},
    boundaryHandled = false,
  ): void {
    this.refreshAfterOperation(undefined, 'auto', 'insertText', beforePos, afterPos, pageLocalOptions, boundaryHandled);
  }

  private refreshAfterOperation(
    requested: RefreshPolicy | undefined,
    fallback: RefreshPolicy,
    commandType: string,
    beforePos: DocumentPosition,
    afterPos: DocumentPosition,
    pageLocalOptions: PageLocalTextEditOptions = {},
    boundaryHandled = false,
  ): void {
    if (boundaryHandled) {
      this.afterEdit(false, this.editedBodyParagraph(commandType, beforePos, afterPos, pageLocalOptions));
      return;
    }
    const policy = requested ?? fallback;
    switch (policy) {
      case 'none':
        return;
      case 'selectionOnly':
        this.updateCaret();
        return;
      case 'pageLocal':
        this.afterPageLocalEdit();
        return;
      case 'full':
        this.afterEdit();
        return;
      case 'auto':
      default: {
        const bodyParagraph = this.editedBodyParagraph(commandType, beforePos, afterPos, pageLocalOptions);
        if (this.shouldUsePageLocalRefresh(commandType, beforePos, afterPos, pageLocalOptions)) {
          this.afterPageLocalEdit(bodyParagraph);
        } else {
          this.afterEdit(bodyParagraph === undefined,
            bodyParagraph ?? this.restructuredBodyParagraphs(commandType, beforePos, afterPos));
        }
      }
    }
  }

  /** 한 본문 문단의 짧은 텍스트 편집이면 그 문단의 글꼴 요구만 대조할 수 있다. */
  private editedBodyParagraph(
    commandType: string,
    before: DocumentPosition,
    after: DocumentPosition,
    options: PageLocalTextEditOptions,
  ): BodyParagraphAddress | undefined {
    const { beforePageIndex, afterPageIndex, insertedText, deleteCount } = options;
    const { bodyParagraph: paragraph, affectedPageIndex } = this.pendingTextEditDamage ?? {};
    // 한 문단의 글꼴 요구는 캐럿이 쪽을 넘어도 같다. 엔진이 영향 쪽을 확정한 경우에는 쪽도 대조한다.
    if (!paragraph || paragraph.sectionIndex !== before.sectionIndex || paragraph.paragraphIndex !== before.paragraphIndex
      || typeof beforePageIndex !== 'number' || typeof afterPageIndex !== 'number'
      || (affectedPageIndex !== undefined && (affectedPageIndex !== beforePageIndex || affectedPageIndex !== afterPageIndex))
      || before.parentParaIndex !== undefined || before.isTextBox || after.isTextBox
      || this.isFormMode() || this.f11Field || this.pendingCharShape
      || !isPageLocalTextEditCommand(commandType, before, after, { insertedText, deleteCount })) return;
    try {
      if (this.wasm.getFieldInfoAt(before).inField || this.wasm.getFieldInfoAt(after).inField) return;
      return paragraph;
    } catch {
      return undefined;
    }
  }

  /**
   * 본문 문단을 나누거나 합친 편집이면 글자가 바뀐 결과 문단들이다. 다른 문단의 글꼴 요구는 그대로다.
   * 조판과 화면 갱신은 종전과 같고 글꼴 준비의 문서 전체 조회만 이 문단들로 좁힌다.
   */
  private restructuredBodyParagraphs(
    commandType: string,
    before: DocumentPosition,
    after: DocumentPosition,
  ): BodyParagraphAddress | undefined {
    const { sectionIndex, paragraphIndex } = before;
    const split = commandType === 'splitParagraph'
      && after.paragraphIndex === paragraphIndex + 1 && after.charOffset === 0;
    const merged = (commandType === 'mergeParagraph' && after.paragraphIndex === paragraphIndex - 1)
      || (commandType === 'mergeNextParagraph' && after.paragraphIndex === paragraphIndex);
    if ((!split && !merged) || after.sectionIndex !== sectionIndex
      || before.parentParaIndex !== undefined || after.parentParaIndex !== undefined
      || before.isTextBox || after.isTextBox
      || this.isFormMode() || this.f11Field || this.pendingCharShape) return;
    try {
      // 합친 뒤에는 편집 전 문단 번호가 다른 문단을 가리킬 수 있어 남은 자리만 조회한다.
      if ((split ? [before, after] : [after]).some(position => this.wasm.getFieldInfoAt(position).inField)) return;
    } catch {
      return;
    }
    return split
      ? { sectionIndex, paragraphIndex, restructuredCount: 2 }
      : { sectionIndex, paragraphIndex: after.paragraphIndex, restructuredCount: 1 };
  }

  private shouldUsePageLocalRefresh(
    commandType: string,
    beforePos: DocumentPosition,
    afterPos: DocumentPosition,
    pageLocalOptions: PageLocalTextEditOptions = {},
  ): boolean {
    if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return false;
    // 완료된 편집은 엔진이 확정한 쪽을 캐럿 위치와 독립적으로 갱신한다.
    if (this.pendingTextEditDamage?.affectedPageIndex !== undefined) return true;
    if (!this.deferredPaginationPending) return false;
    return isPageLocalTextEditCommand(commandType, beforePos, afterPos, pageLocalOptions);
  }

  /**
   * IME 조합 오버레이의 원점 rect 를 돌려준다.
   *
   * [Issue #6553] 조합 중인 글자가 soft-wrap 으로 다음 줄로 넘어가면 `anchor.charOffset` 이
   * 줄 경계 offset 이 되고, 줄 affinity 인자가 없는 exact 조회는 이전 줄 끝을 돌려준다.
   * 오버레이는 글자가 실제로 그려지는 줄에 놓여야 하므로 시각 줄을 명시해 다시 조회한다.
   * 머리말/꼬리말·각주는 `getCursorRectOnLine` 이 대상 문단을 지목할 수 없어 제외한다(exact 유지).
   * 2단 이상 중첩 셀은 전체 셀 경로를 받는 경로판(`…ByPath`)으로 묻는다.
   */
  private compositionOverlayStartRect(anchor: DocumentPosition, exact: CursorRect): CursorRect {
    if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return exact;
    const inCell = anchor.parentParaIndex !== undefined;
    const nestedPath = inCell && (anchor.cellPath?.length ?? 0) > 1
      ? JSON.stringify(anchor.cellPath)
      : null;
    // 두 질의 모두 실패를 null 로 알린다 — 여기서 예외가 새면 updateCaret 의 바깥 catch 가
    // 조합 오버레이를 통째로 접어버려, exact 로 물러나는 것보다 나쁜 결과가 된다.
    return resolveGlyphStartRect(anchor.charOffset, exact, {
      lineInfoAt: (charOffset) => {
        try {
          if (nestedPath !== null) {
            return this.wasm.getLineInfoInCellByPath(
              anchor.sectionIndex, anchor.parentParaIndex!, nestedPath, charOffset,
            );
          }
          return inCell
            ? this.wasm.getLineInfoInCell(
                anchor.sectionIndex, anchor.parentParaIndex!, anchor.controlIndex!,
                anchor.cellIndex!, anchor.cellParaIndex!, charOffset,
              )
            : this.wasm.getLineInfo(anchor.sectionIndex, anchor.paragraphIndex, charOffset);
        } catch {
          return null;
        }
      },
      rectAtLineStart: (lineIndex) => {
        try {
          if (nestedPath !== null) {
            return this.wasm.getCursorRectOnLineByPath(
              anchor.sectionIndex, anchor.parentParaIndex!, nestedPath, lineIndex, false,
            );
          }
          return this.wasm.getCursorRectOnLine(
            anchor.sectionIndex, anchor.paragraphIndex, lineIndex, false,
            anchor.parentParaIndex ?? 0xFFFFFFFF, anchor.controlIndex ?? 0xFFFFFFFF,
            anchor.cellIndex ?? 0xFFFFFFFF, anchor.cellParaIndex ?? 0xFFFFFFFF,
          );
        } catch {
          // getCursorRectOnLine 을 내보내지 않는 wasm 빌드 — 기존 exact 동작을 유지한다.
          return null;
        }
      },
    });
  }

  /**
   * 캐럿 위치를 갱신한다.
   *
   * @param skipScroll true 시 `scrollCaretIntoView` 호출 skip — cursor 변경 trigger 가 동반되지 않은
   *                   onMouseUp (예: drag-during-scroll 영역, scrollbar release 영역) 의 자동 scroll back
   *                   결함 차단 영역. (Task #779)
   */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateCaret(skipScroll: boolean = false): void {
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

  /** 빈 누름틀 끝 바깥 상태에서는 caret을 안내문 오른쪽에 둔다. */
  private adjustExitedFieldEndCaretRect(rect: CursorRect): CursorRect {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      if (!fi.inField || fi.fieldType !== 'clickhere' || !fi.isGuide || !fi.guideName) {
        return rect;
      }
      if (!this.isAtExitedFieldEnd(pos, fi)) return rect;

      const guideRect = this.findGuideTextRect(rect, fi.guideName);
      if (guideRect) {
        return { ...rect, x: guideRect.x + guideRect.width };
      }

      const measured = this.measureGuideTextWidth(fi.guideName, rect);
      return measured > 0 ? { ...rect, x: rect.x + measured } : rect;
    } catch {
      return rect;
    }
  }

  private findGuideTextRect(
    caretRect: CursorRect,
    guideName: string,
  ): { x: number; y: number; width: number; height: number } | null {
    let best: { x: number; y: number; width: number; height: number; score: number } | null = null;
    try {
      const tree = this.wasm.getPageLayerTreeObject(caretRect.pageIndex, 'screen', { forScreenReplay: true });
      const visit = (node: LayerNode | undefined): void => {
        if (!node) return;
        if (node.kind === 'group') {
          for (const child of node.children) visit(child);
          return;
        }
        if ((node.kind === 'clipRect' || node.kind === 'clipPath')) {
          visit(node.child);
          return;
        }
        for (const op of node.ops) {
          if (op.type !== 'textRun') continue;
          const textOp = op as LayerTextRunOp;
          if (textOp.text !== guideName) continue;
          const b = textOp.bbox;
          const score = Math.abs(b.y - caretRect.y) + Math.abs(b.x - caretRect.x) * 0.25;
          if (!best || score < best.score) {
            best = { x: b.x, y: b.y, width: b.width, height: b.height, score };
          }
        }
      };
      visit(tree.root);
    } catch {
      return null;
    }
    const found = best as { x: number; y: number; width: number; height: number; score: number } | null;
    return found ? { x: found.x, y: found.y, width: found.width, height: found.height } : null;
  }

  private measureGuideTextWidth(guideName: string, rect: CursorRect): number {
    const measure = (globalThis as { measureTextWidth?: (font: string, text: string) => number }).measureTextWidth;
    if (typeof measure !== 'function') return 0;
    try {
      const props = this.getCharPropertiesAtCursor();
      const fontFamily = props.fontFamily || 'sans-serif';
      const font = `italic ${Math.max(1, rect.height)}px ${fontFamily}`;
      return measure(font, guideName);
    } catch {
      return 0;
    }
  }

  /** 캐럿 위치를 갱신하되 스크롤하지 않는다 (머리말/꼬리말 닫기 등) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateCaretNoScroll(): void {
    const rect = this.cursor.getRect();
    if (rect) {
      this.caret.update(rect, this.viewportManager.getZoom());
    }
    this.updateSelection();
    this.emitCursorFormatState();
    // [Task #394] 셀 진입 자동 ON 로직 비활성화 — 위 updateCaretAndScroll 의 코멘트 참고.
    // this.checkTransparentBordersTransition();
  }

  /** 드래그 중 캐럿/선택만 가볍게 갱신한다 */
  private updateCaretDuringDrag(): void {
    if (this.isComposing) {
      this.updateCaret();
      return;
    }

    const rect = this.cursor.getRect();
    if (rect) {
      const zoom = this.viewportManager.getZoom();
      this.caret.hideComposition();
      this.caret.updateLive(rect, zoom);
      // [Task #661] 드래그 중 스크롤은 caret rect 가 아니라 포인터 edge 기준 경로에서만 처리한다.
      // 메인테이너 통합 정정: devel 의 updateLive (PR #664 깜박임 타이머 유지 본질) 보존 +
      // PR #718 의 scrollCaretIntoView 부재 본질 적용.
    }
    this.updateSelection();

    const cursorRect = this.cursor.getRect();
    if (cursorRect) {
      this.eventBus.emit('cursor-rect-updated', {
        pageIndex: cursorRect.pageIndex,
        x: cursorRect.x,
        y: cursorRect.y,
      });
    }
  }

  /** 클릭 좌표에서 같은 표 내 셀의 row/col을 반환한다. 다른 표이거나 셀이 아니면 null. */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public hitTestCellRowCol(e: MouseEvent): { row: number; col: number } | null {
    const ctx = this.cursor.getCellTableContext();
    if (!ctx) return null;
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
    try {
      const hit = this.wasm.hitTest(pageIdx, pageX, pageY);
      // 같은 표인지 확인
      if (hit.sectionIndex !== ctx.sec || hit.parentParaIndex !== ctx.ppi || hit.controlIndex !== ctx.ci) return null;
      if (hit.cellIndex === undefined) return null;
      if (ctx.cellPath && ctx.cellPath.length > 1) {
        // [#7442] 중첩 표 컨텍스트: hit 이 정확히 같은 안쪽 표를 가리킬 때만
        // row/col 을 인정한다. 깊이 1(바깥 칸)이나 형제 표 경로를 그대로 넘기면
        // 엉뚱한 표의 셀로 드래그/Shift 선택이 붙는다.
        if (!isSameNestedTablePath(ctx.cellPath, hit.cellPath)) return null;
        const pathJson = JSON.stringify(hit.cellPath);
        const info = this.wasm.getCellInfoByPath(ctx.sec, ctx.ppi, pathJson);
        return { row: info.row, col: info.col };
      }
      const info = this.wasm.getCellInfo(ctx.sec, ctx.ppi, ctx.ci, hit.cellIndex);
      return { row: info.row, col: info.col };
    } catch {
      return null;
    }
  }

  /** F5 셀 선택 하이라이트를 갱신한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateCellSelection(): void {
    if (!this.cellSelectionRenderer) return;
    const selection = this.cursor.getResolvedCellSelection();
    const ctx = this.cursor.getCellTableContext();
    if (!selection || !ctx) {
      this.cellSelectionRenderer.clear();
      return;
    }
    try {
      let bboxes;
      if (ctx.cellPath && ctx.cellPath.length > 1) {
        // 중첩 표: 경로 기반 API 사용
        const pathJson = JSON.stringify(ctx.cellPath);
        bboxes = this.wasm.getTableCellBboxesByPath(ctx.sec, ctx.ppi, pathJson);
      } else {
        bboxes = this.wasm.getTableCellBboxes(ctx.sec, ctx.ppi, ctx.ci);
      }
      const zoom = this.viewportManager.getZoom();
      // 보호 셀 클릭의 내부 선택은 F5 학습 상태가 아니다. 기존 하이라이트만 유지한다.
      const showPhase = !this.cursor.isProtectedCellSelectionMode();
      const phase = showPhase ? this.cursor.getCellSelectionPhase() : undefined;
      const focus = showPhase ? this.cursor.getCellSelectionFocus() ?? undefined : undefined;
      // 중첩 표의 bbox 인덱스는 조각별 순번이므로 모델의 행·열 좌표로 대응시킨다.
      const selected = new Set(selection.cellIndices.map((index) => {
        const { row, col } = selection.cells[index];
        return excludedCellKey(row, col);
      }));
      this.cellSelectionRenderer.render(
        bboxes,
        selected,
        zoom,
        phase,
        focus,
      );
    } catch (e) {
      log.warn('[InputHandler] updateCellSelection 실패:', e);
      this.cellSelectionRenderer.clear();
    }
  }

  /** 지금 화면에 걸친 쪽 */
  private getVisiblePages(): number[] {
    const { width, height } = this.viewportManager.getViewportSize();
    return this.virtualScroll.getVisiblePages(
      this.viewportManager.getScrollY(), height, this.viewportManager.getScrollX(), width);
  }

  /** 선택 영역 하이라이트를 갱신한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateSelection(): void {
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

  /**
   * 본문 최외곽 표의 {구역, 문단, 컨트롤, 앵커 논리 오프셋} 캐시.
   * getControls() 는 문서 전체를 순회·직렬화하므로 매번 부르지 않고 문서 변경
   * (afterEdit 계열 → clearTableResizeRuntimeCache) 때 비운다.
   * getControls() 의 para 는 모든 document.sections[*].paragraphs 를 가로지르는
   * 평탄 번호다 — 구역 변환은 SectionDef 표식이 아니라 getSectionCount()/
   * getParagraphCount() 로 세운 시작 경계로 한다.
   */
  private bodyTableAnchorCache: { sec: number; para: number; ci: number; off: number }[] | null = null;

  private bodyTableAnchors(): { sec: number; para: number; ci: number; off: number }[] {
    if (this.bodyTableAnchorCache) return this.bodyTableAnchorCache;
    const tables: { sec: number; para: number; ci: number; off: number }[] = [];
    try {
      const secCount = this.wasm.getSectionCount();
      const starts = [0];
      for (let s = 1; s < secCount; s++) {
        starts.push(starts[s - 1] + this.wasm.getParagraphCount(s - 1));
      }
      for (const c of this.wasm.getControls()) {
        if (c.ctrlId !== 'tbl' || c.list !== 0) continue;
        let sec = 0;
        for (let s = starts.length - 1; s >= 0; s--) {
          if (c.para >= starts[s]) { sec = s; break; }
        }
        const para = c.para - starts[sec];
        const off = this.wasm.getControlLogicalPositions(sec, para)[c.controlIndex];
        if (off !== undefined) tables.push({ sec, para, ci: c.controlIndex, off });
      }
    } catch { /* 캐시 없이 빈 목록 */ }
    this.bodyTableAnchorCache = tables;
    return tables;
  }

  /**
   * 본문 선택 범위 [start, end)에 앵커 문자가 든 최외곽 표의 페이지별 합집합 rect.
   * 텍스트 선택 하이라이트(getSelectionRects)가 표를 건너뛰는 빈 곳을 메운다.
   * 셀 안 표(list !== 0)는 겉 표 rect에 이미 포함되므로 제외한다.
   * 표는 그 문단이 놓인 쪽부터 찾는다. 첫 쪽부터 찾으면 표마다 앞의 모든 쪽 트리를 만든다.
   * @param span 일부 쪽만 그릴 때 그 쪽 범위. 범위 밖의 쪽은 조회하지 않는다.
   */
  private bodyTableRectsInRange(
    start: BodySelectionPoint,
    end: BodySelectionPoint,
    span: PageSpan | null,
  ): { pageIndex: number; x: number; y: number; width: number; height: number }[] {
    const tables = this.bodyTableAnchors();
    if (!tables.length) return [];
    try {
      const inRange = (t: { sec: number; para: number; off: number }): boolean => (
        (t.sec > start.sectionIndex
          || (t.sec === start.sectionIndex && (t.para > start.paragraphIndex
            || (t.para === start.paragraphIndex && t.off >= start.charOffset))))
        && (t.sec < end.sectionIndex
          || (t.sec === end.sectionIndex && (t.para < end.paragraphIndex
            || (t.para === end.paragraphIndex && t.off < end.charOffset))))
      );
      const rects: { pageIndex: number; x: number; y: number; width: number; height: number }[] = [];
      for (const t of tables) {
        if (!inRange(t)) continue;
        const firstPage = this.firstPageOfParagraph(t.sec, t.para);
        if (firstPage === null) continue;
        const cells = span
          ? this.tableCellBboxesInSpan(t, Math.max(firstPage, span.from - 1), span.to)
          : this.wasm.getTableCellBboxes(t.sec, t.para, t.ci, firstPage);
        // 표마다 따로 합친다 — 한 쪽의 여러 표를 한 rect로 합치면 사이 여백까지 뒤집힌다.
        const byPage = new Map<number, { x0: number; y0: number; x1: number; y1: number }>();
        for (const b of cells) {
          const u = byPage.get(b.pageIndex)
            ?? { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
          u.x0 = Math.min(u.x0, b.x); u.y0 = Math.min(u.y0, b.y);
          u.x1 = Math.max(u.x1, b.x + b.w); u.y1 = Math.max(u.y1, b.y + b.h);
          byPage.set(b.pageIndex, u);
        }
        for (const [pageIndex, u] of byPage) {
          rects.push({ pageIndex, x: u.x0, y: u.y0, width: u.x1 - u.x0, height: u.y1 - u.y0 });
        }
      }
      // 조회는 문단·컨트롤 번호로만 표를 찾는다. 앞 표가 끝난 다음 쪽에 번호가 같은 안쪽 표가 있으면
      // 앞 표의 이어지는 조각으로 돌려주므로, 바깥 표 위에 겹쳐 칠하지 않게 뺀다.
      return dropCoveredRects(rects);
    } catch {
      return [];
    }
  }

  /**
   * 표가 이어지는 쪽만 모은다. 번호가 같은 다른 표의 안쪽 표가 뒤 쪽에 있을 수 있으므로,
   * 앞에서 시작한 표가 끝났는지 알 수 있게 그릴 범위의 한 쪽 앞부터 조회한다.
   */
  private tableCellBboxesInSpan(table: { sec: number; para: number; ci: number }, from: number, to: number): CellBbox[] {
    const cells: CellBbox[] = [];
    for (let page = from; page <= to; page++) {
      const found = this.wasm.getTableCellBboxesAtPage(table.sec, table.para, table.ci, page);
      if (found.length === 0 && cells.length > 0) break;
      cells.push(...found);
    }
    return cells;
  }

  /** 본문 문단이 처음 놓인 쪽. 어느 쪽에도 놓이지 않았으면(엔진이 오류로 알린다) null. */
  private firstPageOfParagraph(section: number, paragraph: number): number | null {
    try {
      return this.wasm.getPageOfPosition(section, paragraph).page ?? null;
    } catch {
      return null;
    }
  }

  /** 표 객체 선택 시 외곽선 + 핸들을 렌더링한다 */
  private clearTableObjectSelectionRender(): void {
    this.tableObjectRenderer?.clear();
    clearObjectEditingPage(this.eventBus);
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public renderTableObjectSelection(): void {
    if (!this.tableObjectRenderer) return;
    const ref = this.cursor.getSelectedTableRef();
    if (!ref) {
      this.clearTableObjectSelectionRender();
      return;
    }
    try {
      const zoom = this.viewportManager.getZoom();
      const pageHint = this.cursor.getRect()?.pageIndex;
      // 셀 bbox를 페이지별로 그룹화하여 합집합 계산 (다중 페이지 표 지원)
      let cellBboxes: { cellIdx: number; row: number; col: number; rowSpan: number; colSpan: number; pageIndex: number; x: number; y: number; w: number; h: number }[];
      if (ref.cellPath && ref.cellPath.length > 1) {
        // 중첩 표: 경로 기반 API
        const pathJson = JSON.stringify(ref.cellPath);
        cellBboxes = this.wasm.getTableCellBboxesByPath(ref.sec, ref.ppi, pathJson);
      } else {
        // 외부 표: flat API
        cellBboxes = this.wasm.getTableCellBboxes(ref.sec, ref.ppi, ref.ci, pageHint);
      }
      if (cellBboxes.length === 0) {
        this.clearTableObjectSelectionRender();
        return;
      }
      // 페이지별 그룹화
      const byPage = new Map<number, typeof cellBboxes>();
      for (const b of cellBboxes) {
        let arr = byPage.get(b.pageIndex);
        if (!arr) { arr = []; byPage.set(b.pageIndex, arr); }
        arr.push(b);
      }
      const pageBboxes: { pageIndex: number; x: number; y: number; width: number; height: number }[] = [];
      for (const [pageIndex, cells] of byPage) {
        let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
        for (const c of cells) {
          minX = Math.min(minX, c.x);
          minY = Math.min(minY, c.y);
          maxX = Math.max(maxX, c.x + c.w);
          maxY = Math.max(maxY, c.y + c.h);
        }
        pageBboxes.push({ pageIndex, x: minX, y: minY, width: maxX - minX, height: maxY - minY });
      }
      // [#10403] 안쪽 표의 크기 보호는 해당 표의 경로로 조회한다.
      const props = ref.cellPath && ref.cellPath.length > 1
        ? this.wasm.getTablePropertiesByPath(ref.sec, ref.ppi, ref.cellPath)
        : this.wasm.getTableProperties(ref.sec, ref.ppi, ref.ci);
      const sizeProtected = !!props.sizeProtect;
      this.tableObjectRenderer.renderMultiPage(pageBboxes, zoom, sizeProtected, true);
      const selectedPage = pageHint !== undefined && byPage.has(pageHint)
        ? pageHint
        : pageBboxes[0].pageIndex;
      this.eventBus.emit('editing-page-changed', selectedPage);
    } catch (e) {
      log.warn('[InputHandler] renderTableObjectSelection 실패:', e);
      this.clearTableObjectSelectionRender();
    }
  }

  /** 그림/글상자 클릭 감지 — getPageControlLayout으로 개체 bbox 겹침 확인 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public findPictureAtClick(
    pageIdx: number, pageX: number, pageY: number,
  ): PictureObjectRef | null {
    return _picture.findPictureAtClick.call(this, pageIdx, pageX, pageY);
  }

  /** 선택된 그림/글상자의 bbox를 페이지 레이아웃에서 찾는다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public findPictureBbox(
    ref: { sec: number; ppi: number; ci: number; type?: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole' },
  ): { pageIndex: number; x: number; y: number; w: number; h: number; x1?: number; y1?: number; x2?: number; y2?: number } | null {
    return _picture.findPictureBbox.call(this, ref);
  }

  /** 개체 속성을 타입에 따라 조회한다 (그림/글상자 분기) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public getObjectProperties(ref: { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole' }): any {
    return _picture.getObjectProperties.call(this, ref);
  }

  /** 개체 속성을 타입에 따라 변경한다 (그림/글상자 분기) */
  private setObjectProperties(ref: { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole' }, props: Record<string, unknown>): void {
    _picture.setObjectProperties.call(this, ref, props);
  }

  /** 개체를 타입에 따라 삭제한다 (그림/글상자 분기) */
  private deleteObjectControl(ref: { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole' }): void {
    _picture.deleteObjectControl.call(this, ref);
  }

  /** [Task #2230] 그림 미지정 placeholder 에 그림 지정 (파일 선택 → assignPictureImage) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public promptAssignPictureImage(ref: { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole'; cellPath?: any }): void {
    _picture.promptAssignPictureImage.call(this, ref);
  }

  /** 그림 객체 선택 시 외곽선 + 핸들을 렌더링한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public renderPictureObjectSelection(): void {
    _picture.renderPictureObjectSelection.call(this);
  }

  /** 그림 객체 선택을 해제한다 (있으면) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public exitPictureObjectSelectionIfNeeded(): void {
    _picture.exitPictureObjectSelectionIfNeeded.call(this);
  }

  /** 클릭 좌표가 글상자의 경계선 위인지 판정한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public isShapeBorderClick(
    pageX: number, pageY: number,
    shape: { sec: number; ppi: number; ci: number; type?: 'shape' | 'group' },
  ): boolean {
    return _picture.isShapeBorderClick.call(this, pageX, pageY, shape);
  }

  // ─── 그림 핸들 드래그 리사이즈 ─────────────────────────


  /** 드래그 중 실시간 피드백: 핸들 위치를 새 bbox에 맞춰 재렌더 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updatePictureResizeDrag(e: MouseEvent): void {
    _picture.updatePictureResizeDrag.call(this, e);
  }

  /** 드래그 완료: 새 크기를 WASM에 반영 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishPictureResizeDrag(e: MouseEvent): void {
    _picture.finishPictureResizeDrag.call(this, e);
  }

  /** 드래그 delta로 새 bbox 계산 (page coords) */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public calcResizedBbox(e: MouseEvent, zoom: number): { x: number; y: number; width: number; height: number } {
    return _picture.calcResizedBbox.call(this, e, zoom);
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cleanupPictureResizeDrag(): void {
    _picture.cleanupPictureResizeDrag.call(this);
  }

  // ─── 그림 이동 드래그 ──────────────────────────────

  /** 마우스 드래그로 그림 이동 — 드래그 중 갱신 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updatePictureMoveDrag(e: MouseEvent): void {
    _picture.updatePictureMoveDrag.call(this, e);
  }

  /** 마우스 드래그로 그림 이동 — 드래그 종료 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishPictureMoveDrag(e: MouseEvent): void {
    _picture.finishPictureMoveDrag.call(this, e);
  }

  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public cancelPictureMoveDrag(): void {
    _picture.cancelPictureMoveDrag.call(this);
  }

  /** 마우스 드래그로 그림 회전 — 드래그 업데이트 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updatePictureRotateDrag(e: MouseEvent): void {
    _picture.updatePictureRotateDrag.call(this, e);
  }

  /** 마우스 드래그로 그림 회전 — 드래그 종료 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public finishPictureRotateDrag(e: MouseEvent): void {
    _picture.finishPictureRotateDrag.call(this, e);
  }

  /* [Task #394] 셀 진입 자동 ON 로직 비활성화 — 호출 지점 (updateCaretAndScroll, updateCaretNoScroll)
     의 호출도 같이 주석 처리됨. 되돌리려면 본 블록 주석 + 호출 지점 주석 + 상태 변수 / 이벤트 핸들러
     주석을 동시에 풀면 이전 동작 복원.

  // 셀 진입/탈출 시 투명선 자동 ON/OFF
  private checkTransparentBordersTransition(): void {
    const nowInCell = this.cursor.isInCell() && !this.cursor.isInTextBox();
    if (nowInCell && !this.wasInCell) {
      // 셀 밖 → 셀 진입: 자동 ON
      if (!this.manualTransparentBorders) {
        this.autoTransparentBorders = true;
        this.wasm.setShowTransparentBorders(true);
        document.querySelectorAll('[data-cmd="view:border-transparent"]').forEach(el => {
          el.classList.add('active');
        });
        this.eventBus.emit('document-changed');
      }
    } else if (!nowInCell && this.wasInCell) {
      // 셀 안 → 셀 탈출: 자동으로 켜진 경우에만 OFF
      if (this.autoTransparentBorders && !this.manualTransparentBorders) {
        this.autoTransparentBorders = false;
        this.wasm.setShowTransparentBorders(false);
        document.querySelectorAll('[data-cmd="view:border-transparent"]').forEach(el => {
          el.classList.remove('active');
        });
        this.eventBus.emit('document-changed');
      }
    }
    this.wasInCell = nowInCell;
  }
  */

  /** 캐럿이 화면 밖이면 스크롤을 조정한다 */
  private scrollCaretIntoView(rect: import('@/core/types').CursorRect): void {
    const zoom = this.viewportManager.getZoom();
    const pageOffset = this.virtualScroll.getPageOffset(rect.pageIndex);
    const pageLeft = this.virtualScroll.getPageLeftResolved(
      rect.pageIndex,
      this.container.scrollWidth,
    );
    const caretDocY = pageOffset + rect.y * zoom;
    const caretDocX = pageLeft + rect.x * zoom;
    const caretHeight = rect.height * zoom;

    const scrollTop = this.container.scrollTop;
    const viewHeight = this.container.clientHeight;
    const scrollLeft = this.container.scrollLeft;
    const viewWidth = this.container.clientWidth;
    const margin = 20; // 여백 px

    if (caretDocY < scrollTop + margin) {
      // 캐럿이 화면 위쪽 밖
      this.container.scrollTop = Math.max(0, caretDocY - margin);
    } else if (caretDocY + caretHeight > scrollTop + viewHeight - margin) {
      // 캐럿이 화면 아래쪽 밖
      this.container.scrollTop = caretDocY + caretHeight - viewHeight + margin;
    }

    if (caretDocX < scrollLeft + margin) {
      this.container.scrollLeft = Math.max(0, caretDocX - margin);
    } else if (caretDocX > scrollLeft + viewWidth - margin) {
      this.container.scrollLeft = caretDocX - viewWidth + margin;
    }
  }

  /** 문서 로딩 후 저장된 캐럿 위치에 캐럿을 배치한다 */
  activateWithCaretPosition(): void {
    try {
      const savedPos = this.wasm.getCaretPosition();
      if (savedPos) {
        this.cursor.moveTo(savedPos);
      } else {
        this.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 });
      }
      this.cursor.resetPreferredX();
      this.active = true;

      const rect = this.cursor.getRect();
      // 문서 초기화 직후에도 실제 캐럿 쪽을 편집 focus로 확정한다. 이 발행이 없으면
      // CanvasView는 첫 쪽을 viewport fallback으로만 알고, 줌으로 배치가 바뀔 때
      // 눈금자 대상도 뷰포트 중심의 다른 쪽으로 이동한다.
      showInitialCaretAndPublishFocus(
        rect,
        this.viewportManager.getZoom(),
        this.caret,
        this.eventBus,
      );
      this.emitCursorFormatState();
      this.focusTextarea();
    } catch (e) {
      log.warn('[InputHandler] 캐럿 자동 배치 실패:', e);
      // 실패 시 문서 시작에 배치
      this.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 });
      this.active = true;
      const rect = this.cursor.getRect();
      showInitialCaretAndPublishFocus(
        rect,
        this.viewportManager.getZoom(),
        this.caret,
        this.eventBus,
      );
      this.focusTextarea();
    }
  }

  /** 캐럿을 숨기고 히스토리를 초기화한다 */
  /** textarea에 포커스를 복원한다 (대화상자 닫힌 후 등) */
  focus(): void {
    this.focusTextarea();
  }

  /** 포커스가 편집기 textarea에 있는지 — 전역 단축키가 편집기 포커스를 빼앗지 않게 판단한다 */
  isEditorFocused(): boolean {
    return document.activeElement === this.textarea;
  }

  deactivate(): void {
    this.pointerHover?.reset();
    this.cancelPendingObjectCut?.();
    this.cancelPendingObjectCut = null;
    this.flushDeferredPaginationIfNeeded('before-deactivate', false);
    this.active = false;
    // 문서 교체와 mutation renderer 선택이 경합해 layout 완료 이벤트가 생략돼도
    // 이전 문서의 one-shot reveal 예약을 다음 문서로 넘기지 않는다.
    this.caretLayoutReveal.clear();
    this.cancelDeferredPaginationFlush();
    this.deferredPaginationRunner.cancel();
    this.deferredPaginationPending = false;
    this.resetRawTextMutationEffects();
    this.isComposing = false;
    this.compositionAnchor = null;
    this.compositionLength = 0;
    this.compositionBodyLogical = false;
    this._compositionCovered = '';
    // [#7489] 기록되기 전 덮은 조합의 문단 조각은 해제만 한다. deactivate 는 문서를 바꾼 뒤 불리므로
    // (같은 코어를 다시 쓰는 새 문서 포함) 되살리면 옛 문단이 새 문서에 끼어든다.
    if (this._compositionFragment !== null) this.wasm.discardDeleteFragment(this._compositionFragment);
    this._compositionFragment = null;
    // [#4162] 문서 전환·닫기에서 안 지우면, 이전 문서에서 예약한 서식이 새 문서의
    // 흔한 시작 캐럿 위치(예: {sec:0,para:0,offset:0})와 우연히 일치할 때 새 문서
    // 첫 글자로 새어 들어간다 — 실행 확인: deactivate() 호출 전후 필드가 안 바뀜.
    this.pendingCharShape = null;
    this.pendingCharShapeAnchor = null;
    this._lastCompositionText = '';
    this._lastComposedText = '';
    this._pendingEarlyCompositionEnd = false;
    this._earlyCommittedComposition = null;
    this._capturingEarlyFollowup = false;
    this._pendingNavAfterIME = null;
    this._imeNavigationGuard.reset();
    this._cellBlockLetterImeGuard.reset();
    if (this._iosInputTimer) {
      clearTimeout(this._iosInputTimer);
      this._iosInputTimer = null;
    }
    this._iosAnchor = null;
    this._iosBeforePageIndex = undefined;
    this._iosComposing = false;
    this._iosLength = 0;
    this._iosPrevText = '';
    this._iosCommittedText = '';
    this._iosRequestedOffset = undefined;
    this._iosRequiresFullRefresh = false;
    this.textarea.value = '';
    this.caret.hide();
    this.fieldMarker.hide();
    this.f11Field = null;
    this.cursor.clearSelection();
    this.selectionRenderer.clear();
    this.history.clear(this.wasm);
  }

  dispose(): void {
    this.cancelPendingObjectCut?.();
    this.cancelPendingObjectCut = null;
    this.flushDeferredPaginationIfNeeded('before-dispose', false);
    if (this.isResizeDragging) {
      this.cleanupResizeDrag();
    }
    if (this.dragRafId) {
      cancelAnimationFrame(this.dragRafId);
      this.dragRafId = 0;
    }
    this.cellSelectionDragState = null;
    this.cellSelectionDragCandidate = null;
    this.tableHandleDragState = null;
    this.stopTextSelectionDragAutoScroll();
    this.pointerHover?.dispose();
    this.cancelDeferredPaginationFlush();
    this.deferredPaginationRunner.cancel();
    this.deferredPaginationPending = false;
    this.resetRawTextMutationEffects();
    this.isComposing = false;
    this.compositionAnchor = null;
    this.compositionLength = 0;
    this.compositionBodyLogical = false;
    this._compositionCovered = '';
    // [#7489] 기록되기 전 덮은 조합의 문단 조각을 해제한다(deactivate 와 같다).
    if (this._compositionFragment !== null) this.wasm.discardDeleteFragment(this._compositionFragment);
    this._compositionFragment = null;
    // [#4162] 문서 전환·닫기에서 안 지우면, 이전 문서에서 예약한 서식이 새 문서의
    // 흔한 시작 캐럿 위치(예: {sec:0,para:0,offset:0})와 우연히 일치할 때 새 문서
    // 첫 글자로 새어 들어간다 — 실행 확인: deactivate() 호출 전후 필드가 안 바뀜.
    this.pendingCharShape = null;
    this.pendingCharShapeAnchor = null;
    this._lastCompositionText = '';
    this._lastComposedText = '';
    this._pendingEarlyCompositionEnd = false;
    this._earlyCommittedComposition = null;
    this._capturingEarlyFollowup = false;
    this._pendingNavAfterIME = null;
    this._imeNavigationGuard.reset();
    this._cellBlockLetterImeGuard.reset();
    if (this._iosInputTimer) {
      clearTimeout(this._iosInputTimer);
      this._iosInputTimer = null;
    }
    this._iosAnchor = null;
    this._iosBeforePageIndex = undefined;
    this._iosComposing = false;
    this._iosLength = 0;
    this._iosPrevText = '';
    this._iosCommittedText = '';
    this._iosRequestedOffset = undefined;
    this._iosRequiresFullRefresh = false;
    document.removeEventListener('keydown', this.onF11InterceptBound, true);
    this.container.removeEventListener('mousedown', this.onClickBound);
    this.container.removeEventListener('dblclick', this.onDblClickBound);
    this.container.removeEventListener('contextmenu', this.onContextMenuBound);
    this.container.removeEventListener('mousemove', this.onMouseMoveBound);
    document.removeEventListener('mousemove', this.onMouseMoveBound);
    document.removeEventListener('mouseup', this.onMouseUpBound);
    this.textarea.removeEventListener('keydown', this.onKeyDownBound);
    document.removeEventListener('keyup', this.onKeyUpBound, true);
    window.removeEventListener('blur', this.onIMEWindowBlurBound);
    this.textarea.removeEventListener('input', this.onInputBound);
    this.textarea.removeEventListener('compositionstart', this.onCompositionStartBound);
    this.textarea.removeEventListener('compositionend', this.onCompositionEndBound);
    this.textarea.removeEventListener('blur', this.onInputBlurBound);
    this.textarea.removeEventListener('copy', this.onCopyBound);
    this.textarea.removeEventListener('cut', this.onCutBound);
    this.textarea.removeEventListener('paste', this.onPasteBound);
    this.textarea.remove();
    this.caret.dispose();
    this.fieldMarker.dispose();
    this.selectionRenderer.dispose();
    this.cellSelectionRenderer?.dispose();
    this.tableObjectRenderer?.dispose();
    this.tableResizeRenderer?.dispose();
    this.protectedCellHoverEl?.remove();
    this.contextMenu?.dispose();
  }

  // ─── 커맨드 시스템용 public 접근자 ─────────────────────────

  /** 커맨드 디스패처를 주입한다 (main.ts에서 호출) */
  setDispatcher(d: CommandDispatcher): void { this.dispatcher = d; }

  /** 현재 편집 모드를 설정한다 */
  setEditMode(mode: EditorEditMode): void {
    this.editMode = mode;
    if (mode === 'form') {
      if (this.cursor.isInPictureObjectSelection()) {
        this.cursor.moveOutOfSelectedPicture();
        this.pictureObjectRenderer?.clear();
        this.eventBus.emit('picture-object-selection-changed', false);
      }
      if (this.cursor.isInTableObjectSelection()) {
        this.cursor.moveOutOfSelectedTable();
        this.tableObjectRenderer?.clear();
        this.eventBus.emit('table-object-selection-changed', false);
      }
    }
    this.eventBus.emit('command-state-changed');
  }

  /** 양식 모드인가? */
  isFormMode(): boolean { return this.editMode === 'form'; }

  /** 현재 커서가 양식 모드에서 편집 가능한 누름틀 안인가? */
  canEditCurrentFormField(): boolean {
    return this.isEditableFormFieldPosition(this.cursor.getPosition());
  }

  private isSameTextContainer(a: DocumentPosition, b: DocumentPosition): boolean {
    if (a.sectionIndex !== b.sectionIndex) return false;
    if (a.paragraphIndex !== b.paragraphIndex) return false;
    if (a.parentParaIndex !== b.parentParaIndex) return false;
    if (a.controlIndex !== b.controlIndex) return false;
    if (a.cellIndex !== b.cellIndex) return false;
    if (a.cellParaIndex !== b.cellParaIndex) return false;
    if ((a.isTextBox ?? false) !== (b.isTextBox ?? false)) return false;
    return JSON.stringify(a.cellPath ?? []) === JSON.stringify(b.cellPath ?? []);
  }

  private getFormFieldInfoAt(pos: DocumentPosition): any | null {
    if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return null;
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      if (!fi?.inField) return null;
      if (fi.fieldType !== 'clickhere') return null;
      return fi;
    } catch {
      return null;
    }
  }

  private isEditableFormFieldPosition(pos: DocumentPosition): boolean {
    const fi = this.getFormFieldInfoAt(pos);
    if (!fi?.editableInForm) return false;
    const start = fi.startCharIdx ?? -1;
    const end = fi.endCharIdx ?? -1;
    return pos.charOffset >= start && pos.charOffset <= end;
  }

  canInsertTextInFormMode(pos: DocumentPosition): boolean {
    if (this.editMode !== 'form') return true;
    return this.isEditableFormFieldPosition(pos);
  }

  canDeleteTextInFormMode(pos: DocumentPosition, count: number): boolean {
    if (this.editMode !== 'form') return true;
    const fi = this.getFormFieldInfoAt(pos);
    if (!fi?.editableInForm) return false;
    const start = fi.startCharIdx ?? -1;
    const end = fi.endCharIdx ?? -1;
    return pos.charOffset >= start && pos.charOffset + count <= end;
  }

  canDeleteSelectionInFormMode(): boolean {
    const sel = this.cursor.getSelectionOrdered();
    if (sel && sel.start.sectionIndex !== sel.end.sectionIndex) {
      showToast({ message: t('editor.crossSectionSelectionUnsupported') });
      return false;
    }
    if (this.editMode !== 'form') return true;
    if (!sel) return this.canEditCurrentFormField();
    if (!this.isSameTextContainer(sel.start, sel.end)) return false;
    const fi = this.getFormFieldInfoAt(sel.start);
    if (!fi?.editableInForm) return false;
    if (fi.fieldId === undefined) return false;
    const endInfo = this.getFormFieldInfoAt(sel.end);
    if (!endInfo?.editableInForm || endInfo.fieldId !== fi.fieldId) return false;
    const start = fi.startCharIdx ?? -1;
    const end = fi.endCharIdx ?? -1;
    return sel.start.charOffset >= start && sel.end.charOffset <= end;
  }

  moveToAdjacentFormField(delta: number): boolean {
    if (this.editMode !== 'form') return false;
    const currentInfo = this.getFormFieldInfoAt(this.cursor.getPosition());
    const currentFieldId = currentInfo?.fieldId;
    const currentKey = this.formFieldSortKey(this.cursor.getPosition());
    const fields = this.wasm.getFieldList()
      .filter((field: any) =>
        field.fieldType === 'clickhere'
        && field.editableInForm === true
        && typeof field.startCharIdx === 'number')
      .map((field: any) => {
        const pos = this.formFieldPosition(field);
        return pos ? { field, pos, key: this.formFieldSortKey(pos) } : null;
      })
      .filter(Boolean)
      .sort((a: any, b: any) => this.compareFormFieldKeys(a.key, b.key));

    if (fields.length === 0) return false;

    const forward = delta >= 0;
    const withoutCurrent = fields.filter((entry: any) => entry.field.fieldId !== currentFieldId);
    const candidates = withoutCurrent.length > 0 ? withoutCurrent : fields;
    const target = forward
      ? candidates.find((entry: any) => this.compareFormFieldKeys(entry.key, currentKey) > 0) ?? candidates[0]
      : [...candidates].reverse().find((entry: any) => this.compareFormFieldKeys(entry.key, currentKey) < 0) ?? candidates[candidates.length - 1];

    if (!target) return false;
    this.cursor.clearSelection();
    this.cursor.moveTo(target.pos);
    this.cursor.resetPreferredX();
    this.active = true;
    this.updateCaret();
    this.updateFieldMarkers();
    this.focusTextarea();
    this.eventBus.emit('command-state-changed');
    return true;
  }

  private formFieldPosition(field: any): DocumentPosition | null {
    const loc = field.location;
    if (!loc || typeof loc.sectionIndex !== 'number' || typeof loc.paraIndex !== 'number') {
      return null;
    }
    const charOffset = typeof field.startCharIdx === 'number' ? field.startCharIdx : 0;
    const path = Array.isArray(loc.path) ? loc.path : [];
    if (path.length === 0) {
      return { sectionIndex: loc.sectionIndex, paragraphIndex: loc.paraIndex, charOffset };
    }

    const cellPath = path.map((entry: any) => ({
      controlIndex: entry.controlIndex ?? 0,
      cellIndex: entry.type === 'textbox' ? 0 : (entry.cellIndex ?? 0),
      cellParaIndex: entry.paraIndex ?? 0,
    }));
    const last = cellPath[cellPath.length - 1];
    const lastRaw = path[path.length - 1] ?? {};
    return {
      sectionIndex: loc.sectionIndex,
      paragraphIndex: last.cellParaIndex,
      charOffset,
      parentParaIndex: loc.paraIndex,
      controlIndex: cellPath[0].controlIndex,
      cellIndex: last.cellIndex,
      cellParaIndex: last.cellParaIndex,
      cellPath,
      isTextBox: lastRaw.type === 'textbox',
    };
  }

  private formFieldSortKey(pos: DocumentPosition): number[] {
    const pathKey = (pos.cellPath ?? [])
      .flatMap((entry: any) => [
        entry.controlIndex ?? entry.controlIdx ?? 0,
        entry.cellIndex ?? entry.cellIdx ?? 0,
        entry.cellParaIndex ?? entry.cellParaIdx ?? 0,
      ]);
    return [
      pos.sectionIndex,
      pos.parentParaIndex ?? pos.paragraphIndex,
      ...pathKey,
      pos.paragraphIndex,
      pos.charOffset,
    ];
  }

  private compareFormFieldKeys(a: number[], b: number[]): number {
    const len = Math.max(a.length, b.length);
    for (let i = 0; i < len; i++) {
      const av = a[i] ?? -1;
      const bv = b[i] ?? -1;
      if (av !== bv) return av - bv;
    }
    return 0;
  }

  private isOperationAllowedInEditMode(desc: OperationDescriptor): boolean {
    if (this.editMode !== 'form') return true;
    // [Task #2337-review] kind:'record' 는 이미 적용된 뮤테이션을 히스토리에 기록만 한다.
    // form mode 에서 이를 드롭하면 그 뮤테이션이 undo 불가한 미기록 편집으로 남아(더블클릭
    // 진입한 HF/FN 입력·Enter 분할 등) 이 커밋이 막으려는 무언 손실 경로가 그대로 유지된다.
    // 뮤테이션 적용 여부는 호출부의 form-mode 게이트(IME 조합·본문 입력 경로)가 이미 결정하므로,
    // 이미 적용된 편집은 항상 기록한다.
    if (desc.kind === 'record') return true;
    if (desc.kind === 'snapshot') return desc.operationType === 'formAction' && this.formActionOnly;

    const command = desc.command as any;
    switch (command.type) {
      case 'insertText':
        return this.canInsertTextInFormMode(command.position ?? this.cursor.getPosition());
      case 'deleteText':
        return this.canDeleteTextInFormMode(command.position ?? this.cursor.getPosition(), command.count ?? 1);
      case 'deleteSelection':
        return this.canDeleteSelectionInFormMode();
      default:
        return false;
    }
  }

  /** 편집 영역이 활성 상태인지 (문서 로드 + 편집 영역 포커스) */
  isActive(): boolean { return this.active; }

  /** 컨텍스트 메뉴를 주입한다 (main.ts에서 호출) */
  setContextMenu(cm: ContextMenu): void { this.contextMenu = cm; }

  /** 커맨드 팔레트를 주입한다 (main.ts에서 호출) */
  setCommandPalette(cp: CommandPalette): void { this.commandPalette = cp; }

  /** 셀 선택 렌더러를 주입한다 (main.ts에서 호출) */
  setCellSelectionRenderer(r: CellSelectionRenderer): void { this.cellSelectionRenderer = r; }

  /** 표 객체 선택 렌더러를 주입한다 (main.ts에서 호출) */
  setTableObjectRenderer(r: TableObjectRenderer): void { this.tableObjectRenderer = r; }

  /** 그림 객체 선택 렌더러를 주입한다 (main.ts에서 호출) */
  setPictureObjectRenderer(r: TableObjectRenderer): void { this.pictureObjectRenderer = r; }

  /** 그림 객체 선택 모드인가? */
  isInPictureObjectSelection(): boolean { return this.cursor.isInPictureObjectSelection(); }

  /** 선택된 그림/글상자 참조 반환 ([Task #825] headerFooter 동반 시 머리말/꼬리말 picture marker) */
  getSelectedPictureRef(): { sec: number; ppi: number; ci: number; type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole'; cellIdx?: number; cellParaIdx?: number; outerTableControlIdx?: number; cellPath?: Array<{ controlIndex: number; cellIndex: number; cellParaIndex: number }>; noteRef?: any; headerFooter?: { kind: 'header' | 'footer'; outerParaIdx: number; outerControlIdx: number } } | null { return this.cursor.getSelectedPictureRef(); }

  /**
   * 선택된 개체가 놓인 캐럿 자리 — 커서를 옮기지 않는다 (Task #3351).
   *
   * 개체 조작을 기록하는 쪽이 "그 조작이 일어난 자리" 를 캐럿으로 남기기 위해 쓴다.
   */
  getPositionOutsideSelectedPicture(): DocumentPosition | null {
    return this.cursor.positionOutsideSelectedPicture();
  }

  /** 다중 선택된 개체 목록 */
  getSelectedPictureRefs(): { sec: number; ppi: number; ci: number; type: string }[] { return this.cursor.getSelectedPictureRefs(); }

  /** 다중 선택 상태인가? */
  isMultiPictureSelection(): boolean { return this.cursor.isMultiPictureSelection(); }

  /** 지정 개체를 선택 상태로 진입 */
  selectPictureObject(sec: number, ppi: number, ci: number, type: 'image' | 'shape' | 'equation' | 'group' | 'line' | 'ole'): void {
    this.cursor.enterPictureObjectSelectionDirect(sec, ppi, ci, type);
    this.renderPictureObjectSelection();
    this.eventBus.emit('picture-object-selection-changed', true);
  }

  /** 그림 삭제 후: 선택 해제 + afterEdit */
  /** 커서 위치 반환 */
  getPosition(): { sectionIndex: number; paragraphIndex: number; charOffset: number } {
    return this.cursor.getPosition();
  }

  /** 편집 완료 후 렌더링 갱신 */
  triggerAfterEdit(): void {
    this.afterEdit();
  }

  exitPictureObjectSelectionAndAfterEdit(): void {
    this.exitPictureObjectSelectionIfNeeded();
    this.afterEdit();
  }

  /** 글상자 내부 텍스트 편집 모드 진입 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public enterTextboxEditing(sec: number, ppi: number, ci: number): void {
    this.enterInlineEditing(sec, ppi, ci, 0);
  }

  /** 캡션/글상자 내부 텍스트 편집 모드 진입 (charOffset 지정 가능) */
  enterInlineEditing(sec: number, ppi: number, ci: number, charOffset = 0): void {
    this.cursor.clearSelection();
    this.cursor.moveTo({
      sectionIndex: sec,
      paragraphIndex: 0,
      charOffset,
      parentParaIndex: ppi,
      controlIndex: ci,
      cellIndex: 0,
      cellParaIndex: 0,
      isTextBox: true,
    });
    this.cursor.resetPreferredX();
    this.updateCaret();
    this.focusTextarea();
  }

  /** 표 캡션 텍스트 편집 모드 진입 (cellIndex=65534로 캡션 구분) */
  enterTableCaptionEditing(sec: number, ppi: number, ci: number, charOffset = 0): void {
    this.cursor.clearSelection();
    this.cursor.moveTo({
      sectionIndex: sec,
      paragraphIndex: 0,
      charOffset,
      parentParaIndex: ppi,
      controlIndex: ci,
      cellIndex: 65534,
      cellParaIndex: 0,
    });
    this.cursor.resetPreferredX();
    this.updateCaret();
    this.focusTextarea();
  }

  /** 표 경계선 리사이즈 렌더러를 주입한다 (main.ts에서 호출) */
  setTableResizeRenderer(r: TableResizeRenderer): void { this.tableResizeRenderer = r; }

  /** 선택 영역이 있는가? */
  hasSelection(): boolean { return this.getNonEmptySelection() !== null; }

  /** 모양 복사 상태가 있는가? */
  hasCopiedFormat(): boolean { return this.formatCopyState !== null; }

  /** 현재 커서 위치를 반환한다 */
  getCursorPosition(): DocumentPosition { return this.cursor.getPosition(); }

  /** 캐럿이 머리말·꼬리말·각주의 별도 좌표계에 있는가. 본문·표 칸 좌표로 읽으면 안 되는 상태다. */
  isInSeparateCaretSpace(): boolean {
    return this.cursor.isInHeaderFooter() || this.cursor.isInFootnote();
  }

  /** 별도 좌표계·개체 선택을 본문 링크 편집으로 오인하지 않도록 명시적으로 차단한다. */
  canEditHyperlink(): boolean {
    return !this.cursor.isInHeaderFooter() && !this.cursor.isInFootnote()
      && !this.cursor.isInCellSelectionMode() && !this.cursor.isInPictureObjectSelection()
      && !this.cursor.isInTableObjectSelection();
  }

  /** 본문 탐색 전에 각주 전용 편집 컨텍스트를 종료한다. */
  exitFootnoteModeForBodyNavigation(): void {
    if (!this.cursor.isInFootnote()) return;
    this.cursor.exitFootnoteMode();
    this.eventBus.emit('footnoteModeChanged', false);
  }

  /** 저장된 메모 범위에 표시·포커스만 복원한다. */
  focusMemoRange(start: DocumentPosition, end: DocumentPosition, rect: import('@/core/types').CursorRect): boolean {
    if (!this.canEditHyperlink()) return false;
    if (start.charOffset === end.charOffset) {
      this.cursor.clearSelection();
      this.cursor.moveTo(start);
    } else if (start.parentParaIndex !== undefined) {
      this.cursor.clearSelection();
      this.cursor.moveTo(start);
      this.cursor.setAnchor();
      this.cursor.moveTo(end);
    } else if (!this.cursor.selectRange(start, end)) {
      return false;
    }
    this.cursor.resetPreferredX();
    this.active = true;
    this.updateCaret();
    this.scrollCaretIntoView(rect);
    this.focusTextarea();
    return true;
  }

  /** 커서를 지정 위치로 이동하고 캐럿을 표시한다. 성공하면 true 반환. */
  moveCursorTo(pos: DocumentPosition): boolean {
    // 이동 전 위치가 유효한지 사전 검증 (경고 로그 방지)
    try {
      const testRect = this.wasm.getCursorRect(pos.sectionIndex, pos.paragraphIndex, pos.charOffset);
      if (!testRect || testRect.pageIndex === undefined) return false;
    } catch {
      return false;
    }

    this.cursor.clearSelection();
    this.cursor.moveTo(pos);
    this.cursor.resetPreferredX();
    this.active = true;
    const rect = this.cursor.getRect();
    if (rect) {
      this.caret.show(rect, this.viewportManager.getZoom());
      this.updateCaret();
      this.focusTextarea();
      return true;
    }
    this.focusTextarea();
    return false;
  }

  /**
   * 문서 에이전트의 exact body paragraph target을 선택하고 해당 쪽을 뷰포트 중앙에 둔다.
   * 문서를 바꾸지 않는 navigation 전용 경계이며 셀·각주·머리말 좌표는 받지 않는다.
   */
  focusBodyParagraph(section: number, paragraph: number, length: number): boolean {
    if (!Number.isSafeInteger(section) || section < 0
        || !Number.isSafeInteger(paragraph) || paragraph < 0
        || !Number.isSafeInteger(length) || length < 0) return false;
    try {
      if (this.wasm.getParagraphLength(section, paragraph) !== length) return false;
      this.wasm.getCursorRect(section, paragraph, 0);
      this.wasm.getCursorRect(section, paragraph, length);

      this.exitFootnoteModeForBodyNavigation();
      this.cursor.clearSelection();
      this.cursor.moveTo({ sectionIndex: section, paragraphIndex: paragraph, charOffset: 0 });
      this.cursor.setAnchor();
      this.cursor.moveTo({ sectionIndex: section, paragraphIndex: paragraph, charOffset: length });
      this.cursor.resetPreferredX();
      this.active = true;
      this.updateCaret(true);
      this.focusTextarea();

      const rect = this.cursor.getRect();
      if (rect) {
        const zoom = this.viewportManager.getZoom();
        const centerY = this.virtualScroll.getPageOffset(rect.pageIndex) + rect.y * zoom;
        const maxScrollTop = Math.max(0, this.container.scrollHeight - this.container.clientHeight);
        this.container.scrollTop = Math.max(
          0,
          Math.min(maxScrollTop, centerY - this.container.clientHeight / 2),
        );
      }
      return true;
    } catch {
      return false;
    }
  }

  /** 현재 커서 위치의 누름틀 필드와 내용을 제거한다. */
  removeCurrentField(posOverride?: DocumentPosition): void {
    const pos = posOverride ?? this.cursor.getPosition();
    let restorePos: DocumentPosition | null = null;
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      if (fi.inField && fi.fieldType === 'clickhere') {
        restorePos = {
          ...pos,
          charOffset: fi.startCharIdx ?? pos.charOffset,
        };
      }
    } catch {
      restorePos = null;
    }

    try {
      // [Task #2377] 누름틀 제거는 필드+안내문 텍스트를 지운다(문자 수 변경) — 일반
      // 모드에선 snapshot 으로 기록해 undo 가능하게 한다. 아래 양식 모드 분기는 방어적이다:
      // field:remove는 canExecute에서, 키보드 경계 삭제는 tryConfirmRemove…에서 양식 모드를
      // 이미 막으므로 현재 도달 경로가 없다. 미래의 직접 호출이 생겨도 snapshot 게이트의
      // 무언 폐기를 피하려 기존 직접 경로를 보존한다(기록 역연산 설계는 명시적 범위 외).
      if (this.editMode === 'form') {
        const result = this.wasm.removeFieldAt(pos);
        if (!result.ok) return;
        if (restorePos) {
          this.cursor.clearSelection();
          this.cursor.moveTo(restorePos);
          this.cursor.resetPreferredX();
        }
        this.afterEdit();
      } else {
        this.cursor.clearSelection();
        this.executeOperation({
          kind: 'snapshot',
          operationType: 'removeField',
          operation: (wasm) => {
            const result = wasm.removeFieldAt(pos);
            if (!result.ok) throw new Error('removeFieldAt not ok');
            return restorePos ?? pos;
          },
        });
        // 커서 이동·refresh 는 라우터가 수행.
      }
      this.fieldMarker.hide();
      this.fieldStartExitKey = null;
      this.fieldEndExitKey = null;
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
    } catch (err) {
      log.warn('[InputHandler] 누름틀 제거 실패:', err);
    }
  }

  /** 현재 커서 위치의 누름틀 제거를 한컴처럼 확인 후 수행한다. */
  confirmRemoveCurrentField(): boolean {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      if (!fi.inField || fi.fieldType !== 'clickhere') return false;
    } catch {
      return false;
    }

    void showConfirm(t('ui.field.deleteTitle'), t('ui.field.deleteConfirm'))
      .then((ok) => {
        if (ok) this.removeCurrentField(pos);
        this.focusTextarea();
      })
      .catch(() => {
        this.focusTextarea();
      });
    return true;
  }

  /** 누름틀 끝에서 오른쪽 이동 시 같은 charOffset을 필드 밖 위치로 취급한다. */
  tryExitCurrentFieldEnd(): boolean {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      const start = fi.startCharIdx ?? -1;
      const end = fi.endCharIdx ?? -1;
      if (!fi.inField || fi.fieldType !== 'clickhere' || start < 0 || end < 0) return false;
      if (this.isAtExitedFieldEnd(pos, fi)) return false;
      if (pos.charOffset < end) return false;
      this.fieldStartExitKey = null;
      this.fieldEndExitKey = this.fieldBoundaryKey(pos, fi.fieldId, end);
      this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
      this.eventBus.emit('document-changed');
      this.updateCaret(true);
      requestAnimationFrame(() => this.updateCaret(true));
      return true;
    } catch {
      return false;
    }
  }

  /** 누름틀 시작에서 왼쪽 이동 시 같은 charOffset을 필드 밖 위치로 취급한다. */
  tryExitCurrentFieldStart(): boolean {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      const start = fi.startCharIdx ?? -1;
      const end = fi.endCharIdx ?? -1;
      if (!fi.inField || fi.fieldType !== 'clickhere' || start < 0 || end < 0) return false;
      if (this.isAtExitedFieldStart(pos, fi)) return false;
      if (start === end || pos.charOffset > start) return false;
      this.fieldEndExitKey = null;
      this.fieldStartExitKey = this.fieldBoundaryKey(pos, fi.fieldId, start);
      this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
      this.eventBus.emit('document-changed');
      return true;
    } catch {
      return false;
    }
  }

  /** 누름틀 시작 밖 위치에서 오른쪽 이동하면 같은 charOffset의 필드 내부 시작으로 들어간다. */
  tryEnterExitedFieldStart(): boolean {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      if (!fi.inField || fi.fieldType !== 'clickhere' || !this.isAtExitedFieldStart(pos, fi)) {
        return false;
      }
      this.fieldStartExitKey = null;
      this.updateFieldMarkers();
      return true;
    } catch {
      return false;
    }
  }

  /** 누름틀 끝 밖 위치에서 왼쪽 이동하면 같은 charOffset의 필드 내부 끝으로 들어간다. */
  tryEnterExitedFieldEnd(): boolean {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      if (!fi.inField || fi.fieldType !== 'clickhere' || !this.isAtExitedFieldEnd(pos, fi)) {
        return false;
      }
      this.fieldEndExitKey = null;
      this.updateFieldMarkers();
      return true;
    } catch {
      return false;
    }
  }

  /** Home 이동 결과가 누름틀 시작이면 한컴처럼 누름틀 이전 위치로 취급한다. */
  markCurrentFieldStartOutside(): boolean {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      const start = fi.startCharIdx ?? -1;
      const end = fi.endCharIdx ?? -1;
      if (!fi.inField || fi.fieldType !== 'clickhere' || start < 0 || end < 0) return false;
      if (start === end || pos.charOffset !== start) return false;
      this.fieldEndExitKey = null;
      this.fieldStartExitKey = this.fieldBoundaryKey(pos, fi.fieldId, start);
      this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
      this.eventBus.emit('document-changed');
      this.updateCaret(true);
      requestAnimationFrame(() => this.updateCaret(true));
      return true;
    } catch {
      return false;
    }
  }

  /** End 이동 결과가 누름틀 끝이면 한컴처럼 누름틀 이후 위치로 취급한다. */
  markCurrentFieldEndOutside(): boolean {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      const start = fi.startCharIdx ?? -1;
      const end = fi.endCharIdx ?? -1;
      if (!fi.inField || fi.fieldType !== 'clickhere' || start < 0 || end < 0) return false;
      if (pos.charOffset !== end) return false;
      this.fieldStartExitKey = null;
      this.fieldEndExitKey = this.fieldBoundaryKey(pos, fi.fieldId, end);
      this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
      this.eventBus.emit('document-changed');
      this.updateCaret(true);
      requestAnimationFrame(() => this.updateCaret(true));
      return true;
    } catch {
      return false;
    }
  }

  isAtExitedFieldStart(pos: DocumentPosition, fi?: { fieldId?: number; startCharIdx?: number }): boolean {
    const start = fi?.startCharIdx ?? pos.charOffset;
    return this.fieldStartExitKey === this.fieldBoundaryKey(pos, fi?.fieldId, start);
  }

  private isExitedFieldStartPosition(pos: DocumentPosition): boolean {
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      return fi.inField
        && fi.fieldType === 'clickhere'
        && this.isAtExitedFieldStart(pos, fi);
    } catch {
      return false;
    }
  }

  isAtExitedFieldEnd(pos: DocumentPosition, fi?: { fieldId?: number; endCharIdx?: number }): boolean {
    const end = fi?.endCharIdx ?? pos.charOffset;
    return this.fieldEndExitKey === this.fieldBoundaryKey(pos, fi?.fieldId, end);
  }

  /** 빈 누름틀 안내문 클릭 후 첫 입력 위치를 실제 field start로 정규화한다. */
  prepareClickHereInputPosition(): DocumentPosition {
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      const start = fi.startCharIdx ?? -1;
      if (!fi.inField || fi.fieldType !== 'clickhere' || !fi.isGuide || start < 0) {
        return pos;
      }

      const normalized = { ...pos, charOffset: start };
      this.fieldStartExitKey = null;
      this.fieldEndExitKey = null;
      this.cursor.clearSelection();
      if (pos.charOffset !== start) {
        this.cursor.moveTo(normalized);
      }
      this.activateFieldAt(normalized);
      return normalized;
    } catch {
      return pos;
    }
  }

  /** 그 자리의 누름틀을 활성으로 둔다. F11로 고른 누름틀이 그 자리에 있으면 그것을 둔다. 바뀌면 true. */
  activateFieldAt(pos: DocumentPosition, selected = selectedFieldAt(this.wasm, pos, this.f11Field)): boolean {
    const pin = this.f11Field;
    if (pin && (selected || atOtherSelectedField(pos, pin))) return this.wasm.setActiveFieldAt(pin.place, pin.controlIndex);
    this.f11Field = null;
    return this.wasm.setActiveField(pos);
  }

  /** 마우스로 누름틀 위치를 직접 클릭하면 키보드 경계 이탈 상태를 해제한다. */
  prepareClickHerePointerEntry(pageX?: number): void {
    this.f11Field = null;
    const pos = this.cursor.getPosition();
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      const guidePos = this.findEmptyClickHereGuideHitPosition(pos);
      if (guidePos) {
        this.fieldStartExitKey = null;
        this.fieldEndExitKey = null;
        this.cursor.moveTo(guidePos);
        const fieldChanged = this.wasm.setActiveField(guidePos);
        if (fieldChanged) this.eventBus.emit('document-changed');
        return;
      }

      if (!fi.inField || fi.fieldType !== 'clickhere') {
        return;
      }

      if (typeof pageX === 'number' && this.prepareClickHerePointerBoundaryExit(pos, fi, pageX)) {
        return;
      }

      this.fieldStartExitKey = null;
      this.fieldEndExitKey = null;

      if (!fi.isGuide || fi.startCharIdx === undefined) return;

      const normalized = { ...pos, charOffset: fi.startCharIdx };
      if (pos.charOffset !== fi.startCharIdx) {
        this.cursor.moveTo(normalized);
      }
      const fieldChanged = this.wasm.setActiveField(normalized);
      if (fieldChanged) this.eventBus.emit('document-changed');
    } catch {
      // 클릭 hit-test 직후 필드 조회 실패는 일반 클릭 처리로 흘려보낸다.
    }
  }

  private prepareClickHerePointerBoundaryExit(pos: DocumentPosition, fi: any, pageX: number): boolean {
    const start = fi.startCharIdx ?? -1;
    const end = fi.endCharIdx ?? -1;
    if (start < 0 || end < 0 || start === end) return false;

    const rects = this.getClickHereBoundaryRects(pos, start, end);
    if (!rects) return false;

    const tolerance = 1;
    if (pos.charOffset <= start && pageX < rects.startRect.x - tolerance) {
      this.fieldEndExitKey = null;
      this.fieldStartExitKey = this.fieldBoundaryKey(pos, fi.fieldId, start);
      this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
      return true;
    }

    if (pos.charOffset >= end && pageX > rects.endRect.x + tolerance) {
      this.fieldStartExitKey = null;
      this.fieldEndExitKey = this.fieldBoundaryKey(pos, fi.fieldId, end);
      this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
      return true;
    }

    return false;
  }

  private findEmptyClickHereGuideHitPosition(pos: DocumentPosition): DocumentPosition | null {
    try {
      const fields = this.wasm.getFieldList()
        .filter((field: any) =>
          field.fieldType === 'clickhere'
          && typeof field.startCharIdx === 'number'
          && field.startCharIdx === field.endCharIdx)
        .map((field: any) => {
          const fieldPos = this.formFieldPosition(field);
          if (!fieldPos || !this.isSameTextContainer(pos, fieldPos)) return null;
          const guideLen = Array.from(field.guide ?? '').length;
          if (guideLen <= 0) return null;
          const start = field.startCharIdx;
          const guideEnd = start + guideLen;
          if (pos.charOffset < start || pos.charOffset > guideEnd) return null;
          return fieldPos;
        })
        .filter((fieldPos: DocumentPosition | null): fieldPos is DocumentPosition => fieldPos !== null)
        .sort((a: DocumentPosition, b: DocumentPosition) => b.charOffset - a.charOffset);
      return fields[0] ?? null;
    } catch {
      return null;
    }
  }

  /** 현재 위치가 빈 누름틀 안내문 영역인지 확인한다. */
  isClickHereGuidePosition(pos: DocumentPosition): boolean {
    try {
      const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
      return fi.inField && fi.fieldType === 'clickhere' && fi.isGuide === true;
    } catch {
      return false;
    }
  }

  /** 빈 누름틀 첫 입력 직후 안내문/마커 캐시를 새 field value 기준으로 다시 잡는다. */
  refreshClickHereAfterFirstInput(): void {
    this.lastCellKey = null;
    this.fieldStartExitKey = null;
    this.fieldEndExitKey = null;
    this.fieldMarker.hide();
    // 다음 키는 화면 갱신 전에 올 수 있다. 방금 입력한 F11 누름틀의 경계 소속을 유지한다.
    if (!selectedFieldAt(this.wasm, this.cursor.getPosition(), this.f11Field)) {
      this.wasm.clearActiveField();
    }
    this.eventBus.emit('document-changed');
    requestAnimationFrame(() => {
      this.updateCaret();
      this.eventBus.emit('document-changed');
    });
  }

  private fieldBoundaryKey(pos: DocumentPosition, fieldId: number | undefined, charOffset: number): string {
    const path = JSON.stringify(pos.cellPath ?? []);
    return [
      pos.sectionIndex,
      pos.parentParaIndex ?? -1,
      pos.paragraphIndex,
      pos.controlIndex ?? -1,
      pos.cellIndex ?? -1,
      pos.cellParaIndex ?? -1,
      pos.isTextBox ? 1 : 0,
      path,
      fieldId ?? -1,
      charOffset,
    ].join(':');
  }

  private getClickHereBoundaryRects(pos: DocumentPosition, start: number, end: number): { startRect: CursorRect; endRect: CursorRect } | null {
    try {
      if ((pos.cellPath?.length ?? 0) > 1 && pos.parentParaIndex !== undefined) {
        const pathJson = JSON.stringify(pos.cellPath);
        return {
          startRect: this.wasm.getCursorRectByPath(
            pos.sectionIndex, pos.parentParaIndex, pathJson, start,
          ),
          endRect: this.wasm.getCursorRectByPath(
            pos.sectionIndex, pos.parentParaIndex, pathJson, end,
          ),
        };
      }

      if (pos.parentParaIndex !== undefined) {
        return {
          startRect: this.wasm.getCursorRectInCell(
            pos.sectionIndex, pos.parentParaIndex, pos.controlIndex!,
            pos.cellIndex!, pos.cellParaIndex!, start,
          ),
          endRect: this.wasm.getCursorRectInCell(
            pos.sectionIndex, pos.parentParaIndex, pos.controlIndex!,
            pos.cellIndex!, pos.cellParaIndex!, end,
          ),
        };
      }

      return {
        startRect: this.wasm.getCursorRect(pos.sectionIndex, pos.paragraphIndex, start),
        endRect: this.wasm.getCursorRect(pos.sectionIndex, pos.paragraphIndex, end),
      };
    } catch {
      return null;
    }
  }

  /** 커서 위치의 필드 상태에 따라 낫표 마커를 표시/숨김한다 */
  /** @internal sibling 계약(#11259) — this:InputHandler로 전환된 모듈 함수가 소비한다. */
  public updateFieldMarkers(): void {
    const wasVisible = this.fieldMarker.isVisible;
    if (this.cursor.hasSelection()) {
      if (wasVisible) this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('field-info-changed', null);
      return;
    }
    try {
      const pos = this.cursor.getPosition();
      const selected = selectedFieldAt(this.wasm, pos, this.f11Field);
      if (!selected && !atOtherSelectedField(pos, this.f11Field)) this.f11Field = null;
      const fi = selected ?? this.wasm.getFieldInfoAt(pos);
      if (fi.inField && fi.startCharIdx !== undefined && fi.endCharIdx !== undefined) {
        if (this.isAtExitedFieldStart(pos, fi) || this.isAtExitedFieldEnd(pos, fi)) {
          if (wasVisible) this.fieldMarker.hide();
          this.wasm.clearActiveField();
          this.eventBus.emit('field-info-changed', null);
          return;
        }
        this.fieldStartExitKey = null;
        this.fieldEndExitKey = null;
        // 활성 필드 설정 → 안내문 숨김 + 페이지 캐시 무효화
        const fieldChanged = this.activateFieldAt(pos, selected);
        const zoom = this.viewportManager.getZoom();
        const rects = this.getClickHereBoundaryRects(pos, fi.startCharIdx, fi.endCharIdx);
        if (!rects) return;
        const { startRect, endRect } = rects;
        this.fieldMarker.show(startRect, endRect, zoom);
        // 필드 진입 또는 다른 필드로 전환 시 재렌더링 (안내문 표시/숨김 반영)
        if (!wasVisible || fieldChanged) {
          this.eventBus.emit('document-changed');
          // 재렌더링 후 캐럿 위치 재계산 (가이드 텍스트 제거로 좌표 변경됨)
          this.cursor.updateRect();
          this.updateCaret();
        }
        // 상태 표시줄에 필드 정보 표시
        this.eventBus.emit('field-info-changed', this.f11Field?.info ?? {
          fieldId: fi.fieldId, fieldType: fi.fieldType, guideName: fi.guideName,
        });
        return;
      }
    } catch (err) { log.warn('[updateFieldMarkers] 필드 마커 갱신 실패:', err); }
    // 필드 밖이면 마커 숨김 + 활성 필드 해제
    this.fieldStartExitKey = null;
    this.fieldEndExitKey = null;
    if (wasVisible) {
      this.fieldMarker.hide();
      this.wasm.clearActiveField();
      this.eventBus.emit('document-changed');
      this.eventBus.emit('field-info-changed', null);
    }
  }

  /** 커서가 누름틀 필드 내부인가? */
  isInField(): boolean {
    try {
      const fi = fieldInfoAt(this.wasm, this.cursor.getPosition(), this.f11Field);
      return fi.inField;
    } catch { return false; }
  }

  /** 현재 커서 위치의 필드 정보를 반환한다. */
  getFieldInfo(): { fieldId: number; fieldType: string; guideName: string } | null {
    try {
      const fi = fieldInfoAt(this.wasm, this.cursor.getPosition(), this.f11Field);
      if (fi.inField && fi.fieldId !== undefined) {
        return { fieldId: fi.fieldId, fieldType: fi.fieldType ?? '', guideName: fi.guideName ?? '' };
      }
    } catch { /* 무시 */ }
    return null;
  }

  /** 커서가 표 셀 내부인가? */
  isInTable(): boolean { return this.cursor.isInCell(); }

  /** 셀 선택 모드인가? */
  isInCellSelectionMode(): boolean { return this.cursor.isInCellSelectionMode(); }

  /** 여러 셀이 선택된 상태인가? */
  hasMultiCellSelection(): boolean {
    return (this.cursor.getResolvedCellSelection()?.cellIndices.length ?? 0) > 1;
  }

  /** 표 객체 선택 모드인가? */
  isInTableObjectSelection(): boolean { return this.cursor.isInTableObjectSelection(); }

  /** 선택된 표의 참조 정보 반환 */
  getSelectedTableRef() { return this.cursor.getSelectedTableRef(); }

  /** 표 객체 선택 해제 + 재렌더링 */
  exitTableObjectSelection(): void {
    this.cursor.exitTableObjectSelection();
    this.afterEdit();
  }

  /** 셀 선택 범위 반환 (셀 선택 모드가 아니면 null) */
  getSelectedCellRange() { return this.cursor.getSelectedCellRange(); }

  getResolvedCellSelection() { return this.cursor.getResolvedCellSelection(); }

  /** 셀 선택 중인 표의 컨텍스트 반환 */
  getCellTableContext() { return this.cursor.getCellTableContext(); }

  /** 제외 셀이 있는 비직사각형 셀 선택인가? */
  hasExcludedCellSelection(): boolean { return this.cursor.getExcludedCells().size > 0; }

  /** 셀 선택 모드 종료 */
  exitCellSelectionMode(): void {
    this.cursor.exitCellSelectionMode();
    this.cellSelectionRenderer?.clear();
    this.updateCaret();
  }

  /** Undo 가능한가? */
  canUndo(): boolean { return this._iosLength > 0 || this.history.canUndo(); }

  /** Redo 가능한가? */
  canRedo(): boolean { return this._iosLength === 0 && this.history.canRedo(); }

  /** Undo 실행 (커맨드 시스템용) */
  performUndo(): void { this.handleUndo(); }

  /** Redo 실행 (커맨드 시스템용) */
  performRedo(): void { this.handleRedo(); }

  /** 복사 (커맨드 시스템용 — 컨텍스트 메뉴/도구 상자에서 호출) */
  performCopy(): void {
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

  private async copySelectedObject(isCurrent: () => boolean = () => true): Promise<boolean> {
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
  performPaste(): boolean {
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
  private async pasteFromClipboardApi(): Promise<void> {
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
  performCut(): void {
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

  private async cutSelectedObject(): Promise<void> {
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
  performDelete(): void {
    if (this.editMode === 'form') return;
    if (this.cursor.isInPictureObjectSelection()) {
      const ref = this.cursor.getSelectedPictureRef();
      if (ref) {
        this.cursor.moveOutOfSelectedPicture();
        this.pictureObjectRenderer?.clear();
        this.eventBus.emit('picture-object-selection-changed', false);
        this.executeOperation({ kind: 'snapshot', operationType: 'deleteObject', operation: (wasm: WasmBridge) => {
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
  private async deleteSelectedCellBlock(): Promise<void> {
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

  /** 전체 선택 (커맨드 시스템용) */
  performSelectAll(): void { this.handleSelectAll(); }

  /** 모양 복사/붙여넣기 (커맨드 시스템용) */
  performFormatCopy(): void {
    if (this.applyCopiedFormatToCurrentTarget()) return;
    this.copyFormatAtCursor();
  }

  /** 모양 붙여넣기만 수행한다 (커맨드 시스템용) */
  performFormatPaste(): void {
    this.applyCopiedFormatToCurrentTarget();
  }

  private applyCopiedFormatToCurrentTarget(): boolean {
    if (!this.formatCopyState) return false;

    if (this.cursor.isInCellSelectionMode()) {
      if (this.formatCopyState.cellProps && Object.keys(this.formatCopyState.cellProps).length > 0) {
        const applied = this.applyCopiedCellPropsToSelection(this.formatCopyState.cellProps);
        if (applied) this.formatCopyState = null;
        return applied;
      }
      return false;
    }

    const sel = this.getSelection();
    if (!sel) return false;

    const { charProps, paraProps } = this.formatCopyState;
    if (Object.keys(charProps).length > 0) {
      this.applyCharPropsToRange(sel.start, sel.end, charProps);
    }
    if (Object.keys(paraProps).length > 0) {
      this.applyParaPropsToRange(sel.start, sel.end, paraProps);
    }
    // 한컴 호환: 복사한 모양은 한 번 붙여넣으면 자동 해제한다.
    this.formatCopyState = null;
    this.focusTextarea();
    return true;
  }

  private copyFormatAtCursor(): void {
    const currentCharProps = this.getCharProperties();
    const charProps = pickDefined(currentCharProps, FORMAT_COPY_CHAR_KEYS) as Partial<CharProperties>;
    if (charProps.fontIds === undefined && charProps.fontId === undefined) {
      const families = Array.from({ length: 7 }, (_, slot) => currentCharProps.fontFamilies?.[slot] ?? currentCharProps.fontFamily ?? null);
      const fontSlotIds = this.wasm.resolveFontSlotIds(families);
      if (fontSlotIds) charProps.fontSlotIds = fontSlotIds;
    }
    const paraProps = normalizeFormatCopyParaProps(this.getParaProperties('spacing'));
    const pos = this.cursor.getPosition();
    const cellProps = pos.parentParaIndex !== undefined
      ? pickDefined(
          (pos.cellPath?.length ?? 0) > 1
            ? this.wasm.getCellOwnPropertiesByPath(
                pos.sectionIndex,
                pos.parentParaIndex,
                pos.cellPath!,
                pos.cellPath![pos.cellPath!.length - 1].cellIndex,
              )
            : this.wasm.getCellOwnProperties(pos.sectionIndex, pos.parentParaIndex, pos.controlIndex!, pos.cellIndex!),
          FORMAT_COPY_CELL_KEYS,
        ) as Partial<CellProperties>
      : undefined;
    this.formatCopyState = {
      charProps: JSON.parse(JSON.stringify(charProps)),
      paraProps: JSON.parse(JSON.stringify(paraProps)),
      cellProps: cellProps ? JSON.parse(JSON.stringify(cellProps)) : undefined,
    };
    this.focusTextarea();
  }

  private applyCopiedCellPropsToSelection(cellProps: Partial<CellProperties>): boolean {
    const block = this.getSelectedCellBlock();
    if (!block) {
      this.focusTextarea();
      return false;
    }
    if (block.cellPath) {
      log.info('[InputHandler] 중첩 표 셀 모양복사는 아직 지원하지 않습니다');
      this.focusTextarea();
      return false;
    }

    const props = JSON.parse(JSON.stringify(cellProps)) as Partial<CellProperties>;
    this.executeOperation({
      kind: 'snapshot',
      operationType: 'formatCopyCellProps',
      operation: (wasm) => {
        if (!block.cellIndices.length) return null;
        // 셀 수만큼 setCellProperties 를 호출하므로 재페이지네이션을 묶는다(#4118).
        wasm.runInBatch(() => {
          for (const cellIdx of block.cellIndices) {
            wasm.setCellProperties(block.sec, block.ppi, block.ci, cellIdx, props);
          }
        });
        return this.cursor.getPosition();
      },
    });
    this.focusTextarea();
    return true;
  }

  /** 서식 토글 (커맨드 시스템용) */
  toggleFormat(prop: 'bold' | 'italic' | 'underline' | 'strikethrough' | 'emboss' | 'engrave' | 'outline' | 'superscript' | 'subscript'): void {
    this.applyToggleFormat(prop);
  }

  /** 문단 정렬 적용 (커맨드 시스템용) */
  applyParaAlign(align: string): void {
    this.applyParaFormat({ alignment: align });
  }

  /** 줄 간격 적용 (커맨드 시스템용, Percent 타입) */
  setLineSpacing(value: number): void {
    this.applyParaFormat({ lineSpacing: value, lineSpacingType: 'Percent' });
  }

  /** 글꼴 크기 증감 (커맨드 시스템용, delta: HWPUNIT, 1pt=100) */
  adjustFontSize(delta: number): void {
    // [#4162] 선택이 없어도(캐럿만) applyCharFormat 이 캐럿 대기 서식으로 예약한다.
    const current = this.getCharPropertiesAtCursor();
    const newSize = Math.max(100, (current.fontSize ?? 1000) + delta); // 최소 1pt
    this.applyCharFormat({ fontSize: newSize });
  }

  /** 장평 증감 (커맨드 시스템용, delta: percent point) */
  adjustCharRatio(delta: number): void {
    const current = this.getCharPropertiesAtCursor();
    const currentRatio = current.ratios?.[0] ?? 100;
    const nextRatio = Math.max(50, Math.min(200, Math.round(currentRatio + delta)));
    this.applyCharFormat({ ratios: Array(7).fill(nextRatio) });
  }

  /** 자간 증감 (커맨드 시스템용, delta: percent point) */
  adjustCharSpacing(delta: number): void {
    const current = this.getCharPropertiesAtCursor();
    const currentSpacing = current.spacings?.[0] ?? 0;
    const nextSpacing = Math.max(-50, Math.min(50, Math.round(currentSpacing + delta)));
    this.applyCharFormat({ spacings: Array(7).fill(nextSpacing) });
  }

  /** 스타일 적용 (커맨드 시스템용) */
  applyStyle(styleId: number): void {
    try {
      const targets = this.getParaFormatTargetsAtCursor();
      // 스타일에는 글자 모양도 포함된다. 중첩 셀 문단은 전체 셀 경로로 적용한다.
      if (targets.length === 0) return;
      const cursorBefore = this.cursor.getPosition();
      const operation = (wasm: WasmBridge): DocumentPosition => {
        for (const target of targets) {
          if (target.kind === 'body') {
            wasm.applyStyle(target.sec, target.para, styleId);
            continue;
          }
          if (target.kind === 'cellPath') {
            wasm.applyCellStyleByPath(target.sec, target.parentPara, JSON.stringify(target.path), styleId);
            continue;
          }
          wasm.applyCellStyle(
            target.sec,
            target.parentPara,
            target.controlIdx,
            target.cellIdx,
            target.cellParaIdx,
            styleId,
          );
        }
        return { ...cursorBefore };
      };
      this.executeOperation({ kind: 'snapshot', operationType: 'applyStyle', operation });
    } catch (err) {
      log.warn('[InputHandler] applyStyle 실패:', err);
    }
  }

  /** 개요 수준 변경 (delta: +1=한 수준 증가, -1=한 수준 감소) */
  changeOutlineLevel(delta: number): void {
    const pos = this.cursor.getPosition();
    try {
      const inCell = pos.parentParaIndex !== undefined;
      const currentStyle = inCell && (pos.cellPath?.length ?? 0) > 1
        ? this.wasm.getCellStyleAtByPath(pos.sectionIndex, pos.parentParaIndex!, JSON.stringify(pos.cellPath))
        : inCell
        ? this.wasm.getCellStyleAt(
            pos.sectionIndex, pos.parentParaIndex!, pos.controlIndex!,
            pos.cellIndex!, pos.cellParaIndex!,
          )
        : this.wasm.getStyleAt(pos.sectionIndex, pos.paragraphIndex);

      // 현재 개요 수준 파싱 (개요 1~7)
      const match = currentStyle.name.match(/^개요\s*(\d)$/);
      if (!match) return; // 개요 스타일이 아니면 무시

      const currentLevel = parseInt(match[1], 10);
      const targetLevel = currentLevel + delta;
      if (targetLevel < 1 || targetLevel > 7) return;

      // 스타일 목록에서 대상 개요 스타일 찾기
      const styles = this.wasm.getStyleList();
      const targetStyle = styles.find(s => {
        const m = s.name.match(/^개요\s*(\d)$/);
        return m && parseInt(m[1], 10) === targetLevel;
      });
      if (!targetStyle) return;

      this.applyStyle(targetStyle.id);
    } catch (err) {
      log.warn('[InputHandler] changeOutlineLevel 실패:', err);
    }
  }

  /** 문단 번호 토글: None→Number, Number/Outline→None */
  toggleNumbering(): void {
    try {
      const props = this.getParaProperties();
      if (props.headType && props.headType !== 'None') {
        // 번호 해제
        this.applyParaFormat({ headType: 'None' } as Partial<import('@/core/types').ParaProperties>);
      } else {
        // 번호 적용
        const nid = this.wasm.ensureDefaultNumbering();
        this.applyParaFormat({
          headType: 'Number',
          numberingId: nid,
          paraLevel: 0,
        } as Partial<import('@/core/types').ParaProperties>);
      }
      this.focusTextarea();
    } catch (err) {
      log.warn('[InputHandler] toggleNumbering 실패:', err);
    }
  }

  /** 글머리표 토글: None→Bullet, Bullet→None */
  toggleBullet(bulletChar = '●'): void {
    try {
      const props = this.getParaProperties();
      if (props.headType === 'Bullet') {
        // 글머리표 해제
        this.applyParaFormat({ headType: 'None' } as Partial<import('@/core/types').ParaProperties>);
      } else {
        // 글머리표 적용
        const bid = this.wasm.ensureDefaultBullet(bulletChar);
        this.applyParaFormat({
          headType: 'Bullet',
          numberingId: bid,
          paraLevel: 0,
        } as Partial<import('@/core/types').ParaProperties>);
      }
      this.focusTextarea();
    } catch (err) {
      log.warn('[InputHandler] toggleBullet 실패:', err);
    }
  }

  /** 글머리표 적용 (팝업에서 선택한 문자, 토글 없이 항상 적용) */
  applyBullet(bulletChar: string): void {
    try {
      const bid = this.wasm.ensureDefaultBullet(bulletChar);
      this.applyParaFormat({
        headType: 'Bullet',
        numberingId: bid,
        paraLevel: 0,
      } as Partial<import('@/core/types').ParaProperties>);
      this.focusTextarea();
    } catch (err) {
      log.warn('[InputHandler] applyBullet 실패:', err);
    }
  }

  /** 문단 번호 모양 적용 (대화상자에서 선택한 numberingId) */
  applyNumbering(numberingId: number): void {
    try {
      this.applyParaFormat({
        headType: 'Number',
        numberingId,
        paraLevel: 0,
      } as Partial<import('@/core/types').ParaProperties>);
      this.focusTextarea();
    } catch (err) {
      log.warn('[InputHandler] applyNumbering 실패:', err);
    }
  }

  /** 글자 모양 대화상자용: 커서 위치의 글자 서식 조회 (커맨드 시스템용) */
  getCharProperties(): CharProperties {
    return this.getCharPropertiesAtCursor();
  }

  /** 구 WASM의 원본 간격 조회는 셀 목록을 순회하므로 간격을 표시하거나 복사할 때만 요청한다. */
  getParaProperties(detail?: 'spacing'): ParaProperties {
    // 머리말/꼬리말 모드
    if (this.cursor.isInHeaderFooter()) {
      const isHeader = this.cursor.headerFooterMode === 'header';
      return this.wasm.getParaPropertiesInHf(
        this.cursor.hfSectionIdx, isHeader, this.cursor.hfApplyTo, this.cursor.hfParaIdx,
      );
    }
    if (this.cursor.isInFootnote()) {
      return this.wasm.getParaPropertiesInFootnote(
        this.cursor.fnSectionIdx,
        this.cursor.fnParaIdx,
        this.cursor.fnControlIdx,
        this.cursor.fnInnerParaIdx,
      );
    }
    const pos = this.cursor.getPosition();
    if (pos.parentParaIndex !== undefined) {
      if ((pos.cellPath?.length ?? 0) > 1) {
        return this.wasm.getCellParaPropertiesAtByPath(
          pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath), detail,
        );
      }
      return this.wasm.getCellParaPropertiesAt(
        pos.sectionIndex, pos.parentParaIndex, pos.controlIndex!,
        pos.cellIndex!, pos.cellParaIndex!, detail,
      );
    }
    return this.wasm.getParaPropertiesAt(pos.sectionIndex, pos.paragraphIndex, detail);
  }

  /** 커서 위치의 문단 스타일 ID를 반환한다 (스타일 대화상자용) */
  getCurrentStyleId(): number {
    try {
      const pos = this.cursor.getPosition();
      const info = pos.parentParaIndex !== undefined && (pos.cellPath?.length ?? 0) > 1
        ? this.wasm.getCellStyleAtByPath(pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath))
        : pos.parentParaIndex !== undefined
        ? this.wasm.getCellStyleAt(
            pos.sectionIndex, pos.parentParaIndex, pos.controlIndex!,
            pos.cellIndex!, pos.cellParaIndex!,
          )
        : this.wasm.getStyleAt(pos.sectionIndex, pos.paragraphIndex);
      return info.id;
    } catch {
      return 0;
    }
  }

  /** 플러그인에서 실제 F5 셀 블록을 읽는다. */
  getPluginCellBlockState(): CellBlockSelectionState | null {
    return this.cursor.captureCellSelection();
  }

  /** 플러그인의 셀 선택도 기존 F5 상태·렌더러에서 표시한다. */
  setPluginCellBlockState(state: CellBlockSelectionState | null, position?: DocumentPosition): boolean {
    if (!state) {
      this.cursor.exitCellSelectionMode();
      if (position) {
        this.cursor.clearSelection();
        this.cursor.moveTo(position);
        this.cursor.resetPreferredX();
      }
      this.updateCellSelection();
      this.updateCaret();
      return true;
    }
    if (!position || this.isInSeparateCaretSpace() || !this.cursor.restoreCellSelection(state)) return false;
    this.cursor.clearSelection();
    this.cursor.moveTo(position);
    this.cursor.resetPreferredX();
    this.updateCellSelection();
    this.updateCaret();
    return true;
  }

  /** 현재 선택 범위를 반환한다 (커맨드 시스템용) */
  getSelection(): { start: DocumentPosition; end: DocumentPosition } | null {
    return this.cursor.getSelectionOrdered();
  }

  /** 지정된 선택 범위에 글자 서식을 적용한다 (커맨드 시스템용) */
  applyCharPropsToRange(
    start: DocumentPosition,
    end: DocumentPosition,
    props: Partial<CharProperties>,
  ): void {
    const cmd = new ApplyCharFormatCommand(start, end, props);
    this.executeOperation({ kind: 'command', command: cmd });
  }

  /** 지정된 선택 범위에 문단 서식을 적용한다 (커맨드 시스템용) */
  applyParaPropsToRange(
    start: DocumentPosition,
    end: DocumentPosition,
    props: Partial<ParaProperties>,
  ): void {
    try {
      const targets = this.getParaFormatTargetsForRange(start, end);
      this.executeParaFormatCommand(targets, props as Record<string, unknown>);
    } catch (err) {
      log.warn('[InputHandler] applyParaPropsToRange 실패:', err);
    }
  }

  /** 셀 블록이나 선택 범위에 글자 서식을 적용한다 (커맨드 시스템용) */
  applyCharPropsAtCursor(props: Partial<CharProperties>): void {
    this.applyCharFormat(props);
  }

  /** 커서 위치 문단에 문단 서식을 적용한다 (커맨드 시스템용) */
  applyParaPropsAtCursor(props: Partial<ParaProperties>): void {
    this.applyParaFormat(props as Record<string, unknown>);
  }

  /**
   * [Task #2374] 이미 적용된 양식 값 변경을 역연산 커맨드로 기록한다(no-op 제외).
   * 미기록 시 이후 스냅샷 undo 가 값 변경 이전 문서를 복원해 양식 값을 무언 파괴한다
   * (#2337 계급). 양식 모드에서는 snapshot 이 게이트에서 드롭되므로 record 가 유일한
   * 기록 경로다. before==after(이미 선택된 라디오 재클릭 등)는 유령 엔트리 방지를 위해
   * 기록하지 않는다.
   */
  private recordFormValueChanges(targets: FormValueTarget[]): void {
    const changed = targets.filter((t) => t.beforeJson !== t.afterJson);
    if (changed.length === 0) return;
    this.executeOperation({
      kind: 'record',
      command: new SetFormValueCommand(changed, this.cursor.getPosition()),
    });
  }

  /**
   * 셀 내부 컨트롤 locator (뮤테이션 분기와 record 대상이 같은 조건을 공유).
   *
   * 셀 안 양식 개체는 hit 결과의 para 가 "표를 담은 최상위 문단" 이고 ci 는 "셀 문단 안의
   * 컨트롤 인덱스" 다(form_query.rs get_form_object_at_native). 따라서 flat
   * setFormValue(sec, para, ci) 로 쓰면 표 컨트롤 슬롯을 가리켜 항상 실패한다
   * (set_form_value_native 의 `not a form object`). 셀 안이면 반드시 이 locator 로
   * setFormValueInCell 을 쓰고, 기록에도 inCell 을 실어야 undo 가 같은 슬롯을 되돌린다.
   */
  private formInCellLoc(formHit: FormObjectHitResult):
    { tablePara: number; tableCi: number; cellIdx: number; cellPara: number } | undefined {
    return (formHit.inCell && formHit.tablePara !== undefined && formHit.tableCi !== undefined
        && formHit.cellIdx !== undefined && formHit.cellPara !== undefined)
      ? { tablePara: formHit.tablePara, tableCi: formHit.tableCi, cellIdx: formHit.cellIdx, cellPara: formHit.cellPara }
      : undefined;
  }

  /** 양식 개체 클릭 처리 */
  handleFormObjectClick(formHit: FormObjectHitResult, pageIdx: number, _zoom: number): void {
    if (!formHit.found || formHit.sec === undefined || formHit.para === undefined || formHit.ci === undefined) return;

    const { sec, para, ci, formType } = formHit;

    const inCellLoc = this.formInCellLoc(formHit);

    // 셀 내부 폼 값 설정 헬퍼
    const setFormVal = (valueJson: string) => {
      if (inCellLoc) {
        this.wasm.setFormValueInCell(sec, inCellLoc.tablePara, inCellLoc.tableCi,
          inCellLoc.cellIdx, inCellLoc.cellPara, ci, valueJson);
      } else {
        this.wasm.setFormValue(sec, para, ci, valueJson);
      }
    };

    switch (formType) {
      case 'CheckBox': {
        // 체크박스 토글: value 0↔1
        const oldValue = formHit.value ?? 0;
        const newValue = oldValue === 0 ? 1 : 0;
        const afterJson = JSON.stringify({ value: newValue });
        setFormVal(afterJson);
        this.recordFormValueChanges([{
          sec, para, ci, inCell: inCellLoc,
          beforeJson: JSON.stringify({ value: oldValue }),
          afterJson,
        }]);
        this.afterEdit();
        break;
      }
      case 'RadioButton': {
        // 라디오 버튼: 같은 그룹 내 다른 라디오 버튼 해제 후 선택
        this.handleRadioButtonClick(sec, para, ci);
        break;
      }
      case 'PushButton': {
        void executeFormButton({ owner: this, wasm: this.wasm, eventBus: this.eventBus,
          executePlan: plan => this.executeFormActionPlan(plan) }, formHit, pageIdx)
          .catch(error => showToast({ message: String(error) }));
        break;
      }
      case 'ComboBox': {
        this.showComboBoxOverlay(sec, para, ci, formHit, pageIdx);
        break;
      }
      case 'Edit': {
        this.showEditOverlay(sec, para, ci, formHit, pageIdx);
        break;
      }
    }
  }

  executeFormActionPlan(plan: FormActionPlan): void {
    assertFormActionsEnabled();
    const formOnly = plan.commands.every(command => command.name === 'Print' || command.name === 'FileSave');
    if (this.editMode === 'form' && !formOnly) throw new Error('FORM_ACTION_PROTECTED: 양식 모드에서는 양식 값만 변경할 수 있습니다.');
    for (const command of plan.commands) {
      const id = command.name === 'Print' ? 'file:print' : command.name === 'FileSave' ? 'file:save' : null;
      if (id && !this.dispatcher?.isEnabled(id)) throw new Error('FORM_ACTION_HOST_UNAVAILABLE');
    }
    if (plan.updates.length || plan.commands.some(command => command.name !== 'Print' && command.name !== 'FileSave')) {
      let applied = false;
      this.formActionOnly = formOnly;
      try {
        this.executeOperation({ kind: 'snapshot', operationType: 'formAction', selectionBefore: null,
          operation: wasm => { const result = applyFormActionPlan(wasm, plan, this.cursor.getPosition()); applied = true; return result; },
        });
      } finally { this.formActionOnly = false; }
      if (!applied) throw new Error('FORM_ACTION_REJECTED');
    }
    for (const command of plan.commands) {
      if (command.name === 'Print') this.dispatcher?.dispatch('file:print');
      else if (command.name === 'FileSave') this.dispatcher?.dispatch('file:save');
    }
  }

  /** 라디오 버튼 클릭: 같은 그룹 내 다른 라디오 버튼 해제 */
  private handleRadioButtonClick(sec: number, para: number, ci: number): void {
    // 현재 클릭된 라디오 버튼의 그룹 이름 조회
    const info = this.wasm.getFormObjectInfo(sec, para, ci);
    if (!info.ok) return;

    const groupName = info.properties?.['GroupName'] ?? '';
    // [Task #2374] 그룹 해제+선택은 다중 쓰기 — 이전 값을 캡처해 1 엔트리로 원자 기록
    // (개별 기록 시 undo 가 해제만 복원하는 반쪽 상태를 만든다).
    const changes: FormValueTarget[] = [];

    // 같은 문단 내 다른 라디오 버튼 찾아서 해제
    // (HWP 양식에서 라디오 버튼은 보통 같은 문단에 배치됨)
    const section = sec;
    // 동일 문단의 모든 컨트롤을 순회하여 같은 그룹의 라디오 버튼 해제
    for (let i = 0; i < 50; i++) { // 최대 50개 컨트롤 검사
      if (i === ci) continue;
      const otherInfo = this.wasm.getFormObjectInfo(section, para, i);
      if (!otherInfo.ok || otherInfo.formType !== 'RadioButton') continue;
      const otherGroup = otherInfo.properties?.['GroupName'] ?? '';
      if (otherGroup === groupName && otherInfo.value !== 0) {
        this.wasm.setFormValue(section, para, i, JSON.stringify({ value: 0 }));
        changes.push({
          sec: section, para, ci: i,
          beforeJson: JSON.stringify({ value: otherInfo.value }),
          afterJson: JSON.stringify({ value: 0 }),
        });
      }
    }

    // 클릭된 라디오 버튼 선택
    this.wasm.setFormValue(sec, para, ci, JSON.stringify({ value: 1 }));
    changes.push({
      sec, para, ci,
      beforeJson: JSON.stringify({ value: info.value ?? 0 }),
      afterJson: JSON.stringify({ value: 1 }),
    });
    this.recordFormValueChanges(changes);
    this.afterEdit();
  }

  /** 양식 개체 bbox를 scroll-content 내 절대 좌표로 변환 */
  private formBboxToOverlayRect(bbox: { x: number; y: number; w: number; h: number }, pageIdx: number): { left: number; top: number; width: number; height: number } {
    const zoom = this.viewportManager.getZoom();
    const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
    const scrollContent = this.container.querySelector('#scroll-content');
    const contentWidth = scrollContent?.clientWidth ?? 0;
    const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, contentWidth);

    return {
      left: pageLeft + bbox.x * zoom,
      top: pageOffset + bbox.y * zoom,
      width: bbox.w * zoom,
      height: bbox.h * zoom,
    };
  }

  /** 기존 양식 오버레이 제거 */
  private removeFormOverlay(): void {
    if (this.formOverlay) {
      try { this.formOverlay.remove(); } catch { /* 이미 제거됨 */ }
      this.formOverlay = null;
    }
  }

  /** ComboBox 드롭다운 오버레이 */
  private showComboBoxOverlay(sec: number, para: number, ci: number, formHit: FormObjectHitResult, pageIdx: number): void {
    this.removeFormOverlay();
    if (!formHit.bbox) return;

    const info = this.wasm.getFormObjectInfo(sec, para, ci);
    if (!info.ok) return;

    // 항목 목록: 스크립트 InsertString 추출 결과 (WASM에서 제공)
    const items: string[] = info.items ?? [];
    const currentText = formHit.text ?? '';

    if (items.length === 0) {
      // 항목 없으면 Edit 오버레이로 대체
      this.showEditOverlay(sec, para, ci, formHit, pageIdx);
      return;
    }

    const rect = this.formBboxToOverlayRect(formHit.bbox, pageIdx);
    const fontSize = Math.max(rect.height * 0.6, 10);
    const itemHeight = fontSize * 1.6;

    // 컨테이너 (콤보박스 위치에 드롭다운 리스트 표시)
    const dropdown = document.createElement('div');
    dropdown.className = 'form-combo-dropdown';
    dropdown.style.left = `${rect.left}px`;
    dropdown.style.top = `${rect.top + rect.height}px`;
    dropdown.style.width = `${rect.width}px`;

    for (const item of items) {
      const row = document.createElement('div');
      row.className = 'form-combo-item' + (item === currentText ? ' selected' : '');
      row.textContent = item;
      row.style.fontSize = `${fontSize}px`;
      row.style.lineHeight = `${itemHeight}px`;
      row.addEventListener('mousedown', (e) => {
        e.preventDefault();
        this.wasm.setFormValue(sec, para, ci, JSON.stringify({ text: item }));
        // [Task #2374] 콤보 선택 기록(동일 항목 재선택은 no-op 제외).
        this.recordFormValueChanges([{
          sec, para, ci,
          beforeJson: JSON.stringify({ text: currentText }),
          afterJson: JSON.stringify({ text: item }),
        }]);
        this.removeFormOverlay();
        this.afterEdit();
      });
      dropdown.appendChild(row);
    }

    // 외부 클릭 시 닫기
    const onDocClick = (e: MouseEvent) => {
      if (!dropdown.contains(e.target as Node)) {
        this.removeFormOverlay();
        document.removeEventListener('mousedown', onDocClick, true);
      }
    };
    // 다음 프레임에 등록 (현재 클릭 이벤트 무시)
    requestAnimationFrame(() => {
      document.addEventListener('mousedown', onDocClick, true);
    });

    const scrollContent = this.container.querySelector('#scroll-content');
    (scrollContent ?? this.container).appendChild(dropdown);
    this.formOverlay = dropdown;
  }

  /** Edit 입력 오버레이 */
  private showEditOverlay(sec: number, para: number, ci: number, formHit: FormObjectHitResult, pageIdx: number): void {
    this.removeFormOverlay();
    if (!formHit.bbox) return;

    const rect = this.formBboxToOverlayRect(formHit.bbox, pageIdx);

    const input = document.createElement('input');
    input.type = 'text';
    input.value = formHit.text ?? '';
    input.className = 'form-edit-input';
    input.style.left = `${rect.left}px`;
    input.style.top = `${rect.top}px`;
    input.style.width = `${rect.width}px`;
    input.style.height = `${rect.height}px`;
    input.style.fontSize = `${rect.height * 0.6}px`;

    // Enter 커밋의 오버레이 제거가 blur 커밋을 재유발해도 이중 적용·이중 기록되지 않게 1회 가드.
    let committed = false;
    const commit = () => {
      if (committed) return;
      committed = true;
      // 셀 안 Edit 필드는 flat setFormValue 로 쓰면 표 컨트롤 슬롯을 가리켜 조용히 실패한다
      // (CheckBox 분기와 동일 조건 — formInCellLoc 참고). 기록에도 inCell 을 실어야 undo 가
      // 같은 슬롯을 되돌린다(SetFormValueCommand.apply 가 inCell 로 분기).
      const inCellLoc = this.formInCellLoc(formHit);
      const afterJson = JSON.stringify({ text: input.value });
      if (inCellLoc) {
        this.wasm.setFormValueInCell(sec, inCellLoc.tablePara, inCellLoc.tableCi,
          inCellLoc.cellIdx, inCellLoc.cellPara, ci, afterJson);
      } else {
        this.wasm.setFormValue(sec, para, ci, afterJson);
      }
      // [Task #2374] 편집 필드 커밋 기록(동일 텍스트는 no-op 제외).
      this.recordFormValueChanges([{
        sec, para, ci, inCell: inCellLoc,
        beforeJson: JSON.stringify({ text: formHit.text ?? '' }),
        afterJson,
      }]);
      this.removeFormOverlay();
      this.afterEdit();
    };

    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        commit();
      } else if (e.key === 'Escape') {
        e.preventDefault();
        // 취소는 blur가 뒤따라도 값을 적용하거나 히스토리를 기록하지 않아야 한다.
        committed = true;
        this.removeFormOverlay();
      }
    });
    input.addEventListener('blur', () => {
      commit();
    });

    const scrollContent = this.container.querySelector('#scroll-content');
    (scrollContent ?? this.container).appendChild(input);
    this.formOverlay = input;

    requestAnimationFrame(() => {
      input.focus();
      input.select();
    });
  }
}
