import { log } from '../core/log.ts';
import { WasmBridge } from '@/core/wasm-bridge';
import { CanvasMetricRecovery } from '@/core/canvas-metric-recovery';
import { mergeFocusedPagePatches } from '@/core/local-text-replace-result';
import { EventBus } from '@/core/event-bus';
import type { BodyParagraphAddress } from '@/core/canvas-metric-session';
import type { PageInfo, PageLayerTree } from '@/core/types';
import { VirtualScroll } from './virtual-scroll';
import { PageTextAccessibility, type PageTextPlacement } from './page-text-accessibility.ts';
import { CanvasPool } from './canvas-pool';
import { PageRenderer, withVisiblePageTree, type PageRenderContext, type PageRenderResult } from './page-renderer';
import { ViewportManager } from './viewport-manager';
import { CoordinateSystem } from './coordinate-system';
import { scrollByPageStep, type PageScrollDirection } from './page-scroll';
import type { CanvasKitRenderDiagnostics } from './canvaskit-renderer';
import type { FontDecisionTraceRecordV1 } from '@/core/font-decision-trace';
import { CanvasKitImageCapacityError } from './canvaskit/browser-image-decoder.ts';
import { clampRenderScale, type RenderBackend } from './render-backend';
import {
  RendererSession,
  type RendererSessionDiagnostics,
  type RendererSessionSelection,
} from './renderer-session';
import { applyGridOverlayBox, createGridClipCornerOverlay, createGridOverlay } from './grid-overlay';
import { getGridViewSettings } from './grid-settings';
import { userSettings } from '@/core/user-settings';
import {
  pageArrangementsEqual,
  type PageArrangement,
} from './page-arrangement.ts';
import {
  resolvePageViewSettings,
  type PageMovementSettings,
} from './page-movement.ts';
import { resolvePageViewSettingsChange } from './page-view-settings-change.ts';
import {
  calculateAnchoredScroll,
  CENTER_ZOOM_ANCHOR,
  normalizeZoomAnchor,
  type ZoomAnchor,
  type ZoomPageBox,
} from './zoom-anchor.ts';
import {
  resolveActivePage,
  type ActivePageSnapshot,
} from './active-page.ts';
import {
  headerFooterApplyToLabel,
  parseHeaderFooterModeChanged,
  type HeaderFooterModeState,
} from '@/engine/header-footer-mode.ts';
import { t } from '../i18n/index.ts';
import {
  headerFooterClipPath,
  resolveHeaderFooterBadgeMetrics,
  resolveHeaderFooterBandBox,
} from './header-footer-edit-overlay.ts';
import {
  drawPageMarginGuideCorners,
  type PageMarginGuideEdges,
} from './page-margin-guides.ts';
import {
  DEFAULT_CANVAS2D_LAYER_COUNT,
  DEFAULT_RETAINED_SURFACE_PIXEL_BUDGET,
  planRenderSurfaceBudget,
  type RenderSurfaceBudgetPlan,
  type RenderSurfaceDecision,
} from './render-surface-budget.ts';
import {
  PageSurfaceLru,
  type PageSurfaceCacheEntry,
  type PageSurfaceLruSnapshot,
} from './page-surface-lru.ts';
import {
  createBrowserPageRenderSchedulerHost,
  PageRenderScheduler,
  type PageRenderSchedulerSnapshot,
  type PageRenderWork,
  type PageRenderWorkClass,
} from './page-render-scheduler.ts';

/** 문서 교체 중 보여줄 빈 쪽 기본 크기(A4, zoom 1 기준 CSS px). 이전 문서 쪽 크기를 모를 때만 쓴다. */
const BLANK_PAGE_FALLBACK_SIZE = { width: 794, height: 1123 };

const TEXT_EDIT_STATIC_LAYER_VERIFY_DELAY_MS = 800;
const AUTO_RENDERER_RESELECTION_DELAY_MS = 300;

function isDocumentIndex(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 0xffffffff;
}

function readBodyParagraphAddress(value: unknown): BodyParagraphAddress | undefined {
  const { sectionIndex, paragraphIndex, restructuredCount } = (value ?? {}) as Partial<BodyParagraphAddress>;
  if (isDocumentIndex(sectionIndex) && isDocumentIndex(paragraphIndex)) {
    if (restructuredCount === undefined) return { sectionIndex, paragraphIndex };
    if (restructuredCount === 1 || restructuredCount === 2) return { sectionIndex, paragraphIndex, restructuredCount };
  }
  return undefined;
}

type VisibilityUpdateReason =
  | 'scroll'
  | 'scroll-settled'
  | 'initial'
  | 'zoom-settled'
  | 'resize'
  | 'mutation'
  | 'strict';

interface ScrollMotion {
  direction: -1 | 0 | 1;
  speed: number;
}

type RenderSurfacePlanPhase = 'default' | 'scrolling' | 'scroll-settled';


interface PageSurfaceBundle extends PageSurfaceCacheEntry {
  mainCanvas: HTMLCanvasElement;
  elements: HTMLElement[];
  leaseId: number;
}

interface PageSurfaceDescriptor {
  lookupKey: string;
  estimatedPixelCount: number;
}

interface PreparedRevision {
  selection: RendererSessionSelection;
  backendChanged: boolean;
  checkScreen?: boolean;
}

export class CanvasView {
  private virtualScroll: VirtualScroll;
  private canvasPool: CanvasPool;
  private pageRenderer: PageRenderer;
  private viewportManager: ViewportManager;
  private applyingPageViewSettingsTransaction = false;
  private coordinateSystem: CoordinateSystem;

  private scrollContent: HTMLElement;
  /** 캔버스에 그린 글을 보조 기술에 전달하는 렌더러 공용 DOM. */
  private pageText: PageTextAccessibility;
  private pageArrangement: PageArrangement;
  private pageMovement: PageMovementSettings;
  private pages: PageInfo[] = [];
  private currentVisiblePages: number[] = [];
  private currentRetainedPages: number[] = [];
  private editingPageIndex: number | null = null;
  private headerFooterEditState: HeaderFooterModeState | null = null;
  private activePageSnapshot: ActivePageSnapshot | null = null;
  private renderSurfacePlan: RenderSurfaceBudgetPlan | null = null;
  private renderSurfaceDecisions = new Map<number, RenderSurfaceDecision>();
  private pageSurfaceLru: PageSurfaceLru<PageSurfaceBundle>;
  private pageRenderScheduler: PageRenderScheduler;
  private nextSurfaceLeaseId = 0;
  private renderWorkGeneration = 0;
  /** 줌 앵커 이동이 뒤늦게 통지한 동일 viewport는 이미 정착 계획에 포함되어 있다. */
  private settledZoomViewport: {
    x: number; y: number; width: number; height: number; zoom: number; generation: number;
  } | null = null;
  /** 아직 active surface가 없는 선택 prefetch만 담는다. active DPR 전환은 plan 예약에 포함된다. */
  private pendingPrefetchSurfaceReservations = new Map<number, number>();
  private lastScrollSample: { x: number; y: number; at: number } | null = null;
  private previousEffectiveDpr = new Map<number, number>();
  private renderSurfaceEnvironmentKey: string | null = null;
  private unsubscribers: (() => void)[] = [];
  private pendingPageMutationRefreshes: unknown[] = [];
  private fullMutationRefreshPending = false;
  private pendingTextEditRefreshes = new Map<number, PageRenderContext>();
  private textEditRefreshRafId: number | null = null;
  private textEditStaticLayerVerifyTimers = new Map<number, ReturnType<typeof setTimeout>>();
  private rendererSelectionEpoch = 0;
  /** 자원 무효화부터 최신 renderer/metrics 적용까지 이전 renderer로 replay하지 않는다. */
  private rendererSelectionPending = false;
  private rendererRefreshDeferred = false;
  private pendingRendererFallback: RendererSessionSelection | null = null;
  private canvasMetricRecovery = new CanvasMetricRecovery();
  private activeRendererDecisionKey: string | null = null;
  // 비동기 작업의 decisionKey는 매 편집마다 바뀐다. 완성한 화면만 코어가
  // 변경되지 않았음을 확인한 동안 같은 lookupKey로 다시 붙일 수 있다.
  private screenRevision: {
    revision: string; surfaceKey: string; document: number; fonts: number;
    pageKeys: Map<number, string>;
    viewport: { width: number; height: number }; zoom: number; dpr: number;
  } | null = null;
  private readonly canvasKitResourcePreparations = new WeakMap<HTMLCanvasElement, {
    decisionKey: string | null; pageIdx: number; completion: Promise<void>;
  }>();
  private autoRendererReselectionTimer: ReturnType<typeof setTimeout> | null = null;
  private documentLoadPrepared = false;
  private initialLoadGeneration = 0;
  private initialLoad: { document: number; ready: Promise<void> } | null = null;
  private notifyInitialSelection: (() => void) | null = null;
  private initialPaintRecoveries: Promise<unknown>[] | null = null;
  private layoutViewportSize = { width: 0, height: 0 };
  private blankPagePlaceholder: HTMLElement | null = null;
  /**
   * [#6902] 문서 교체가 만든 리사이즈 한 번은 스크롤 앵커를 걸지 않는다.
   *
   * 쪽맞춤에서 빈 쪽 자리표시자는 한 쪽 크기라 스크롤바 없이 딱 맞는데, 문서가 실려
   * 여러 쪽이 되면 세로 스크롤바가 생기며 컨테이너 폭이 줄고(1380→1365) ResizeObserver
   * 가 뜬다. `onViewportResize` 의 중심 앵커는 **이전 문서/이전 기하** 기준이라 갓 연
   * 문서에는 보존할 읽던 자리가 없는데도 `setScrollTop(7)` 을 걸고, 다음 프레임에
   * 0 으로 되돌려져 한 프레임짜리 7px 왕복(=화면 흔들림)이 된다.
   */
  private suppressResizeScrollAnchor = false;
  private lastPageSize: { width: number; height: number } | null = null;
  private disposed = false;
  /** 비동기 renderer 선택이 supersede돼도 중단된 줌의 전체 갱신 책임은 승계한다. */
  private zoomRefreshRequired = false;

  constructor(
    private container: HTMLElement,
    private wasm: WasmBridge,
    private eventBus: EventBus,
    private rendererSession: RendererSession,
  ) {
    this.virtualScroll = new VirtualScroll();
    this.canvasPool = new CanvasPool();
    this.pageRenderer = new PageRenderer(wasm);
    this.pageSurfaceLru = new PageSurfaceLru(
      bundle => this.disposeCachedPageSurface(bundle),
      DEFAULT_RETAINED_SURFACE_PIXEL_BUDGET,
    );
    this.pageRenderScheduler = new PageRenderScheduler(
      createBrowserPageRenderSchedulerHost(window),
    );
    this.viewportManager = new ViewportManager(eventBus);
    this.coordinateSystem = new CoordinateSystem(this.virtualScroll);
    const viewSettings = userSettings.getViewSettings();
    const pageView = resolvePageViewSettings(
      viewSettings.pageArrangement,
      viewSettings.pageMovement,
    );
    this.pageArrangement = pageView.arrangement;
    this.pageMovement = pageView.movement;
    this.viewportManager.setPageMovement(this.pageMovement);

    this.scrollContent = container.querySelector('#scroll-content')!;
    this.viewportManager.attachTo(container);
    this.pageText = new PageTextAccessibility({
      read: page => page < this.wasm.pageCount ? this.wasm.getPageText(page) : null,
      place: page => this.placePageText(page),
      pageLabel: page => t('pageText.page', { page: page + 1, count: this.pages.length }),
      regionName: kind => t(`pageText.region.${kind}`),
      limitationNote: limitations => limitations.some(value => !value.startsWith('geometry'))
        ? t('pageText.incomplete') : '',
      onForm: ({ anchor }, page) => {
        if (!anchor) return;
        const { section, paragraph, cellPath } = anchor.position;
        eventBus.emit('form-control-activate', {
          page,
          address: {
            section, para: paragraph, control: anchor.control,
            cellPath: cellPath.map(step => [step.control, step.cell, step.paragraph]),
          },
        });
      },
      onError: (error, page) => console.warn(`[CanvasView] ${page + 1}쪽 접근성 글 조회 실패:`, error),
    });

    this.unsubscribers.push(
      eventBus.on('viewport-scroll', () => {
        // [#6902] 사용자가 한 번이라도 스크롤했으면 보존할 읽던 자리가 생긴다 —
        // 문서 교체용 앵커 억제를 그때 거둔다(억제가 다음 리사이즈까지 남지 않게).
        this.suppressResizeScrollAnchor = false;
        if (!this.isZoomPreviewActive()) this.updateVisiblePages('scroll');
      }),
      eventBus.on('zoom-raster-ready', generation => this.onZoomRasterReady(generation)),
      eventBus.on('viewport-resize', () => this.onViewportResize()),
      eventBus.on('zoom-changed', (zoom, anchor) => {
        if (this.applyingPageViewSettingsTransaction) return;
        this.onZoomChanged(
          zoom as number,
          normalizeZoomAnchor(anchor as Partial<ZoomAnchor> | undefined),
        );
      }),
      eventBus.on('page-view-settings-changed', (payload) => {
        this.setPageViewSettings(payload);
      }),
      eventBus.on('headerFooterModeChanged', (payload) => {
        this.handleHeaderFooterModeChanged(payload);
      }),
      eventBus.on('document-page-invalidated', (payload) => {
        void this.refreshInvalidatedPageForMutation(payload);
      }),
      eventBus.on('document-changed', (reason, bodyParagraph) => {
        // document-agent는 host 응답 전 strict render를 이미 완료한다. 나머지 observer에는
        // commit event를 전달하되 CanvasView만 같은 revision을 두 번 그리지 않는다.
        if (reason === 'document-agent-rendered') return;
        void this.refreshPagesForMutation(bodyParagraph);
      }),
      eventBus.on('document-view-changed', () => {
        void this.refreshPagesForRevision();
      }),
      // 실행 취소와 자동화 편집도 문서 변경 이벤트를 낸다. 화면 갱신 경로와 무관하게 글을 다시 읽는다.
      eventBus.on('document-changed', () => this.pageText.invalidate()),
      eventBus.on('document-page-invalidated', () => this.pageText.invalidate()),
      eventBus.on('document-layout-refreshed', () => this.pageText.invalidate()),
      eventBus.on('grid-view-changed', () => this.refreshGridOverlays()),
      eventBus.on('cursor-rect-updated', (payload) => {
        const pageIndex = this.pageIndexFromPayload(payload);
        if (pageIndex !== null) this.setEditingPageIndex(pageIndex);
      }),
      eventBus.on('editing-page-changed', (payload) => {
        this.setEditingPageIndex(this.pageIndexFromPayload(payload));
      }),
      eventBus.on('picture-object-selection-changed', (selected) => {
        if (selected === false) this.setEditingPageIndex(null);
      }),
      eventBus.on('table-object-selection-changed', (selected) => {
        if (selected === false) this.setEditingPageIndex(null);
      }),
    );
  }

  /** 문서 로드 후 호출 — 페이지 정보 수집 및 가상 스크롤 초기화 */
  async loadDocument(): Promise<void> {
    if (this.disposed) return;
    if (this.initialLoad?.document === this.wasm.documentGeneration) return this.initialLoad.ready;
    if (!this.documentLoadPrepared) this.prepareDocumentLoad();
    const load = { document: this.wasm.documentGeneration, ready: this.loadPreparedDocument() };
    this.initialLoad = load;
    try {
      await load.ready;
    } finally {
      if (this.initialLoad === load) this.initialLoad = null;
    }
  }

