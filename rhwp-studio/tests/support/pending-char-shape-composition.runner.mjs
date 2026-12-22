// 표 셀에서 예약 글자 모양을 켜고 한글을 조합할 때의 캐럿·조합 상자·다시 그릴 범위를 검증한다.
// 실제 onInput·updateCaret·CursorState·InsertText 경로를 한 줄짜리 셀 모델에 대고 실행하므로
// wasm 빌드가 없어도 돈다. command.ts 의 파라미터 프로퍼티 때문에 부모 테스트가
// --experimental-transform-types 로 spawn 한다(overwrite-mode.runner.mjs 와 같은 패턴).
import { registerHooks } from 'node:module';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import assert from 'node:assert/strict';

const srcDir = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'src');
const WASM_ENTRY_STUB = 'data:text/javascript,export default async function init() {}'
  + ' export class HwpDocument {} export function version() { return "0"; }';

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.endsWith('.json')) return nextResolve(specifier, context);
    if (specifier === '@wasm/rhwp.js') return { url: WASM_ENTRY_STUB, shortCircuit: true };
    if (specifier.startsWith('@/')) {
      const abs = join(srcDir, specifier.slice(2));
      return { url: pathToFileURL(abs.endsWith('.ts') ? abs : abs + '.ts').href, shortCircuit: true };
    }
    if ((specifier.startsWith('./') || specifier.startsWith('../')) && !/\.[cm]?[tj]s$/.test(specifier)) {
      const parent = context.parentURL ? dirname(fileURLToPath(context.parentURL)) : srcDir;
      return { url: pathToFileURL(join(parent, specifier + '.ts')).href, shortCircuit: true };
    }
    return nextResolve(specifier, context);
  },
});

const { InputHandler } = await import(pathToFileURL(join(srcDir, 'engine', 'input-handler.ts')).href);
const { CursorState } = await import(pathToFileURL(join(srcDir, 'engine', 'cursor.ts')).href);
const { TextMutationEffectAccumulator } = await import(pathToFileURL(join(srcDir, 'engine', 'command.ts')).href);

const cellPosition = (charOffset) => ({
  sectionIndex: 0, paragraphIndex: 0, charOffset,
  parentParaIndex: 0, controlIndex: 0, cellIndex: 0, cellParaIndex: 0,
  cellPath: [{ controlIndex: 0, cellIndex: 0, cellParaIndex: 0 }],
});

/** 한 줄 셀 문단. 글자마다 크기만 두고 줄에서 가장 큰 글자가 기준선과 줄 높이를 정한다. */
function makeCell(sizes, defaultSize) {
  const lineTop = 40;
  let revision = 0;
  const lineSize = () => Math.max(defaultSize, ...sizes);
  const rectAt = (offset) => {
    // 엔진 조회처럼 앞 글자의 상자를 먼저 쓰고, 줄의 첫 자리에서는 뒤 글자를 쓴다.
    const height = sizes[offset - 1] ?? sizes[offset] ?? defaultSize;
    return {
      pageIndex: 0,
      x: 10 + sizes.slice(0, offset).reduce((sum, size) => sum + size, 0),
      y: lineTop + (lineSize() - height) * 0.8,
      height,
      cellBounds: { x: 5, y: 30, w: 300, h: 100 },
      cellOverflowed: false,
    };
  };
  const query = (offset) => {
    wasm.exactQueries += 1;
    return rectAt(offset);
  };
  const replace = (offset, deleteCount, text) => {
    const sourceCharOffset = offset + deleteCount;
    const before = rectAt(sourceCharOffset).x;
    const added = [...text].map(() => sizes[offset - 1] ?? defaultSize);
    sizes.splice(offset, deleteCount, ...added);
    const targetCharOffset = offset + added.length;
    revision += 1;
    return {
      ok: true,
      charOffset: targetCharOffset,
      paginationDeferred: true,
      cellFlowChanged: false,
      focusedPageTreePatched: true,
      focusedCursorGeometry: {
        baseRevision: revision - 1, revision, sourceCharOffset, targetCharOffset,
        deltaX: rectAt(targetCharOffset).x - before,
        startRect: rectAt(offset),
      },
      focusedPagePatch: { pageIndex: 0, x: 5, y: lineTop, width: 300, height: lineSize() },
    };
  };
  const wasm = {
    exactQueries: 0,
    pageCount: 1,
    rectAt,
    lineBottom: () => lineTop + lineSize(),
    getCellTextDirection: () => 0,
    getFieldInfoAt: () => ({ inField: false }),
    getCursorRectByPath: (_section, _para, _path, offset) => query(offset),
    getCursorRectByPathNear: (_section, _para, _path, offset) => query(offset),
    getCursorRectInCell: (_section, _para, _control, _cell, _cellPara, offset) => query(offset),
    insertTextInCellDeferredPagination: (_section, _para, _control, _cell, _cellPara, offset, text) =>
      replace(offset, 0, text),
    replaceTextInCellDeferredPagination: (_section, _para, _control, _cell, _cellPara, offset, count, text) =>
      replace(offset, count, text),
    applyCharFormatInCellByPath: (_section, _para, _path, from, to, json) => {
      sizes.fill(JSON.parse(json).fontSize / 100, from, to);
    },
  };
  return wasm;
}

