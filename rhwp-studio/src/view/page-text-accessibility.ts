import {
  scalarToUtf16,
  type PageText,
  type PageTextBounds,
  type PageTextFormState,
  type PageTextRegion,
  type PageTextRegionKind,
} from '../core/page-text.ts';
import {
  buildPageTextTree,
  pageTextShape,
  type PageTextBlock,
  type PageTextParagraph,
} from './page-text-tree.ts';

/** 쪽 조각이 놓일 자리. 크기는 배율 1 기준이고 `scale`을 곱해 화면에 맞춘다. */
export interface PageTextPlacement {
  left: string;
  top: string;
  width: number;
  height: number;
  scale: number;
}

export interface PageTextAccessibilityOptions {
  /** 워커가 문서를 소유하면 Promise로 답한다. 다른 요청에 밀려 취소되면 AbortError로 거절한다. */
  read: (page: number) => PageText | null | Promise<PageText | null>;
  place: (page: number) => PageTextPlacement | null;
  pageLabel: (page: number) => string;
  /** 설명이 없는 개체와 영역을 부를 이름. */
  regionName: (kind: PageTextRegionKind) => string;
  /** 양식 개체를 눌렀다. 없으면 상태만 읽어 준다. */
  onForm?: (region: PageTextRegion, page: number) => void;
  /** 읽지 못한 내용이 있을 때 쪽 끝에 둘 안내. 없으면 빈 문자열. */
  limitationNote: (limitations: readonly string[]) => string;
  /** 짧은 유휴 시간에 한 번 실행한다. 반환한 함수는 예약을 취소한다. */
  schedule?: (work: () => void, delay: number) => () => void;
  onError?: (error: unknown, page: number) => void;
}

interface PageEntry {
  element: HTMLElement;
  /** 읽어 온 뒤 문서가 바뀌었다. */
  stale: boolean;
  shape: string | null;
  /** 문단·영역·영역 안 항목의 요소. 구조가 같으면 이 요소들의 내용만 바꾼다. */
  elements: Map<string, HTMLElement>;
  note: HTMLElement | null;
}

// 호스트(Studio·VS Code)마다 스타일시트를 두지 않도록 필요한 모양을 여기서 정한다.
// opacity는 display·visibility와 달리 접근성 트리에서 요소를 없애지 않는다.
const LAYER_STYLE = 'position:absolute;left:0;top:0;width:100%;opacity:0;pointer-events:none;user-select:none;';
const PAGE_STYLE = 'position:absolute;transform-origin:0 0;overflow:hidden;contain:strict;font-size:12px;';
const PARAGRAPH_STYLE = 'position:absolute;margin:0;overflow:hidden;white-space:pre-wrap;';

/** 입력이 이어지는 동안에는 쪽을 다시 읽지 않는다. */
export const PAGE_TEXT_REFRESH_DELAY_MS = 150;

function scheduleIdle(work: () => void, delay: number): () => void {
  let idle: number | null = null;
  const timer = setTimeout(() => {
    if (typeof requestIdleCallback === 'function') idle = requestIdleCallback(work, { timeout: 500 });
    else work();
  }, delay);
  return () => {
    clearTimeout(timer);
    if (idle !== null) cancelIdleCallback(idle);
  };
}

function unionBounds(bounds: readonly PageTextBounds[]): PageTextBounds | null {
  if (bounds.length === 0) return null;
  const left = Math.min(...bounds.map(value => value.x));
  const top = Math.min(...bounds.map(value => value.y));
  const right = Math.max(...bounds.map(value => value.x + value.width));
  const bottom = Math.max(...bounds.map(value => value.y + value.height));
  return { x: left, y: top, width: right - left, height: bottom - top };
}

/** 안에 읽을 글이 없고 이름으로만 전달하는 개체. */
const LEAF_KINDS = new Set<PageTextRegionKind>(['noteReference', 'picture', 'equation', 'drawing', 'object', 'form']);

const FORM_ROLES: Record<PageTextFormState['type'], string> = {
  pushButton: 'button', checkBox: 'checkbox', radioButton: 'radio', comboBox: 'combobox', edit: 'textbox',
};