  private async loadPreparedDocument(): Promise<void> {
    const epoch = this.rendererSelectionEpoch;
    this.documentLoadPrepared = false;
    const generation = this.initialLoadGeneration;
    const current = () => !this.disposed && generation === this.initialLoadGeneration;
    // 글꼴 갱신이 최초 선택을 추월해도 이 문서의 현재 선택이 준비될 때까지 기다린다.
    // 교체된 선택의 metrics 응답은 무기한 늦어질 수 있다.
    await new Promise<void>((resolve, reject) => {
      this.notifyInitialSelection = resolve;
      void this.prepareRendererRevision(epoch, () => this.rendererSession.resolve(this.wasm)).catch(reject);
    });
    while (current() && this.rendererSelectionPending) {
      await new Promise<void>(resolve => { this.notifyInitialSelection = resolve; });
    }
    if (!current()) return;
    this.notifyInitialSelection = null;

    const pageCount = this.wasm.pageCount;
    this.pages = this.wasm.getAllPageInfo();

    if (this.pages.length === 0) {
      throw new Error('로드된 페이지가 없습니다.');
    }

    // 모바일: 문서 로드 시 폭 맞춤 줌 자동 적용
    if (window.innerWidth < 1024 && this.pages.length > 0) {
      const containerWidth = this.container.clientWidth - 20;
      const pageWidth = this.pages[0].width;
      if (pageWidth > 0 && containerWidth > 0) {
        const fitZoom = containerWidth / pageWidth;
        this.viewportManager.setZoom(Math.max(0.1, Math.min(fitZoom, 4.0)));
      }
    }

    this.recalcLayout();
    this.viewportManager.setScrollLeft(
      this.virtualScroll.getCenteredScrollLeft(this.layoutViewportSize.width),
    );

    this.container.scrollTop = 0;
    // [#6902] 이 대입 직후 스크롤바 출현이 리사이즈를 부른다 — 그 한 번은 앵커를 끈다.
    this.suppressResizeScrollAnchor = true;
    this.lastPageSize = { width: this.pages[0].width, height: this.pages[0].height };
    this.captureScreenRevision();
    const recoveries: Promise<unknown>[] = [];
    this.initialPaintRecoveries = recoveries;
    try {
      this.updateVisiblePages('initial');
      let recoveryIndex = 0;
      while (current()) {
        if (this.rendererSelectionPending) {
          await new Promise<void>(resolve => { this.notifyInitialSelection = resolve; });
          if (!current()) return;
          this.notifyInitialSelection = null;
          if (this.rendererSelectionPending) continue;
          this.updateVisiblePages('initial');
        }
        // Font updates can cancel a decode and return its unpainted canvas to the current revision.
        const waiting: Promise<unknown>[] = [];
        for (const page of this.currentVisiblePages) {
          const canvas = this.canvasPool.getCanvas(page);
          if (!canvas) continue;
          if (!canvas.dataset.rhwpRenderedZoom && !this.canvasKitResourcePreparations.has(canvas)) {
            if (!this.renderCanvas(page, canvas)) this.canvasPool.release(page);
          }
          const job = this.canvasKitResourcePreparations.get(canvas);
          if (job) waiting.push(job.completion);
        }
        waiting.push(...recoveries.slice(recoveryIndex));
        recoveryIndex = recoveries.length;
        if (waiting.length === 0) break;
        await Promise.all(waiting);
      }
    } finally {
      if (this.initialPaintRecoveries === recoveries) this.initialPaintRecoveries = null;
    }
    if (!current()) return;
    if (!this.currentVisiblePages.length
      || this.currentVisiblePages.some(page => !this.canvasPool.getCanvas(page)?.dataset.rhwpRenderedZoom)) {
      throw new Error('첫 화면의 페이지를 그리지 못했습니다.');
    }
    this.clearBlankPagePlaceholder();

    log.info(`[CanvasView] ${this.pages.length}/${pageCount}페이지 로드, 총 높이: ${this.virtualScroll.getTotalHeight()}px`);

    // 문서 화면이 새로 섰다 — 쪽 정보를 스스로 그리는 바깥 소비자(눈금자)에게 알린다.
    // 지금까지 눈금자는 캐럿·스크롤·확대 이벤트에 얹혀 갱신됐다. 그 셋은 값이 그대로면
    // 오지 않는다(문단 여백이 같은 문서를 잇달아 열기, 이미 맨 위인 문서의 scrollTop=0,
    // 배율 그대로) — 그때 눈금자는 빈 쪽 단계에서 그린 눈금 없는 회색 띠로 남았다.
    this.eventBus.emit('document-view-loaded');
  }

  /**
   * PgUp/PgDn — 화면을 쪽 단위로 옮긴다. 문서는 떠 있지만 편집기가 활성이 아닐 때
   * (InputHandler 가 키를 소유하지 않는 상태) 전역 폴백이 쓰는 진입점이다.
   * 편집기가 활성이면 캐럿까지 함께 옮기는 `InputHandler.scrollByPageKey` 가 처리한다.
   */
  scrollByPage(direction: PageScrollDirection): boolean {
    if (this.disposed) return false;
    return scrollByPageStep(this.virtualScroll, this.viewportManager, direction).moved;
  }

  /** WASM 문서 교체 직후 호출하여 이전 문서의 renderer와 canvas를 동기적으로 분리한다. */
  prepareDocumentLoad(): void {
    if (this.disposed) return;
    this.rendererSelectionEpoch += 1;
    this.rendererSelectionPending = true;
    this.documentLoadPrepared = true;
    this.cancelAutoRendererReselection();
    this.pendingRendererFallback = null;
    this.rendererSession.beginDocument(this.wasm.documentDigest);
    // [#3315] 문서 범위 object URL 도 같은 경계에서 넘긴다 — 새 문서가 flow 그림을 조회하지
    // 않으면 옛 문서의 URL 을 거둘 기회가 다시 오지 않는다.
    this.pageRenderer.beginDocument();
    this.activeRendererDecisionKey = null;
    this.reset();
    this.suppressResizeScrollAnchor = true;
    this.showBlankPagePlaceholder();
  }

  /**
   * 문서 열기를 시작할 때 현재 뷰를 비우고 빈 쪽 상태로 만든다. 파싱이 끝날 때까지
   * 이전 문서를 붙잡고 있다가 한 번에 갈아치우면 화면이 튀어 보인다.
   */
  showBlankPage(): void {
    if (this.disposed) return;
    this.reset();
    // [#6902] 자리표시자로 갈아타는 전이도 스크롤바 유무를 뒤집을 수 있다.
    this.suppressResizeScrollAnchor = true;
    this.showBlankPagePlaceholder();
  }

  /**
   * 새 문서의 첫 쪽이 그려질 때까지 빈 흰 쪽을 대신 놓는다. 자리표시자가 없으면 회색 작업
   * 영역이 그대로 드러나 문서를 열 때마다 화면이 깜빡이는 것처럼 보인다.
   */
  private showBlankPagePlaceholder(): void {
    if (this.disposed) return;
    const zoom = this.viewportManager.getZoom();
    const size = this.lastPageSize ?? BLANK_PAGE_FALLBACK_SIZE;
    const gap = this.virtualScroll.getPageGap();
    const width = size.width * zoom;
    const height = size.height * zoom;

    const placeholder = document.createElement('div');
    placeholder.className = 'page-placeholder';
    placeholder.setAttribute('aria-hidden', 'true');
    placeholder.style.top = `${gap}px`;
    placeholder.style.width = `${width}px`;
    placeholder.style.height = `${height}px`;

    // 자리표시자만 있는 동안에도 스크롤 영역이 쪽 하나 크기를 유지해야 가운데 정렬이 흔들리지 않는다.
    this.scrollContent.style.width = `${width + 40}px`;
    this.scrollContent.style.height = `${height + gap * 2}px`;
    this.scrollContent.appendChild(placeholder);
    this.blankPagePlaceholder = placeholder;
  }

  private clearBlankPagePlaceholder(): void {
    this.blankPagePlaceholder?.remove();
    this.blankPagePlaceholder = null;
  }

  resetRendererDiagnostics(): void {
    this.pageRenderer.releaseAllPageDiagnostics();
  }

  /** Font resources changed, without mutating the document or its undo/dirty state. */
  async refreshFontResources(): Promise<void> {
    const selected = await this.selectNextDocumentRevision(true);
    if (selected) this.refreshPages();
  }

  private async refreshPagesForRevision(): Promise<void> {
    const selected = await this.selectNextDocumentRevision(false);
    if (!selected) return;
    this.refreshPages();
  }

  private async refreshPagesForMutation(bodyParagraph?: unknown): Promise<void> {
    const paragraph = !this.rendererSelectionPending && !this.fullMutationRefreshPending
      && this.pendingPageMutationRefreshes.length === 0
      ? readBodyParagraphAddress(bodyParagraph) : undefined;
    this.fullMutationRefreshPending = true;
    await this.refreshPendingMutations(null, paragraph);
  }

  /** document-agent RPC 응답 전에 현재 visible page가 실제 canvas로 그려졌는지 확인한다. */
  async refreshDocumentAgentMutation(): Promise<void> {
    const selected = await this.selectMutationRevision();
    if (!selected || !this.rendererSession.isCurrent(selected.selection)) {
      throw new Error('document-agent renderer revision을 선택하지 못했습니다.');
    }
    this.refreshPages();
    const scrollY = this.viewportManager.getScrollY();
    const scrollX = this.viewportManager.getScrollX();
    const viewport = this.viewportManager.getViewportSize();
    const visiblePages = this.virtualScroll.getVisiblePages(
      scrollY,
      viewport.height,
      scrollX,
      viewport.width,
    );
    const failed = visiblePages.filter(pageIndex => !this.canvasPool.has(pageIndex));
    if (visiblePages.length === 0 || failed.length > 0) {
      throw new Error(`document-agent visible page render 실패: ${failed.join(',') || 'none'}`);
    }
  }

  private async refreshInvalidatedPageForMutation(payload: unknown): Promise<void> {
    this.pendingPageMutationRefreshes.push(payload);
    // A superseded render may still owe font discovery for a different page.
    const edit = payload as { reason?: unknown; bodyParagraph?: Partial<BodyParagraphAddress> } | null;
    const editedPage = !this.rendererSelectionPending && !this.fullMutationRefreshPending && edit?.reason === 'text-edit'
      ? this.pageIndexFromPayload(payload) : null;
    const paragraph = editedPage !== null ? readBodyParagraphAddress(edit?.bodyParagraph) : undefined;
    await this.refreshPendingMutations(editedPage, paragraph);
  }

  private async refreshPendingMutations(editedPage: number | null = null, paragraph?: BodyParagraphAddress): Promise<void> {
    const selected = await this.selectMutationRevision(editedPage, paragraph);
    if (this.disposed || !selected || !this.rendererSession.isCurrent(selected.selection)) return;
    // Renderer selection can supersede an earlier request before its pages are painted.
    const pages = this.pendingPageMutationRefreshes;
    const full = this.fullMutationRefreshPending;
    this.pendingPageMutationRefreshes = [];
    this.fullMutationRefreshPending = false;
    // 이전 선택을 앞지른 편집도 아직 그리지 않은 쪽을 받도록, 마지막 await 이후에만 세대를 넘긴다.
    const changed = selected.checkScreen && !selected.backendChanged
      ? this.consumeScreenPageChanges(selected.selection, editedPage) : null;
    if (selected.backendChanged || full || (selected.checkScreen && changed?.length !== 1)) {
      if (!changed) {
        this.refreshPages();
      } else {
        for (const page of new Set([...changed, ...this.pendingTextEditRefreshes.keys()])) {
          this.cancelPendingTextEditRefresh(page);
          this.cancelTextEditStaticLayerVerification(page);
          if (this.canvasPool.has(page)) this.discardActivePageSurface(page);
        }
        this.updateVisiblePages('mutation');
      }
      // Caret and selection overlays can now use the recalculated page offsets.
      this.eventBus.emit('document-layout-refreshed', { source: 'mutation' });
      return;
    }
    for (const payload of pages) this.refreshInvalidatedPage(payload, !!changed);
    this.scheduleTextEditRefreshFrame();
    if (this.textEditRefreshRafId === null) this.eventBus.emit('document-activity-completed');
  }

  private async selectMutationRevision(editedPage: number | null = null, paragraph?: BodyParagraphAddress): Promise<PreparedRevision | null> {
    if (this.disposed) return null;
    // 이전 편집의 quiet 재선택이 새 mutation의 metrics await를 선점하지 않게 한다.
    this.cancelAutoRendererReselection();
    this.rendererSelectionPending = true;
    const pinned = this.rendererSession.pinAutoMutationRevision();
    if (!pinned) return this.selectNextDocumentRevision(true, editedPage, paragraph);

    const epoch = ++this.rendererSelectionEpoch;
    const selected = await this.prepareRendererRevision(epoch, () => Promise.resolve(pinned), editedPage, paragraph);
    if (!selected) return null;
    this.scheduleAutoRendererReselection(editedPage, paragraph);
    return selected;
  }

  private scheduleAutoRendererReselection(editedPage: number | null = null, paragraph?: BodyParagraphAddress): void {
    this.cancelAutoRendererReselection();
    const epoch = this.rendererSelectionEpoch;
    this.autoRendererReselectionTimer = setTimeout(() => {
      this.autoRendererReselectionTimer = null;
      if (epoch !== this.rendererSelectionEpoch) return;
      void this.selectNextDocumentRevision(true, paragraph ? editedPage : null, paragraph).then((selected) => {
        if (!selected || this.disposed || !this.rendererSession.isCurrent(selected.selection)) return;
        if (selected.backendChanged) {
          this.refreshPages();
          this.eventBus.emit('document-layout-refreshed', { source: 'renderer-reselection' });
        }
      });
    }, AUTO_RENDERER_RESELECTION_DELAY_MS);
  }

  private cancelAutoRendererReselection(): void {
    if (this.autoRendererReselectionTimer === null) return;
    clearTimeout(this.autoRendererReselectionTimer);
    this.autoRendererReselectionTimer = null;
  }

  private async selectNextDocumentRevision(resetResources = true, editedPage: number | null = null, paragraph?: BodyParagraphAddress): Promise<PreparedRevision | null> {
    if (this.disposed) return null;
    this.zoomRefreshRequired = this.viewportManager.cancelPendingZoomRaster() || this.zoomRefreshRequired;
    const epoch = ++this.rendererSelectionEpoch;
    return this.prepareRendererRevision(epoch, async () => {
      this.rendererSession.invalidateDocument({ resetResources });
      await Promise.resolve();
      if (this.disposed || epoch !== this.rendererSelectionEpoch) return null;
      return this.rendererSession.resolve(this.wasm);
    }, editedPage, paragraph);
  }

  /** 성공·실패 모두 현재 revision만 준비 상태를 확정한다. */
  private async prepareRendererRevision(
    epoch: number,
    resolve: () => Promise<RendererSessionSelection | null>,
    editedPage: number | null = null,
    paragraph?: BodyParagraphAddress,
  ): Promise<PreparedRevision | null> {
    this.rendererSelectionPending = true;
    const current = () => !this.disposed && epoch === this.rendererSelectionEpoch;
    let selection: RendererSessionSelection | null;
    let metricsChanged: boolean;
    try {
      selection = await resolve();
      if (!selection || !current() || !this.rendererSession.isCurrent(selection)) return null;
      const preparedSelection = selection;
      metricsChanged = await this.wasm.prepareCanvasMetrics(selection.backend,
        () => current() && this.rendererSession.isCurrent(preparedSelection), editedPage, paragraph);
      if (!current() || !this.rendererSession.isCurrent(selection)) return null;
    } catch (error) {
      if (!current()) return null;
      // 실패한 준비를 반복하거나 자원이 무효화된 이전 CanvasKit으로 replay하지 않는다.
      // CanvasMetricSession과 같은 portable metric 경로로 현재 문서를 다시 그린다.
      this.wasm.invalidateCanvasMetrics();
      const selection = this.rendererSession.fallbackFromPreparationFailure(error);
      this.applyRendererSelection(selection);
      log.warn('[CanvasView] renderer 준비 실패: portable Canvas2D로 복구', error);
      return { selection, backendChanged: true };
    }
    // 일반 document-changed는 보기 옵션 변경도 포함한다. 입력기가 명시한
    // 본문 편집 또는 단일 text-edit만 쪽 세대로 좁힌다.
    const queuedPages = this.pendingPageMutationRefreshes?.length ?? 0;
    const checkScreen = !!this.screenRevision && (
      // 문단 나누기·합치기는 글꼴 준비만 줄이고 화면은 종전처럼 모두 다시 그린다.
      (this.fullMutationRefreshPending && !!paragraph && paragraph.restructuredCount === undefined) || queuedPages > 1
      || (editedPage !== null && queuedPages === 1)
    );
    // invalidateDocumentRevision이 이미지 보정 작업을 취소하기 전에 확인한다.
    const keepScreen = checkScreen && !metricsChanged && queuedPages <= 1
      && this.canvasPool.activePages.every(page => {
        const canvas = this.canvasPool.getCanvas(page);
        return canvas && !this.canvasKitResourcePreparations.has(canvas)
          && this.pageRenderer.isPageSurfaceComplete(this.scrollContent, page);
      });
    const backendChanged = this.applyRendererSelection(selection, keepScreen, !metricsChanged) || metricsChanged;
    return { selection, backendChanged, checkScreen };
  }

