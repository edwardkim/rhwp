import type { FormAddress } from '../../../rhwp-shared/forms/action-runtime';
import type { PageTextBounds, PageTextFormState } from '../core/page-text.ts';

/** 문서의 양식 개체 하나 (`getFormControls`). 읽는 순서로 온다. */
export interface FormControlEntry {
  address: FormAddress;
  type: PageTextFormState['type'];
  charOffset: number;
  enabled: boolean;
  tabStop: boolean;
  /** 표의 칸이 아니라 글상자 안에 바로 놓였는지. */
  inTextBox: boolean;
  /** 머리말·꼬리말·바탕쪽·각주·미주에 놓였는지. 이 주소에는 본문 캐럿을 둘 수 없다. */
  outsideBody: boolean;
}

export interface FormControlChange {
  value?: number;
  text?: string;
}

/** 실제로 바뀐 값. 라디오 단추를 고르면 함께 해제된 단추도 온다. */
export interface FormControlDelta {
  address: FormAddress;
  before: FormControlChange;
  after: FormControlChange;
}

/** 쪽에 그린 양식 개체. */
export interface FormControlTarget {
  address: FormAddress;
  page: number;
  bounds: PageTextBounds;
  label: string;
  state: PageTextFormState;
}

export interface FormControlHost {
  /** 바꾸고 기록하고 다시 그린다. 바꿀 수 없으면 던진다. */
  change: (address: FormAddress, change: FormControlChange) => void;
  press: (target: FormControlTarget) => void;
  /** 바뀐 뒤의 상태와 자리. 사라졌으면 null이다. */
  reread: (target: FormControlTarget) => FormControlTarget | null;
  /** 화면에 놓을 자리(px). */
  place: (target: FormControlTarget) => { left: number; top: number; width: number; height: number };
  mount: (element: HTMLElement) => void;
  /** 다음·이전 양식으로 옮긴다. 옮길 곳이 없으면 false다. */
  move: (from: FormAddress, delta: 1 | -1) => boolean;
  focusBody: () => void;
  /** 본문 단축키(실행 취소·저장 등)를 본문 입력 요소로 넘긴다. */
  forwardKey: (event: KeyboardEvent) => void;
  onError: (error: unknown) => void;
}

export function sameFormAddress(left: FormAddress, right: FormAddress): boolean {
  return left.section === right.section && left.para === right.para && left.control === right.control
    && JSON.stringify(left.cellPath) === JSON.stringify(right.cellPath);
}

const ROLES = { pushButton: 'button', checkBox: 'checkbox', radioButton: 'radio', comboBox: 'combobox' } as const;

const PROXY_CLASS = 'form-control-focus';

let popupSerial = 0;

/**
 * 그림으로 그린 양식 개체에 키보드 포커스와 보조 기술용 역할을 준다.
 *
 * 포커스를 받은 개체 위에만 요소 하나를 둔다. 값은 늘 문서에서 다시 읽으므로 요소와 문서가
 * 어긋나지 않는다. 요소가 포커스를 잃으면 사라진다.
 */
export class FormControlFocus {
  private target: FormControlTarget | null = null;
  private element: HTMLElement | null = null;
  private popup: HTMLElement | null = null;
  private active = -1;
  /** 입력 상자의 값을 문서에 넣는다. 다른 종류에는 없다. */
  private commit: (() => void) | null = null;
  private readonly host: FormControlHost;

  constructor(host: FormControlHost) {
    this.host = host;
  }

  get address(): FormAddress | null {
    return this.target?.address ?? null;
  }

  /** 키보드 포커스를 옮긴다. 입력 상자는 바로 입력할 수 있다. */
  focus(target: FormControlTarget): void {
    this.commit?.();
    this.remove();
    this.target = target;
    const editable = target.state.type === 'edit'
      || (target.state.type === 'comboBox' && !target.state.items?.length);
    const element = editable ? this.createInput(target) : this.createProxy();
    this.element = element;
    element.setAttribute('aria-label', target.label);
    this.position();
    this.host.mount(element);
    element.addEventListener('focusout', () => {
      if (this.element !== element) return;
      this.commit?.();
      if (this.element === element) this.remove();
    });
    element.focus({ preventScroll: true });
    if (editable) (element as HTMLInputElement).select();
  }

