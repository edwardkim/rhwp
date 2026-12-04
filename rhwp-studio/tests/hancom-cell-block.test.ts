import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { makeAutoFillRule, planAutoFill } from '../src/engine/table-auto-fill.ts';
import { resolveCellBlockLetterShortcut } from '../src/command/contextual-shortcut.ts';

function take(seeds: string[], n: number): string[] {
  const rule = makeAutoFillRule(seeds)!;
  return Array.from({ length: n }, () => rule());
}

test('자동 채우기: 등차 숫자, 소수, 0 채움, 앞뒤 글자', () => {
  assert.deepEqual(take(['1', '2'], 3), ['3', '4', '5']);
  assert.deepEqual(take(['10', '7'], 3), ['4', '1', '-2']);
  assert.deepEqual(take(['0.5', '1.0'], 2), ['1.5', '2.0']);
  assert.deepEqual(take(['001', '002'], 2), ['003', '004']);
  assert.deepEqual(take(['1월', '2월'], 2), ['3월', '4월']);
  assert.deepEqual(take(['제1장'], 2), ['제2장', '제3장'], '글자가 섞인 숫자 하나는 1씩 늘린다');
  assert.deepEqual(take(['7'], 3), ['7', '7', '7'], '숫자 하나는 되풀이한다');
});

test('자동 채우기: 내장 목록은 순환하고 간격을 따른다', () => {
  assert.deepEqual(take(['월', '화'], 6), ['수', '목', '금', '토', '일', '월']);
  assert.deepEqual(take(['갑'], 2), ['을', '병']);
  assert.deepEqual(take(['①', '③'], 2), ['⑤', '⑦']);
  assert.deepEqual(take(['가', '나'], 2), ['다', '라']);
  assert.deepEqual(take(['A'], 2), ['B', 'C']);
});

test('자동 채우기: 규칙이 없으면 값을 차례로 되풀이한다', () => {
  assert.deepEqual(take(['사과', '배'], 4), ['사과', '배', '사과', '배']);
});

test('자동 채우기 계획: 첫 칸이 빈 줄은 앞 줄 규칙을 잇고, 블록 첫 칸이 비면 하지 않는다', () => {
  // 한컴 도움말 예: 5×5 블록의 첫 줄 1, 2 → 3..25
  const lines = [['1', '2', null, null, null], ...Array.from({ length: 4 }, () => [null, null, null, null, null])];
  const plan = planAutoFill(lines)!;
  const values = plan.flatMap((m, i) => [...m.entries()].map(([k, v]) => [i, k, v]));
  assert.equal(values.length, 23);
  assert.deepEqual(values[0], [0, 2, '3']);
  assert.deepEqual(values[values.length - 1], [4, 4, '25']);
  // 새 첫 값이 있는 줄은 새 규칙
  const mixed = planAutoFill([['1', '2', null], ['월', null, null]])!;
  assert.deepEqual([...mixed[1].values()], ['화', '수']);
  assert.equal(planAutoFill([[null, '1']]), null);
  // 처음 빈 칸 뒤의 값은 덮어쓴다
  assert.deepEqual([...planAutoFill([['1', '2', null, 'x']])![0].entries()], [[2, '3'], [3, '4']]);
});

test('셀 블록 T 표 뒤집기, A 자동 채우기 (영문·한글 자판)', () => {
  const ctx = { inCellSelectionMode: true };
  const key = (k: string, code: string) => ({ key: k, code, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false, isComposing: false, keyCode: 0 }) as KeyboardEvent;
  assert.deepEqual(resolveCellBlockLetterShortcut(key('t', 'KeyT'), ctx), { kind: 'dispatch', commandId: 'table:flip' });
  assert.deepEqual(resolveCellBlockLetterShortcut(key('ㅅ', 'KeyT'), ctx), { kind: 'dispatch', commandId: 'table:flip' });
  assert.deepEqual(resolveCellBlockLetterShortcut(key('a', 'KeyA'), ctx), { kind: 'dispatch', commandId: 'table:auto-fill' });
  assert.deepEqual(resolveCellBlockLetterShortcut(key('ㅁ', 'KeyA'), ctx), { kind: 'dispatch', commandId: 'table:auto-fill' });
});

test('셀 블록 Shift/Alt+방향키·PageUp/Home·Enter, 셀 안 Ctrl+Alt+방향키가 연결된다', () => {
  const src = readFileSync(new URL('../src/engine/input-handler-keyboard.ts', import.meta.url), 'utf8');
  const block = src.slice(src.indexOf('// ─── 셀 선택 모드 중 키 처리'), src.indexOf('if (moveTableCellByAltArrow.call(this, e)) return;'));
  const edge = block.indexOf("moveCellBlockEdge.call(this, key, e.shiftKey ? 'cell' : 'line')");
  const arrows = block.indexOf('getCellSelectionArrowAction(e)');
  assert.ok(edge >= 0 && arrows > edge, 'Shift/Alt+방향키는 블록 이동보다 먼저');
  assert.match(block, /jumpCellBlock\.call\(this, e\.key\)/);
  assert.match(block, /e\.key === 'Enter'[\s\S]{0,120}exitCellSelectionMode\(\)/);
  const enter = block.indexOf("e.key === 'Enter'");
  const fallThrough = block.indexOf('그 외 키 → 셀 선택 모드 종료');
  assert.ok(enter >= 0 && fallThrough > enter, 'Enter 는 문단 나누기로 떨어지지 않는다');
  assert.match(src, /e\.ctrlKey && e\.altKey[\s\S]{0,160}resizeCurrentCellByKeyboard\.call/);
});

test('표 뒤집기·자동 채우기 명령과 메뉴', () => {
  const table = readFileSync(new URL('../src/command/commands/table.ts', import.meta.url), 'utf8');
  assert.match(table, /id: 'table:flip'[\s\S]{0,400}showTableFlipDialog/);
  assert.match(table, /id: 'table:auto-fill'[\s\S]{0,400}autoFillSelectedCellBlock\(\)/);
  const html = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
  assert.match(html, /data-cmd="table:flip"/);
  assert.match(html, /data-cmd="table:auto-fill"/);
});