  /** 화면 결정 인자가 전부 불변인 세대 전진인지 — revision·resources 성분만 다른
   * decisionKey 교체이고, 쪽 픽셀을 바꾸는 조건(문서·글꼴 세대, 배율, DPR, 뷰포트,
   * backend·profile·mode·digest)이 하나도 안 움직였을 때만 참이다(#11238).
   * 글꼴이 실제 화면을 바꾸면 canvasMetricFontGeneration이 올라 자연히 거짓이 된다. */
  private canPreserveScreenKeys(selection: RendererSessionSelection): boolean {
    const previous = this.screenRevision;
    // 보존은 canvas2d 화면 전용이고, 실제(effective) backend 교차를 금지한다 —
    // decisionKey의 request 성분은 요청 backend라 auto 고정·복귀를 구분하지 못하며,
    // canvas2d 번들이 CanvasKit 시대를 생존하면 축출 시 2d 컨텍스트 canvas가
    // 공용 pool로 유입된다(검토 지적).
    if (selection.backend !== 'canvas2d' || this.pageRenderer.getBackend() !== 'canvas2d') return false;
    if (!previous
      || previous.document !== this.wasm.documentGeneration
      || previous.fonts !== this.wasm.canvasMetricFontGeneration
      || previous.viewport !== this.layoutViewportSize
      || previous.zoom !== this.viewportManager.getZoom()
      || previous.dpr !== (globalThis.devicePixelRatio || 1)
      || this.zoomRefreshRequired || this.isZoomPreviewActive()
      || this.rendererRefreshDeferred
      || this.pendingRendererFallback || this.headerFooterEditState) return false;
    // keepScreen과 같은 물리 조건: 미완성 표면(그림 decode 등)이나 CanvasKit 리소스
    // 준비 중에는 기존 전체 갱신 계약(issue-10356)을 그대로 따른다.
    if (!this.canvasPool.activePages.every(page => {
      const canvas = this.canvasPool.getCanvas(page);
      return canvas && !this.canvasKitResourcePreparations.has(canvas)
        && this.pageRenderer.isPageSurfaceComplete(this.scrollContent, page);
    })) return false;
    const current = this.activeRendererDecisionKey?.split('|');
    const next = selection.diagnostics.decisionKey.split('|');
    if (!current || current.length !== next.length) return false;
    return current.every((part, index) => part === next[index]
      || (part.startsWith('revision:') && next[index].startsWith('revision:'))
      || (part.startsWith('resources:') && next[index].startsWith('resources:')));
  }

  /** `metricsIntact`는 호출자가 canvas metrics 불변을 증명한 경우에만 true다 —
   * prepareCanvasMetrics 실패 폴백은 invalidateCanvasMetrics()가 글꼴 세대를 올리지
   * 않으므로(검토 지적) 기본값 false로 보존을 금지한다. */
  private applyRendererSelection(selection: RendererSessionSelection, keepScreen = false, metricsIntact = false): boolean {
    this.zoomRefreshRequired = this.viewportManager.cancelPendingZoomRaster() || this.zoomRefreshRequired;
    const decisionChanged = this.activeRendererDecisionKey !== selection.diagnostics.decisionKey;
    if (decisionChanged && !keepScreen && !(metricsIntact && this.canPreserveScreenKeys(selection))) {
      this.screenRevision = null;
      this.pageSurfaceLru?.clear();
    }
    const backendChanged = this.pageRenderer.getBackend() !== selection.backend;
    const changed = this.pageRenderer.configure(
      selection.backend,
      selection.diagnostics.renderProfile,
      selection.canvaskitRenderer,
      selection.backend === 'canvas2d'
        && (
          selection.diagnostics.fallbackReason === 'canvaskitResourcePreparationFailed'
          || selection.diagnostics.fallbackReason === 'canvaskitRuntimeFailed'
        ),
    );
    if (backendChanged) {
      this.releaseAllRenderedPages();
      this.canvasPool.discardAll();
    }
    if (decisionChanged && !changed) this.pageRenderer.invalidateDocumentRevision();
    this.activeRendererDecisionKey = selection.diagnostics.decisionKey;
    this.rendererSelectionPending = false;
    this.notifyInitialSelection?.();
    const deferred = this.rendererRefreshDeferred;
    this.rendererRefreshDeferred = false;
    this.eventBus.emit('renderer-selection-changed', selection.diagnostics);
    return changed || this.zoomRefreshRequired || deferred;
  }

  /** DEV baseline이 pool 소유권을 바꾸지 않고 현재 페이지를 즉시 다시 그린다. */
  rerenderPageForDiagnostics(pageIdx: number): boolean {
    const canvas = this.canvasPool.getCanvas(pageIdx);
    return canvas ? this.renderCanvas(pageIdx, canvas) : false;
  }

  /** 레이아웃을 재계산한다 (줌/리사이즈 공통) */
  private recalcLayout(): void {
    const zoom = this.viewportManager.getZoom();
    const viewport = this.viewportManager.getViewportSize();
    this.virtualScroll.setPageDimensions(
      this.pages,
      zoom,
      viewport.width,
      this.pageArrangement,
      this.pageMovement.direction,
      viewport.height,
    );
    this.scrollContent.style.height = `${this.virtualScroll.getTotalHeight()}px`;
    this.scrollContent.style.width = `${this.virtualScroll.getTotalWidth()}px`;
    this.layoutViewportSize = viewport;

    // 그리드 모드 CSS 클래스 토글
    this.scrollContent.classList.toggle('grid-mode', this.virtualScroll.isGridMode());
    this.scrollContent.classList.toggle(
      'horizontal-page-movement',
      this.virtualScroll.isHorizontalMode(),
    );

    // [#3377] 좌표계가 바뀌어도 기렌더 캔버스·오버레이는 renderCanvas 밖에서 재배치되지
    // 않아, 첫 로딩 중 스크롤바 등장(clientWidth −15px) 같은 재계산 뒤에 신·구 좌표계가
    // 공존했다. 활성 페이지 전체에 현재 좌표를 재적용한다. 줌 애니메이션 중에는 preview
    // 변환(scale 동반)이 위치를 관리하므로 그 경로를 재사용한다.
    if (this.isZoomPreviewActive()) {
      this.updateRenderedPageZoomPreview();
    } else {
      this.repositionActivePages();
    }
  }

  /** 페이지 요소(캔버스·오버레이)에 현재 레이아웃 좌표를 적용하는 단일 관문. */
  private positionPageElement(element: HTMLElement, pageIdx: number): void {
    element.style.top = `${this.virtualScroll.getPageOffset(pageIdx)}px`;

    // 그리드/광폭 팬: 고정 left 좌표, 단일 열: CSS 중앙 정렬
    const pageLeft = this.virtualScroll.getPageLeft(pageIdx);
    if (pageLeft >= 0) {
      element.style.left = `${pageLeft}px`;
      element.style.transform = 'none';
    } else {
      element.style.left = '50%';
      element.style.transform = 'translateX(-50%)';
    }
    element.style.transformOrigin = '';
    this.applyCanvasRasterFilter(element, pageIdx, this.viewportManager.getZoom());
  }

  private placePageText(pageIdx: number): PageTextPlacement | null {
    const page = this.pages[pageIdx];
    if (!page) return null;
    const scale = this.viewportManager.getZoom();
    const left = this.virtualScroll.getPageLeft(pageIdx);
    return {
      left: left >= 0 ? `${left}px` : `calc(50% - ${page.width * scale / 2}px)`,
      top: `${this.virtualScroll.getPageOffset(pageIdx)}px`,
      width: page.width,
      height: page.height,
      scale,
    };
  }

  /** 보이는 쪽을 먼저 읽고, 이어 읽을 수 있도록 미리 그리는 이웃 쪽까지 노출한다. */
  private showPageText(): void {
    if (!this.pageText) return;
    // 문서 교체는 scrollContent를 비운다. 캔버스보다 앞에 두어 읽기 순서를 고정한다.
    if (this.pageText.element.parentElement !== this.scrollContent) {
      this.scrollContent.prepend(this.pageText.element);
    }
    this.pageText.show([...new Set([...this.currentVisiblePages, ...this.currentRetainedPages])]);
  }

  /** [#3377] 이미 렌더된 페이지의 캔버스와 오버레이를 현재 레이아웃 좌표로 재배치한다. */
  private repositionActivePages(): void {
    this.pageText?.reposition();
    const zoom = this.viewportManager.getZoom();
    for (const pageIdx of this.canvasPool.activePages) {
      const canvas = this.canvasPool.getCanvas(pageIdx);
      const renderedZoom = Number(canvas?.dataset.rhwpRenderedZoom);
      const previewScale = Number.isFinite(renderedZoom) && renderedZoom > 0 && renderedZoom !== zoom
        ? zoom / renderedZoom : null;
      const position = (element: HTMLElement) => {
        if (previewScale !== null) this.applyZoomPreviewBox(element, pageIdx, previewScale);
        else this.positionPageElement(element, pageIdx);
      };
      // 정착 뒤 queue가 기다리는 구 bitmap도 개별 raster가 끝날 때까지 현재 page box에 맞춘다.
      if (canvas) position(canvas);
      this.scrollContent.querySelectorAll<HTMLElement>(
        `[data-rhwp-overlay-page="${pageIdx}"], [data-rhwp-grid-page="${pageIdx}"], [data-rhwp-hf-edit-page="${pageIdx}"]`,
      ).forEach(position);
    }
  }

  /** 호출 이유별 동기 계약을 보존하며 보이는 페이지를 갱신한다. */
  private updateVisiblePages(reason: VisibilityUpdateReason = 'strict'): void {
    if (this.deferRenderUntilRendererReady()) return;
    if (reason === 'strict' && this.viewportManager.isZoomRasterPending()) {
      this.viewportManager.finishPendingZoomRaster();
      // ready는 이제 visible을 예약한다. strict 호출은 이어서 최신 surface를 동기 완료한다.
    }
    // 줌이 유발한 scroll/이전 settle callback은 quiet 대기를 우회하지 않는다.
    if ((reason === 'scroll' || reason === 'scroll-settled') && this.isZoomPreviewActive()) return;
    const scrollY = this.viewportManager.getScrollY();
    const scrollX = this.viewportManager.getScrollX();
    const { width: vpWidth, height: vpHeight } = this.viewportManager.getViewportSize();
    const isScroll = reason === 'scroll';
    const settled = this.settledZoomViewport;
    if (isScroll && settled && settled.generation === this.renderWorkGeneration
      && settled.x === scrollX && settled.y === scrollY
      && settled.width === vpWidth && settled.height === vpHeight
      && settled.zoom === this.viewportManager.getZoom()) return;
    // 실제 이동/resize/strict 갱신은 중복 알림이 아니며 기존 스크롤·화질 계약을 따른다.
    this.settledZoomViewport = null;
    const isScrollSettled = reason === 'scroll-settled';
    const isZoomSettled = reason === 'zoom-settled';
    const deferVisible = isScroll || isScrollSettled || isZoomSettled;
    if (!isScroll) {
      this.pageRenderScheduler.cancelAll();
      this.lastScrollSample = null;
    }
    const generation = ++this.renderWorkGeneration;
    // 새 visibility generation은 이전 방향에서 승인했지만 아직 실행하지 않은 선택 예약을 승계하지 않는다.
    this.pendingPrefetchSurfaceReservations?.clear();
    const motion = isScroll
      ? this.sampleScrollMotion(scrollX, scrollY)
      : { direction: 0 as const, speed: 0 };

    const visibility = this.virtualScroll.getVisibilitySnapshot(
      scrollY,
      vpHeight,
      scrollX,
      vpWidth,
    );
    const visiblePages = [...visibility.visiblePages];
    const prefetchPages = [...visibility.prefetchPages];
    const visibleSet = new Set(visiblePages);

    // 벗어난 완성 surface는 잠시 분리한다. 새 working set 예약을 확정한 뒤 남는 headroom에만 넣는다.
    const prefetchSet = new Set(prefetchPages);
    const detachedBundles: PageSurfaceBundle[] = [];
    for (const pageIdx of this.canvasPool.activePages) {
      if (!prefetchSet.has(pageIdx)) {
        this.cancelPendingTextEditRefresh(pageIdx);
        this.cancelTextEditStaticLayerVerification(pageIdx);
        const bundle = this.detachCompletedPageSurface(pageIdx);
        if (bundle) detachedBundles.push(bundle);
        else this.discardActivePageSurface(pageIdx);
      }
    }

    // 새 가시·보존 집합을 먼저 확정해야 새로 그리는 쪽도 현재 예산으로 판정된다.
    this.currentVisiblePages = visiblePages;
    this.currentRetainedPages = prefetchPages;
    this.updateActivePageSnapshot();
    const treePage = deferVisible ? undefined
      : visibleSet.has(this.editingPageIndex ?? -1) ? this.editingPageIndex! : visiblePages[0];
    withVisiblePageTree(this.pageRenderer, treePage, () => {
      this.refreshRenderSurfacePlan(
        !deferVisible,
        isScroll ? 'scrolling' : isScrollSettled ? 'scroll-settled' : 'default',
      );
      this.reconcilePageSurfaceBudget();
      if (isZoomSettled) this.trimOffscreenZoomSurfaces(visibleSet);
      for (const bundle of detachedBundles) this.pageSurfaceLru.put(bundle);
      this.reconcilePageSurfaceBudget();

      if (!deferVisible) {
        // 초기/resize/편집/strict는 visible 전체를 응답 전에 동기 렌더한다.
        for (const pageIdx of visiblePages) {
          if (!this.canvasPool.has(pageIdx)) this.renderPage(pageIdx);
        }
      } else {
        // exact cache hit는 raster queue를 거치지 않고 현재 retained working set에 즉시
        // 재부착한다. LRU 안에만 남겨 두면 queue는 비었어도 retained-complete가 될 수 없다.
        for (const pageIdx of prefetchPages) this.restoreCachedSurface(pageIdx);
      }
    });

    const centerPage = visiblePages.length > 0
      ? this.virtualScroll.getPageAtPoint(
          scrollX + vpWidth / 2,
          scrollY + vpHeight / 2,
        )
      : null;
    const visibleWork = deferVisible
      ? this.buildVisibleRenderWork(
          visiblePages,
          centerPage,
          generation,
          isScrollSettled || isZoomSettled,
          isZoomSettled,
        )
      : [];
    const adjacentPages = prefetchPages.filter((pageIdx) => !visibleSet.has(pageIdx));
    const prefetchWork = this.buildPrefetchRenderWork(
      adjacentPages,
      visiblePages,
      motion,
      generation,
    );
    // fast path가 예외를 전달하더라도 정착 재판정은 잃지 않도록 dispatch 전에 예약한다.
    if (isScroll) {
      this.pageRenderScheduler.scheduleScrollSettle(() => {
        if (this.disposed || generation !== this.renderWorkGeneration) return;
        this.updateVisiblePages('scroll-settled');
      });
    }
    this.pageRenderScheduler.setDesiredWork(
      generation,
      visibleWork,
      prefetchWork,
      isScroll,
      { yieldAfterVisible: isZoomSettled },
    );
    this.showPageText();
    this.renderHeaderFooterEditOverlays();
    if (isZoomSettled && generation === this.renderWorkGeneration) {
      this.settledZoomViewport = {
        x: scrollX, y: scrollY, width: vpWidth, height: vpHeight,
        zoom: this.viewportManager.getZoom(), generation,
      };
    }
  }

  private sampleScrollMotion(scrollX: number, scrollY: number): ScrollMotion {
    const at = performance.now();
    const previous = this.lastScrollSample;
    this.lastScrollSample = { x: scrollX, y: scrollY, at };
    if (!previous) return { direction: 0, speed: 0 };
    const delta = this.pageMovement.direction === 'horizontal'
      ? scrollX - previous.x
      : scrollY - previous.y;
    const elapsed = Math.max(1, at - previous.at);
    return {
      direction: delta === 0 ? 0 : delta > 0 ? 1 : -1,
      speed: Math.abs(delta) / elapsed,
    };
  }

  private restoreCachedSurface(pageIdx: number): void {
    if (this.canvasPool.has(pageIdx)) return;
    const descriptor = this.pageSurfaceDescriptor(pageIdx);
    if (!descriptor || !this.pageSurfaceLru.hasLookup(descriptor.lookupKey)) return;
    this.renderPage(pageIdx);
  }

