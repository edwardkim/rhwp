import test from 'node:test';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(r => { resolve = r; });
  return { promise, resolve };
}

test('실제 CanvasView mutation 선택은 대기 중 바뀐 epoch·current·dispose를 폐기한다', async () => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    for (const boundary of ['epoch', 'revision', 'dispose', 'current']) {
      const pending = deferred<boolean>();
      const guards: Array<() => boolean> = [];
      let current = true;
      let applied = 0;
      let scheduled = 0;
      const selection = { backend: 'canvas2d' };
      const view = Object.assign(Object.create(CanvasView.prototype), {
        disposed: false, rendererSelectionEpoch: 0, zoomRefreshRequired: false,
        autoRendererReselectionTimer: null,
        rendererSession: {
          pinAutoMutationRevision: () => selection,
          isCurrent: () => current,
        },
        wasm: { prepareCanvasMetrics: (_backend: string, isCurrent: () => boolean) => {
          guards.push(isCurrent);
          return pending.promise;
        } },
        applyRendererSelection: () => { applied++; return false; },
        scheduleAutoRendererReselection: () => { scheduled++; },
      });
      const first = view.selectMutationRevision();
      await Promise.resolve();
      assert.equal(guards[0](), true, `${boundary}: 현재 작업만 metrics를 반영할 수 있다`);
      if (boundary === 'epoch') view.rendererSelectionEpoch++;
      if (boundary === 'dispose') view.disposed = true;
      if (boundary === 'current') current = false;
      let second: Promise<unknown> | undefined;
      if (boundary === 'revision') { second = view.selectMutationRevision(); await Promise.resolve(); }
      assert.equal(guards[0](), false, `${boundary}: 오래된 metrics 반영 차단`);
      if (second) assert.equal(guards[1](), true, '두 번째 revision만 metrics를 반영한다');
      pending.resolve(false);
      assert.equal(await first, null, `${boundary}: 오래된 완료를 반환하지 않는다`);
      if (second) await second;
      assert.equal(applied, second ? 1 : 0, `${boundary}: 최신 작업만 renderer에 적용`);
      assert.equal(scheduled, second ? 1 : 0, `${boundary}: 최신 작업만 후속 갱신 예약`);
    }
  } finally {
    await vite.close();
  }
});

test('실제 mutation refresh는 dispose 뒤 배치·선택 완료 이벤트를 발행하지 않는다', async () => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const pending = deferred<unknown>();
    const calls: string[] = [];
    const view = Object.assign(Object.create(CanvasView.prototype), {
      disposed: false,
      pendingPageMutationRefreshes: [],
      selectMutationRevision: () => pending.promise,
      rendererSession: { isCurrent: () => true },
      refreshPages: () => calls.push('layout'),
      eventBus: { emit: () => calls.push('selection') },
    });
    const refresh = view.refreshPagesForMutation();
    view.disposed = true;
    pending.resolve({ selection: {} });
    await refresh;
    assert.deepEqual(calls, []);
    view.disposed = false;
    await view.refreshPagesForMutation();
    assert.deepEqual(calls, ['layout', 'selection'], '완료 이벤트는 확정 배치 뒤에만 발행');
  } finally {
    await vite.close();
  }
});

