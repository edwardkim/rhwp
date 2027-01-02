import { log } from './log.ts';
import { isHwp3Document } from './document-signature.ts';
import { t } from '../i18n/index.ts';
import { publishPreparedPdf } from './pdf-open';
import { RecoveryCipher } from '../recovery/recovery-crypto';
import init, { HwpDocument, version } from '@wasm/rhwp.js';
import { CanvasMetricSession, withPortableMetrics } from './canvas-metric-session';
import { HostCanvasFontSession, type HostCanvasFontResolver, scopedHostCanvasFont, withHostCanvasFonts } from './host-canvas-fonts';
import { EQUATION_SOURCE_FAMILIES, EquationSourceFontSession, type EquationSourceFontDocument } from './equation-source-font-session';
import { ordinaryTextFontFaceData, type OrdinaryTextFontSource } from './ordinary-text-font';
import { NativePuaFontSession, type NativePuaFontDocument } from './native-pua-font-session';
import { CanvasFontResolutionScope } from './canvas-font-resolution-scope';
import { MetafileFontSession, type MetafileFontDocument } from './metafile-font-session';
import { releaseHostLayoutPrograms, hostFontLayoutEnabled, hasHostFontProvider, prepareHostFontCatalog, getHostFontState, getLocalFontState, localFontFaceKey, resolveRendererLocalFontCandidates, type LocalFontRecord } from './local-fonts';
import { collectHostFontRequests } from './host-font-requests';
import type { BodyParagraphAddress, CanvasMetricDocument } from './canvas-metric-session';
import { requireCharShapeRunsDocument, parseCharShapeRuns, validateCharShapeRuns } from './char-shape-runs';
import type { CharShapeRun } from './types';
import type { HyperlinkTarget, HyperlinkContext } from './hyperlink';
import { memoAnchorMatchesTarget, type MemoAnchor } from './memo';
import { MemoEditError, requireMemoSuccess, memoTargetPath, type MemoInfo } from './memo-editor';
import * as wasmExports from '@wasm/rhwp.js';
import { inspectFontSymbols } from './wasm-font-symbol-coverage';
import { hasPdfImportCapability } from './pdf-import-capability';
import { createDocumentForBytes } from './pdf-import-layout';
import { userSettings } from './user-settings';
import { blake3 } from '@noble/hashes/blake3.js';
import { bytesToHex } from '@noble/hashes/utils.js';
import type { DocumentInfo, PageInfo, PageDef, SectionDef, PageBorderFillSettings, EndnoteShapeSettings, NoteEditInfo, CursorRect, HitTestResult, BodyFootnoteMarkerHit, FootnoteAtCursorResult, DeleteFootnoteResult, LineInfo, TableDimensions, CellInfo, CellBbox, CellProperties, TableProperties, DocumentPosition, MoveVerticalResult, SelectionRect, CharProperties, ParaProperties, CellPathEntry, CellPathLike, NavContextEntry, FieldInfoResult, BookmarkInfo, OutlineEntry, ControlPlace, NearestControl, LayerRenderProfile, PageLayerTree, CanvasKitDocumentPreflight } from './types';
import { parseCanvasKitDocumentPreflight } from './canvaskit-document-preflight';
import { readWholePageText, type PageText } from './page-text';
import type { FormControlChange, FormControlDelta, FormControlEntry, FormControlTarget } from '../engine/form-controls.ts';
import type { DescribedObject, DescribedObjectAddress } from './types';
import type { FormAddress } from '../../../rhwp-shared/forms/action-runtime';
import { LayerResourceStore } from './layer-resource-store';
import { readScreenPageChanges, type ScreenPageChanges } from './screen-page-changes';
import { ScreenQueryCache } from './screen-query-cache';
import { ScreenLayerCache } from './screen-layer-cache';
import { readCanvasLayerTree, readLayerTreeTransport, type LayerTreeExportOptions } from './layer-tree-transport';
import {
  normalizeHmlSaveState,
  parseHmlSaveState,
  type HmlSaveBlocker,
  type HmlSaveState,
} from './hml-save-capability';
import {
  getSelectionRectsInCellByPathWithPageHints,
  getSelectionRectsInCellWithPageHints,
  type CellSelectionRectDocument,
  type PathCellSelectionRectDocument,
  type SelectionPageHints,
} from './selection-page-hints';
import {
  parseLocalBodyTextReplaceResult,
  type LocalBodyTextReplaceResult,
} from './local-text-replace-result';
import {
  runReportedExport,
  type DocumentExportArtifact,
  type WasmDocumentExport,
} from './export-content-loss';

/** fresh WASM binding의 reported export 표면. 구버전 모듈은 런타임 가드에서 거부한다. */
interface ReportedWasmDocument {
  exportHwpWithReport(): WasmDocumentExport;
  exportHwpWithPasswordAndReport(password: string): WasmDocumentExport;
  exportHwpxWithReport(): WasmDocumentExport;
  exportHwpxWithPasswordAndReport(password: string): WasmDocumentExport;
}

interface FontDecisionTraceWasmDocument {
  getFontDecisionTrace(page: number, optionsJson: string): string;
}

/**
 * 문단 병합으로 사라진 문단의 스코프 메타데이터 (Task #2342).
 *
 * 병합 결과에 실려 오고 undo 분할에 그대로 되돌려주는 불투명 값이다 — 스튜디오는
 * 내용을 해석하지 않는다.
 */
export type RemovedParaMeta = Record<string, unknown>;

function serializeParaMeta(meta: RemovedParaMeta | undefined): string | undefined {
  return meta && JSON.stringify(meta);
}

/** HWPX 비표준 감지 경고 리포트 (#177). */
export interface ValidationReport {
  /** 경고 총 개수 */
  count: number;
  /** 경고 종류별 요약 (key: 한국어 설명, value: 개수) */
  summary: Record<string, number>;
  /** 개별 경고 목록 */
  warnings: Array<{
    section: number;
    paragraph: number;
    kind: 'LinesegArrayEmpty' | 'LinesegUncomputed' | 'LinesegTextRunReflow';
    cell: { ctrl: number; row: number; col: number; innerPara: number } | null;
  }>;
}

export type HmlWarningCode =
  | 'UnsupportedElement'
  | 'UnsupportedAttribute'
  | 'UnsupportedEquationSemantics'
  | 'MissingResource'
  | 'ExternalResourceBlocked'
  | 'InvalidReference'
  | 'LossyConversion';

export interface HmlOpenMetadata {
  format: 'hml';
  hwpmlVersion?: string;
  encoding: 'utf-8' | 'utf-16le' | 'utf-16be';
  resourceCount: number;
  /** HML로 다시 저장 가능한지 여부 (보존 불가 요소가 있으면 false). */
  hmlSavable: boolean;
  /** hmlSavable이 false일 때, 보존할 수 없는 요소의 경로 목록. */
  saveBlockers: HmlSaveBlocker[];
  warnings: Array<{
    code: HmlWarningCode;
    xmlPath: string;
    message: string;
    preserved: boolean;
  }>;
}

export interface TableCellResizeUpdate {
  cellIdx: number;
  widthDelta?: number;
  heightDelta?: number;
  localResize?: boolean;
  renderWidth?: number;
  renderHeight?: number;
}

export interface TableTransposeResult {
  ok: boolean;
  paraIdx?: number;
  controlIdx?: number;
  sourceRows: number;
  sourceCols: number;
  targetRows: number;
  targetCols: number;
}

/** deferred cell text mutation의 pagination 경계 결과 (#2214/#2424). */
export interface DeferredFocusedCellCursorGeometry {
  baseRevision: number;
  revision: number;
  sourceCharOffset: number;
  targetCharOffset: number;
  deltaX: number;
  /** 패치한 줄에서 확인한 삽입 위치. 구형 엔진은 끝점의 이동량만 준다. */
  startRect?: CursorRect;
}

export interface DeferredFocusedPagePatch {
  pageIndex: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface DeferredCellTextMutationResult {
  ok: boolean;
  charOffset: number;
  paginationDeferred: boolean;
  cellFlowChanged: boolean;
  /** stable tail edit가 focused page tree의 TextLine 캐시를 직접 갱신했는지. */
  focusedPageTreePatched: boolean;
  focusedCursorGeometry?: DeferredFocusedCellCursorGeometry;
  focusedPagePatch?: DeferredFocusedPagePatch;
}

function parseFocusedStartRect(rect?: CursorRect): CursorRect | undefined {
  const bounds = rect?.cellBounds;
  if (!rect || !bounds || rect.cellOverflowed !== false || rect.rotation !== undefined
    || !Number.isSafeInteger(rect.pageIndex) || rect.pageIndex < 0
    || ![rect.x, rect.y, rect.height, bounds.x, bounds.y, bounds.w, bounds.h].every(Number.isFinite)
    || rect.height <= 0 || bounds.w <= 0 || bounds.h <= 0
    || rect.x < bounds.x || rect.x > bounds.x + bounds.w
    || rect.y < bounds.y || rect.y + rect.height > bounds.y + bounds.h) {
    return undefined;
  }
  return rect;
}

function parseDeferredFocusedCellCursorGeometry(
  value: unknown,
): DeferredFocusedCellCursorGeometry | undefined {
  if (!value || typeof value !== 'object') return undefined;
  const candidate = value as Partial<DeferredFocusedCellCursorGeometry>;
  const integers = [
    candidate.baseRevision,
    candidate.revision,
    candidate.sourceCharOffset,
    candidate.targetCharOffset,
  ];
  if (
    !integers.every((item) => Number.isSafeInteger(item) && (item as number) >= 0)
    || (candidate.revision as number) <= (candidate.baseRevision as number)
    || typeof candidate.deltaX !== 'number'
    || !Number.isFinite(candidate.deltaX)
  ) {
    return undefined;
  }
  const startRect = parseFocusedStartRect(candidate.startRect);
  return {
    baseRevision: candidate.baseRevision as number,
    revision: candidate.revision as number,
    sourceCharOffset: candidate.sourceCharOffset as number,
    targetCharOffset: candidate.targetCharOffset as number,
    deltaX: candidate.deltaX,
    ...(startRect ? { startRect } : {}),
  };
}

function parseDeferredFocusedPagePatch(value: unknown): DeferredFocusedPagePatch | undefined {
  if (!value || typeof value !== 'object') return undefined;
  const candidate = value as Partial<DeferredFocusedPagePatch>;
  const numbers = [
    candidate.x,
    candidate.y,
    candidate.width,
    candidate.height,
  ];
  if (
    !Number.isSafeInteger(candidate.pageIndex)
    || (candidate.pageIndex as number) < 0
    || !numbers.every((item) => typeof item === 'number' && Number.isFinite(item))
    || (candidate.width as number) <= 0
    || (candidate.height as number) <= 0
  ) {
    return undefined;
  }
  return {
    pageIndex: candidate.pageIndex as number,
    x: candidate.x as number,
    y: candidate.y as number,
    width: candidate.width as number,
    height: candidate.height as number,
  };
}

export type DeferredPaginationStatus = 'none' | 'pending' | 'complete' | 'fallback' | 'stale';

export interface DeferredPaginationResult {
  ok: boolean;
  status: DeferredPaginationStatus;
  revision: number;
  fragmentsProcessed: number;
  pageCount: number;
}

import { substituteCssFontFamily } from './font-substitution';
import { rememberRawCanvasFontDescriptor } from './canvas-font-raw';
import type { FileSystemFileHandleLike } from '@/command/file-system-access';

let canvasFontSubstitutionInstalled = false;

const canvasFontResolution = new CanvasFontResolutionScope(
  font => scopedHostCanvasFont(font) ?? substituteCssFontFamily(font),
);

function withCanvasFontResolution<T>(session: HostCanvasFontResolver | null, operation: () => T): T {
  return withHostCanvasFonts(session, () => canvasFontResolution.run(operation));
}

function installCanvasFontSubstitution(): void {
  if (canvasFontSubstitutionInstalled) return;
  if (typeof CanvasRenderingContext2D === 'undefined') return;

  const proto = CanvasRenderingContext2D.prototype;
  const descriptor = Object.getOwnPropertyDescriptor(proto, 'font');
  if (!descriptor?.get || !descriptor.set || descriptor.configurable === false) return;
  rememberRawCanvasFontDescriptor(descriptor);

  Object.defineProperty(proto, 'font', {
    configurable: true,
    enumerable: descriptor.enumerable,
    get() {
      return descriptor.get!.call(this);
    },
    set(value: string) {
      descriptor.set!.call(this, canvasFontResolution.resolve(String(value)));
    },
  });
  canvasFontSubstitutionInstalled = true;
}

import { invalidateDeclaredOtfPrograms, prepareDeclaredOtfPrograms, prepareDeclaredFontPrograms, type DocumentFontSelectionPlan } from './declared-font-environment';
import { prepareDeclaredHostFontPrograms } from './declared-host-font-programs';
import { documentFontPreferences, applyDocumentFontPreferences } from './document-font-preferences.ts';

interface DocumentFontEnvironmentApi {
  getDocumentFontSelectionPlan(): string;
  buildFontEnvironmentFromAvailablePrograms(snapshot: string): string;
  setFontEnvironment(environment?: string): boolean;
}

export class WasmBridge {
  private doc: HwpDocument | null = null;
  private canvasMetrics = new CanvasMetricSession();
  private readonly hostCanvasFonts = new HostCanvasFontSession(inspectFontSymbols);
  private readonly nativePuaFonts = new NativePuaFontSession();
  private readonly equationSourceFonts = new EquationSourceFontSession();
  private readonly metafileFonts = new MetafileFontSession();
  private canvasFontGeneration = 0;
  private preparedWebCanvasFonts?: { document: number; fonts: number; host: number };
  private pageHostFontRequests?: {
    document: number;
    provider: number;
    fonts: number;
    canvasMetrics: boolean;
    pages: LocalFontRecord[][];
  };

  private canvasMetricDocument(): CanvasMetricDocument | null {
    const doc = this.doc as unknown as Partial<CanvasMetricDocument> | null;
    return doc && ['collectCanvasMetricRequests', 'registerCanvasMetricReplies', 'selectCanvasMetrics', 'canvasMetricsActive', 'getCanvasPageLayerTree']
      .every(key => typeof doc[key as keyof CanvasMetricDocument] === 'function') ? doc as CanvasMetricDocument : null;
  }

  invalidateCanvasMetricFonts(): void {
    if (this.doc) {
      for (const family of this.hostLayoutFamilies) this.hostCanvasFonts.clearFamily(this.doc, family);
    }
    this.hostLayoutFamilies.clear();
    this.nativePuaFonts.clear(this.doc as unknown as NativePuaFontDocument | null);
    invalidateDeclaredOtfPrograms(this.doc as unknown as NativePuaFontDocument | null);
    this.canvasFontGeneration += 1;
    this.invalidateCanvasMetrics();
  }

  get canvasMetricFontGeneration(): number { return this.canvasFontGeneration; }

  /** Discard suspect measurements without manufacturing an external font change. */
  invalidateCanvasMetrics(): void {
    this.preparedWebCanvasFonts = undefined;
    this.pageHostFontRequests = undefined;
    this.canvasMetrics.invalidate();
    this.canvasMetricDocument()?.selectCanvasMetrics(false);
  }

  async prepareCanvasMetrics(
    backend: string, isCurrent: () => boolean = () => true, editedPage: number | null = null,
    bodyParagraph?: BodyParagraphAddress,
  ): Promise<boolean> {
    if (editedPage === null || backend !== 'canvas2d') this.pageHostFontRequests = undefined;
    const doc = this.doc;
    const documentGeneration = this._documentGeneration;
    const current = () => this.doc === doc && this._documentGeneration === documentGeneration && isCurrent();
    const fonts = this.canvasFontGeneration;
    const webFontHost = backend === 'canvas2d' && !hasHostFontProvider() ? getHostFontState().generation : null;
    const prepared = this.preparedWebCanvasFonts;
    const metricDoc = this.canvasMetricDocument();
    if (bodyParagraph && webFontHost !== null
      && prepared?.document === documentGeneration && prepared.fonts === fonts && prepared.host === webFontHost
      && document.fonts.status === 'loaded' && current()
      && Array.from({ length: bodyParagraph.restructuredCount ?? 1 }, (_, offset) => bodyParagraph.paragraphIndex + offset)
        .every(paragraph => metricDoc?.canvasMetricsCoverBodyParagraph?.(documentGeneration, fonts,
          bodyParagraph.sectionIndex, paragraph))) {
      // The edit only changed text in paragraphs whose font needs are already supplied.
      return false;
    }
    // A superseding local edit cannot reuse a partially prepared font environment.
    this.preparedWebCanvasFonts = undefined;
    if (this.hasHostFontLayoutEnvironment && backend !== 'canvas2d') {
      await this.prepareDeclaredFontEnvironment(backend);
      if (!current()) return false;
    }
    const metafileFontGeneration = this.canvasFontGeneration;
    if (!await this.metafileFonts.prepare(doc as unknown as MetafileFontDocument | null,
      metafileFontGeneration, () => current() && this.canvasFontGeneration === metafileFontGeneration)) return false;
    if (backend === 'canvas2d' && hasHostFontProvider()) {
      invalidateDeclaredOtfPrograms(doc as unknown as NativePuaFontDocument | null);
      // 호스트 공급자는 아래 페이지별 요청으로 수식 원 face를 등록한다.
      this.equationSourceFonts.clear(doc as unknown as EquationSourceFontDocument | null);
      const generation = getHostFontState().generation;
      await prepareHostFontCatalog();
      const catalog = getHostFontState();
      if (!current() || generation !== catalog.generation) return false;
      const records = catalog.count === 0 ? [] : this.collectDocumentHostFontRequests(
        doc, generation, editedPage);
      await this.hostCanvasFonts.prepare(records, doc, current, hostFontLayoutEnabled());
      if (!current() || generation !== getHostFontState().generation) return false;
      const puaFontGeneration = this.canvasFontGeneration;
      if (!await this.nativePuaFonts.prepare(doc as unknown as NativePuaFontDocument | null,
        puaFontGeneration, record => this.hostCanvasFonts.isPrepared(record),
        () => current() && this.canvasFontGeneration === puaFontGeneration)) return false;
    } else {
      this.hostCanvasFonts.reset();
      this.nativePuaFonts.clear(doc as unknown as NativePuaFontDocument | null);
      if (backend === 'canvas2d') {
        // 승인된 로컬 글꼴의 수식 원 face는 첫 paint 전에 등록한다. 등록이 없으면 엔진은 그 face의
        // 글리프를 공개 수식 글꼴로 대체한다.
        await this.equationSourceFonts.prepare(doc as unknown as EquationSourceFontDocument | null,
          EQUATION_SOURCE_FAMILIES,
          `${this._documentGeneration}:${this.canvasFontGeneration}:${getLocalFontState().detectedAt ?? ''}`,
          current);
        if (!current()) return false;
      }
      // Browser-local programs own the common portable advances on both renderers.
      // Canvas2D supplemental metrics remain a separate, screen-only contract.
      if (!hasHostFontProvider()) {
        prepareDeclaredOtfPrograms(doc as unknown as NativePuaFontDocument | null, fonts);
      }
    }
    if (!metricDoc || !current()) return false;
    const changed = await this.canvasMetrics.prepare(metricDoc,
      { document: this._documentGeneration, fonts: this.canvasFontGeneration }, backend,
      current, () => document.fonts.ready, () => {
        const context = document.createElement('canvas').getContext('2d');
        return context ? this.hostCanvasFonts.measurementContext(context) : null;
      });
    if (changed) this.pageHostFontRequests = undefined;
    if (webFontHost !== null && webFontHost === getHostFontState().generation && current()
      && fonts === this.canvasFontGeneration && this.canvasMetrics.prepared) {
      this.preparedWebCanvasFonts = { document: documentGeneration, fonts, host: webFontHost };
    }
    return changed;
  }

  private collectDocumentHostFontRequests(
    doc: HwpDocument | null, provider: number, editedPage: number | null,
  ): LocalFontRecord[] {
    // Full preparation starts from portable layout. A page-local edit refers to the
    // current screen layout, whose cuts can differ when supplemental metrics are on.
    const collectRequests = () => {
      const canvasMetrics = this.canvasMetricDocument()?.canvasMetricsActive() ?? false;
      const count = this.pageCount;
      const cached = this.pageHostFontRequests;
      const collect = (index: number) => collectHostFontRequests(this.getPageLayerTreeObject(index, 'screen', { forScreenReplay: true }));
      let pages: LocalFontRecord[][];
      if (editedPage !== null && Number.isInteger(editedPage) && editedPage >= 0 && editedPage < count
        && cached?.document === this._documentGeneration && cached.provider === provider
        && cached.fonts === this.canvasFontGeneration && cached.canvasMetrics === canvasMetrics
        && cached.pages.length === count) {
        pages = cached.pages;
        pages[editedPage] = collect(editedPage);
      } else {
        pages = Array.from({ length: count }, (_, index) => collect(index));
      }
      this.pageHostFontRequests = {
        document: this._documentGeneration, provider, fonts: this.canvasFontGeneration, canvasMetrics, pages,
      };
      const selected = new Map<string, LocalFontRecord>();
      for (const requests of pages) {
        for (const record of requests) selected.set(localFontFaceKey(record), record);
      }
      for (const record of this.nativePuaFonts.records(doc as unknown as NativePuaFontDocument | null)) {
        selected.set(localFontFaceKey(record), record);
      }
      return [...selected.values()];
    };
    return editedPage === null ? this.withPortableMetrics(collectRequests) : collectRequests();
  }

  releaseCanvasFontResources(): void {
    releaseHostLayoutPrograms();
    if (!this.hasHostFontLayoutEnvironment) this.hostLayoutFamilies.clear();
    this.hostCanvasFonts.reset();
    this.invalidateCanvasMetrics();
  }

  getHostCanvasFontDiagnostics(): { loaded: number; pending: number; failed: number } {
    return this.hostCanvasFonts.diagnostics();
  }

  /** CanvasKit의 일반 텍스트도 현재 문서의 공통 기본 윤곽 처리를 소비한다. */
  prepareOrdinaryTextFont(data: ArrayBuffer, faceIndex = 0): ArrayBuffer | null {
    return ordinaryTextFontFaceData(data, faceIndex, this.doc as OrdinaryTextFontSource | null);
  }

  withPortableMetrics<T>(operation: () => T): T {
    return withCanvasFontResolution(null, () => withPortableMetrics(this.canvasMetricDocument(), operation));
  }
  private initialized = false;
  private _fileName = 'document.hwp';
  private _isNewDocument = false;
  private _currentFileHandle: FileSystemFileHandleLike | null = null;
  /** 현재 backing copy의 보호 의도만 보관한다. 암호 문자열은 보관하지 않는다. */
  private _recoveryCipher: RecoveryCipher | null = null;
  onRecoveryProtectionChanged?: () => void;
  private _pdfImport: Record<string, unknown> | null = null;
  private _requiresPasswordForSave = false;
  private _loadedHwp3 = false;
  private _documentDigest: string | null = null;
  /** 같은 바이트를 다시 열어도 구분되는 문서 인스턴스 세대. */
  private _documentGeneration = 0;
  private automaticFontEnvironment: { generation: number; id: string } | null = null;
  private automaticFontPrograms: { generation: number; fingerprint: string } | null = null;
  private automaticFontRequest = 0;
  private hostLayoutDocumentGeneration: number | null = null;
  private readonly hostLayoutFamilies = new Set<string>();

  get hasHostFontLayoutEnvironment(): boolean {
    return this.hostLayoutDocumentGeneration === this._documentGeneration;
  }
  private readonly screenQueryCache = new ScreenQueryCache();
  private readonly screenLayerCache = new ScreenLayerCache();
  private readonly layerResourceStore = new LayerResourceStore();
  /** 개발 진단에서만 읽는 wasm 선형 메모리. 일반 wasm-glue에는 없을 수 있다. */
  private wasmLinearMemory: WebAssembly.Memory | null = null;
  /** [#3313] 외부 연결 그림 비동기 주입 완료 훅 — 주입 성공(>0)시에만 호출된다.
   * 첫 렌더 이후에 fetch 가 끝나면 뷰가 재갱신 없이는 이미지를 표시하지 못하므로,
   * main 쪽에서 뷰 갱신을 배선한다 (dirty 마킹 없는 뷰 전용 경로여야 함). */
  onExternalImagesInjected?: (injected: number) => void;
  /** 문서 로드·새 문서·저장 이름 확정 후 알림. 메인 창만 제목 갱신을 구독한다. */
  onFileNameChanged?: (fileName: string) => void;

  async initialize(): Promise<void> {
    if (this.initialized) return;
    installCanvasFontSubstitution();
    this.installMeasureTextWidth();
    // @wasm path alias는 개발 glue를 가리킬 수 있어 init 반환값을 unknown으로 추론한다.
    // wasm-bindgen의 InitOutput memory만 선택적으로 읽고, 개발 glue의 memory 부재는 허용한다.
    // 부트 장기 태스크 분해용 고정 마크(#11307 R4) — 관측 전용이라 게이트 없이 남긴다.
    performance.mark('rhwp:wasm-init:start');
    const wasmModule = await init() as { memory?: WebAssembly.Memory };
    performance.mark('rhwp:wasm-init:done');
    performance.measure('rhwp:wasm-init', 'rhwp:wasm-init:start', 'rhwp:wasm-init:done');
    this.wasmLinearMemory = wasmModule.memory ?? null;
    this.initialized = true;
    log.info(`[WasmBridge] WASM 초기화 완료 (rhwp ${version()})`);
  }

