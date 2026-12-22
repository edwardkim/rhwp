import test from 'node:test';
import assert from 'node:assert/strict';

import { defaultShortcuts, matchShortcut } from '../src/command/shortcut-map.ts';

function key(input: Partial<KeyboardEvent>): KeyboardEvent {
  return {
    key: input.key ?? '',
    code: input.code ?? '',
    shiftKey: input.shiftKey ?? false,
    ctrlKey: input.ctrlKey ?? false,
    metaKey: input.metaKey ?? false,
    altKey: input.altKey ?? false,
  } as KeyboardEvent;
}

function command(input: Partial<KeyboardEvent>, platform: 'mac' | 'other' = 'other'): string | null {
  return matchShortcut(key(input), defaultShortcuts, platform);
}

test('한컴 호환 장평 단축키를 영문 키로 매핑한다', () => {
  assert.equal(command({ key: 'j', code: 'KeyJ', altKey: true, shiftKey: true }), 'format:char-ratio-decrease');
  assert.equal(command({ key: 'k', code: 'KeyK', altKey: true, shiftKey: true }), 'format:char-ratio-increase');
});

test('한컴 호환 자간 단축키를 영문 키로 매핑한다', () => {
  assert.equal(command({ key: 'n', code: 'KeyN', altKey: true, shiftKey: true }), 'format:char-spacing-decrease');
  assert.equal(command({ key: 'w', code: 'KeyW', altKey: true, shiftKey: true }), 'format:char-spacing-increase');
});

test('한글 입력 모드 장평/자간 단축키를 매핑한다', () => {
  assert.equal(command({ key: 'ㅓ', altKey: true, shiftKey: true }), 'format:char-ratio-decrease');
  assert.equal(command({ key: 'ㅏ', altKey: true, shiftKey: true }), 'format:char-ratio-increase');
  assert.equal(command({ key: 'ㅜ', altKey: true, shiftKey: true }), 'format:char-spacing-decrease');
  assert.equal(command({ key: 'ㅈ', altKey: true, shiftKey: true }), 'format:char-spacing-increase');
});

test('IME pending 상태처럼 key가 Process여도 code로 장평/자간 단축키를 판별한다', () => {
  assert.equal(command({ key: 'Process', code: 'KeyJ', altKey: true, shiftKey: true }), 'format:char-ratio-decrease');
  assert.equal(command({ key: 'Process', code: 'KeyK', altKey: true, shiftKey: true }), 'format:char-ratio-increase');
  assert.equal(command({ key: 'Process', code: 'KeyN', altKey: true, shiftKey: true }), 'format:char-spacing-decrease');
  assert.equal(command({ key: 'Process', code: 'KeyW', altKey: true, shiftKey: true }), 'format:char-spacing-increase');
});

test('한글 IME의 Ctrl+A를 물리 KeyA로 모두 선택에 매핑한다', () => {
  assert.equal(command({ key: 'ㅁ', code: 'KeyA', ctrlKey: true }), 'edit:select-all');
  assert.equal(command({ key: 'Process', code: 'KeyA', ctrlKey: true }), 'edit:select-all');
  assert.equal(command({ key: 'ㅂ', code: 'KeyQ', ctrlKey: true }), null);
});

test('한글 IME의 Ctrl+S를 물리 KeyS로 저장에 매핑한다', () => {
  assert.equal(command({ key: 's', code: 'KeyS', ctrlKey: true }), 'file:save');
  assert.equal(command({ key: 'ㄴ', code: 'KeyS', ctrlKey: true }), 'file:save');
  assert.equal(command({ key: 'Process', code: 'KeyS', ctrlKey: true }), 'file:save');
});

test('한글 IME의 Ctrl+Shift+S를 물리 KeyS로 다른 이름으로 저장에 매핑한다', () => {
  assert.equal(
    command({ key: 'Process', code: 'KeyS', ctrlKey: true, shiftKey: true }),
    'file:save-as',
  );
});

test('완전히 같은 단축키 슬롯은 서로 다른 커맨드에 중복 배정하지 않는다', () => {
  const owners = new Map<string, Set<string>>();
  for (const [def, commandId] of defaultShortcuts) {
    const signature = JSON.stringify({
      key: def.key,
      ctrl: def.ctrl ?? false,
      shift: def.shift ?? false,
      alt: def.alt ?? false,
      platform: def.platform ?? 'all',
    });
    const commands = owners.get(signature) ?? new Set<string>();
    commands.add(commandId);
    owners.set(signature, commands);
  }

  const conflicts = [...owners.entries()]
    .filter(([, commands]) => commands.size > 1)
    .map(([signature, commands]) => ({ signature, commands: [...commands].sort() }));
  assert.deepEqual(conflicts, []);
});