function setAttribute(element: HTMLElement, name: string, value: string): void {
  if (element.getAttribute(name) !== value) element.setAttribute(name, value);
}

function moveTo(element: HTMLElement, pageBounds: readonly PageTextBounds[]): void {
  const bounds = unionBounds(pageBounds);
  if (!bounds) return;
  element.style.left = `${bounds.x}px`;
  element.style.top = `${bounds.y}px`;
  element.style.width = `${bounds.width}px`;
  element.style.height = `${bounds.height}px`;
}

/**
 * 캔버스에 그린 쪽의 글을 보조 기술이 읽는 DOM으로 겹쳐 둔다.
 *
 * 렌더러(CanvasKit·Canvas2D)와 무관하게 같은 DOM을 쓴다. 화면에는 보이지 않고 포인터와
 * 키보드 포커스도 받지 않는다. 쪽 조각은 문서 순서로 놓이며, 내용이 그대로인 쪽과 문단의
 * 요소는 다시 만들지 않아 읽던 위치가 유지된다.
 */
export class PageTextAccessibility {
  readonly element: HTMLElement;
  private readonly entries = new Map<number, PageEntry>();
  private wanted: number[] = [];
  private cancel: (() => void) | null = null;
  private failed = false;
  /** 변경·교체 전에 보낸 비동기 조회의 답을 버리기 위한 번호. */
  private generation = 0;
  private reading = false;
  private readonly options: PageTextAccessibilityOptions;
  private readonly contents = new WeakMap<HTMLElement, string>();

  constructor(options: PageTextAccessibilityOptions) {
    this.options = options;
    this.element = document.createElement('div');
    this.element.className = 'page-text-layer';
    this.element.style.cssText = LAYER_STYLE;
  }

  /** `pages`를 노출 대상으로 삼는다. 먼저 읽을 쪽을 앞에 둔다. */
  show(pages: readonly number[]): void {
    this.wanted = [...pages];
    const keep = new Set(pages);
    for (const [page, entry] of this.entries) {
      if (keep.has(page)) continue;
      entry.element.remove();
      this.entries.delete(page);
    }
    this.reposition();
    if (this.nextPage() !== null) this.request(0);
  }

  /** 문서나 조판이 바뀌었다. 새 글이 준비될 때까지 이전 글을 남겨 읽던 위치를 지킨다. */
  invalidate(): void {
    this.generation++;
    this.reading = false;
    for (const entry of this.entries.values()) entry.stale = true;
    if (this.wanted.length === 0) return;
    this.cancel?.();
    this.cancel = null;
    this.request(PAGE_TEXT_REFRESH_DELAY_MS);
  }

  /** 다른 문서로 바뀌었다. 이전 문서의 글을 바로 없앤다. */
  clear(): void {
    this.cancel?.();
    this.cancel = null;
    this.generation++;
    this.reading = false;
    this.wanted = [];
    this.entries.clear();
    this.element.replaceChildren();
    this.failed = false;
  }

  reposition(): void {
    for (const [page, entry] of this.entries) this.position(page, entry.element);
  }

  private position(page: number, element: HTMLElement): void {
    const box = this.options.place(page);
    if (!box) return;
    element.style.left = box.left;
    element.style.top = box.top;
    element.style.width = `${box.width}px`;
    element.style.height = `${box.height}px`;
    element.style.transform = `scale(${box.scale})`;
  }

  private nextPage(): number | null {
    return this.wanted.find(page => this.entries.get(page)?.stale !== false) ?? null;
  }

  private request(delay: number): void {
    if (this.cancel || this.failed || this.reading) return;
    this.cancel = (this.options.schedule ?? scheduleIdle)(() => {
      this.cancel = null;
      const page = this.nextPage();
      if (page === null) return;
      this.load(page);
      // 한 번에 한 쪽만 읽어 스크롤과 입력을 막지 않는다.
      if (this.nextPage() !== null) this.request(0);
    }, delay);
  }

