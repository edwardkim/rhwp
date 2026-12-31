import { log } from '../core/log.ts';
import {
  ViewportDocumentClient,
  type ViewportPosition, type ViewportCursor, type ViewportEdit, type ViewportFrame, type ViewportPaintAck, type ViewportProgress,
} from '../core/viewport-document-client';
import { EditTextMirror } from '../engine/edit-text-mirror';
import { t } from '../i18n/index';
import { PageTextAccessibility, type PageTextPlacement } from './page-text-accessibility';
import './viewport-document-view.css';

interface PageSurface {
  element: HTMLDivElement;
  image?: HTMLImageElement | HTMLCanvasElement;
  url?: string;
  svg?: string;
  frame?: ViewportFrame;
}

interface ViewOptions {
  rendering?: 'canvas2d' | 'svg';
  helperCount?: 0 | 1 | 2;
  fonts?: (names: string[], signal: AbortSignal) => Promise<{family: string; bytes: ArrayBuffer}[]>;
  progress: (value: ViewportProgress) => void;
  changed: () => void;
  error: (error: unknown) => void;
}

function isTouchInput(): boolean {
  return /Android|iPhone|iPad|iPod/i.test(navigator.userAgent)
    || (/Macintosh/i.test(navigator.userAgent) && navigator.maxTouchPoints > 1);
}

/** Presents only pages published by the document owner. A click uses the frame actually on screen. */
export class ViewportDocumentView {
  readonly element = document.createElement('div');
  readonly session: ViewportDocumentClient;
  private readonly pages = new Map<number, PageSurface>();
  private readonly painted = new Set<number>();
  private scrollSlots = 0;
  private slotTimer = 0;
  private readonly caret = document.createElement('span');
  private readonly preedit = document.createElement('span');
  private readonly input = document.createElement('textarea');
  /** iOS·Android 입력기는 캐럿 둘레의 글을 조합 대상으로 다시 잡으므로 비추지 않는다. */
  private readonly textMirror = isTouchInput() ? null : new EditTextMirror(this.input);
  private cursorText = '';
  private readonly pageText: PageTextAccessibility;
  private readonly resizeObserver: ResizeObserver;
  private textRevision = '';
  private currentPage = 0;
  private position?: ViewportPosition;

  get cursorPosition(): ViewportPosition | undefined { return this.hasAnchor ? this.position : undefined; }
  private displayedLayoutRevision = -1;
  private readonly sentinel = document.createElement('div');
  private hasAnchor = false;
  private clickNumber = 0;
  private firstVisible = 0;
  private composing = false;
  private compositionText = '';
  private closed = false;
  private requestNumber = 0;
  private frameQueue: Promise<void> = Promise.resolve();
  private inFlightEdits = 0;
  private pendingTextEdits = 0;
  private pendingEdits?: {page: number; edits: ViewportEdit[]};
  private viewRequest = -1;
  private lastProgress?: ViewportProgress;
  private readonly observer: IntersectionObserver;