  private buildVisibleRenderWork(
    visiblePages: readonly number[],
    centerPage: number | null,
    generation: number,
    preferViewportCenter = false,
    preferMissing = false,
  ): PageRenderWork[] {
    const focusedVisible = this.editingPageIndex !== null
      && visiblePages.includes(this.editingPageIndex)
      ? this.editingPageIndex
      : null;
    return visiblePages.flatMap((pageIdx) => {
      const descriptor = this.pageSurfaceDescriptor(pageIdx);
      if (!descriptor) return [];
      const canvas = this.canvasPool.getCanvas(pageIdx);
      if (canvas?.dataset.rhwpSurfaceCacheLookupKey === descriptor.lookupKey
        && !this.isPageZoomPreview(canvas)) return [];
      const focusPriority = preferViewportCenter
        ? pageIdx === centerPage
          ? 0
          : 1 + Math.abs(pageIdx - (centerPage ?? pageIdx)) / 1000
        : pageIdx === focusedVisible
          ? 0
          : pageIdx === centerPage
            ? 1
            : 2 + Math.abs(pageIdx - (centerPage ?? pageIdx)) / 1000;
      return [this.createPageRenderWork(
        pageIdx,
        descriptor.lookupKey,
        // zoom은 빈 visible부터 채운다. 스크롤의 기존 focus/중심 우선순위는 유지한다.
        preferMissing
          ? (canvas ? 2 : 0) + (pageIdx === centerPage ? 0 : 1)
            + Math.abs(pageIdx - (centerPage ?? pageIdx)) / (this.pages.length + 1)
          : focusPriority,
        'visible',
        generation,
      )];
    });
  }

  private buildPrefetchRenderWork(
    adjacentPages: readonly number[],
    visiblePages: readonly number[],
    motion: ScrollMotion,
    generation: number,
  ): PageRenderWork[] {
    const firstVisible = visiblePages[0] ?? 0;
    const lastVisible = visiblePages[visiblePages.length - 1] ?? firstVisible;
    const ordered = [...adjacentPages].sort((a, b) => {
      if (motion.direction > 0) {
        const aAhead = a > lastVisible ? 0 : 1;
        const bAhead = b > lastVisible ? 0 : 1;
        if (aAhead !== bAhead) return aAhead - bAhead;
        return a - b;
      }
      if (motion.direction < 0) {
        const aAhead = a < firstVisible ? 0 : 1;
        const bAhead = b < firstVisible ? 0 : 1;
        if (aAhead !== bAhead) return aAhead - bAhead;
        return b - a;
      }
      const center = (firstVisible + lastVisible) / 2;
      return Math.abs(a - center) - Math.abs(b - center);
    });

    return ordered.flatMap((pageIdx, order) => {
      const descriptor = this.pageSurfaceDescriptor(pageIdx);
      if (!descriptor) return [];
      const canvas = this.canvasPool.getCanvas(pageIdx);
      if (
        (canvas?.dataset.rhwpSurfaceCacheLookupKey === descriptor.lookupKey
          && !this.isPageZoomPreview(canvas))
        || (!canvas && this.pageSurfaceLru.hasLookup(descriptor.lookupKey))
      ) return [];
      const workClass: PageRenderWorkClass = canvas
        ? 'retained-transition'
        : 'prefetch';
      if (
        workClass === 'prefetch'
        && !this.tryReservePrefetchSurface(pageIdx, descriptor.estimatedPixelCount)
      ) return [];
      // 속도는 overscan을 늘리지 않고 같은 기존 ±1행 후보 중 진행 반대편의 priority만
      // 낮춘다. 빠르게 이동할수록 다음 행을 먼저 채우되 후보 집합 자체는 바뀌지 않는다.
      const isBehind = motion.direction > 0
        ? pageIdx < firstVisible
        : motion.direction < 0
          ? pageIdx > lastVisible
          : false;
      const reverseDirectionPenalty = isBehind
        ? 1 + Math.min(4, motion.speed / 2)
        : 0;
      return [this.createPageRenderWork(
        pageIdx,
        descriptor.lookupKey,
        order + reverseDirectionPenalty,
        workClass,
        generation,
        descriptor.estimatedPixelCount,
      )];
    });
  }

  /** reclaim 가능한 LRU를 제외한 mandatory+pending 안에 완성 surface 하나가 들어갈 때만 승인한다. */
  private tryReservePrefetchSurface(pageIdx: number, estimatedPixelCount: number): boolean {
    const reservations = this.pendingPrefetchSurfaceReservations
      ?? (this.pendingPrefetchSurfaceReservations = new Map());
    if (reservations.has(pageIdx)) return true;
    if (!Number.isFinite(estimatedPixelCount) || estimatedPixelCount <= 0) {
      this.pageRenderScheduler.recordPrefetchAdmissionRejected();
      return false;
    }
    const snapshot = this.pageSurfaceLru.snapshot();
    if (
      snapshot.overBudgetMandatory
      || snapshot.reservedPixels + estimatedPixelCount > snapshot.pixelBudget
    ) {
      this.pageRenderScheduler.recordPrefetchAdmissionRejected();
      return false;
    }
    reservations.set(pageIdx, Math.ceil(estimatedPixelCount));
    this.reconcilePageSurfaceBudget();
    return true;
  }

  private releasePrefetchSurfaceReservation(pageIdx: number): void {
    if (!this.pendingPrefetchSurfaceReservations?.delete(pageIdx)) return;
    this.reconcilePageSurfaceBudget();
  }

  /** visible raster 뒤 actual 값이 달라졌다면 idle dispatch 시점의 예산으로 다시 판정한다. */
  private hasValidPrefetchSurfaceReservation(pageIdx: number, estimatedPixelCount: number): boolean {
    const expectedPixels = Math.ceil(estimatedPixelCount);
    if (this.pendingPrefetchSurfaceReservations?.get(pageIdx) !== expectedPixels) return false;
    const snapshot = this.pageSurfaceLru.snapshot();
    if (!snapshot.overBudgetMandatory && snapshot.totalAccountedPixels <= snapshot.pixelBudget) {
      return true;
    }
    this.pageRenderScheduler.recordPrefetchAdmissionRejected();
    this.releasePrefetchSurfaceReservation(pageIdx);
    return false;
  }

  private createPageRenderWork(
    pageIdx: number,
    rasterKey: string,
    priority: number,
    workClass: PageRenderWorkClass,
    generation: number,
    reservationPixels = 0,
  ): PageRenderWork {
    return {
      pageIndex: pageIdx,
      priority,
      rasterKey,
      workClass,
      isValid: () => {
        // 새 입력은 첫 zoom-changed frame보다 먼저 pending/animating을 바꾼다.
        // 그 틈에는 구 zoom/key/작업 세대가 같아도 raster를 시작하면 안 된다.
        // 거부한 작업은 최신 정착에서 다시 만들며 기존 surface/image job은 유지한다.
        if (this.disposed || generation !== this.renderWorkGeneration || this.isZoomPreviewActive()) {
          if (workClass === 'prefetch') this.releasePrefetchSurfaceReservation(pageIdx);
          return false;
        }
        const desired = workClass === 'visible'
          ? this.currentVisiblePages.includes(pageIdx)
          : this.currentRetainedPages.includes(pageIdx);
        const reservationValid = workClass !== 'prefetch'
          || this.hasValidPrefetchSurfaceReservation(pageIdx, reservationPixels);
        const valid = desired
          && reservationValid
          && this.pageSurfaceDescriptor(pageIdx)?.lookupKey === rasterKey;
        if (!valid && workClass === 'prefetch') this.releasePrefetchSurfaceReservation(pageIdx);
        return valid;
      },
      run: () => {
        try {
          this.renderScheduledPage(pageIdx, rasterKey);
        } finally {
          if (workClass === 'prefetch') this.releasePrefetchSurfaceReservation(pageIdx);
        }
      },
    };
  }

  private isPageZoomPreview(canvas: HTMLCanvasElement): boolean {
    const renderedZoom = Number(canvas.dataset.rhwpRenderedZoom);
    return Number.isFinite(renderedZoom) && renderedZoom > 0
      && renderedZoom !== this.viewportManager.getZoom();
  }

  private renderScheduledPage(pageIdx: number, rasterKey: string): void {
    if (this.pageSurfaceDescriptor(pageIdx)?.lookupKey !== rasterKey) return;
    const canvas = this.canvasPool.getCanvas(pageIdx);
    if (canvas) {
      if (canvas.dataset.rhwpSurfaceCacheLookupKey === rasterKey && !this.isPageZoomPreview(canvas)) {
        this.applySurfaceDecisionDiagnostics(pageIdx, canvas);
      } else if (!this.renderCanvas(pageIdx, canvas)) {
        this.discardActivePageSurface(pageIdx);
      }
    } else {
      this.renderPage(pageIdx);
    }
    // active DPR 전환은 renderPage를 거치지 않으므로 새 실제 surface 크기를 여기서 확정한다.
    this.reconcilePageSurfaceBudget();
    if (this.headerFooterEditState && this.currentVisiblePages.includes(pageIdx)) {
      this.renderHeaderFooterEditOverlays();
    }
  }

  /** HF 타겟을 구역 첫 페이지에 가상 투영하고 실제 적용 쪽을 함께 표시한다. */
  private handleHeaderFooterModeChanged(payload: unknown): void {
    // 여백 안내 꺾쇠는 main raster에 포함된다. mode가 바뀌면 offscreen bundle도 보수적으로 버린다.
    this.pageSurfaceLru.clear();
    const state = parseHeaderFooterModeChanged(payload);
    if (state === 'none') {
      this.headerFooterEditState = null;
      this.setPageMarginGuideEdges('both');
      this.removeHeaderFooterEditOverlays();
      return;
    }

    this.headerFooterEditState = state;
    // HF와 본문이 공유하는 경계에서는 본문 기준 꺾쇠 방향이 반대다.
    // 머리말은 본문 위쪽, 꼬리말은 본문 아래쪽 꺾쇠를 잠시 숨긴다.
    this.setPageMarginGuideEdges(state.mode === 'header' ? 'bottom' : 'top');
    if (!this.currentVisiblePages.includes(state.previewPage)) {
      const pageTop = this.virtualScroll.getPageOffset(state.previewPage);
      this.viewportManager.setScrollTop(Math.max(0, pageTop - this.virtualScroll.getPageGap()));
      this.updateVisiblePages('strict');
      return;
    }
    this.renderHeaderFooterEditOverlays();
  }

  private setPageMarginGuideEdges(edges: PageMarginGuideEdges): void {
    if (!this.pageRenderer.setPageMarginGuideEdges(edges)) return;
    for (const pageIdx of Array.from(this.canvasPool.activePages)) {
      const canvas = this.canvasPool.getCanvas(pageIdx);
      if (!canvas) continue;
      if (!this.renderCanvas(pageIdx, canvas)) this.canvasPool.release(pageIdx);
    }
  }

  private renderHeaderFooterEditOverlays(force = false): void {
    const state = this.headerFooterEditState;
    if (!state || this.pages.length === 0) {
      this.removeHeaderFooterEditOverlays();
      return;
    }

    const desiredPages = new Set<number>();
    for (const pageIdx of this.canvasPool.activePages) {
      const page = this.pages[pageIdx];
      if (!page) continue;
      const isPreview = pageIdx === state.previewPage;
      let isAppliedPage = false;
      try {
        const target = this.wasm.getHeaderFooterEditTarget(pageIdx, state.mode === 'header');
        isAppliedPage = target.sectionIndex === state.sectionIdx && target.applyTo === state.applyTo;
      } catch {
        // 현재 렌더된 HF가 없는 쪽은 연관 표시 대상에서 뺀다.
      }
      if (!isPreview && !isAppliedPage) continue;
      desiredPages.add(pageIdx);

      const zoom = this.viewportManager.getZoom();
      const overlayKey = [
        state.mode,
        state.sectionIdx,
        state.applyTo,
        isPreview ? 'representative' : 'related',
        zoom,
      ].join(':');
      const selector = `[data-rhwp-hf-edit-page="${pageIdx}"]`;
      const existing = this.scrollContent.querySelector<HTMLElement>(selector);
      if (!force && existing?.dataset.hfOverlayKey === overlayKey) {
        this.positionPageElement(existing, pageIdx);
        continue;
      }
      existing?.remove();

      const layer = document.createElement('div');
      layer.className = `hf-edit-surface-layer ${isPreview ? 'is-representative' : 'is-related'}`;
      layer.dataset.rhwpHfEditPage = String(pageIdx);
      layer.dataset.hfApplyTo = String(state.applyTo);
      layer.dataset.hfMode = state.mode;
      layer.dataset.hfOverlayKey = overlayKey;
      layer.setAttribute('aria-hidden', 'true');
      layer.style.width = `${page.width * zoom}px`;
      layer.style.height = `${page.height * zoom}px`;
      this.positionPageElement(layer, pageIdx);

      const band = resolveHeaderFooterBandBox(page, state.mode === 'header');
      const rawDpr = window.devicePixelRatio || 1;
      const renderScale = clampRenderScale(page, zoom * rawDpr);
      const dpr = renderScale / (zoom > 0 ? zoom : 1);
      if (isPreview) {
        const previewCanvas = document.createElement('canvas');
        previewCanvas.className = 'hf-edit-preview-canvas';
        try {
          this.wasm.renderHeaderFooterEditPreviewToCanvas(
            pageIdx,
            state.sectionIdx,
            state.mode === 'header',
            state.applyTo,
            previewCanvas,
            renderScale,
          );
          previewCanvas.style.width = `${previewCanvas.width / dpr}px`;
          previewCanvas.style.height = `${previewCanvas.height / dpr}px`;
          previewCanvas.style.clipPath = headerFooterClipPath(page, band, zoom);
          layer.appendChild(previewCanvas);
        } catch (error) {
          log.error('[CanvasView] HF 대표 편집 preview 렌더링 실패:', error);
        }
      }

      // 일반 페이지 본문 여백과 같은 Canvas 꺾쇠 렌더러를 그대로 사용한다.
      // 별도 CSS border를 쓰면 색·두께·확대 배율이 기존 페이지 가이드와 달라진다.
      const guideCanvas = document.createElement('canvas');
      guideCanvas.className = 'hf-edit-guide-canvas';
      guideCanvas.width = Math.max(1, Math.round(page.width * renderScale));
      guideCanvas.height = Math.max(1, Math.round(page.height * renderScale));
      guideCanvas.style.width = `${guideCanvas.width / dpr}px`;
      guideCanvas.style.height = `${guideCanvas.height / dpr}px`;
      // 공유 경계의 반대 방향 본문 꺾쇠는 숨겼으므로 HF 기준 네 모서리를 그린다.
      drawPageMarginGuideCorners(band, guideCanvas, renderScale, 'both', undefined, zoom);
      layer.appendChild(guideCanvas);

      const region = document.createElement('div');
      region.className = `hf-edit-region ${isPreview ? 'is-representative' : 'is-related'}`;
      region.style.left = `${band.x * zoom}px`;
      region.style.top = `${band.y * zoom}px`;
      region.style.width = `${band.width * zoom}px`;
      region.style.height = `${band.height * zoom}px`;
      layer.appendChild(region);

      if (isPreview) {
        const kind = state.mode === 'header' ? t('ui.tbHfLabel.header') : t('ui.tbHfLabel.footer');
        const badgeMetrics = resolveHeaderFooterBadgeMetrics(zoom);
        const badge = document.createElement('span');
        badge.className = 'hf-edit-badge';
        badge.textContent = `${kind}(${headerFooterApplyToLabel(state.applyTo)})`;
        badge.style.left = `${band.x * zoom}px`;
        badge.style.top = `${band.y * zoom}px`;
        badge.style.fontSize = `${badgeMetrics.fontSizePx}px`;
        badge.style.setProperty('--hf-edit-badge-gap', `${badgeMetrics.gapPx}px`);
        layer.appendChild(badge);
      }

      this.scrollContent.appendChild(layer);
    }
    this.scrollContent.querySelectorAll<HTMLElement>('[data-rhwp-hf-edit-page]')
      .forEach((element) => {
        const pageIdx = Number(element.dataset.rhwpHfEditPage);
        if (!desiredPages.has(pageIdx)) element.remove();
      });
  }

  private removeHeaderFooterEditOverlays(): void {
    this.scrollContent.querySelectorAll('[data-rhwp-hf-edit-page]').forEach((element) => element.remove());
  }

  private pageIndexFromPayload(payload: unknown): number | null {
    const value = typeof payload === 'object' && payload !== null && 'pageIndex' in payload
      ? (payload as { pageIndex?: unknown }).pageIndex
      : payload;
    return isDocumentIndex(value) ? value : null;
  }

  private setEditingPageIndex(pageIndex: number | null): void {
    if (this.editingPageIndex === pageIndex) return;
    this.editingPageIndex = pageIndex;
    this.updateActivePageSnapshot();
    // 눈금자는 순수 스크롤의 viewport fallback이 아니라 마지막 편집 focus를 따른다.
    // current-page-changed와 렌더 가시성은 위 active snapshot 계약을 계속 사용한다.
    this.eventBus.emit('focused-page-changed', pageIndex);
    if (this.viewportManager.isZoomRasterPending()) {
      this.viewportManager.finishPendingZoomRaster();
      return;
    }
    this.refreshRenderSurfacePlan(true);
    this.refreshPendingPageRenderWork();
  }