test('macOS 영문 입력 Option+G의 © 문자 값도 물리 KeyG로 찾아가기를 실행한다', () => {
  assert.equal(command({ key: 'g', code: 'KeyG', altKey: true }, 'mac'), 'edit:goto');
  assert.equal(command({ key: '©', code: 'KeyG', altKey: true }, 'mac'), 'edit:goto');
  assert.equal(command({ key: 'ㅎ', code: 'KeyG', altKey: true }, 'mac'), 'edit:goto');
  assert.equal(command({ key: '©', code: 'KeyH', altKey: true }, 'mac'), null);
});

test('표 줄/칸 추가·지우기 단축키는 대화상자 명령으로 매핑한다', () => {
  assert.equal(command({ key: 'Enter', altKey: true }, 'mac'), 'table:insert-row-col');
  assert.equal(command({ key: 'enter', altKey: true }, 'mac'), 'table:insert-row-col');
  assert.equal(command({ key: 'Enter', altKey: true }, 'other'), 'table:insert-row-col');
  assert.equal(command({ key: 'enter', altKey: true }, 'other'), 'table:insert-row-col');
  assert.equal(command({ key: 'Insert', altKey: true }, 'mac'), null);
  assert.equal(command({ key: 'Help', altKey: true }, 'mac'), null);
  assert.equal(command({ key: 'Insert', altKey: true }, 'other'), null);
  assert.equal(command({ key: 'insert', altKey: true }, 'other'), null);
  assert.equal(command({ key: 'Help', altKey: true }, 'other'), null);
  assert.equal(command({ key: 'Process', code: 'Insert', altKey: true }, 'other'), null);
  assert.equal(command({ key: 'Process', code: 'Help', altKey: true }, 'other'), null);
  assert.equal(command({ key: 'Delete', altKey: true }), 'table:delete-row-col');
  assert.equal(command({ key: 'delete', altKey: true }), 'table:delete-row-col');
});

test('확대·축소는 노트북에서도 가능한 Ctrl/Command +/-로 통일한다', () => {
  assert.equal(command({ key: '+', ctrlKey: true }), 'view:zoom-in');
  assert.equal(command({ key: '+', ctrlKey: true, shiftKey: true }), 'view:zoom-in');
  assert.equal(command({ key: '=', ctrlKey: true }), 'view:zoom-in');
  assert.equal(command({ key: '-', ctrlKey: true }), 'view:zoom-out');
  assert.equal(command({ key: '+', metaKey: true }, 'mac'), 'view:zoom-in');
  assert.equal(command({ key: '+', metaKey: true, shiftKey: true }, 'mac'), 'view:zoom-in');
  assert.equal(command({ key: '-', metaKey: true }, 'mac'), 'view:zoom-out');
  assert.equal(command({ key: '+', code: 'NumpadAdd', shiftKey: true }), null);
  assert.equal(command({ key: '-', code: 'NumpadSubtract', shiftKey: true }), null);
});

test('Command+Z는 macOS에서도 되돌리기로 매핑한다', () => {
  assert.equal(command({ key: 'z', code: 'KeyZ', metaKey: true }, 'mac'), 'edit:undo');
});

test('기본 도구 상자 접기/펴기는 한컴 호환 Ctrl/Command+F1로 매핑한다', () => {
  assert.equal(command({ key: 'F1', ctrlKey: true }), 'view:toolbox-basic');
  assert.equal(command({ key: 'f1', metaKey: true }, 'mac'), 'view:toolbox-basic');
  assert.equal(command({ key: 'F1' }), null);
});

test('한컴 호환 고정폭 빈칸(반띄움) 단축키를 Windows/Linux Ctrl+Space 및 Alt+Space / Alt+Shift+Space로 매핑한다', () => {
  // Windows/Linux 브라우저: 한컴독스/웹한글 공식 Ctrl+Space(Alt+Space OS 창 메뉴 충돌 회피).
  assert.equal(command({ key: ' ', code: 'Space', ctrlKey: true }, 'other'), 'insert:fixed-width-space');
  assert.equal(command({ key: 'Process', code: 'Space', ctrlKey: true }, 'other'), 'insert:fixed-width-space');
  // 비-Mac Meta+Space(Win+Space)나 Ctrl+Meta+Space는 가로채지 않는다.
  assert.equal(command({ key: ' ', code: 'Space', metaKey: true }, 'other'), null);
  assert.equal(command({ key: ' ', code: 'Space', ctrlKey: true, metaKey: true }, 'other'), null);
  // macOS에서는 Cmd+Space(Spotlight) / Ctrl+Space(입력소스 전환)를 가로채지 않는다.
  assert.equal(command({ key: ' ', code: 'Space', metaKey: true }, 'mac'), null);
  assert.equal(command({ key: ' ', code: 'Space', ctrlKey: true }, 'mac'), null);
  assert.equal(command({ key: ' ', code: 'Space', altKey: true }), 'insert:fixed-width-space');
  // macOS Option+Space는 e.key='\u00a0'를 내지만 물리 Space로 고정폭 빈칸에 매핑한다.
  assert.equal(command({ key: '\u00a0', code: 'Space', altKey: true }, 'mac'), 'insert:fixed-width-space');
  // 한글 IME 조합 중 key='Process'여도 물리 Space로 판별한다.
  assert.equal(command({ key: 'Process', code: 'Space', altKey: true }), 'insert:fixed-width-space');
  // 크로스플랫폼 보조 단축키.
  assert.equal(command({ key: ' ', code: 'Space', altKey: true, shiftKey: true }), 'insert:fixed-width-space');
  assert.equal(command({ key: '\u00a0', code: 'Space', altKey: true, shiftKey: true }, 'mac'), 'insert:fixed-width-space');
  // 일반 스페이스바 / Shift+Space는 가로채지 않는다.
  assert.equal(command({ key: ' ', code: 'Space' }), null);
  assert.equal(command({ key: ' ', code: 'Space', shiftKey: true }), null);
});

