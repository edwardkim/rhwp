import { runReportedExport } from './export-content-loss';
import init, { HwpDocument } from '@wasm/rhwp.js';
import { ViewportFontPreparation } from './viewport-font-preparation';
import { ViewportDocumentImages, type ViewportImagePlacement } from './viewport-document-images';
import { installViewportFontFace, ViewportDocumentFonts } from './viewport-document-fonts';
import { ViewportDocumentOwner, type ViewportWasmDocument } from './viewport-document-owner';
import type { ViewportCommand, ViewportRequest, ViewportResponse, ViewportResult, ViewportFont, ViewportFontReply, ViewportImageReply, ViewportPaintAck } from './viewport-document-protocol';

const scope = self as unknown as {
  fonts: FontFaceSet;
  onmessage: ((event: MessageEvent<ViewportRequest | ViewportFontReply | ViewportImageReply>) => void) | null;
  postMessage(message: ViewportResponse, transfer?: Transferable[]): void;
};
let owner: ViewportDocumentOwner | undefined;
let background = true;
let backgroundTimer: ReturnType<typeof setTimeout> | undefined;
let serial: Promise<void> = Promise.resolve();
let foreground = 0;
let viewGeneration = 0;
let activeView: AbortController | undefined;
let fonts: ViewportDocumentFonts | undefined;
let images: ViewportDocumentImages | undefined;
let nextImageRequest = 0;
let waitingImage: { id: number; resolve: (bitmap: ImageBitmap) => void; reject: (error: Error) => void } | undefined;

function requestVector(mime: string, bytes: Uint8Array, placement: ViewportImagePlacement): Promise<ImageBitmap> {
  return new Promise((resolve, reject) => {
    const id = ++nextImageRequest;
    waitingImage = { id, resolve, reject };
    const owned = bytes as Uint8Array<ArrayBuffer>; // wasm-bindgen supplied a new Uint8Array.
    scope.postMessage({ imageRequest: id, mime, bytes: owned, placement }, [owned.buffer]);
  });
}

let nextFontRequest = 0;
let waitingFonts: { id: number; resolve: (fonts: ViewportFont[]) => void; reject: (error: Error) => void } | undefined;

function requestFonts(families: string[]): Promise<ViewportFont[]> {
  return new Promise((resolve, reject) => {
    const id = ++nextFontRequest;
    waitingFonts = { id, resolve, reject };
    scope.postMessage({ fontRequest: id, families });
  });
}

function documentOwner(): ViewportDocumentOwner {
  if (!owner) throw new Error('열린 문서가 없습니다.');
  return owner;
}

function scheduleBackground(): void {
  const doc = owner;
  if (!doc || !background || foreground || backgroundTimer !== undefined || doc.progress.complete) return;
  backgroundTimer = setTimeout(() => {
    backgroundTimer = undefined;
    if (!background || foreground || owner !== doc) return;
    try {
      const previousCount = doc.progress.readyPages;
      doc.advanceSlice(previousCount);
      if (doc.progress.complete || doc.progress.readyPages !== previousCount) {
        scope.postMessage({ progress: doc.progress, revision: doc.revision, layoutRevision: doc.layoutRevision });
      }
      scheduleBackground();
    } catch (error) {
      scope.postMessage({ failure: error instanceof Error ? error.message : String(error) });
    }
  }, 32);
}

async function advanceThrough(doc: ViewportDocumentOwner, through: number, view?: number): Promise<void> {
  while (!doc.progress.complete && doc.progress.readyPages <= through) {
    if (view !== undefined && view !== viewGeneration) throw new DOMException('다른 쪽 요청으로 대체되었습니다.', 'AbortError');
    doc.advanceSlice(through);
    if (!doc.progress.complete && doc.progress.readyPages <= through) {
      // Let worker messages supersede a distant page request while it is advancing.
      await new Promise<void>(resolve => setTimeout(resolve, 0));
    }
  }
}

