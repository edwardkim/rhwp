import type { PageText, PageTextBounds } from '../core/page-text.ts';
import {
  buildPageTextTree,
  pageTextShape,
  type PageTextBlock,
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
  paragraphs: Map<string, HTMLElement>;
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
    return { element, stale: false, shape: null, paragraphs: new Map(), note: null };
  }

  private insertInOrder(page: number, element: HTMLElement): void {
    const after = [...this.entries]
      .filter(([other, entry]) => other > page && entry.element.parentElement === this.element)
      .sort(([left], [right]) => left - right)[0];
    this.element.insertBefore(element, after?.[1].element ?? null);
  }

  private render(entry: PageEntry, text: PageText): void {
    const blocks = buildPageTextTree(text.nodes);
    const shape = pageTextShape(blocks);
    if (shape !== entry.shape) {
      entry.paragraphs.clear();
      entry.element.replaceChildren(...this.renderBlocks(blocks, entry.paragraphs));
      entry.shape = shape;
      entry.note = null;
    }
    for (const node of text.nodes) {
      const element = entry.paragraphs.get(node.key);
      if (!element) continue;
      if (element.textContent !== node.text) element.textContent = node.text;
      const bounds = unionBounds(node.pageBounds);
      if (!bounds) continue;
      element.style.left = `${bounds.x}px`;
      element.style.top = `${bounds.y}px`;
      element.style.width = `${bounds.width}px`;
      element.style.height = `${bounds.height}px`;
    }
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

  private renderBlocks(blocks: readonly PageTextBlock[], paragraphs: Map<string, HTMLElement>): HTMLElement[] {
    const elements: HTMLElement[] = [];
    for (const block of blocks) {
      if (block.kind === 'paragraph') {
        // 빈 줄은 읽을 내용이 없다. 빈 셀은 셀 자체로 전달된다.
        if (!block.node.text) continue;
        const paragraph = document.createElement('p');
        paragraph.style.cssText = PARAGRAPH_STYLE;
        paragraphs.set(block.node.key, paragraph);
        elements.push(paragraph);
        continue;
      }
      const table = document.createElement('div');
      table.setAttribute('role', 'table');
      table.setAttribute('aria-rowcount', String(block.rowCount));
      table.setAttribute('aria-colcount', String(block.columnCount));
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
          cellElement.append(...this.renderBlocks(cell.blocks, paragraphs));
          rowElement.append(cellElement);
        }
        table.append(rowElement);
      }
      elements.push(table);
    }
    return elements;
  }
}
