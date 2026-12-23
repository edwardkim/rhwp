import test from 'node:test';
import assert from 'node:assert/strict';

import { dropCoveredRects } from '../src/engine/covered-rects.ts';

const rect = (pageIndex: number, x: number, y: number, width: number, height: number) => ({ pageIndex, x, y, width, height });

test('다른 표가 통째로 덮는 안쪽 표는 순서와 상관없이 뺀다', () => {
  const before = rect(7, 79, 98, 636, 913);
  const inner = rect(8, 96, 849, 610, 41);
  const outer = rect(8, 79, 98, 636, 926);
  assert.deepEqual(dropCoveredRects([before, inner, outer]), [before, outer]);
  assert.deepEqual(dropCoveredRects([outer, inner]), [outer]);
});

test('덮이지 않은 곳이 있거나 다른 쪽이면 남긴다', () => {
  const table = rect(3, 80, 100, 600, 300);
  const kept = [
    table,
    rect(4, 100, 150, 200, 50), // 다른 쪽
    rect(3, 100, 350, 200, 100), // 아래로 삐져나옴
    rect(3, 60, 150, 200, 50), // 왼쪽으로 삐져나옴
    rect(3, 80, 500, 600, 40), // 떨어져 있음
  ];
  assert.deepEqual(dropCoveredRects(kept), kept);
});

test('같은 자리의 사각형은 하나만 남긴다', () => {
  const table = rect(3, 80, 100, 600, 300);
  const rounded = rect(3, 80.2, 100.2, 600, 300);
  assert.deepEqual(dropCoveredRects([table, rounded, { ...table }]), [table]);
});