  private load(page: number): void {
    let text: PageText | null | Promise<PageText | null>;
    try {
      text = this.options.read(page);
    } catch (error) {
      this.reject(page, error);
      return;
    }
    if (!(text instanceof Promise)) {
      this.accept(page, text);
      return;
    }
    const generation = this.generation;
    this.reading = true;
    const finish = (delay: number, apply: () => void) => {
      if (generation !== this.generation) return;
      this.reading = false;
      // 읽는 동안 화면에서 벗어난 쪽은 버린다.
      if (this.wanted.includes(page)) apply();
      if (this.nextPage() !== null) this.request(delay);
    };
    text.then(
      value => finish(0, () => this.accept(page, value)),
      error => {
        const superseded = error instanceof DOMException && error.name === 'AbortError';
        finish(superseded ? PAGE_TEXT_REFRESH_DELAY_MS : 0, () => { if (!superseded) this.reject(page, error); });
      },
    );
  }

  private reject(page: number, error: unknown): void {
    this.options.onError?.(error, page);
    this.entries.get(page)?.element.remove();
    // 읽지 못한 쪽을 옛 글로 남기거나 계속 다시 시도하지 않는다. 다음 변경에서 다시 읽는다.
    this.entries.set(page, this.createEntry(page));
  }

  private accept(page: number, text: PageText | null): void {
    if (!text) {
      this.failed = true;
      return;
    }
    let entry = this.entries.get(page);
    if (!entry) {
      entry = this.createEntry(page);
      this.entries.set(page, entry);
    }
    // 앞서 읽지 못한 쪽은 항목만 있고 요소는 붙어 있지 않다.
    if (!entry.element.parentElement) {
      this.position(page, entry.element);
      this.insertInOrder(page, entry.element);
    }
    entry.stale = false;
    entry.element.setAttribute('aria-label', this.options.pageLabel(page));
    this.render(entry, text);
  }

  private createEntry(page: number): PageEntry {
    const element = document.createElement('div');
    element.className = 'page-text';
    element.style.cssText = PAGE_STYLE;
    element.setAttribute('role', 'group');
    element.dataset.pageText = String(page);
    return { element, stale: false, shape: null, elements: new Map(), note: null };
  }

  private insertInOrder(page: number, element: HTMLElement): void {
    const after = [...this.entries]
      .filter(([other, entry]) => other > page && entry.element.parentElement === this.element)
      .sort(([left], [right]) => left - right)[0];
    this.element.insertBefore(element, after?.[1].element ?? null);
  }

  private render(entry: PageEntry, text: PageText): void {
    const blocks = buildPageTextTree(text.nodes, text.regions);
    const shape = pageTextShape(blocks);
    if (shape !== entry.shape) {
      entry.elements.clear();
      entry.element.replaceChildren(...this.renderBlocks(blocks, entry));
      entry.shape = shape;
      entry.note = null;
    }
    this.fill(blocks, entry);
    const note = text.limitations.length > 0 ? this.options.limitationNote(text.limitations) : '';
    if (!note) {
      entry.note?.remove();
      entry.note = null;
    } else {
      if (!entry.note) {
        entry.note = document.createElement('p');
        entry.note.setAttribute('role', 'note');
        entry.element.append(entry.note);
      }
      if (entry.note.textContent !== note) entry.note.textContent = note;
    }
  }

