import { detectPlatformKind, type PlatformKind } from '../engine/navigation-keymap.ts';

/** 키보드 단축키 정의 */
export interface ShortcutDef {
  /** 키 문자 (소문자). 예: 'z', 'b', '=', '-' */
  key: string;
  /** 물리 키 코드. IME 입력 중 key가 Process일 때 사용한다. 예: 'KeyJ' */
  code?: string;
  /** Ctrl (Windows) 또는 Meta (Mac) */
  ctrl?: boolean;
  /** 물리 Ctrl만 허용(Meta 비허용) — Windows/Linux Ctrl+Space 등 Meta와 분리해야 하는 단축키 */
  ctrlOnly?: boolean;
  shift?: boolean;
  alt?: boolean;
  /** 특정 플랫폼에서만 활성화해야 하는 단축키 */
  platform?: PlatformKind;
}

/** 기본 단축키 → 커맨드 ID 매핑 */
export const defaultShortcuts: [ShortcutDef, string][] = [
  // 편집
  [{ key: 'z', code: 'KeyZ', ctrl: true }, 'edit:undo'],
  [{ key: 'z', code: 'KeyZ', ctrl: true, shift: true }, 'edit:redo'],
  [{ key: 'y', code: 'KeyY', ctrl: true }, 'edit:redo'],
  // 한글 IME에서는 e.key가 'ㅁ' 또는 조합 중 'Process'가 되므로 물리 KeyA로 보정한다.
  [{ key: 'a', code: 'KeyA', ctrl: true }, 'edit:select-all'],

  [{ key: 'e', code: 'KeyE', ctrl: true }, 'edit:delete'],
  [{ key: 'ㄷ', ctrl: true }, 'edit:delete'],
  // macOS Option+C가 문자 입력으로 해석되어도 물리 C 키를 한컴 호환 모양 복사로 처리한다.
  [{ key: 'c', code: 'KeyC', alt: true }, 'edit:format-copy'],
  [{ key: 'ㅊ', alt: true }, 'edit:format-copy'],

  // 파일
  [{ key: 'n', code: 'KeyN', alt: true }, 'file:new-doc'],
  [{ key: 'ㅜ', alt: true }, 'file:new-doc'],
  [{ key: 'o', code: 'KeyO', ctrl: true }, 'file:open'],
  [{ key: 'ㅐ', ctrl: true }, 'file:open'],
  // 놓치면 브라우저의 페이지 저장(HTML)이 열리므로 한글 IME('ㄴ'/Process)도 물리 KeyS로 잡는다.
  [{ key: 's', code: 'KeyS', ctrl: true }, 'file:save'],
  // [Task #833] Ctrl+Shift+S → 다른 이름으로 저장 (한글 IME 'ㄴ'/Process 도 함께).
  [{ key: 's', code: 'KeyS', ctrl: true, shift: true }, 'file:save-as'],
  [{ key: 'ㄴ', ctrl: true, shift: true }, 'file:save-as'],
  [{ key: 'p', code: 'KeyP', ctrl: true }, 'file:print'],

  // 서식
  [{ key: 'b', code: 'KeyB', ctrl: true }, 'format:bold'],
  [{ key: 'i', code: 'KeyI', ctrl: true }, 'format:italic'],
  [{ key: 'u', code: 'KeyU', ctrl: true }, 'format:underline'],
  // 한컴 2022 위 첨자(Alt+Shift+P) · 아래 첨자(Alt+Shift+S)
  [{ key: 'p', code: 'KeyP', alt: true, shift: true }, 'format:superscript'],
  [{ key: 'ㅔ', alt: true, shift: true }, 'format:superscript'],
  [{ key: 's', code: 'KeyS', alt: true, shift: true }, 'format:subscript'],
  [{ key: 'ㄴ', alt: true, shift: true }, 'format:subscript'],
  // 한컴 2022 문단 번호 토글(Ctrl+Shift+Insert)
  [{ key: 'insert', code: 'Insert', ctrl: true, shift: true }, 'format:toggle-numbering'],
  // 두벌식 L 키는 'ㅣ'(종전 'ㄹ' 오타 수정), macOS Option+L('¬')·IME Process 보정 포함.
  [{ key: 'l', code: 'KeyL', alt: true }, 'format:char-shape'],
  [{ key: 'ㅣ', alt: true }, 'format:char-shape'],
  [{ key: 't', code: 'KeyT', alt: true }, 'format:para-shape'],
  [{ key: 'ㅅ', alt: true }, 'format:para-shape'],
  // [#3682] 개체 속성 — 커맨드(shortcutLabel 'P')는 정의돼 있었으나 단축키 매핑이
  // 없어 어떤 경로로도 실행되지 않았다(차트/그림/도형 공통). 개체 선택 상태에서만
  // canExecute 가 참이므로 본문 타이핑의 'p' 와 충돌하지 않는다.
  [{ key: 'p', code: 'KeyP' }, 'format:object-properties'],
  [{ key: 'ㅔ', code: 'KeyP' }, 'format:object-properties'],

  // 서식 – 스타일
  [{ key: 'f6' }, 'format:style-dialog'],

  // 쪽
  [{ key: 'f7' }, 'file:page-setup'],

  // 줌
  [{ key: '=', ctrl: true }, 'view:zoom-in'],
  [{ key: '+', ctrl: true }, 'view:zoom-in'],
  [{ key: '+', ctrl: true, shift: true }, 'view:zoom-in'],
  [{ key: '-', ctrl: true }, 'view:zoom-out'],
  [{ key: '0', ctrl: true }, 'view:zoom-100'],

  // 도구 상자 (한글 2024 호환)
  [{ key: 'f1', ctrl: true }, 'view:toolbox-basic'],

  // 검색
  [{ key: 'f', code: 'KeyF', ctrl: true }, 'edit:find'],
  [{ key: 'f2', code: 'F2', ctrl: true }, 'edit:find-replace'],
  [{ key: 'l', code: 'KeyL', ctrl: true }, 'edit:find-again'],
  [{ key: 'v', code: 'KeyV', alt: true, shift: true }, 'edit:compare-documents'],
  [{ key: 'h', code: 'KeyH', ctrl: true, shift: true }, 'edit:document-history'],
  // macOS 영문 입력에서 Option+G의 key는 ©가 되지만 물리 키는 KeyG로 유지된다.
  [{ key: 'g', code: 'KeyG', alt: true }, 'edit:goto'],
  [{ key: 'ㅎ', alt: true }, 'edit:goto'],

  // 입력
  // 한컴 2022 표준 문자표(Ctrl+F10)와 기존 별칭(Alt+F10, GNOME 창 최대화 회피 등)을 함께 지원한다.
  [{ key: 'f10', code: 'F10', ctrl: true }, 'insert:symbols'],
  [{ key: 'f10', code: 'F10', alt: true }, 'insert:symbols'],
  // 한컴 2022 · 한컴독스 웹 고정폭 빈칸(반띄움)
  // - Windows/Linux 브라우저: Alt+Space는 OS 창 시스템 메뉴(WM_SYSCOMMAND)가 가로채므로
  //   한컴독스/웹한글 공식 웹 단축키인 Ctrl+Space(ctrlOnly, platform: 'other')를 기본 지원한다.
  //   (macOS Cmd+Space Spotlight · Ctrl+Space 입력소스 전환 및 비-Mac Meta+Space와 충돌 방지)
  // - macOS(Option+Space, e.key='\u00A0'·code='Space')·PWA·크로스플랫폼 보조: Alt+Space / Alt+Shift+Space.
  [{ key: ' ', code: 'Space', ctrlOnly: true, platform: 'other' }, 'insert:fixed-width-space'],
  [{ key: ' ', code: 'Space', alt: true }, 'insert:fixed-width-space'],
  [{ key: ' ', code: 'Space', alt: true, shift: true }, 'insert:fixed-width-space'],
  // 한컴 호환 묶음 빈칸(Ctrl+Alt+Space) 및 OS 비충돌 보조(Ctrl/Cmd+Shift+Space).
  [{ key: ' ', code: 'Space', ctrl: true, alt: true }, 'insert:non-breaking-space'],
  [{ key: ' ', code: 'Space', ctrl: true, shift: true }, 'insert:non-breaking-space'],

  // 쪽
  [{ key: 'enter', ctrl: true }, 'page:break'],
  [{ key: 'enter', ctrl: true, shift: true }, 'page:column-break'],
  [{ key: 'enter', ctrl: true, alt: true }, 'page:col-settings'],

  // 줄간격
  [{ key: 'a', code: 'KeyA', alt: true, shift: true }, 'format:line-spacing-decrease'],
  [{ key: 'ㅁ', alt: true, shift: true }, 'format:line-spacing-decrease'],
  [{ key: 'z', code: 'KeyZ', alt: true, shift: true }, 'format:line-spacing-increase'],
  [{ key: 'ㅋ', alt: true, shift: true }, 'format:line-spacing-increase'],

  // 글꼴 크기
  [{ key: 'e', code: 'KeyE', alt: true, shift: true }, 'format:font-size-increase'],
  [{ key: 'ㄷ', alt: true, shift: true }, 'format:font-size-increase'],
  [{ key: 'r', code: 'KeyR', alt: true, shift: true }, 'format:font-size-decrease'],
  [{ key: 'ㄱ', alt: true, shift: true }, 'format:font-size-decrease'],
  // 글꼴 크기 — Ctrl+]/[ (한컴 호환, 브라우저 충돌 없음)
  [{ key: ']', ctrl: true }, 'format:font-size-increase'],
  [{ key: '[', ctrl: true }, 'format:font-size-decrease'],

  // 장평/자간 (한컴 호환)
  [{ key: 'j', code: 'KeyJ', alt: true, shift: true }, 'format:char-ratio-decrease'],
  [{ key: 'ㅓ', alt: true, shift: true }, 'format:char-ratio-decrease'],
  [{ key: 'k', code: 'KeyK', alt: true, shift: true }, 'format:char-ratio-increase'],
  [{ key: 'ㅏ', alt: true, shift: true }, 'format:char-ratio-increase'],
  [{ key: 'n', code: 'KeyN', alt: true, shift: true }, 'format:char-spacing-decrease'],
  [{ key: 'ㅜ', alt: true, shift: true }, 'format:char-spacing-decrease'],
  [{ key: 'w', code: 'KeyW', alt: true, shift: true }, 'format:char-spacing-increase'],
  [{ key: 'ㅈ', alt: true, shift: true }, 'format:char-spacing-increase'],

  // 문단 정렬
  // Ctrl+Shift+L: 왼쪽 정렬 (브라우저 주소창 포커스이나 편집 영역에서 양보)
  [{ key: 'l', code: 'KeyL', ctrl: true, shift: true }, 'format:align-left'],
  // Ctrl+Shift+M: 양쪽 정렬 (브라우저 충돌 없음)
  [{ key: 'm', code: 'KeyM', ctrl: true, shift: true }, 'format:align-justify'],
  // Ctrl+Shift+R: 브라우저 강제새로고침 충돌 → Alt+Shift+H로 재매핑 (Alt+Shift+R은 글꼴크기축소)
  // Ctrl+Shift+C: 브라우저 요소검사 충돌 → Alt+Shift+C로 재매핑
  // Ctrl+Shift+T: 브라우저 탭복원 충돌 → Alt+Shift+T로 재매핑
  [{ key: 'h', code: 'KeyH', alt: true, shift: true }, 'format:align-right'],   // 오른쪽 정렬 (재매핑, H=rigHt)
  [{ key: 'ㅗ', alt: true, shift: true }, 'format:align-right'],
  [{ key: 'c', code: 'KeyC', alt: true, shift: true }, 'format:align-center'],  // 가운데 정렬 (재매핑)
  [{ key: 'ㅊ', alt: true, shift: true }, 'format:align-center'],
  [{ key: 'd', code: 'KeyD', alt: true, shift: true }, 'format:align-distribute'], // 배분 정렬 (재매핑)
  [{ key: 'ㅇ', alt: true, shift: true }, 'format:align-distribute'],

  // 표
  [{ key: 'enter', alt: true }, 'table:insert-row-col'],
  [{ key: 'delete', alt: true }, 'table:delete-row-col'],
  [{ key: 'a', code: 'KeyA', ctrl: true, shift: true }, 'table:block-avg'],
  [{ key: 'p', code: 'KeyP', ctrl: true, shift: true }, 'table:block-product'],
];