test('the latest renderer selection paints every page edited while preparation was pending', async () => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  const originalFrame = globalThis.requestAnimationFrame;
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const preparations = [deferred<unknown>(), deferred<unknown>(), deferred<unknown>()];
    const frames: FrameRequestCallback[] = [];
    const paints: Array<[number, unknown]> = [];
    const events: string[] = [];
    globalThis.requestAnimationFrame = callback => frames.push(callback);
    let selectionCount = 0;
    const view = Object.assign(Object.create(CanvasView.prototype), {
      disposed: false,
      rendererSelectionPending: false,
      pendingPageMutationRefreshes: [],
      pendingTextEditRefreshes: new Map(),
      textEditRefreshRafId: null,
      selectMutationRevision: () => {
        view.rendererSelectionPending = true;
        return preparations[selectionCount++].promise;
      },
      rendererSession: { isCurrent: () => true },
      viewportManager: { isZoomRasterPending: () => false },
      pageSurfaceLru: { clear() {} },
      pages: [{}, {}],
      wasm: { pageCount: 2 },
      cancelTextEditStaticLayerVerification() {},
      eventBus: { emit: (event: string) => events.push(event) },
      refreshPages: () => assert.fail('only edited pages should repaint'),
      refreshInvalidatedPageNow: (page: number, context: { focusedPagePatch?: unknown }) => {
        paints.push([page, context.focusedPagePatch]);
      },
    });
    const edit = (pageIndex: number, focusedPagePatch?: { pageIndex: number; x: number; y: number; width: number; height: number }) => (
      view.refreshInvalidatedPageForMutation({ pageIndex, reason: 'text-edit', focusedPagePatch })
    );
    const first = edit(0, { pageIndex: 0, x: 5, y: 5, width: 5, height: 5 });
    view.rendererSelectionPending = false;
    preparations[0].resolve({ selection: {} });
    await first;
    const superseded = edit(1);
    frames.shift()!(0); // The first edit's frame arrives during the next preparation.
    const latest = edit(0, { pageIndex: 0, x: 15, y: 15, width: 5, height: 5 });
    preparations[1].resolve(null);
    await superseded;
    assert.deepEqual(paints, []);
    assert.deepEqual(events, [], '이전 렌더러 준비 중에는 작업 완료를 알리지 않는다');
    view.rendererSelectionPending = false;
    preparations[2].resolve({ selection: {} });
    await latest;
    assert.equal(frames.length, 1);
    frames.shift()!(0);
    assert.deepEqual(paints, [
      [0, { pageIndex: 0, x: 5, y: 5, width: 15, height: 15 }],
      [1, undefined],
    ]);
    assert.deepEqual(events, ['document-activity-completed']);
  } finally {
    if (originalFrame) globalThis.requestAnimationFrame = originalFrame;
    else Reflect.deleteProperty(globalThis, 'requestAnimationFrame');
    await vite.close();
  }
});

test('a page edit superseding full mutation preparation still refreshes the document layout', async () => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const first = deferred<unknown>();
    const second = deferred<unknown>();
    const calls: string[] = [];
    const selections = [first, second];
    const scopes: unknown[] = [];
    const view = Object.assign(Object.create(CanvasView.prototype), {
      pendingPageMutationRefreshes: [],
      selectMutationRevision: (page: number | null, paragraph?: unknown) => {
        scopes.push([page, paragraph]);
        return selections.shift()!.promise;
      },
      rendererSession: { isCurrent: () => true },
      refreshPages: () => calls.push('layout'),
      refreshInvalidatedPage: () => assert.fail('full refresh covers the page edit'),
      eventBus: { emit: (event: string) => calls.push(event) },
    });
    const body = { sectionIndex: 0, paragraphIndex: 3 };
    const full = view.refreshPagesForMutation(body);
    const page = view.refreshInvalidatedPageForMutation({
      pageIndex: 0, reason: 'text-edit', bodyParagraph: { sectionIndex: 0, paragraphIndex: 2 },
    });
    first.resolve(null);
    second.resolve({ selection: {} });
    await Promise.all([full, page]);
    assert.deepEqual(scopes, [[null, body], [null, undefined]]);
    assert.deepEqual(calls, ['layout', 'document-layout-refreshed']);

    // 나누기·합치기의 문단 수는 확인한 값만 넘기고, 온전하지 않으면 한 문단으로 줄여 읽지 않는다.
    scopes.length = 0;
    const split = { ...body, restructuredCount: 2 };
    for (const value of [split, { ...body, restructuredCount: 1 }, { ...body, restructuredCount: 3 }, { ...body, restructuredCount: '2' }]) {
      selections.push(deferred<unknown>());
      selections[0].resolve(null);
      view.fullMutationRefreshPending = false;
      await view.refreshPagesForMutation(value);
    }
    assert.deepEqual(scopes, [[null, split], [null, { ...body, restructuredCount: 1 }], [null, undefined], [null, undefined]]);
  } finally {
    await vite.close();
  }
});