  /** 요소의 구조만 만든다. 글·이름·위치는 `fill`이 채운다. */
  private renderBlocks(blocks: readonly PageTextBlock[], entry: PageEntry): HTMLElement[] {
    const elements: HTMLElement[] = [];
    let list: HTMLElement | null = null;
    for (const block of blocks) {
      if (block.kind === 'paragraph') {
        const { node, inlines } = block;
        // 빈 줄은 읽을 내용이 없다. 빈 셀은 셀 자체로 전달된다.
        if (!node.text && inlines.length === 0) continue;
        const paragraph = this.create(node.key, 'p', entry);
        if (node.listLevel !== undefined) {
          paragraph.setAttribute('role', 'listitem');
          paragraph.setAttribute('aria-level', String(node.listLevel));
          if (!list) {
            list = document.createElement('div');
            list.setAttribute('role', 'list');
            elements.push(list);
          }
          list.append(paragraph);
          continue;
        }
        if (node.headingLevel !== undefined) {
          paragraph.setAttribute('role', 'heading');
          paragraph.setAttribute('aria-level', String(node.headingLevel));
        }
        list = null;
        elements.push(paragraph);
        continue;
      }
      list = null;
      if (block.kind === 'region') {
        elements.push(this.renderRegion(block.region, block.caption, entry));
        continue;
      }
      const table = document.createElement('div');
      entry.elements.set(block.key, table);
      table.setAttribute('role', 'table');
      table.setAttribute('aria-rowcount', String(block.rowCount));
      table.setAttribute('aria-colcount', String(block.columnCount));
      if (block.caption) table.append(this.renderCaption(block.caption, table, entry));
      for (const { row, cells } of block.rows) {
        const rowElement = document.createElement('div');
        rowElement.setAttribute('role', 'row');
        rowElement.setAttribute('aria-rowindex', String(row + 1));
        for (const cell of cells) {
          const cellElement = document.createElement('div');
          cellElement.setAttribute('role', 'cell');
          cellElement.setAttribute('aria-colindex', String(cell.layout.column + 1));
          if (cell.layout.rowSpan > 1) cellElement.setAttribute('aria-rowspan', String(cell.layout.rowSpan));
          if (cell.layout.columnSpan > 1) cellElement.setAttribute('aria-colspan', String(cell.layout.columnSpan));
          cellElement.append(...this.renderBlocks(cell.blocks, entry));
          rowElement.append(cellElement);
        }
        table.append(rowElement);
      }
      elements.push(table);
    }
    return elements;
  }

  private create(key: string, tag: string, entry: PageEntry): HTMLElement {
    const element = document.createElement(tag);
    element.style.cssText = PARAGRAPH_STYLE;
    entry.elements.set(key, element);
    return element;
  }

  private renderRegion(region: PageTextRegion, caption: PageTextRegion | undefined, entry: PageEntry): HTMLElement {
    const leaf = LEAF_KINDS.has(region.kind);
    const element = leaf ? this.create(region.key, 'div', entry) : document.createElement('div');
    entry.elements.set(region.key, element);
    element.setAttribute('role', leaf ? 'img' : 'group');
    if (region.form) this.renderForm(element, region, entry);
    if (!leaf) element.append(...this.renderItems(region, entry));
    if (!caption) return element;
    const figure = document.createElement('div');
    figure.setAttribute('role', 'figure');
    figure.append(element, this.renderCaption(caption, figure, entry));
    return figure;
  }

  /** 캡션은 개체의 이름이 되고 글은 한 번만 놓인다. */
  private renderCaption(caption: PageTextRegion, owner: HTMLElement, entry: PageEntry): HTMLElement {
    const element = document.createElement('div');
    element.id = `page-text-${entry.element.dataset.pageText}-${caption.key}`;
    element.setAttribute('role', 'caption');
    element.append(...this.renderItems(caption, entry));
    owner.setAttribute('aria-labelledby', element.id);
    return element;
  }

  private renderItems(region: PageTextRegion, entry: PageEntry): HTMLElement[] {
    return region.items.map((item, at) => {
      const element = this.create(`${region.key}/${at}`, item.kind === 'picture' ? 'div' : 'p', entry);
      if (item.kind === 'picture') element.setAttribute('role', 'img');
      return element;
    });
  }

  private fill(blocks: readonly PageTextBlock[], entry: PageEntry): void {
    for (const block of blocks) {
      if (block.kind === 'paragraph') {
        const element = entry.elements.get(block.node.key);
        if (!element) continue;
        this.fillParagraph(element, block, entry);
        moveTo(element, block.node.pageBounds);
      } else if (block.kind === 'region') {
        this.fillRegion(block.region, entry);
        if (block.caption) this.fillRegion(block.caption, entry);
      } else {
        const table = entry.elements.get(block.key);
        // 캡션이 표의 이름이면 설명은 덧붙인 글로 읽는다.
        const labelName = block.caption ? 'aria-description' : 'aria-label';
        if (table && block.label) setAttribute(table, labelName, block.label);
        else table?.removeAttribute(labelName);
        if (block.caption) this.fillRegion(block.caption, entry);
        for (const { cells } of block.rows) for (const cell of cells) this.fill(cell.blocks, entry);
      }
    }
  }