  /** focus의 동기 plan 교체가 아직 Canvas가 없는 queued page를 stale로 유실시키지 않게 한다. */
  private refreshPendingPageRenderWork(): void {
    const scheduler = this.pageRenderScheduler;
    if (!scheduler) return;
    const pending = scheduler.snapshot();
    if (pending.visibleQueued === 0 && pending.prefetchQueued === 0) return;

    // viewport/document가 그대로이므로 generation과 이미 예약된 frame/settle은 보존한다.
    // 기존 선택 예약만 반환한 뒤 최신 target 비용으로 다시 승인한다.
    this.pendingPrefetchSurfaceReservations?.clear();
    this.reconcilePageSurfaceBudget();
    const viewport = this.viewportManager.getViewportSize();
    const visible = this.currentVisiblePages;
    const visibleSet = new Set(visible);
    const centerPage = visible.length > 0
      ? this.virtualScroll.getPageAtPoint(
          this.viewportManager.getScrollX() + viewport.width / 2,
          this.viewportManager.getScrollY() + viewport.height / 2,
        )
      : null;
    scheduler.setDesiredWork(
      this.renderWorkGeneration,
      this.buildVisibleRenderWork(visible, centerPage, this.renderWorkGeneration),
      this.buildPrefetchRenderWork(
        this.currentRetainedPages.filter(page => !visibleSet.has(page)),
        visible,
        { direction: 0, speed: 0 },
        this.renderWorkGeneration,
      ),
      false,
    );
  }

  /** 캐럿·개체 선택과 스크롤이 공유하는 활성 페이지 판정·발행 관문. */
  private updateActivePageSnapshot(): void {
    const viewport = this.viewportManager.getViewportSize();
    const viewportCenterX = this.viewportManager.getScrollX() + viewport.width / 2;
    const viewportCenterY = this.viewportManager.getScrollY() + viewport.height / 2;
    const viewportPageIndex = this.currentVisiblePages.length > 0
      ? this.virtualScroll.getPageAtPoint(viewportCenterX, viewportCenterY)
      : null;
    const next = resolveActivePage({
      pageCount: this.virtualScroll.pageCount,
      visiblePages: this.currentVisiblePages,
      editingPageIndex: this.editingPageIndex,
      viewportPageIndex,
    });
    const snapshotChanged = !(
      next?.pageIndex === this.activePageSnapshot?.pageIndex
      && next?.source === this.activePageSnapshot?.source
    );

    this.activePageSnapshot = next;
    if (snapshotChanged) this.eventBus.emit('active-page-changed', next);
    // 전체 쪽 수·구역 쪽번호가 pagination으로 바뀔 수 있으므로 snapshot이 같아도
    // 기존 상태 표시줄 이벤트는 매 visible-page 갱신마다 유지한다.
    if (next) {
      this.eventBus.emit(
        'current-page-changed',
        next.pageIndex,
        this.virtualScroll.pageCount,
      );
    }
  }

  private cancelPendingPrefetch(): void {
    this.renderWorkGeneration += 1;
    this.pendingPrefetchSurfaceReservations?.clear();
    // 일부 prototype 단위 테스트와 문서 교체 초기화는 constructor가 만든 scheduler보다
    // 먼저 정리 경계를 재현한다. production 인스턴스에는 항상 존재하지만 정리 자체는
    // 멱등이어야 하므로 없는 경우도 안전하게 허용한다.
    this.pageRenderScheduler?.cancelAll();
    this.reconcilePageSurfaceBudget();
  }

  private refreshRenderSurfacePlan(
    rerenderChangedPages: boolean,
    phase: RenderSurfacePlanPhase = 'default',
  ): void {
    if (this.pages.length === 0 || this.currentRetainedPages.length === 0) {
      this.renderSurfacePlan = null;
      this.renderSurfaceDecisions.clear();
      this.pendingPrefetchSurfaceReservations?.clear();
      return;
    }

    const previousDecisions = this.renderSurfaceDecisions;
    const visibleSet = new Set(this.currentVisiblePages);
    const focusPage = this.editingPageIndex
      ?? this.activePageSnapshot?.pageIndex
      ?? this.currentVisiblePages[0]
      ?? 0;
    const layerCount = this.pageRenderer.getBackend() === 'canvaskit'
      ? 1
      : DEFAULT_CANVAS2D_LAYER_COUNT;
    const rawDpr = window.devicePixelRatio || 1;
    const renderProfile = this.pageRenderer.getRenderProfile();
    const environmentKey = `${rawDpr}:${layerCount}:${renderProfile}`;
    if (environmentKey !== this.renderSurfaceEnvironmentKey) {
      // 모니터 DPR/backend/profile이 바뀌면 이전 bucket은 새 환경의 hysteresis 근거가 아니다.
      this.previousEffectiveDpr.clear();
      this.renderSurfaceEnvironmentKey = environmentKey;
    }
    const plan = planRenderSurfaceBudget({
      pages: this.currentRetainedPages.flatMap((pageIndex) => {
        const page = this.pages[pageIndex];
        if (!page) return [];
        return [{
          pageIndex,
          width: page.width,
          height: page.height,
          layerCount: this.pageRenderer.getCanvasSurfaceLayerCount(pageIndex),
          visible: visibleSet.has(pageIndex),
          focused: this.editingPageIndex === pageIndex,
          distanceFromFocus: Math.abs(pageIndex - focusPage),
          lockedEffectiveDpr: phase === 'scrolling'
            ? this.activeSurfaceRequestedDpr(pageIndex)
            // 정착·줌·편집·resize 뒤 읽는 쪽은 예산이나 편집 focus와 무관하게 보호한다.
            // mandatory 초과 비용은 원장에 남기고 offscreen/cache/prefetch에서만 절감한다.
            : visibleSet.has(pageIndex)
              ? rawDpr
              : undefined,
        }];
      }),
      zoom: this.viewportManager.getZoom(),
      rawDpr,
      layerCount,
      renderProfile,
      previousEffectiveDpr: this.previousEffectiveDpr,
    });
    const nextDecisions = new Map(
      plan.decisions.map(decision => [decision.pageIndex, decision]),
    );
    this.renderSurfacePlan = plan;
    this.renderSurfaceDecisions = nextDecisions;
    for (const decision of plan.decisions) {
      this.previousEffectiveDpr.set(decision.pageIndex, decision.effectiveDpr);
    }

    if (!rerenderChangedPages) {
      this.reconcilePageSurfaceBudget();
      for (const pageIndex of this.canvasPool.activePages) {
        const canvas = this.canvasPool.getCanvas(pageIndex);
        const descriptor = this.pageSurfaceDescriptor(pageIndex);
        if (!canvas || !descriptor) continue;
        if (canvas.dataset.rhwpSurfaceCacheLookupKey === descriptor.lookupKey) {
          this.applySurfaceDecisionDiagnostics(pageIndex, canvas);
        }
      }
      return;
    }
    for (const pageIndex of this.canvasPool.activePages) {
      const before = previousDecisions.get(pageIndex);
      const after = nextDecisions.get(pageIndex);
      if (!after) continue;
      const page = this.pages[pageIndex];
      const zoom = this.viewportManager.getZoom();
      const beforeScale = before && page
        ? clampRenderScale(page, zoom * before.effectiveDpr)
        : null;
      const afterScale = page
        ? clampRenderScale(page, zoom * after.effectiveDpr)
        : null;
      // tier label만 바뀌고 실제 bitmap scale이 같으면 raster 결과도 같으므로 다시 그리지 않는다.
      const changed = beforeScale === null
        || afterScale === null
        || Math.abs(beforeScale - afterScale) > 0.001;
      const canvas = this.canvasPool.getCanvas(pageIndex);
      if (!canvas) continue;
      const renderedZoom = Number(canvas.dataset.rhwpRenderedZoom);
      const staleZoom = Number.isFinite(renderedZoom) && renderedZoom > 0 && renderedZoom !== zoom;
      // deferred 갱신은 계획만 먼저 교체할 수 있다. 계획이 같아졌어도 실제
      // 표면이 구 DPR에 남아 있으면 strict 갱신에서 paint를 완료해야 한다.
      const renderedScale = Number(canvas.dataset.rhwpRenderScale);
      const staleScale = afterScale !== null && Number.isFinite(renderedScale)
        && renderedScale > 0 && Math.abs(renderedScale - afterScale) > 0.001;
      if (changed || staleZoom || staleScale) {
        // raster에 실패한 쪽을 active로 남기면 다음 visibility 갱신이 has()로 건너뛰어
        // 빈 canvas가 그대로 보인다. 이미 붙어 있던 surface의 실패 계약에 맞춘다.
        if (!this.renderCanvas(pageIndex, canvas)) this.discardActivePageSurface(pageIndex);
      } else {
        // 가시성만 바뀐 페이지는 다시 raster하지 않고 진단값만 현재 plan에 맞춘다.
        this.applySurfaceDecisionDiagnostics(pageIndex, canvas);
      }
    }
    this.reconcilePageSurfaceBudget();
  }

  private activeSurfaceRequestedDpr(pageIndex: number): number | undefined {
    const canvas = this.canvasPool.getCanvas(pageIndex);
    const value = Number(canvas?.dataset.rhwpRequestedDpr);
    return Number.isFinite(value) && value > 0 ? value : undefined;
  }

  private applySurfaceDecisionDiagnostics(pageIdx: number, canvas: HTMLCanvasElement): void {
    const decision = this.renderSurfaceDecisions.get(pageIdx);
    const plan = this.renderSurfacePlan;
    canvas.dataset.rhwpSurfaceVisible = decision?.visible ? 'true' : 'false';
    canvas.dataset.rhwpSurfaceLayerCount = String(decision?.layerCount ?? 1);
    canvas.dataset.rhwpEstimatedSurfaceBytes = String(decision?.surfaceBytes ?? 0);
    canvas.dataset.rhwpEstimatedVisibleSurfaceBytes = String(
      (plan?.visibleSurfacePixels ?? 0) * 4,
    );
    canvas.dataset.rhwpEstimatedRetainedSurfaceBytes = String(
      (plan?.retainedSurfacePixels ?? 0) * 4,
    );
    canvas.dataset.rhwpSurfaceBudgetState = plan?.withinBudget === false ? 'exceeded' : 'within';
  }

  private pageSurfaceDescriptor(pageIdx: number): PageSurfaceDescriptor | null {
    const page = this.pages[pageIdx];
    const decision = this.renderSurfaceDecisions.get(pageIdx);
    if (!page || !decision) return null;
    const zoom = this.viewportManager.getZoom();
    const renderScale = clampRenderScale(page, zoom * decision.effectiveDpr);
    // PageInfo와 실제 layer tree의 소수 정밀도가 다를 수 있으므로 생성 전 예약은 각 축 1px을 더 잡는다.
    // 생성 뒤에는 실제 Canvas 정수 치수 합으로 즉시 reconcile한다.
    const estimatedWidth = Math.max(1, Math.ceil(page.width * renderScale) + 1);
    const estimatedHeight = Math.max(1, Math.ceil(page.height * renderScale) + 1);
    const identity = this.screenRevision?.pageKeys.get(pageIdx) ?? this.screenRevision?.surfaceKey
      ?? this.activeRendererDecisionKey
      ?? `${this.wasm.documentDigest ?? 'document:none'}|generation:${this.wasm.documentGeneration}`;
    const lookupKey = [
      identity,
      `page:${pageIdx}`,
      `geometry:${page.width}x${page.height}`,
      `backend:${this.pageRenderer.getBackend()}`,
      `profile:${this.pageRenderer.getRenderProfile()}`,
      `scale:${renderScale}`,
      `layers:${decision.layerCount}`,
    ].join('|');
    return {
      lookupKey,
      estimatedPixelCount: estimatedWidth * estimatedHeight * decision.layerCount,
    };
  }

  private pageSurfaceElements(pageIdx: number, mainCanvas: HTMLCanvasElement): HTMLElement[] {
    const page = String(pageIdx);
    return Array.from(this.scrollContent.children).filter((element): element is HTMLElement => (
      element === mainCanvas
      || (element instanceof HTMLElement && element.dataset.rhwpOverlayPage === page)
    ));
  }

  private applyPageSurfaceCssSize(
    pageIdx: number,
    mainCanvas: HTMLCanvasElement,
    zoom: number,
  ): void {
    const page = this.pages[pageIdx];
    if (!page) return;
    const cssWidth = `${page.width * zoom}px`;
    const cssHeight = `${page.height * zoom}px`;
    // physical canvas 축은 정수라 fractional DPR(예: 1.5)에서 width / DPR로
    // CSS 크기를 역산하면 최대 1px 미만의 page box 점프가 생긴다. 가상 배치가
    // 사용하는 논리 크기를 모든 layer에 다시 적용해 DPR 교체가 layout을 건드리지 않게 한다.
    for (const element of this.pageSurfaceElements(pageIdx, mainCanvas)) {
      element.style.width = cssWidth;
      element.style.height = cssHeight;
      this.applyCanvasRasterFilter(element, pageIdx, zoom);
    }
  }

  private applyCanvasRasterFilter(element: HTMLElement, pageIdx: number, zoom: number): void {
    const page = this.pages[pageIdx];
    if (!page || element.tagName !== 'CANVAS') return;
    const canvas = element as HTMLCanvasElement;
    const dpr = globalThis.devicePixelRatio || 1;
    const paper = page.printSize && this.pageRenderer.getRenderProfile() === 'print'
      ? page.printSize : page;
    const preserveRasterSamples = this.pageRenderer?.getRenderProfile?.() !== 'print'
      || this.pageRenderer.hasRasterContent(pageIdx) !== false;
    const ownsDeviceAxis = (actual: number, logical: number): boolean => (
      Number.isFinite(logical) && logical > 0
      && (actual === Math.floor(logical) || actual === Math.ceil(logical))
    );
    // 조판·paint가 장치 해상도로 만든 표본은 소수 CSS 크기에 표시할 때 다시
    // 평균하지 않는다. 정수 축 반올림만 허용하며 실제 축소 예산·미리보기는 보간한다.
    // 논리 page box와 DOM 그림의 원본 필터는 바꾸지 않는다.
    // Print의 정수 point 종이와 원본 편집 크기는 다를 수 있다. 표본의
    // 소유만 공통 paint 종이에 대조하고 CSS·스크롤의 논리 크기는 유지한다.
    // 그림이 없는 Print 쪽은 선과 글자만 raster한 표면이다. 소수 CSS 합성에서
    // 최근접 표본을 복제하면 가는 괘선의 coverage가 달라지므로 일반 보간을 유지한다.
    canvas.style.imageRendering = preserveRasterSamples
      && ownsDeviceAxis(canvas.width, paper.width * zoom * dpr)
      && ownsDeviceAxis(canvas.height, paper.height * zoom * dpr) ? 'crisp-edges' : 'auto';
  }

  private pageSurfaceShape(elements: readonly HTMLElement[], mainCanvas: HTMLCanvasElement): string {
    return elements.map((element) => {
      const kind = element === mainCanvas
        ? 'main'
        : element.dataset.rhwpLayerKind ?? element.dataset.rhwpOverlay ?? element.tagName.toLowerCase();
      return element instanceof HTMLCanvasElement
        ? `${kind}:${element.width}x${element.height}`
        : `${kind}:dom`;
    }).join(',');
  }

  private actualPageSurfacePixels(elements: readonly HTMLElement[]): number {
    return elements.reduce((sum, element) => (
      element instanceof HTMLCanvasElement ? sum + element.width * element.height : sum
    ), 0);
  }

  private detachCompletedPageSurface(pageIdx: number): PageSurfaceBundle | null {
    const mainCanvas = this.canvasPool.getCanvas(pageIdx);
    const actualLookupKey = mainCanvas?.dataset.rhwpSurfaceCacheLookupKey;
    if (
      !mainCanvas
      || !actualLookupKey
      || !this.pageRenderer.isPageSurfaceComplete(this.scrollContent, pageIdx)
    ) return null;

    this.removeGridOverlay(pageIdx);
    this.scrollContent.querySelector(`[data-rhwp-hf-edit-page="${pageIdx}"]`)?.remove();
    const elements = this.pageRenderer.detachPageSurfaceElements(
      this.scrollContent,
      pageIdx,
      mainCanvas,
    );
    const detachedMain = this.canvasPool.detach(pageIdx);
    if (detachedMain !== mainCanvas) {
      this.pageRenderer.attachPageSurfaceElements(this.scrollContent, elements);
      return null;
    }
    const pixelCount = this.actualPageSurfacePixels(elements);
    const key = `${actualLookupKey}|surfaces:${this.pageSurfaceShape(elements, mainCanvas)}`;
    return {
      key,
      lookupKey: actualLookupKey,
      pageIndex: pageIdx,
      pixelCount,
      mainCanvas,
      elements,
      leaseId: ++this.nextSurfaceLeaseId,
    };
  }

