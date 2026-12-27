import { scalarLength, scalarToUtf16 } from '../core/page-text.ts';

/** 캐럿이 있는 문단(또는 선택이 걸친 문단들)의 글과 선택. 위치는 `text`의 스칼라 단위다. */
export interface EditTextContext {
  text: string;
  anchor: number;
  focus: number;
}

/** 이보다 긴 글은 캐럿 둘레만 둔다. 화면 읽기 프로그램의 글자·단어·줄 읽기에는 충분하다. */
export const EDIT_TEXT_MIRROR_LIMIT = 4096;

type InputElement = Pick<HTMLTextAreaElement,
  'value' | 'selectionStart' | 'selectionEnd' | 'selectionDirection' | 'setSelectionRange'>;

/** 선택이 창보다 길면 움직이는 쪽인 `focus` 둘레를 남긴다. */
function clip(text: string, start: number, end: number, focus: number): [string, number, number] {
  if (text.length <= EDIT_TEXT_MIRROR_LIMIT) return [text, start, end];
  let from = Math.max(0, Math.min(focus - EDIT_TEXT_MIRROR_LIMIT / 2, text.length - EDIT_TEXT_MIRROR_LIMIT));
  let to = Math.min(text.length, from + EDIT_TEXT_MIRROR_LIMIT);
  const splitsPair = (at: number) => at > 0 && at < text.length
    && /[\uDC00-\uDFFF]/.test(text[at]) && /[\uD800-\uDBFF]/.test(text[at - 1]);
  if (splitsPair(from)) from++;
  if (splitsPair(to)) to--;
  const clamp = (at: number) => Math.max(0, Math.min(at, to) - from);
  return [text.slice(from, to), clamp(start), clamp(end)];
}

/**
 * 숨은 입력 요소에 현재 문단과 선택을 비춰 화면 읽기 프로그램이 캐럿을 따라가게 한다.
 *
 * 이 요소는 IME와 글자 입력도 받는다. 입력이 시작되면 브라우저는 비춘 글의 선택 자리에 새
 * 글자를 넣으므로, 입력 처리기는 `value` 대신 `typedText()`로 새로 들어온 글만 읽는다.
 * 조합 중에는 요소를 건드리지 않는다. 값이나 선택을 바꾸면 IME 조합이 끊긴다.
 */
export class EditTextMirror {
  private before = '';
  private after = '';
  private mirrored: string | null = null;

  private readonly input: InputElement;

  constructor(input: InputElement) {
    this.input = input;
  }

  /** 비춘 글을 뺀, 브라우저가 새로 넣은 글. 비춘 글의 일부를 지우거나 고친 입력은 빈 글로 본다. */
  typedText(): string {
    const { value } = this.input;
    if (this.mirrored === null) return value;
    const { before, after } = this;
    if (value === this.mirrored) {
      // 선택한 글과 같은 글자를 입력하면 값은 그대로고 선택만 접힌다.
      const replaced = value.slice(before.length, value.length - after.length);
      return this.input.selectionStart === this.input.selectionEnd ? replaced : '';
    }
    if (value.length < before.length + after.length
      || !value.startsWith(before) || !value.endsWith(after)) {
      // 비춘 글이 조금이라도 남았으면 브라우저가 지우거나 고친 것이고, 앞뒤 어디에도 남지
      // 않았으면 자동화 도구나 입력기가 값을 통째로 새 글로 바꾼 것이다.
      const kept = (before !== '' && value[0] === before[0])
        || (after !== '' && value.at(-1) === after.at(-1));
      return kept ? '' : value;
    }
    return value.slice(before.length, value.length - after.length);
  }

  /** 입력 처리기가 버퍼를 비우거나 조합 글자로 되돌린다. */
  setTypedText(value: string): void {
    this.mirrored = null;
    this.before = '';
    this.after = '';
    this.input.value = value;
  }

  /** 현재 문단과 선택을 비춘다. 이미 같으면 요소를 건드리지 않는다. */
  show(context: EditTextContext | null): void {
    if (!context) {
      if (this.mirrored !== null || this.input.value) this.setTypedText('');
      return;
    }
    const length = scalarLength(context.text);
    const anchor = scalarToUtf16(context.text, Math.min(context.anchor, length));
    const focus = scalarToUtf16(context.text, Math.min(context.focus, length));
    // 입력 요소의 값은 CR을 LF로 바꾼다. 길이가 같으므로 위치는 그대로다.
    const [text, start, end] = clip(context.text.replace(/\r/g, '\n'), Math.min(anchor, focus), Math.max(anchor, focus), focus);
    const direction = anchor === focus ? 'none' : anchor < focus ? 'forward' : 'backward';
    const { input } = this;
    if (input.value !== text) input.value = text;
    if (input.selectionStart !== start || input.selectionEnd !== end
      || (direction !== 'none' && input.selectionDirection !== direction)) {
      input.setSelectionRange(start, end, direction);
    }
    this.mirrored = text;
    this.before = text.slice(0, start);
    this.after = text.slice(end);
  }
}