/**
 * KeyboardEvent에 매칭되는 단축키가 있으면 커맨드 ID를 반환한다.
 * 없으면 null.
 *
 * 1단계: `e.key` 정확 일치를 먼저 찾는다(QWERTZ/Dvorak/Colemak 등 비-QWERTY 배열에서
 *        물리 `e.code`가 다른 문자의 단축키를 가로채지 않도록 보호).
 * 2단계: `e.key`가 ASCII 영문자가 아닐 때(한글 IME `Process`/자모, macOS Option 특수문자 등)만
 *        물리 `e.code` 폴백을 적용한다.
 */
export function matchShortcut(
  e: KeyboardEvent,
  shortcuts: [ShortcutDef, string][],
  platform: PlatformKind = detectPlatformKind(),
): string | null {
  const ctrlOrMeta = e.ctrlKey || e.metaKey;
  const eventKey = e.key.toLowerCase();
  const eventCode = (e.code ?? '').toLowerCase();

  for (const [def, cmdId] of shortcuts) {
    if (def.platform && def.platform !== platform) continue;
    if (def.ctrlOnly) {
      if (!e.ctrlKey || e.metaKey) continue;
    } else {
      if (def.ctrl && !ctrlOrMeta) continue;
      if (!def.ctrl && ctrlOrMeta) continue;
    }
    if ((def.shift ?? false) !== e.shiftKey) continue;
    if ((def.alt ?? false) !== e.altKey) continue;
    if (eventKey === def.key) return cmdId;
  }

  if (eventCode && !/^[a-z]$/.test(eventKey)) {
    for (const [def, cmdId] of shortcuts) {
      if (def.platform && def.platform !== platform) continue;
      if (def.ctrlOnly) {
        if (!e.ctrlKey || e.metaKey) continue;
      } else {
        if (def.ctrl && !ctrlOrMeta) continue;
        if (!def.ctrl && ctrlOrMeta) continue;
      }
      if ((def.shift ?? false) !== e.shiftKey) continue;
      if ((def.alt ?? false) !== e.altKey) continue;
      if (def.code && eventCode === def.code.toLowerCase()) return cmdId;
    }
  }
  return null;
}