  constructor(private readonly options: ViewOptions) {
    this.element.className = 'viewport-document-view';
    this.element.setAttribute('role', 'region');
    this.element.setAttribute('aria-label', t('ui.viewport.document.view.xf9ecc5e7a'));
    this.caret.className = 'viewport-document-caret';
    this.caret.hidden = true;
    this.preedit.className = 'viewport-document-preedit';
    this.preedit.hidden = true;
    this.input.className = 'viewport-document-input';
    this.input.setAttribute('aria-label', t('ui.viewport.document.view.x61548ad8a'));
    this.input.spellcheck = false;
    this.sentinel.className = 'viewport-document-sentinel';
    this.pageText = new PageTextAccessibility({
      read: page => this.session.pageText(page),
      place: page => this.placePageText(page),
      pageLabel: page => this.lastProgress?.complete
        ? t('pageText.page', { page: page + 1, count: this.lastProgress.readyPages })
        : t('pageText.pageNumber', { page: page + 1 }),
      regionName: kind => t(`pageText.region.${kind}`),
      limitationNote: limitations => limitations.some(value => !value.startsWith('geometry'))
        ? t('pageText.incomplete') : '',
      onError: (error, page) => {
        if (!this.closed) log.warn(`[ViewportDocumentView] ${page + 1}쪽 접근성 글 조회 실패:`, error);
      },
    });
    this.element.append(this.pageText.element, this.input, this.sentinel);
    this.resizeObserver = new ResizeObserver(() => this.pageText.reposition());
    this.resizeObserver.observe(this.element);
    this.session = new ViewportDocumentClient((progress, _revision, layoutRevision) => {
      this.progress(progress);
      const visible = this.pages.get(this.firstVisible)?.frame;
      if (progress.complete && visible && visible.layoutRevision < layoutRevision) this.goTo(this.firstVisible);
    }, undefined, options.error, { rendering: options.rendering ?? 'canvas2d', fonts: options.fonts, helperCount: options.helperCount });
    this.observer = new IntersectionObserver(entries => {
      for (const entry of entries) {
        if (!entry.isIntersecting || this.closed) continue;
        if (entry.target === this.sentinel) {
          if (this.pages.size && this.viewRequest === -1) {
            const next = Number(this.sentinel.previousElementSibling?.getAttribute('data-page-index'));
            if (!this.pages.get(next)?.image) this.goTo(next);
          }
          continue;
        }
        const page = Number((entry.target as HTMLElement).dataset.pageIndex);
        this.firstVisible = page;
        const surface = this.pages.get(page);
        if ((!surface?.image || surface.frame?.layoutRevision !== this.displayedLayoutRevision)
          && this.viewRequest !== page) this.goTo(page);
      }
      if (!this.closed) this.showPageText();
    }, {root: this.element});
    this.observer.observe(this.sentinel);
    this.element.addEventListener('pointerdown', event => this.click(event));
    // 처리하지 않은 키가 비춘 글의 선택을 옮겼어도 문서의 캐럿으로 되돌린다.
    for (const type of ['input', 'keyup', 'focus']) this.input.addEventListener(type, () => this.mirrorCursor());
    this.input.addEventListener('compositionstart', () => {
      this.composing = true;
      this.compositionText = '';
    });
    this.input.addEventListener('compositionupdate', event => {
      if (!this.composing) return;
      this.compositionText = event.data;
      this.edit({kind: 'composition', phase: 'update', text: event.data});
    });
    this.input.addEventListener('compositionend', event => {
      this.finishComposition(event.data);
    });
    this.input.addEventListener('beforeinput', event => {
      if (this.composing || event.isComposing) return;
      if (event.inputType === 'insertCompositionText' || event.inputType === 'insertFromComposition') return;
      // Mobile and accessibility input can send these events without a keydown.
      // The hidden IME textarea must never silently absorb an unsupported document edit.
      event.preventDefault();
      if (event.inputType === 'deleteContentBackward' || event.inputType === 'deleteContentForward') {
        this.edit({kind: 'replace', deleteCount: 1, text: '', backward: event.inputType === 'deleteContentBackward'});
      } else if (event.inputType === 'historyUndo' || event.inputType === 'historyRedo') {
        this.edit({kind: event.inputType === 'historyUndo' ? 'undo' : 'redo'});
      } else if (event.inputType === 'insertText' && event.data && !/[\r\n]/u.test(event.data)) {
        this.edit({kind: 'replace', text: event.data, deleteCount: 0});
      } else {
        this.options.error(new Error(t('viewport.fullEditorInput')));
      }
    });
    this.input.addEventListener('paste', event => {
      if (this.composing) return;
      event.preventDefault();
      const text = event.clipboardData?.getData('text/plain');
      if (text && !/[\r\n]/u.test(text)) this.edit({kind: 'replace', text, deleteCount: 0});
      else this.options.error(new Error(t('viewport.fullEditorInput')));
    });
    this.input.addEventListener('keydown', event => {
      if (event.isComposing || this.composing) return;
      const key = event.key.toLowerCase();
      if ((event.ctrlKey || event.metaKey) && (key === 'z' || key === 'y')) {
        event.preventDefault();
        this.edit({kind: event.shiftKey || key === 'y' ? 'redo' : 'undo'});
      } else if (event.key === 'PageDown' || event.key === 'PageUp') {
        event.preventDefault();
        this.goTo(Math.max(0, this.firstVisible + (event.key === 'PageDown' ? 1 : -1)), true);
      } else if (!event.shiftKey && !event.ctrlKey && !event.metaKey
          && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) {
        event.preventDefault();
        this.edit({ kind: 'move', to: event.key === 'ArrowLeft' ? 'left' : 'right' });
      } else if (event.key === 'Delete' || event.key === 'Backspace') {
        event.preventDefault();
        this.edit({kind: 'replace', deleteCount: 1, text: '', backward: event.key === 'Backspace'});
      }
    });
  }