  private fillParagraph(element: HTMLElement, { node, inlines }: PageTextParagraph, entry: PageEntry): void {
    const prefix = node.marker ? `${node.marker} ` : '';
    if (inlines.length === 0) {
      const text = prefix + node.text;
      if (element.textContent !== text || this.contents.delete(element)) element.textContent = text;
      return;
    }
    const content = JSON.stringify([prefix, node.start.scalarOffset, node.text,
      inlines.map(({ key, label, form, anchor }) => [key, label, form, anchor!.position.scalarOffset])]);
    // 같은 내용이면 읽던 자리를 지키도록 자식도 다시 만들지 않는다.
    if (this.contents.get(element) === content) return;
    this.contents.set(element, content);
    const children: (string | HTMLElement)[] = [prefix];
    let from = 0;
    for (const region of inlines) {
      const to = Math.max(from, scalarToUtf16(node.text, region.anchor!.position.scalarOffset - node.start.scalarOffset));
      children.push(node.text.slice(from, to), this.renderInline(region, entry));
      from = to;
    }
    children.push(node.text.slice(from));
    element.replaceChildren(...children.filter(child => child !== ''));
  }

  private renderInline(region: PageTextRegion, entry: PageEntry): HTMLElement {
    if (region.kind === 'noteReference') {
      const reference = document.createElement('sup');
      reference.textContent = region.label ?? this.options.regionName(region.kind);
      return reference;
    }
    const element = document.createElement('span');
    element.setAttribute('role', 'img');
    if (region.form) this.renderForm(element, region, entry);
    this.name(element, region);
    return element;
  }

  private renderForm(element: HTMLElement, region: PageTextRegion, entry: PageEntry): void {
    const { form } = region;
    if (!form) return;
    element.setAttribute('role', FORM_ROLES[form.type]);
    const { onForm } = this.options;
    if (!onForm) return;
    // 이 층은 포인터를 받지 않는다. 보조 기술이 누른 것만 온다.
    element.addEventListener('click', event => {
      event.stopPropagation();
      onForm(region, Number(entry.element.dataset.pageText));
    });
  }

  private describeForm(element: HTMLElement, form: PageTextFormState): void {
    const { type, value, text = '', enabled, readOnly, multiLine } = form;
    const states: Record<string, string | null> = {
      'aria-disabled': enabled && (this.options.onForm || type === 'edit') ? null : 'true',
      'aria-checked': type === 'checkBox' || type === 'radioButton'
        ? (value === 2 ? 'mixed' : String(value === 1)) : null,
      'aria-readonly': type === 'edit' && (readOnly || !this.options.onForm) ? 'true' : null,
      'aria-multiline': multiLine ? 'true' : null,
      'aria-haspopup': type === 'comboBox' ? 'listbox' : null,
      'aria-expanded': type === 'comboBox' ? 'false' : null,
    };
    for (const [name, state] of Object.entries(states)) {
      if (state === null) element.removeAttribute(name);
      else setAttribute(element, name, state);
    }
    if ((type === 'edit' || type === 'comboBox') && element.textContent !== text) element.textContent = text;
  }

  private name(element: HTMLElement, region: PageTextRegion): void {
    if (region.form) this.describeForm(element, region.form);
    const name = this.options.regionName(region.kind);
    setAttribute(element, 'aria-label', region.label || name);
    if (region.kind === 'equation' && region.label) setAttribute(element, 'aria-roledescription', name);
  }

  private fillRegion(region: PageTextRegion, entry: PageEntry): void {
    const element = entry.elements.get(region.key);
    if (element) {
      this.name(element, region);
      if (LEAF_KINDS.has(region.kind)) moveTo(element, region.pageBounds);
    }
    region.items.forEach((item, at) => {
      const child = entry.elements.get(`${region.key}/${at}`);
      if (!child) return;
      if (item.kind === 'picture') setAttribute(child, 'aria-label', item.text || this.options.regionName('picture'));
      else if (child.textContent !== item.text) child.textContent = item.text;
      moveTo(child, item.pageBounds);
    });
  }
}