  /** 누르거나 클릭한 것과 같다. 입력 상자는 포커스만 받는다. */
  activate(target = this.target): void {
    if (!target?.state.enabled) return;
    const { type, value, items } = target.state;
    if (type === 'checkBox') this.apply(target, { value: value ? 0 : 1 });
    else if (type === 'radioButton') this.apply(target, { value: 1 });
    else if (type === 'pushButton') this.host.press(target);
    else {
      if (!this.target || !sameFormAddress(this.target.address, target.address)) this.focus(target);
      if (type === 'comboBox' && items?.length) this.openPopup();
    }
  }

  /** 값을 넣지 않고 닫는다. */
  cancel(): void {
    this.commit = null;
    this.remove();
  }

  /** 배율이나 조판이 바뀌었다. 포커스는 그대로 두고 자리와 상태를 맞춘다. */
  refresh(): void {
    if (!this.target) return;
    const next = this.host.reread(this.target);
    if (!next) {
      this.cancel();
      return;
    }
    this.target = next;
    this.position();
    this.describe();
  }

  private remove(): void {
    const { element } = this;
    this.closePopup();
    this.commit = null;
    this.element = null;
    this.target = null;
    element?.remove();
  }

  private apply(target: FormControlTarget, change: FormControlChange): void {
    try {
      this.host.change(target.address, change);
    } catch (error) {
      this.host.onError(error);
    }
    this.refresh();
  }

  private createProxy(): HTMLElement {
    const element = document.createElement('div');
    element.className = PROXY_CLASS;
    element.tabIndex = 0;
    element.addEventListener('keydown', event => this.onKeyDown(event));
    // 화면을 누르면 본문의 클릭 처리가 같은 개체를 다시 찾는다. 요소는 포인터를 받지 않는다.
    element.addEventListener('click', () => this.activate());
    this.element = element;
    this.describe();
    return element;
  }

  private describe(): void {
    const { element, target } = this;
    if (!element || !target || element.className !== PROXY_CLASS) return;
    const { type, value, text, enabled } = target.state;
    if (type === 'edit') return;
    element.setAttribute('role', ROLES[type]);
    if (type === 'checkBox' || type === 'radioButton') {
      element.setAttribute('aria-checked', value === 2 ? 'mixed' : String(value === 1));
    }
    if (type === 'comboBox') {
      element.setAttribute('aria-haspopup', 'listbox');
      element.setAttribute('aria-expanded', String(this.popup !== null));
      element.textContent = text ?? '';
    }
    if (enabled) element.removeAttribute('aria-disabled');
    else element.setAttribute('aria-disabled', 'true');
  }

  private position(): void {
    if (!this.element || !this.target) return;
    const box = this.host.place(this.target);
    for (const name of ['left', 'top', 'width', 'height'] as const) this.element.style[name] = `${box[name]}px`;
    if (this.element.className !== PROXY_CLASS) this.element.style.fontSize = `${Math.min(box.height * 0.6, 24)}px`;
    if (this.popup) {
      this.popup.style.left = `${box.left}px`;
      this.popup.style.top = `${box.top + box.height}px`;
      this.popup.style.minWidth = `${box.width}px`;
      this.popup.style.fontSize = `${Math.max(box.height * 0.6, 10)}px`;
    }
  }