  async open(bytes: Uint8Array, fileName: string): Promise<'hwp' | 'hwpx'> {
    const frame = await this.session.open(bytes, fileName);
    if (!frame.sourceFormat) throw new Error('문서 원본 형식을 확인할 수 없습니다.');
    await this.show(frame);
    return frame.sourceFormat;
  }

  goTo(index: number, scroll = false): void {
    if (index < 0 || !Number.isSafeInteger(index)) return;
    this.flushPendingEdits();
    this.viewRequest = index;
    const id = ++this.requestNumber;
    void this.session.view(index, this.retainedAck(index)).then(async frame => {
      if (this.closed || this.requestNumber !== id) {
        for (const page of frame.pages) page.bitmap?.close();
        return;
      }
      await this.show(frame);
      if (scroll) this.pages.get(index)?.element.scrollIntoView({block: 'start'});
    }).catch(reason => {
      if (!this.closed && id === this.requestNumber && !(reason instanceof DOMException && reason.name === 'AbortError')) {
        this.options.error(reason);
      }
    }).finally(() => {
      if (id === this.requestNumber) this.viewRequest = -1;
    });
  }

  edit(command: ViewportEdit): void {
    if (!this.hasAnchor) return;
    if (command.kind !== 'move') this.pendingTextEdits++;
    if (this.pendingEdits && this.pendingEdits.page !== this.currentPage) this.flushPendingEdits();
    // Apply every edit in order, sharing one paint when input has outpaced the worker.
    if (this.inFlightEdits) {
      this.pendingEdits ??= {page: this.currentPage, edits: []};
      this.pendingEdits.edits.push(command);
      if (this.pendingEdits.edits.length >= 8) this.flushPendingEdits();
      return;
    }
    this.sendEdits(this.currentPage, [command]);
  }

  private flushPendingEdits(): void {
    const batch = this.pendingEdits;
    this.pendingEdits = undefined;
    if (batch && !this.closed) this.sendEdits(batch.page, batch.edits);
  }

  private isPageVisible(surface: PageSurface | undefined): boolean {
    if (!surface) return false;
    const page = surface.element.getBoundingClientRect();
    const viewport = this.element.getBoundingClientRect();
    return page.top < viewport.bottom && page.bottom > viewport.top;
  }

  /** 같은 revision 쌍의 화면을 실제로 들고 있는 쪽 번호들 — 쪽 단위 재사용 ack(#11232).
   * 기준 쌍은 anchor 쪽(없으면 현재 가시 쪽)의 frame에서 취하고, 축출된 표면은
   * frame이 비어 자연히 제외된다. 낡은 쌍이면 워커가 무시하므로 안전하다. */
  private retainedAck(anchorIndex: number): ViewportPaintAck | undefined {
    const anchor = this.pages.get(anchorIndex)?.frame ?? this.pages.get(this.firstVisible)?.frame;
    if (!anchor) return undefined;
    const pageIndexes: number[] = [];
    for (const [index, surface] of this.pages) {
      if (surface.image && surface.frame
        && surface.frame.revision === anchor.revision
        && surface.frame.layoutRevision === anchor.layoutRevision) pageIndexes.push(index);
    }
    if (!pageIndexes.length) return undefined;
    return { revision: anchor.revision, layoutRevision: anchor.layoutRevision, pageIndexes };
  }

