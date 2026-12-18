// 관계형 검사. 주석 갱신 2026-12-19 08:48 KST. 직전 변경 2026-12-18 21:31:21 +0900, fbb25bffb75839e6bbf6b1e305fcb1c642908317.
// 2026-12-19 한컴 2020 Print, 96dpi 2px 색상 경계 보정 전 실루엣, A·M 각 1쪽.
// Native/fresh WASM 전쪽 최저 모두 100.00%. 근거는 mydocs/pr/assets/pr10518/pages.tsv에 있다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  TABLE_HANDLE_DRAG_START_PX,
  isDropInsideView,
  isTableHandleDragStarted,
  isTableLockedHandle,
  isTableSizeHandle,
  tableHandleCursor,
  tableHandleGuides,
  tableHandleTargetSize,
} from '../src/engine/table-handle-resize.ts';

// [#10403] 표 개체 손잡이 끌기로 표 크기 바꾸기 — 한/글 2022 실측 규칙.
// 손잡이 판정·끌기 시작·안내선·놓을 때 크기 계산은 순수 함수로, 마우스·키 배선은 소스로 본다.
// 엔진 값은 tests/cases/issue_10403_table_handle_scale.rs, 실제 끌기는 e2e/table-handle-resize-issue10403.test.mjs.

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));
const source = (path: string): string => readFileSync(join(rootDir, path), 'utf8');

function block(src: string, from: string, to: string): string {
  const start = src.indexOf(from);
  assert.notEqual(start, -1, `${from} 를 찾을 수 있어야 한다`);
  const end = src.indexOf(to, start + from.length);
  assert.notEqual(end, -1, `${to} 를 찾을 수 있어야 한다`);
  return src.slice(start, end);
}

test('크기 손잡이는 e·s·se 셋, 나머지 다섯은 금지(옮기기)', () => {
  for (const d of ['e', 's', 'se'] as const) {
    assert.equal(isTableSizeHandle(d), true, d);
    assert.equal(isTableLockedHandle(d), false, d);
  }
  for (const d of ['nw', 'n', 'ne', 'w', 'sw'] as const) {
    assert.equal(isTableSizeHandle(d), false, d);
    assert.equal(isTableLockedHandle(d), true, d);
  }
  assert.equal(isTableSizeHandle(null), false);
  assert.equal(isTableLockedHandle(null), false);
});

test('커서: e 가로, s 세로, se 대각, 금지 손잡이는 move', () => {
  assert.equal(tableHandleCursor('e'), 'ew-resize');
  assert.equal(tableHandleCursor('s'), 'ns-resize');
  assert.equal(tableHandleCursor('se'), 'nwse-resize');
  for (const d of ['nw', 'n', 'ne', 'w', 'sw'] as const) assert.equal(tableHandleCursor(d), 'move', d);
});

test('끌기 시작: 3px 미만은 누르기만, 3px 이상이면 끌기', () => {
  assert.equal(TABLE_HANDLE_DRAG_START_PX, 3);
  assert.equal(isTableHandleDragStarted(0, 0), false);
  assert.equal(isTableHandleDragStarted(2, 2), false);
  assert.equal(isTableHandleDragStarted(3, 0), true);
  assert.equal(isTableHandleDragStarted(0, -3), true);
});

test('안내선: se 십자, e 세로선만, s 가로선만', () => {
  assert.deepEqual(tableHandleGuides('se'), { vertical: true, horizontal: true });
  assert.deepEqual(tableHandleGuides('e'), { vertical: true, horizontal: false });
  assert.deepEqual(tableHandleGuides('s'), { vertical: false, horizontal: true });
});

test('놓을 때 새 크기: 화면 px ÷ 확대 × 75 HU, 바꾸지 않는 방향은 0', () => {
  // A 실측: 시작 31406×11051, se 를 100% 에서 +20/+10px → 너비 +1500, 높이 +750
  assert.deepEqual(tableHandleTargetSize('se', 31406, 11051, 20, 10, 1), { width: 32906, height: 11801 });
  // e 는 대각선으로 끌어도 너비만, s 는 높이만
  assert.deepEqual(tableHandleTargetSize('e', 31406, 11051, 20, 37, 1), { width: 32906, height: 0 });
  assert.deepEqual(tableHandleTargetSize('s', 31406, 11051, -50, 10, 1), { width: 0, height: 11801 });
  // 200% 확대면 같은 화면 거리가 절반
  assert.deepEqual(tableHandleTargetSize('se', 31406, 11051, 20, 10, 2), { width: 32156, height: 11426 });
  // 표보다 더 줄이면 1 HU 로 막고 나머지 최소는 엔진이 정한다
  assert.deepEqual(tableHandleTargetSize('se', 1000, 1000, -5000, -5000, 1), { width: 1, height: 1 });
});

