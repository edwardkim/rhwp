import type { WasmDocumentExport } from './export-content-loss';
import { readWholePageText, type PageText } from './page-text.ts';
import type { CursorRect, HitTestResult, PageInfo } from './types';
import type {
  ViewportCursor, ViewportEdit, ViewportFrame, ViewportPosition, ViewportProgress, ViewportReplacement, ViewportPagePaint, ViewportPaintAck,
} from './viewport-document-protocol';

/** Only the worker owns this handle. A published page is safe to render and hit-test. */
export interface ViewportWasmDocument {
  free(): void;
  setFileName(name: string): void;
  getSourceFormat(): string;
  setViewportEditingPage(pageIndex: number): void;
  advanceViewportLayout(throughPageIndex: number, paragraphBudget: number): string;
  finishViewportLayout(): void;
  getPageInfo(page: number): string;
  getViewportPageFontFamilies(page: number): string;
  supplyViewportImage(key: string, canvas?: OffscreenCanvas): void;
  renderPageSvg(page: number): string;
  renderViewportPageToCanvas(page: number, canvas: OffscreenCanvas, scale: number): void;
  getCursorRect(section: number, paragraph: number, offset: number): string;
  hitTest(page: number, x: number, y: number): string;
  getPageTextRanges(page: number, nodeOffset: number): string;
  getCaretParagraphText(section: number, paragraph: number, path: string): string;
  getParagraphLength(section: number, paragraph: number): number;
  logicalToTextOffset(section: number, paragraph: number, offset: number): number;
  replaceText(section: number, paragraph: number, offset: number, length: number, text: string): string;
  captureDeleteRange(section: number, first: number, last: number): number;
  restoreDeleteFragment(id: number): string;
  discardDeleteFragment(id: number): void;
  snapshotCapacity(): number;
  exportHwpWithReport(): WasmDocumentExport;
  exportHwpxWithReport(): WasmDocumentExport;
}

interface HistoryEntry {
  fragment: number;
  restoreTo: ViewportPosition;
  returnTo: ViewportPosition;
}
interface Composition {
  edits: ViewportReplacement[];
  anchor: ViewportPosition;
  fragment: number;
  text: string;
}

function scalarCount(text: string): number {
  return Array.from(text).length;
}

function checkPageIndex(index: number): void {
  if (!Number.isSafeInteger(index) || index < 0 || index >= 0xffffffff) {
    throw new Error('잘못된 쪽 번호입니다.');
  }
}

export class ViewportDocumentOwner {
  progress: ViewportProgress = { readyPages: 0, complete: false, sectionIndex: 0, nextParagraph: 0, composedParagraphs: 0 };
  revision = 0;
  layoutRevision = 0;
  private position?: ViewportPosition;
  private composition?: Composition;
  // The full editor can reopen the original bytes and replay just the surviving changes.
  // A format conversion here could otherwise lose an unrelated object before printing.
  private readonly committedEdits: ViewportReplacement[][] = [];
  private appliedCount = 0;
  private readonly undo: HistoryEntry[] = [];
  private readonly redo: HistoryEntry[] = [];

  readonly doc: ViewportWasmDocument;

  private readonly paint: (pageIndex: number) => ViewportPagePaint;

  constructor(doc: ViewportWasmDocument, paint: (pageIndex: number) => ViewportPagePaint) {
    this.doc = doc;
    this.paint = paint;
  }

  /** One indivisible engine unit can exceed the slice. Start another only while time remains. */
  advanceSlice(pageIndex: number, now = () => performance.now()): void {
    checkPageIndex(pageIndex);
    const deadline = now() + 6;
    while (!this.progress.complete && this.progress.readyPages <= pageIndex) {
      this.step(pageIndex, 1);
      if (now() >= deadline) break;
    }
  }

  step(pageIndex: number, paragraphBudget = 1): void {
    checkPageIndex(pageIndex);
    const wasComplete = this.progress.complete;
    this.progress = JSON.parse(this.doc.advanceViewportLayout(pageIndex, paragraphBudget));
    // Total-page fields can settle in already displayed pages when the last page is known.
    if (!wasComplete && this.progress.complete) this.layoutRevision++;
  }

  finish(): ViewportProgress {
    this.doc.finishViewportLayout();
    this.step(0);
    return this.progress;
  }

  pageEnd(pageIndex: number, includeNext: boolean): number {
    return Math.min(this.progress.readyPages, pageIndex + (includeNext ? 2 : 1));
  }

  /** 같은 revision 쌍의 retained가 들고 있는 쪽 집합 — 쪽 단위 재사용 판정(#11232).
   * revision(내용)·layoutRevision(조판·총쪽수 확정)이 하나라도 다르면 빈 집합이다. */
  private reusablePages(retained?: ViewportPaintAck): ReadonlySet<number> {
    if (!retained || retained.revision !== this.revision || retained.layoutRevision !== this.layoutRevision) {
      return new Set();
    }
    return new Set(retained.pageIndexes);
  }