test('rapid page-only refreshes preserve their full-page and renderer fallbacks', async (t) => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  const originalFrame = globalThis.requestAnimationFrame;
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    function fixture() {
      const paints: Array<[number, unknown]> = [];
      const events: string[] = [];
      const fontPages: Array<number | null> = [];
      const paragraphs: unknown[] = [];
      const frames: FrameRequestCallback[] = [];
      const preparations: Array<ReturnType<typeof deferred<unknown>>> = [];
      globalThis.requestAnimationFrame = callback => frames.push(callback);
      const view = Object.assign(Object.create(CanvasView.prototype), {
        disposed: false,
        rendererSelectionPending: false,
        pendingPageMutationRefreshes: [],
        pendingTextEditRefreshes: new Map(),
        textEditRefreshRafId: null,
        selectMutationRevision: (fontPage: number | null, paragraph?: unknown) => {
          fontPages.push(fontPage);
          paragraphs.push(paragraph);
          view.rendererSelectionPending = true;
          const preparation = deferred<unknown>();
          preparations.push(preparation);
          return preparation.promise;
        },
        rendererSession: { isCurrent: () => true },
        viewportManager: { isZoomRasterPending: () => false },
        pageSurfaceLru: { clear() {} },
        pages: [{}, {}],
        wasm: { pageCount: 2 },
        cancelTextEditStaticLayerVerification() {},
        cancelPendingTextEditRefresh: () => { frames.length = 0; },
        refreshPages: () => events.push('refresh-pages'),
        eventBus: { emit: (event: string) => events.push(event) },
        refreshInvalidatedPageNow: (page: number, context: { focusedPagePatch?: unknown }) => {
          paints.push([page, context.focusedPagePatch]);
        },
      });
      const patch = { pageIndex: 0, x: 5, y: 5, width: 5, height: 5 };
      const paragraph = { sectionIndex: 0, paragraphIndex: 2 };
      const update = (pageIndex: number, focusedPagePatch?: typeof patch) =>
        view.refreshInvalidatedPageForMutation({ pageIndex, reason: 'text-edit', focusedPagePatch, bodyParagraph: paragraph });
      const complete = (index: number, backendChanged = false) => {
        view.rendererSelectionPending = false;
        preparations[index].resolve({ selection: {}, backendChanged });
      };
      return { view, paints, events, fontPages, paragraphs, paragraph, frames, preparations, patch, update, complete };
    }

    for (const fullPageFirst of [true, false]) await t.test(
      fullPageFirst ? 'a later narrow patch retains the earlier full page repaint' : 'a later full page repaint covers the earlier narrow patch',
      async () => {
        const f = fixture();
        const first = f.update(0, fullPageFirst ? undefined : f.patch);
        const second = f.update(0, fullPageFirst ? f.patch : undefined);
        f.preparations[0].resolve(null);
        f.complete(1);
        await Promise.all([first, second]);
        assert.deepEqual(f.fontPages, [0, null], 'preempted resource discovery may owe another page');
        assert.deepEqual(f.paragraphs, [f.paragraph, undefined], 'a superseding edit cannot prove that only its paragraph changed');
        assert.deepEqual(f.events, []);
        assert.equal(f.frames.length, 1);
        f.frames[0](0);
        assert.deepEqual(f.paints, [[0, undefined]]);
        assert.deepEqual(f.events, ['document-activity-completed']);
      },
    );

    await t.test('a changed renderer absorbs pending page refreshes into one layout refresh', async () => {
      const f = fixture();
      const first = f.update(0, f.patch);
      const second = f.update(1);
      f.complete(1, true);
      await second;
      f.preparations[0].resolve(null);
      await first;
      assert.deepEqual(f.events, ['refresh-pages', 'document-layout-refreshed']);
      assert.deepEqual(f.paints, []);
      assert.equal(f.frames.length, 0);
      assert.deepEqual(f.view.pendingPageMutationRefreshes, []);
    });

    await t.test('a changed page count while preparing a local refresh rebuilds the layout', async () => {
      const f = fixture();
      const update = f.update(0, f.patch);
      f.view.wasm.pageCount = 3;
      f.complete(0);
      await update;
      assert.deepEqual(f.events, ['refresh-pages', 'document-activity-completed']);
      assert.deepEqual(f.paints, []);
      assert.equal(f.frames.length, 0);
    });
  } finally {
    if (originalFrame) globalThis.requestAnimationFrame = originalFrame;
    else Reflect.deleteProperty(globalThis, 'requestAnimationFrame');
    await vite.close();
  }
});