  private sendEdits(pageIndex: number, edits: ViewportEdit[]): void {
    const retained = this.retainedAck(pageIndex);
    const nextVisible = this.isPageVisible(this.pages.get(pageIndex + 1));
    const response = this.session.edit(pageIndex, edits, retained, nextVisible);
    this.inFlightEdits++;
    void response.catch(() => {});
    this.frameQueue = this.frameQueue.then(async () => {
      const frame = await response;
      if (this.closed) {
        for (const page of frame.pages) page.bitmap?.close();
        return;
      }
      const errors = frame.editErrors ?? [];
      const accepted = edits.filter((_, index) => !errors.some(error => error.index === index));
      if (accepted.some(edit => edit.kind !== 'move' && (edit.kind !== 'composition' || edit.phase === 'commit'))) this.options.changed();
      await this.show(frame);
      if (errors.length) this.options.error(new Error(errors[0].message));
      const command = accepted.at(-1);
      if (!command) return;
      const anchor = frame.compositionStart?.caret;
      const caret = frame.cursor?.caret;
      if (command.kind === 'composition' && command.phase === 'update' && anchor && caret
        && anchor.pageIndex === caret.pageIndex && Math.abs(anchor.y - caret.y) < caret.height) {
        Object.assign(this.preedit.style, {
          left: Math.min(anchor.x, caret.x) + 'px', top: (caret.y + caret.height) + 'px',
          width: Math.abs(caret.x - anchor.x) + 'px',
        });
        const page = this.pages.get(caret.pageIndex);
        if (page && this.preedit.parentElement !== page.element) page.element.append(this.preedit);
        this.preedit.hidden = false;
      } else {
        this.preedit.hidden = true;
      }
    }).catch(this.options.error).finally(() => {
      this.inFlightEdits--;
      this.pendingTextEdits -= edits.filter(edit => edit.kind !== 'move').length;
      if (this.inFlightEdits) return;
      this.flushPendingEdits();
      if (this.closed || this.inFlightEdits || this.viewRequest !== -1) return;

      // Scrolling can expose a cached next page before the edit publishes its new revision.
      const following = this.pages.get(pageIndex + 1);
      if (following?.frame?.layoutRevision !== this.displayedLayoutRevision && this.isPageVisible(following)) {
        this.goTo(pageIndex);
      }
    });
  }

  close(): void {
    this.closed = true;
    this.observer.disconnect();
    this.resizeObserver.disconnect();
    this.pageText.clear();
    if (this.slotTimer) cancelAnimationFrame(this.slotTimer);
    this.session.close();
    for (const page of this.pages.values()) if (page.url) URL.revokeObjectURL(page.url);
    this.element.remove();
  }

  private progress(progress: ViewportProgress): void {
    if (this.closed) return;
    this.lastProgress = progress;
    this.options.progress(progress);
    this.showPageText();
    this.extendScrollRange();
  }

  /** Reserve scroll space as pages become known. Only visible sheets get a renderer surface. */
  private extendScrollRange(): void {
    if (this.slotTimer || this.closed || !this.lastProgress || this.scrollSlots >= this.lastProgress.readyPages) return;
    this.slotTimer = requestAnimationFrame(() => {
      this.slotTimer = 0;
      const first = this.pages.get(0)?.element;
      if (this.closed || !first || !this.lastProgress) return;
      const width = parseFloat(first.style.width);
      const height = parseFloat(first.style.height);
      const end = Math.min(this.lastProgress.readyPages, this.scrollSlots + 32);
      while (this.scrollSlots < end) this.surface(this.scrollSlots++, width, height);
      this.extendScrollRange();
    });
  }

  private surface(page: number, width: number, height: number): PageSurface {
    const cached = this.pages.get(page);
    if (cached) return cached;
    const element = document.createElement('div');
    element.className = 'viewport-document-page';
    element.dataset.pageIndex = String(page);
    element.style.width = width + 'px';
    element.style.height = height + 'px';
    const surface: PageSurface = {element};
    this.pages.set(page, surface);
    let successor: Element = this.sentinel;
    const last = this.sentinel.previousElementSibling;
    if (last instanceof HTMLElement && Number(last.dataset.pageIndex) > page) {
      successor = this.pages.get(page + 1)?.element
        ?? Array.from(this.element.querySelectorAll<HTMLElement>('[data-page-index]'))
          .find(other => Number(other.dataset.pageIndex) > page) ?? this.sentinel;
    }
    this.element.insertBefore(element, successor);
    this.observer.observe(element);
    return surface;
  }

