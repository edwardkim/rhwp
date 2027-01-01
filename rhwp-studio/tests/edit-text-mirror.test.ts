import test from 'node:test';
import assert from 'node:assert/strict';
import { EDIT_TEXT_MIRROR_LIMIT, EditTextMirror } from '../src/engine/edit-text-mirror.ts';
import { joinEditText } from '../src/engine/edit-text-context.ts';

class FakeInput {
  writes = 0;
  selectionStart = 0;
  selectionEnd = 0;
  selectionDirection: 'forward' | 'backward' | 'none' = 'none';
  private text = '';
  get value(): string { return this.text; }
  set value(value: string) {
    this.writes++;
    this.text = value;
    this.selectionStart = this.selectionEnd = value.length;
  }
  setSelectionRange(start: number, end: number, direction: 'forward' | 'backward' | 'none' = 'none'): void {
    [this.selectionStart, this.selectionEnd, this.selectionDirection] = [start, end, direction];
  }
  /** 브라우저가 선택 자리에 글을 넣는 동작. */
  type(text: string): void {
    this.text = this.text.slice(0, this.selectionStart) + text + this.text.slice(this.selectionEnd);
    this.selectionStart = this.selectionEnd = this.selectionStart + text.length;
  }
}

const setup = () => {
  const input = new FakeInput();
  return { input, mirror: new EditTextMirror(input as unknown as HTMLTextAreaElement) };
};

test('캐럿과 선택을 UTF-16 위치와 방향으로 비춘다', () => {
  const { input, mirror } = setup();
  mirror.show({ text: '가😀나다', anchor: 3, focus: 1 });
  assert.equal(input.value, '가😀나다');
  assert.deepEqual([input.selectionStart, input.selectionEnd, input.selectionDirection], [1, 4, 'backward']);
  mirror.show({ text: '가😀나다', anchor: 2, focus: 2 });
  assert.deepEqual([input.selectionStart, input.selectionEnd], [3, 3]);
  assert.equal(input.writes, 1, '같은 문단 안의 이동은 값을 다시 쓰지 않는다');
});

test('비춘 글 가운데에 넣은 글자만 새 입력으로 읽는다', () => {
  const { input, mirror } = setup();
  assert.equal(mirror.typedText(), '');
  mirror.show({ text: '가나나다', anchor: 2, focus: 2 });
  assert.equal(mirror.typedText(), '');
  input.type('나');
  assert.equal(mirror.typedText(), '나');
  mirror.setTypedText('');
  assert.equal(input.value, '');
  input.type('ㅎ');
  assert.equal(mirror.typedText(), 'ㅎ', '비우면 요소의 값이 곧 입력이다');
});

test('선택한 글과 같은 글자를 넣어도 입력으로 읽는다', () => {
  const { input, mirror } = setup();
  mirror.show({ text: '가나다', anchor: 1, focus: 2 });
  assert.equal(mirror.typedText(), '');
  input.type('나');
  assert.equal(input.value, '가나다');
  assert.equal(mirror.typedText(), '나');
});

test('비춘 글을 지운 입력은 새 글로 보지 않는다', () => {
  const { input, mirror } = setup();
  mirror.show({ text: '가나다', anchor: 2, focus: 2 });
  input.value = '가다';
  assert.equal(mirror.typedText(), '');
  mirror.show({ text: '가나다', anchor: 2, focus: 2 });
  assert.equal(input.value, '가나다', '다음 동기화가 문서의 글로 되돌린다');
});

test('값을 통째로 바꾼 입력은 새 글로 본다', () => {
  const { input, mirror } = setup();
  mirror.show({ text: '가나다', anchor: 3, focus: 3 });
  input.value = '한글';
  assert.equal(mirror.typedText(), '한글');
  mirror.show({ text: '가', anchor: 1, focus: 1 });
  input.value = '';
  assert.equal(mirror.typedText(), '');
});

test('긴 문단은 서로게이트 쌍을 자르지 않고 캐럿 둘레만 비춘다', () => {
  const { input, mirror } = setup();
  const text = '😀'.repeat(10_000);
  for (const focus of [0, 1, 5_001, 9_999, 10_000]) {
    mirror.show({ text, anchor: focus, focus });
    assert.ok(input.value.length <= EDIT_TEXT_MIRROR_LIMIT);
    assert.match(input.value, /^(?:😀)+$/u);
    assert.equal(input.selectionStart % 2, 0);
    input.type('가');
    assert.equal(mirror.typedText(), '가');
  }
});

test('창보다 긴 선택은 움직이는 끝을 따라간다', () => {
  const { input, mirror } = setup();
  const text = Array.from({ length: 10_000 }, (_, at) => String.fromCharCode(0xAC00 + at)).join('');
  for (const [anchor, focus] of [[0, 4_505], [0, 4_506], [9_000, 3_000], [9_000, 2_999]]) {
    mirror.show({ text, anchor, focus });
    const backward = focus < anchor;
    const at = backward ? input.selectionStart : input.selectionEnd;
    assert.equal(input.value[at], text[focus], `${anchor}~${focus}`);
    assert.equal(input.selectionDirection, backward ? 'backward' : 'forward');
    assert.ok(input.selectionEnd > input.selectionStart);
  }
});

test('여러 문단에 걸친 선택은 줄바꿈으로 잇고 방향을 지킨다', () => {
  const texts = ['첫😀', '둘째', '셋째 문단'];
  const read = (index: number) => texts[index];
  assert.deepEqual(joinEditText({ paragraph: 0, offset: 1 }, { paragraph: 2, offset: 2 }, read),
    { text: '첫😀\n둘째\n셋째 문단', anchor: 1, focus: 8 });
  assert.deepEqual(joinEditText({ paragraph: 1, offset: 2 }, { paragraph: 0, offset: 2 }, read),
    { text: '첫😀\n둘째', anchor: 5, focus: 2 });
});

test('너무 긴 선택은 초점 문단만 남긴다', () => {
  let reads = 0;
  const read = () => { reads++; return '가'.repeat(1_000); };
  assert.deepEqual(joinEditText({ paragraph: 0, offset: 0 }, { paragraph: 9_999, offset: 7 }, read),
    { text: '가'.repeat(1_000), anchor: 0, focus: 7 });
  assert.ok(reads < 10);
  assert.deepEqual(joinEditText({ paragraph: 9_999, offset: 3 }, { paragraph: 0, offset: 7 }, read),
    { text: '가'.repeat(1_000), anchor: 1_000, focus: 7 });
});