test('renderer preparation failure refreshes queued edits through the portable fallback', async (t) => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const { RendererSession } = await vite.ssrLoadModule('/src/view/renderer-session.ts');
    const rendererSession = new RendererSession(
      { backend: 'auto', source: 'url' }, { mode: 'default', source: 'default' },
      { preference: 'software', requested: 'software' }, 'screen',
      async () => assert.fail('portable recovery uses an existing renderer surface'),
    );
    t.mock.method(console, 'warn', () => {});
    const firstPreparation = deferred<boolean>();
    const firstStarted = deferred<void>();
    const calls: string[] = [];
    const view = Object.assign(Object.create(CanvasView.prototype), {
      disposed: false, rendererSelectionEpoch: 0, rendererSelectionPending: false,
      rendererSession, autoRendererReselectionTimer: null, pendingPageMutationRefreshes: [],
      wasm: {
        prepareCanvasMetrics: (_backend: string, _isCurrent: () => boolean, editedPage: number | null) => {
          if (editedPage !== 0) return Promise.reject(new Error('metrics preparation failed'));
          firstStarted.resolve();
          return firstPreparation.promise;
        },
        invalidateCanvasMetrics: () => calls.push('invalidate-metrics'),
      },
      applyRendererSelection: (selection: { backend: string; diagnostics: { fallbackReason: string } }) => {
        assert.equal(selection.backend, 'canvas2d');
        assert.equal(selection.diagnostics.fallbackReason, 'rendererPreparationFailed');
        view.rendererSelectionPending = false;
        calls.push('select-portable');
        return false;
      },
      scheduleAutoRendererReselection() {},
      refreshInvalidatedPage: () => assert.fail('portable renderer refresh already covers the page'),
      refreshPages: () => calls.push('refresh-pages'),
      eventBus: { emit: (event: string) => calls.push(event) },
    });
    const first = view.refreshInvalidatedPageForMutation({ pageIndex: 0, reason: 'text-edit' });
    await firstStarted.promise;
    await view.refreshInvalidatedPageForMutation({ pageIndex: 1, reason: 'text-edit' });
    firstPreparation.resolve(false);
    await first;
    assert.deepEqual(calls, ['invalidate-metrics', 'select-portable', 'refresh-pages', 'document-layout-refreshed']);
    assert.deepEqual(view.pendingPageMutationRefreshes, []);
  } finally {
    await vite.close();
  }
});

test('이전 quiet 타이머가 새 mutation의 metrics 대기를 무효화하지 않는다', async (t) => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const { RendererSession } = await vite.ssrLoadModule('/src/view/renderer-session.ts');
    const rendererSession = new RendererSession(
      { backend: 'auto', source: 'url' }, { mode: 'default', source: 'default' },
      { preference: 'software', requested: 'software' }, 'screen',
      async () => { throw new Error('이 검사에서는 backend를 초기화하지 않는다'); },
    );
    t.mock.timers.enable({ apis: ['setTimeout'] });
    const metrics = deferred<boolean>();
    let quietSelections = 0;
    const calls: string[] = [];
    const view = Object.assign(Object.create(CanvasView.prototype), {
      disposed: false, rendererSelectionEpoch: 0, zoomRefreshRequired: false,
      pendingPageMutationRefreshes: [],
      autoRendererReselectionTimer: null, rendererSession,
      wasm: { prepareCanvasMetrics: () => metrics.promise },
      applyRendererSelection: () => false,
      refreshPages: () => calls.push('layout'),
      eventBus: { emit: (event: string) => calls.push(event) },
      selectNextDocumentRevision: async () => {
        quietSelections++;
        view.rendererSelectionEpoch++;
        rendererSession.invalidateDocument();
        return null;
      },
    });
    view.scheduleAutoRendererReselection(); // 이전 편집의 quiet 예약.
    const mutation = view.refreshPagesForMutation();
    t.mock.timers.tick(300);
    metrics.resolve(false);
    await mutation;
    assert.equal(quietSelections, 0, '이전 예약이 대기 중인 최신 mutation을 선점하지 않는다');
    assert.deepEqual(calls, ['layout', 'document-layout-refreshed']);
    t.mock.timers.tick(300);
    assert.equal(quietSelections, 1, '최신 mutation 뒤의 quiet 재선택은 유지한다');
  } finally {
    t.mock.timers.reset();
    await vite.close();
  }
});

