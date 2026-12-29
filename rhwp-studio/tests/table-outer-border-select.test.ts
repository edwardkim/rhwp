// 주석 갱신: 2026-12-29 KST. 새 파일이라 직전 변경이 없다.
// 표의 네 바깥 선은 누르면 모두 표를 고른다. 왼쪽·위쪽 선은 끌어도 표 크기를 바꾸지 않는다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import { mergeBorderCoords } from '../src/engine/table-border-lines.ts';

// 실제 끌기 시작·끝 함수를 실행한다. DOM 과 명령 모듈은 이 경로에 필요 없다.
const source = readFileSync(new URL('../src/engine/input-handler-table.ts', import.meta.url), 'utf8');
const start = source.indexOf('function isOuterResizeEdge(');
const end = source.indexOf('\nexport function cancelImagePlacement', start);
assert.ok(start >= 0 && end > start);
const { startResizeDrag, finishResizeDrag, cleanupResizeDrag } = new Function(
  'MIN_TABLE_CELL_SIZE_HWP', 'document',
  `${stripTypeScriptTypes(source.slice(start, end)).replaceAll('export function', 'function')};
   return { startResizeDrag, finishResizeDrag, cleanupResizeDrag };`,
)(200, { addEventListener() {}, removeEventListener() {} });

// 왼쪽 위가 (100, 200)인 2×2 표. 칸은 가로 80, 세로 30.
const bboxes = [0, 1, 2, 3].map(cellIdx => ({
  cellIdx, row: cellIdx >> 1, col: cellIdx & 1, rowSpan: 1, colSpan: 1, pageIndex: 0,
  x: 100 + 80 * (cellIdx & 1), y: 200 + 30 * (cellIdx >> 1), w: 80, h: 30,
}));

function press(edge: { type: 'row' | 'col'; index: number }, from: [number, number], to = from) {
  const selected: unknown[] = [];
  const operations: unknown[] = [];
  const noop = () => {};
  const self: any = {
    cachedTableRef: { sec: 0, ppi: 3, ci: 1 },
    cachedCellBboxes: bboxes,
    tableResizeRenderer: {
      computeBorderLines: (cells: typeof bboxes) => ({
        rowLines: mergeBorderCoords(new Set(cells.flatMap(c => [c.y, c.y + c.h]))).positions
          .map((y, index) => ({ y, index, spans: [] })),
        colLines: mergeBorderCoords(new Set(cells.flatMap(c => [c.x, c.x + c.w]))).positions
          .map((x, index) => ({ x, index, spans: [] })),
      }),
      hideDragMarker: noop, clear: noop, hide: noop,
    },
    viewportManager: { getZoom: () => 1 },
    virtualScroll: { getPageOffset: () => 0, getPageWidth: () => 800, getPageLeftResolved: () => 0 },
    container: {
      style: {},
      querySelector: () => ({ clientWidth: 800, getBoundingClientRect: () => ({ left: 0, top: 0 }) }),
    },
    cursor: {
      clearSelection: noop, exitCellSelectionMode: noop, isInCellSelectionMode: () => false,
      enterTableObjectSelectionDirect: (...table: unknown[]) => selected.push(table),
      getPosition: () => null,
    },
    exitPictureObjectSelectionIfNeeded: noop, renderTableObjectSelection: noop,
    caret: { hide: noop }, fieldMarker: { hide: noop }, selectionRenderer: { clear: noop },
    eventBus: { emit: noop }, textarea: { focus: noop },
    executeOperation: (operation: unknown) => operations.push(operation),
    onMouseUpBound: noop,
  };
  self.cleanupResizeDrag = () => cleanupResizeDrag.call(self);
  startResizeDrag.call(self, { ...edge, pageIndex: 0 }, ...from, bboxes);
  finishResizeDrag.call(self, { clientX: to[0], clientY: to[1] });
  return { selected, operations };
}

const table = [[0, 3, 1, undefined]];

for (const [name, edge, at] of [
  ['왼쪽', { type: 'col', index: 0 }, [100, 215]],
  ['위쪽', { type: 'row', index: 0 }, [140, 200]],
  ['오른쪽', { type: 'col', index: 2 }, [260, 215]],
  ['아래쪽', { type: 'row', index: 2 }, [140, 260]],
] as const) {
  test(`${name} 바깥 선을 누르면 표를 고른다`, () => {
    const { selected, operations } = press(edge, [...at]);
    assert.deepEqual(selected, table);
    assert.deepEqual(operations, []);
  });
}

for (const [name, edge, at, to] of [
  ['왼쪽', { type: 'col', index: 0 }, [100, 215], [60, 215]],
  ['위쪽', { type: 'row', index: 0 }, [140, 200], [140, 240]],
] as const) {
  test(`${name} 바깥 선은 끌어도 크기를 바꾸지 않는다`, () => {
    const { selected, operations } = press(edge, [...at], [...to]);
    assert.deepEqual(selected, table);
    assert.deepEqual(operations, []);
  });
}

test('안쪽 선을 누르는 것으로는 표를 고르지 않는다', () => {
  assert.deepEqual(press({ type: 'col', index: 1 }, [180, 215]).selected, []);
  assert.deepEqual(press({ type: 'row', index: 1 }, [140, 230]).selected, []);
});
