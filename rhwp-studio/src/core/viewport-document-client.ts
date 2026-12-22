import { decodeViewportHostImage } from './viewport-document-images.ts';
import type { PageText } from './page-text';
import type { ViewportHelperCount } from './viewport-font-preparation';
import type { DocumentExportArtifact } from './export-content-loss';
import type {
  ViewportCommand, ViewportCursor, ViewportEdit, ViewportFrame, ViewportProgress,
  ViewportRequest, ViewportResponse, ViewportResult, ViewportRendering, ViewportReplacement, ViewportFont, ViewportFontReply, ViewportImageReply,
} from './viewport-document-protocol';
export type { ViewportFont, ViewportRendering, ViewportCursor, ViewportEdit, ViewportFrame, ViewportPosition, ViewportProgress } from './viewport-document-protocol';

interface RequestListener {
  resolve: (value: ViewportResult) => void;
  reject: (error: Error) => void;
}

/** One worker and one ordered command stream per open document. */
export class ViewportDocumentClient {
  private readonly worker: Worker;
  private readonly pending = new Map<number, RequestListener>();
  private nextId = 1;
  private opening = false;
  private readonly rendering: ViewportRendering;
  private readonly fonts?: (families: string[], signal: AbortSignal) => Promise<ViewportFont[]>;
  private readonly resources = new Map<string, AbortController>();
  private readonly scale: number;
  private readonly helperCount: ViewportHelperCount;
  private readonly onFailure?: (error: Error) => void;
  private closed = false;

  constructor(
    onProgress?: (progress: ViewportProgress, revision: number, layoutRevision: number) => void,
    createWorker = () => new Worker(new URL('./viewport-document.worker.ts', import.meta.url), { type: 'module' }),
    onFailure?: (error: Error) => void,
    options: {
      rendering?: ViewportRendering; scale?: number; helperCount?: ViewportHelperCount;
      fonts?: (families: string[], signal: AbortSignal) => Promise<ViewportFont[]>;
    } = {},
  ) {
    this.helperCount = options.helperCount ?? 0;
    this.fonts = options.fonts;
    this.rendering = options.rendering ?? 'canvas2d';
    this.scale = options.scale ?? globalThis.devicePixelRatio ?? 1;
    this.onFailure = onFailure;
    this.worker = createWorker();
    this.worker.onmessage = ({ data }: MessageEvent<ViewportResponse>) => {
      if ('id' in data && data.ok && data.result && 'pages' in data.result && !this.pending.has(data.id)) {
        for (const page of data.result.pages) page.bitmap?.close();
      }
      if (this.closed) return;
      if ('cancelResource' in data) {
        const key = data.cancelResource + data.resourceId;
        this.resources.get(key)?.abort();
        this.resources.delete(key);
        return;
      }
      if ('imageRequest' in data) {
        void this.supplyImage(data);
        return;
      }
      if ('fontRequest' in data) {
        void this.supplyFonts(data.fontRequest, data.families);
        return;
      }
      if ('progress' in data) {
        onProgress?.(data.progress, data.revision, data.layoutRevision);
        return;
      }
      if ('failure' in data) {
        this.terminate(new Error(data.failure), true);
        return;
      }
      const listener = this.pending.get(data.id);
      if (!listener) return;
      this.pending.delete(data.id);
      if (data.ok) listener.resolve(data.result);
      else listener.reject(data.aborted ? new DOMException(data.error, 'AbortError') : new Error(data.error));
    };
    this.worker.onerror = event => this.terminate(new Error(event.message || '문서 워커가 중단되었습니다.'), true);
    this.worker.onmessageerror = () => this.terminate(new Error('문서 워커의 응답을 읽을 수 없습니다.'), true);
  }

  open(bytes: Uint8Array, fileName: string): Promise<ViewportFrame> {
    if (this.opening) return Promise.reject(new Error('문서가 이미 열려 있습니다.'));
    this.opening = true;
    // Callers can retain these bytes for a failed open or the conventional editor.
    const owned = bytes.slice();
    return this.request<ViewportFrame>({
      type: 'open', bytes: owned, fileName, rendering: this.rendering, scale: this.scale, supplyFonts: !!this.fonts, helperCount: this.helperCount,
    }, [owned.buffer]);
  }

  view(pageIndex: number): Promise<ViewportFrame> {
    return this.request({ type: 'view', pageIndex });
  }

  /** 화면 읽기용 쪽 글. 편집이나 쪽 이동이 뒤따르면 AbortError로 거절된다. */
  pageText(pageIndex: number): Promise<PageText> {
    return this.request({ type: 'text', pageIndex });
  }