  private async show(frame: ViewportFrame): Promise<void> {
    if (this.closed || !frame.pages.length || this.displayedLayoutRevision > frame.layoutRevision) {
      for (const page of frame.pages) page.bitmap?.close();
      return;
    }
    const display = await Promise.allSettled(frame.pages.map(async ({info, svg, bitmap}) => {
      const surface = this.surface(info.pageIndex, info.width, info.height);
      let image: HTMLCanvasElement | HTMLImageElement | undefined;
      let url: string | undefined;
      if (bitmap) {
        try {
          image = surface.image instanceof HTMLCanvasElement ? surface.image : document.createElement('canvas');
          if (image.width !== bitmap.width) image.width = bitmap.width;
          if (image.height !== bitmap.height) image.height = bitmap.height;
          const ctx = image.getContext('bitmaprenderer');
          if (ctx) ctx.transferFromImageBitmap(bitmap);
          else {
            const fallback = image.getContext('2d');
            if (!fallback) throw new Error('쪽 화면을 그릴 수 없습니다.');
            fallback.clearRect(0, 0, image.width, image.height);
            fallback.drawImage(bitmap, 0, 0);
          }
        } finally { bitmap.close(); }
      } else if (svg !== undefined && svg !== surface.svg) {
        url = URL.createObjectURL(new Blob([svg], {type: 'image/svg+xml'}));
        image = new Image();
        // 쪽 이름과 글은 pageText가 전달한다.
        image.alt = '';
        image.draggable = false;
        image.src = url;
        try { await image.decode(); }
        catch (reason) { URL.revokeObjectURL(url); throw reason; }
      }
      return {surface, info, svg, image, url};
    }));
    const failed = display.find(result => result.status === 'rejected');
    for (const result of display) {
      if (result.status !== 'fulfilled') continue;
      const {surface, info, svg, image, url} = result.value;
      if (failed || this.closed || (surface.frame && surface.frame.layoutRevision > frame.layoutRevision)) {
        if (url) URL.revokeObjectURL(url);
        continue;
      }
      surface.element.style.width = info.width + 'px';
      surface.element.style.height = info.height + 'px';
      if (image) {
        if (!surface.image) surface.element.prepend(image);
        else if (surface.image !== image) surface.image.replaceWith(image);
        if (surface.url) URL.revokeObjectURL(surface.url);
        Object.assign(surface, {image, url, svg});
        this.painted.add(info.pageIndex);
      }
      surface.element.dataset.revision = String(frame.revision);
      surface.frame = frame;
    }
    if (failed?.status === 'rejected') throw failed.reason;
    if (this.closed) return;
    if (this.displayedLayoutRevision > frame.layoutRevision) return;
    this.displayedLayoutRevision = frame.layoutRevision;
    this.progress(frame.progress);
    const lastPage = frame.pages[frame.pages.length - 1].info;
    const next = lastPage.pageIndex + 1;
    if (!frame.progress.complete || next < frame.progress.readyPages) {
      this.surface(next, lastPage.width, lastPage.height);
    }
    if (frame.progress.complete && this.sentinel.previousElementSibling instanceof HTMLElement
      && Number(this.sentinel.previousElementSibling.dataset.pageIndex) >= frame.progress.readyPages) {
      this.scrollSlots = Math.min(this.scrollSlots, frame.progress.readyPages);
      for (const [index, surface] of this.pages) {
        if (index < frame.progress.readyPages) continue;
        this.observer.unobserve(surface.element);
        if (surface.url) URL.revokeObjectURL(surface.url);
        surface.element.remove();
        this.pages.delete(index);
        this.painted.delete(index);
      }
    }
    if (frame.cursor) this.placeCursor(frame.cursor);
    for (const index of this.painted) {
      const surface = this.pages.get(index)!;
      if (Math.abs(index - this.firstVisible) <= 3 || index === this.currentPage || !surface.image) continue;
      if (surface.url) URL.revokeObjectURL(surface.url);
      surface.image.remove();
      this.painted.delete(index);
      Object.assign(surface, {image: undefined, url: undefined, svg: undefined, frame: undefined});
    }
    const revision = frame.revision + ':' + frame.layoutRevision;
    if (revision !== this.textRevision) {
      this.textRevision = revision;
      this.pageText.invalidate();
    }
    this.showPageText();
  }

