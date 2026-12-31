import test, { after, before } from 'node:test';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { createServer, type ViteDevServer } from 'vite';
import { CanvasPool } from '../src/view/canvas-pool.ts';
import { PageSurfaceLru } from '../src/view/page-surface-lru.ts';

let vite: ViteDevServer;
before(async () => {
  vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
});
after(async () => { await vite?.close(); });

const body = { sectionIndex: 0, paragraphIndex: 3 };
const local = { pageIndex: 1, reason: 'text-edit' };
function canvas() {
  return { classList: { add() {} }, dataset: {} } as HTMLCanvasElement;
}

async function fixture(profile = 'screen') {
  const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
  const { RendererSession } = await vite.ssrLoadModule('/src/view/renderer-session.ts');
  const { PageRenderer } = await vite.ssrLoadModule('/src/view/page-renderer.ts');
  const session = new RendererSession({ backend: 'canvas2d' }, {}, {}, profile);
  session.beginDocument('digest');
  const calls = { since: [] as string[], info: [] as number[], raster: [] as number[], all: 0 };
  const delta = { revision: '6', pages: [1], pageCount: 4, full: false };
  const pages = [0, 1, 2, 3].map(pageIndex => ({ pageIndex, width: 100, height: 200, sectionIndex: 0 }));
  const wasm = {
    documentGeneration: 4, canvasMetricFontGeneration: 1, pageCount: 4,
    getScreenPageChanges(since: string) {
      calls.since.push(since);
      return since ? delta : { ...delta, full: true, pages: [], revision: '5' };
    },
    prepareCanvasMetrics: async () => false,
    getAllPageInfo() { calls.all++; return pages.slice(); },
    getPageInfo(page: number) { calls.info.push(page); return { ...pages[page] }; },
  };
  const pool = new CanvasPool();
  const cache = new PageSurfaceLru(() => {});
  const view = Object.assign(Object.create(CanvasView.prototype), {
    pages: pages.slice(), wasm, canvasPool: pool, pageSurfaceLru: cache,
    rendererSession: session, pageRenderer: new PageRenderer(wasm, 'canvas2d', profile),
    activeRendererDecisionKey: (await session.resolve(wasm)).diagnostics.decisionKey,
    rendererSelectionEpoch: 1, autoRendererReselectionTimer: null,
    pendingPageMutationRefreshes: [], pendingTextEditRefreshes: new Map(),
    textEditRefreshRafId: null, textEditStaticLayerVerifyTimers: new Map(),
    canvasKitResourcePreparations: new WeakMap(), eventBus: { emit() {} },
    viewportManager: {
      cancelPendingZoomRaster: () => false, isZoomRasterPending: () => false, isZoomAnimating: () => false,
      getZoom: () => 1, getViewportSize: () => ({ width: 500, height: 400 }), getScrollX: () => 0, getScrollY: () => 0,
    },
    virtualScroll: {
      getVisibilitySnapshot: () => ({ visiblePages: [0, 1], prefetchPages: [0, 1] }),
      getPageAtPoint: () => 0,
    },
    scrollContent: { querySelectorAll: () => [], querySelector: () => null, appendChild() {} },
    pageRenderScheduler: { cancelAll() {}, setDesiredWork() {} },
    recalcLayout() {}, updateActivePageSnapshot() {}, renderHeaderFooterEditOverlays() {},
    renderGridOverlay() {}, applySurfaceDecisionDiagnostics() {},
    refreshRenderSurfacePlan() {
      this.renderSurfaceDecisions = new Map(pages.map(p => [p.pageIndex, { effectiveDpr: 1, layerCount: 1 }]));
    },
    renderCanvas(page: number, target: HTMLCanvasElement) {
      calls.raster.push(page);
      target.dataset.rhwpSurfaceCacheLookupKey = this.pageSurfaceDescriptor(page).lookupKey;
      return true;
    },
  });
  view.refreshRenderSurfacePlan();
  view.captureScreenRevision();
  const surfaces = pages.map(({ pageIndex }) => {
    const mainCanvas = canvas();
    const lookupKey = view.pageSurfaceDescriptor(pageIndex).lookupKey;
    mainCanvas.dataset.rhwpSurfaceCacheLookupKey = lookupKey;
    if (pageIndex < 2) pool.adopt(pageIndex, mainCanvas);
    else cache.put({ pageIndex, lookupKey, key: lookupKey, pixelCount: 20_000, mainCanvas, elements: [] });
    return mainCanvas;
  });
  return { view, calls, delta, cache, pool, surfaces };
}

test('두 차례 본문 편집 후 바뀌지 않은 화면은 유지하고 분리한 쪽도 다시 그리지 않는다', async () => {
  const { view, calls, delta, cache, pool, surfaces } = await fixture();
  const original = view.activeRendererDecisionKey;
  const oldKey = view.pageSurfaceDescriptor(1).lookupKey;
  delta.pages = [1, 2];
  await view.refreshPagesForMutation(body);
  assert.notEqual(view.activeRendererDecisionKey, original);
  assert.notEqual(view.pageSurfaceDescriptor(1).lookupKey, oldKey);
  assert.equal(cache.snapshot().invalidations, 1);
  delta.revision = '7';
  delta.pages = [1];
  await view.refreshPagesForMutation(body);
  assert.equal(pool.getCanvas(0), surfaces[0]);
  assert.equal(view.pageSurfaceDescriptor(0).lookupKey, surfaces[0].dataset.rhwpSurfaceCacheLookupKey);
  view.renderPage(3);
  assert.equal(pool.getCanvas(3), surfaces[3]);
  assert.equal(cache.snapshot().hits, 1);
  assert.deepEqual(calls, { since: ['', '5', '6'], info: [1, 2, 1], raster: [1, 1], all: 0 });
});