async function publish(pageIndex: number, includeNext: boolean, view?: number, retained?: ViewportPaintAck, signal?: AbortSignal) {
  const doc = documentOwner();
  await advanceThrough(doc, includeNext ? pageIndex + 1 : pageIndex, view);
  if (!doc.canReuse(pageIndex, includeNext, retained)) {
    await fonts?.prepare(doc.doc, pageIndex, doc.pageEnd(pageIndex, includeNext), signal);
  }
  if (view !== undefined && view !== viewGeneration) throw new DOMException('다른 쪽 요청으로 대체되었습니다.', 'AbortError');
  const paint = () => {
    if (view !== undefined && view !== viewGeneration) throw new DOMException('다른 쪽 요청으로 대체되었습니다.', 'AbortError');
    return doc.frame(pageIndex, includeNext, retained);
  };
  return images ? images.paint(paint, signal) : paint();
}

async function dispatch(command: ViewportCommand, view: number): Promise<ViewportResult> {
  if (command.type === 'open') {
    if (owner) throw new Error('문서가 이미 열려 있습니다.');
    await init();
    const factory = HwpDocument as unknown as {
      openForViewport(bytes: Uint8Array): ViewportWasmDocument;
    };
    const doc = factory.openForViewport(command.bytes);
    const preparation = new ViewportFontPreparation(command.helperCount ?? 0);
    try {
      doc.setFileName(command.fileName);
      if (command.supplyFonts) {
        fonts = new ViewportDocumentFonts(
          async (names, signal) => preparation.prepare(await requestFonts(names), signal),
          (font, signal) => installViewportFontFace(font, scope.fonts, signal),
        );
      }
      if (command.rendering !== 'svg') {
        images = new ViewportDocumentImages((key, canvas) => doc.supplyViewportImage(key, canvas), requestVector);
      }
      let canvas: OffscreenCanvas | undefined;
      owner = new ViewportDocumentOwner(doc, pageIndex => {
        if (command.rendering === 'svg') return { svg: doc.renderPageSvg(pageIndex) };
        canvas ??= new OffscreenCanvas(1, 1);
        doc.renderViewportPageToCanvas(pageIndex, canvas, command.scale);
        return { bitmap: canvas.transferToImageBitmap() };
      });
      const frame = await publish(0, false);
      frame.sourceFormat = doc.getSourceFormat() === 'hwpx' ? 'hwpx' : 'hwp';
      return frame;
    } catch (error) {
      owner = undefined;
      fonts = undefined;
      images?.close();
      images = undefined;
      preparation.close();
      doc.free();
      throw error;
    }
  }
  if (command.type === 'background') {
    background = command.enabled;
    return;
  }
  const doc = documentOwner();
  switch (command.type) {
    case 'view': {
      if (view !== viewGeneration) throw new DOMException('다른 쪽 요청으로 대체되었습니다.', 'AbortError');
      const controller = new AbortController();
      activeView = controller;
      let interrupt: (() => void) | undefined;
      try {
        const aborted = new Promise<never>((_, reject) => {
          interrupt = () => reject(controller.signal.reason);
          controller.signal.addEventListener('abort', interrupt, { once: true });
        });
        // FontFace.load, helper preparation, or image conversion may still be running.
        // They check this view's signal before registering resources or painting again.
        return await Promise.race([publish(command.pageIndex, true, view, command.retained, controller.signal), aborted]);
      } finally {
        if (interrupt) controller.signal.removeEventListener('abort', interrupt);
        activeView = undefined;
      }
    }
    case 'text': {
      const { readyPages, complete } = doc.progress;
      await advanceThrough(doc, command.pageIndex + 1, view);
      if (view !== viewGeneration) throw new DOMException('다른 요청으로 대체되었습니다.', 'AbortError');
      if (doc.progress.readyPages !== readyPages || doc.progress.complete !== complete) {
        scope.postMessage({ progress: doc.progress, revision: doc.revision, layoutRevision: doc.layoutRevision });
      }
      return doc.pageText(command.pageIndex);
    }
    case 'hit': {
      const cursor = doc.hitTest(command.pageIndex, command.x, command.y, command.revision, command.layoutRevision, command.published);
      doc.doc.setViewportEditingPage(command.pageIndex);
      return cursor;
    }
    case 'edit': {
      doc.doc.setViewportEditingPage(command.pageIndex);
      if (command.edits.length === 1) {
        doc.edit(command.edits[0]);
        return publish(command.pageIndex, command.includeNext !== false, undefined, command.retained);
      }
      // Each replacement still goes through the owner, including history and composition.
      // Paint the latest state once when UI input has accumulated during a previous frame.
      const errors: { index: number; message: string }[] = [];
      for (const [index, edit] of command.edits.entries()) {
        try { doc.edit(edit); }
        catch (error) { errors.push({index, message: error instanceof Error ? error.message : String(error)}); }
      }
      const frame = await publish(command.pageIndex, command.includeNext !== false, undefined, command.retained);
      if (errors.length) frame.editErrors = errors;
      return frame;
    }
    case 'save': return runReportedExport(() => command.format === 'hwpx'
      ? doc.doc.exportHwpxWithReport() : doc.doc.exportHwpWithReport());
    case 'appliedEdits': return doc.appliedEdits();
    case 'finish': return doc.finish();
  }
}