  /**
   * 화면에 그린 쪽만 보고 있는 쪽부터 읽는다. 쪽 끝을 정하려면 다음 쪽 조판이 필요하므로,
   * 미리 그린 이웃 쪽은 그 조판이 이미 끝났을 때만 읽어 조판을 앞당기지 않는다.
   */
  private showPageText(): void {
    const distance = (page: number) => Math.abs(page - this.firstVisible);
    const settled = (page: number) => page === this.firstVisible
      || this.lastProgress?.complete || page + 1 < (this.lastProgress?.readyPages ?? 0);
    this.pageText.show([...this.painted].filter(settled).sort((a, b) => distance(a) - distance(b) || a - b));
  }

  private placePageText(page: number): PageTextPlacement | null {
    const element = this.pages.get(page)?.element;
    if (!element) return null;
    return {
      left: element.offsetLeft + 'px', top: element.offsetTop + 'px',
      width: parseFloat(element.style.width), height: parseFloat(element.style.height), scale: 1,
    };
  }

  /** 조합 중에 입력 요소를 바꾸면 조합이 끊긴다. 끝난 뒤의 화면 갱신이 다시 비춘다. */
  private mirrorCursor(): void {
    if (this.composing || !this.textMirror) return;
    const at = this.cursorPosition?.charOffset;
    this.textMirror.show(at === undefined ? null : { text: this.cursorText, anchor: at, focus: at });
  }

  private click(event: PointerEvent): void {
    const element = (event.target as Element).closest<HTMLElement>('[data-page-index]');
    if (!element || event.button !== 0) return;
    const pageIndex = Number(element.dataset.pageIndex);
    const frame = this.pages.get(pageIndex)?.frame;
    if (!frame) return;
    // The IME textarea remains focused across canvas clicks. End its native session
    // at the old anchor so the next composition starts at the new caret.
    if (this.composing) {
      this.input.blur();
      this.finishComposition();
    }
    this.flushPendingEdits();
    const bounds = element.getBoundingClientRect();
    event.preventDefault();
    this.input.focus({preventScroll:true});
    this.currentPage = pageIndex;
    this.hasAnchor = true;
    const click = ++this.clickNumber;
    void this.session.hitTest(frame, pageIndex, event.clientX - bounds.left, event.clientY - bounds.top)
      .then(cursor => { if (!this.closed && click === this.clickNumber) this.placeCursor(cursor); })
      .catch(error => {
        if (click !== this.clickNumber) return;
        this.hasAnchor = false;
        this.position = undefined;
        this.caret.hidden = true;
        this.mirrorCursor();
        this.options.error(error);
      });
  }

  private placeCursor(cursor: ViewportCursor): void {
    const {caret} = cursor;
    const page = this.pages.get(caret.pageIndex);
    if (!page) return;
    this.position = cursor.position;
    this.cursorText = cursor.text;
    this.currentPage = caret.pageIndex;
    this.caret.style.left = caret.x + 'px';
    this.caret.style.top = caret.y + 'px';
    this.caret.style.height = caret.height + 'px';
    this.caret.hidden = false;
    if (this.caret.parentElement !== page.element) page.element.append(this.caret);
    const bounds = page.element.getBoundingClientRect();
    this.input.style.left = bounds.left + caret.x + 'px';
    this.input.style.top = bounds.top + caret.y + 'px';
    this.mirrorCursor();
  }

  finishComposition(text = this.compositionText): void {
    if (!this.composing) return;
    this.composing = false;
    this.compositionText = '';
    this.edit({kind: 'composition', phase: text ? 'commit' : 'cancel', text});
    if (this.textMirror) this.textMirror.setTypedText('');
    else this.input.value = '';
  }

  get hasPendingTextEdits(): boolean { return this.composing || this.pendingTextEdits > 0; }

  flushInput(): Promise<void> {
    this.flushPendingEdits();
    return this.frameQueue;
  }

  get progressState(): ViewportProgress | undefined { return this.lastProgress; }
}