  private discardActivePageSurface(pageIdx: number): void {
    this.pageRenderer.cancelReRender(pageIdx);
    this.pageRenderer.removePageLayers(this.scrollContent, pageIdx);
    this.pageRenderer.releasePageDiagnostics(pageIdx);
    this.removeGridOverlay(pageIdx);
    this.scrollContent.querySelector(`[data-rhwp-hf-edit-page="${pageIdx}"]`)?.remove();
    this.canvasPool.release(pageIdx);
  }

  private disposeCachedPageSurface(bundle: PageSurfaceBundle): void {
    this.pageRenderer.cancelReRender(bundle.pageIndex);
    this.pageRenderer.removePageLayers(this.scrollContent, bundle.pageIndex);
    this.pageRenderer.releasePageDiagnostics(bundle.pageIndex);
    for (const element of bundle.elements) {
      element.remove();
      if (element !== bundle.mainCanvas && element instanceof HTMLCanvasElement) {
        element.width = 0;
        element.height = 0;
      }
    }
    this.canvasPool.releaseDetached(bundle.mainCanvas);
  }

  private restoreCachedPageSurface(bundle: PageSurfaceBundle): void {
    this.canvasPool.adopt(bundle.pageIndex, bundle.mainCanvas);
    this.pageRenderer.attachPageSurfaceElements(this.scrollContent, bundle.elements);
    for (const element of bundle.elements) this.positionPageElement(element, bundle.pageIndex);
    bundle.mainCanvas.dataset.rhwpSurfaceCacheLease = String(bundle.leaseId);
    this.applySurfaceDecisionDiagnostics(bundle.pageIndex, bundle.mainCanvas);
    this.renderGridOverlay(bundle.pageIndex, bundle.mainCanvas);
  }

  /** 기존 active surface와 다음 raster 중 큰 비용을 같은 원장에 예약한다. */
  private activePageSurfaceReservation(pageIdx: number, estimatedPixels: number, lookupKey: string): number {
    const canvas = this.canvasPool.getCanvas(pageIdx);
    if (!canvas) return 0;
    const actualPixels = Number(canvas.dataset.rhwpActualSurfacePixels);
    const renderedZoom = Number(canvas.dataset.rhwpRenderedZoom);
    const staleZoom = Number.isFinite(renderedZoom) && renderedZoom > 0
      && renderedZoom !== this.viewportManager.getZoom();
    const knownActual = Number.isFinite(actualPixels) && actualPixels > 0;
    // in-place 전환은 old+new 복제 대신 큰 쪽을 예약한다. 축소 중 구 preview도 실제 비용이다.
    return staleZoom && knownActual
      ? Math.max(actualPixels, estimatedPixels)
      : canvas.dataset.rhwpSurfaceCacheLookupKey === lookupKey && knownActual ? actualPixels : estimatedPixels;
  }

  /** 줌 preview 보존이 offscreen의 retained-transition admission 우회가 되지 않게 한다. */
  private trimOffscreenZoomSurfaces(visiblePages: ReadonlySet<number>): void {
    const snapshot = this.pageSurfaceLru.snapshot();
    let reservedPixels = snapshot.reservedPixels;
    if (reservedPixels <= snapshot.pixelBudget) return;
    const first = this.currentVisiblePages[0] ?? 0;
    const last = this.currentVisiblePages[this.currentVisiblePages.length - 1] ?? first;
    const distance = (page: number) => Math.max(first - page, page - last, 0);
    const optionalPages = this.canvasPool.activePages
      .filter(page => !visiblePages.has(page))
      .sort((a, b) => distance(b) - distance(a) || b - a);
    for (const pageIdx of optionalPages) {
      if (reservedPixels <= snapshot.pixelBudget) break;
      const descriptor = this.pageSurfaceDescriptor(pageIdx);
      if (!descriptor) continue;
      reservedPixels -= this.activePageSurfaceReservation(
        pageIdx, descriptor.estimatedPixelCount, descriptor.lookupKey,
      );
      this.cancelPendingTextEditRefresh(pageIdx);
      this.cancelTextEditStaticLayerVerification(pageIdx);
      const bundle = this.detachCompletedPageSurface(pageIdx);
      if (bundle) {
        // 예산 초과분은 LRU에 다시 넣지 않는다. focus/문서 상태가 아닌 bitmap 소유권만 반환한다.
        this.disposeCachedPageSurface(bundle);
      } else {
        const canvas = this.canvasPool.getCanvas(pageIdx);
        const elements = canvas ? this.pageSurfaceElements(pageIdx, canvas) : [];
        this.discardActivePageSurface(pageIdx);
        // 미완료 layer도 DOM 제거/GC에만 의존하지 않고 backing store를 명시 반환한다.
        for (const element of elements) {
          if (element instanceof HTMLCanvasElement) { element.width = 0; element.height = 0; }
        }
      }
    }
    this.reconcilePageSurfaceBudget();
  }

  private reconcilePageSurfaceBudget(): void {
    const lru = this.pageSurfaceLru;
    if (!lru) return;
    const plan = this.renderSurfacePlan;
    if (!plan) {
      lru.reconcile(DEFAULT_RETAINED_SURFACE_PIXEL_BUDGET, 0);
      return;
    }
    let reservedPixels = 0;
    const visiblePages = new Set(this.currentVisiblePages);
    for (const decision of plan.decisions) {
      const descriptor = this.pageSurfaceDescriptor(decision.pageIndex);
      if (!descriptor) continue;
      const activeCanvas = this.canvasPool.getCanvas(decision.pageIndex);
      if (activeCanvas) {
        reservedPixels += this.activePageSurfaceReservation(
          decision.pageIndex, descriptor.estimatedPixelCount, descriptor.lookupKey,
        );
      } else if (visiblePages.has(decision.pageIndex) && !lru.hasLookup(descriptor.lookupKey)) {
        reservedPixels += descriptor.estimatedPixelCount;
      }
    }
    for (const [pageIdx, pixels] of this.pendingPrefetchSurfaceReservations ?? []) {
      const descriptor = this.pageSurfaceDescriptor(pageIdx);
      if (!descriptor) continue;
      const activeCanvas = this.canvasPool.getCanvas(pageIdx);
      if (activeCanvas || lru.hasLookup(descriptor.lookupKey)) continue;
      reservedPixels += pixels;
    }
    lru.reconcile(plan.retainedPixelBudget, reservedPixels);
  }

  getPageSurfaceCacheDiagnostics(): PageSurfaceLruSnapshot {
    return this.pageSurfaceLru.snapshot();
  }

  getPageRenderSchedulerDiagnostics(): PageRenderSchedulerSnapshot {
    return this.pageRenderScheduler.snapshot();
  }

  private deferRenderUntilRendererReady(): boolean {
    if (!this.rendererSelectionPending) return false;
    this.rendererRefreshDeferred = true;
    return true;
  }

  /** 단일 페이지를 렌더링하거나 정확한 detached bundle을 재부착한다. */
  private renderPage(pageIdx: number): void {
    if (this.deferRenderUntilRendererReady()) return;
    const descriptor = this.pageSurfaceDescriptor(pageIdx);
    if (descriptor) {
      const cached = this.pageSurfaceLru.takeLookup(descriptor.lookupKey);
      if (cached) {
        this.restoreCachedPageSurface(cached);
        this.reconcilePageSurfaceBudget();
        return;
      }
      // 같은 page의 다른 DPR/backend/revision surface는 정확한 hit가 아니며 headroom을 점유하지 않는다.
      this.pageSurfaceLru.deletePage(pageIdx);
    }

    const canvas = this.canvasPool.acquire(pageIdx);
    if (!canvas.parentElement) this.scrollContent.appendChild(canvas);
    if (!this.renderCanvas(pageIdx, canvas)) {
      this.canvasPool.release(pageIdx);
    }
    this.reconcilePageSurfaceBudget();
  }

  /** 기존 canvas를 유지한 채 페이지 내용을 다시 그린다. */
  private renderCanvas(
    pageIdx: number,
    canvas: HTMLCanvasElement,
    renderContext: PageRenderContext = {},
    preparedTree?: PageLayerTree,
  ): boolean {
    if (this.deferRenderUntilRendererReady()) return true;
    const zoom = this.viewportManager.getZoom();
    const rawDpr = window.devicePixelRatio || 1;

    const pageInfo = this.pages[pageIdx];
    if (!pageInfo) {
      log.error(`[CanvasView] 페이지 ${pageIdx} 정보가 없습니다`);
      return false;
    }
    if (!this.renderSurfaceDecisions.has(pageIdx)) {
      this.refreshRenderSurfacePlan(false);
    }
    const surfaceDecision = this.renderSurfaceDecisions.get(pageIdx);
    const requestedDpr = surfaceDecision?.effectiveDpr ?? rawDpr;
    // iOS/WebKit과 GPU surface가 감당하기 어려운 물리 픽셀 수를 중앙 정책으로 제한한다.
    const renderScale = clampRenderScale(pageInfo, zoom * requestedDpr);
    const dpr = renderScale / (zoom > 0 ? zoom : 1);

    // Canvas를 DOM에 추가하고 위치를 설정한다
    this.positionPageElement(canvas, pageIdx);

    // WASM이 Canvas 크기를 자동 설정한다 (물리 픽셀 = 페이지크기 × zoom × DPR)
    let renderResult: PageRenderResult = { needsTextEditStaticLayerVerification: false };
    let renderedCanvas = canvas;
    const rendererDecisionKey = this.activeRendererDecisionKey;
    const rendererEpoch = this.rendererSelectionEpoch;
    try {
      if (this.pageRenderer.getBackend() === 'canvaskit' && !preparedTree) {
        const existing = this.canvasKitResourcePreparations.get(canvas);
        if (existing && existing.decisionKey === rendererDecisionKey && existing.pageIdx === pageIdx) {
          return true;
        }
        const { tree, pending } = this.pageRenderer.prepareCanvasKitPageResources(pageIdx);
        if (pending) {
          const current = () => !this.disposed && rendererEpoch === this.rendererSelectionEpoch
            && this.activeRendererDecisionKey === rendererDecisionKey
            && this.canvasKitResourcePreparations.get(canvas) === job
            && this.canvasPool.getCanvas(pageIdx) === canvas && !!canvas.parentElement;
          const completion = pending.then(() => {
            if (!current()) return;
            if (!this.renderCanvas(pageIdx, canvas, renderContext, tree)) this.canvasPool.release(pageIdx);
          }, error => {
            if (!current()) return;
            this.canvasPool.release(pageIdx);
            if (rendererDecisionKey) this.scheduleCanvasKitFallback(error, rendererDecisionKey, 'resource');
          }).finally(() => {
            if (this.canvasKitResourcePreparations.get(canvas) === job) {
              this.canvasKitResourcePreparations.delete(canvas);
            }
          });
          const job = { decisionKey: rendererDecisionKey, pageIdx, completion };
          this.canvasKitResourcePreparations.set(canvas, job);
          return true;
        }
        preparedTree = tree;
      }
      renderResult = this.pageRenderer.renderPage(pageIdx, canvas, renderScale, zoom, dpr, renderContext, preparedTree);
      if (renderResult.renderedCanvas && renderResult.renderedCanvas !== canvas) {
        renderedCanvas = renderResult.renderedCanvas;
        this.canvasPool.replace(pageIdx, canvas, renderedCanvas);
      }
      renderedCanvas.classList.add('document-page-canvas');
      const canvaskitDiagnostics = this.pageRenderer.getBackend() === 'canvaskit'
        ? this.pageRenderer.getCanvasKitRenderDiagnostics(pageIdx)
        : null;
      if (
        canvaskitDiagnostics
        && !canvaskitDiagnostics.passesRuntimeReadinessGate
        && rendererDecisionKey
        && this.rendererSession.isAutoRequest()
      ) {
        const details = [
          `blockers=${canvaskitDiagnostics.readinessBlockers.join(',') || 'unknown'}`,
          canvaskitDiagnostics.lastRenderError
            ? `error=${canvaskitDiagnostics.lastRenderError}`
            : null,
          canvaskitDiagnostics.lastUnexpectedUnsupportedOps.length > 0
            ? `unexpectedOps=${canvaskitDiagnostics.lastUnexpectedUnsupportedOps.join(',')}`
            : null,
        ].filter((detail): detail is string => detail !== null).join('; ');
        this.pageRenderer.removePageLayers(this.scrollContent, pageIdx);
        this.removeGridOverlay(pageIdx);
        this.scheduleCanvasKitFallback(
          new Error(`CanvasKit runtime readiness gate failed (${details})`),
          rendererDecisionKey,
          'runtime',
        );
        return false;
      }
    } catch (e) {
      log.error(`[CanvasView] 페이지 ${pageIdx} 렌더링 실패:`, e);
      this.pageRenderer.removePageLayers(this.scrollContent, pageIdx);
      this.removeGridOverlay(pageIdx);
      if (this.pageRenderer.getBackend() === 'canvaskit' && rendererDecisionKey) {
        this.scheduleCanvasKitFallback(e, rendererDecisionKey,
          e instanceof CanvasKitImageCapacityError ? 'capacity' : 'resource');
      } else if (this.pageRenderer.getBackend() === 'canvas2d') {
        this.scheduleCanvasMetricRecovery(e);
      }
      return false;
    }

    // CSS 표시 크기는 논리 page geometry를 따른다. physical canvas 정수 반올림은
    // 화질에만 영향을 주고 page box·scroll·ruler geometry를 바꾸면 안 된다.
    this.applyPageSurfaceCssSize(pageIdx, renderedCanvas, zoom);
    renderedCanvas.style.transformOrigin = '';
    renderedCanvas.dataset.rhwpRenderedZoom = String(zoom);
    renderedCanvas.dataset.rhwpRenderTier = surfaceDecision?.tier ?? 'screen';
    renderedCanvas.dataset.rhwpRenderBucket = String(dpr);
    renderedCanvas.dataset.rhwpRequestedDpr = String(requestedDpr);
    renderedCanvas.dataset.rhwpRenderScale = String(renderScale);
    renderedCanvas.dataset.rhwpRawDpr = String(rawDpr);
    renderedCanvas.dataset.rhwpEffectiveDpr = String(dpr);
    this.applySurfaceDecisionDiagnostics(pageIdx, renderedCanvas);
    const surfaceDescriptor = this.pageSurfaceDescriptor(pageIdx);
    const surfaceElements = this.pageSurfaceElements(pageIdx, renderedCanvas);
    const actualSurfacePixels = this.actualPageSurfacePixels(surfaceElements);
    renderedCanvas.dataset.rhwpActualSurfacePixels = String(actualSurfacePixels);
    if (surfaceDescriptor) {
      renderedCanvas.dataset.rhwpSurfaceCacheLookupKey = surfaceDescriptor.lookupKey;
      renderedCanvas.dataset.rhwpSurfaceCacheKey = `${surfaceDescriptor.lookupKey}|surfaces:${this.pageSurfaceShape(surfaceElements, renderedCanvas)}`;
    } else {
      delete renderedCanvas.dataset.rhwpSurfaceCacheLookupKey;
      delete renderedCanvas.dataset.rhwpSurfaceCacheKey;
    }
    this.renderGridOverlay(pageIdx, renderedCanvas);
    if (renderResult.needsTextEditStaticLayerVerification) {
      this.scheduleTextEditStaticLayerVerification(pageIdx);
    } else if (renderContext.reason !== 'text-edit') {
      this.cancelTextEditStaticLayerVerification(pageIdx);
    }
    return true;
  }

  private scheduleCanvasMetricRecovery(error: unknown): void {
    const documentGeneration = this.wasm.documentGeneration;
    const fontGeneration = this.wasm.canvasMetricFontGeneration;
    const epoch = this.rendererSelectionEpoch;
    const isCurrent = (): boolean => !this.disposed
      && epoch === this.rendererSelectionEpoch
      && documentGeneration === this.wasm.documentGeneration
      && fontGeneration === this.wasm.canvasMetricFontGeneration
      && this.pageRenderer.getBackend() === 'canvas2d';
    const recovery = this.canvasMetricRecovery.recover(error, {
      key: `${documentGeneration}:${fontGeneration}`,
      isCurrent,
      invalidate: () => this.wasm.invalidateCanvasMetrics(),
      prepare: guard => this.wasm.prepareCanvasMetrics('canvas2d', guard),
      repaint: () => {
        this.pageRenderer.invalidateDocumentRevision();
        this.refreshPages();
        this.eventBus.emit('document-layout-refreshed', { source: 'canvas-metrics' });
      },
      report: failure => log.error('[CanvasView] Canvas metrics 재준비 실패:', failure),
    });
    this.initialPaintRecoveries?.push(recovery);
  }

