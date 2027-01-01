import test from 'node:test';
import assert from 'node:assert/strict';
import { FormControlFocus, type FormControlChange, type FormControlTarget } from '../src/engine/form-controls.ts';
import type { PageTextFormState } from '../src/core/page-text.ts';

/** 포커스와 키 이벤트만 있는 요소. 배치와 실제 브라우저 포커스는 E2E가 검사한다. */
class FakeElement {
  static focused: FakeElement | null = null;
  children: FakeElement[] = [];
  parent: FakeElement | null = null;
  attributes = new Map<string, string>();
  style: Record<string, string> = {};
  classes = new Set<string>();
  classList = { toggle: (name: string, on: boolean) => { if (on) this.classes.add(name); else this.classes.delete(name); } };
  listeners = new Map<string, ((event: unknown) => void)[]>();
  className = ''; id = ''; textContent = ''; value = ''; type = ''; placeholder = ''; readOnly = false; tabIndex = -1;
  readonly tag: string;
  constructor(tag: string) { this.tag = tag; }
  setAttribute(name: string, value: string): void { this.attributes.set(name, value); }
  removeAttribute(name: string): void { this.attributes.delete(name); }
  addEventListener(name: string, work: (event: unknown) => void): void {
    this.listeners.set(name, [...this.listeners.get(name) ?? [], work]);
  }
  emit(name: string, event: unknown = {}): void { for (const work of this.listeners.get(name) ?? []) work(event); }
  append(...items: FakeElement[]): void { for (const item of items) { item.parent = this; this.children.push(item); } }
  remove(): void {
    if (this.parent) this.parent.children = this.parent.children.filter(child => child !== this);
    this.parent = null;
    if (FakeElement.focused === this) { FakeElement.focused = null; this.emit('focusout'); }
  }
  focus(): void {
    const previous = FakeElement.focused;
    FakeElement.focused = this;
    previous?.emit('focusout');
  }
  select(): void {}
  scrollIntoView(): void {}
}
class FakeInput extends FakeElement {}

const state = (type: PageTextFormState['type'], extra: Partial<PageTextFormState> = {}): PageTextFormState =>
  ({ type, enabled: true, readOnly: false, password: false, multiLine: false, ...extra });

function setup(t: { after: (work: () => void) => void }, initial: PageTextFormState, cellPath: number[][] = []) {
  const world = globalThis as Record<string, unknown>;
  const previous = [world.document, world.HTMLInputElement];
  world.document = { createElement: (tag: string) => tag === 'input' ? new FakeInput(tag) : new FakeElement(tag) };
  world.HTMLInputElement = FakeInput;
  t.after(() => { [world.document, world.HTMLInputElement] = previous; FakeElement.focused = null; });
  const root = new FakeElement('root');
  const log: string[] = [];
  const addresses: FormControlTarget['address'][] = [];
  let current = initial;
  const target = (): FormControlTarget => ({
    address: { section: 0, para: 1, control: 2, cellPath }, page: 0,
    bounds: { x: 0, y: 0, width: 10, height: 10 }, label: '동의', state: current,
  });
  const forms = new FormControlFocus({
    change: (address, change: FormControlChange) => {
      addresses.push(address);
      log.push(`change ${JSON.stringify(change)}`);
      current = { ...current, ...change };
    },
    press: () => log.push('press'),
    reread: target,
    place: ({ bounds }) => ({ left: bounds.x, top: bounds.y, width: bounds.width, height: bounds.height }),
    mount: element => root.append(element as unknown as FakeElement),
    move: (_from, delta) => { log.push(`move ${delta}`); return false; },
    focusBody: () => log.push('body'),
    forwardKey: event => log.push(`forward ${event.key}`),
    onError: error => log.push(String(error)),
  });
  forms.focus(target());
  const key = (name: string, extra: Record<string, unknown> = {}) => {
    let prevented = false;
    FakeElement.focused!.emit('keydown', {
      key: name, preventDefault: () => { prevented = true; }, stopPropagation() {}, ...extra,
    });
    return prevented;
  };
  return { forms, root, log, key, addresses, element: () => FakeElement.focused! };
}