  /**
   * WASM 모듈 export namespace를 내부 런타임에 빌려준다.
   *
   * 문서 핸들처럼 소유권을 넘기지 않는다. 개발 전용 렌더 런타임만 이 값을 받아 feature export
   * 존재 여부를 확인하며, 소켓·감시자·재도색 수명은 `main.ts`가 소유한다 (#4636, #4641).
   */
  getWasmModuleExports(): object {
    return wasmExports;
  }

  /**
   * 현재 wasm 선형 메모리 크기(byte). glue가 이를 노출하지 않으면 `null` 이다.
   * 개발 전용 패치 세션 경고에만 쓰며, 수명/용량 판정의 기준으로 사용하지 않는다.
   */
  getWasmLinearMemoryBytes(): number | null {
    return this.wasmLinearMemory?.buffer.byteLength ?? null;
  }

  /** WASM 렌더러가 호출하는 텍스트 폭 측정 함수를 등록한다 */
  private installMeasureTextWidth(): void {
    if ((globalThis as Record<string, unknown>).measureTextWidth) return;
    let ctx: CanvasRenderingContext2D | null = null;
    let lastFont = '';
    (globalThis as Record<string, unknown>).measureTextWidth = (font: string, text: string): number => {
      if (!ctx) {
        ctx = document.createElement('canvas').getContext('2d');
      }
      const resolved = scopedHostCanvasFont(font) ?? (canvasFontSubstitutionInstalled ? font : substituteCssFontFamily(font));
      if (resolved !== lastFont) {
        ctx!.font = resolved;
        lastFont = resolved;
      }
      return ctx!.measureText(text).width;
    };
  }

  /**
   * 문서 IR만 해제한다. WASM 모듈 초기화 상태는 유지한다.
   * 비교 상세 창 등 보조 WasmBridge 인스턴스에서 반복 로드 시 메모리 누수를 줄이기 위해 사용한다.
   */
  releaseDocument(): void {
    this._documentGeneration += 1;
    this.releaseCanvasFontResources();
    this.clearLayerResourceCache();
    if (this.doc) {
      try {
        this.doc.free();
      } catch {
        /* noop */
      }
      this.doc = null;
    }
    this._currentFileHandle = null;
    this.setRecoveryCipher(null);
    this._pdfImport = null;
    this._requiresPasswordForSave = false;
    this._loadedHwp3 = false;
    this._documentDigest = null;
  }

  private loadDocumentAtomically(
    data: Uint8Array,
    fileName: string | undefined,
    requiresPasswordForSave: boolean,
    createDocument: () => HwpDocument,
    validate?: (document: HwpDocument) => void,
    prepared?: { digest: string },
  ): void {
    const nextFileName = fileName ?? 'document.hwp';
    const nextDocumentDigest = prepared?.digest ?? `blake3:${bytesToHex(blake3(data))}`;
    let nextDoc: HwpDocument | null = null;

    try {
      nextDoc = createDocument();
      if (!prepared) nextDoc.convertToEditable();
      validate?.(nextDoc);
      if (!prepared) this.ensureParagraphStableIdsFor(nextDoc);
      nextDoc.setFileName(nextFileName);

    } catch (error) {
      if (nextDoc && !prepared) {
        try { nextDoc.free(); } catch { /* candidate cleanup */ }
      }
      throw error;
    }
    // Candidate preparation ends before this commit. Observers and cleanup may
    // fail, but cannot return ownership of an already published document.
    const previousDoc = this.doc;
    this.doc = nextDoc;
    this._fileName = nextFileName;
    this._isNewDocument = false;
    this._currentFileHandle = null;
    const previousCipher = this._recoveryCipher;
    this._recoveryCipher = null;
    this._pdfImport = null;
    this._requiresPasswordForSave = requiresPasswordForSave;
    this._loadedHwp3 = isHwp3Document(data);
    this._documentDigest = nextDocumentDigest;
    this._documentGeneration += 1;
    const notify = (work: () => void) => {
      try { work(); } catch (error) { log.warn('[WasmBridge] 문서 교체 후 정리/알림 실패', error); }
    };
    notify(() => previousCipher?.dispose());
    notify(() => this.releaseCanvasFontResources());
    notify(() => this.clearLayerResourceCache());
    if (previousDoc) notify(() => previousDoc.free());
    if (previousCipher) notify(() => this.onRecoveryProtectionChanged?.());
    notify(() => this.onFileNameChanged?.(this._fileName));
    void this.populateExternalImagesFromDevServer();
  }

  loadDocument(data: Uint8Array, fileName?: string): DocumentInfo {
    // PDF는 환경 설정의 가져오기 배치를 따른다. 다른 형식과 기본 배치는 같은 생성자를 쓴다.
    const layout = userSettings.getPdfImportLayout();
    this.loadDocumentAtomically(
      data,
      fileName,
      false,
      () => createDocumentForBytes(HwpDocument, data, layout),
    );
    return this.getDocumentInfo();
  }

  hasPdfImportCapability(): boolean {
    return hasPdfImportCapability(HwpDocument);
  }

  classifyHyperlinkDestination(uri: string): import('./link-navigation').LinkDestination | null {
    const destination = JSON.parse(HwpDocument.classifyHyperlinkDestination(uri));
    return destination.kind ? destination : null;
  }

  getPdfImportPolicy(options: object = {}): import('./pdf-open').PdfImportPolicy {
    return JSON.parse(HwpDocument.getPdfImportPolicyWithOptions(options));
  }

  async loadImportedPdf(result: import('./pdf-open').PreparedPdfDocument, fileName: string,
    signal = new AbortController().signal, generation = this.documentGeneration): Promise<DocumentInfo> {
    await publishPreparedPdf(result, signal, () => generation === this.documentGeneration, {
      create: timeout => {
        const api = (wasmExports as unknown as { PdfEditorReopen: {
          open(data: Uint8Array, options: object, maximum: number, remaining: number, timeout: number):
            { takeDocument(): HwpDocument; free(): void } } }).PdfEditorReopen;
        if (!api) throw new Error('PDF_IMPORT_DISABLED: 편집 문서 재열기 API가 없습니다.');
        const owner = api.open(result.editable, JSON.parse(result.reopen.options),
          result.reopen.inputBytes, result.reopen.decodedBytes, timeout);
        try { return owner.takeDocument(); } finally { owner.free(); }
      },
      prepare: document => {
        document.convertToEditable();
        if (document.pageCount() !== result.pageCount) throw new Error('PDF_REOPEN_PAGE_COUNT: 편집 문서의 쪽수가 일치하지 않습니다.');
        this.ensureParagraphStableIdsFor(document);
        document.setFileName(fileName);
      },
      publish: (document, digest) => {
        this.loadDocumentAtomically(result.input, fileName, false, () => document, undefined, { digest });
        this._pdfImport = result.diagnostics;
      },
      destroy: document => document.free(),
    });
    return this.getDocumentInfo();
  }

  getPdfImportDiagnostics(): Record<string, unknown> | null {
    if (this._pdfImport) return this._pdfImport;
    const api = this.doc as unknown as { getPdfImportDiagnostics?: () => string } | null;
    return api?.getPdfImportDiagnostics ? JSON.parse(api.getPdfImportDiagnostics()) : null;
  }

  loadDocumentWithPassword(data: Uint8Array, password: string, fileName?: string): void {
    this.loadDocumentAtomically(
      data,
      fileName,
      true,
      () => HwpDocument.openWithPassword(data, password),
    );
  }

  /** [Task #741 후속] 외부 file path 그림을 dev 서버에서 fetch + inject한다. */
  private async populateExternalImagesFromDevServer(): Promise<void> {
    if (!this.doc) return;
    // [#3348] /samples/ fetch는 vite dev 서버 전용(server.fs.allow). 프로덕션 빌드
    // (Pages·확장)에는 경로가 없어 실패 로그만 쌓이므로 dev 외에는 시도하지 않는다.
    // 프로덕션 사이드카 공급 UX는 #3313 잔여 범위.
    if (!import.meta.env.DEV) return;
    try {
      const basenamesJson = this.doc.getExternalImageBasenames();
      const basenames: string[] = JSON.parse(basenamesJson);
      if (basenames.length === 0) return;
      log.info(`[WasmBridge] 외부 image ${basenames.length}개 fetch 시도`);
      let totalInjected = 0;
      for (const name of basenames) {
        try {
          const url = `/samples/${name}`;
          const res = await fetch(url);
          if (!res.ok) {
            log.warn(`[WasmBridge] 외부 image fetch 실패: ${url} (status=${res.status})`);
            continue;
          }
          const buf = await res.arrayBuffer();
          // [Task #741 후속] OS 절대 경로는 X-File-Path header로 전달받아 dialog에
          // 표시한다 — 한컴 viewer 정합(resolved local path 기준).
          const filePathHeader = res.headers.get('X-File-Path');
          const displayPath = filePathHeader ? decodeURI(filePathHeader) : '';
          const injected = this.doc.injectExternalImage(name, new Uint8Array(buf), displayPath);
          totalInjected += injected;
          log.info(`[WasmBridge] 외부 image inject: ${name} → ${displayPath || url} (${buf.byteLength} bytes, ${injected}곳)`);
        } catch (e) {
          log.warn(`[WasmBridge] 외부 image 주입 실패: ${name}`, e);
        }
      }
      // [#3313] 주입은 첫 렌더 이후에 끝나므로, 주입이 있었으면 뷰 갱신 훅을 호출한다.
      // 훅 없이는 페이지 트리 캐시만 무효화되고 화면은 재요청 전까지 이전 프레임을 유지한다.
      if (totalInjected > 0) {
        this.onExternalImagesInjected?.(totalInjected);
      }
    } catch (e) {
      log.warn('[WasmBridge] populateExternalImagesFromDevServer 실패', e);
    }
  }

  /** 메인 뷰에 문서가 올라와 있는지(비교 보조 WasmBridge 등과 구분). */
  hasLoadedDocument(): boolean {
    return this.doc != null;
  }

  createNewDocument(): DocumentInfo {
    if (!this.doc) {
      // 아직 WASM 객체가 없으면 더미로 생성 (createEmpty → 즉시 교체)
      this.doc = HwpDocument.createEmpty();
    }
    const info: DocumentInfo = JSON.parse(this.doc.createBlankDocument());
    this.ensureParagraphStableIds();
    this._fileName = t('ui.document.defaultFileName');
    this._isNewDocument = true;
    this._currentFileHandle = null;
    this.setRecoveryCipher(null);
    this._pdfImport = null;
    this._requiresPasswordForSave = false;
    this._loadedHwp3 = false;
    this.doc.setFileName(this._fileName);
    try {
      this._documentDigest = `blake3:${bytesToHex(blake3(this.doc.exportHwp()))}`;
    } catch {
      this._documentDigest = null;
    }
    this._documentGeneration += 1;
    this.releaseCanvasFontResources();
    this.clearLayerResourceCache();
    log.info(`[WasmBridge] 새 문서 생성: ${info.pageCount}페이지`);
    this.onFileNameChanged?.(this._fileName);
    return info;
  }

  get fileName(): string {
    return this._isNewDocument ? t('ui.document.defaultFileName') : this._fileName;
  }

  get documentDigest(): string | null {
    return this._documentDigest;
  }

  get documentGeneration(): number {
    return this._documentGeneration;
  }

  /**
   * 플러그인 차용용 문서 핸들.
   *
   * **소유권을 넘기는 것이 아니다** — `free()` 는 이 클래스만 부른다. 빌린 쪽은 매 사용마다
   * `documentGeneration` 과 함께 유효성을 확인해야 한다. 문서가 교체·해제되면 세대가 올라가고
   * 이전에 빌린 핸들은 그 순간 무효다(해제된 핸들 호출은 방어적 코드를 거치면 예외가 아니라
   * 조용한 오답이 된다).
   *
   * 이 접근자 외의 경로로 문서를 넘기지 않는다. 문서를 바꾸는 일은 `PluginHost.transaction`
   * 경유여야 하고, 그래야 undo 계약이 선다.
   */
  borrowDocumentHandle(): HwpDocument | null {
    return this.doc;
  }

  set fileName(name: string) {
    this.doc?.setFileName(name);
    this._fileName = name;
    this._isNewDocument = false;
    this.onFileNameChanged?.(name);
  }

  get currentFileHandle(): FileSystemFileHandleLike | null {
    return this._currentFileHandle;
  }

  set currentFileHandle(handle: FileSystemFileHandleLike | null) {
    this._currentFileHandle = handle;
  }

  get requiresPasswordForSave(): boolean {
    return this._requiresPasswordForSave;
  }

  set requiresPasswordForSave(value: boolean) {
    const changed = this._requiresPasswordForSave !== value;
    this._requiresPasswordForSave = value;
    if (!value) this.setRecoveryCipher(null);
    if (changed) this.onRecoveryProtectionChanged?.();
  }

  get recoveryCipher(): RecoveryCipher | null { return this._recoveryCipher; }
  setRecoveryCipher(cipher: RecoveryCipher | null): void {
    if (this._recoveryCipher === cipher) return;
    this._recoveryCipher?.dispose();
    this._recoveryCipher = cipher;
    this.onRecoveryProtectionChanged?.();
  }


  get isNewDocument(): boolean {
    return this._isNewDocument;
  }

  /**
   * [#4180] 바이트 생산 직전 호출되는 훅 — 저장 시점 캐럿 스탬핑용 (main.ts 가 등록).
   * 편집별 스탬핑은 "마지막 본문 편집 위치"를 남겨 열기 캐럿이 엉뚱한 페이지로
   * 복원됐다. 저장/autosave/비교/히스토리 등 모든 export 경로가 이 브리지 메서드를
   * 지나므로 여기가 단일 지점이다.
   */
  onBeforeExport: (() => void) | null = null;

  exportHwp(): Uint8Array {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.onBeforeExport?.();
    return this.doc.exportHwp();
  }

  /**
   * 명시적 저장용 HWP artifact. 바이트와 content-loss 보고서는 같은 WASM 결과에 속한다.
   * byte-only `exportHwp()`는 autosave/embed/history/compare/hwpctl/digest 호환 표면이며
   * 보고서를 전달하지 않는다.
   */
  exportHwpWithReport(): DocumentExportArtifact {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.onBeforeExport?.();
    const exportFn = (this.doc as unknown as Partial<ReportedWasmDocument>).exportHwpWithReport;
    if (typeof exportFn !== 'function') {
      throw new Error('현재 WASM 빌드는 HWP 내용 손실 보고를 지원하지 않습니다');
    }
    return runReportedExport(
      () => exportFn.call(this.doc) as WasmDocumentExport,
    );
  }

  exportHwpWithPassword(password: string): Uint8Array {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.onBeforeExport?.();
    return this.doc.exportHwpWithPassword(password);
  }

  exportHwpWithPasswordAndReport(password: string): DocumentExportArtifact {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.onBeforeExport?.();
    const exportFn = (this.doc as unknown as Partial<ReportedWasmDocument>)
      .exportHwpWithPasswordAndReport;
    if (typeof exportFn !== 'function') {
      throw new Error('현재 WASM 빌드는 비밀번호 HWP 내용 손실 보고를 지원하지 않습니다');
    }
    return runReportedExport(
      () => exportFn.call(this.doc, password) as WasmDocumentExport,
    );
  }

  exportHwpx(): Uint8Array {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.onBeforeExport?.();
    return this.doc.exportHwpx();
  }

  /** 명시적 저장용 HWPX artifact. byte-only 보조 소비자와 의도적으로 분리한다. */
  exportHwpxWithReport(): DocumentExportArtifact {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.onBeforeExport?.();
    const exportFn = (this.doc as unknown as Partial<ReportedWasmDocument>).exportHwpxWithReport;
    if (typeof exportFn !== 'function') {
      throw new Error('현재 WASM 빌드는 HWPX 내용 손실 보고를 지원하지 않습니다');
    }
    return runReportedExport(
      () => exportFn.call(this.doc) as WasmDocumentExport,
    );
  }

  exportHwpxWithPassword(password: string): Uint8Array {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.exportHwpxWithPassword(password);
  }

  exportHwpxWithPasswordAndReport(password: string): DocumentExportArtifact {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.onBeforeExport?.();
    const exportFn = (this.doc as unknown as Partial<ReportedWasmDocument>)
      .exportHwpxWithPasswordAndReport;
    if (typeof exportFn !== 'function') {
      throw new Error('현재 WASM 빌드는 비밀번호 HWPX 내용 손실 보고를 지원하지 않습니다');
    }
    return runReportedExport(
      () => exportFn.call(this.doc, password) as WasmDocumentExport,
    );
  }

  /** HML로 저장 (보존 불가 요소가 있으면 던진다). 현재 WASM 빌드가 지원하지 않으면 던진다. */
  exportHml(): Uint8Array {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const exportFn = (this.doc as any).exportHml?.bind(this.doc);
    if (!exportFn) throw new Error('현재 WASM 빌드는 HML 저장을 지원하지 않습니다');
    return exportFn();
  }

  hasHmlExportCapability(): boolean {
    return typeof (this.doc as any)?.exportHml === 'function';
  }

  getHmlSaveState(): HmlSaveState {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const raw = (this.doc as any).getHmlSaveState?.();
    if (typeof raw !== 'string') throw new Error('HML 저장 정보를 확인할 수 없습니다');
    const saveState = parseHmlSaveState(JSON.parse(raw));
    if (!saveState) throw new Error('HML 저장 정보를 확인할 수 없습니다');
    return saveState;
  }

  /** HWP 직렬화 + 자기 재로드 검증 메타데이터를 JSON 문자열로 반환 (#178). */
  exportHwpVerify(): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.exportHwpVerify();
  }

  getLoadedDocumentFormat(): string | null {
    if (!this.doc) return null;
    const format = this.getSourceFormat();
    if (format !== 'hwp') return format;
    return this._loadedHwp3 ? 'hwp3' : 'hwp5';
  }

  getSourceFormat(): string {
    return this._pdfImport ? 'pdf' : this.doc?.getSourceFormat?.() ?? 'hwp';
  }

  getHmlOpenMetadata(): HmlOpenMetadata | null {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const raw = (this.doc as any).getHmlOpenMetadata?.();
    if (!raw) return null;
    try {
      const parsed = JSON.parse(raw) as unknown;
      const saveState = normalizeHmlSaveState(parsed);
      if (!saveState) return null;
      return {
        ...(parsed as HmlOpenMetadata),
        hmlSavable: saveState.hmlSavable,
        saveBlockers: saveState.saveBlockers,
        warnings: Array.isArray((parsed as HmlOpenMetadata).warnings)
          ? (parsed as HmlOpenMetadata).warnings
          : [],
      };
    } catch {
      return null;
    }
  }

  /** HWPX 비표준 감지 경고 조회 (#177). */
  getValidationWarnings(): ValidationReport {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const raw = (this.doc as any).getValidationWarnings?.();
    if (!raw) return { count: 0, summary: {}, warnings: [] };
    try {
      return JSON.parse(raw);
    } catch {
      return { count: 0, summary: {}, warnings: [] };
    }
  }

