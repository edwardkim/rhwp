export interface CellBlockCtrlShiftSContext {
  inCellSelectionMode: boolean;
  blockSumEnabled: boolean;
  saveAsEnabled: boolean;
}

export type ContextualShortcutResolution =
  | { kind: 'dispatch'; commandId: 'table:block-sum' | 'file:save-as' }
  | { kind: 'consume' }
  | null;

export type CellBlockLetterCommandId =
  | 'table:cell-split'
  | 'table:cell-merge'
  | 'table:cell-height-equal'
  | 'table:cell-width-equal'
  | 'table:border-each'
  | 'table:border-one'
  | 'table:cell-props'
  | 'table:flip'
  | 'table:auto-fill';

export type CellBlockLetterShortcutResolution =
  | { kind: 'dispatch'; commandId: CellBlockLetterCommandId }
  | null;

/**
 * F5 셀 블록에서 수정자 없는 물리 키 → 셀 명령 (한/글 공식 단축키 표).
 * S 셀 나누기, M 셀 합치기, H 줄 높이를 같게, W 칸 너비를 같게,
 * L/C 각 셀마다 테두리/배경, B/F 하나의 셀처럼 테두리/배경, P 표/셀 속성,
 * T 표 뒤집기, A 표 자동 채우기.
 */
const CELL_BLOCK_LETTER_COMMANDS: Record<string, CellBlockLetterCommandId> = {
  s: 'table:cell-split',
  m: 'table:cell-merge',
  h: 'table:cell-height-equal',
  w: 'table:cell-width-equal',
  l: 'table:border-each',
  c: 'table:border-each',
  b: 'table:border-one',
  f: 'table:border-one',
  p: 'table:cell-props',
  t: 'table:flip',
  a: 'table:auto-fill',
};

/** 두벌식 자판에서 위 물리 키가 내는 자모. */
const CELL_BLOCK_LETTER_JAMO: Record<string, string> = {
  ㄴ: 's', ㅡ: 'm', ㅗ: 'h', ㅈ: 'w', ㅣ: 'l', ㅊ: 'c', ㅠ: 'b', ㄹ: 'f', ㅔ: 'p', ㅅ: 't', ㅁ: 'a',
};

type CellBlockLetterImeGuardState = 'idle' | 'armed' | 'composition';
type CellBlockLetterImeFollowupEvent = 'compositionstart' | 'input' | 'compositionend';

/**
 * 한글 IME의 물리 S/M keydown은 preventDefault 뒤에도 composition/input을 이어서 낼 수 있다.
 * 셀 명령으로 소비한 IME keydown만 arm하고, 그 한 조합 스트림을 문서 입력 경로에서 격리한다.
 */
export class CellBlockLetterImeGuard {
  private state: CellBlockLetterImeGuardState = 'idle';
  private ghostText = '';

  arm(
    event: Pick<KeyboardEvent, 'key' | 'isComposing' | 'keyCode'>,
  ): boolean {
    // 한글 호환 자모(ㄱ~ㅣ) 한 글자 — 셀 블록 글자와 Ctrl+N,? 같은 코드 단축키 두 번째 키 모두.
    const imeOwned = /^[ㄱ-ㆎ]$/.test(event.key)
      || event.key === 'Process'
      || event.isComposing
      || event.keyCode === 229;
    this.state = imeOwned ? 'armed' : 'idle';
    this.ghostText = '';
    return imeOwned;
  }

  consume(eventType: CellBlockLetterImeFollowupEvent, text = ''): boolean {
    if (this.state === 'idle') {
      if (eventType === 'input' && this.ghostText && text === this.ghostText) {
        this.ghostText = '';
        return true;
      }
      if (eventType === 'input') this.ghostText = '';
      return false;
    }

    if (this.state === 'armed') {
      this.state = eventType === 'compositionstart' ? 'composition' : 'idle';
      if (eventType === 'compositionend' && text) this.ghostText = text;
      return true;
    }

    if (text) this.ghostText = text;
    if (eventType === 'compositionend') this.state = 'idle';
    return true;
  }

  reset(): void {
    this.state = 'idle';
    this.ghostText = '';
  }
}

/**
 * Ctrl/Cmd+Shift+S는 일반 문맥에서는 다른 이름으로 저장이지만, F5 셀 블록에서는
 * 한컴 호환 블록 합계다. embed처럼 Save As 소유권이 없는 프로파일에서는 후순위
 * 표 명령으로 우회하지 않고 브라우저 기본 동작만 막는다.
 */
export function resolveCellBlockCtrlShiftS(
  event: Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey'>,
  context: CellBlockCtrlShiftSContext,
): ContextualShortcutResolution {
  const ctrlOrMeta = event.ctrlKey || event.metaKey;
  const isS = event.key.toLowerCase() === 's'
    || event.key === 'ㄴ'
    || event.code.toLowerCase() === 'keys';

  if (!ctrlOrMeta || !event.shiftKey || event.altKey || !isS) return null;
  if (!context.inCellSelectionMode) return null;
  if (!context.saveAsEnabled) return { kind: 'consume' };
  if (context.blockSumEnabled) {
    return { kind: 'dispatch', commandId: 'table:block-sum' };
  }
  return { kind: 'dispatch', commandId: 'file:save-as' };
}

/**
 * F5 셀 블록의 수정자 없는 물리 S/M을 입력 언어와 무관하게 셀 명령으로 해석한다.
 * Shift는 대문자 S/M 입력에 쓰일 수 있어 허용하고, Ctrl/Meta/Alt가 있으면 다른 단축키
 * 소유권을 침범하지 않는다. `Process`는 code가 실제 물리 키를 알려줄 때만 처리한다.
 */
export function resolveCellBlockLetterShortcut(
  event: Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'altKey'>,
  context: { inCellSelectionMode: boolean },
): CellBlockLetterShortcutResolution {
  if (!context.inCellSelectionMode || event.ctrlKey || event.metaKey || event.altKey) return null;

  const key = event.key.toLowerCase();
  const code = event.code.toLowerCase();
  const letter = CELL_BLOCK_LETTER_COMMANDS[key] ? key
    : CELL_BLOCK_LETTER_JAMO[event.key]
      ?? (/^key[a-z]$/.test(code) && CELL_BLOCK_LETTER_COMMANDS[code.slice(3)] ? code.slice(3) : null);
  if (!letter) return null;
  return { kind: 'dispatch', commandId: CELL_BLOCK_LETTER_COMMANDS[letter] };
}