/** 생성자(=DOM) 없이 실제 프로토타입 메서드로 셀 끝에서 조합을 갱신한다. */
function composeAtEnd(sizes, defaultSize, format) {
  const wasm = makeCell(sizes, defaultSize);
  const anchor = cellPosition(sizes.length);
  const cursor = new CursorState(wasm);
  cursor.moveTo(anchor);
  let shown = null;
  let repaint = null;
  const handler = Object.assign(Object.create(InputHandler.prototype), {
    active: true, isComposing: true, insertMode: true,
    cursor, wasm,
    textarea: { value: '' },
    compositionAnchor: anchor, compositionLength: 0,
    _compositionCovered: null, _compositionFragment: null,
    pendingCharShape: null, pendingCharShapeAnchor: null,
    rawTextMutationEffects: new TextMutationEffectAccumulator(),
    deferredPaginationRunner: { cancel() {}, hasPendingWork: () => false },
    deferredPaginationPending: false, deferredPaginationFlushTimer: null,
    scheduleDeferredPaginationFlush() {},
    viewportManager: { getZoom: () => 1 },
    caret: {
      showComposition: (start, width) => { shown = { start, width }; },
      hideComposition() {},
      update() {},
    },
    eventBus: {
      emit: (event, payload) => { if (event === 'document-page-invalidated') repaint = payload; },
    },
    canInsertTextInFormMode: () => true,
    canDeleteTextInFormMode: () => true,
    adjustExitedFieldEndCaretRect: (rect) => rect,
    compositionOverlayStartRect: (_anchor, rect) => rect,
    getCharPropertiesAtCursor: () => ({}),
    scrollCaretIntoView() {}, updateSelection() {}, emitCursorFormatState() {}, updateFieldMarkers() {},
  });
  if (format) handler.applyCharFormat(format);
  wasm.exactQueries = 0;
  return ['ㅎ', '하', '한'].map((text) => {
    shown = null;
    repaint = null;
    handler.textarea.value = text;
    assert.equal(handler.onInput(), undefined);
    return {
      shown, repaint,
      caret: cursor.getRect(),
      expectedStart: wasm.rectAt(anchor.charOffset),
      expectedEnd: wasm.rectAt(anchor.charOffset + 1),
      lineBottom: wasm.lineBottom(),
      exactQueries: wasm.exactQueries,
    };
  });
}

function assertCurrentLayout(steps, label) {
  for (const step of steps) {
    assert.deepEqual(step.shown?.start, step.expectedStart, `${label}: 조합 상자는 지금 줄의 시작 글자에 맞는다`);
    assert.deepEqual(step.caret, step.expectedEnd, `${label}: 캐럿은 지금 줄의 조합 끝에 맞는다`);
    assert.equal(step.repaint?.pageIndex, 0, `${label}: 조합한 쪽을 다시 그린다`);
    const patch = step.repaint.focusedPagePatch;
    if (patch) {
      assert.ok(patch.y + patch.height >= step.lineBottom, `${label}: 다시 그릴 범위가 지금 줄을 모두 담는다`);
    }
  }
}

// 큰 글자가 끼면 앞 글자의 크기는 그대로여도 줄의 기준선이 내려간다.
{
  const plainTop = makeCell([10, 10], 10).rectAt(2).y;
  const steps = composeAtEnd([10, 10], 10, { fontSize: 2000 });
  assert.ok(steps[0].expectedStart.y > plainTop, '전제: 예약한 크기가 줄의 기준선을 옮긴다');
  assertCurrentLayout(steps, '기존 글자 뒤');
}

// 빈 셀에서는 조합 글자 자체가 시작 상자의 높이를 정한다.
{
  const steps = composeAtEnd([], 10, { fontSize: 2000 });
  assert.equal(steps[0].expectedStart.height, 20, '전제: 첫 글자가 예약한 크기를 따른다');
  assertCurrentLayout(steps, '빈 셀');
}

// 예약이 없으면 치환 결과의 좌표와 좁은 범위를 그대로 쓴다.
{
  const steps = composeAtEnd([10, 10], 10, null);
  assertCurrentLayout(steps, '예약 없음');
  assert.equal(steps.at(-1).exactQueries, 0, '예약이 없으면 좌표를 다시 조회하지 않는다');
  assert.ok(steps.every((step) => step.repaint.focusedPagePatch), '예약이 없으면 고친 줄만 다시 그린다');
}

console.log('PENDING_CHAR_SHAPE_COMPOSITION_OK');
