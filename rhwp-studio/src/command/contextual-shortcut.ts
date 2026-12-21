export interface CellBlockCtrlShiftSContext {
  inCellSelectionMode: boolean;
  blockSumEnabled: boolean;
  saveAsEnabled: boolean;
}

export type ContextualShortcutResolution =
  | { kind: 'dispatch'; commandId: 'table:block-sum' | 'file:save-as' }
  | { kind: 'consume' }
  | null;

export type CellBlockLetterShortcutResolution =
  | {
      kind: 'dispatch';
      commandId:
        | 'table:cell-split'
        | 'table:cell-merge'
        | 'table:cell-props'
        | 'table:cell-height-equal'
        | 'table:cell-width-equal';
    }
  | null;

type CellBlockLetterImeGuardState = 'idle' | 'armed' | 'composition';
type CellBlockLetterImeFollowupEvent = 'compositionstart' | 'input' | 'compositionend';

/**
 * 한글 IME의 물리 S/M/P/H/W keydown은 preventDefault 뒤에도 composition/input을 이어서 낼 수 있다.
 * 셀 명령으로 소비한 IME keydown만 arm하고, 그 한 조합 스트림을 문서 입력 경로에서 격리한다.
 */
export class CellBlockLetterImeGuard {
  private state: CellBlockLetterImeGuardState = 'idle';
  private ghostText = '';

  arm(
    event: Pick<KeyboardEvent, 'key' | 'isComposing' | 'keyCode'>,
  ): boolean {
    const imeOwned = event.key === 'ㄴ'
      || event.key === 'ㅡ'
      || event.key === 'ㅔ'
      || event.key === 'ㅗ'
      || event.key === 'ㅈ'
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
 * F5 셀 블록의 수정자 없는 물리 S/M/P/H/W를 입력 언어와 무관하게 셀 명령으로 해석한다.
 * Shift는 대문자 입력에 쓰일 수 있어 허용하고, Ctrl/Meta/Alt가 있으면 다른 단축키
 * 소유권을 침범하지 않는다. `Process`는 code가 실제 물리 키를 알려줄 때만 처리한다.
 */
export function resolveCellBlockLetterShortcut(
  event: Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'altKey'>,
  context: { inCellSelectionMode: boolean },
): CellBlockLetterShortcutResolution {
  if (!context.inCellSelectionMode || event.ctrlKey || event.metaKey || event.altKey) return null;

  const key = event.key.toLowerCase();
  // 1단계: 논리 영문자 및 두벌식 자모 우선 (비-QWERTY 배열에서 key='h'+code='KeyP' 등이
  // 물리 코드에 가려 #9767 높이/너비 균등화와 충돌하지 않도록 한다).
  if (key === 's' || event.key === 'ㄴ') {
    return { kind: 'dispatch', commandId: 'table:cell-split' };
  }
  if (key === 'm' || event.key === 'ㅡ') {
    return { kind: 'dispatch', commandId: 'table:cell-merge' };
  }
  if (key === 'p' || event.key === 'ㅔ') {
    return { kind: 'dispatch', commandId: 'table:cell-props' };
  }
  if (key === 'h' || event.key === 'ㅗ') {
    return { kind: 'dispatch', commandId: 'table:cell-height-equal' };
  }
  if (key === 'w' || event.key === 'ㅈ') {
    return { kind: 'dispatch', commandId: 'table:cell-width-equal' };
  }

  // 2단계: 비-ASCII 영문자(한글 IME 'Process' 등)일 때만 물리 e.code로 폴백한다.
  if (/^[a-z]$/.test(key)) return null;
  const code = event.code.toLowerCase();
  if (code === 'keys') {
    return { kind: 'dispatch', commandId: 'table:cell-split' };
  }
  if (code === 'keym') {
    return { kind: 'dispatch', commandId: 'table:cell-merge' };
  }
  if (code === 'keyp') {
    return { kind: 'dispatch', commandId: 'table:cell-props' };
  }
  if (code === 'keyh') {
    return { kind: 'dispatch', commandId: 'table:cell-height-equal' };
  }
  if (code === 'keyw') {
    return { kind: 'dispatch', commandId: 'table:cell-width-equal' };
  }
  return null;
}
