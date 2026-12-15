import assert from 'node:assert/strict';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import { EventBus } from '../src/core/event-bus.ts';

test('링크와 표 hover는 한 프레임의 마지막 위치만 공유한다', async t => {
  const vite = await createServer({
    root: fileURLToPath(new URL('..', import.meta.url)), appType: 'custom', logLevel: 'silent',
    server: { middlewareMode: true, hmr: false, watch: null },
  });
  t.after(() => vite.close());
  const mouse = await vite.ssrLoadModule('/src/engine/input-handler-mouse.ts');
  const links = await vite.ssrLoadModule('/src/engine/input-handler-hyperlink.ts');
  const frames = new Map<number, FrameRequestCallback>();
  let next = 0;
  const request = globalThis.requestAnimationFrame, cancel = globalThis.cancelAnimationFrame;
  globalThis.requestAnimationFrame = callback => { frames.set(++next, callback); return next; };
  globalThis.cancelAnimationFrame = id => { frames.delete(id); };
  t.after(() => {
    if (request) globalThis.requestAnimationFrame = request;
    else Reflect.deleteProperty(globalThis, 'requestAnimationFrame');
    if (cancel) globalThis.cancelAnimationFrame = cancel;
    else Reflect.deleteProperty(globalThis, 'cancelAnimationFrame');
  });
  const flush = () => {
    const callbacks = [...frames.values()];
    frames.clear();
    for (const callback of callbacks) callback(0);
  };

  function fixture() {
    const state = { zoom: 2, top: 4, uri: 'https://a.test/', cell: false, selected: false };
    const hits: number[][] = [];
    const calls = { context: 0, rects: 0, markers: 0, pictures: 0, drag: 0 };
    const container = Object.assign(new EventTarget(), {
      title: '', style: { cursor: '' },
      removeAttribute(key: string) { if (key === 'title') this.title = ''; },
      querySelector: () => ({
        clientWidth: 600, getBoundingClientRect: () => ({ left: 5, top: state.top }),
      }),
    });
    const rects = () => {
      calls.rects++;
      return [{ pageIndex: 0, x: 15, y: 5, width: 10, height: 10 }];
    };
    const self: any = {
      container, eventBus: new EventBus(), canEditHyperlink: () => true,
      cursor: {
        isInPictureObjectSelection: () => false, isInTableObjectSelection: () => false,
        hasSelection: () => state.selected,
      },
      viewportManager: { getZoom: () => state.zoom },
      virtualScroll: {
        getPageAtPoint: () => 0, getPageLeftResolved: () => 10, getPageOffset: () => 8,
      },
      wasm: {
        pageCount: 1, documentGeneration: 1,
        hitTest(page: number, x: number, y: number) {
          hits.push([page, x, y]);
          const body = { sectionIndex: 0, paragraphIndex: 0, charOffset: 2 };
          return state.cell
            ? { ...body, parentParaIndex: 0, controlIndex: 1, cellIndex: 0, cellParaIndex: 0 }
            : body;
        },
        getHyperlinkContext() {
          calls.context++;
          return { links: state.uri ? [{ fieldId: 7, start: 1, end: 4, uri: state.uri }] : [] };
        },
        classifyHyperlinkDestination: () => ({ kind: 'web' }),
        getSelectionRects: rects, getSelectionRectsInCellByPath: rects,
        getTableCellBboxes: () => [{ pageIndex: 0, cellIdx: 0 }],
      },
      tableBboxFetchFailures: new Set(),
      tableResizeRenderer: {
        clear() {}, hitTestBorder: () => ({ type: 'row' }), showMarker() { calls.markers++; },
      },
      findPictureAtClick() { calls.pictures++; return null; },
      updateTextSelectionDragPointer(e: MouseEvent) { self.lastX = e.clientX; },
      updateTextSelectionDragFromPointer() { calls.drag++; },
    };
    self.pointerHover = mouse.watchPointerHover(self);
    const event = (clientX = 55) => ({ clientX, clientY: 32, button: 0 });
    const move = (e = event()) => mouse.onMouseMove.call(self, e);
    return { self, state, container, hits, calls, move, event };
  }

  await t.test('이벤트를 보관하지 않고 링크 우선순위와 표·그림 판정을 유지한다', () => {
    const { self, state, container, hits, calls, move, event } = fixture();
    for (let x = 0; x < 100; ++x) move(event(x));
    const last = event();
    move(last);
    last.clientX = 500;
    assert.equal(frames.size, 1);
    assert.equal(hits.length, 0);
    flush();
    assert.deepEqual(hits, [[0, 20, 10]]);
    assert.deepEqual([calls.context, calls.rects, calls.pictures], [1, 1, 0]);
    assert.equal(container.title, state.uri);
    state.cell = true;
    move(); flush();
    assert.equal(calls.markers, 0);
    assert.equal(container.style.cursor, 'pointer');
    state.uri = '';
    move(); flush();
    assert.equal(container.title, '');
    assert.equal(container.style.cursor, 'row-resize');
    assert.deepEqual([hits.length, calls.context, calls.markers], [3, 3, 1]);
    state.cell = false;
    self.tableResizeRenderer.hitTestBorder = () => null;
    move(); flush();
    assert.deepEqual([hits.length, calls.pictures], [4, 1]);
    self.pointerHover.dispose();
  });

  await t.test('보호 셀 안내와 링크가 전환되어도 다른 도구의 커서는 지우지 않는다', () => {
    const { self, state, container, hits, move } = fixture();
    state.cell = true;
    state.uri = '';
    self.protectedCellHoverEl = { style: {} };
    self.wasm.getCellProperties = () => ({ cellProtect: true });
    self.tableResizeRenderer.hitTestBorder = () => null;
    move(); flush();
    assert.equal(self.protectedCellHoverEl.style.display, 'flex');
    assert.equal(container.style.cursor, 'not-allowed');
    state.uri = 'https://link.test/';
    move(); flush();
    assert.equal(self.protectedCellHoverEl.style.display, 'none');
    assert.equal(container.style.cursor, 'pointer');
    container.style.cursor = 'crosshair';
    self.eventBus.emit('picture-object-selection-changed', true);
    assert.equal(container.style.cursor, 'crosshair');
    assert.equal(container.title, '');
    assert.equal(hits.length, 2);
    self.pointerHover.dispose();
  });

  await t.test('마우스 이탈과 스크롤은 보호 셀 안내를 숨기고 다른 도구의 커서는 보존한다', () => {
    const { self, state, container, move } = fixture();
    state.cell = true;
    state.uri = '';
    self.protectedCellHoverEl = { style: {} };
    self.wasm.getCellProperties = () => ({ cellProtect: true });
    self.tableResizeRenderer.hitTestBorder = () => null;
    move(); flush();
    assert.equal(self.protectedCellHoverEl.style.display, 'flex');
    container.dispatchEvent(new Event('mouseleave'));
    assert.equal(self.protectedCellHoverEl.style.display, 'none');
    assert.equal(container.style.cursor, '');
    move(); flush();
    container.style.cursor = 'crosshair';
    self.eventBus.emit('viewport-scroll');
    assert.equal(self.protectedCellHoverEl.style.display, 'none');
    assert.equal(container.style.cursor, 'crosshair');
    container.style.cursor = 'not-allowed';
    self.pointerHover.dispose();
    assert.equal(container.style.cursor, 'not-allowed');
  });

  await t.test('표 경계 표시는 배율 변경 시 지우되 마우스 누름과 드래그 중에는 보존한다', () => {
    const { self, state, container, move } = fixture();
    state.cell = true;
    state.uri = '';
    let cleared = 0;
    self.tableResizeRenderer.clear = () => { cleared++; };
    move(); flush();
    assert.equal(container.style.cursor, 'row-resize');
    self.eventBus.emit('zoom-changed');
    assert.deepEqual([cleared, container.style.cursor], [1, '']);
    move(); flush();
    container.style.cursor = 'crosshair';
    container.dispatchEvent(new Event('mouseleave'));
    assert.deepEqual([cleared, container.style.cursor], [2, 'crosshair']);
    self.tableResizeRenderer.hitTestBorder = () => ({ type: 'col' });
    move(); flush();
    self.pointerHover.cancelPending();
    assert.deepEqual([cleared, container.style.cursor], [2, 'col-resize']);
    self.isResizeDragging = true;
    self.eventBus.emit('viewport-scroll');
    container.dispatchEvent(new Event('mouseleave'));
    assert.deepEqual([cleared, container.style.cursor], [2, 'col-resize']);
    self.pointerHover.dispose();
  });

  await t.test('같은 위치도 문서 변경, 배율, 스크롤 이후 다시 읽고 늦은 프레임을 버린다', () => {
    const { self, state, container, hits, move } = fixture();
    move(); flush();
    for (const signal of ['document-mutated', 'document-changed', 'document-swapped', 'zoom-changed', 'viewport-scroll']) {
      move();
      const late = [...frames.values()][0];
      self.eventBus.emit(signal);
      assert.equal(container.title, '');
      assert.equal(frames.size, 0);
      state.uri = 'https://b.test/' + signal;
      const before = hits.length;
      move();
      late(0);
      assert.equal(hits.length, before);
      flush();
      assert.equal(container.title, state.uri);
    }
    move();
    state.zoom = 1;
    state.top = -6;
    flush();
    assert.deepEqual(hits.at(-1), [0, 40, 30]);
    assert.equal(container.title, '');
    const before = hits.length;
    move(); self.wasm.documentGeneration++; flush();
    move(); container.dispatchEvent(new Event('mouseleave')); flush();
    move(); self.pointerHover.dispose(); flush();
    assert.equal(hits.length, before);
  });

  await t.test('누름·놓기는 즉시 재조회하고 선택 드래그는 독립된 프레임을 쓴다', () => {
    const { self, state, hits, calls, move, event } = fixture();
    move(); flush();
    state.uri = 'https://clicked.test/';
    links.rememberHyperlinkClick(self, event());
    assert.equal(self.hyperlinkClick.hit.link.uri, state.uri);
    state.uri = '';
    links.followHyperlinkClick(self, event());
    assert.equal(hits.length, 3);
    state.uri = 'https://other.test/';
    links.rememberHyperlinkClick(self, event());
    state.selected = true;
    links.followHyperlinkClick(self, event());
    assert.equal(hits.length, 4);
    move();
    self.isDragging = true;
    move(event(10)); move(event(20));
    flush();
    assert.deepEqual([self.lastX, calls.drag, hits.length], [20, 1, 4]);
    self.pointerHover.dispose();
  });
});