  hitTest(frame: ViewportFrame, pageIndex: number, x: number, y: number): Promise<ViewportCursor> {
    const published = frame.pages.some(page => page.info.pageIndex === pageIndex);
    return this.request({
      type: 'hit', pageIndex, x, y, published,
      revision: frame.revision, layoutRevision: frame.layoutRevision,
    });
  }

  edit(pageIndex: number, edit: ViewportEdit | ViewportEdit[], displayed?: ViewportFrame, includeNext = true): Promise<ViewportFrame> {
    const retained = displayed && {
      revision: displayed.revision,
      layoutRevision: displayed.layoutRevision,
      pageIndexes: displayed.pages.map(page => page.info.pageIndex),
    };
    return this.request({ type: 'edit', pageIndex, edits: Array.isArray(edit) ? edit : [edit], retained, includeNext });
  }

  saveWithReport(format: 'hwp' | 'hwpx'): Promise<DocumentExportArtifact> {
    return this.request({ type: 'save', format });
  }

  async save(format: 'hwp' | 'hwpx'): Promise<Uint8Array> {
    const { bytes, contentLoss } = await this.saveWithReport(format);
    if (contentLoss.count) throw new Error('이 문서에는 전체 편집기에서 확인해야 하는 저장 변환 항목이 있습니다.');
    return bytes;
  }

  appliedEdits(): Promise<ViewportReplacement[]> {
    return this.request({ type: 'appliedEdits' });
  }

  finish(): Promise<ViewportProgress> {
    return this.request({ type: 'finish' });
  }

  async setBackgroundEnabled(enabled: boolean): Promise<void> {
    await this.request({ type: 'background', enabled });
  }

  close(): void {
    this.terminate(new DOMException('문서가 닫혔습니다.', 'AbortError'), false);
  }

  private terminate(error: Error, failed: boolean): void {
    if (this.closed) return;
    this.closed = true;
    for (const resource of this.resources.values()) resource.abort();
    this.resources.clear();
    this.worker.terminate();
    for (const listener of this.pending.values()) listener.reject(error);
    this.pending.clear();
    if (failed) this.onFailure?.(error);
  }

  private async supplyImage(request: Extract<ViewportResponse, { imageRequest: number }>): Promise<void> {
    const { imageRequest, bytes, mime } = request;
    const key = 'image' + imageRequest;
    const resource = new AbortController();
    this.resources.set(key, resource);
    let bitmap: ImageBitmap | undefined;
    try {
      bitmap = await decodeViewportHostImage(mime, bytes, request.placement, resource.signal);
      if (resource.signal.aborted) return;
      this.worker.postMessage({ imageRequest, bitmap } satisfies ViewportImageReply, [bitmap]);
    } catch (error) {
      if (!resource.signal.aborted) this.worker.postMessage({
        imageRequest, error: error instanceof Error ? error.message : String(error),
      } satisfies ViewportImageReply);
    } finally { bitmap?.close(); this.resources.delete(key); }
  }

  private async supplyFonts(fontRequest: number, families: string[]): Promise<void> {
    const key = 'font' + fontRequest;
    const resource = new AbortController();
    this.resources.set(key, resource);
    try {
      const fonts = await this.fonts!(families, resource.signal);
      if (resource.signal.aborted) return;
      // The host may cache its licensed bytes. Transfer our copies, including aliases, once.
      const owned = new Map<ArrayBuffer, ArrayBuffer>();
      const files = fonts.map(({ family, bytes, postscriptName }) => {
        let copy = owned.get(bytes);
        if (!copy) { copy = bytes.slice(0); owned.set(bytes, copy); }
        return { family, bytes: copy, postscriptName };
      });
      const reply: ViewportFontReply = { fontRequest, fonts: files };
      this.worker.postMessage(reply, [...owned.values()]);
    } catch (error) {
      if (resource.signal.aborted) return;
      const reply: ViewportFontReply = { fontRequest, error: error instanceof Error ? error.message : String(error) };
      this.worker.postMessage(reply);
    } finally { this.resources.delete(key); }
  }

  private request<T extends ViewportResult>(command: ViewportCommand, transfers: Transferable[] = []): Promise<T> {
    if (this.closed) return Promise.reject(new DOMException('문서가 닫혔습니다.', 'AbortError'));
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve: value => resolve(value as T), reject });
      try {
        const request: ViewportRequest = { id, command };
        this.worker.postMessage(request, transfers);
      } catch (error) {
        this.pending.delete(id);
        reject(error);
      }
    });
  }
}