  canReuse(pageIndex: number, includeNext: boolean, retained?: ViewportPaintAck): boolean {
    const end = this.pageEnd(pageIndex, includeNext);
    if (end <= pageIndex) return false;
    const reusable = this.reusablePages(retained);
    for (let i = pageIndex; i < end; i++) {
      if (!reusable.has(i)) return false;
    }
    return true;
  }

  frame(pageIndex: number, includeNext: boolean, retained?: ViewportPaintAck): ViewportFrame {
    checkPageIndex(pageIndex);
    if (pageIndex >= this.progress.readyPages) throw new Error('현재 문서에 해당 쪽이 없습니다.');
    const pages: ViewportFrame['pages'] = [];
    const end = this.pageEnd(pageIndex, includeNext);
    const reusable = this.reusablePages(retained);
    // 창 전체가 재사용일 때만 기존 의미의 paintUnchanged를 유지한다.
    let allReused = end > pageIndex;
    try {
      for (let i = pageIndex; i < end; i++) {
        const info: PageInfo = JSON.parse(this.doc.getPageInfo(i));
        const reuse = reusable.has(i);
        allReused &&= reuse;
        pages.push(reuse ? { info } : { info, ...this.paint(i) });
      }
      return {
        revision: this.revision, layoutRevision: this.layoutRevision, paintUnchanged: allReused || undefined,
        progress: this.progress, pages, cursor: this.position && this.cursor(this.position),
        compositionStart: this.composition && this.cursor(this.composition.anchor),
      };
    } catch (error) {
      for (const page of pages) page.bitmap?.close();
      throw error;
    }
  }

  /** 다음 쪽까지 조판된 뒤에 부른다. 그래야 쪽을 넘는 문단의 끝을 정할 수 있다. */
  pageText(pageIndex: number): PageText {
    checkPageIndex(pageIndex);
    if (pageIndex >= this.progress.readyPages) throw new Error('현재 문서에 해당 쪽이 없습니다.');
    return readWholePageText(offset => JSON.parse(this.doc.getPageTextRanges(pageIndex, offset)));
  }

  hitTest(page: number, x: number, y: number, revision: number, layoutRevision: number, published = true): ViewportCursor {
    // A click and its following keyboard events enter the worker as separate messages.
    // An unavailable, stale or non-body destination must revoke the previous caret.
    if (this.composition && this.position) {
      this.record(this.composition.fragment, this.composition.anchor, this.position, this.composition.edits);
      this.composition = undefined;
    }
    this.position = undefined;
    if (!published) throw new Error('화면에 게시한 쪽을 클릭해야 합니다.');
    checkPageIndex(page);
    if (revision !== this.revision || layoutRevision !== this.layoutRevision || page >= this.progress.readyPages) {
      throw new Error('표시된 쪽의 조판이 변경되었습니다.');
    }
    if (!Number.isFinite(x) || !Number.isFinite(y)) throw new Error('잘못된 클릭 위치입니다.');
    const hit: HitTestResult = JSON.parse(this.doc.hitTest(page, x, y));
    if (hit.parentParaIndex !== undefined || hit.cellPath?.length || hit.isTextBox || hit.isField) {
      throw new Error('이 위치는 전체 편집기에서 편집해야 합니다.');
    }
    const position: ViewportPosition = {
      sectionIndex: hit.sectionIndex, paragraphIndex: hit.paragraphIndex, charOffset: hit.charOffset,
    };
    this.checkRange(position, 0);
    const result = this.cursor(position);
    if (result.caret.pageIndex !== page) throw new Error('클릭한 위치의 본문 캐럿을 확인할 수 없습니다.');
    this.position = position;
    return result;
  }

  edit(edit: ViewportEdit): void {
    if (edit.kind === 'undo' || edit.kind === 'redo') {
      if (this.composition) throw new Error('한글 조합을 먼저 마쳐야 합니다.');
      const [from, to] = edit.kind === 'undo' ? [this.undo, this.redo] : [this.redo, this.undo];
      const entry = from.at(-1);
      if (!entry) return;
      const inverse = this.capture(entry.returnTo);
      try {
        this.doc.restoreDeleteFragment(entry.fragment);
      } catch (error) {
        this.doc.discardDeleteFragment(inverse);
        throw error;
      }
      from.pop();
      this.appliedCount += edit.kind === 'undo' ? -1 : 1;
      to.push({ fragment: inverse, restoreTo: entry.returnTo, returnTo: entry.restoreTo });
      this.position = entry.restoreTo;
      this.changed();
      return;
    }

    if (edit.kind === 'move') {
      if (this.composition) throw new Error('한글 조합을 먼저 마쳐야 합니다.');
      const at = this.anchor();
      const end = this.doc.getParagraphLength(at.sectionIndex, at.paragraphIndex);
      const offset = at.charOffset + (edit.to === 'left' ? -1 : 1);
      const next = { ...at, charOffset: Math.min(end, Math.max(0, offset)) };
      this.checkRange(next, 0);
      this.position = next;
      return;
    }
    if (edit.kind === 'composition') {
      this.compose(edit);
      return;
    }
    if (edit.kind !== 'replace') throw new Error('지원하지 않는 편집 명령입니다.');
    if (this.composition) throw new Error('한글 조합을 먼저 마쳐야 합니다.');
    const from = this.anchor(edit.position);
    const at = edit.backward ? { ...from, charOffset: from.charOffset - edit.deleteCount } : from;
    this.checkRange(at, edit.deleteCount);
    if (edit.deleteCount === 0 && !edit.text) return;
    const before = this.capture(at);
    try {
      this.position = this.replace(at, edit.deleteCount, edit.text);
    } catch (error) {
      this.doc.discardDeleteFragment(before);
      throw error;
    }
    this.record(before, from, this.position, [{position: at, deleteCount: edit.deleteCount, text: edit.text}]);
    this.changed();
  }

