import test from 'node:test';
import assert from 'node:assert/strict';

import { computeHangingIndentFormat, computeHangingIndentPx } from '../src/engine/hanging-indent.ts';
import { paragraphLengthFromPt, paragraphLengthFromPx } from '../src/core/paragraph-spacing.ts';

test('절대 pt 길이는 가장 가까운 정수 HWPUNIT을 먼저 고르고 단위 비트를 보존한다', () => {
  for (const [pt, raw] of [[0, 0], [0.0049, 0], [0.005, 2], [0.1, 20],
    [1.0049999999999997, 200], [1.005, 202], [1.01, 202], [1.015, 204], [4.567, 914], [1e-7, 0]]) {
    assert.equal(paragraphLengthFromPt(pt), raw);
    assert.equal(paragraphLengthFromPt(-pt), raw === 0 ? 0 : -raw);
  }
});

test('커서와 첫 줄 사이의 거리를 내어쓰기로 저장할 때 0.5 HWPUNIT 경계를 보존한다', () => {
  assert.equal(paragraphLengthFromPx(computeHangingIndentPx(117.5, 100)), 2626);
  assert.equal(paragraphLengthFromPx(-17.5), -2626);
  assert.equal(paragraphLengthFromPx(17.49), 2624);
  assert.equal(paragraphLengthFromPx(0), 0);
});

test('Shift+Tab 내어쓰기는 첫 줄 시작점을 기준으로 계산한다', () => {
  assert.equal(computeHangingIndentPx(140, 100), 40);
});

test('Shift+Tab 내어쓰기는 첫 줄보다 왼쪽인 커서를 0으로 보정한다', () => {
  assert.equal(computeHangingIndentPx(80, 100), 0);
});

test('Shift+Tab 내어쓰기는 비정상 좌표를 0으로 처리한다', () => {
  assert.equal(computeHangingIndentPx(Number.NaN, 100), 0);
  assert.equal(computeHangingIndentPx(140, Number.POSITIVE_INFINITY), 0);
});

// 한컴 2024 ParagraphShapeIndentAtCaret 측정값. 저장값은 HWPUNIT×2, 바탕글 10pt.
test('Shift+Tab 내어쓰기는 첫 줄 들여쓰기를 왼쪽 여백으로 옮겨 첫 줄을 제자리에 둔다', () => {
  const indented = { marginLeft: 0, indent: 13.3, marginLeftRaw: 0, indentRaw: 2000, marginLeftPx: 0, indentPx: 2000 / 150 };
  assert.deepEqual(computeHangingIndentFormat(146.7, 126.7, indented), { indent: -3000, marginLeft: 2000 });
  const both = { marginLeft: 13.3, indent: 6.7, marginLeftRaw: 2000, indentRaw: 1000, marginLeftPx: 2000 / 150, indentPx: 1000 / 150 };
  assert.deepEqual(computeHangingIndentFormat(140.3, 120.3, both), { indent: -3000, marginLeft: 3000 });
  assert.deepEqual(computeHangingIndentFormat(126.7, 126.7, indented), { indent: 0, marginLeft: 2000 });
});

test('Shift+Tab 내어쓰기는 글자 단위 들여쓰기를 보이는 길이만큼 왼쪽 여백으로 옮긴다', () => {
  const chars = { marginLeftRaw: 0, indentRaw: 401, marginLeftPx: 0, indentPx: 1000 / 75 };
  assert.deepEqual(computeHangingIndentFormat(139.7, 126.7, chars), { indent: -1950, marginLeft: 2000 });
});

test('Shift+Tab 내어쓰기는 이미 있는 내어쓰기를 바꾸고 왼쪽 여백은 그대로 둔다', () => {
  const hanging = { marginLeftRaw: 0, indentRaw: -1000, marginLeftPx: 0, indentPx: -1000 / 150 };
  assert.deepEqual(computeHangingIndentFormat(133.4, 113.4, hanging), { indent: -3000 });
});

test('Shift+Tab 내어쓰기는 첫 줄 시작보다 왼쪽인 커서에서 문단을 바꾸지 않는다', () => {
  const indented = { marginLeftRaw: 0, indentRaw: 2000, marginLeftPx: 0, indentPx: 2000 / 150 };
  assert.equal(computeHangingIndentFormat(113.4, 126.7, indented), null);
  assert.deepEqual(computeHangingIndentFormat(126.4, 126.7, indented), { indent: 0, marginLeft: 2000 });
  assert.equal(computeHangingIndentFormat(Number.NaN, 100, indented), null);
});
