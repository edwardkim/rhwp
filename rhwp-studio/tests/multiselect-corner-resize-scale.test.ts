import test from 'node:test';
import assert from 'node:assert/strict';
import { multiResizeScales } from '../src/engine/picture-resize.ts';

const original = { w: 480, h: 120 };
const resized = { width: 240, height: 90 };

test('#2823 혼합 선택의 모서리는 높이에 세로 배율을 사용한다', () => {
  for (const dir of ['ne', 'se', 'sw', 'nw']) {
    assert.deepEqual(multiResizeScales(dir, original, resized, false), { sx: 0.5, sy: 0.75 });
  }
});

test('#10851 그림 모서리는 공통 배율을 사용하고 가운데 손잡이는 한 축만 바꾼다', () => {
  for (const dir of ['ne', 'se', 'sw', 'nw']) {
    assert.deepEqual(multiResizeScales(dir, original, resized, true), { sx: 0.5, sy: 0.5 });
  }
  for (const dir of ['n', 's']) {
    assert.deepEqual(multiResizeScales(dir, original, resized, false), { sx: 1, sy: 0.75 });
  }
  for (const dir of ['e', 'w']) {
    assert.deepEqual(multiResizeScales(dir, original, resized, false), { sx: 0.5, sy: 1 });
  }
});