  private compose(edit: Extract<ViewportEdit, {kind: 'composition'}>): void {
    let current = this.composition;
    if (edit.phase === 'cancel' || (edit.phase === 'commit' && !edit.text)) {
      if (current) {
        this.doc.restoreDeleteFragment(current.fragment);
        this.position = current.anchor;
        this.composition = undefined;
        this.changed();
      }
      return;
    }
    if (!current) {
      const anchor = this.anchor(edit.position);
      this.checkRange(anchor, 0);
      if (!edit.text) return;
      current = { anchor, text: '', fragment: this.capture(anchor), edits: [] };
    }
    try {
      if (current.text !== edit.text) {
        const deleteCount = scalarCount(current.text);
        this.position = this.replace(current.anchor, deleteCount, edit.text);
        current.edits.push({position: current.anchor, deleteCount, text: edit.text});
        current.text = edit.text;
        this.changed();
      }
    } catch (error) {
      if (!this.composition) this.doc.discardDeleteFragment(current.fragment);
      throw error;
    }
    if (edit.phase === 'commit') {
      this.record(current.fragment, current.anchor, this.position!, current.edits);
      this.composition = undefined;
    } else {
      this.composition = current;
    }
  }

  private changed(): void {
    this.revision++;
    this.layoutRevision++;
    // The engine owns the restart point: even an edit on a prior sheet can reflow the tail.
    this.step(0);
  }

  appliedEdits(): ViewportReplacement[] {
    return this.committedEdits.slice(0, this.appliedCount).flat().concat(this.composition?.edits ?? []);
  }

  private record(fragment: number, before: ViewportPosition, after: ViewportPosition, edits: ViewportReplacement[]): void {
    this.committedEdits.length = this.appliedCount;
    this.committedEdits.push(edits);
    this.appliedCount++;
    for (const entry of this.redo) this.doc.discardDeleteFragment(entry.fragment);
    this.redo.length = 0;
    this.undo.push({ fragment, restoreTo: before, returnTo: after });
    if (this.undo.length > this.doc.snapshotCapacity()) {
      this.doc.discardDeleteFragment(this.undo.shift()!.fragment);
    }
  }

  private capture(pos: ViewportPosition): number {
    return this.doc.captureDeleteRange(pos.sectionIndex, pos.paragraphIndex, pos.paragraphIndex);
  }

  private anchor(pos?: ViewportPosition): ViewportPosition {
    const at = pos ?? this.position;
    if (!at) throw new Error('먼저 입력 위치를 지정해야 합니다.');
    return at;
  }

  private checkRange(at: ViewportPosition, length: number): void {
    const { sectionIndex: s, paragraphIndex: p, charOffset: o } = at;
    if (![s,p,o,length].every(v => Number.isSafeInteger(v) && v >= 0)
        || o + length > this.doc.getParagraphLength(s,p)
        || this.doc.logicalToTextOffset(s,p,o) !== o
        || this.doc.logicalToTextOffset(s,p,o + length) !== o + length) {
      throw new Error('이 범위는 전체 편집기에서 편집해야 합니다.');
    }
  }

  private replace(at: ViewportPosition, count: number, text: string): ViewportPosition {
    if (/[\r\n]/u.test(text)) throw new Error('문단을 나누는 입력은 전체 편집기에서 처리해야 합니다.');
    const { sectionIndex: s, paragraphIndex: p, charOffset: o } = at;
    this.checkRange(at, count);
    const result = JSON.parse(this.doc.replaceText(s,p,o,count,text));
    if (!result.ok) throw new Error('본문을 변경할 수 없습니다.');
    return { ...at, charOffset: o + scalarCount(text) };
  }

  private cursor(position: ViewportPosition): ViewportCursor {
    const caret: CursorRect = JSON.parse(this.doc.getCursorRect(position.sectionIndex, position.paragraphIndex, position.charOffset));
    const text = this.doc.getCaretParagraphText(position.sectionIndex, position.paragraphIndex, '');
    return { position, caret, text };
  }
}
