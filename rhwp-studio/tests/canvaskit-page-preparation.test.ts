import test from 'node:test';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

function openStudio() {
  return createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
    resolve: { alias: { '@wasm/rhwp.js': fileURLToPath(new URL('../public/rhwp.js', import.meta.url)) } },
  });
}

test('CanvasKit prepares only the page being drawn and bounds outstanding image pixels', async () => {
  const vite = await openStudio();
  const originalImage = Object.getOwnPropertyDescriptor(globalThis, 'Image');
  try {
    const { CanvasKitLayerRenderer } = await vite.ssrLoadModule('/src/view/canvaskit-renderer.ts');
    const { CanvasKitImageCapacityError } = await vite.ssrLoadModule('/src/view/canvaskit/browser-image-decoder.ts');
    const renderer = Object.create(CanvasKitLayerRenderer.prototype);
    const image = (key: number) => ({ type: 'image', mime: 'image/svg+xml', sourceImageKey: String(key) });
    const tree = (ops: unknown[]) => ({ root: { kind: 'leaf', ops } });
    const bytes = (key: string) => new TextEncoder().encode(
      `<svg xmlns="http://www.w3.org/2000/svg" width="4096" height="4096"><circle r="${key}"/></svg>`,
    );
    // The real decoder waits for this browser image. No 4096-square backing store is needed.
    Object.defineProperty(globalThis, 'Image', { configurable: true, value: class {} });
    Object.assign(renderer, {
      canvasKit: {}, documentGeneration: 1, imageCache: new Map(), imageDecodeFailures: new Map(),
      pendingImageLoads: new Map(), imageCacheMisses: 0, pendingImageAccesses: 0,
    });
    const first = renderer.preparePageResources(tree([image(1)]), bytes);
    assert.ok(first instanceof Promise);
    assert.equal(renderer.preparePageResources(tree([]), bytes), null);
    const shared = renderer.preparePageResources(tree([image(1)]), bytes);
    assert.ok(shared instanceof Promise);
    assert.equal(renderer.pendingImageLoads.size, 1);
    try {
      assert.throws(() => renderer.preparePageResources(tree([2, 3, 4, 5].map(image)), bytes),
        CanvasKitImageCapacityError);
      assert.equal(renderer.pendingImageLoads.size, 4);
    } finally {
      for (const load of renderer.pendingImageLoads.values()) load.cancel();
      renderer.pendingImageLoads.clear();
      await Promise.all([first, shared]);
    }
  } finally {
    if (originalImage) Object.defineProperty(globalThis, 'Image', originalImage);
    else Reflect.deleteProperty(globalThis, 'Image');
    await vite.close();
  }
});

test('the first visible paint waits for the current image preparation and reuses its page tree', async () => {
  const vite = await openStudio();
  const originalWindow = Object.getOwnPropertyDescriptor(globalThis, 'window');
  try {
    Object.defineProperty(globalThis, 'window', { configurable: true,
      value: { innerWidth: 1200, devicePixelRatio: 1 } });
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const view = Object.create(CanvasView.prototype);
    const first = Promise.withResolvers<void>();
    const revised = Promise.withResolvers<void>();
    const started = Promise.withResolvers<void>();
    const events: string[] = [];
    const tree = { root: { kind: 'leaf', ops: [] } };
    const canvas = { parentElement: {}, dataset: {}, style: {}, classList: { add() {} } };
    let retained = false;
    const pool = { has: () => retained, acquire: () => { retained = true; return canvas; },
      getCanvas: () => retained ? canvas : null };
    let exports = 0;
    const pageInfo = { width: 600, height: 800 };
    Object.assign(view, {
      wasm: { pageCount: 1, getPageInfo: () => pageInfo, getAllPageInfo: () => [pageInfo] }, initialLoadGeneration: 0, rendererSelectionEpoch: 1,
      prepareRendererRevision: async () => { view.notifyInitialSelection(); },
      recalcLayout() {}, viewportManager: { getZoom: () => 1, setScrollLeft() {} },
      virtualScroll: { getCenteredScrollLeft: () => 0, getTotalHeight: () => 800 }, container: {},
      layoutViewportSize: { width: 1000, height: 800 }, currentVisiblePages: [0], canvasPool: pool,
      eventBus: { emit: (event: string) => events.push(event) }, updateVisiblePages: () => { if (!pool.has()) view.renderPage(0); },
      clearBlankPagePlaceholder: () => events.push('placeholder-clear'), pageSurfaceDescriptor: () => null,
      reconcilePageSurfaceBudget() {}, deferRenderUntilRendererReady: () => false, positionPageElement() {},
      renderSurfaceDecisions: new Map([[0, {}]]), canvasKitResourcePreparations: new WeakMap(),
      activeRendererDecisionKey: 'doc-A', pageRenderer: { getBackend: () => 'canvaskit',
        prepareCanvasKitPageResources() {
          exports++;
          started.resolve();
          return { tree, pending: exports === 1 ? first.promise : revised.promise };
        },
        renderPage(...args: unknown[]) { assert.equal(args[6], tree); events.push('paint'); return {}; },
        getCanvasKitRenderDiagnostics: () => null },
      applyPageSurfaceCssSize() {}, applySurfaceDecisionDiagnostics() {}, pageSurfaceElements: () => [canvas],
      actualPageSurfacePixels: () => 1, renderGridOverlay() {}, cancelTextEditStaticLayerVerification() {},
    });
    const loading = view.loadPreparedDocument();
    await started.promise;
    assert.deepEqual(events, []);
    // A font revision can replace the job while the opening document awaits its first paint.
    view.rendererSelectionEpoch++;
    view.rendererSelectionPending = true;
    first.resolve();
    await new Promise<void>(done => setImmediate(done));
    assert.deepEqual(events, []);
    view.activeRendererDecisionKey = 'doc-A-revised';
    view.rendererSelectionPending = false;
    view.notifyInitialSelection?.();
    await new Promise<void>(done => setImmediate(done));
    assert.deepEqual(events, []);
    revised.resolve();
    await loading;
    assert.deepEqual(events, ['paint', 'placeholder-clear', 'document-view-loaded']);
    assert.equal(exports, 2);
  } finally {
    if (originalWindow) Object.defineProperty(globalThis, 'window', originalWindow);
    else Reflect.deleteProperty(globalThis, 'window');
    await vite.close();
  }
});