test('선택 상자는 이름과 상태를 알리고 스페이스로 바꾼다', t => {
  const { log, key, element } = setup(t, state('checkBox', { value: 2 }));
  assert.equal(element().attributes.get('role'), 'checkbox');
  assert.equal(element().attributes.get('aria-label'), '동의');
  assert.equal(element().attributes.get('aria-checked'), 'mixed');
  assert.equal(key(' '), true);
  assert.equal(element().attributes.get('aria-checked'), 'false');
  key(' ', { repeat: true });
  key('Enter');
  assert.equal(element().attributes.get('aria-checked'), 'true');
  assert.deepEqual(log, ['change {"value":0}', 'change {"value":1}']);
});

test('사용할 수 없는 개체는 포커스만 받는다', t => {
  const { log, key, element } = setup(t, state('radioButton', { value: 0, enabled: false }));
  key(' ');
  assert.equal(element().attributes.get('aria-disabled'), 'true');
  assert.deepEqual(log, []);
});

test('목록 상자는 화살표로 고르고 Esc는 목록부터 닫는다', t => {
  const { log, key, element, root } = setup(t, state('comboBox', { text: '나', items: ['가', '나', '다'] }));
  key('ArrowDown');
  const list = root.children[1];
  assert.equal(element().attributes.get('aria-expanded'), 'true');
  assert.equal(element().attributes.get('aria-activedescendant'), list.children[1].id);
  key('ArrowDown');
  key('ArrowDown');
  assert.equal(list.children[2].attributes.get('aria-selected'), 'true');
  key('Enter');
  assert.deepEqual(log, ['change {"text":"다"}']);
  assert.equal(root.children.length, 1);
  key('F4');
  key('Escape');
  assert.equal(root.children.length, 1, '목록만 닫힌다');
  key('Escape');
  assert.equal(root.children.length, 0);
  assert.equal(log.at(-1), 'body');
});

test('입력 상자는 나갈 때 한 번 넣고 Esc와 읽기 전용은 넣지 않는다', t => {
  const { forms, log, key, element } = setup(t, state('edit', { text: '홍' }));
  element().value = '홍길동';
  key('Tab');
  assert.deepEqual(log, ['change {"text":"홍길동"}', 'move 1', 'body']);
  const target = { address: { section: 0, para: 1, control: 2, cellPath: [] }, page: 0,
    bounds: { x: 0, y: 0, width: 10, height: 10 }, label: '이름' };
  forms.focus({ ...target, state: state('edit', { text: '홍' }) });
  element().value = '버림';
  key('Escape');
  forms.focus({ ...target, state: state('edit', { text: '홍', readOnly: true }) });
  assert.equal(element().readOnly, true);
  element().value = '버림';
  key('Enter');
  assert.equal(log.filter(entry => entry.startsWith('change')).length, 1);
});

test('암호의 가린 글은 값으로 넣지 않는다', t => {
  const { log, key, element } = setup(t, state('edit', { text: '***', password: true }));
  assert.equal(element().type, 'password');
  assert.equal(element().value, '');
  key('Enter');
  assert.deepEqual(log, ['body']);
});

test('본문 단축키는 포커스를 본문으로 돌려주고 넘긴다', t => {
  const { log, key, root } = setup(t, state('checkBox', { value: 0 }));
  key('Control', { ctrlKey: true });
  assert.deepEqual(log, []);
  key('z', { ctrlKey: true });
  assert.deepEqual(log, ['body', 'forward z']);
  assert.equal(root.children.length, 0);
});

test('중첩 셀의 입력 상자는 Enter와 뒤따른 focusout에도 전체 주소로 한 번만 저장한다', t => {
  const cellPath = [[2, 1, 0], [0, 3, 1]];
  const { key, element, addresses, log } = setup(t, state('edit', { text: '이전' }), cellPath);
  const input = element();
  input.value = '변경';
  key('Enter');
  input.emit('focusout');
  assert.deepEqual(addresses, [{ section: 0, para: 1, control: 2, cellPath: [[2, 1, 0], [0, 3, 1]] }]);
  assert.deepEqual(log.filter(item => item.startsWith('change')), ['change {"text":"변경"}']);
});

test('중첩 셀의 입력을 취소한 뒤 포커스가 빠져도 쓰기 요청을 보내지 않는다', t => {
  const { key, element, addresses } = setup(t, state('edit', { text: '이전' }), [[2, 1, 0], [0, 3, 1]]);
  const input = element();
  input.value = '취소할 값';
  key('Escape');
  input.emit('focusout');
  assert.deepEqual(addresses, []);
});