test('한컴 호환 묶음 빈칸 단축키를 Ctrl+Alt+Space / Ctrl+Shift+Space로 매핑한다', () => {
  assert.equal(command({ key: ' ', code: 'Space', ctrlKey: true, altKey: true }), 'insert:non-breaking-space');
  assert.equal(command({ key: 'Process', code: 'Space', ctrlKey: true, altKey: true }), 'insert:non-breaking-space');
  assert.equal(command({ key: ' ', code: 'Space', ctrlKey: true, shiftKey: true }), 'insert:non-breaking-space');
  assert.equal(command({ key: ' ', code: 'Space', metaKey: true, shiftKey: true }, 'mac'), 'insert:non-breaking-space');
});

test('Alt+L 두벌식 오타를 수정해 ㅣ/KeyL만 글자 모양으로 매핑하고 ㄹ(F키)은 오발동하지 않는다', () => {
  assert.equal(command({ key: 'l', code: 'KeyL', altKey: true }), 'format:char-shape');
  assert.equal(command({ key: 'ㅣ', altKey: true }), 'format:char-shape');
  assert.equal(command({ key: '¬', code: 'KeyL', altKey: true }, 'mac'), 'format:char-shape');
  assert.equal(command({ key: 'Process', code: 'KeyL', altKey: true }), 'format:char-shape');
  assert.equal(command({ key: 'ㄹ', code: 'KeyF', altKey: true }), null);
});

test('한컴 2022 위·아래 첨자(Alt+Shift+P/S), 문자표(Ctrl+F10/Alt+F10), 문단 번호(Ctrl+Shift+Insert)를 매핑한다', () => {
  assert.equal(command({ key: 'p', code: 'KeyP', altKey: true, shiftKey: true }), 'format:superscript');
  assert.equal(command({ key: 'ㅔ', altKey: true, shiftKey: true }), 'format:superscript');
  assert.equal(command({ key: 'Process', code: 'KeyP', altKey: true, shiftKey: true }), 'format:superscript');
  assert.equal(command({ key: 's', code: 'KeyS', altKey: true, shiftKey: true }), 'format:subscript');
  assert.equal(command({ key: 'ㄴ', altKey: true, shiftKey: true }), 'format:subscript');
  assert.equal(command({ key: 'Process', code: 'KeyS', altKey: true, shiftKey: true }), 'format:subscript');
  assert.equal(command({ key: 'F10', code: 'F10', ctrlKey: true }), 'insert:symbols');
  assert.equal(command({ key: 'F10', code: 'F10', altKey: true }), 'insert:symbols');
  assert.equal(command({ key: 'Insert', code: 'Insert', ctrlKey: true, shiftKey: true }), 'format:toggle-numbering');
});

test('비-QWERTY(QWERTZ/Dvorak/Colemak) 배열에서 e.key가 e.code보다 우선하고 미매핑 ASCII 문자가 다른 단축키를 오발동하지 않는다', () => {
  // QWERTZ: Ctrl+Y (key='y', code='KeyZ') → Redo (Undo 아님)
  assert.equal(command({ key: 'y', code: 'KeyZ', ctrlKey: true }), 'edit:redo');
  // Dvorak: Ctrl+F (key='f', code='KeyY') → Find, Ctrl+L (key='l', code='KeyP') → Find Again
  assert.equal(command({ key: 'f', code: 'KeyY', ctrlKey: true }), 'edit:find');
  assert.equal(command({ key: 'l', code: 'KeyP', ctrlKey: true }), 'edit:find-again');
  // Dvorak 미매핑 Ctrl+J (key='j', code='KeyC') → null (다른 커맨드로 폴백 금지)
  assert.equal(command({ key: 'j', code: 'KeyC', ctrlKey: true }), null);
  // Colemak: Ctrl+U (key='u', code='KeyI') → Underline (Italic 아님)
  assert.equal(command({ key: 'u', code: 'KeyI', ctrlKey: true }), 'format:underline');
});