test('image capacity recovery survives a revision change and repaints the current Canvas2D page once', async () => {
  const vite = await openStudio();
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const { RendererSession } = await vite.ssrLoadModule('/src/view/renderer-session.ts');
    const session = new RendererSession({ backend: 'canvaskit', source: 'explicit' },
      { mode: 'default' }, { preference: 'software' }, 'screen', async () => ({}));
    session.beginDocument('five-images');
    const current = await session.resolve({});
    const paints: string[] = [];
    const metrics: Array<() => void> = [];
    const view = Object.create(CanvasView.prototype);
    Object.assign(view, {
      rendererSession: session, activeRendererDecisionKey: current.diagnostics.decisionKey,
      initialPaintRecoveries: [], wasm: {
        prepareCanvasMetrics: () => new Promise<void>(resolve => metrics.push(resolve)),
      },
      applyRendererSelection(selection: typeof current) { assert.equal(selection.backend, 'canvas2d'); },
      recalcLayout() {}, cancelPendingTextEditRefresh() {}, cancelTextEditStaticLayerVerification() {},
      releaseAllRenderedPages() {}, pageRenderer: { cancelAll() {} },
      updateVisiblePages(reason: string) { paints.push(reason); },
    });
    const failure = new Error('page working set exceeds image budget');
    view.scheduleCanvasKitFallback(failure, 'stale-decision', 'capacity');
    assert.equal(view.initialPaintRecoveries.length, 0);
    view.scheduleCanvasKitFallback(failure, current.diagnostics.decisionKey, 'capacity');
    view.scheduleCanvasKitFallback(failure, current.diagnostics.decisionKey, 'capacity');
    await Promise.resolve();
    assert.equal(metrics.length, 1);

    // A font or document revision can change while the first fallback prepares Canvas2D metrics.
    session.invalidateDocument({ resetResources: false });
    const revised = await session.resolve({});
    view.activeRendererDecisionKey = revised.diagnostics.decisionKey;
    view.scheduleCanvasKitFallback(failure, revised.diagnostics.decisionKey, 'capacity');
    await Promise.resolve();
    assert.equal(metrics.length, 2);
    metrics[0]();
    await view.initialPaintRecoveries[0];
    assert.deepEqual(paints, []);
    view.scheduleCanvasKitFallback(failure, revised.diagnostics.decisionKey, 'capacity');
    assert.equal(view.initialPaintRecoveries.length, 2);
    metrics[1]();
    await Promise.all(view.initialPaintRecoveries);
    assert.deepEqual(paints, ['strict']);
    assert.equal(session.diagnostics().requestedBackend, 'canvaskit');
    assert.equal(session.diagnostics().effectiveBackend, 'canvas2d');
    assert.equal(session.diagnostics().selectionError, failure.message);
  } finally { await vite.close(); }
});