  private scheduleCanvasKitFallback(
    error: unknown,
    expectedDecisionKey: string,
    kind: 'resource' | 'runtime' | 'capacity',
  ): void {
    if (this.activeRendererDecisionKey !== expectedDecisionKey
      || this.pendingRendererFallback?.diagnostics.decisionKey === expectedDecisionKey) return;
    // Both auto and explicitly selected CanvasKit need a renderable page when
    // the bounded browser-image working set cannot be replayed synchronously.
    const selection = kind === 'capacity'
      ? this.rendererSession.fallbackFromPreparationFailure(error)
      : kind === 'resource'
      ? this.rendererSession.fallbackFromResourceFailure(error, expectedDecisionKey)
      : this.rendererSession.fallbackFromRuntimeFailure(error, expectedDecisionKey);
    if (!selection) return;
    this.pendingRendererFallback = selection;
    const current = () => !this.disposed && this.pendingRendererFallback === selection
      && this.rendererSession.isCurrent(selection);
    const recovery = Promise.resolve().then(async () => {
      if (!current()) return;
      await this.wasm.prepareCanvasMetrics(selection.backend, current);
      if (!current()) return;
      this.applyRendererSelection(selection);
      this.recalcLayout();
      this.cancelPendingTextEditRefresh();
      this.cancelTextEditStaticLayerVerification();
      this.releaseAllRenderedPages();
      this.pageRenderer.cancelAll();
      this.updateVisiblePages('strict');
    }).finally(() => {
      if (this.pendingRendererFallback === selection) this.pendingRendererFallback = null;
    });
    this.initialPaintRecoveries?.push(recovery);
  }

  /** 뷰포트 리사이즈 처리 */
  private onViewportResize(): void {
    const nextViewport = this.viewportManager.getViewportSize();
    const deferZoomResize = this.isZoomPreviewActive();
    if (deferZoomResize
      && nextViewport.width === this.layoutViewportSize.width
      && nextViewport.height === this.layoutViewportSize.height) return;
    // 자동 열 전환의 scrollbar는 폭과 높이 모두를 바꿀 수 있다. preview 도중에는
    // 실제 창 resize도 좌표만 바로 맞추고, 최신 visible의 raster는 마지막 줌 정착에 맡긴다.
    const zoomInterrupted = deferZoomResize
      ? false : this.viewportManager.cancelPendingZoomRaster();
    if (this.pages.length === 0) {
      this.layoutViewportSize = nextViewport;
      this.updateVisiblePages('resize');
      return;
    }

    // [#6902] 문서 교체가 부른 리사이즈에는 앵커를 걸지 않는다 — 보존할 읽던 자리가
    // 없는데도 이전 기하 기준으로 스크롤을 옮겨 한 프레임 튄다.
    const suppressAnchor = this.suppressResizeScrollAnchor;
    this.suppressResizeScrollAnchor = false;

    const previousViewport = this.layoutViewportSize;
    const canPreserveCenter =
      !suppressAnchor && previousViewport.width > 0 && previousViewport.height > 0;
    const scrollLeft = this.viewportManager.getScrollX();
    const scrollTop = this.viewportManager.getScrollY();
    const focusPage = canPreserveCenter
      ? this.virtualScroll.getPageAtPoint(
        scrollLeft + previousViewport.width / 2,
        scrollTop + previousViewport.height / 2,
      )
      : 0;
    const oldBox = canPreserveCenter
      ? this.getZoomPageBox(focusPage, previousViewport.width)
      : null;

    // 그리드 모드에서 열 수가 바뀔 수 있으므로 레이아웃 재계산
    const wasGrid = this.virtualScroll.isGridMode();
    this.recalcLayout();
    const isGrid = this.virtualScroll.isGridMode();

    if (oldBox) {
      const newBox = this.getZoomPageBox(focusPage, nextViewport.width);
      const nextScroll = calculateAnchoredScroll(
        oldBox,
        newBox,
        {
          width: previousViewport.width,
          height: previousViewport.height,
          scrollLeft,
          scrollTop,
        },
        CENTER_ZOOM_ANCHOR,
        nextViewport,
      );
      this.viewportManager.setScrollLeft(this.clampScrollLeft(nextScroll.scrollLeft));
      this.viewportManager.setScrollTop(nextScroll.scrollTop);
    } else {
      this.viewportManager.setScrollLeft(
        this.virtualScroll.getCenteredScrollLeft(nextViewport.width),
      );
    }

    if (deferZoomResize) {
      this.cancelPendingPrefetch();
      return;
    }

    if (wasGrid || isGrid || zoomInterrupted) {
      // 그리드 관련 변경 시 전체 재렌더링
      this.cancelPendingTextEditRefresh();
      this.cancelTextEditStaticLayerVerification();
      this.releaseAllRenderedPages();
      this.pageRenderer.cancelAll();
    }
    this.updateVisiblePages('resize');
  }

  /**
   * [#3591] 앵커 계산 결과를 실제 스크롤 가능 범위로 가둔다.
   *
   * 팬 여백이 창 폭 100% 이던 시절에는 오버슈트를 여백이 흡수했지만, 여백이
   * 얇아지면 계산값이 범위를 넘을 수 있다(브라우저는 대입 시 클램프하므로 화면은
   * 안전하나, 이후 계산이 어긋난 값을 근거로 삼는 것을 막는다). 콘텐츠가 창보다
   * 좁으면 스크롤 여지가 없으므로 0 이다.
   */
  private clampScrollLeft(value: number): number {
    const viewportWidth = this.viewportManager.getViewportSize().width;
    const maxScroll = Math.max(0, this.virtualScroll.getTotalWidth() - viewportWidth);
    return Math.max(0, Math.min(value, maxScroll));
  }

  private getZoomPageBox(pageIdx: number, viewportWidth: number): ZoomPageBox {
    const layoutWidth = Math.max(viewportWidth, this.virtualScroll.getTotalWidth());
    return {
      left: this.virtualScroll.getPageLeftResolved(pageIdx, layoutWidth),
      top: this.virtualScroll.getPageOffset(pageIdx),
      width: this.virtualScroll.getPageWidth(pageIdx),
      height: this.virtualScroll.getPageHeight(pageIdx),
    };
  }

  /** 줌 변경 처리 */
  private onZoomChanged(zoom: number, anchor: ZoomAnchor): void {
    if (this.pages.length === 0) return;

    const scrollTop = this.viewportManager.getScrollY();
    const scrollLeft = this.viewportManager.getScrollX();
    const { width: vpWidth, height: vpHeight } = this.viewportManager.getViewportSize();
    const anchorDocumentX = scrollLeft + vpWidth * anchor.x;
    const anchorDocumentY = scrollTop + vpHeight * anchor.y;
    const focusPage = this.virtualScroll.getPageAtPoint(anchorDocumentX, anchorDocumentY);
    const oldBox = this.getZoomPageBox(focusPage, vpWidth);

    this.recalcLayout();

    const newBox = this.getZoomPageBox(focusPage, vpWidth);
    const nextScroll = calculateAnchoredScroll(
      oldBox,
      newBox,
      {
        width: vpWidth,
        height: vpHeight,
        scrollLeft,
        scrollTop,
      },
      anchor,
    );
    this.viewportManager.setScrollLeft(this.clampScrollLeft(nextScroll.scrollLeft));
    this.viewportManager.setScrollTop(nextScroll.scrollTop);

    this.eventBus.emit('zoom-level-display', zoom);

    if (this.isZoomPreviewActive()) {
      this.cancelPendingTextEditRefresh();
      this.cancelTextEditStaticLayerVerification();
      this.cancelPendingPrefetch();
      // recalcLayout()이 이미 새 geometry로 preview를 적용했다. 앵커 scroll 복원은
      // 콘텐츠 내부의 preview 좌표를 바꾸지 않으므로 같은 요소를 다시 순회하지 않는다.
      return;
    }

    this.renderSettledZoom();
  }

  private isZoomPreviewActive(): boolean {
    return this.viewportManager.isZoomAnimating() || this.viewportManager.isZoomRasterPending();
  }

  private onZoomRasterReady(generation: unknown): void {
    if (this.disposed || this.pages.length === 0 || this.viewportManager.isZoomAnimating()
      || !this.viewportManager.isCurrentZoomRasterReady(generation)) return;
    // geometry/앵커/눈금자를 재통지하지 않고 최신 geometry의 최종 raster만 실행한다.
    this.renderSettledZoom();
  }

  private renderSettledZoom(): void {
    // 기존 bitmap은 개별 갱신까지 preview로 유지한다. 새 visible부터 기존 scheduler로
    // 나눠 그리며 전체 surface/LRU를 지우거나 image job을 일괄 취소하지 않는다.
    this.cancelPendingTextEditRefresh();
    this.cancelTextEditStaticLayerVerification();
    this.updateVisiblePages('zoom-settled');
  }

  private updateRenderedPageZoomPreview(): void {
    const zoom = this.viewportManager.getZoom();
    for (const pageIdx of this.canvasPool.activePages) {
      const canvas = this.canvasPool.getCanvas(pageIdx);
      if (!canvas) continue;
      const renderedZoom = Number(canvas.dataset.rhwpRenderedZoom);
      const scale = Number.isFinite(renderedZoom) && renderedZoom > 0
        ? zoom / renderedZoom
        : 1;
      this.applyZoomPreviewBox(canvas, pageIdx, scale);
      this.scrollContent.querySelectorAll<HTMLElement>(
        `[data-rhwp-overlay-page="${pageIdx}"], [data-rhwp-grid-page="${pageIdx}"], [data-rhwp-hf-edit-page="${pageIdx}"]`,
      ).forEach((element) => this.applyZoomPreviewBox(element, pageIdx, scale));
    }
  }

  private applyZoomPreviewBox(element: HTMLElement, pageIdx: number, scale: number): void {
    if (element.tagName === 'CANVAS') element.style.imageRendering = 'auto';
    element.style.top = `${this.virtualScroll.getPageOffset(pageIdx)}px`;
    const pageLeft = this.virtualScroll.getPageLeft(pageIdx);
    if (pageLeft >= 0) {
      element.style.left = `${pageLeft}px`;
      element.style.transform = `scale(${scale})`;
      element.style.transformOrigin = 'top left';
    } else {
      element.style.left = '50%';
      element.style.transform = `translateX(-50%) scale(${scale})`;
      element.style.transformOrigin = 'top center';
    }
  }

  private captureScreenRevision(): void {
    this.screenRevision = null;
    if (!this.activeRendererDecisionKey || !this.wasm.getScreenPageChanges
      || this.pageRenderer.getBackend() !== 'canvas2d'
      || this.pageRenderer.getRenderProfile() !== 'screen') return;
    const initial = this.wasm.getScreenPageChanges('');
    if (!initial?.full || initial.pageCount !== this.pages.length) return;
    this.screenRevision = {
      revision: initial.revision, surfaceKey: this.activeRendererDecisionKey, pageKeys: new Map(),
      document: this.wasm.documentGeneration, fonts: this.wasm.canvasMetricFontGeneration,
      viewport: this.layoutViewportSize, zoom: this.viewportManager.getZoom(),
      dpr: globalThis.devicePixelRatio || 1,
    };
  }

  /** 화면 조건과 쪽 기하가 유지된 경우에만 변경 쪽의 새 키와 메타데이터를 반영한다. */
  private consumeScreenPageChanges(selection: RendererSessionSelection, editedPage: number | null): number[] | null {
    const previous = this.screenRevision;
    if (!previous || selection.backend !== 'canvas2d' || selection.diagnostics.renderProfile !== 'screen'
      || previous.document !== this.wasm.documentGeneration || previous.fonts !== this.wasm.canvasMetricFontGeneration
      || previous.viewport !== this.layoutViewportSize || previous.zoom !== this.viewportManager.getZoom()
      || previous.dpr !== (globalThis.devicePixelRatio || 1)
      || this.zoomRefreshRequired || this.isZoomPreviewActive() || this.rendererRefreshDeferred
      || this.initialLoad || this.pendingRendererFallback || this.headerFooterEditState) return null;
    const delta = this.wasm.getScreenPageChanges(previous.revision);
    if (!delta || delta.full || delta.pageCount !== this.pages.length || !delta.pages.length
      || (editedPage !== null && !delta.pages.includes(editedPage))) return null;
    let updated: PageInfo[];
    try {
      updated = delta.pages.map(page => this.wasm.getPageInfo(page));
    } catch {
      return null;
    }
    if (updated.some((info, index) => {
      const old = this.pages[delta.pages[index]];
      return info.pageIndex !== delta.pages[index] || old.width !== info.width
        || old.height !== info.height || old.sectionIndex !== info.sectionIndex;
    })) return null;

    for (const info of updated) {
      const page = info.pageIndex;
      this.pages[page] = info;
      previous.pageKeys.set(page, selection.diagnostics.decisionKey);
      this.pageSurfaceLru.deletePage(page);
      // 국소 입력은 다음 RAF에 그린다. 그 전에 스크롤해도 구 픽셀이 LRU에 들어가지 않게 한다.
      const canvas = this.canvasPool.getCanvas(page);
      if (canvas) {
        delete canvas.dataset.rhwpSurfaceCacheLookupKey;
        delete canvas.dataset.rhwpSurfaceCacheKey;
      }
    }
    previous.revision = delta.revision;
    return delta.pages;
  }

  /** 편집 후 보이는 페이지를 재렌더링한다 */
  refreshPages(): void {
    this.pendingPageMutationRefreshes = [];
    this.fullMutationRefreshPending = false;
    this.viewportManager.cancelPendingZoomRaster();
    this.zoomRefreshRequired = false;
    if (this.pages.length === 0) return;

    // 페이지 정보 재수집 (페이지 수/크기가 변경될 수 있음)
    try {
      this.pages = this.wasm.getAllPageInfo();
    } catch (e) {
      log.error('[CanvasView] 페이지 정보 조회 실패:', e);
      return;
    }

    this.recalcLayout();

    // 보이는 페이지 재렌더링
    this.cancelPendingTextEditRefresh();
    this.cancelTextEditStaticLayerVerification();
    this.releaseAllRenderedPages();
    this.pageRenderer.cancelAll();
    this.captureScreenRevision();
    this.updateVisiblePages('mutation');
  }

