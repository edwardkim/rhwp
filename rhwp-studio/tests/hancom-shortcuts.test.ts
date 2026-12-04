import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { defaultShortcuts, matchShortcut } from '../src/command/shortcut-map.ts';
import { CellBlockLetterImeGuard } from '../src/command/contextual-shortcut.ts';

function key(input: Partial<KeyboardEvent>): KeyboardEvent {
  return {
    key: input.key ?? '',
    code: input.code ?? '',
    shiftKey: input.shiftKey ?? false,
    ctrlKey: input.ctrlKey ?? false,
    metaKey: input.metaKey ?? false,
    altKey: input.altKey ?? false,
    isComposing: input.isComposing ?? false,
    keyCode: input.keyCode ?? 0,
  } as KeyboardEvent;
}

function command(input: Partial<KeyboardEvent>): string | null {
  return matchShortcut(key(input), defaultShortcuts, 'other');
}

/** 데스크톱 앱(Tauri) 호스트인 것처럼 window.__TAURI_INTERNALS__ 를 둔 채 실행한다. */
function asDesktop<T>(fn: () => T): T {
  const g = globalThis as { window?: unknown };
  const saved = g.window;
  g.window = { __TAURI_INTERNALS__: {} };
  try {
    return fn();
  } finally {
    if (saved === undefined) delete g.window;
    else g.window = saved;
  }
}

test('한/글 파일 단축키 Alt+O/S/P 를 영문·한글 자판 모두 매핑한다', () => {
  assert.equal(command({ key: 'o', code: 'KeyO', altKey: true }), 'file:open');
  assert.equal(command({ key: 'ㅐ', altKey: true }), 'file:open');
  assert.equal(command({ key: 's', code: 'KeyS', altKey: true }), 'file:save');
  assert.equal(command({ key: 'ㄴ', altKey: true }), 'file:save');
  assert.equal(command({ key: 'p', code: 'KeyP', altKey: true }), 'file:print');
});

test('F2 찾기, Ctrl+F10 문자표', () => {
  assert.equal(command({ key: 'F2', code: 'F2' }), 'edit:find');
  assert.equal(command({ key: 'F10', code: 'F10', ctrlKey: true }), 'insert:symbols');
});

test('Alt+Shift 글자 모양 단축키', () => {
  assert.equal(command({ key: 'B', code: 'KeyB', altKey: true, shiftKey: true }), 'format:bold');
  assert.equal(command({ key: 'ㅠ', altKey: true, shiftKey: true }), 'format:bold');
  assert.equal(command({ key: 'I', code: 'KeyI', altKey: true, shiftKey: true }), 'format:italic');
  assert.equal(command({ key: 'U', code: 'KeyU', altKey: true, shiftKey: true }), 'format:underline');
  assert.equal(command({ key: 'P', code: 'KeyP', altKey: true, shiftKey: true }), 'format:superscript');
  assert.equal(command({ key: 'S', code: 'KeyS', altKey: true, shiftKey: true }), 'format:subscript');
});

test('브라우저 예약 키는 데스크톱 앱에서만 한/글 명령이 된다', () => {
  const reserved: Array<[Partial<KeyboardEvent>, string]> = [
    [{ key: 'h', code: 'KeyH', ctrlKey: true }, 'edit:find-replace'],
    [{ key: 'R', code: 'KeyR', ctrlKey: true, shiftKey: true }, 'format:align-right'],
    [{ key: 'C', code: 'KeyC', ctrlKey: true, shiftKey: true }, 'format:align-center'],
    [{ key: 'T', code: 'KeyT', ctrlKey: true, shiftKey: true }, 'format:align-distribute'],
    [{ key: 'W', code: 'KeyW', ctrlKey: true, shiftKey: true }, 'format:line-spacing-increase'],
    [{ key: 'Q', code: 'KeyQ', ctrlKey: true, shiftKey: true }, 'format:line-spacing-decrease'],
    [{ key: 'j', code: 'KeyJ', ctrlKey: true }, 'page:break'],
    [{ key: 'Insert', code: 'Insert', ctrlKey: true, shiftKey: true }, 'format:toggle-numbering'],
    [{ key: 'Delete', code: 'Delete', ctrlKey: true, shiftKey: true }, 'format:toggle-bullet'],
  ];
  for (const [input, id] of reserved) {
    assert.notEqual(command(input), id, `브라우저에서는 ${id} 가 아니어야 한다`);
    assert.equal(asDesktop(() => command(input)), id);
  }
});

test('Ctrl+N,? 두 번째 키가 한글 자모여도 IME 후속 조합을 걸러 낸다', () => {
  // Ctrl+N,T 의 T 는 두벌식에서 ㅅ — 셀 블록 글자 목록에 없는 자모도 arm 되어야 한다.
  const guard = new CellBlockLetterImeGuard();
  assert.equal(guard.arm(key({ key: 'ㅅ', code: 'KeyT' })), true);
  assert.equal(guard.consume('compositionstart'), true);
  assert.equal(guard.consume('compositionend', 'ㅅ'), true);
  assert.equal(guard.consume('input', 'ㅅ'), true);
  assert.equal(guard.consume('input', 'a'), false);
  // 영문 입력은 그대로 통과한다.
  assert.equal(guard.arm(key({ key: 't', code: 'KeyT' })), false);
});

test('Ctrl+N/Q 코드 단축키는 시간 제한과 IME guard 를 갖고 명령 전에 arm 한다', () => {
  const src = readFileSync(new URL('../src/engine/input-handler-keyboard.ts', import.meta.url), 'utf8');
  const start = src.indexOf('function dispatchHancomChord');
  const end = src.indexOf('function startHancomChord');
  const body = src.slice(start, end);
  assert.ok(start >= 0 && end > start);
  assert.match(body, /HANCOM_CHORD_TIMEOUT_MS/);
  const arm = body.indexOf('this._cellBlockLetterImeGuard?.arm(e)');
  const dispatch = body.indexOf('this.dispatcher.dispatch(cmdId');
  assert.ok(arm >= 0 && dispatch > arm, '명령 실행 전에 IME guard 를 arm 해야 한다');
  assert.match(src.slice(end), /this\._pendingChordAt = Date\.now\(\)/);
});

test('표 만들기 상세 대화상자는 취소 시 편집 포커스를 되돌린다', () => {
  const dialog = readFileSync(new URL('../src/ui/table-create-dialog.ts', import.meta.url), 'utf8');
  const table = readFileSync(new URL('../src/command/commands/table.ts', import.meta.url), 'utf8');
  assert.match(dialog, /function close\(\) \{ remove\(\); self\.onCancel\?\.\(\); \}/);
  assert.match(table, /dialog\.onCancel = \(\) => \{[^}]*textarea\?\.focus\(\)/);
});