  /** 사용자 명시 요청에 의한 lineseg reflow (#177). 반환: reflow된 문단 수. */
  reflowLinesegs(): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).reflowLinesegs?.() ?? 0;
  }

  get pageCount(): number {
    return this.doc?.pageCount() ?? 0;
  }

  getFontDecisionTrace(page: number, maxCharacters: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const query = (this.doc as unknown as Partial<FontDecisionTraceWasmDocument>)
      .getFontDecisionTrace;
    if (typeof query !== 'function') {
      throw new Error('현재 WASM 빌드는 font decision trace를 지원하지 않습니다');
    }
    return query.call(this.doc, page, JSON.stringify({ maxCharacters }));
  }

  beginDeferredPagination(fragmentBudget = 1): DeferredPaginationResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { beginDeferredPagination?: (budget: number) => string };
    if (typeof d.beginDeferredPagination !== 'function') {
      return {
        ok: true,
        status: 'fallback',
        revision: 0,
        fragmentsProcessed: 0,
        pageCount: this.pageCount,
      };
    }
    return JSON.parse(d.beginDeferredPagination(Math.max(1, Math.trunc(fragmentBudget))));
  }

  stepDeferredPagination(fragmentBudget = 1): DeferredPaginationResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { stepDeferredPagination?: (budget: number) => string };
    if (typeof d.stepDeferredPagination !== 'function') {
      return {
        ok: true,
        status: 'fallback',
        revision: 0,
        fragmentsProcessed: 0,
        pageCount: this.pageCount,
      };
    }
    return JSON.parse(d.stepDeferredPagination(Math.max(1, Math.trunc(fragmentBudget))));
  }

  cancelDeferredPagination(): boolean {
    if (!this.doc) return false;
    const d = this.doc as unknown as { cancelDeferredPagination?: () => boolean };
    return typeof d.cancelDeferredPagination === 'function'
      ? d.cancelDeferredPagination()
      : false;
  }

  flushDeferredPagination(): DeferredPaginationResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { flushDeferredPagination?: () => string };
    if (typeof d.flushDeferredPagination !== 'function') {
      return {
        ok: true,
        status: 'fallback',
        revision: 0,
        fragmentsProcessed: 0,
        pageCount: this.pageCount,
      };
    }
    return JSON.parse(d.flushDeferredPagination());
  }

  /**
   * 여러 뮤테이션을 한 번의 재페이지네이션으로 묶는다 (#4118).
   *
   * begin_batch~end_batch 사이의 뮤테이터는 파생 재계산을 end_batch 의 paginate()
   * 1회로 미루므로, 셀 블록 전체 적용처럼 셀 수만큼 뮤테이터를 호출하는 경로의
   * O(n²) 재조판을 O(n) 으로 만든다. fn 도중 예외가 나도 batch 가 새지 않게
   * finally 에서 닫는다. pkg 가 낡아 beginBatch 가 없으면 묶음 없이 실행한다 —
   * 결과는 동일하고 느릴 뿐이다.
   */
  runInBatch<T>(fn: () => T): T {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { beginBatch?: () => string; endBatch?: () => string };
    const batchable = typeof d.beginBatch === 'function' && typeof d.endBatch === 'function';
    if (!batchable) {
      return fn();
    }
    this.doc.beginBatch();
    try {
      return fn();
    } finally {
      this.doc.endBatch();
    }
  }

  getSectionCount(): number {
    return this.doc?.getSectionCount() ?? 0;
  }

  getPageInfo(pageNum: number): PageInfo {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getPageInfo(pageNum));
  }

  getAllPageInfo(): PageInfo[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as typeof this.doc & { getAllPageInfo?(): string };
    if (doc.getAllPageInfo) return JSON.parse(doc.getAllPageInfo());
    return Array.from({ length: this.pageCount }, (_, i) => this.getPageInfo(i));
  }

  refreshLayout(): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    try {
      (this.doc as any).refreshLayout?.();
    } catch (e) {
      log.warn('[WasmBridge] refreshLayout failed:', e);
    }
  }

  /** 승인된 공급원의 실제 프로그램을 측정·paint의 공통 문서 환경으로 선택한다. */
  async prepareDeclaredFontEnvironment(backend = 'canvas2d'): Promise<boolean> {
    const doc = this.doc;
    // Browser-local programs are shared by Canvas2D and CanvasKit. The optional
    // host layout provider remains scoped to Canvas2D, including its teardown.
    if (!doc) return false;
    const useHost = backend === 'canvas2d' && hostFontLayoutEnabled();
    const useLocal = !hasHostFontProvider() && (backend === 'canvas2d' || backend === 'canvaskit');
    const restoreHost = this.hasHostFontLayoutEnvironment && !useHost;
    if (!restoreHost && !useHost && !useLocal) return false;
    const api = doc as unknown as Partial<DocumentFontEnvironmentApi>;
    if (typeof api.getDocumentFontSelectionPlan !== 'function'
      || typeof api.buildFontEnvironmentFromAvailablePrograms !== 'function'
      || typeof api.setFontEnvironment !== 'function') return false;
    const generation = this._documentGeneration;
    const request = ++this.automaticFontRequest;
    const hostGeneration = getHostFontState().generation;
    const current = () => this.doc === doc && this._documentGeneration === generation
      && this.automaticFontRequest === request && getHostFontState().generation === hostGeneration;
    const plan = JSON.parse(api.getDocumentFontSelectionPlan()) as DocumentFontSelectionPlan;
    // 사용자 명시 환경을 자동 선택으로 덮어쓰지 않는다.
    const owned = this.automaticFontEnvironment?.generation === generation
      ? this.automaticFontEnvironment.id : null;
    if (plan.environmentId !== null && plan.environmentId !== owned) return false;
    const preparePrograms = useHost ? prepareDeclaredHostFontPrograms
      : (nextPlan: DocumentFontSelectionPlan, guard: () => boolean) =>
        prepareDeclaredFontPrograms(nextPlan, guard, inspectFontSymbols);
    const programs = useHost || useLocal
      ? await preparePrograms(plan, current) : { programs: [], publicFallbackBlockedSources: [] };
    if (!current()) return false;
    const preferences = documentFontPreferences(this._documentDigest);
    const preferredPrograms = (useHost || useLocal) && Object.keys(preferences).length
      ? await preparePrograms({ environmentId: null,
        requests: [...new Set(Object.values(preferences))].map(target => ({ source: target, primary: [target], substitute: [] })),
      }, current) : { programs: [] };
    if (!current()) return false;
    try {
      const latest = JSON.parse(api.getDocumentFontSelectionPlan()) as DocumentFontSelectionPlan;
      if (latest.environmentId !== plan.environmentId) return false;
      // 같은 이름의 글꼴 파일이 바뀌어도 문서가 실제 조회하는 프로그램은 갱신한다.
      const fingerprint = JSON.stringify([...programs.programs, ...preferredPrograms.programs].map(program => [program.query, program.programId])
        .sort((left, right) => left[0].localeCompare(right[0])));
      const programsChanged = this.automaticFontPrograms?.generation === generation
        && this.automaticFontPrograms.fingerprint !== fingerprint;
      const automatic = api.buildFontEnvironmentFromAvailablePrograms(JSON.stringify(programs));
      const preferenceId = 'user-font-selection-' + bytesToHex(blake3(new TextEncoder().encode(
        JSON.stringify({ preferences, fingerprint }))));
      const environment = applyDocumentFontPreferences(automatic, preferences, preferredPrograms.programs,
        preferenceId, plan.supportsSourceMetricOverrides === true);
      const parsed = environment === 'null' ? null : JSON.parse(environment) as { id: string };
      const changed = parsed ? api.setFontEnvironment(environment)
        : owned !== null ? api.setFontEnvironment(undefined) : false;
      this.automaticFontEnvironment = parsed ? { generation, id: parsed.id } : null;
      this.automaticFontPrograms = { generation, fingerprint };
      if (!changed && programsChanged) this.refreshLayout();
      if (changed || programsChanged || restoreHost) this.invalidateCanvasMetricFonts();
      this.hostLayoutDocumentGeneration = useHost ? generation : null;
      if (useHost) {
        for (const program of [...programs.programs, ...preferredPrograms.programs]) {
          this.hostLayoutFamilies.add(program.family);
          for (const record of resolveRendererLocalFontCandidates(program.query, { weight: 400, slant: 'normal' })) {
            for (const family of [record.family, ...record.aliases]) this.hostLayoutFamilies.add(family);
          }
        }
      }
      return changed || programsChanged;
    } catch (error) {
      // 유효하지 않은 공급 snapshot으로 문서 로드를 중단하거나 기존 환경을 바꾸지 않는다.
      log.warn('[WasmBridge] 선언 글꼴 환경을 적용하지 못했습니다', error);
      return false;
    }
  }

  getDocumentInfo(): DocumentInfo {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getDocumentInfo());
  }

  /** 열거에서 빠진 문서 원본 글꼴도 재감지의 확인 후보에 포함한다. */
  getDocumentFontCandidates(): string[] {
    if (!this.doc) return [];
    const api = this.doc as unknown as Partial<DocumentFontEnvironmentApi>;
    const names = [...(this.getDocumentInfo().fontsUsed ?? [])];
    if (typeof api.getDocumentFontSelectionPlan === 'function') {
      const plan = JSON.parse(api.getDocumentFontSelectionPlan()) as DocumentFontSelectionPlan;
      names.push(...plan.requests.flatMap(request => [request.source, ...request.primary, ...request.substitute]));
    }
    return [...new Set(names)];
  }

  getPageDef(sectionIdx: number): PageDef {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getPageDef(sectionIdx));
  }

  setPageDef(sectionIdx: number, pageDef: PageDef): { ok: boolean; pageCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setPageDef(sectionIdx, JSON.stringify(pageDef)));
  }

  /** 쪽 여백 하나만 바꾼다 (HWPUNIT). 눈금자 핀 드래그 등 단일 필드 커밋용 —
   * 호출부가 PageDef 전체 셰이프를 알 필요 없이 read-modify-write를 여기서 닫는다. */
  setPageMargin(pageIdx: number, kind: 'top' | 'bottom' | 'left' | 'right', hwpunit: number): { ok: boolean; pageCount: number } {
    const sectionIdx = this.getPageInfo(pageIdx).sectionIndex;
    const def = this.getPageDef(sectionIdx);
    if (kind === 'top') def.marginTop = hwpunit;
    else if (kind === 'bottom') def.marginBottom = hwpunit;
    else if (kind === 'left') def.marginLeft = hwpunit;
    else def.marginRight = hwpunit;
    return this.setPageDef(sectionIdx, def);
  }

  getSectionDef(sectionIdx: number): SectionDef {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getSectionDef(sectionIdx));
  }

  setSectionDef(sectionIdx: number, sectionDef: SectionDef): { ok: boolean; pageCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setSectionDef(sectionIdx, JSON.stringify(sectionDef)));
  }

  setSectionDefAll(sectionDef: SectionDef): { ok: boolean; pageCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setSectionDefAll(JSON.stringify(sectionDef)));
  }

  getPageBorderFill(sectionIdx: number): PageBorderFillSettings {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getPageBorderFill(sectionIdx));
  }

  setPageBorderFill(sectionIdx: number, settings: PageBorderFillSettings): { ok: boolean; pageCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).setPageBorderFill(sectionIdx, JSON.stringify(settings)));
  }

  private withHostPageFonts<T>(pageNum: number, operation: () => T, previewTree?: PageLayerTree): T {
    const paint = () => withCanvasFontResolution(this.hostCanvasFonts, operation);
    if (!this.doc || !hostFontLayoutEnabled() || !getHostFontState().count) return paint();
    return this.hostCanvasFonts.withPageOutlines(
      collectHostFontRequests(previewTree ?? this.getPageLayerTreeObject(pageNum, 'screen', { forScreenReplay: true })), this.doc, paint);
  }

  private withCanvasPaintFonts<T>(pageNum: number, profile: LayerRenderProfile, paint: () => T): T {
    if (profile !== 'print') return this.withHostPageFonts(pageNum, paint);
    // 화면 조판이나 쪽별 윤곽은 빌리지 않는다. 메트릭 전환 안에서 실제 paint에만
    // 글꼴을 연결하고 예외가 발생해도 바깥 세션과 화면 메트릭을 함께 복원한다.
    return this.withPortableMetrics(() => withCanvasFontResolution({
      resolve: font => this.hostCanvasFonts.resolve(font, 'print'),
    }, paint));
  }

  renderPageToCanvas(pageNum: number, canvas: HTMLCanvasElement, scale = 1.0): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.withHostPageFonts(pageNum, () => this.doc!.renderPageToCanvas(pageNum, canvas, scale));
  }

  /**
   * 다층 레이어 필터를 적용한 Canvas 렌더링 (Task #516, Stage 5.2).
   *
   * @param layerKind 'all' = 모든 PaintOp, 'background' = page background layer,
   *                  'flow' = 본문 layer (BehindText/InFrontOfText 제외),
   *                  'flow-dynamic' = 본문 layer 중 Image/RawSvg 제외,
   *                  'flow-static' = page background + 본문 Image/RawSvg layer,
   *                  'behind' = BehindText overlay, 'front' = InFrontOfText overlay
   */
  renderPageToCanvasFiltered(
    pageNum: number,
    canvas: HTMLCanvasElement,
    scale: number,
    layerKind: 'all' | 'background' | 'flow' | 'flow-dynamic' | 'flow-static' | 'behind' | 'front',
    profile: LayerRenderProfile = 'screen',
  ): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      renderPageToCanvasFiltered?: (p: number, c: HTMLCanvasElement, s: number, k: string) => void;
      renderPageToCanvasFilteredWithProfile?: (
        p: number,
        c: HTMLCanvasElement,
        s: number,
        k: string,
        profile: string,
      ) => void;
    };
    if (typeof d.renderPageToCanvasFilteredWithProfile === 'function') {
      this.withCanvasPaintFonts(pageNum, profile, () =>
        d.renderPageToCanvasFilteredWithProfile!(pageNum, canvas, scale, layerKind, profile));
      return;
    }
    if (profile !== 'screen') {
      throw new Error('[WasmBridge] 현재 WASM은 profile별 Canvas2D 렌더링을 지원하지 않습니다');
    }
    if (typeof d.renderPageToCanvasFiltered === 'function') {
      this.withHostPageFonts(pageNum, () => d.renderPageToCanvasFiltered!(pageNum, canvas, scale, layerKind));
      return;
    }
    // 구버전 WASM(public/rhwp.js 등): 레이어 필터 API 없음 → 전체 캔버스 렌더로 폴백
    this.withHostPageFonts(pageNum, () => this.doc!.renderPageToCanvas(pageNum, canvas, scale));
  }

  /** 기존 Canvas를 유지한 채 page-space 일부만 filtered replay한다 (#3137 Stage 4). */
  renderPagePatchToCanvasFiltered(
    pageNum: number,
    canvas: HTMLCanvasElement,
    scale: number,
    layerKind: 'flow' | 'flow-dynamic',
    patch: DeferredFocusedPagePatch,
    profile: LayerRenderProfile = 'screen',
  ): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      renderPagePatchToCanvasFilteredWithProfile?: (
        p: number,
        c: HTMLCanvasElement,
        s: number,
        k: string,
        profile: string,
        x: number,
        y: number,
        width: number,
        height: number,
      ) => void;
    };
    if (typeof d.renderPagePatchToCanvasFilteredWithProfile !== 'function') {
      throw new Error('[WasmBridge] 현재 WASM은 focused page patch 렌더링을 지원하지 않습니다');
    }
    this.withCanvasPaintFonts(pageNum, profile, () => d.renderPagePatchToCanvasFilteredWithProfile!(
      pageNum,
      canvas,
      scale,
      layerKind,
      profile,
      patch.x,
      patch.y,
      patch.width,
      patch.height,
    ));
  }

  /**
   * PageLayerTree JSON 가져오기 (Task #516, Stage 5.2).
   * BehindText/InFrontOfText 그림의 메타정보 (bin_id, bbox, transform, effect, brightness, contrast,
   * watermark, wrap) 를 추출하여 overlay 생성에 사용.
   */
  getPageLayerTree(pageNum: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const metrics = this.canvasMetricDocument();
    if (metrics?.canvasMetricsActive()) return metrics.getCanvasPageLayerTree(pageNum, 'screen', false);
    const d = this.doc as unknown as { getPageLayerTree?: (p: number) => string };
    if (typeof d.getPageLayerTree === 'function') {
      return d.getPageLayerTree(pageNum);
    }
    return '{"pageWidth":0,"pageHeight":0,"profile":"screen","buildOptions":{"showTransparentBorders":false,"clipEnabled":true},"debugOptions":{"debugOverlay":false},"outputOptions":{"showParagraphMarks":false,"showControlCodes":false,"showTransparentBorders":false,"clipEnabled":true,"debugOverlay":false},"root":{"kind":"leaf","bounds":{"x":0,"y":0,"width":0,"height":0},"ops":[]}}';
  }

  getScreenPageChanges(since: string): ScreenPageChanges | null {
    return readScreenPageChanges(this.doc, since);
  }

  /**
   * 페이지가 그리는 그림들의 신원 키만 받는다 (Task #3315).
   *
   * "그림이 그대로면 앞서 만든 디코드 결과를 재사용"을 판정하는 서명이다. 같은 판정을
   * PageLayerTree JSON 으로 하면 그림 1장에 수 MB 를 다시 받아 훑어야 한다.
   * 구형 WASM(키 조회 미지원)에서는 `null` — 호출부는 종전대로 매번 다시 계산한다.
   */
  getPageSourceImageKeys(pageNum: number): string | null {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { getPageSourceImageKeys?: (p: number) => string };
    if (typeof d.getPageSourceImageKeys !== 'function') return null;
    try {
      return d.getPageSourceImageKeys(pageNum);
    } catch {
      return null;
    }
  }

  /**
   * 본문(flow) 그림의 배치 정보만 받는다 (Task #3315).
   *
   * 전체 레이어 트리를 받아 flow 그림을 걸러내면 그림 1장에 수 MB 를 편집마다 옮긴다.
   * 이 질의는 바이트를 빼고 bbox·잘림·효과·신원 키만 주므로 수백 바이트다. 바이트는
   * `getSourceImageBytes(key)` 로 그림이 바뀔 때만 따로 받는다.
   *
   * 구형 WASM(미지원)에서는 `null` — 호출부는 종전의 전체 트리 경로로 되돌아간다.
   */
  getPageFlowImageOps(pageNum: number): string | null {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { getPageFlowImageOps?: (p: number) => string };
    try {
      const metrics = this.canvasMetricDocument();
      if (metrics?.canvasMetricsActive()) return metrics.getCanvasPageFlowImageOps?.(pageNum) ?? null;
      return d.getPageFlowImageOps?.(pageNum) ?? null;
    } catch {
      return null;
    }
  }

  /**
   * 그림 신원 키로 바이트를 받는다 (Task #3315).
   *
   * 키를 풀 수 없으면 `null` — 세대가 바뀐 낡은 키이거나 없는 그림이다. 호출부는 종전
   * 경로로 되돌아가야 한다.
   */
  getSourceImageBytes(key: string): Uint8Array | null {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { getSourceImageBytes?: (k: string) => Uint8Array };
    if (typeof d.getSourceImageBytes !== 'function') return null;
    try {
      return d.getSourceImageBytes(key);
    } catch {
      return null;
    }
  }

  /** Portable font key로 현재 document generation의 exact source bytes를 받는다. */
  getSourceFontBytes(key: string): Uint8Array | null {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { getSourceFontBytes?: (k: string) => Uint8Array };
    if (typeof d.getSourceFontBytes !== 'function') return null;
    try {
      return d.getSourceFontBytes(key);
    } catch {
      return null;
    }
  }

  getPageLayerTreeObject(
    pageNum: number,
    profile: LayerRenderProfile = 'screen',
    options: LayerTreeExportOptions = {},
  ): PageLayerTree {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const document = this.doc;
    const compatJson = (options.transport ?? 'json') === 'json'
      && (options.textProfile ?? 'v1Compat') === 'v1Compat';
    const metrics = compatJson ? this.canvasMetricDocument() : null;
    const canvas = metrics?.canvasMetricsActive() ?? false;
    const load = () => {
      // Typed/strict exports retain the portable-metrics guard.
      const parsed = canvas && metrics
        ? readCanvasLayerTree(metrics, pageNum, profile, options)
        : readLayerTreeTransport(document, pageNum, profile, options, this.layerResourceStore);
      return this.validateLayerTree(parsed, pageNum, profile);
    };
    if (options.forScreenReplay === true && profile === 'screen' && compatJson) {
      return this.screenLayerCache.read(document, pageNum, canvas, load);
    }
    return load();
  }

  private validateLayerTree(parsed: unknown, pageNum: number, profile: LayerRenderProfile): PageLayerTree {
    if (!parsed || typeof parsed !== 'object') {
      throw new Error(`[WasmBridge] PageLayerTree JSON shape 오류 (page=${pageNum}): object가 아닙니다`);
    }
    const tree = parsed as Partial<PageLayerTree> & { layers?: unknown };
    if (!tree.root || typeof tree.root !== 'object' || !('kind' in tree.root)) {
      if (Array.isArray(tree.layers)) {
        const pageInfo = this.getPageInfo(pageNum);
        return {
          pageWidth: pageInfo.width,
          pageHeight: pageInfo.height,
          profile,
          buildOptions: {
            showTransparentBorders: false,
            clipEnabled: true,
          },
          debugOptions: {
            debugOverlay: false,
          },
          outputOptions: {
            showParagraphMarks: false,
            showControlCodes: false,
            showTransparentBorders: false,
            clipEnabled: true,
            debugOverlay: false,
          },
          root: {
            kind: 'leaf',
            bounds: { x: 0, y: 0, width: pageInfo.width, height: pageInfo.height },
            ops: [],
          },
        };
      }
      throw new Error(`[WasmBridge] PageLayerTree JSON shape 오류 (page=${pageNum}): root.kind가 없습니다`);
    }
    const rootKind = (tree.root as { kind?: unknown }).kind;
    if (rootKind !== 'group' && rootKind !== 'clipRect' && rootKind !== 'clipPath' && rootKind !== 'leaf') {
      throw new Error(`[WasmBridge] PageLayerTree JSON shape 오류 (page=${pageNum}): 알 수 없는 root.kind=${String(rootKind)}`);
    }
    if (tree.profile !== profile) {
      throw new Error(
        `[WasmBridge] PageLayerTree profile 불일치 (page=${pageNum}): requested=${profile}, actual=${String(tree.profile)}`,
      );
    }
    const outputOptions = tree.outputOptions ?? {};
    const buildOptions = tree.buildOptions ?? {};
    buildOptions.showTransparentBorders ??= outputOptions.showTransparentBorders ?? false;
    buildOptions.clipEnabled ??= outputOptions.clipEnabled ?? true;
    const debugOptions = tree.debugOptions ?? {};
    debugOptions.debugOverlay ??= outputOptions.debugOverlay ?? false;
    outputOptions.showParagraphMarks ??= false;
    outputOptions.showControlCodes ??= false;
    outputOptions.showTransparentBorders ??= buildOptions.showTransparentBorders;
    outputOptions.clipEnabled ??= buildOptions.clipEnabled;
    outputOptions.debugOverlay ??= debugOptions.debugOverlay;
    tree.outputOptions = outputOptions;
    tree.buildOptions = buildOptions;
    tree.debugOptions = debugOptions;
    return tree as PageLayerTree;
  }

  clearLayerResourceCache(): void {
    this.screenLayerCache.clear();
    this.screenQueryCache.clear();
    this.layerResourceStore.clear();
  }

  getCanvasKitReplayPlan(
    pageNum: number,
    mode: 'default' | 'compat' = 'default',
    profile: LayerRenderProfile = 'screen',
  ): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      getCanvasKitReplayPlan?: (p: number, mode: string) => string;
      getCanvasKitReplayPlanWithProfile?: (p: number, mode: string, profile: string) => string;
    };
    if (typeof d.getCanvasKitReplayPlanWithProfile === 'function') {
      return d.getCanvasKitReplayPlanWithProfile(pageNum, mode, profile);
    }
    if (profile !== 'screen') {
      throw new Error('[WasmBridge] 현재 WASM은 profile별 CanvasKit replay plan을 지원하지 않습니다');
    }
    if (typeof d.getCanvasKitReplayPlan === 'function') {
      return d.getCanvasKitReplayPlan(pageNum, mode);
    }
    return JSON.stringify({
      mode,
      hiddenCanvas2dOverlayAllowed: false,
      directReplayRequired: true,
      summary: {
        totalItems: 0,
        directItems: 0,
        directRequiredItems: 0,
        compatOverlayItems: 0,
        textFallbackItems: 0,
        unsupportedItems: 0,
        hiddenOverlayViolations: 0,
      },
      items: [],
      textVariants: [],
      requiredFontFamilies: [],
      requiredFontFamiliesComplete: true,
    });
  }

  getCanvasKitDocumentPreflight(
    mode: 'default' | 'compat' = 'default',
    profile: LayerRenderProfile = 'screen',
  ): CanvasKitDocumentPreflight {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      getCanvasKitDocumentPreflight?: (mode: string, profile: string) => string;
    };
    if (typeof d.getCanvasKitDocumentPreflight !== 'function') {
      throw new Error('[WasmBridge] 현재 WASM은 CanvasKit document preflight를 지원하지 않습니다');
    }
    return parseCanvasKitDocumentPreflight(
      this.withPortableMetrics(() => d.getCanvasKitDocumentPreflight!(mode, profile)),
      '[WasmBridge] CanvasKit document preflight',
    );
  }

  getPageOverlayImages(pageNum: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const metrics = this.canvasMetricDocument();
    if (metrics?.canvasMetricsActive()) return metrics.getCanvasPageOverlayImages?.(pageNum) ?? '';
    const d = this.doc as unknown as { getPageOverlayImages?: (p: number) => string };
    if (typeof d.getPageOverlayImages === 'function') {
      return d.getPageOverlayImages(pageNum);
    }
    return '';
  }

  renderPageSvg(pageNum: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.withPortableMetrics(() => this.doc!.renderPageSvg(pageNum));
  }

  renderPageSvgWithProfile(pageNum: number, profile: LayerRenderProfile): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      renderPageSvgWithProfile?: (pageNum: number, profile: string) => string;
    };
    if (typeof d.renderPageSvgWithProfile !== 'function') {
      throw new Error('[WasmBridge] 현재 WASM은 profile별 SVG 렌더링을 지원하지 않습니다');
    }
    return this.withPortableMetrics(() => d.renderPageSvgWithProfile!(pageNum, profile));
  }

  withPrintJobContext<T>(operation: () => T): T {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      setPrintJobContext?: (json?: string) => void;
    };
    if (!doc.setPrintJobContext) return operation();
    const time = new Date();
    const offset = -time.getTimezoneOffset();
    const digits = (value: number) => String(value).padStart(2, '0');
    const local = new Date(time.getTime() + offset * 60_000).toISOString().slice(0, -1);
    const zone = (offset < 0 ? '-' : '+') + digits(Math.floor(Math.abs(offset) / 60))
      + ':' + digits(Math.abs(offset) % 60);
    // 로드 경로와 편집기의 문서명은 유지하고 인쇄 바닥글에는 파일명만 넘긴다.
    const leaf = this.fileName.split(/[/\\]/).pop()?.replace(/\p{Cc}/gu, '') ?? '';
    const fileName = leaf.trim() ? Array.from(leaf).slice(0, 255).join('') : `${t('ui.document.defaultBaseName')}.hwp`;
    doc.setPrintJobContext(JSON.stringify({ fileName, printedAt: local + zone }));
    try {
      return operation();
    } finally {
      doc.setPrintJobContext();
    }
  }

  getCursorRect(sec: number, para: number, charOffset: number): CursorRect {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCursorRect(sec, para, charOffset));
  }

  getCursorRectOnLine(
    sec: number,
    para: number,
    lineIndex: number,
    atEnd: boolean,
    parentPara: number,
    controlIdx: number,
    cellIdx: number,
    cellParaIdx: number,
  ): CursorRect {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const getRectOnLine = (this.doc as any).getCursorRectOnLine;
    if (typeof getRectOnLine !== 'function') {
      throw new Error('getCursorRectOnLine API를 사용할 수 없습니다');
    }
    return JSON.parse(getRectOnLine.call(
      this.doc,
      sec,
      para,
      lineIndex,
      atEnd,
      parentPara,
      controlIdx,
      cellIdx,
      cellParaIdx,
    ));
  }

  /** `getCursorRectOnLine` 의 셀 경로판(표 안의 표 칸) — 줄 시작/끝 캐럿. */
  getCursorRectOnLineByPath(
    sec: number,
    parentPara: number,
    pathJson: string,
    lineIndex: number,
    atEnd: boolean,
  ): CursorRect {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getCursorRectOnLineByPath(sec, parentPara, pathJson, lineIndex, atEnd));
  }

  hitTest(pageNum: number, x: number, y: number): HitTestResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.screenQueryCache.hitTest(this.doc, pageNum, x, y);
  }

  hitTestBodyFootnoteMarker(pageNum: number, x: number, y: number): BodyFootnoteMarkerHit {
    if (!this.doc) return { hit: false };
    const hitTest = (this.doc as any).hitTestBodyFootnoteMarker;
    if (typeof hitTest !== 'function') return { hit: false };
    return JSON.parse(hitTest.call(this.doc, pageNum, x, y));
  }

  insertText(sec: number, para: number, charOffset: number, text: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.insertText(sec, para, charOffset, text);
  }

  insertTextLogical(sec: number, para: number, logicalOffset: number, text: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.insertTextLogical(sec, para, logicalOffset, text);
  }

  replaceBodyTextLocal(
    sec: number,
    para: number,
    charOffset: number,
    deleteCount: number,
    text: string,
  ): LocalBodyTextReplaceResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      replaceBodyTextLocal?: (
        sec: number,
        para: number,
        charOffset: number,
        deleteCount: number,
        text: string,
      ) => string;
    };
    if (typeof doc.replaceBodyTextLocal === 'function') {
      return parseLocalBodyTextReplaceResult(
        doc.replaceBodyTextLocal(sec, para, charOffset, deleteCount, text),
      );
    }
    if (deleteCount > 0) {
      this.doc.deleteText(sec, para, charOffset, deleteCount);
    }
    if (text.length > 0) {
      this.doc.insertText(sec, para, charOffset, text);
    }
    return {
      ok: true,
      charOffset: charOffset + [...text].length,
      documentPaginationPending: false,
      flowChanged: true,
    };
  }

  deleteText(sec: number, para: number, charOffset: number, count: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.deleteText(sec, para, charOffset, count);
  }

  splitParagraph(sec: number, para: number, charOffset: number, removedParaMeta?: RemovedParaMeta): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.splitParagraph(sec, para, charOffset, serializeParaMeta(removedParaMeta));
  }

  insertPageBreak(sec: number, para: number, charOffset: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).insertPageBreak(sec, para, charOffset);
  }

  insertColumnBreak(sec: number, para: number, charOffset: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).insertColumnBreak(sec, para, charOffset);
  }

  /** 표 셀(중첩 포함) 문단 단 나누기(#9747). 반환 `{ok, cellParaIndex, charOffset}`. */
  insertColumnBreakByPath(sec: number, parentPara: number, pathJson: string, charOffset: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).insertColumnBreakByPath(sec, parentPara, pathJson, charOffset);
  }

  getColumnDef(sec: number): { columnCount: number; columnType: number; sameWidth: boolean; spacing: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getColumnDef(sec));
  }

  insertNewNumber(sec: number, para: number, charOffset: number, startNum: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).insertNewNumber(sec, para, charOffset, startNum);
  }

  /** 표 셀(중첩 포함) 문단 새 번호(쪽 번호)(#9747). `charOffset` 은 캐럿 자리(인라인 개체도 한 칸). 반환 `{ok, controlIdx}`. */
  insertNewNumberByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, startNum: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).insertNewNumberByPath(sec, parentPara, pathJson, charOffset, startNum);
  }

  setColumnDef(sec: number, columnCount: number, columnType: number, sameWidth: number, spacingHu: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).setColumnDef(sec, columnCount, columnType, sameWidth, spacingHu);
  }

  mergeParagraph(sec: number, para: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.mergeParagraph(sec, para);
  }

  splitParagraphInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, removedParaMeta?: RemovedParaMeta): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.splitParagraphInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, serializeParaMeta(removedParaMeta));
  }

  mergeParagraphInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.mergeParagraphInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx);
  }

  /**
   * 한 쪽에 배치된 본문·표 셀 글 (접근성용). 이 조회를 모르는 WASM이면 null이다.
   * 문서를 바꾸지 않으며, 주소는 유니코드 스칼라다.
   */
  getPageText(page: number): PageText | null {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc;
    if (typeof doc.getPageTextRanges !== 'function') return null;
    return readWholePageText(offset => JSON.parse(doc.getPageTextRanges(page, offset)));
  }

  /**
   * 편집 오프셋과 같은 축의 문단 글. 인라인 개체 자리에는 U+FFFC가 온다.
   * `pathJson`이 비면 본문 문단이다. 이 조회를 모르는 WASM이면 null이다.
   */
  getCaretParagraphText(sec: number, para: number, pathJson = ''): string | null {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (typeof this.doc.getCaretParagraphText !== 'function') return null;
    return this.doc.getCaretParagraphText(sec, para, pathJson);
  }

  getTextRange(sec: number, para: number, charOffset: number, count: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getTextRange(sec, para, charOffset, count);
  }

  getParagraphLength(sec: number, para: number, atCaret = false): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret && typeof this.doc.getLogicalLength === 'function') return this.doc.getLogicalLength(sec, para);
    return this.doc.getParagraphLength(sec, para);
  }

  getParagraphCount(sec: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getParagraphCount(sec);
  }

  getParagraphStableId(sec: number, para: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { getParagraphStableId?: (a: number, b: number) => string };
    if (typeof d.getParagraphStableId !== 'function') return '';
    return d.getParagraphStableId(sec, para) ?? '';
  }

  private ensureParagraphStableIdsFor(document: HwpDocument): void {
    const d = document as unknown as { ensureParagraphStableIds?: () => void };
    if (typeof d.ensureParagraphStableIds === 'function') {
      try {
        d.ensureParagraphStableIds();
      } catch (e) {
        log.warn('[WasmBridge] ensureParagraphStableIds skipped:', e);
      }
    }
  }

  /** 비교·스냅샷 생성 요청 시 현재 문서의 stable_id를 다시 보정한다. */
  ensureParagraphStableIds(): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.ensureParagraphStableIdsFor(this.doc);
  }

  /** 디버그: `JSON.parse(bridge.debugDumpStableIds(0,0,12))` 등 분할 직후 등 stable_id 확인 */
  debugDumpStableIds(sec: number, startPara: number, count: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { debugDumpStableIds?: (a: number, b: number, c: number) => string };
    if (typeof d.debugDumpStableIds !== 'function') return '[]';
    return d.debugDumpStableIds(sec, startPara, count) ?? '[]';
  }

  /** 문단에 텍스트박스 Shape 컨트롤이 있으면 control_index, 없으면 -1 */
  getTextBoxControlIndex(sec: number, para: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getTextBoxControlIndex(sec, para);
  }

  /** 문서 트리에서 다음 편집 가능한 컨트롤/본문을 찾는다. delta=+1(앞)/-1(뒤) */
  findNextEditableControl(sec: number, para: number, ctrlIdx: number, delta: number): { type: string; sec: number; para: number; ci: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.findNextEditableControl(sec, para, ctrlIdx, delta));
  }

  /** 커서에서 이전 방향으로 가장 가까운 선택 가능 컨트롤을 찾는다 (F11 키) */
  // 반환 실재(text_editing.rs): type/sec/para/ci/charPos만 — place류는 forward(At) 전용이라
  // Partial 로 합류시켜 소비부의 옵셔널 접근을 타입으로 반영한다(#11259).
  findNearestControlBackward(sec: number, para: number, charOffset: number): Partial<NearestControl> & { type: NearestControl['type']; sec: number; para: number; ci: number; charPos?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.findNearestControlBackward(sec, para, charOffset));
  }

  /**
   * 주소 문단의 글자 자리에서 앞(forward면 뒤)으로 가장 가까운 선택 가능 컨트롤 (F11).
   * 셀·글상자 안이면 그 영역을 먼저 훑고 그 표·개체로 나온다. fromControl이 0 이상이면 글자 자리 대신
   * 그 컨트롤의 형제부터 이어 찾는다 — 같은 글자 자리의 누름틀을 하나씩 고르는 데 쓴다.
   */
  findNearestControlAt(place: ControlPlace, charOffset: number, fromControl: number, forward: boolean): NearestControl {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.findNearestControlAt(JSON.stringify(place), charOffset, fromControl, forward));
  }

  /** 지정한 컨트롤의 실제 필드 범위가 캐럿을 포함하는지 조회한다. */
  getFieldInfoForControlAt(place: ControlPlace, controlIndex: number, offset: number): FieldInfoResult {
    if (!this.doc) return { inField: false };
    return JSON.parse(this.doc.getFieldInfoForControlAt(JSON.stringify(place), controlIndex, offset));
  }

  /** 주소 문단의 controlIndex 누름틀을 활성 필드로 둔다. 같은 자리 누름틀 가운데 고른 것에 입력이 든다. 바뀌면 true. */
  setActiveFieldAt(place: ControlPlace, controlIndex: number): boolean {
    if (!this.doc) return false;
    return this.doc.setActiveFieldAt(JSON.stringify(place), controlIndex);
  }

  /** 현재 위치 이후의 가장 가까운 선택 가능 컨트롤 (Shift+F11) */
  findNearestControlForward(sec: number, para: number, charOffset: number): { type: string; sec: number; para: number; ci: number; charPos?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).findNearestControlForward(sec, para, charOffset));
  }

  /** 문단 내 컨트롤의 텍스트 위치 배열 반환 */
  getControlTextPositions(sec: number, para: number): number[] {
    if (!this.doc) return [];
    try {
      return JSON.parse((this.doc as any).getControlTextPositions(sec, para));
    } catch { return []; }
  }

  /** 문단 내 컨트롤의 캐럿 논리 위치 배열 반환 */
  getControlLogicalPositions(sec: number, para: number): number[] {
    if (!this.doc) return [];
    if (typeof this.doc.getControlLogicalPositions !== 'function') {
      return this.getControlTextPositions(sec, para);
    }
    try {
      return JSON.parse(this.doc.getControlLogicalPositions(sec, para));
    } catch { return []; }
  }

  /** 셀 문단 안 컨트롤들의 캐럿 논리 위치 배열 반환 */
  getControlLogicalPositionsByPath(sec: number, parentPara: number, pathJson: string): number[] {
    if (typeof this.doc?.getControlLogicalPositionsByPath !== 'function') return [];
    try {
      return JSON.parse(this.doc.getControlLogicalPositionsByPath(sec, parentPara, pathJson));
    } catch { return []; }
  }

  /** 본문 텍스트 오프셋을 글자처럼 취급한 개체까지 한 칸씩 센 논리 오프셋으로 바꾼다. */
  textToLogicalOffset(sec: number, para: number, textOffset: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.textToLogicalOffset(sec, para, textOffset);
  }

  logicalToTextOffset(sec: number, para: number, logicalOffset: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.logicalToTextOffset(sec, para, logicalOffset);
  }

  getLogicalLength(sec: number, para: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getLogicalLength(sec, para);
  }

  /** 문서 트리 DFS 기반 다음/이전 편집 가능 위치 반환 */
  navigateNextEditable(
    sec: number, para: number, charOffset: number, delta: number,
    contextJson: string,
  ): { type: string; sec: number; para: number; charOffset: number; context: NavContextEntry[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.navigateNextEditable(sec, para, charOffset, delta, contextJson));
  }

  /**
   * ←/→ 가 글자처럼 취급한 표를 지나는 자리면 옮겨 갈 캐럿 자리 (#9748). 조회만 한다.
   * `cellPathJson` 이 `"[]"` 이면 본문 문단 `parentPara` 자리. 결과 `cellPath` 가 비면 본문 문단 `parentParaIndex`.
   */
  getHorizontalTableStep(
    sec: number, parentPara: number, cellPathJson: string, charOffset: number, delta: number,
  ): { moved: boolean; kind?: 'enter' | 'exit' | 'after'; parentParaIndex?: number; cellPath?: CellPathEntry[]; charOffset?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getHorizontalTableStep(sec, parentPara, cellPathJson, charOffset, delta));
  }

  // ─── 셀 편집 API ─────────────────────────────────────────

  getCursorRectInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number): CursorRect {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCursorRectInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset));
  }

  /** Scalar cell APIs remain public; editor carets include inline object slots. */
  private cellCaretPathIfInline(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, atCaret: boolean): string | null {
    if (!atCaret) return null;
    const path = JSON.stringify([{ controlIndex: controlIdx, cellIndex: cellIdx, cellParaIndex: cellParaIdx }]);
    return this.cellHasInlineCaretSlots(sec, parentPara, path) ? path : null;
  }

  private cellHasInlineCaretSlots(sec: number, parentPara: number, pathJson: string): boolean {
    return !!this.doc && typeof this.doc.getCellLogicalLengthByPath === 'function'
      && this.doc.getCellLogicalLengthByPath(sec, parentPara, pathJson)
        !== this.doc.getCellParagraphLengthByPath(sec, parentPara, pathJson);
  }

  private cellRangeHasInlineCaretSlots(sec: number, parentPara: number, pathJson: string, startPara: number, endPara: number): boolean {
    const path = JSON.parse(pathJson) as { controlIndex: number; cellIndex: number; cellParaIndex: number }[];
    if (path.length === 0) return false;
    return [startPara, endPara].some(para => {
      const boundary = path.map((entry, index) => index === path.length - 1 ? { ...entry, cellParaIndex: para } : entry);
      return this.cellHasInlineCaretSlots(sec, parentPara, JSON.stringify(boundary));
    });
  }

  private bodyRangeHasInlineCaretSlots(sec: number, startPara: number, endPara: number): boolean {
    return !!this.doc && typeof this.doc.getLogicalLength === 'function'
      && [startPara, endPara].some(para => this.doc!.getLogicalLength(sec, para) !== this.doc!.getParagraphLength(sec, para));
  }

  hasBodyInlineCaretSlots(sec: number, para: number): boolean {
    return this.bodyRangeHasInlineCaretSlots(sec, para, para);
  }

  /** Convert editor selection boundaries before reading or changing scalar character styles. */
  textOffsetAtCaret(sec: number, para: number, offset: number, cellPath?: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (cellPath !== undefined) {
      if (!this.cellHasInlineCaretSlots(sec, para, cellPath)) return offset;
      if (offset < 0 || offset > this.doc.getCellLogicalLengthByPath(sec, para, cellPath)) throw new Error('셀 캐럿 범위 초과');
      return [...this.doc.getTextAtCellCaretByPath(sec, para, cellPath, 0, offset)].length;
    }
    if (!this.hasBodyInlineCaretSlots(sec, para)) return offset;
    if (offset < 0 || offset > this.doc.getLogicalLength(sec, para)) throw new Error('본문 캐럿 범위 초과');
    return this.doc.logicalToTextOffset(sec, para, offset);
  }

  /**
   * 캐럿 자리 `start`부터 `count`칸을 읽는다. 글자처럼 취급한 개체는 한 칸이므로 U+FFFC 한 글자로 돌려준다.
   * `cellPath`를 주면 본문 문단 `para`에 놓인 표의 칸 문단을 읽는다.
   */
  getCaretText(sec: number, para: number, start: number, count: number, cellPath?: string): string {
    const hasSlots = cellPath === undefined
      ? this.hasBodyInlineCaretSlots(sec, para)
      : this.cellHasInlineCaretSlots(sec, para, cellPath);
    const read = (offset: number, length: number) => cellPath === undefined
      ? this.getTextRange(sec, para, offset, length)
      : this.getTextInCellByPath(sec, para, cellPath, offset, length);
    if (!hasSlots) return read(start, count);
    let text = '';
    let offset = this.textOffsetAtCaret(sec, para, start, cellPath);
    for (let caret = start + 1; caret <= start + count; caret++) {
      const next = this.textOffsetAtCaret(sec, para, caret, cellPath);
      text += next === offset ? '\uFFFC' : read(offset, next - offset);
      offset = next;
    }
    return text;
  }

  insertTextInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, text: string, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const path = this.cellCaretPathIfInline(sec, parentPara, controlIdx, cellIdx, cellParaIdx, atCaret);
    if (path) return this.doc.replaceTextAtCellCaretByPath(sec, parentPara, path, charOffset, 0, text);
    return this.doc.insertTextInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, text);
  }

  insertTextInCellDeferredPagination(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, text: string, atCaret = false): DeferredCellTextMutationResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      insertTextInCellDeferredPagination?: (
        sec: number,
        parentPara: number,
        controlIdx: number,
        cellIdx: number,
        cellParaIdx: number,
        charOffset: number,
        text: string,
      ) => string;
    };
    let raw: string;
    let paginationDeferred = false;
    const path = this.cellCaretPathIfInline(sec, parentPara, controlIdx, cellIdx, cellParaIdx, atCaret);
    if (path) {
      raw = this.doc.replaceTextAtCellCaretByPath(sec, parentPara, path, charOffset, 0, text);
    } else if (typeof d.insertTextInCellDeferredPagination === 'function') {
      raw = d.insertTextInCellDeferredPagination(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, text);
      paginationDeferred = true;
    } else {
      raw = this.doc.insertTextInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, text);
    }
    const parsed = JSON.parse(raw) as Partial<DeferredCellTextMutationResult>;
    const parsedCharOffset = parsed.charOffset;
    if (
      parsed.ok !== true ||
      typeof parsedCharOffset !== 'number' ||
      !Number.isInteger(parsedCharOffset)
    ) {
      throw new Error('잘못된 deferred cell text insert 결과');
    }
    return {
      ok: true,
      charOffset: parsedCharOffset,
      paginationDeferred,
      // Stage 3 이전 deferred API는 신호가 없다. mutation 후 예외로
      // history/cursor를 놓치지 않도록 누락 시 보수적 경계 flush로 복구한다.
      cellFlowChanged: paginationDeferred && parsed.cellFlowChanged !== false,
      focusedPageTreePatched:
        paginationDeferred && parsed.focusedPageTreePatched === true,
      ...(paginationDeferred
        ? {
            focusedCursorGeometry: parseDeferredFocusedCellCursorGeometry(
              parsed.focusedCursorGeometry,
            ),
            focusedPagePatch: parseDeferredFocusedPagePatch(parsed.focusedPagePatch),
          }
        : {}),
    };
  }

  replaceTextInCellDeferredPagination(
    sec: number,
    parentPara: number,
    controlIdx: number,
    cellIdx: number,
    cellParaIdx: number,
    charOffset: number,
    deleteCount: number,
    text: string,
    atCaret = false,
  ): DeferredCellTextMutationResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      replaceTextInCellDeferredPagination?: (
        sec: number,
        parentPara: number,
        controlIdx: number,
        cellIdx: number,
        cellParaIdx: number,
        charOffset: number,
        deleteCount: number,
        text: string,
      ) => string;
    };

    let raw: string;
    let paginationDeferred = false;
    const path = this.cellCaretPathIfInline(sec, parentPara, controlIdx, cellIdx, cellParaIdx, atCaret);
    if (path) {
      raw = this.doc.replaceTextAtCellCaretByPath(sec, parentPara, path, charOffset, deleteCount, text);
    } else if (typeof d.replaceTextInCellDeferredPagination === 'function') {
      raw = d.replaceTextInCellDeferredPagination(
        sec,
        parentPara,
        controlIdx,
        cellIdx,
        cellParaIdx,
        charOffset,
        deleteCount,
        text,
      );
      paginationDeferred = true;
    } else {
      if (deleteCount > 0) {
        raw = this.doc.deleteTextInCell(
          sec,
          parentPara,
          controlIdx,
          cellIdx,
          cellParaIdx,
          charOffset,
          deleteCount,
        );
      } else {
        raw = JSON.stringify({ ok: true, charOffset });
      }
      if (text.length > 0) {
        raw = this.doc.insertTextInCell(
          sec,
          parentPara,
          controlIdx,
          cellIdx,
          cellParaIdx,
          charOffset,
          text,
        );
      }
    }

    const parsed = JSON.parse(raw) as Partial<DeferredCellTextMutationResult>;
    const parsedCharOffset = parsed.charOffset;
    if (
      parsed.ok !== true ||
      typeof parsedCharOffset !== 'number' ||
      !Number.isInteger(parsedCharOffset)
    ) {
      throw new Error('잘못된 deferred cell text replace 결과');
    }
    return {
      ok: true,
      charOffset: parsedCharOffset,
      paginationDeferred,
      cellFlowChanged: paginationDeferred && parsed.cellFlowChanged !== false,
      focusedPageTreePatched:
        paginationDeferred && parsed.focusedPageTreePatched === true,
      ...(paginationDeferred
        ? {
            focusedCursorGeometry: parseDeferredFocusedCellCursorGeometry(
              parsed.focusedCursorGeometry,
            ),
            focusedPagePatch: parseDeferredFocusedPagePatch(parsed.focusedPagePatch),
          }
        : {}),
    };
  }

  deleteTextInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, count: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const path = this.cellCaretPathIfInline(sec, parentPara, controlIdx, cellIdx, cellParaIdx, atCaret);
    if (path) return this.doc.replaceTextAtCellCaretByPath(sec, parentPara, path, charOffset, count, '');
    return this.doc.deleteTextInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, count);
  }

  deleteTextInCellDeferredPagination(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, count: number, atCaret = false): DeferredCellTextMutationResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as {
      deleteTextInCellDeferredPagination?: (
        sec: number,
        parentPara: number,
        controlIdx: number,
        cellIdx: number,
        cellParaIdx: number,
        charOffset: number,
        count: number,
      ) => string;
    };
    let raw: string;
    let paginationDeferred = false;
    const path = this.cellCaretPathIfInline(sec, parentPara, controlIdx, cellIdx, cellParaIdx, atCaret);
    if (path) {
      raw = this.doc.replaceTextAtCellCaretByPath(sec, parentPara, path, charOffset, count, '');
    } else if (typeof d.deleteTextInCellDeferredPagination === 'function') {
      raw = d.deleteTextInCellDeferredPagination(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, count);
      paginationDeferred = true;
    } else {
      raw = this.doc.deleteTextInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, count);
    }
    const parsed = JSON.parse(raw) as Partial<DeferredCellTextMutationResult>;
    const parsedCharOffset = parsed.charOffset;
    if (
      parsed.ok !== true ||
      typeof parsedCharOffset !== 'number' ||
      !Number.isInteger(parsedCharOffset)
    ) {
      throw new Error('잘못된 deferred cell text delete 결과');
    }
    return {
      ok: true,
      charOffset: parsedCharOffset,
      paginationDeferred,
      cellFlowChanged: paginationDeferred && parsed.cellFlowChanged !== false,
      focusedPageTreePatched:
        paginationDeferred && parsed.focusedPageTreePatched === true,
      ...(paginationDeferred
        ? {
            focusedCursorGeometry: parseDeferredFocusedCellCursorGeometry(
              parsed.focusedCursorGeometry,
            ),
            focusedPagePatch: parseDeferredFocusedPagePatch(parsed.focusedPagePatch),
          }
        : {}),
    };
  }

  // ─── 중첩 표 path 기반 편집 API ──────────────────────────

  insertTextInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, text: string, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret) return this.doc.replaceTextAtCellCaretByPath(sec, parentPara, pathJson, charOffset, 0, text);
    return (this.doc as any).insertTextInCellByPath(sec, parentPara, pathJson, charOffset, text);
  }

  deleteTextInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, count: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret) return this.doc.replaceTextAtCellCaretByPath(sec, parentPara, pathJson, charOffset, count, '');
    return (this.doc as any).deleteTextInCellByPath(sec, parentPara, pathJson, charOffset, count);
  }

  /** deleteRangeInCell 의 cellPath 변형 — 중첩 표 셀의 선택 삭제가 최내곽 셀을 대상으로 한다. */
  deleteRangeInCellByPath(sec: number, parentPara: number, pathJson: string, startPara: number, startOffset: number, endPara: number, endOffset: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret) return this.doc.deleteRangeInCellByPathLogical(sec, parentPara, pathJson, startPara, startOffset, endPara, endOffset);
    return (this.doc as any).deleteRangeInCellByPath(sec, parentPara, pathJson, startPara, startOffset, endPara, endOffset);
  }

  splitParagraphInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, removedParaMeta?: RemovedParaMeta): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).splitParagraphInCellByPath(sec, parentPara, pathJson, charOffset, serializeParaMeta(removedParaMeta));
  }

  mergeParagraphInCellByPath(sec: number, parentPara: number, pathJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).mergeParagraphInCellByPath(sec, parentPara, pathJson);
  }

  getTextInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, count: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const path = this.cellCaretPathIfInline(sec, parentPara, controlIdx, cellIdx, cellParaIdx, atCaret);
    if (path) return this.doc.getTextAtCellCaretByPath(sec, parentPara, path, charOffset, count);
    return this.doc.getTextInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, count);
  }

  getTextInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, count: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret) return this.doc.getTextAtCellCaretByPath(sec, parentPara, pathJson, charOffset, count);
    return (this.doc as any).getTextInCellByPath(sec, parentPara, pathJson, charOffset, count);
  }

  getCellParagraphLength(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, atCaret = false): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret) return this.getCellParagraphLengthByPath(sec, parentPara,
      JSON.stringify([{ controlIndex: controlIdx, cellIndex: cellIdx, cellParaIndex: cellParaIdx }]), true);
    return this.doc.getCellParagraphLength(sec, parentPara, controlIdx, cellIdx, cellParaIdx);
  }

  getCellParagraphCount(sec: number, parentPara: number, controlIdx: number, cellIdx: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getCellParagraphCount(sec, parentPara, controlIdx, cellIdx);
  }

  getCellParagraphCountByPath(sec: number, parentPara: number, pathJson: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getCellParagraphCountByPath(sec, parentPara, pathJson);
  }

  getCellParagraphLengthByPath(sec: number, parentPara: number, pathJson: string, atCaret = false): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret) return this.doc.getCellLogicalLengthByPath(sec, parentPara, pathJson);
    return this.doc.getCellParagraphLengthByPath(sec, parentPara, pathJson);
  }

  getCellTextDirection(sec: number, parentPara: number, controlIdx: number, cellIdx: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getCellTextDirection(sec, parentPara, controlIdx, cellIdx);
  }

  // ─── 커서 이동 API ─────────────────────────────────────────

  getLineInfo(sec: number, para: number, charOffset: number): LineInfo {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getLineInfo(sec, para, charOffset));
  }

  getLineInfoInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number): LineInfo {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getLineInfoInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset));
  }

  /** 셀 경로(표 안의 표 칸) 문단의 줄 정보. 한 단계 경로는 `getLineInfoInCell` 과 같다. */
  getLineInfoInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number): LineInfo {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getLineInfoInCellByPath(sec, parentPara, pathJson, charOffset));
  }

  /**
   * 문서에 **저장된** 캐럿 스탬프({@link setCaretPosition} 가 남긴 값,
   * `doc_properties.caret_list_id/caret_para_id/caret_char_pos`)를 읽는다.
   *
   * **표 셀 컨텍스트는 실리지 않는다.** 반환 타입이 `DocumentPosition` 이라
   * `parentParaIndex`/`controlIndex`/`cellIndex`/`cellPath`/`isTextBox` 가 채워질 것처럼
   * 보이지만, 이 API 는 위 세 값(`sectionIndex`·`paragraphIndex`·`charOffset`)만 채운다 —
   * 커서가 표 셀 안에 있어도 마찬가지다. 저장 시점 복원용 좌표라 그렇다.
   *
   * 지금 커서가 어느 셀에 있는지가 필요하면 편집 중인 커서를 쓴다:
   * `InputHandler.getCursorPosition()`(내부적으로 `Cursor.getPosition()`). 스튜디오 자신도
   * 셀 진입 판정에 그 경로를 쓴다 — `pos.parentParaIndex !== undefined` 로 셀 안을 가른다.
   */
  getCaretPosition(): DocumentPosition | null {
    if (!this.doc) return null;
    try {
      return JSON.parse(this.doc.getCaretPosition());
    } catch {
      return null;
    }
  }

  /** [#4180] 저장 시점 캐럿 스탬핑 — 범위 밖 위치는 wasm 쪽에서 무시된다. */
  setCaretPosition(sec: number, para: number, charOffset: number): void {
    if (!this.doc) return;
    try {
      this.doc.setCaretPosition(sec, para, charOffset);
    } catch {
      // 저장을 막지 않는다
    }
  }

  getControls(): Array<{ ctrlId: string; list: number; para: number; controlIndex: number }> {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getControls());
  }

  getTableDimensions(sec: number, parentPara: number, controlIdx: number): TableDimensions {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTableDimensions(sec, parentPara, controlIdx));
  }

  getCellInfo(sec: number, parentPara: number, controlIdx: number, cellIdx: number): CellInfo {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCellInfo(sec, parentPara, controlIdx, cellIdx));
  }

  /** 현재 페이지의 표 조각만 조회한다. 구 WASM은 기존 hint API로 호환한다. */
  getTableCellBboxesAtPage(sec: number, parentPara: number, controlIdx: number, page: number): CellBbox[] {
    if (!this.doc) return [];
    if (typeof this.doc.getTableCellBboxesAtPage !== 'function') {
      return this.getTableCellBboxes(sec, parentPara, controlIdx, page);
    }
    return JSON.parse(this.doc.getTableCellBboxesAtPage(sec, parentPara, controlIdx, page));
  }

  getTableCellBboxes(sec: number, parentPara: number, controlIdx: number, pageHint?: number): CellBbox[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTableCellBboxes(sec, parentPara, controlIdx, pageHint ?? undefined));
  }

  getTableBBox(sec: number, parentPara: number, controlIdx: number): { pageIndex: number; x: number; y: number; width: number; height: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTableBBox(sec, parentPara, controlIdx));
  }

  /** 지정 page 에 배치된 표 fragment 의 페이지 좌표 bbox (#2400). */
  getTableBBoxAtPage(sec: number, parentPara: number, controlIdx: number, pageIdx: number): { pageIndex: number; x: number; y: number; width: number; height: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTableBBoxAtPage(sec, parentPara, controlIdx, pageIdx));
  }

  /** [Task #919] 글상자/도형 컨트롤의 페이지 좌표 바운딩박스 */
  getShapeBBox(sec: number, parentPara: number, controlIdx: number): { pageIndex: number; x: number; y: number; width: number; height: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getShapeBBox(sec, parentPara, controlIdx));
  }

  deleteTableControl(sec: number, parentPara: number, controlIdx: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.deleteTableControl(sec, parentPara, controlIdx));
  }

  /** 표 셀·글상자 안의 표 컨트롤을 소유 경로로 삭제한다. */
  deleteCellTableControlByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    innerControlIdx: number,
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.deleteCellTableControlByPath(
        sec, parentPara, JSON.stringify(cellPath), innerControlIdx,
      ),
    );
  }

  getCellProperties(sec: number, parentPara: number, controlIdx: number, cellIdx: number): CellProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCellProperties(sec, parentPara, controlIdx, cellIdx));
  }

  getCellPropertiesByPath(sec: number, parentPara: number, pathJson: string, cellIdx: number): CellProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getCellPropertiesByPath(sec, parentPara, pathJson, cellIdx));
  }

  getCellOwnProperties(sec: number, parentPara: number, controlIdx: number, cellIdx: number): CellProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      getCellOwnProperties(sec: number, parentPara: number, controlIdx: number, cellIdx: number): string;
    };
    return JSON.parse(doc.getCellOwnProperties(sec, parentPara, controlIdx, cellIdx));
  }

  getCellOwnPropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    cellIdx: number,
  ): CellProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      getCellOwnPropertiesByPath(sec: number, parentPara: number, pathJson: string, cellIdx: number): string;
    };
    return JSON.parse(doc.getCellOwnPropertiesByPath(sec, parentPara, JSON.stringify(cellPath), cellIdx));
  }

  setCellProperties(
    sec: number,
    parentPara: number,
    controlIdx: number,
    cellIdx: number,
    props: Partial<CellProperties>,
  ): {
    ok: boolean;
    /** [#5959] borderFillId 전환 기록(target+이웃) — 구버전 wasm 에선 없다. */
    changes?: Array<{ cellIdx: number; beforeId: number; afterId: number }>;
    /**
     * [#5959] cellzone origin override(1×1) 전이 기록 — sync 가 zones 를
     * 만들거나 지울 때 셀 id 기록만으로 undo 가 부족하다. 구버전 wasm 에선 없다.
     */
    zones?: Array<{
      startRow: number;
      startCol: number;
      endRow: number;
      endCol: number;
      beforeId: number | null;
      afterId: number | null;
    }>;
    borderFillLenBefore?: number;
    docInfoDirtyBefore?: boolean;
    borderPaintUndoId?: number | null;
  } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setCellProperties(sec, parentPara, controlIdx, cellIdx, JSON.stringify(props)));
  }

  setCellPropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    cellIdx: number,
    props: Partial<CellProperties>,
  ): ReturnType<WasmBridge['setCellProperties']> {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.setCellPropertiesByPath(
        sec, parentPara, JSON.stringify(cellPath), cellIdx, JSON.stringify(props),
      ),
    );
  }

  /**
   * [#5959] 셀 테두리/배경 역연산 경로가 이 wasm 조합에 실려 있는가.
   *
   * 구버전 wasm 은 applyCellBorderFillIds 가 없다 — probe 통과 전에 캡처·뮤테이션을
   * 하면 undo 불능 상태로 문서만 오염된다(#5951 스크우 probe 선례).
   */
  hasCellBorderFillInverse(nested = false): boolean {
    const doc = this.doc as unknown as {
      applyCellBorderFillIds?: unknown;
      applyCellBorderFillIdsByPath?: unknown;
    };
    if (!doc) return false;
    return nested
      ? typeof doc.applyCellBorderFillIdsByPath === 'function'
      : typeof doc.applyCellBorderFillIds === 'function';
  }

  /** [#5959] execute 의 변경 기록을 되돌린다 — 스타일 테이블은 건드리지 않는다. */
  applyCellBorderFillIds(
    sec: number,
    parentPara: number,
    controlIdx: number,
    payload: {
      cells: Array<{ cellIdx: number; id: number }>;
      zones: Array<{
        startRow: number;
        startCol: number;
        endRow: number;
        endCol: number;
        id: number | null;
      }>;
      borderPaintUndoIds?: number[];
    },
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      applyCellBorderFillIds(sec: number, parentPara: number, controlIdx: number, json: string): string;
    };
    return JSON.parse(doc.applyCellBorderFillIds(sec, parentPara, controlIdx, JSON.stringify(payload)));
  }

  /** [#9146] 중첩 표 셀·zone border_fill_id 직접 대입 (undo·redo 전용). */
  applyCellBorderFillIdsByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    payload: Parameters<WasmBridge['applyCellBorderFillIds']>[3],
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      applyCellBorderFillIdsByPath(sec: number, parentPara: number, pathJson: string, json: string): string;
    };
    return JSON.parse(
      doc.applyCellBorderFillIdsByPath(sec, parentPara, JSON.stringify(cellPath), JSON.stringify(payload)),
    );
  }

  discardBorderPaintUndo(id: number): void {
    const doc = this.doc as unknown as { discardBorderPaintUndo?: (id: number) => void };
    doc?.discardBorderPaintUndo?.(id);
  }

  /**
   * [#5959] 이번 apply 가 push 한 BorderFill 꼬리 항목 절단. 완전 절단에 성공하면
   * dirty 플래그를 `dirtyWas` 로 원복한다.
   */
  removeBorderFillTails(fromLen: number, dirtyWas: boolean): { ok: boolean; discarded: number; fullyDiscarded: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      removeBorderFillTails(json: string): string;
    };
    return JSON.parse(doc.removeBorderFillTails(JSON.stringify({ fromLen, dirtyWas })));
  }

  setCellZoneProperties(
    sec: number,
    parentPara: number,
    controlIdx: number,
    range: { startRow: number; startCol: number; endRow: number; endCol: number },
    props: Partial<CellProperties>,
  ): {
    ok: boolean;
    borderFillId: number;
    /** [#5959] 적용 전 zone 의 id — null 이면 신설이다. 구버전 wasm 에선 없다. */
    zoneBeforeId?: number | null;
    borderFillLenBefore?: number;
    docInfoDirtyBefore?: boolean;
  } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      setCellZoneProperties(
        sec: number,
        parentPara: number,
        controlIdx: number,
        startRow: number,
        startCol: number,
        endRow: number,
        endCol: number,
        json: string,
      ): string;
    };
    return JSON.parse(doc.setCellZoneProperties(
      sec,
      parentPara,
      controlIdx,
      range.startRow,
      range.startCol,
      range.endRow,
      range.endCol,
      JSON.stringify(props),
    ));
  }

  setCellZonePropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    range: { startRow: number; startCol: number; endRow: number; endCol: number },
    props: Partial<CellProperties>,
  ): ReturnType<WasmBridge['setCellZoneProperties']> {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      setCellZonePropertiesByPath(
        sec: number,
        parentPara: number,
        pathJson: string,
        startRow: number,
        startCol: number,
        endRow: number,
        endCol: number,
        json: string,
      ): string;
    };
    return JSON.parse(doc.setCellZonePropertiesByPath(
      sec,
      parentPara,
      JSON.stringify(cellPath),
      range.startRow,
      range.startCol,
      range.endRow,
      range.endCol,
      JSON.stringify(props),
    ));
  }

  resizeTableCells(
    sec: number, parentPara: number, controlIdx: number,
    updates: TableCellResizeUpdate[],
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.resizeTableCells(sec, parentPara, controlIdx, JSON.stringify(updates)));
  }

  /**
   * [#7189] 중첩 표의 셀 크기를 셀 경로로 조절한다.
   *
   * 평면 `resizeTableCells` 는 `(sec, ppi, ci)` 로 **최외곽** 표만 가리킨다. 중첩 표 경계를
   * 잡고 드래그하면 안쪽 셀 번호가 바깥 표에 적용되므로 경로 API 를 써야 한다.
   * 깊이 1 경로는 엔진이 평면 경로에 위임한다.
   */
  resizeTableCellsByPath(
    sec: number, parentPara: number, pathJson: string,
    updates: TableCellResizeUpdate[],
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).resizeTableCellsByPath(sec, parentPara, pathJson, JSON.stringify(updates)),
    );
  }

  equalizeTableCellSizes(
    sec: number, parentPara: number, controlIdx: number,
    startRow: number, startCol: number, endRow: number, endCol: number,
    axis: 'width' | 'height',
  ): { ok: boolean; changed: boolean; rowCount: number; colCount: number; cellMap: number[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.equalizeTableCellSizes(sec, parentPara, controlIdx, startRow, startCol, endRow, endCol, axis));
  }

  equalizeTableCellSizesByPath(
    sec: number, parentPara: number, path: CellPathLike,
    startRow: number, startCol: number, endRow: number, endCol: number,
    axis: 'width' | 'height',
  ): { ok: boolean; changed: boolean; rowCount: number; colCount: number; cellMap: number[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.equalizeTableCellSizesByPath(sec, parentPara, JSON.stringify(path), startRow, startCol, endRow, endCol, axis));
  }

  /** 칸의 오른쪽(`width`)·아래(`height`) 경계를 `delta`(HWPUNIT)만큼 옮긴다. 줄어드는 칸은 내용 높이까지만 줄인다. */
  moveTableCellEdgeByPath(
    sec: number, parentPara: number, path: CellPathLike,
    cellIdx: number, blockStart: number, blockEnd: number,
    axis: 'width' | 'height', delta: number,
  ): { ok: boolean; changed: boolean; cellMap?: number[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.moveTableCellEdgeByPath(
      sec, parentPara, JSON.stringify(path), cellIdx, blockStart, blockEnd, axis, delta,
    ));
  }

  /**
   * [#10403] 표 개체 손잡이(e·s·se) 끌기 — 표 전체를 새 표 크기(HWPUNIT, 선언 크기)로 비례 조절한다.
   * 0 이하인 방향은 그대로. 열 최소·줄 최소·표 안의 표 규칙은 엔진(한/글 2022 실측).
   * `pathJson` 은 `resizeTableCellsByPath` 와 같다(깊이 1 이면 본문 표).
   */
  scaleTableByPath(
    sec: number, parentPara: number, pathJson: string, newWidth: number, newHeight: number,
  ): { ok: boolean; changed?: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.scaleTableByPath(sec, parentPara, pathJson, Math.round(newWidth), Math.round(newHeight)),
    );
  }

  canMoveStandaloneTable(sec: number, parentPara: number, controlIdx: number): boolean {
    return (this.doc as any)?.canMoveStandaloneTable?.(sec, parentPara, controlIdx) ?? false;
  }

  moveInlineControl(
    source: import('../engine/inline-control-drag').InlineSource,
    destination: import('../engine/inline-control-drag').InlineDestination,
  ): import('../engine/inline-control-drag').InlineMove {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.moveInlineControl(JSON.stringify(source), JSON.stringify(destination)));
  }

  copyInlineControl(
    source: import('../engine/inline-control-drag').InlineSource,
    destination: import('../engine/inline-control-drag').InlineDestination,
  ): import('../engine/inline-control-drag').InlineMove {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.copyInlineControl(JSON.stringify(source), JSON.stringify(destination)));
  }

  moveStandaloneTable(sec: number, parentPara: number, controlIdx: number, beforePara: number): { ok: boolean; ppi: number; ci: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).moveStandaloneTable(sec, parentPara, controlIdx, beforePara));
  }

  moveTableOffset(sec: number, parentPara: number, controlIdx: number, deltaH: number, deltaV: number): { ok: boolean; ppi: number; ci: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.moveTableOffset(sec, parentPara, controlIdx, deltaH, deltaV));
  }

  getTableProperties(sec: number, parentPara: number, controlIdx: number): TableProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTableProperties(sec, parentPara, controlIdx));
  }

  getTablePropertiesByPath(sec: number, parentPara: number, cellPath: CellPathLike): TableProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTablePropertiesByPath(sec, parentPara, JSON.stringify(cellPath)));
  }

  getTableSignature(sec: number, parentPara: number, controlIdx: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const d = this.doc as unknown as { getTableSignature?: (a: number, b: number, c: number) => string };
    if (typeof d.getTableSignature !== 'function') {
      throw new Error('getTableSignature API unavailable');
    }
    return d.getTableSignature(sec, parentPara, controlIdx);
  }

  setTableProperties(sec: number, parentPara: number, controlIdx: number, props: Partial<TableProperties>): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setTableProperties(sec, parentPara, controlIdx, JSON.stringify(props)));
  }

  setTablePropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    props: Partial<TableProperties>,
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.setTablePropertiesByPath(sec, parentPara, JSON.stringify(cellPath), JSON.stringify(props)),
    );
  }

  mergeTableCells(sec: number, parentPara: number, controlIdx: number, startRow: number, startCol: number, endRow: number, endCol: number): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.mergeTableCells(sec, parentPara, controlIdx, startRow, startCol, endRow, endCol));
  }

  mergeTableCellsByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    startRow: number,
    startCol: number,
    endRow: number,
    endCol: number,
  ): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.mergeTableCellsByPath(
        sec, parentPara, JSON.stringify(cellPath), startRow, startCol, endRow, endCol,
      ),
    );
  }

  splitTableCell(sec: number, parentPara: number, controlIdx: number, row: number, col: number): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.splitTableCell(sec, parentPara, controlIdx, row, col));
  }

  splitTableCellByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    row: number,
    col: number,
  ): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.splitTableCellByPath(sec, parentPara, JSON.stringify(cellPath), row, col),
    );
  }

  splitTableCellInto(
    sec: number, parentPara: number, controlIdx: number,
    row: number, col: number,
    nRows: number, mCols: number,
    equalRowHeight: boolean, mergeFirst: boolean,
  ): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).splitTableCellInto(sec, parentPara, controlIdx, row, col, nRows, mCols, equalRowHeight, mergeFirst));
  }

  splitTableCellIntoByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    row: number,
    col: number,
    nRows: number,
    mCols: number,
    equalRowHeight: boolean,
    mergeFirst: boolean,
  ): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.splitTableCellIntoByPath(
        sec, parentPara, JSON.stringify(cellPath), row, col, nRows, mCols, equalRowHeight, mergeFirst,
      ),
    );
  }

  splitTableCellsInRange(
    sec: number, parentPara: number, controlIdx: number,
    startRow: number, startCol: number, endRow: number, endCol: number,
    nRows: number, mCols: number, equalRowHeight: boolean,
  ): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).splitTableCellsInRange(sec, parentPara, controlIdx, startRow, startCol, endRow, endCol, nRows, mCols, equalRowHeight));
  }

  splitTableCellsInRangeByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    startRow: number,
    startCol: number,
    endRow: number,
    endCol: number,
    nRows: number,
    mCols: number,
    equalRowHeight: boolean,
  ): { ok: boolean; cellCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.splitTableCellsInRangeByPath(
        sec, parentPara, JSON.stringify(cellPath), startRow, startCol, endRow, endCol, nRows, mCols, equalRowHeight,
      ),
    );
  }

  copyTableCellsTransposed(
    sec: number,
    parentPara: number,
    controlIdx: number,
    startRow: number,
    startCol: number,
    endRow: number,
    endCol: number,
  ): TableTransposeResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).copyTableCellsTransposed(
      sec,
      parentPara,
      controlIdx,
      startRow,
      startCol,
      endRow,
      endCol,
    ));
  }

  pasteTableCellsTransposed(
    sec: number,
    parentPara: number,
    controlIdx: number,
    startRow: number,
    startCol: number,
  ): TableTransposeResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).pasteTableCellsTransposed(
      sec,
      parentPara,
      controlIdx,
      startRow,
      startCol,
    ));
  }

  transposeTableCellsInPlace(
    sec: number,
    parentPara: number,
    controlIdx: number,
  ): TableTransposeResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).transposeTableCellsInPlace(sec, parentPara, controlIdx));
  }

  pasteTableCellsTransposedAsTable(
    sec: number,
    para: number,
    charOffset: number,
  ): TableTransposeResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).pasteTableCellsTransposedAsTable(sec, para, charOffset));
  }

  hasTableTransposeClipboard(): boolean {
    if (!this.doc) return false;
    return Boolean((this.doc as any).hasTableTransposeClipboard?.());
  }

  /** 표를 지정 행에서 두 개로 나눈다 (한컴 [표-표 나누기]). */
  splitTable(sec: number, parentPara: number, controlIdx: number, atRow: number): { ok: boolean; frontRows: number; backParaIdx: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.splitTable(sec, parentPara, controlIdx, atRow));
  }

  /** 현재 표에 다음 표를 이어 붙인다 (한컴 [표-표 붙이기]). */
  mergeTableWithNext(sec: number, parentPara: number, controlIdx: number): { ok: boolean; rowCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.mergeTableWithNext(sec, parentPara, controlIdx));
  }

  /** 경로가 가리키는 표를 지정 행에서 나눈다 (`splitTable`의 경로판). 두 표는 같은 칸에 남는다. */
  splitTableByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    atRow: number,
  ): { ok: boolean; frontRows: number; backCellParaIdx: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.splitTableByPath(sec, parentPara, JSON.stringify(cellPath), atRow));
  }

  /** 경로가 가리키는 표에 같은 칸의 다음 표를 이어 붙인다 (`mergeTableWithNext`의 경로판). */
  mergeTableWithNextByPath(sec: number, parentPara: number, cellPath: CellPathLike): { ok: boolean; rowCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.mergeTableWithNextByPath(sec, parentPara, JSON.stringify(cellPath)));
  }

  insertTableRow(sec: number, parentPara: number, controlIdx: number, rowIdx: number, below: boolean): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.insertTableRow(sec, parentPara, controlIdx, rowIdx, below));
  }

  insertTableColumn(sec: number, parentPara: number, controlIdx: number, colIdx: number, right: boolean): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.insertTableColumn(sec, parentPara, controlIdx, colIdx, right));
  }

  deleteTableRow(sec: number, parentPara: number, controlIdx: number, rowIdx: number): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.deleteTableRow(sec, parentPara, controlIdx, rowIdx));
  }

  deleteTableColumn(sec: number, parentPara: number, controlIdx: number, colIdx: number): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.deleteTableColumn(sec, parentPara, controlIdx, colIdx));
  }

  insertTableRowByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    rowIdx: number,
    below: boolean,
  ): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.insertTableRowByPath(sec, parentPara, JSON.stringify(cellPath), rowIdx, below),
    );
  }

  insertTableColumnByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    colIdx: number,
    right: boolean,
  ): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.insertTableColumnByPath(sec, parentPara, JSON.stringify(cellPath), colIdx, right),
    );
  }

  deleteTableRowByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    rowIdx: number,
  ): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.deleteTableRowByPath(sec, parentPara, JSON.stringify(cellPath), rowIdx),
    );
  }

  deleteTableColumnByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    colIdx: number,
  ): { ok: boolean; rowCount: number; colCount: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      this.doc.deleteTableColumnByPath(sec, parentPara, JSON.stringify(cellPath), colIdx),
    );
  }

  createTable(sec: number, para: number, charOffset: number, rows: number, cols: number): { ok: boolean; paraIdx: number; controlIdx: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.createTable(sec, para, charOffset, rows, cols));
  }

  createTableEx(options: {
    sectionIdx: number;
    paraIdx: number;
    charOffset: number;
    rowCount: number;
    colCount: number;
    treatAsChar?: boolean;
    colWidths?: number[];
    rowHeights?: number[];
  }): { ok: boolean; paraIdx: number; controlIdx: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).createTableEx(JSON.stringify(options)));
  }

  /**
   * [#8262] 표 칸 안 문단에 표를 만든다 — 셀 경로라 깊이에 상관없다.
   * 칸 안 표는 글자처럼 취급만 만든다(한/글 기본값). 반환 `cellPath` 는 안쪽 표 첫 칸까지다.
   */
  createTableInCellByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathEntry[],
    charOffset: number,
    options: { rowCount: number; colCount: number; colWidths?: number[]; rowHeights?: number[] },
  ): { ok: boolean; cellParaIdx: number; controlIdx: number; cellPath: CellPathEntry[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).createTableInCellByPath(
      sec, parentPara, JSON.stringify(cellPath), charOffset, JSON.stringify(options),
    ));
  }

  evaluateTableFormula(sec: number, parentPara: number, controlIdx: number,
    targetRow: number, targetCol: number, formula: string, writeResult: boolean): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.evaluateTableFormula(sec, parentPara, controlIdx, targetRow, targetCol, formula, writeResult);
  }

  /** `evaluateTableFormula` 의 경로판 — `pathJson` 마지막 항목의 표에서 계산한다(표 안의 표). */
  evaluateTableFormulaByPath(sec: number, parentPara: number, pathJson: string,
    targetRow: number, targetCol: number, formula: string, writeResult: boolean): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.evaluateTableFormulaByPath(sec, parentPara, pathJson, targetRow, targetCol, formula, writeResult);
  }

  /**
   * 커서 위치에 그림을 삽입한다.
   *
   * @param cellPathJson 표 셀 안 삽입 시 cellPath JSON (#1151).
   *   빈 문자열 또는 `'[]'` 면 본문 sibling floating picture 삽입
   *   (한컴 정합, treat_as_char=false). 비어있지 않으면 셀 영역에 floating
   *   picture 삽입 (tac=false, wrap=Square, Page-relative offset). 셀 자체는
   *   비어있는 채로 유지되어 클릭 시 cursor 가 정상 동작한다.
   *   예: `JSON.stringify([{controlIndex:0, cellIndex:2, cellParaIndex:0}])`
   */
  insertPicture(sec: number, paraIdx: number, charOffset: number,
                cellPathJson: string,
                imageData: Uint8Array, width: number, height: number,
                naturalWidthPx: number, naturalHeightPx: number,
                extension: string, description: string = '',
                // [Task #1151 v8 결함 C] 사용자 클릭/드래그 paper-relative 좌표 (HU).
                // 셀 floating 분기에서 사용. undefined 면 셀 좌상단 default (기존 동작).
                paperOffsetXHu?: number, paperOffsetYHu?: number): { ok: boolean; paraIdx: number; controlIdx: number; logicalOffset?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).insertPicture(
      sec, paraIdx, charOffset, cellPathJson, imageData,
      width, height, naturalWidthPx, naturalHeightPx, extension, description,
      paperOffsetXHu, paperOffsetYHu,
    ));
  }

  /** 띄운 그림을 다른 문단·셀 문단으로 옮겨 붙인다 (다른 쪽으로 끌어 놓기). 셀 경로 `[]` 는 본문. */
  relocateFloatingPicture(srcSec: number, srcPara: number, srcCellPathJson: string, srcControl: number,
                          dstSec: number, dstPara: number, dstCharOffset: number, dstCellPathJson: string,
                          horzOffset: number, vertOffset: number): { ok: boolean; sec: number; paraIdx: number; controlIdx: number; cellPath: CellPathLike } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).relocateFloatingPicture(
      srcSec, srcPara, srcCellPathJson, srcControl, dstSec, dstPara, dstCharOffset, dstCellPathJson,
      horzOffset, vertOffset));
  }

  /** 띄운 그림·표를 다른 문단으로 옮겨 붙인다. 인수와 반환은 `relocateFloatingPicture` 와 같다. */
  relocateFloatingControl(srcSec: number, srcPara: number, srcCellPathJson: string, srcControl: number,
                          dstSec: number, dstPara: number, dstCharOffset: number, dstCellPathJson: string,
                          horzOffset: number, vertOffset: number): { ok: boolean; sec: number; paraIdx: number; controlIdx: number; cellPath: CellPathLike } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).relocateFloatingControl(
      srcSec, srcPara, srcCellPathJson, srcControl, dstSec, dstPara, dstCharOffset, dstCellPathJson,
      horzOffset, vertOffset));
  }

  /**
   * 표 셀 안 문단에 그림을 넣는다 — 서명·도장처럼 셀과 함께 움직여야 하는 그림.
   * insertPicture 의 셀 분기(표 밖 본문 문단에 띄움)와 달리 cellPath 가 가리키는
   * 셀 문단의 컨트롤이 된다(가로 기준 단, 세로 기준 문단). offset 은 그 기준의 HU(음수 허용).
   * 반환 controlIdx 는 셀 문단 안 번호 — 속성은 setCellPicturePropertiesByPath 로 바꾼다.
   */
  insertPictureInCell(sec: number, paraIdx: number, charOffset: number,
                      cellPathJson: string,
                      imageData: Uint8Array, width: number, height: number,
                      naturalWidthPx: number, naturalHeightPx: number,
                      extension: string, description: string = '',
                      offsetXHu?: number, offsetYHu?: number): { ok: boolean; paraIdx: number; controlIdx: number; logicalOffset?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).insertPictureInCell(
      sec, paraIdx, charOffset, cellPathJson, imageData,
      width, height, naturalWidthPx, naturalHeightPx, extension, description,
      offsetXHu, offsetYHu,
    ));
  }

  /**
   * [Task #2230] 기존 Picture 컨트롤에 이미지를 지정한다 — 그림 미지정
   * placeholder(missing image 컨트롤)의 편집 뷰 그림 삽입.
   * 개체 틀 크기는 유지된다 (한컴 placeholder 는 틀에 그림을 맞춤).
   * cellPathJson 규약은 insertPicture 와 동일 (빈 문자열/"[]" = 본문).
   */
  assignPictureImage(sec: number, parentParaIdx: number, cellPathJson: string,
                     controlIdx: number, imageData: Uint8Array,
                     naturalWidthPx: number, naturalHeightPx: number,
                     extension: string): { ok: boolean; binDataId: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).assignPictureImage(
      sec, parentParaIdx, cellPathJson, controlIdx, imageData,
      naturalWidthPx, naturalHeightPx, extension,
    ));
  }

  // ── 그림 속성 API ─────────────────────────────────────
  getPageControlLayout(pageNum: number): { controls: import('./types').ControlLayoutItem[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.screenQueryCache.controls(this.doc, pageNum);
  }

  getPictureProperties(sec: number, para: number, ci: number): import('./types').PictureProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getPictureProperties(sec, para, ci));
  }

  /** [Task #825] 머리말/꼬리말 안 그림 속성 조회. */
  getHeaderFooterPictureProperties(
    sec: number,
    outerPara: number,
    outerCtrl: number,
    innerPara: number,
    innerCtrl: number,
  ): import('./types').PictureProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).getHeaderFooterPictureProperties(sec, outerPara, outerCtrl, innerPara, innerCtrl)
    );
  }

  /** [Task #825] 머리말/꼬리말 안 그림 속성 변경. */
  setHeaderFooterPictureProperties(
    sec: number,
    outerPara: number,
    outerCtrl: number,
    innerPara: number,
    innerCtrl: number,
    props: Record<string, unknown>,
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).setHeaderFooterPictureProperties(
        sec, outerPara, outerCtrl, innerPara, innerCtrl, JSON.stringify(props),
      )
    );
  }

  /** [Task #1138] 표 셀 내 Shape 속성 조회 (by_path). */
  getCellShapePropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    innerControlIdx: number,
  ): import('./types').ShapeProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).getCellShapePropertiesByPath(
        sec, parentPara, JSON.stringify(cellPath), innerControlIdx,
      )
    );
  }

  /** [Task #1151 v4] 표 셀 내 Picture 속성 조회 (by_path). Shape 패턴 정합. */
  getCellPicturePropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    innerControlIdx: number,
  ): import('./types').PictureProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).getCellPicturePropertiesByPath(
        sec, parentPara, JSON.stringify(cellPath), innerControlIdx,
      )
    );
  }

  /** [Task #1138] 표 셀 내 Shape 속성 변경 (by_path). */
  setCellShapePropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    innerControlIdx: number,
    props: Record<string, unknown>,
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).setCellShapePropertiesByPath(
        sec, parentPara, JSON.stringify(cellPath), innerControlIdx, JSON.stringify(props),
      )
    );
  }

  setPictureProperties(sec: number, para: number, ci: number, props: Record<string, unknown>): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setPictureProperties(sec, para, ci, JSON.stringify(props)));
  }

  /** [Task #1151 v4] 표 셀 내 Picture 속성 변경 (by_path). Shape 패턴 정합. */
  setCellPicturePropertiesByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    innerControlIdx: number,
    props: Record<string, unknown>,
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).setCellPicturePropertiesByPath(
        sec, parentPara, JSON.stringify(cellPath), innerControlIdx, JSON.stringify(props),
      )
    );
  }

  // ── 차트 데이터 API (#4694) ───────────────────────────
  /** [#4694] 문서의 모든 차트를 문서 순서로 열거한다 — matchChartRef 의 입력. */
  listCharts(): import('./chart-data-target').ChartRefJson[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).listCharts());
  }

  /** [#4694] 본문 직속 차트 데이터 조회 (3인자). 컨테이너 안 차트는 ByIndex 를 쓴다. */
  getChartData(sec: number, para: number, ci: number): import('./chart-data-target').ChartDataResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getChartData(sec, para, ci));
  }

  /** [#4694] 문서 순번(0-based)으로 차트 데이터 조회 — 정본 주소. */
  getChartDataByIndex(index: number): import('./chart-data-target').ChartDataResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getChartDataByIndex(index));
  }

  /** [#4694] 본문 직속 차트 데이터 변경 (3인자). */
  setChartData(
    sec: number,
    para: number,
    ci: number,
    edits: import('./chart-data-target').ChartEditsInput,
  ): import('./chart-data-target').SetChartDataResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).setChartData(sec, para, ci, JSON.stringify(edits)));
  }

  /** [#4694] 문서 순번(0-based)으로 차트 데이터 변경 — 정본 주소. */
  setChartDataByIndex(
    index: number,
    edits: import('./chart-data-target').ChartEditsInput,
  ): import('./chart-data-target').SetChartDataResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).setChartDataByIndex(index, JSON.stringify(edits)));
  }

  // ── 수식 속성 API ─────────────────────────────────────
  getEquationProperties(sec: number, para: number, ci: number, cellIdx?: number, cellParaIdx?: number): import('./types').EquationProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getEquationProperties(sec, para, ci, cellIdx ?? -1, cellParaIdx ?? -1));
  }

  getNoteEquationProperties(noteRef: import('./types').NoteControlRef): import('./types').EquationProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getNoteEquationProperties(
      noteRef.kind,
      noteRef.sectionIdx,
      noteRef.paraIdx,
      noteRef.controlIdx,
      noteRef.noteParaIdx,
      noteRef.innerControlIdx,
    ));
  }

  setEquationProperties(sec: number, para: number, ci: number, cellIdx: number | undefined, cellParaIdx: number | undefined, props: Record<string, unknown>): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setEquationProperties(sec, para, ci, cellIdx ?? -1, cellParaIdx ?? -1, JSON.stringify(props)));
  }

  setNoteEquationProperties(noteRef: import('./types').NoteControlRef, props: Record<string, unknown>): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).setNoteEquationProperties(
      noteRef.kind,
      noteRef.sectionIdx,
      noteRef.paraIdx,
      noteRef.controlIdx,
      noteRef.noteParaIdx,
      noteRef.innerControlIdx,
      JSON.stringify(props),
    ));
  }

  renderEquationPreview(script: string, fontSizeHwpunit: number, color: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.renderEquationPreview(script, fontSizeHwpunit, color);
  }

  deletePictureControl(sec: number, para: number, ci: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.deletePictureControl(sec, para, ci));
  }

  /** [Task #1171 / PR #1254] 표 셀/글상자 내부 Picture 삭제 (by_path). */
  deleteCellPictureControlByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    innerControlIdx: number,
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(
      (this.doc as any).deleteCellPictureControlByPath(
        sec, parentPara, JSON.stringify(cellPath), innerControlIdx,
      )
    );
  }

  /** 표 셀·글상자 안의 도형을 전체 소유 경로로 삭제한다. */
  deleteCellShapeControlByPath(
    sec: number,
    parentPara: number,
    cellPath: CellPathLike,
    innerControlIdx: number,
  ): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).deleteCellShapeControlByPath(
      sec, parentPara, JSON.stringify(cellPath), innerControlIdx,
    ));
  }

  createShapeControl(params: Record<string, unknown>): { ok: boolean; paraIdx: number; controlIdx: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.createShapeControl(JSON.stringify(params)));
  }

  getShapeProperties(sec: number, para: number, ci: number): import('./types').ShapeProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getShapeProperties(sec, para, ci));
  }

  getShapeText(sec: number, para: number, ci: number): { ok: boolean; text: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getShapeText(sec, para, ci));
  }

  setShapeProperties(sec: number, para: number, ci: number, props: Record<string, unknown>): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setShapeProperties(sec, para, ci, JSON.stringify(props)));
  }

  deleteShapeControl(sec: number, para: number, ci: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.deleteShapeControl(sec, para, ci));
  }

  deleteEquationControl(sec: number, para: number, ci: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.deleteEquationControl(sec, para, ci));
  }

  changeShapeZOrder(
    sec: number,
    para: number,
    ci: number,
    operation: string,
  ): { ok: boolean; zOrder?: number; moves?: { ppi: number; ci: number; before: number; after: number; kind?: 'equation' }[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.changeShapeZOrder(sec, para, ci, operation));
  }

  /** [#5769 후속] z 순서 절대 대입 — SetZOrderCommand 의 undo/redo 가 쓴다. */
  applyShapeZOrderPairs(sec: number, pairsJson: string): { ok: boolean; applied?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).applyShapeZOrderPairs(sec, pairsJson));
  }

  /**
   * [#5769 후속1] changeShapeZOrder 가 moves 응답과 절대 대입 쌍을 지원하는가.
   * 구버전 wasm 과 짝이 어긋난 조합을 뮤테이션 **전에** 가린다 — 적용 뒤에
   * 알아채면 실제 변이의 undo 기록을 잃는다(gpt 3차 리뷰).
   */
  hasShapeZOrderInverse(): boolean {
    const doc = this.doc as unknown as Record<string, unknown> | null;
    return typeof doc?.applyShapeZOrderPairs === 'function';
  }

  groupShapes(sec: number, targets: { paraIdx: number; controlIdx: number }[]): { ok: boolean; paraIdx: number; controlIdx: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const json = JSON.stringify({ sectionIdx: sec, targets });
    return JSON.parse((this.doc as any).groupShapes(json));
  }

  insertEquation(sec: number, para: number, charOffset: number, script: string, fontSizeHwpunit: number, color: number): { ok: boolean; paraIdx: number; controlIdx: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).insertEquation(sec, para, charOffset, script, fontSizeHwpunit, color));
  }

  promoteOleEquation(sec: number, para: number, ci: number): { ok: boolean; paraIdx: number; controlIdx: number; script: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).promoteOleEquation(sec, para, ci));
  }

  insertFootnote(sec: number, para: number, charOffset: number): { ok: boolean; paraIdx: number; controlIdx: number; footnoteNumber: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).insertFootnote(sec, para, charOffset));
  }

  insertEndnote(sec: number, para: number, charOffset: number): { ok: boolean; paraIdx: number; controlIdx: number; endnoteNumber: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).insertEndnote(sec, para, charOffset));
  }

  getEndnoteShape(sec: number): EndnoteShapeSettings {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getEndnoteShape(sec));
  }

  applyEndnoteShape(sec: number, settings: EndnoteShapeSettings): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).applyEndnoteShape(sec, JSON.stringify(settings)));
  }

  getFootnoteInfo(sec: number, para: number, controlIdx: number): { ok: boolean; paraCount: number; totalTextLen: number; number: number; texts: string[] } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getFootnoteInfo(sec, para, controlIdx));
  }

  getFootnoteAtCursor(sec: number, para: number, charOffset: number, direction: 'backward' | 'forward'): FootnoteAtCursorResult {
    if (!this.doc) return { hit: false };
    const getter = (this.doc as any).getFootnoteAtCursor;
    if (typeof getter !== 'function') return { hit: false };
    return JSON.parse(getter.call(this.doc, sec, para, charOffset, direction));
  }

  deleteFootnote(sec: number, para: number, controlIdx: number): DeleteFootnoteResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).deleteFootnote(sec, para, controlIdx));
  }

  insertTextInFootnote(sec: number, para: number, controlIdx: number, fnParaIdx: number, charOffset: number, text: string): { ok: boolean; charOffset: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).insertTextInFootnote(sec, para, controlIdx, fnParaIdx, charOffset, text));
  }

  deleteTextInFootnote(sec: number, para: number, controlIdx: number, fnParaIdx: number, charOffset: number, count: number): { ok: boolean; charOffset: number; deletedText: string; restoreText?: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).deleteTextInFootnote(sec, para, controlIdx, fnParaIdx, charOffset, count));
  }

  splitParagraphInFootnote(sec: number, para: number, controlIdx: number, fnParaIdx: number, charOffset: number, removedParaMeta?: RemovedParaMeta): { ok: boolean; fnParaIndex: number; charOffset: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).splitParagraphInFootnote(sec, para, controlIdx, fnParaIdx, charOffset, serializeParaMeta(removedParaMeta)));
  }

  mergeParagraphInFootnote(sec: number, para: number, controlIdx: number, fnParaIdx: number): { ok: boolean; fnParaIndex: number; charOffset: number; removedParaMeta: RemovedParaMeta } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).mergeParagraphInFootnote(sec, para, controlIdx, fnParaIdx));
  }

  getPageFootnoteInfo(pageNum: number, footnoteIndex: number): { ok: boolean; sectionIdx: number; paraIdx: number; controlIdx: number; sourceType: string } | null {
    if (!this.doc) return null;
    try {
      return JSON.parse((this.doc as any).getPageFootnoteInfo(pageNum, footnoteIndex));
    } catch { return null; }
  }

  pageHasFootnoteFootholds(pageNum: number): boolean {
    if (!this.doc) return false;
    return (this.doc as any).pageHasFootnoteFootholds(pageNum);
  }

  hitTestFootnote(pageNum: number, x: number, y: number): { hit: boolean; footnoteIndex?: number } {
    if (!this.doc) return { hit: false };
    return JSON.parse((this.doc as any).hitTestFootnote(pageNum, x, y));
  }

  hitTestInFootnote(pageNum: number, x: number, y: number): { hit: boolean; fnParaIndex?: number; charOffset?: number; footnoteIndex?: number; cursorRect?: { pageIndex: number; x: number; y: number; height: number } } {
    if (!this.doc) return { hit: false };
    return JSON.parse((this.doc as any).hitTestInFootnote(pageNum, x, y));
  }

  getCursorRectInFootnote(pageNum: number, footnoteIndex: number, fnParaIdx: number, charOffset: number): { pageIndex: number; x: number; y: number; height: number } | null {
    if (!this.doc) return null;
    try {
      return JSON.parse((this.doc as any).getCursorRectInFootnote(pageNum, footnoteIndex, fnParaIdx, charOffset));
    } catch { return null; }
  }

  getNoteEditInfo(sec: number, para: number, controlIdx: number): NoteEditInfo | null {
    if (!this.doc) return null;
    try {
      return JSON.parse((this.doc as any).getNoteEditInfo(sec, para, controlIdx));
    } catch { return null; }
  }

  getCursorRectInNote(sec: number, para: number, controlIdx: number, noteParaIdx: number, charOffset: number): CursorRect | null {
    if (!this.doc) return null;
    try {
      return JSON.parse((this.doc as any).getCursorRectInNote(sec, para, controlIdx, noteParaIdx, charOffset));
    } catch { return null; }
  }

  getParaPropertiesInFootnote(sec: number, para: number, controlIdx: number, fnParaIdx: number): ParaProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getParaPropertiesInFootnote(sec, para, controlIdx, fnParaIdx));
  }

  applyParaFormatInFootnote(sec: number, para: number, controlIdx: number, fnParaIdx: number, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).applyParaFormatInFootnote(sec, para, controlIdx, fnParaIdx, propsJson);
  }

  moveLineEndpoint(sec: number, para: number, ci: number, sx: number, sy: number, ex: number, ey: number): void {
    if (!this.doc) return;
    (this.doc as any).moveLineEndpoint(sec, para, ci, sx, sy, ex, ey);
  }

  moveConnectorMidpoint(sec: number, para: number, ci: number, dx: number, dy: number, path?: CellPathLike): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (path?.length) {
      this.doc.moveConnectorMidpointByPath(sec, para, JSON.stringify(path), ci, dx, dy);
    } else {
      this.doc.moveConnectorMidpoint(sec, para, ci, dx, dy);
    }
  }

  /** 본문 개체와 실제로 바뀐 연결선의 이동을 기존 변환 저널에 한 번에 기록한다. */
  moveConnectedObject(sec: number, para: number, ci: number, x: number, y: number, picture: boolean): number | undefined {
    const doc = this.doc as any;
    if (!doc || typeof doc.moveConnectedObject !== 'function') return undefined;
    // 그림의 음수 오프셋은 유효하다. 형식별 범위 밖은 기존 setter의 검사를 거친다.
    const min = picture ? -0x8000_0000 : 0;
    const max = picture ? 0x7fff_ffff : 0xffff_ffff;
    if (!Number.isInteger(x) || !Number.isInteger(y) || x < min || y < min || x > max || y > max) return undefined;
    return doc.moveConnectedObject(sec, para, ci, x, y);
  }

  updateConnectorsInSection(sec: number): void {
    if (!this.doc) return;
    (this.doc as any).updateConnectorsInSection(sec);
  }

  ungroupShape(sec: number, para: number, ci: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).ungroupShape(sec, para, ci));
  }

  moveVertical(
    sec: number, para: number, charOffset: number,
    delta: number, preferredX: number,
    parentPara: number, controlIdx: number,
    cellIdx: number, cellParaIdx: number,
  ): MoveVerticalResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.moveVertical(
      sec, para, charOffset, delta, preferredX,
      parentPara, controlIdx, cellIdx, cellParaIdx,
    ));
  }

  // ─── 경로 기반 중첩 표 API ─────────────────────────────

  getCursorRectByPath(sec: number, parentPara: number, pathJson: string, charOffset: number): CursorRect {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCursorRectByPath(sec, parentPara, pathJson, charOffset));
  }

  /** [#2021] 경로 기반 커서 좌표 + 페이지 힌트 — 직전 캐럿 페이지를 넘기면 해당
   *  페이지(±1)를 먼저 탐색해 거대 표 문서의 선형 페이지 재빌드를 피한다.
   *  힌트가 틀려도 전체 탐색 fallback으로 좌표는 동일하다. */
  getCursorRectByPathNear(
    sec: number, parentPara: number, pathJson: string, charOffset: number, hintPage: number,
  ): CursorRect {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (typeof this.doc.getCursorRectByPathNear !== 'function') {
      // 구버전 wasm 폴백
      return JSON.parse(this.doc.getCursorRectByPath(sec, parentPara, pathJson, charOffset));
    }
    return JSON.parse(
      this.doc.getCursorRectByPathNear(sec, parentPara, pathJson, charOffset, hintPage),
    );
  }

  getCellInfoByPath(sec: number, parentPara: number, pathJson: string): CellInfo {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCellInfoByPath(sec, parentPara, pathJson));
  }

  getTableDimensionsByPath(sec: number, parentPara: number, pathJson: string): TableDimensions {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTableDimensionsByPath(sec, parentPara, pathJson));
  }

  getTableCellBboxesByPath(sec: number, parentPara: number, pathJson: string): CellBbox[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getTableCellBboxesByPath(sec, parentPara, pathJson));
  }

  moveVerticalByPath(
    sec: number, parentPara: number, pathJson: string,
    charOffset: number, delta: number, preferredX: number,
  ): MoveVerticalResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.moveVerticalByPath(
      sec, parentPara, pathJson, charOffset, delta, preferredX,
    ));
  }

  // ─── Selection API ──────────────────────────────────────

  getSelectionRects(sec: number, startPara: number, startOffset: number, endPara: number, endOffset: number): SelectionRect[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getSelectionRects(sec, startPara, startOffset, endPara, endOffset));
  }

  getSelectionRectsInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, startCellPara: number, startOffset: number, endCellPara: number, endOffset: number, pageHints?: SelectionPageHints): SelectionRect[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return getSelectionRectsInCellWithPageHints(
      this.doc as unknown as CellSelectionRectDocument,
      {
        sectionIdx: sec,
        parentParaIdx: parentPara,
        controlIdx,
        cellIdx,
        startCellParaIdx: startCellPara,
        startCharOffset: startOffset,
        endCellParaIdx: endCellPara,
        endCharOffset: endOffset,
      },
      pageHints,
    );
  }

  getSelectionRectsInCellByPath(sec: number, parentPara: number, path: string, startCellPara: number, startOffset: number, endCellPara: number, endOffset: number, pageHints?: SelectionPageHints): SelectionRect[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return getSelectionRectsInCellByPathWithPageHints(
      this.doc as unknown as PathCellSelectionRectDocument,
      {
        sectionIdx: sec,
        parentParaIdx: parentPara,
        path,
        startCellParaIdx: startCellPara,
        startCharOffset: startOffset,
        endCellParaIdx: endCellPara,
        endCharOffset: endOffset,
      },
      pageHints,
    );
  }

  getSelectionRectsInFootnote(pageNum: number, footnoteIndex: number, startFnPara: number, startOffset: number, endFnPara: number, endOffset: number): SelectionRect[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getSelectionRectsInFootnote(pageNum, footnoteIndex, startFnPara, startOffset, endFnPara, endOffset));
  }

  deleteRange(sec: number, startPara: number, startOffset: number, endPara: number, endOffset: number, atCaret = false): { ok: boolean; paraIdx: number; charOffset: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret && this.bodyRangeHasInlineCaretSlots(sec, startPara, endPara)) return JSON.parse(this.doc.deleteRangeLogical(sec, startPara, startOffset, endPara, endOffset));
    return JSON.parse(this.doc.deleteRange(sec, startPara, startOffset, endPara, endOffset));
  }

  deleteRangeInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, startCellPara: number, startOffset: number, endCellPara: number, endOffset: number): { ok: boolean; paraIdx: number; charOffset: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.deleteRangeInCell(sec, parentPara, controlIdx, cellIdx, startCellPara, startOffset, endCellPara, endOffset));
  }

  // ─── 클립보드 API ──────────────────────────────────────

  private markLogicalCopy(result: string): string {
    return JSON.stringify({ ...JSON.parse(result), logicalSelection: true });
  }

  getClipboardHtml(): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getClipboardHtml();
  }

  copyTableCellRangeByPath(sec: number, para: number, pathJson: string,
    startRow: number, startCol: number, endRow: number, endCol: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).copyTableCellRangeByPath(sec, para, pathJson, startRow, startCol, endRow, endCol);
  }

  copySelection(sec: number, startPara: number, startOffset: number, endPara: number, endOffset: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret && this.bodyRangeHasInlineCaretSlots(sec, startPara, endPara)) return this.markLogicalCopy(this.doc.copySelectionLogical(sec, startPara, startOffset, endPara, endOffset));
    return this.doc.copySelection(sec, startPara, startOffset, endPara, endOffset);
  }

  copySelectionInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, startCellPara: number, startOffset: number, endCellPara: number, endOffset: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const path = JSON.stringify([{ controlIndex: controlIdx, cellIndex: cellIdx, cellParaIndex: startCellPara }]);
    if (atCaret && this.cellRangeHasInlineCaretSlots(sec, parentPara, path, startCellPara, endCellPara)) {
      return this.markLogicalCopy(this.doc.copySelectionInCellByPathLogical(sec, parentPara, path, startCellPara, startOffset, endCellPara, endOffset));
    }
    return this.doc.copySelectionInCell(sec, parentPara, controlIdx, cellIdx, startCellPara, startOffset, endCellPara, endOffset);
  }

  copySelectionInCellByPath(sec: number, parentPara: number, pathJson: string, startCellPara: number, startOffset: number, endCellPara: number, endOffset: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret && this.cellRangeHasInlineCaretSlots(sec, parentPara, pathJson, startCellPara, endCellPara)) return this.markLogicalCopy(this.doc.copySelectionInCellByPathLogical(sec, parentPara, pathJson, startCellPara, startOffset, endCellPara, endOffset));
    return (this.doc as any).copySelectionInCellByPath(sec, parentPara, pathJson, startCellPara, startOffset, endCellPara, endOffset);
  }

  pasteInternal(sec: number, para: number, charOffset: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret && this.bodyRangeHasInlineCaretSlots(sec, para, para)) return this.doc.pasteInternalLogical(sec, para, charOffset);
    return this.doc.pasteInternal(sec, para, charOffset);
  }

  pasteInternalInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const path = this.cellCaretPathIfInline(sec, parentPara, controlIdx, cellIdx, cellParaIdx, atCaret);
    if (path) return this.doc.pasteInternalInCellByPathLogical(sec, parentPara, path, charOffset);
    return this.doc.pasteInternalInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset);
  }

  pasteInternalInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, atCaret = false): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    if (atCaret && this.cellHasInlineCaretSlots(sec, parentPara, pathJson)) return this.doc.pasteInternalInCellByPathLogical(sec, parentPara, pathJson, charOffset);
    return (this.doc as any).pasteInternalInCellByPath(sec, parentPara, pathJson, charOffset);
  }

  hasInternalClipboard(): boolean {
    if (!this.doc) return false;
    return this.doc.hasInternalClipboard();
  }

  getClipboardText(): string {
    if (!this.doc) return '';
    return this.doc.getClipboardText();
  }

  // [Task #1161] cellPathJson: 셀/글상자 안 picture 복사 시 다단계 경로
  // (`[{controlIndex,cellIndex,cellParaIndex},...]`). 빈 문자열이면 본문.
  copyControl(sec: number, para: number, ci: number, cellPathJson = ''): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.copyControl(sec, para, cellPathJson, ci);
  }

  exportControlHtml(sec: number, para: number, ci: number, cellPathJson = ''): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.exportControlHtml(sec, para, cellPathJson, ci);
  }

  getControlImageData(sec: number, para: number, ci: number, cellPathJson = ''): Uint8Array {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getControlImageData(sec, para, cellPathJson, ci);
  }

  getControlImageMime(sec: number, para: number, ci: number, cellPathJson = ''): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getControlImageMime(sec, para, cellPathJson, ci);
  }

  clipboardHasControl(): boolean {
    if (!this.doc) return false;
    return this.doc.clipboardHasControl();
  }

  pasteControl(sec: number, para: number, charOffset: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.pasteControl(sec, para, charOffset);
  }

  exportSelectionHtml(sec: number, startPara: number, startOffset: number, endPara: number, endOffset: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.exportSelectionHtml(sec, startPara, startOffset, endPara, endOffset);
  }

  exportSelectionInCellHtml(sec: number, parentPara: number, controlIdx: number, cellIdx: number, startCellPara: number, startOffset: number, endCellPara: number, endOffset: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.exportSelectionInCellHtml(sec, parentPara, controlIdx, cellIdx, startCellPara, startOffset, endCellPara, endOffset);
  }

  exportSelectionInCellHtmlByPath(sec: number, parentPara: number, pathJson: string, startCellPara: number, startOffset: number, endCellPara: number, endOffset: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).exportSelectionInCellHtmlByPath(sec, parentPara, pathJson, startCellPara, startOffset, endCellPara, endOffset);
  }

  /**
   * 한글 클립보드 문서모델(hwpjson) 붙여넣기.
   *
   * HTML 에는 글꼴 등록·문단모양 정의·쪽 설정이 없어 원본 조판이 재현되지 않는다.
   * 한글이 클립보드 주석에 함께 싣는 문서 모델을 코어가 HWPX 로 옮겨 붙인다.
   * 코어가 이 진입점을 갖고 있지 않은 옛 wasm 에서도 죽지 않도록 존재를 확인한다.
   */
  pasteHwpJson(sec: number, para: number, charOffset: number, json: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const fn = (this.doc as any).pasteHwpJson;
    if (typeof fn !== 'function') return '{"ok":false,"error":"pasteHwpJson 미지원"}';
    return fn.call(this.doc, sec, para, charOffset, json);
  }

  /** 한글 클립보드 문서모델을 표 칸의 캐럿에 붙인다. 표 하나뿐이면 문서를 바꾸지 않고 `ok:false`. */
  pasteHwpJsonInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, json: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.pasteHwpJsonInCellByPath(sec, parentPara, pathJson, charOffset, json);
  }

  pasteHtml(sec: number, para: number, charOffset: number, html: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.pasteHtml(sec, para, charOffset, html);
  }

  pasteHtmlInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number, html: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.pasteHtmlInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset, html);
  }

  pasteHtmlInCellByPath(sec: number, parentPara: number, pathJson: string, charOffset: number, html: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).pasteHtmlInCellByPath(sec, parentPara, pathJson, charOffset, html);
  }

  // ─── CharShape (서식) API ──────────────────────────────

  getCharPropertiesAt(sec: number, para: number, charOffset: number): CharProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCharPropertiesAt(sec, para, charOffset));
  }

  getCellCharPropertiesAt(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, charOffset: number): CharProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCellCharPropertiesAt(sec, parentPara, controlIdx, cellIdx, cellParaIdx, charOffset));
  }

  /** getCellCharPropertiesAt 의 cellPath 변형 — 중첩 셀의 charShapeId 조회. */
  getCellCharPropertiesAtByPath(sec: number, parentPara: number, pathJson: string, charOffset: number): CharProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getCellCharPropertiesAtByPath(sec, parentPara, pathJson, charOffset));
  }

  applyCharFormat(sec: number, para: number, startOffset: number, endOffset: number, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.applyCharFormat(sec, para, startOffset, endOffset, propsJson);
  }

  getCharShapeRuns(sec: number, para: number, start: number, end: number): CharShapeRun[] {
    return parseCharShapeRuns(requireCharShapeRunsDocument(this.doc).getCharShapeRuns(sec, para, start, end), start, end);
  }

  setCharShapeRuns(sec: number, para: number, start: number, end: number, runs: CharShapeRun[]): string {
    const doc = requireCharShapeRunsDocument(this.doc);
    const json = JSON.stringify(validateCharShapeRuns(runs, start, end));
    return doc.setCharShapeRuns(sec, para, start, end, json);
  }

  getCharShapeRunsInCellByPath(sec: number, para: number, path: string, start: number, end: number): CharShapeRun[] {
    return parseCharShapeRuns(requireCharShapeRunsDocument(this.doc).getCharShapeRunsInCellByPath(sec, para, path, start, end), start, end);
  }

  setCharShapeRunsInCellByPath(sec: number, para: number, path: string, start: number, end: number, runs: CharShapeRun[]): string {
    const doc = requireCharShapeRunsDocument(this.doc);
    const json = JSON.stringify(validateCharShapeRuns(runs, start, end));
    return doc.setCharShapeRunsInCellByPath(sec, para, path, start, end, json);
  }

  setCharShapeId(sec: number, para: number, startOffset: number, endOffset: number, charShapeId: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).setCharShapeId(sec, para, startOffset, endOffset, charShapeId);
  }

  applyCharFormatInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, startOffset: number, endOffset: number, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.applyCharFormatInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, startOffset, endOffset, propsJson);
  }

  /** applyCharFormatInCell 의 cellPath 변형 — 중첩 셀 선택에 서식을 적용한다. */
  applyCharFormatInCellByPath(sec: number, parentPara: number, pathJson: string, startOffset: number, endOffset: number, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).applyCharFormatInCellByPath(sec, parentPara, pathJson, startOffset, endOffset, propsJson);
  }

  setCharShapeIdInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, startOffset: number, endOffset: number, charShapeId: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).setCharShapeIdInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, startOffset, endOffset, charShapeId);
  }

  /** setCharShapeIdInCell 의 cellPath 변형 — 중첩 셀 서식 undo 복원. */
  setCharShapeIdInCellByPath(sec: number, parentPara: number, pathJson: string, startOffset: number, endOffset: number, charShapeId: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).setCharShapeIdInCellByPath(sec, parentPara, pathJson, startOffset, endOffset, charShapeId);
  }

  findOrCreateFontId(name: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.findOrCreateFontId(name);
  }

  findOrCreateFontIdForLang(lang: number, name: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).findOrCreateFontIdForLang(lang, name) as number;
  }

  resolveFontSlotIds(families: readonly (string | null)[]): (number | null)[] | null {
    const ids = families.map((name, slot) => name === null ? null : this.findOrCreateFontIdForLang(slot, name));
    return ids.length === 7 && ids.every(id => id === null || id >= 0) ? ids : null;
  }

  // ─── 문단 서식 API ──────────────────────────────────────

  /** 구 WASM의 문단 조회값은 raw를 px로 바꾼 뒤 반올림한다. 단위 비트는
   * 한글컨트롤의 원본 ParameterSet에서 읽고, 공개 조회 필드는 그대로 보존한다. */
  private withLegacyParaSpacing(props: ParaProperties, listId: number, para: number): ParaProperties {
    const doc = this.doc;
    if (!doc || typeof doc.getParaShapeSet !== 'function') return props;
    const { LeftMargin, RightMargin, Indentation, PrevSpacing, NextSpacing } =
      JSON.parse(doc.getParaShapeSet(listId, para));
    if (!Number.isInteger(PrevSpacing) || !Number.isInteger(NextSpacing)) return props;
    const usesChar = [LeftMargin, RightMargin, Indentation, PrevSpacing, NextSpacing]
      .some(raw => Number.isInteger(raw) && raw % 2 !== 0);
    const base = usesChar ? JSON.parse(doc.getStyleDetail(0)).charProps?.fontSize : undefined;
    const charUnit = (base > 0 ? base : 1000) / 200;
    const toPx = (raw: number) => {
      const hu = raw % 2 === 0 ? raw / 2 : (raw - 1) / 2 * charUnit;
      return hu / 75;
    };
    const lengths = {
      ...props,
      spacingBeforeRaw: PrevSpacing,
      spacingAfterRaw: NextSpacing,
      spacingBeforePx: toPx(PrevSpacing),
      spacingAfterPx: toPx(NextSpacing),
    };
    if ([LeftMargin, RightMargin, Indentation].every(Number.isInteger)) {
      lengths.marginLeftRaw = LeftMargin;
      lengths.marginRightRaw = RightMargin;
      lengths.indentRaw = Indentation;
      lengths.marginLeftPx = toPx(LeftMargin) + (this._loadedHwp3 ? Math.min(toPx(Indentation), 0) : 0);
      lengths.marginRightPx = toPx(RightMargin);
      lengths.indentPx = toPx(Indentation);
    }
    return lengths;
  }

  getParaPropertiesAt(sec: number, para: number, detail?: 'spacing'): ParaProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const props = JSON.parse(this.doc.getParaPropertiesAt(sec, para));
    if (detail !== 'spacing' || (props.spacingBeforePx !== undefined && props.indentRaw !== undefined)) return props;
    let rootPara = para;
    for (let i = 0; i < sec; i++) rootPara += this.doc.getParagraphCount(i);
    return this.withLegacyParaSpacing(props, 0, rootPara);
  }

  private legacyCellParaSpacing(props: ParaProperties, section: number, parentPara: number, path: CellPathEntry[]): ParaProperties {
    const doc = this.doc;
    if (!doc || typeof doc.getCursorModel !== 'function') return props;
    const { lists } = JSON.parse(doc.getCursorModel()) as { lists: {
      listId: number; sectionIndex: number; hostListId: number; hostPara: number;
      controlIndex: number; cellIndex: number;
    }[] };
    let list = 0;
    let para = parentPara;
    for (const cell of path) {
      const entry = lists.find(l => l.sectionIndex === section && l.hostListId === list &&
        l.hostPara === para && l.controlIndex === cell.controlIndex && l.cellIndex === cell.cellIndex);
      if (!entry) return props;
      list = entry.listId;
      para = cell.cellParaIndex;
    }
    return this.withLegacyParaSpacing(props, list, para);
  }

  getCellParaPropertiesAt(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, detail?: 'spacing'): ParaProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const props = JSON.parse(this.doc.getCellParaPropertiesAt(sec, parentPara, controlIdx, cellIdx, cellParaIdx));
    if (detail !== 'spacing' || (props.spacingBeforePx !== undefined && props.indentRaw !== undefined)) return props;
    return this.legacyCellParaSpacing(props, sec, parentPara, [
      { controlIndex: controlIdx, cellIndex: cellIdx, cellParaIndex: cellParaIdx },
    ]);
  }

  setNumberingRestart(sec: number, para: number, mode: number, startNum: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).setNumberingRestart(sec, para, mode, startNum);
  }

  getCellParaPropertiesAtByPath(sec: number, parentPara: number, pathJson: string, detail?: 'spacing'): ParaProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const props = JSON.parse(this.doc.getCellParaPropertiesAtByPath(sec, parentPara, pathJson));
    if (detail !== 'spacing' || (props.spacingBeforePx !== undefined && props.indentRaw !== undefined)) return props;
    return this.legacyCellParaSpacing(props, sec, parentPara, JSON.parse(pathJson));
  }

  applyParaFormatInCellByPath(sec: number, parentPara: number, pathJson: string, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.applyParaFormatInCellByPath(sec, parentPara, pathJson, propsJson);
  }

  setCellParaShapeIdByPath(sec: number, parentPara: number, pathJson: string, paraShapeId: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.setCellParaShapeIdByPath(sec, parentPara, pathJson, paraShapeId);
  }

  applyParaFormat(sec: number, para: number, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.applyParaFormat(sec, para, propsJson);
  }

  setParaShapeId(sec: number, para: number, paraShapeId: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).setParaShapeId(sec, para, paraShapeId);
  }

  applyParaFormatInCell(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.applyParaFormatInCell(sec, parentPara, controlIdx, cellIdx, cellParaIdx, propsJson);
  }

  setCellParaShapeId(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, paraShapeId: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return (this.doc as any).setCellParaShapeId(sec, parentPara, controlIdx, cellIdx, cellParaIdx, paraShapeId);
  }

  /** 머리말/꼬리말 문단의 문단 속성을 조회한다 */
  getParaPropertiesInHf(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number): ParaProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getParaPropertiesInHf(sec, isHeader, applyTo, hfParaIdx));
  }

  /** 머리말/꼬리말 문단에 문단 서식을 적용한다 */
  applyParaFormatInHf(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number, propsJson: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.applyParaFormatInHf(sec, isHeader, applyTo, hfParaIdx, propsJson);
  }

  /**
   * 머리말/꼬리말 문단에 필드 마커를 삽입한다 (1=쪽번호, 2=총쪽수, 3=파일이름).
   *
   * `charOffset`은 삽입 뒤 커서 좌표, `insertedAt`/`insertedLength`는 history가
   * 역연산할 실제 모델 텍스트 범위다. inline control 뒤 cursor처럼 둘이 다를 수 있다.
   */
  insertFieldInHf(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number, charOffset: number, fieldType: number): { ok: boolean; charOffset: number; insertedAt: number; insertedLength: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.insertFieldInHf(sec, isHeader, applyTo, hfParaIdx, charOffset, fieldType));
  }

  applyHfTemplate(sec: number, isHeader: boolean, applyTo: number, templateId: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.applyHfTemplate(sec, isHeader, applyTo, templateId));
  }

  // ─── 스타일 API ──────────────────────────────────────

  getStyleList(): Array<{ id: number; name: string; englishName: string; type: number; nextStyleId: number; paraShapeId: number; charShapeId: number }> {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getStyleList());
  }

  getStyleDetail(styleId: number): { charProps: import('./types').CharProperties; paraProps: import('./types').ParaProperties; baseStyleId?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getStyleDetail(styleId));
  }

  updateStyle(styleId: number, json: string): boolean {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (this.doc as any).updateStyle(styleId, json);
  }

  updateStyleShapes(styleId: number, charModsJson: string, paraModsJson: string): boolean {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (this.doc as any).updateStyleShapes(styleId, charModsJson, paraModsJson);
  }

  createStyle(json: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (this.doc as any).createStyle(json);
  }

  deleteStyle(styleId: number): boolean {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (this.doc as any).deleteStyle(styleId);
  }

  // ─── 번호/글머리표 API ─────────────────────────────────

  getNumberingList(): Array<{ id: number; levelFormats: string[]; startNumber: number }> {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getNumberingList());
  }

  getBulletList(): Array<{ id: number; char: string; rawCode: number }> {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getBulletList());
  }

  ensureDefaultNumbering(): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (this.doc as any).ensureDefaultNumbering();
  }

  createNumbering(json: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (this.doc as any).createNumbering(json);
  }

  ensureDefaultBullet(bulletChar: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return (this.doc as any).ensureDefaultBullet(bulletChar);
  }

  getStyleAt(sec: number, para: number): { id: number; name: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getStyleAt(sec, para));
  }

  getCellStyleAt(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number): { id: number; name: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getCellStyleAt(sec, parentPara, controlIdx, cellIdx, cellParaIdx));
  }

  /** 셀 경로(표 안의 표 칸) 문단의 스타일. 한 단계 경로는 `getCellStyleAt` 과 같다. */
  getCellStyleAtByPath(sec: number, parentPara: number, pathJson: string): { id: number; name: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).getCellStyleAtByPath(sec, parentPara, pathJson));
  }

  applyStyle(sec: number, para: number, styleId: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).applyStyle(sec, para, styleId));
  }

  applyCellStyle(sec: number, parentPara: number, controlIdx: number, cellIdx: number, cellParaIdx: number, styleId: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).applyCellStyle(sec, parentPara, controlIdx, cellIdx, cellParaIdx, styleId));
  }

  /** 셀 경로(표 안의 표 칸) 문단에 스타일을 적용한다. 한 단계 경로는 `applyCellStyle` 과 같다. */
  applyCellStyleByPath(sec: number, parentPara: number, pathJson: string, styleId: number): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    return JSON.parse((this.doc as any).applyCellStyleByPath(sec, parentPara, pathJson, styleId));
  }

  // ─── 보기 옵션 API ──────────────────────────────────

  setShowParagraphMarks(enabled: boolean): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.setShowParagraphMarks(enabled);
  }

  /** 문단부호 표시 여부 반환 */
  getShowParagraphMarks(): boolean {
    if (!this.doc) return false;
    return (this.doc as any).getShowParagraphMarks();
  }

  /** 조판부호 표시 여부 반환 */
  getShowControlCodes(): boolean {
    if (!this.doc) return false;
    return (this.doc as any).getShowControlCodes();
  }

  setShowControlCodes(enabled: boolean): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.setShowControlCodes(enabled);
  }

  getShowTransparentBorders(): boolean {
    if (!this.doc) return false;
    return this.doc.getShowTransparentBorders();
  }

  setShowTransparentBorders(enabled: boolean): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.setShowTransparentBorders(enabled);
  }

  setClipEnabled(enabled: boolean): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.setClipEnabled(enabled);
  }

  // ─── Undo/Redo 스냅샷 API ──────────────────────────

  capturePictureTransform(target: Record<string, unknown>): number {
    const doc = this.doc as any;
    if (!doc || typeof doc.capturePictureTransform !== 'function'
      || typeof doc.sealPictureTransform !== 'function'
      || typeof doc.swapPictureTransform !== 'function'
      || typeof doc.discardPictureTransform !== 'function') {
      throw new Error('그림 리사이즈 Undo를 지원하는 WASM 빌드가 필요합니다');
    }
    return doc.capturePictureTransform(JSON.stringify(target));
  }

  sealPictureTransform(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    (this.doc as any).sealPictureTransform(id);
  }

  swapPictureTransform(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    (this.doc as any).swapPictureTransform(id);
  }

  discardPictureTransform(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    (this.doc as any).discardPictureTransform(id);
  }

  saveSnapshot(): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.saveSnapshot();
  }

  restoreSnapshot(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.restoreSnapshot(id);
  }

  discardSnapshot(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.discardSnapshot(id);
  }

  /**
   * [#7002 후속] 코어의 undo 스냅샷 축출 상한. 예산의 유일한 출처다.
   *
   * 구형 WASM(내보내기 없음)에서는 `null` 을 돌려준다 — 호출부가 종전 기본값으로
   * 물러설 수 있게 한다. 상수를 studio 에 복제하지 않는 것이 이 메서드의 목적이다.
   */
  snapshotCapacity(): number | null {
    if (!this.doc) return null;
    const fn = (this.doc as any).snapshotCapacity;
    if (typeof fn !== 'function') return null;
    return fn.call(this.doc);
  }

  // ─── [#5769] 삭제 조각(fragment) API ──────────────────

  captureDeleteRange(sectionIdx: number, startPara: number, endPara: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.captureDeleteRange(sectionIdx, startPara, endPara);
  }

  restoreDeleteFragment(id: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.restoreDeleteFragment(id);
  }

  discardDeleteFragment(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.discardDeleteFragment(id);
  }

  // ─── [#5769 Stage 4] 구역 raw 저널 API ─────────────────

  captureSectionRaw(sectionIdx: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.captureSectionRaw(sectionIdx);
  }

  restoreSectionRaw(id: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.restoreSectionRaw(id);
  }

  discardSectionRaw(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.discardSectionRaw(id);
  }

  // ─── 머리말/꼬리말 API ──────────────────────────────────

  getHeaderFooter(sectionIdx: number, isHeader: boolean, applyTo: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getHeaderFooter(sectionIdx, isHeader, applyTo);
  }

  createHeaderFooter(sectionIdx: number, isHeader: boolean, applyTo: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.createHeaderFooter(sectionIdx, isHeader, applyTo);
  }

  insertTextInHeaderFooter(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number, charOffset: number, text: string): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.insertTextInHeaderFooter(sec, isHeader, applyTo, hfParaIdx, charOffset, text);
  }

  deleteTextInHeaderFooter(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number, charOffset: number, count: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.deleteTextInHeaderFooter(sec, isHeader, applyTo, hfParaIdx, charOffset, count);
  }

  splitParagraphInHeaderFooter(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number, charOffset: number, removedParaMeta?: RemovedParaMeta): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.splitParagraphInHeaderFooter(sec, isHeader, applyTo, hfParaIdx, charOffset, serializeParaMeta(removedParaMeta));
  }

  mergeParagraphInHeaderFooter(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.mergeParagraphInHeaderFooter(sec, isHeader, applyTo, hfParaIdx);
  }

  getHeaderFooterParaInfo(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.getHeaderFooterParaInfo(sec, isHeader, applyTo, hfParaIdx);
  }

  replaceRangeInHeaderFooter(
    sec: number,
    isHeader: boolean,
    applyTo: number,
    startHfParaIdx: number,
    startOffset: number,
    endHfParaIdx: number,
    endOffset: number,
    replacementText: string,
  ): { ok: boolean; hfParaIndex: number; charOffset: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.replaceRangeInHeaderFooter(
      sec,
      isHeader,
      applyTo,
      startHfParaIdx,
      startOffset,
      endHfParaIdx,
      endOffset,
      replacementText,
    ));
  }

  copySelectionInHeaderFooter(
    sec: number,
    isHeader: boolean,
    applyTo: number,
    startHfParaIdx: number,
    startOffset: number,
    endHfParaIdx: number,
    endOffset: number,
  ): { ok: boolean; text: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.copySelectionInHeaderFooter(
      sec,
      isHeader,
      applyTo,
      startHfParaIdx,
      startOffset,
      endHfParaIdx,
      endOffset,
    ));
  }

  getCharPropertiesInHeaderFooter(
    sec: number,
    isHeader: boolean,
    applyTo: number,
    hfParaIdx: number,
    charOffset: number,
  ): CharProperties {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCharPropertiesInHeaderFooter(
      sec,
      isHeader,
      applyTo,
      hfParaIdx,
      charOffset,
    ));
  }

  applyCharFormatInHeaderFooter(
    sec: number,
    isHeader: boolean,
    applyTo: number,
    startHfParaIdx: number,
    startOffset: number,
    endHfParaIdx: number,
    endOffset: number,
    propsJson: string,
  ): string {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.applyCharFormatInHeaderFooter(
      sec,
      isHeader,
      applyTo,
      startHfParaIdx,
      startOffset,
      endHfParaIdx,
      endOffset,
      propsJson,
    );
  }

  /** 구역 첫 페이지에 투영된 대표 HF 편집 표면의 캐럿 좌표를 반환한다. */
  getCursorRectInHeaderFooter(sec: number, isHeader: boolean, applyTo: number, hfParaIdx: number, charOffset: number, previewPage: number): CursorRect {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getCursorRectInHeaderFooter(sec, isHeader, applyTo, hfParaIdx, charOffset, previewPage));
  }

  getSelectionRectsInHeaderFooter(
    sec: number,
    isHeader: boolean,
    applyTo: number,
    pageNum: number,
    startHfParaIdx: number,
    startOffset: number,
    endHfParaIdx: number,
    endOffset: number,
  ): SelectionRect[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getSelectionRectsInHeaderFooter(
      sec,
      isHeader,
      applyTo,
      pageNum,
      startHfParaIdx,
      startOffset,
      endHfParaIdx,
      endOffset,
    ));
  }

  hitTestHeaderFooter(pageNum: number, x: number, y: number): { hit: boolean; isHeader?: boolean; sectionIndex?: number; applyTo?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.hitTestHeaderFooter(pageNum, x, y));
  }

  /**
   * 이 쪽에서 머리말/꼬리말을 편집할 때 대상이 되는 (구역, applyTo).
   *
   * 좌표 없이 쪽만으로 묻는다 — 히트테스트(`hitTestHeaderFooter`)가 영역 판정 뒤에 쓰는
   * 것과 같은 답이다 (Task #3206).
   */
  getHeaderFooterEditTarget(pageNum: number, isHeader: boolean): { sectionIndex: number; applyTo: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getHeaderFooterEditTarget(pageNum, isHeader));
  }

  /** HF 정의의 대표 편집 페이지. 구버전 WASM은 PageInfo를 훑어 같은 답으로 폴백한다. */
  getHeaderFooterPreviewPage(sectionIdx: number): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      getHeaderFooterPreviewPage?: (sectionIdx: number) => string;
    };
    if (typeof doc.getHeaderFooterPreviewPage === 'function') {
      const result = JSON.parse(doc.getHeaderFooterPreviewPage(sectionIdx));
      if (Number.isSafeInteger(result.pageIndex) && result.pageIndex >= 0) {
        return result.pageIndex;
      }
    }
    for (let pageIndex = 0; pageIndex < this.pageCount; pageIndex++) {
      if (this.getPageInfo(pageIndex).sectionIndex === sectionIdx) return pageIndex;
    }
    throw new Error(`구역 ${sectionIdx}의 대표 HF 편집 페이지를 찾을 수 없습니다`);
  }

  hitTestInHeaderFooter(pageNum: number, isHeader: boolean, x: number, y: number): { hit: boolean; sectionIndex?: number; applyTo?: number; paraIndex?: number; charOffset?: number; cursorRect?: { pageIndex: number; x: number; y: number; height: number } } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.hitTestInHeaderFooter(pageNum, isHeader, x, y));
  }

  hitTestInHeaderFooterTarget(
    pageNum: number,
    sectionIdx: number,
    isHeader: boolean,
    applyTo: number,
    x: number,
    y: number,
  ): { hit: boolean; sectionIndex?: number; applyTo?: number; paraIndex?: number; charOffset?: number; cursorRect?: { pageIndex: number; x: number; y: number; height: number } } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      hitTestInHeaderFooterTarget?: (
        pageNum: number,
        sectionIdx: number,
        isHeader: boolean,
        applyTo: number,
        x: number,
        y: number,
      ) => string;
    };
    if (typeof doc.hitTestInHeaderFooterTarget !== 'function') {
      return this.hitTestInHeaderFooter(pageNum, isHeader, x, y);
    }
    return JSON.parse(doc.hitTestInHeaderFooterTarget(
      pageNum,
      sectionIdx,
      isHeader,
      applyTo,
      x,
      y,
    ));
  }

  renderHeaderFooterEditPreviewToCanvas(
    pageNum: number,
    sectionIdx: number,
    isHeader: boolean,
    applyTo: number,
    canvas: HTMLCanvasElement,
    scale: number,
  ): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const doc = this.doc as unknown as {
      getHeaderFooterEditPreviewLayerTree?: (page: number, section: number, header: boolean, apply: number) => string;
      renderHeaderFooterEditPreviewToCanvas?: (
        pageNum: number,
        sectionIdx: number,
        isHeader: boolean,
        applyTo: number,
        canvas: HTMLCanvasElement,
        scale: number,
      ) => void;
    };
    if (typeof doc.renderHeaderFooterEditPreviewToCanvas !== 'function') {
      throw new Error('현재 WASM은 HF 대표 편집 preview 렌더링을 지원하지 않습니다');
    }
    const previewTree = hostFontLayoutEnabled() && doc.getHeaderFooterEditPreviewLayerTree
      ? JSON.parse(doc.getHeaderFooterEditPreviewLayerTree(pageNum, sectionIdx, isHeader, applyTo)) as PageLayerTree
      : undefined;
    this.withHostPageFonts(pageNum, () => doc.renderHeaderFooterEditPreviewToCanvas!(
      pageNum,
      sectionIdx,
      isHeader,
      applyTo,
      canvas,
      scale,
    ), previewTree);
  }

  deleteHeaderFooter(sectionIdx: number, isHeader: boolean, applyTo: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.deleteHeaderFooter(sectionIdx, isHeader, applyTo);
  }

  getHeaderFooterList(currentSectionIdx: number, currentIsHeader: boolean, currentApplyTo: number): { ok: boolean; items: { sectionIdx: number; isHeader: boolean; applyTo: number; label: string }[]; currentIndex: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getHeaderFooterList(currentSectionIdx, currentIsHeader, currentApplyTo));
  }

  toggleHideHeaderFooter(pageIndex: number, isHeader: boolean): { hidden: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.toggleHideHeaderFooter(pageIndex, isHeader));
  }

  navigateHeaderFooterByPage(currentPage: number, isHeader: boolean, direction: number): { ok: boolean; pageIndex?: number; sectionIdx?: number; isHeader?: boolean; applyTo?: number } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.navigateHeaderFooterByPage(currentPage, isHeader, direction));
  }

  // ─── 필드 API (Task 230) ─────────────────────────────────

  /** 문서 내 모든 필드 목록을 반환한다. */
  getFieldList(): Array<{
    fieldId: number;
    fieldType: string;
    /** 셀 구역 이름(가상 필드)이면 true. `fieldType` 은 누름틀과 셀 필드를 가르지 못한다. */
    cellField: boolean;
    name: string;
    guide: string;
    command: string;
    value: string;
    location: { sectionIndex: number; paraIndex: number; path?: Array<any> };
    startCharIdx?: number;
    endCharIdx?: number;
    editableInForm?: boolean;
  }> {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getFieldList());
  }

  /** field_id로 필드 값을 조회한다. */
  getFieldValue(fieldId: number): { ok: boolean; value: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getFieldValue(fieldId));
  }

  /** 필드 이름으로 값을 조회한다. */
  getFieldValueByName(name: string): { ok: boolean; fieldId: number; value: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).getFieldValueByName(name));
  }

  /** field_id로 필드 값을 설정한다. */
  setFieldValue(fieldId: number, value: string): { ok: boolean; fieldId: number; oldValue: string; newValue: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).setFieldValue(fieldId, value));
  }

  /** 필드 이름으로 값을 설정한다. */
  setFieldValueByName(name: string, value: string): { ok: boolean; fieldId: number; oldValue: string; newValue: string } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse((this.doc as any).setFieldValueByName(name, value));
  }

  getHyperlinkContext(target: HyperlinkTarget): HyperlinkContext {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getHyperlinkContext(JSON.stringify(target)));
  }

  /** 문서 순서의 메모 기준 글자 위치. `getMemoList()` 의 위치 필드만 쓴다. */
  getMemoAnchors(): MemoAnchor[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getMemoList());
  }

  getMemos(): MemoInfo[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.getMemoList());
  }

  /** 조회용 위치, 이동할 범위, 본문 표시가 같은 렌더 좌표를 사용한다. */
  getMemoTarget(memo: MemoAnchor, fullRange = false): { start: DocumentPosition; end: DocumentPosition; rect: CursorRect; highlight: SelectionRect[] } | null {
    const { sectionIndex: sec, paraIndex: para, startCharIdx: start, endCharIdx: end, path } = memo;
    if (para === null || start === null || end === null) return null;
    try {
      let position: DocumentPosition = { sectionIndex: sec, paragraphIndex: para, charOffset: start };
      let endOffset = end;
      let rect: CursorRect;
      let highlight: SelectionRect[] = [];
      if (path?.length) {
        const cellPath = path.map(entry => ({
          controlIndex: entry.controlIndex,
          cellIndex: entry.type === 'cell' ? entry.cellIndex : 0,
          cellParaIndex: entry.paraIndex,
        }));
        const pathJson = JSON.stringify(cellPath);
        const cellPara = cellPath[cellPath.length - 1].cellParaIndex;
        if (start < 0 || end < start || end > this.getCellParagraphLengthByPath(sec, para, pathJson)) return null;
        position = { ...position, ...cellPath[0], paragraphIndex: cellPara, parentParaIndex: para, cellPath,
          isTextBox: path[path.length - 1].type === 'textbox' };
        if (start !== end) {
          highlight = this.getSelectionRectsInCellByPath(sec, para, pathJson, cellPara, start, cellPara, fullRange ? end : start + 1);
        }
        rect = highlight[0] ?? this.getCursorRectByPath(sec, para, pathJson, start);
      } else {
        if (start < 0 || end < start || end > Array.from(this.getHyperlinkContext({ section: sec, para, cellPath: [] }).text).length) return null;
        position.charOffset = this.textToLogicalOffset(sec, para, start);
        endOffset = this.textToLogicalOffset(sec, para, end);
        if (start !== end) {
          highlight = this.getSelectionRects(sec, para, position.charOffset, para, fullRange ? endOffset : position.charOffset + 1);
        }
        rect = highlight[0] ?? this.getCursorRect(sec, para, position.charOffset);
      }
      if (!Number.isInteger(rect.pageIndex) || rect.pageIndex < 0 || rect.pageIndex >= this.pageCount) return null;
      return { start: position, end: { ...position, charOffset: endOffset }, rect, highlight };
    } catch {
      return null;
    }
  }

  insertMemoReply(parentId: number, author: string, text: string): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    requireMemoSuccess(this.doc.insertMemoReply(parentId, JSON.stringify({ author, text })));
  }

  getMemoDisplayPage(memo: MemoInfo): number | null {
    const target = this.getMemoTarget(memo);
    return target ? target.rect.pageIndex + 1 : null;
  }

  insertMemo(target: HyperlinkTarget, start: number, end: number, author: string, text: string): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    const payload = JSON.stringify({ author, text });
    const { id } = requireMemoSuccess(target.cellPath.length
      ? this.doc.insertMemoByPath(target.section, target.para, memoTargetPath(target), start, end, payload)
      : this.doc.insertMemo(target.section, target.para, start, end, payload));
    // 범용 경로 API는 묶음 안 글상자처럼 메모 목록에서 관리할 수 없는 개체도 편집할 수 있다.
    // 목록에서 같은 위치를 확인할 수 없으면 snapshot의 실패 경로로 삽입을 되돌린다.
    const inserted = this.getMemos().find(memo => memo.id === id);
    if (!inserted?.editable || !memoAnchorMatchesTarget(inserted, target)
      || inserted.startCharIdx !== start || inserted.endCharIdx !== end) {
      throw new MemoEditError(t('dialog.memo.unsupportedTarget'));
    }
  }

  updateMemo(id: number, text: string): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    requireMemoSuccess(this.doc.setMemoText(id, text));
  }

  removeMemo(id: number): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    requireMemoSuccess(this.doc.removeMemo(id));
  }

  insertHyperlink(target: HyperlinkTarget, start: number, end: number, uri: string): number {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.insertHyperlinkEx(JSON.stringify({ target, start, end, uri }));
  }

  updateHyperlink(target: HyperlinkTarget, fieldId: number, uri: string): boolean {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.updateHyperlinkEx(JSON.stringify({ target, fieldId, uri }));
  }

  replaceHyperlinkText(target: HyperlinkTarget, fieldId: number, text: string): boolean {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.replaceHyperlinkTextEx(JSON.stringify({ target, fieldId, text }));
  }

  removeHyperlink(target: HyperlinkTarget, fieldId: number, restoreFormatting = false): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.removeHyperlinkEx(JSON.stringify({ target, fieldId, restoreFormatting }));
  }

  /** 커서 위치의 필드 범위 정보를 조회한다. */
  getFieldInfoAt(pos: DocumentPosition): FieldInfoResult {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // 중첩 표 (depth > 1): path 기반 API 사용
    if ((pos.cellPath?.length ?? 0) > 1 && pos.parentParaIndex !== undefined) {
      return JSON.parse((this.doc as any).getFieldInfoAtByPath(
        pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath), pos.charOffset,
      ));
    }
    if (pos.parentParaIndex !== undefined && pos.controlIndex !== undefined) {
      return JSON.parse((this.doc as any).getFieldInfoAtInCell(
        pos.sectionIndex, pos.parentParaIndex, pos.controlIndex,
        pos.cellIndex ?? 0, pos.cellParaIndex ?? 0, pos.charOffset,
        pos.isTextBox ?? false,
      ));
    }
    return JSON.parse((this.doc as any).getFieldInfoAt(
      pos.sectionIndex, pos.paragraphIndex, pos.charOffset,
    ));
  }

  /** 커서 위치의 누름틀 필드와 내용을 제거한다. */
  removeFieldAt(pos: DocumentPosition): { ok: boolean } {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    // 중첩 표 (depth > 1): path 기반 API 사용
    if ((pos.cellPath?.length ?? 0) > 1 && pos.parentParaIndex !== undefined) {
      return JSON.parse((this.doc as any).removeFieldAtByPath(
        pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath), pos.charOffset,
      ));
    }
    if (pos.parentParaIndex !== undefined && pos.controlIndex !== undefined) {
      return JSON.parse((this.doc as any).removeFieldAtInCell(
        pos.sectionIndex, pos.parentParaIndex, pos.controlIndex,
        pos.cellIndex ?? 0, pos.cellParaIndex ?? 0, pos.charOffset,
        pos.isTextBox ?? false,
      ));
    }
    return JSON.parse((this.doc as any).removeFieldAt(
      pos.sectionIndex, pos.paragraphIndex, pos.charOffset,
    ));
  }

  /** 활성 필드를 설정한다 (안내문 숨김용). 변경 시 true 반환. */
  setActiveField(pos: DocumentPosition): boolean {
    if (!this.doc) return false;
    // 중첩 표 (depth > 1): path 기반 API 사용
    if ((pos.cellPath?.length ?? 0) > 1 && pos.parentParaIndex !== undefined) {
      return (this.doc as any).setActiveFieldByPath(
        pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath), pos.charOffset,
      );
    }
    if (pos.parentParaIndex !== undefined && pos.controlIndex !== undefined) {
      return (this.doc as any).setActiveFieldInCell(
        pos.sectionIndex, pos.parentParaIndex, pos.controlIndex,
        pos.cellIndex ?? 0, pos.cellParaIndex ?? 0, pos.charOffset,
        pos.isTextBox ?? false,
      );
    } else {
      return (this.doc as any).setActiveField(
        pos.sectionIndex, pos.paragraphIndex, pos.charOffset,
      );
    }
  }

  /** 활성 필드를 해제한다 (안내문 다시 표시). */
  clearActiveField(): void {
    if (!this.doc) return;
    (this.doc as any).clearActiveField();
  }

  /** 누름틀 필드 속성을 조회한다. */
  getClickHereProps(fieldId: number): { ok: boolean; guide?: string; memo?: string; name?: string; editable?: boolean } {
    if (!this.doc) return { ok: false };
    return JSON.parse((this.doc as any).getClickHereProps(fieldId));
  }

  /** 누름틀 필드 속성을 수정한다. */
  updateClickHereProps(fieldId: number, guide: string, memo: string, name: string, editable: boolean): { ok: boolean } {
    if (!this.doc) return { ok: false };
    return JSON.parse((this.doc as any).updateClickHereProps(fieldId, guide, memo, name, editable));
  }

  /** 현재 커서 위치에 누름틀 필드를 삽입한다. */
  insertClickHereField(
    pos: DocumentPosition,
    guide: string,
    memo: string,
    name: string,
    editable: boolean,
  ): { ok: boolean; fieldId?: number; charOffset?: number } {
    if (!this.doc) return { ok: false };
    const doc = this.doc as any;
    if ((pos.cellPath?.length ?? 0) > 1 && pos.parentParaIndex !== undefined) {
      return JSON.parse(doc.insertClickHereFieldByPath(
        pos.sectionIndex,
        pos.parentParaIndex,
        JSON.stringify(pos.cellPath),
        pos.charOffset,
        guide,
        memo,
        name,
        editable,
      ));
    }
    if (pos.parentParaIndex !== undefined && pos.controlIndex !== undefined) {
      return JSON.parse(doc.insertClickHereFieldInCell(
        pos.sectionIndex,
        pos.parentParaIndex,
        pos.controlIndex,
        pos.cellIndex ?? 0,
        pos.cellParaIndex ?? 0,
        pos.charOffset,
        pos.isTextBox ?? false,
        guide,
        memo,
        name,
        editable,
      ));
    }
    return JSON.parse(doc.insertClickHereField(
      pos.sectionIndex,
      pos.paragraphIndex,
      pos.charOffset,
      guide,
      memo,
      name,
      editable,
    ));
  }

  // ─────────────────────────────────────────────
  // 양식 개체(Form Object) API
  // ─────────────────────────────────────────────

  /** 페이지 좌표에서 양식 개체를 찾는다. */
  getFormObjectAt(pageNum: number, x: number, y: number): import('./types').FormObjectHitResult {
    if (!this.doc || typeof (this.doc as any).getFormObjectAt !== 'function') return { found: false };
    return JSON.parse((this.doc as any).getFormObjectAt(pageNum, x, y));
  }

  /** 양식 개체 값을 조회한다. */
  getFormValue(sec: number, para: number, ci: number): import('./types').FormValueResult {
    if (!this.doc || typeof (this.doc as any).getFormValue !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).getFormValue(sec, para, ci));
  }

  /** 양식 개체 값을 설정한다. */
  setFormValue(sec: number, para: number, ci: number, valueJson: string): { ok: boolean } {
    if (!this.doc || typeof (this.doc as any).setFormValue !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).setFormValue(sec, para, ci, valueJson));
  }

  /** 셀 내부 양식 개체 값을 설정한다. */
  setFormValueInCell(sec: number, tablePara: number, tableCi: number, cellIdx: number, cellPara: number, formCi: number, valueJson: string): { ok: boolean } {
    if (!this.doc || typeof (this.doc as any).setFormValueInCell !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).setFormValueInCell(sec, tablePara, tableCi, cellIdx, cellPara, formCi, valueJson));
  }

  getFormActionContext(address: import('../../../rhwp-shared/forms/action-runtime').FormAddress): import('../../../rhwp-shared/forms/action-runtime').FormActionContext {
    if (!this.doc) throw new Error('FORM_ACTION_NO_DOCUMENT');
    return JSON.parse((this.doc as HwpDocument & { getFormActionContext(json: string): string }).getFormActionContext(JSON.stringify(address)));
  }
  applyFormActionUpdates(updates: import('../../../rhwp-shared/forms/action-runtime').FormActionPlan['updates']): void {
    if (!this.doc) throw new Error('FORM_ACTION_NO_DOCUMENT');
    (this.doc as HwpDocument & { applyFormActionUpdates(json: string): void }).applyFormActionUpdates(JSON.stringify(updates));
  }

  /** 문서의 양식 개체를 읽는 순서로 준다. */
  getFormControls(): FormControlEntry[] {
    if (!this.doc) return [];
    return JSON.parse(this.doc.getFormControls());
  }

  /** 한 쪽에 그린 양식 개체와 자리. */
  getPageFormControls(page: number): FormControlTarget[] {
    if (!this.doc || page < 0 || page >= this.pageCount) return [];
    // 영역은 첫 응답에 모두 오므로 본문은 한 문단만 받는다.
    const { regions = [] } = JSON.parse(this.doc.getPageTextRanges(page, 0, 1)) as PageText;
    return regions.flatMap(region => {
      const { anchor, form, label = '', pageBounds: [bounds] } = region;
      if (!anchor || !form || !bounds) return [];
      const { section, paragraph, cellPath } = anchor.position;
      return [{
        page, bounds, label, state: form,
        address: {
          section, para: paragraph, control: anchor.control,
          cellPath: cellPath.map(step => [step.control, step.cell, step.paragraph]),
        },
      }];
    });
  }

  /** 양식 값을 바꾸고 함께 바뀐 개체의 앞뒤 값을 준다. 바꿀 수 없는 개체면 던진다. */
  setFormControl(address: FormAddress, change: FormControlChange): FormControlDelta[] {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return JSON.parse(this.doc.setFormControl(JSON.stringify(address), JSON.stringify(change)));
  }

  applyFormControlValues(values: { address: FormAddress; change: FormControlChange }[]): void {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    this.doc.applyFormControlValues(JSON.stringify(values));
  }

  /** 설명을 적을 수 있는 그림·차트·OLE·묶음 그림을 문서 순서로 준다. */
  getDescribedObjects(): DescribedObject[] {
    if (!this.doc) return [];
    return JSON.parse(this.doc.getDescribedObjects());
  }

  /** 개체의 설명을 바꾼다. 읽을 수 없는 설명이면 던진다. */
  setObjectDescription(address: DescribedObjectAddress, text: string): boolean {
    if (!this.doc) throw new Error('문서가 로드되지 않았습니다');
    return this.doc.setObjectDescription(JSON.stringify(address), text);
  }

  /** 브라우저가 그릴 수 있는 그림. 차트처럼 미리 볼 수 없으면 null이다. */
  getObjectPreview(address: DescribedObjectAddress): Blob | null {
    const preview = this.doc?.getObjectPreview(JSON.stringify(address));
    if (!preview) return null;
    try {
      return new Blob([preview.takeBytes() as Uint8Array<ArrayBuffer>], { type: preview.mime });
    } finally {
      preview.free();
    }
  }

  /** 양식 개체 상세 정보를 반환한다. */
  getFormObjectInfo(sec: number, para: number, ci: number): import('./types').FormObjectInfoResult {
    if (!this.doc || typeof (this.doc as any).getFormObjectInfo !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).getFormObjectInfo(sec, para, ci));
  }

  // ── 검색/치환 API ──

  /**
   * [#3865] includeCells 를 켜면 표 셀 안의 일반 텍스트 매치도 돌려준다. 그 결과에는
   * cellContext 가 실리므로 호출자는 셀 좌표로 커서를 옮길 수 있어야 한다.
   * 기본값은 종전대로 본문만 — 셀 이동을 못 하는 호출자가 무회귀로 남는다.
   */
  searchText(query: string, fromSec: number, fromPara: number, fromChar: number, forward: boolean, caseSensitive: boolean, includeCells: boolean = false): import('./types').SearchResult {
    if (!this.doc || typeof (this.doc as any).searchText !== 'function') return { found: false };
    return JSON.parse((this.doc as any).searchText(query, fromSec, fromPara, fromChar, forward, caseSensitive, includeCells));
  }

  searchAllText(query: string, caseSensitive: boolean, includeCells: boolean = false): import('./types').SearchHit[] {
    if (!this.doc || typeof (this.doc as any).searchAllText !== 'function') return [];
    return JSON.parse((this.doc as any).searchAllText(query, caseSensitive, includeCells));
  }

  replaceText(sec: number, para: number, charOffset: number, length: number, newText: string): import('./types').ReplaceResult {
    if (!this.doc || typeof (this.doc as any).replaceText !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).replaceText(sec, para, charOffset, length, newText));
  }

  replaceOne(query: string, newText: string, caseSensitive: boolean): import('./types').ReplaceOneResult {
    if (!this.doc || typeof (this.doc as any).replaceOne !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).replaceOne(query, newText, caseSensitive));
  }

  replaceAll(query: string, newText: string, caseSensitive: boolean): import('./types').ReplaceAllResult {
    if (!this.doc || typeof (this.doc as any).replaceAll !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).replaceAll(query, newText, caseSensitive));
  }

  getPositionOfPage(globalPage: number): { ok: boolean; sec?: number; para?: number; charOffset?: number } {
    if (!this.doc || typeof (this.doc as any).getPositionOfPage !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).getPositionOfPage(globalPage));
  }

  getPageOfPosition(sectionIdx: number, paraIdx: number): import('./types').PageOfPositionResult {
    if (!this.doc || typeof (this.doc as any).getPageOfPosition !== 'function') return { ok: false };
    return JSON.parse((this.doc as any).getPageOfPosition(sectionIdx, paraIdx));
  }

  // ── 책갈피 API ──

  getBookmarks(): BookmarkInfo[] {
    if (!this.doc) return [];
    try {
      const json = (this.doc as any).getBookmarks();
      return typeof json === 'string' ? JSON.parse(json) : json;
    } catch { return []; }
  }

  /** 개요 문단 목록. 없으면 빈 배열이다. */
  getOutline(): OutlineEntry[] {
    if (!this.doc) return [];
    try {
      return (JSON.parse(this.doc.getOutlineNavigation()) as { outline?: OutlineEntry[] }).outline ?? [];
    } catch { return []; }
  }

  addBookmark(sec: number, para: number, charOffset: number, name: string): { ok: boolean; error?: string } {
    if (!this.doc) return { ok: false, error: '문서가 로드되지 않았습니다' };
    try {
      const json = (this.doc as any).addBookmark(sec, para, charOffset, name);
      return typeof json === 'string' ? JSON.parse(json) : json;
    } catch (e) { return { ok: false, error: String(e) }; }
  }

  deleteBookmark(sec: number, para: number, ctrlIdx: number): { ok: boolean; error?: string } {
    if (!this.doc) return { ok: false, error: '문서가 로드되지 않았습니다' };
    try {
      const json = (this.doc as any).deleteBookmark(sec, para, ctrlIdx);
      return typeof json === 'string' ? JSON.parse(json) : json;
    } catch (e) { return { ok: false, error: String(e) }; }
  }

  renameBookmark(sec: number, para: number, ctrlIdx: number, newName: string): { ok: boolean; error?: string } {
    if (!this.doc) return { ok: false, error: '문서가 로드되지 않았습니다' };
    try {
      const json = (this.doc as any).renameBookmark(sec, para, ctrlIdx, newName);
      return typeof json === 'string' ? JSON.parse(json) : json;
    } catch (e) { return { ok: false, error: String(e) }; }
  }

}