test('국소 입력 RAF 전에 스크롤해도 옛 표면을 다시 캐시하지 않는다', async t => {
  const { view, cache } = await fixture();
  const frames: FrameRequestCallback[] = [];
  const old = Object.getOwnPropertyDescriptor(globalThis, 'requestAnimationFrame');
  t.after(() => {
    if (old) Object.defineProperty(globalThis, 'requestAnimationFrame', old);
    else Reflect.deleteProperty(globalThis, 'requestAnimationFrame');
  });
  globalThis.requestAnimationFrame = callback => frames.push(callback);
  await view.refreshInvalidatedPageForMutation(local);
  assert.equal(view.detachCompletedPageSurface(1), null);
  assert.equal(cache.snapshot().entryCount, 2);
  frames.shift()!(0);
  assert.ok(view.canvasPool.getCanvas(1).dataset.rhwpSurfaceCacheLookupKey);
});

test('다른 쪽의 본문 편집이 대기 중인 입력 프레임을 앞지르면 두 쪽 모두 그린다', async () => {
  const { view, calls } = await fixture();
  view.pendingTextEditRefreshes.set(0, { reason: 'text-edit' });
  await view.refreshPagesForMutation(body);
  assert.deepEqual(calls.raster, [0, 1]);
  assert.equal(calls.all, 0);
  assert.equal(view.pendingTextEditRefreshes.size, 0);
});

test('유예 분리 자격은 보류 재렌더 단독 사유·상한·마감으로 판정한다 (#11238)', async () => {
  const { view } = await fixture();
  const jobs = new Set<number>();
  view.pageRenderer.hasPendingReRender = (page: number) => jobs.has(page);
  view.pageRenderer.isPageSurfaceCompleteExceptPendingReRender = () => true;
  const keys = new Map<number, string>([[0, 'k0'], [1, 'k1'], [2, 'k2']]);
  view.canvasPool = {
    getCanvas: (page: number) => keys.has(page)
      ? { dataset: { rhwpSurfaceCacheLookupKey: keys.get(page) } } : null,
  };
  // 보류 작업 없음 → 자격 없음(기존 폐기 경로)
  assert.equal(view.canGraceDetach(0), false);
  jobs.add(0).add(1).add(2);
  // 키 없는 캔버스 → 자격 없음
  keys.delete(2);
  assert.equal(view.canGraceDetach(2), false);
  // 자격 성립 + 상한 2쪽
  assert.equal(view.canGraceDetach(0), true);
  assert.equal(view.canGraceDetach(1), true);
  keys.set(2, 'k2');
  assert.equal(view.canGraceDetach(2), false);
  // 유예 중에는 재질의가 마감만 본다(작업이 끝나 보류가 사라져도 마감 전이면 유지)
  jobs.delete(0);
  assert.equal(view.canGraceDetach(0), true);
  // 마감 경과 → 자격 상실(호출부가 폐기)
  view.graceDetaches.set(1, performance.now() - 1);
  assert.equal(view.canGraceDetach(1), false);
  // 오버레이 미완성 → 자격 없음
  view.graceDetaches.clear();
  view.pageRenderer.isPageSurfaceCompleteExceptPendingReRender = () => false;
  assert.equal(view.canGraceDetach(2), false);
});

test('변경 범위를 확정할 수 없거나 화면 조건이 바뀌면 전체 갱신한다', async () => {
  for (const boundary of ['full', 'old', 'document', 'font', 'size', 'count', 'print', 'metrics',
    'image', 'zoom', 'view', 'missing-page', 'unknown', 'layout', 'renderer']) {
    const { view, calls, delta, cache } = await fixture(boundary === 'print' ? 'print' : 'screen');
    if (boundary === 'full') delta.full = true;
    if (boundary === 'old') view.wasm.getScreenPageChanges = () => null;
    if (boundary === 'document') view.wasm.documentGeneration++;
    if (boundary === 'font') view.wasm.canvasMetricFontGeneration++;
    if (boundary === 'size') view.wasm.getPageInfo = () => ({ ...view.pages[1], height: 250 });
    if (boundary === 'count') delta.pageCount++;
    if (boundary === 'metrics') view.wasm.prepareCanvasMetrics = async () => true;
    if (boundary === 'image') view.pageRenderer.isPageSurfaceComplete = () => false;
    if (boundary === 'zoom') view.viewportManager.getZoom = () => 2;
    if (boundary === 'layout') view.layoutViewportSize = { width: 900, height: 500 };
    if (boundary === 'renderer') view.pageRenderer.configure = () => true;
    if (boundary === 'view') { await view.refreshPagesForRevision(); }
    else if (boundary === 'missing-page') {
      delta.pages = [2];
      await view.refreshInvalidatedPageForMutation(local);
    } else await view.refreshPagesForMutation(boundary === 'unknown' ? undefined : body);
    assert.equal(calls.all, 1, boundary);
    assert.equal(cache.snapshot().entryCount, 0, boundary);
    assert.deepEqual(calls.raster, [0, 1], boundary);
  }
});