  /** 텍스트 입력처럼 좁은 변경은 전체 page info 재수집 없이 해당 페이지 canvas만 다시 그린다. */
  private refreshInvalidatedPage(payload: unknown, checkedScreen = false): void {
    if (this.pages.length === 0) return;
    if (this.viewportManager.isZoomRasterPending()) {
      this.refreshPages();
      return;
    }
    if (!checkedScreen) this.pageSurfaceLru.clear();

    const pageIndex =
      typeof payload === 'object' && payload !== null && 'pageIndex' in payload
        ? Number((payload as { pageIndex?: unknown }).pageIndex)
        : Number(payload);
    const reason =
      typeof payload === 'object' && payload !== null && 'reason' in payload
        ? (payload as { reason?: unknown }).reason
        : undefined;
    const focusedPagePatch =
      typeof payload === 'object' && payload !== null && 'focusedPagePatch' in payload
        ? (payload as { focusedPagePatch?: unknown }).focusedPagePatch
        : undefined;
    const validFocusedPagePatch = (() => {
      if (!focusedPagePatch || typeof focusedPagePatch !== 'object') return undefined;
      const candidate = focusedPagePatch as {
        pageIndex?: unknown;
        x?: unknown;
        y?: unknown;
        width?: unknown;
        height?: unknown;
      };
      const numbers = [candidate.x, candidate.y, candidate.width, candidate.height];
      if (
        !Number.isSafeInteger(candidate.pageIndex)
        || candidate.pageIndex !== pageIndex
        || !numbers.every((value) => typeof value === 'number' && Number.isFinite(value))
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
    })();
    const renderContext: PageRenderContext =
      reason === 'text-edit'
        ? {
            reason: 'text-edit',
            allowStaticOverlayReuse: true,
            ...(validFocusedPagePatch ? { focusedPagePatch: validFocusedPagePatch } : {}),
          }
        : { reason: 'unknown', allowStaticOverlayReuse: false };

    if (!Number.isInteger(pageIndex) || pageIndex < 0) {
      this.cancelPendingTextEditRefresh();
      this.cancelTextEditStaticLayerVerification();
      this.refreshPages();
      return;
    }

    const pageCount = this.wasm.pageCount;
    if (pageCount !== this.pages.length || pageIndex >= pageCount) {
      this.cancelPendingTextEditRefresh();
      this.cancelTextEditStaticLayerVerification();
      this.refreshPages();
      return;
    }

    if (renderContext.reason === 'text-edit') {
      this.scheduleTextEditPageRefresh(pageIndex, renderContext);
      return;
    }

    this.cancelPendingTextEditRefresh(pageIndex);
    this.cancelTextEditStaticLayerVerification(pageIndex);
    this.refreshInvalidatedPageNow(pageIndex, renderContext);
  }

  private scheduleTextEditPageRefresh(pageIndex: number, renderContext: PageRenderContext): void {
    this.cancelTextEditStaticLayerVerification(pageIndex);
    const previous = this.pendingTextEditRefreshes.get(pageIndex);
    if (previous) {
      renderContext = {
        ...renderContext,
        focusedPagePatch: mergeFocusedPagePatches(previous.focusedPagePatch, renderContext.focusedPagePatch),
      };
    }
    this.pendingTextEditRefreshes.set(pageIndex, renderContext);
    this.scheduleTextEditRefreshFrame();
  }

  private scheduleTextEditRefreshFrame(): void {
    if (this.textEditRefreshRafId !== null || this.rendererSelectionPending || this.pendingTextEditRefreshes.size === 0) return;
    this.textEditRefreshRafId = requestAnimationFrame(() => {
      this.textEditRefreshRafId = null;
      if (this.rendererSelectionPending) return;
      const pending = Array.from(this.pendingTextEditRefreshes.entries());
      this.pendingTextEditRefreshes.clear();
      for (const [pendingPageIndex, pendingContext] of pending) {
        this.refreshInvalidatedPageNow(pendingPageIndex, pendingContext);
      }
      this.eventBus.emit('document-activity-completed');
    });
  }

  private refreshInvalidatedPageNow(pageIndex: number, renderContext: PageRenderContext): void {
    if (this.pages.length === 0) return;

    const pageCount = this.wasm.pageCount;
    if (pageCount !== this.pages.length || pageIndex >= pageCount) {
      this.refreshPages();
      return;
    }

    const canvas = this.canvasPool.getCanvas(pageIndex);
    if (!canvas) {
      this.updateVisiblePages('mutation');
      return;
    }

    if (!this.renderCanvas(pageIndex, canvas, renderContext)) {
      this.canvasPool.release(pageIndex);
      this.updateVisiblePages('mutation');
      return;
    }
    this.renderHeaderFooterEditOverlays(true);
  }

  private cancelPendingTextEditRefresh(pageIndex?: number): void {
    if (typeof pageIndex === 'number') {
      this.pendingTextEditRefreshes.delete(pageIndex);
    } else {
      this.pendingTextEditRefreshes.clear();
    }
    if (this.pendingTextEditRefreshes.size > 0) return;
    if (this.textEditRefreshRafId !== null) {
      cancelAnimationFrame(this.textEditRefreshRafId);
      this.textEditRefreshRafId = null;
    }
  }

  private scheduleTextEditStaticLayerVerification(pageIndex: number): void {
    this.cancelTextEditStaticLayerVerification(pageIndex);
    const timer = setTimeout(() => {
      this.textEditStaticLayerVerifyTimers.delete(pageIndex);
      this.refreshInvalidatedPageNow(pageIndex, { reason: 'unknown', allowStaticOverlayReuse: false });
    }, TEXT_EDIT_STATIC_LAYER_VERIFY_DELAY_MS);
    this.textEditStaticLayerVerifyTimers.set(pageIndex, timer);
  }

  private cancelTextEditStaticLayerVerification(pageIndex?: number): void {
    if (typeof pageIndex === 'number') {
      const timer = this.textEditStaticLayerVerifyTimers.get(pageIndex);
      if (timer) clearTimeout(timer);
      this.textEditStaticLayerVerifyTimers.delete(pageIndex);
      return;
    }

    for (const timer of this.textEditStaticLayerVerifyTimers.values()) {
      clearTimeout(timer);
    }
    this.textEditStaticLayerVerifyTimers.clear();
  }

  /** 리소스를 정리한다 */
  private reset(): void {
    this.initialLoadGeneration++;
    this.initialPaintRecoveries = null;
    this.initialLoad = null;
    this.notifyInitialSelection?.();
    this.notifyInitialSelection = null;
    this.viewportManager.cancelPendingZoomRaster();
    this.zoomRefreshRequired = false;
    this.pendingPageMutationRefreshes = [];
    this.fullMutationRefreshPending = false;
    const hadActivePage = this.activePageSnapshot !== null;
    const hadFocusedPage = this.editingPageIndex !== null;
    this.cancelPendingTextEditRefresh();
    this.cancelTextEditStaticLayerVerification();
    this.cancelPendingPrefetch();
    this.pageRenderer.cancelAll();
    this.releaseAllRenderedPages();
    this.currentVisiblePages = [];
    this.currentRetainedPages = [];
    this.editingPageIndex = null;
    this.headerFooterEditState = null;
    this.pageRenderer.setPageMarginGuideEdges('both');
    this.activePageSnapshot = null;
    this.virtualScroll.reset();
    this.previousEffectiveDpr.clear();
    this.renderSurfaceEnvironmentKey = null;
    if (hadActivePage) this.eventBus.emit('active-page-changed', null);
    if (hadFocusedPage) this.eventBus.emit('focused-page-changed', null);
    this.pages = [];
    this.pageText?.clear();
    this.scrollContent.replaceChildren();
    this.blankPagePlaceholder = null;
  }

  private releaseAllRenderedPages(): void {
    this.screenRevision = null;
    this.settledZoomViewport = null;
    this.cancelPendingPrefetch();
    this.pageSurfaceLru?.clear();
    this.pageRenderer.resetImageRetryState();
    this.pageRenderer.removeAllPageLayers(this.scrollContent);
    this.removeHeaderFooterEditOverlays();
    this.removeAllGridOverlays();
    this.canvasPool.releaseAll();
    this.renderSurfacePlan = null;
    this.renderSurfaceDecisions.clear();
  }

  private refreshGridOverlays(): void {
    this.removeAllGridOverlays();
    for (const pageIdx of this.canvasPool.activePages) {
      const canvas = this.canvasPool.getCanvas(pageIdx);
      if (canvas) this.renderGridOverlay(pageIdx, canvas);
    }
  }

  private renderGridOverlay(pageIdx: number, canvas: HTMLCanvasElement): void {
    this.removeGridOverlay(pageIdx);
    const settings = getGridViewSettings();
    if (!settings.visible) return;

    const pageInfo = this.pages[pageIdx];
    if (!pageInfo) return;

    const overlay = createGridOverlay(
      pageIdx,
      pageInfo,
      this.viewportManager.getZoom(),
      settings,
    );
    applyGridOverlayBox(overlay, canvas);
    this.scrollContent.appendChild(overlay);

    const clipCorners = createGridClipCornerOverlay(
      pageIdx,
      pageInfo,
      this.viewportManager.getZoom(),
      settings,
    );
    if (clipCorners) {
      applyGridOverlayBox(clipCorners, canvas);
      this.scrollContent.appendChild(clipCorners);
    }
  }

  private removeGridOverlay(pageIdx: number): void {
    this.scrollContent
      .querySelectorAll(`[data-rhwp-grid-page="${pageIdx}"]`)
      .forEach((el) => el.remove());
  }

  private removeAllGridOverlays(): void {
    this.scrollContent
      .querySelectorAll('[data-rhwp-grid-page]')
      .forEach((el) => el.remove());
  }

  /**
   * 뷰가 쥔 것을 전부 놓는다 — 감시자, 렌더러 세션, 뷰포트 청취, 이벤트 구독.
   *
   * **호출부가 없는 것이 지금의 계약이다** (#4592). `canvasView` 는 `main.ts` 모듈 바인딩이고
   * 한 번 만들어진 뒤 교체되지 않는다. 스튜디오에는 문서 닫기도 뷰 교체도 없으므로 이 뷰의
   * 수명은 realm 과 같고, 탭이 닫히면 감시자·구독·wasm 핸들이 함께 사라진다. 그래서 지금
   * 누수는 없다 — 없는 것은 해체 **경로**이지 해체 **구현**이 아니다.
   *
   * `pagehide`/`beforeunload` 에 걸지 않는다. **적극적으로 해롭다** — bfcache 로 복원되는
   * 페이지에서 폐기된 뷰가 되살아나고, 어차피 realm 이 사라지는 시점의 해제는 의식일 뿐이다.
   * #4579 가 같은 이유로 배선을 거절했다.
   *
   * 이 메서드와 `disposed` 가드들이 살아나는 시점은 하나뿐이다: 문서 닫기나 뷰 교체 기능이
   * 생길 때. 개발용 렌더 런타임은 `main.ts`가 realm 단위로 소유하므로, 그 새 수명 경로에서
   * 반환된 해제 함수를 함께 부른다. 그 전까지 호출부를 지어내지 않는다.
   */
  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    this.rendererSelectionEpoch += 1;
    this.rendererSelectionPending = true;
    this.documentLoadPrepared = false;
    this.cancelAutoRendererReselection();
    this.reset();
    this.pageRenderer.dispose();
    this.rendererSession.dispose();
    this.wasm.releaseCanvasFontResources();
    this.viewportManager.detach();
    for (const unsub of this.unsubscribers) {
      unsub();
    }
    this.unsubscribers = [];
  }

  getVirtualScroll(): VirtualScroll {
    return this.virtualScroll;
  }

  /**
   * 문서 내용과 무관한 페이지 화면 배치를 바꾼다.
   *
   * 중심 쪽을 전환 전후 같은 뷰포트 앵커에 놓고, 실제 행·열 슬롯 토폴로지가 달라진 경우에만
   * Canvas 내용을 버린다. 좌표만 달라지면 recalcLayout()의 reposition 경로로 기존 Canvas를 쓴다.
   */
  private setPageViewSettings(changeValue: unknown): boolean {
    if (this.disposed) return false;
    const next = resolvePageViewSettingsChange(changeValue);
    const movementUnchanged = this.pageMovement.direction === next.pageMovement.direction
      && this.pageMovement.wheelHorizontal === next.pageMovement.wheelHorizontal;
    const viewChanged = !pageArrangementsEqual(this.pageArrangement, next.arrangement)
      || !movementUnchanged;
    if (!viewChanged && !next.zoom) return false;
    const zoomInterrupted = this.viewportManager.cancelPendingZoomRaster();

    if (this.pages.length === 0) {
      this.pageArrangement = next.arrangement;
      this.pageMovement = next.pageMovement;
      this.viewportManager.setPageMovement(this.pageMovement);
      if (next.zoom) {
        this.applyingPageViewSettingsTransaction = true;
        try {
          this.viewportManager.setZoom(
            next.zoom.value,
            next.zoom.anchor,
            next.zoom.fitMode,
          );
        } finally {
          this.applyingPageViewSettingsTransaction = false;
        }
        this.eventBus.emit('zoom-level-display', this.viewportManager.getZoom());
      }
      return true;
    }

    const scrollTop = this.viewportManager.getScrollY();
    const scrollLeft = this.viewportManager.getScrollX();
    const { width: viewportWidth, height: viewportHeight } = this.viewportManager.getViewportSize();
    const anchor = next.zoom?.anchor ?? CENTER_ZOOM_ANCHOR;
    const focusPage = this.virtualScroll.getPageAtPoint(
      scrollLeft + viewportWidth * anchor.x,
      scrollTop + viewportHeight * anchor.y,
    );
    const oldBox = this.getZoomPageBox(focusPage, viewportWidth);
    const previousTopology = this.virtualScroll.getLayoutTopologyKey();
    const previousZoom = this.viewportManager.getZoom();

    this.pageArrangement = next.arrangement;
    this.pageMovement = next.pageMovement;
    this.viewportManager.setPageMovement(this.pageMovement);
    let zoomEventFailure: { error: unknown } | null = null;
    if (next.zoom) {
      this.applyingPageViewSettingsTransaction = true;
      try {
        this.viewportManager.setZoom(
          next.zoom.value,
          next.zoom.anchor,
          next.zoom.fitMode,
        );
      } catch (error) {
        // EventBus는 모든 구독자에게 배달한 뒤 첫 오류를 되던진다. 최종 레이아웃 commit까지
        // 끝낸 다음 같은 오류를 다시 던져 transaction guard나 화면 상태가 반쪽으로 남지 않게 한다.
        zoomEventFailure = { error };
      } finally {
        this.applyingPageViewSettingsTransaction = false;
      }
    }
    const zoomChanged = this.viewportManager.getZoom() !== previousZoom;
    const layoutChanged = viewChanged || zoomChanged || zoomInterrupted;

    if (layoutChanged) this.recalcLayout();

    const nextTopology = this.virtualScroll.getLayoutTopologyKey();
    if (layoutChanged) {
      const newBox = this.getZoomPageBox(focusPage, viewportWidth);
      const nextScroll = calculateAnchoredScroll(
        oldBox,
        newBox,
        {
          width: viewportWidth,
          height: viewportHeight,
          scrollLeft,
          scrollTop,
        },
        anchor,
      );
      this.viewportManager.setScrollLeft(this.clampScrollLeft(nextScroll.scrollLeft));
      this.viewportManager.setScrollTop(nextScroll.scrollTop);
    }

    if (next.zoom) {
      this.eventBus.emit('zoom-level-display', this.viewportManager.getZoom());
    }

    if (layoutChanged && (zoomInterrupted || zoomChanged || previousTopology !== nextTopology)) {
      this.cancelPendingTextEditRefresh();
      this.cancelTextEditStaticLayerVerification();
      this.cancelPendingPrefetch();
      this.releaseAllRenderedPages();
      this.pageRenderer.cancelAll();
    }
    if (layoutChanged) {
      this.updateVisiblePages('zoom-settled');
      // transaction 내부 zoom-changed는 이전 쪽 원점을 소비한다. 최종 배치와
      // 스크롤 앵커를 확정한 뒤 현재 선택·focus 캐럿을 다시 투영한다.
      this.eventBus.emit('document-layout-refreshed', { source: 'page-view-settings' });
    }
    if (zoomEventFailure) throw zoomEventFailure.error;
    return true;
  }

  getViewportManager(): ViewportManager {
    return this.viewportManager;
  }

  /** 전역 쪽 번호를 뷰포트 상단으로 이동한다. */
  gotoPage(pageIndex: number): boolean {
    if (!Number.isInteger(pageIndex) || pageIndex < 0 || pageIndex >= this.virtualScroll.pageCount) {
      return false;
    }
    if (this.virtualScroll.isHorizontalMode()) {
      this.viewportManager.setScrollLeft(this.clampScrollLeft(
        this.virtualScroll.getPageLeft(pageIndex) - this.virtualScroll.getPageGap(),
      ));
    } else {
      this.viewportManager.setScrollTop(this.virtualScroll.getPageOffset(pageIndex));
    }
    return true;
  }

  /** 현재 편집이 요청한 조판·글꼴 준비·가시 쪽 갱신이 아직 끝나지 않았다. */
  get hasPendingDocumentRefresh(): boolean {
    return this.rendererSelectionPending || this.fullMutationRefreshPending
      || this.pendingPageMutationRefreshes.length > 0
      || (!document.hidden && (this.pendingTextEditRefreshes.size > 0 || this.textEditRefreshRafId !== null));
  }

  getRenderBackend(): RenderBackend {
    return this.pageRenderer.getBackend();
  }

  /** 디버깅 출력 레이어(#11253 `?rhwp-dev=1`)용 진단 스냅샷 — 개발자 전용, UI 계약 아님. */
  debugDiagnostics(): {
    surfaceLru: PageSurfaceLruSnapshot;
    renderBackend: RenderBackend;
    rendererDecisionKey: string | null;
    pageCount: number;
  } {
    return {
      surfaceLru: this.pageSurfaceLru.snapshot(),
      renderBackend: this.getRenderBackend(),
      rendererDecisionKey: this.activeRendererDecisionKey,
      pageCount: this.pages.length,
    };
  }

  getRendererSessionDiagnostics(): RendererSessionDiagnostics | null {
    return this.rendererSession.diagnostics();
  }

  getCanvasKitRenderDiagnostics(pageIndex: number): CanvasKitRenderDiagnostics | null {
    return this.pageRenderer.getCanvasKitRenderDiagnostics(pageIndex);
  }

  getCurrentCanvasKitRenderDiagnostics(): CanvasKitRenderDiagnostics | null {
    return this.pageRenderer.getCurrentCanvasKitRenderDiagnostics();
  }

  getCanvasKitFontDecisionEvidence(pageIndex: number, record: FontDecisionTraceRecordV1) {
    return this.pageRenderer.getCanvasKitFontDecisionEvidence(pageIndex, record);
  }

  getCoordinateSystem(): CoordinateSystem {
    return this.coordinateSystem;
  }
}
