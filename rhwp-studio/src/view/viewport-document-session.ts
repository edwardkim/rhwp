import { AutosaveManager, type AutosaveScheduleSettings } from '../recovery/autosave-manager';
import { fileNameForFormat } from '../command/save-target';
import { loadedPageFontBytes, loadWebFonts, type WebFontLoadOptions } from '../core/font-loader';
import { localFontFaceKey, loadLocalFontBytesFor, loadStoredLocalFonts, resolveLocalFont } from '../core/local-fonts';
import { showUnsavedChangesDialog } from '../ui/unsaved-changes-dialog';
import { ViewportDocumentView } from './viewport-document-view';

interface SessionOptions {
  signal: AbortSignal;
  background: boolean;
  rendering: 'canvas2d' | 'svg';
  schedule: AutosaveScheduleSettings;
  webFonts: WebFontLoadOptions;
  openFull: (bytes: Uint8Array, edited: boolean, command?: 'file:print-to-pdf') => Promise<void>;
}

export interface ViewportDocumentSession {
  confirmReplace(): Promise<boolean>;
  close(): void;
}

export async function openViewportDocument(
  bytes: Uint8Array, fileName: string, options: SessionOptions,
): Promise<ViewportDocumentSession> {
  const dialog = document.createElement('dialog');
  dialog.className = 'viewport-document-dialog';
  dialog.setAttribute('aria-label', fileName);
  const controls = document.createElement('header');
  const status = document.createElement('output');
  const error = document.createElement('output');
  error.setAttribute('role', 'alert');
  const sourceFormat = /\.hwpx$/i.test(fileName) ? 'hwpx' : 'hwp';
  let change = 0;
  let saved = 0;
  let busy = false;
  let active = true;
  const reportError = (reason: unknown) => { error.textContent = reason instanceof Error ? reason.message : String(reason); };
  let storedFonts: ReturnType<typeof loadStoredLocalFonts> | undefined;
  const view = new ViewportDocumentView({
    rendering: options.rendering,
    fonts: async (names, signal) => {
      if (!names.length) return [];
      storedFonts ??= loadStoredLocalFonts();
      await storedFonts;
      signal.throwIfAborted();
      const [localFonts] = await Promise.all([
        loadLocalFontBytesFor(names), loadWebFonts(names, undefined, options.webFonts),
      ]);
      signal.throwIfAborted();
      const faces = loadedPageFontBytes(names);
      for (const family of names) {
        const record = resolveLocalFont(family);
        const bytes = record && localFonts.get(localFontFaceKey(record));
        if (bytes) faces.push({ family, bytes });
      }
      return faces;
    },
    progress: p => { status.textContent = p.complete ? p.readyPages + '쪽' : p.readyPages + '쪽까지 조판'; },
    changed: () => { change++; recovery.schedule('viewport-edit'); },
    error: reportError,
  });
  const recovery = new AutosaveManager({
    exportBytes: () => view.session.save(sourceFormat),
    schedule: options.schedule,
    onStatus: state => { if (state.state === 'error') reportError(state.error); },
  });
  function beforeUnload(event: BeforeUnloadEvent): void {
    if (change !== saved) { event.preventDefault(); event.returnValue = ''; }
  }
  function close(): void {
    if (!active) return;
    active = false;
    window.removeEventListener('beforeunload', beforeUnload);
    options.signal.removeEventListener('abort', abort);
    recovery.dispose();
    view.close();
    dialog.remove();
  }
  function abort(): void { if (!dialog.open) close(); }
  function addButton(label: string, action: () => Promise<void>): void {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = label;
    button.onclick = async () => {
      if (busy) return;
      busy = true;
      controls.inert = true;
      view.element.inert = true;
      try { error.textContent = ''; await view.flushInput(); await action(); }
      catch (reason) { reportError(reason); }
      finally { busy = false; controls.inert = false; view.element.inert = false; }
    };
    controls.append(button);
  }
  async function download(format: 'hwp' | 'hwpx'): Promise<void> {
    const exported = await view.session.save(format);
    const url = URL.createObjectURL(new Blob([new Uint8Array(exported)]));
    const link = document.createElement('a');
    link.href = url;
    link.download = fileNameForFormat(fileName, format);
    try { link.click(); }
    finally { setTimeout(() => URL.revokeObjectURL(url), 1000); }
    saved = change;
  }
  async function confirmReplace(): Promise<boolean> {
    if (busy) return false;
    await view.flushInput();
    if (change === saved) return true;
    busy = true;
    dialog.close();
    try {
      const choice = await showUnsavedChangesDialog({ fileName, canSave: true });
      if (choice === 'save') await download(sourceFormat);
      return choice !== 'cancel';
    } catch (reason) {
      reportError(reason);
      return false;
    } finally {
      busy = false;
      if (active) dialog.showModal();
    }
  }
  async function handoff(command?: 'file:print-to-pdf'): Promise<void> {
    const edited = change !== 0;
    const data = edited ? await view.session.save(sourceFormat) : bytes;
    dialog.close();
    try {
      await options.openFull(data, edited, command);
      await recovery.discardCurrentDraft('editor-handoff');
      close();
    } finally {
      if (active) dialog.showModal();
    }
  }
  for (const format of ['hwp', 'hwpx'] as const) {
    addButton(format.toUpperCase() + ' 내려받기', () => download(format));
  }
  addButton('인쇄·PDF', () => handoff('file:print-to-pdf'));
  addButton('전체 편집기에서 계속', () => handoff());
  dialog.addEventListener('cancel', event => event.preventDefault());
  dialog.addEventListener('keydown', event => event.stopPropagation());
  controls.append(status, error);
  dialog.append(controls, view.element);
  options.signal.addEventListener('abort', abort, { once: true });
  try {
    options.signal.throwIfAborted();
    if (!options.background) await view.session.setBackgroundEnabled(false);
    await view.open(bytes, fileName);
    options.signal.throwIfAborted();
    await recovery.beginDocument({fileName, sourceFormat});
    options.signal.throwIfAborted();
    document.body.append(dialog);
    dialog.showModal();
    options.signal.removeEventListener('abort', abort);
    window.addEventListener('beforeunload', beforeUnload);
    return { confirmReplace, close };
  } catch (reason) {
    close();
    throw reason;
  }
}