test('quiet 재선택의 최신 배치 완료만 선택 재투영에 전달한다', async (t) => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    t.mock.timers.enable({ apis: ['setTimeout'] });
    for (const boundary of ['changed', 'unchanged', 'stale', 'dispose']) {
      const pending = deferred<unknown>();
      let current = true;
      const calls: string[] = [];
      const view = Object.assign(Object.create(CanvasView.prototype), {
        disposed: false, autoRendererReselectionTimer: null,
        rendererSession: { isCurrent: () => current },
        selectNextDocumentRevision: () => pending.promise,
        refreshPages: () => calls.push('layout'),
        eventBus: { emit: (event: string) => calls.push(event) },
      });
      view.scheduleAutoRendererReselection();
      t.mock.timers.tick(300);
      if (boundary === 'stale') current = false;
      if (boundary === 'dispose') view.disposed = true;
      pending.resolve({ backendChanged: boundary !== 'unchanged', selection: {} });
      await Promise.resolve();
      assert.deepEqual(calls, boundary === 'changed' ? ['layout', 'document-layout-refreshed'] : [], boundary);
    }
  } finally {
    t.mock.timers.reset();
    await vite.close();
  }
});

test('자원 준비 중의 viewport·page replay는 최신 revision 준비 뒤에만 재개한다', async () => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true },
  });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const first = deferred<boolean>();
    const second = deferred<boolean>();
    let revision = 0;
    let prepares = 0;
    let configured = 0;
    const view = Object.assign(Object.create(CanvasView.prototype), {
      disposed: false, rendererSelectionEpoch: 0, zoomRefreshRequired: false,
      rendererSelectionPending: false, rendererRefreshDeferred: false,
      viewportManager: {
        cancelPendingZoomRaster: () => false,
        isZoomAnimating: () => assert.fail('자원 준비 전에 viewport replay가 시작됨'),
      },
      rendererSession: {
        invalidateDocument: () => { revision++; },
        resolve: async () => ({ backend: 'canvaskit', diagnostics: {
          decisionKey: String(revision), renderProfile: 'screen',
        } }),
        isCurrent: (selection: any) => selection.diagnostics.decisionKey === String(revision),
      },
      wasm: { prepareCanvasMetrics: () => (++prepares === 1 ? first : second).promise },
      pageRenderer: {
        getBackend: () => 'canvaskit',
        configure: () => { configured++; return false; },
        invalidateDocumentRevision() {},
      },
      eventBus: { emit() {} },
    });
    const old = view.selectNextDocumentRevision();
    await Promise.resolve(); await Promise.resolve();
    // 이전 쪽 목록과 폐기된 renderer 자원에는 접근 자체를 하지 않아야 한다.
    view.updateVisiblePages('scroll');
    view.renderPage(9);
    assert.equal(view.renderCanvas(9, {}), true, '대기 중에는 기존 surface를 유지한다');
    const latest = view.selectNextDocumentRevision();
    await Promise.resolve(); await Promise.resolve();
    first.resolve(false);
    assert.equal(await old, null);
    assert.equal(configured, 0, '오래된 완료는 replay를 재개하지 않는다');
    view.updateVisiblePages('resize');
    second.resolve(false);
    const selected = await latest;
    assert.equal(configured, 1);
    assert.equal(selected.backendChanged, true, 'backend가 같아도 대기 중 viewport 요청을 다시 그린다');
    assert.equal(view.deferRenderUntilRendererReady(), false, '최신 자원 준비 후에는 replay를 허용한다');
  } finally {
    await vite.close();
  }
});