test('시작점으로 돌아오거나 한 축만 움직이면 그 축의 크기를 보내지 않는다', () => {
  for (const handle of ['e', 's', 'se'] as const) {
    assert.deepEqual(tableHandleTargetSize(handle, 31406, 11383, 0, 0, 1), { width: 0, height: 0 });
    assert.equal(tableHandleCursor(handle, true), 'not-allowed');
  }
  assert.equal(tableHandleCursor('w', true), 'move');
  assert.deepEqual(tableHandleTargetSize('se', 31406, 11383, 60, 0, 1), { width: 35906, height: 0 });
  assert.deepEqual(tableHandleTargetSize('se', 31406, 11383, 0, 20, 1), { width: 0, height: 12883 });
});

test('편집 화면 밖에서 놓으면 취소', () => {
  const view = { left: 10, top: 20, right: 810, bottom: 620 };
  assert.equal(isDropInsideView(400, 300, view), true);
  assert.equal(isDropInsideView(5, 300, view), false);
  assert.equal(isDropInsideView(400, 700, view), false);
});

test('누르기 배선: 크기 손잡이 판정이 표 상자 판정보다 먼저, 금지 손잡이는 표 안 누르기와 같게', () => {
  const mouse = source('src/engine/input-handler-mouse.ts');
  const press = mouse.indexOf('if (isTableSizeHandle(handleDir) && startTableHandlePress.call(this, e, handleDir, ref)) return;');
  assert.notEqual(press, -1);
  const locked = mouse.indexOf('const onLockedHandle = isTableLockedHandle(handleDir);', press);
  assert.notEqual(locked, -1);
  assert.match(mouse.slice(locked), /onLockedHandle \|\|\s*\(px >= bbox\.x/, '금지 손잡이는 표 상자 밖이어도 표 안 누르기(옮기기)로 간다');
});

test('끌기 중 이동은 안내선만, 놓기는 엔진 한 번 + 스냅샷 되돌리기 한 번 + 표 선택 유지', () => {
  const mouse = source('src/engine/input-handler-mouse.ts');
  assert.match(mouse, /if \(this\.tableHandleDragState\) \{\s*updateTableHandleDrag\.call\(this, e\);\s*return;/);
  assert.match(mouse, /if \(this\.tableHandleDragState\) \{\s*finishTableHandleDrag\.call\(this, _e\);\s*return;/);
  const update = block(mouse, 'function updateTableHandleDrag(', 'export function cancelTableHandleDrag(');
  assert.match(update, /renderSizeGuides\(/);
  assert.doesNotMatch(update, /scaleTableByPath|executeOperation|renderMultiPage/);
  const finish = block(mouse, 'function finishTableHandleDrag(', 'function selectOleObjectFromHit(');
  assert.equal(finish.split('wasm.scaleTableByPath(').length - 1, 1);
  assert.match(finish, /kind: 'snapshot'/);
  assert.match(finish, /isDropInsideView\(/);
  assert.match(finish, /selectTableObject\.call\(this/);
});

test('Esc 는 끌기를 취소(표 크기 그대로)', () => {
  const kb = source('src/engine/input-handler-keyboard.ts');
  assert.match(kb, /if \(this\.tableHandleDragState && e\.key === 'Escape'\) \{\s*e\.preventDefault\(\);\s*this\.cancelTableHandleDrag\(\);\s*return;/);
  const cancel = block(source('src/engine/input-handler-mouse.ts'), 'export function cancelTableHandleDrag(', 'function finishTableHandleDrag(');
  assert.doesNotMatch(cancel, /scaleTableByPath|executeOperation/);
  assert.match(cancel, /clearDragPreview\(\)/);
});

test('표 개체 선택은 표 손잡이 모양(e·s·se 살아 있음, 나머지 금지)으로 그린다', () => {
  assert.match(source('src/engine/input-handler.ts'), /renderMultiPage\(pageBboxes, zoom, sizeProtected, true\)/);
  const renderer = source('src/engine/table-object-renderer.ts');
  assert.match(renderer, /createTableHandle\(/);
  assert.match(renderer, /renderSizeGuides\(/);
});