  private onKeyDown(event: KeyboardEvent): void {
    if (this.onSharedKey(event)) return;
    if (event.ctrlKey || event.metaKey) {
      // 글이 없는 요소이므로 단축키는 모두 본문의 것이다.
      if (['Control', 'Meta'].includes(event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      this.leave();
      this.host.forwardKey(event);
      return;
    }
    if (this.popup && this.onPopupKey(event)) return;
    const opens = this.target?.state.type === 'comboBox' && ['ArrowDown', 'ArrowUp', 'F4'].includes(event.key);
    if (event.key !== ' ' && event.key !== 'Enter' && !opens) return;
    event.preventDefault();
    event.stopPropagation();
    if (!event.repeat) this.activate();
  }

  /** 양식 사이 이동과 본문으로 돌아가기. 처리했으면 true다. */
  private onSharedKey(event: KeyboardEvent): boolean {
    if (event.isComposing) return true;
    if (event.key === 'Tab' && this.target) {
      event.preventDefault();
      event.stopPropagation();
      const { address } = this.target;
      this.commit?.();
      if (!this.host.move(address, event.shiftKey ? -1 : 1)) this.leave();
      return true;
    }
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      if (this.popup) this.closePopup();
      else this.leave();
      return true;
    }
    return false;
  }

  private leave(): void {
    this.cancel();
    this.host.focusBody();
  }

  // ── 목록 상자 ──

  private openPopup(): void {
    const { element, target } = this;
    if (!element || !target || this.popup) return;
    const { items = [], text } = target.state;
    const popup = document.createElement('div');
    popup.className = 'form-combo-dropdown';
    popup.id = `form-combo-${++popupSerial}`;
    popup.setAttribute('role', 'listbox');
    popup.setAttribute('aria-label', target.label);
    items.forEach((item, at) => {
      const row = document.createElement('div');
      row.className = 'form-combo-item';
      row.id = `${popup.id}-${at}`;
      row.setAttribute('role', 'option');
      row.textContent = item;
      // 포커스를 목록 상자에 둔 채 고른다.
      row.addEventListener('mousedown', event => {
        event.preventDefault();
        event.stopPropagation();
        this.choose(at);
      });
      popup.append(row);
    });
    this.popup = popup;
    element.setAttribute('aria-expanded', 'true');
    element.setAttribute('aria-controls', popup.id);
    this.position();
    this.host.mount(popup);
    this.select(Math.max(0, items.indexOf(text ?? '')));
  }

  private closePopup(): void {
    this.popup?.remove();
    this.popup = null;
    this.active = -1;
    this.element?.setAttribute('aria-expanded', 'false');
    this.element?.removeAttribute('aria-controls');
    this.element?.removeAttribute('aria-activedescendant');
  }

  private select(at: number): void {
    const rows = this.popup?.children;
    if (!rows?.length) return;
    this.active = Math.max(0, Math.min(at, rows.length - 1));
    for (const [index, row] of [...rows].entries()) {
      row.classList.toggle('selected', index === this.active);
      row.setAttribute('aria-selected', String(index === this.active));
    }
    const row = rows[this.active];
    this.element?.setAttribute('aria-activedescendant', row.id);
    row.scrollIntoView({ block: 'nearest' });
  }

  private onPopupKey(event: KeyboardEvent): boolean {
    const last = (this.popup?.children.length ?? 1) - 1;
    const to: Record<string, number> = {
      ArrowDown: this.active + 1, ArrowUp: this.active - 1, Home: 0, End: last,
    };
    if (event.key in to && !event.altKey) this.select(to[event.key]);
    else if (event.key === 'Enter' || event.key === ' ') this.choose(this.active);
    else if (event.key === 'F4' || event.key === 'ArrowUp' || event.key === 'ArrowDown') this.closePopup();
    else return false;
    event.preventDefault();
    event.stopPropagation();
    return true;
  }

  private choose(at: number): void {
    const { target } = this;
    const text = target?.state.items?.[at];
    this.closePopup();
    if (target && text !== undefined) this.apply(target, { text });
  }

  // ── 입력 상자 ──

  private createInput(target: FormControlTarget): HTMLElement {
    const { state } = target;
    const multiLine = state.multiLine || /[\r\n]/.test(state.text ?? '');
    const input = document.createElement(multiLine ? 'textarea' : 'input') as HTMLInputElement | HTMLTextAreaElement;
    // 암호의 원문은 받지 않는다. 새로 입력했을 때만 바꾼다.
    if (state.password && input instanceof HTMLInputElement) {
      input.type = 'password';
      input.placeholder = state.text ?? '';
    } else {
      input.value = state.text ?? '';
    }
    input.className = 'form-edit-input';
    input.readOnly = state.readOnly || !state.enabled;
    const initial = input.value;
    this.commit = () => {
      // 값을 넣으면 화면을 다시 그리면서 포커스가 옮겨져 다시 불릴 수 있다. 한 번만 넣는다.
      this.commit = null;
      const text = input.value;
      if (input.readOnly || text === initial) return;
      try {
        this.host.change(target.address, { text });
      } catch (error) {
        this.host.onError(error);
      }
    };
    input.addEventListener('keydown', (event) => {
      const key = event as KeyboardEvent;
      if (this.onSharedKey(key)) return;
      if (key.key !== 'Enter' || (multiLine && !key.ctrlKey && !key.metaKey)) return;
      key.preventDefault();
      key.stopPropagation();
      this.commit?.();
      this.leave();
    });
    return input;
  }
}