test('현재 준비 실패만 portable fallback으로 복구하고 stale·dispose 실패는 최신 준비를 유지한다', async () => {
  const vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true } });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    const { RendererSession } = await vite.ssrLoadModule('/src/view/renderer-session.ts');
    for (const boundary of ['metrics', 'resolve', 'stale', 'stale-completed', 'document-switch', 'dispose']) {
      const session = new RendererSession({ backend: 'canvas2d', source: 'url' },
        { mode: 'default', source: 'default' }, { preference: 'software', requested: 'software' },
        'screen', async () => { throw new Error('unused'); });
      let reject!: (error: Error) => void;
      const pending = new Promise<boolean>((_, fail) => { reject = fail; });
      let invalidated = 0;
      let applied = 0;
      const view = Object.assign(Object.create(CanvasView.prototype), {
        disposed: false, rendererSelectionEpoch: 1, rendererSelectionPending: false,
        rendererRefreshDeferred: false, rendererSession: session,
        wasm: { prepareCanvasMetrics: () => pending, invalidateCanvasMetrics: () => { invalidated++; } },
        viewportManager: { cancelPendingZoomRaster: () => false },
        pageRenderer: { getBackend: () => 'canvas2d', configure: () => { applied++; return false; }, invalidateDocumentRevision() {} },
        eventBus: { emit() {} },
      });
      const result = view.prepareRendererRevision(1, boundary === 'resolve'
        ? () => pending.then(() => null) : () => session.resolve({}));
      await Promise.resolve(); await Promise.resolve(); await Promise.resolve();
      if (boundary === 'stale' || boundary === 'stale-completed' || boundary === 'document-switch') {
        view.rendererSelectionEpoch++;
        if (boundary === 'document-switch') session.beginDocument('replacement');
        if (boundary === 'stale-completed') {
          view.wasm.prepareCanvasMetrics = async () => false;
          await view.prepareRendererRevision(2, () => session.resolve({}));
        }
      }
      if (boundary === 'dispose') view.disposed = true;
      reject(new Error(`injected ${boundary} failure`));
      const recovered = await result;
      if (['stale', 'stale-completed', 'document-switch', 'dispose'].includes(boundary)) {
        assert.equal(recovered, null);
        assert.equal(invalidated, 0);
        assert.equal(applied, boundary === 'stale-completed' ? 1 : 0);
        assert.equal(view.rendererSelectionPending, boundary !== 'stale-completed', '오래된 실패는 최신 준비 상태를 변경하지 않는다');
      } else {
        assert.equal(recovered.selection.backend, 'canvas2d');
        assert.equal(recovered.selection.diagnostics.fallbackReason, 'rendererPreparationFailed');
        assert.match(recovered.selection.diagnostics.selectionError, /injected/);
        assert.equal(recovered.backendChanged, true);
        assert.equal(invalidated, 1, 'portable metrics를 다시 선택한다');
        assert.equal(applied, 1);
        assert.equal(view.deferRenderUntilRendererReady(), false, '같은 revision에서 repaint를 재개한다');
      }
    }
  } finally { await vite.close(); }
});

test('backend 전환은 최신 base의 페이지 정리 뒤 context를 폐기하고 준비 대기를 해제한다', async () => {
  const vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true } });
  try {
    const { CanvasView } = await vite.ssrLoadModule('/src/view/canvas-view.ts');
    for (const backend of ['canvaskit', 'canvas2d']) {
      const calls: string[] = [];
      const view = Object.assign(Object.create(CanvasView.prototype), {
        rendererSelectionPending: true, rendererRefreshDeferred: true,
        activeRendererDecisionKey: 'old', viewportManager: { cancelPendingZoomRaster: () => false },
        pageSurfaceLru: { clear: () => calls.push('lru') },
        pageRenderer: { getBackend: () => 'canvaskit', configure: () => true },
        releaseAllRenderedPages: () => calls.push('pages'),
        canvasPool: { discardAll: () => calls.push('contexts') },
        eventBus: { emit: () => calls.push('selection') },
      });
      assert.equal(view.applyRendererSelection({ backend, diagnostics: { decisionKey: 'new', renderProfile: 'screen' } }), true);
      assert.deepEqual(calls, backend === 'canvas2d'
        ? ['lru', 'pages', 'contexts', 'selection'] : ['lru', 'selection']);
      assert.equal(view.rendererSelectionPending, false);
      assert.equal(view.rendererRefreshDeferred, false);
    }
  } finally { await vite.close(); }
});