scope.onmessage = ({ data }) => {
  // The active command can be awaiting the host's font permissions and bytes.
  // Process that reply outside the ordered document-command queue.
  if ('imageRequest' in data) {
    const pending = waitingImage;
    if (!pending || pending.id !== data.imageRequest) {
      if ('bitmap' in data) data.bitmap.close();
      return;
    }
    waitingImage = undefined;
    if ('bitmap' in data) pending.resolve(data.bitmap);
    else pending.reject(new Error(data.error));
    return;
  }
  if ('fontRequest' in data) {
    const pending = waitingFonts;
    if (!pending || pending.id !== data.fontRequest) return;
    waitingFonts = undefined;
    if ('fonts' in data) pending.resolve(data.fonts);
    else pending.reject(new Error(data.error));
    return;
  }
  const { id, command } = data;
  // 글 조회는 화면을 바꾸지 않으므로 진행 중인 쪽 요청을 밀어내지 않는다.
  if (command.type !== 'background' && command.type !== 'open' && command.type !== 'text') {
    viewGeneration++;
    if (activeView) {
      const error = new DOMException('다른 쪽 요청으로 대체되었습니다.', 'AbortError');
      activeView.abort(error);
      if (waitingFonts) {
        scope.postMessage({ cancelResource: 'font', resourceId: waitingFonts.id });
        waitingFonts.reject(error);
        waitingFonts = undefined;
      }
      if (waitingImage) {
        scope.postMessage({ cancelResource: 'image', resourceId: waitingImage.id });
        waitingImage.reject(error);
        waitingImage = undefined;
      }
    }
  }
  const generation = viewGeneration;
  foreground++;
  if (backgroundTimer !== undefined) {
    clearTimeout(backgroundTimer);
    backgroundTimer = undefined;
  }
  serial = serial.then(async () => {
    try {
      const result = await dispatch(command, generation);
      const transfer: Transferable[] = [];
      if (result && 'bytes' in result) transfer.push(result.bytes.buffer as ArrayBuffer);
      if (result && 'pages' in result) {
        for (const page of result.pages) if (page.bitmap) transfer.push(page.bitmap);
      }
      scope.postMessage({ id, ok: true, result }, transfer);
    } catch (error) {
      scope.postMessage({ id, ok: false, error: error instanceof Error ? error.message : String(error),
        aborted: error instanceof DOMException && error.name === 'AbortError' ? true : undefined });
    } finally {
      foreground--;
      scheduleBackground();
    }
  });
};
