import { AutosaveManager, type AutosaveScheduleSettings } from '../recovery/autosave-manager';
import { fileNameForFormat } from '../command/save-target';
import { loadedPageFontBytes, loadWebFonts, type WebFontLoadOptions } from '../core/font-loader';
import { localFontFaceKey, loadLocalFontBytesFor, loadStoredLocalFonts, resolveLocalFont } from '../core/local-fonts';
import { t } from '../i18n/index';
import { showUnsavedChangesDialog } from '../ui/unsaved-changes-dialog';
import type { ViewportPosition, ViewportReplacement } from '../core/viewport-document-protocol';
import { ViewportDocumentView } from './viewport-document-view';

interface SessionOptions {
  signal: AbortSignal;
  background: boolean;
  rendering: 'canvas2d' | 'svg';
  helperCount: 0 | 1 | 2;
  schedule: AutosaveScheduleSettings;
  webFonts: WebFontLoadOptions;
  openFull: (edits: ViewportReplacement[], dirty: boolean, position?: ViewportPosition, command?: 'file:print-to-pdf') => Promise<void>;
}

export interface ViewportDocumentSession {
  sourceFormat: 'hwp' | 'hwpx';
  confirmReplace(): Promise<boolean>;
  setReplacementPending(pending: boolean): void;
  close(): void;
}

export async function openViewportDocument(
  bytes: Uint8Array, fileName: string, options: SessionOptions,
): Promise<ViewportDocumentSession> {
  const dialog = document.createElement('dialog');
  dialog.className = 'viewport-document-dialog';
  dialog.setAttribute('aria-label', fileName);
  const controls = document.createElement('header');
  const title = document.createElement('strong');
  title.textContent = fileName;
  const navigation = document.createElement('form');
  const pageNumber = document.createElement('input');
  pageNumber.type = 'number';
  pageNumber.min = '1';
  pageNumber.required = true;
  pageNumber.value = '1';
  pageNumber.setAttribute('aria-label', t('viewport.page'));
  const go = document.createElement('button');
  go.type = 'submit';
  go.textContent = t('viewport.go');
  navigation.append(pageNumber, go);
  navigation.onsubmit = event => {
    event.preventDefault();
    if (!navigation.reportValidity()) return;
    view.goTo(pageNumber.valueAsNumber - 1, true);
  };
  controls.append(title, navigation);
  const status = document.createElement('output');
  const error = document.createElement('output');
  error.setAttribute('role', 'alert');
  let sourceFormat: 'hwp' | 'hwpx';
  let change = 0;
  let saved = 0;
  let busy = false;
  let active = true;
  let replacementPending = false;
  let replacementFocus: HTMLElement | null = null;
  function focusedControl(): HTMLElement | null {
    const focus = document.activeElement;
    return focus instanceof HTMLElement && dialog.contains(focus) ? focus : null;
  }
  function setReplacementPending(pending: boolean): void {
    if (!active || replacementPending === pending) return;
    replacementPending = pending;
    if (pending) replacementFocus = focusedControl();
    dialog.inert = pending;
    if (!pending) {
      if (dialog.open) replacementFocus?.focus({preventScroll: true});
      replacementFocus = null;
    }
  }
  const reportError = (reason: unknown) => {
    if (!active || (reason instanceof DOMException && reason.name === 'AbortError')) return;
    error.textContent = reason instanceof Error ? reason.message : String(reason);
  };
  let storedFonts: ReturnType<typeof loadStoredLocalFonts> | undefined;
  const view = new ViewportDocumentView({
    rendering: options.rendering, helperCount: options.helperCount,
    fonts: async (names, signal) => {
      if (!names.length) return [];
      storedFonts ??= loadStoredLocalFonts();
      await storedFonts;
      signal.throwIfAborted();
      const [localFonts] = await Promise.all([
        loadLocalFontBytesFor(names), loadWebFonts(names, undefined, options.webFonts),
      ]);
      signal.throwIfAborted();
      const faces: { family: string; bytes: ArrayBuffer; postscriptName?: string }[] = loadedPageFontBytes(names);
      for (const family of names) {
        const record = resolveLocalFont(family);
        const bytes = record && localFonts.get(localFontFaceKey(record));
        if (record && bytes) faces.push({ family, bytes, postscriptName: record.postscriptName });
      }
      return faces;
    },
    progress: p => {
      status.textContent = t(p.complete ? 'viewport.pages' : 'viewport.ready', { p1: p.readyPages });
      if (p.complete) pageNumber.max = String(p.readyPages);
      else pageNumber.removeAttribute('max');
    },
    changed: () => { change++; recovery.schedule('viewport-edit'); },
    error: reportError,
  });
  const recovery = new AutosaveManager({
    exportBytes: async () => {
      await view.flushInput();
      return view.session.save(sourceFormat);
    },
    schedule: options.schedule,
    isDocumentBusy: () => view.hasPendingTextEdits,
    onStatus: state => { if (state.state === 'error') reportError(state.error); },
  });
  const stopRecoveryActivity = recovery.trackActivity(dialog);
  function beforeUnload(event: BeforeUnloadEvent): void {
    if (change !== saved || view.hasPendingTextEdits) { event.preventDefault(); event.returnValue = ''; }
  }
  function close(): void {
    if (!active) return;
    active = false;
    window.removeEventListener('beforeunload', beforeUnload);
    options.signal.removeEventListener('abort', abort);
    stopRecoveryActivity();
    recovery.dispose();
    view.close();
    dialog.remove();
  }
  function abort(): void { if (!dialog.open) close(); }
  function addButton(label: string, action: () => Promise<void>): HTMLButtonElement {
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
    return button;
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
    await recovery.discardCurrentDraft('document-saved');
  }
  async function confirmReplace(): Promise<boolean> {
    if (busy) return false;
    // Opening the guard blurs the native IME and may otherwise cancel visible preedit text.
    view.finishComposition();
    await view.flushInput();
    if (change === saved && !view.hasPendingTextEdits) return true;
    busy = true;
    const focus = focusedControl();
    dialog.close();
    try {
      const choice = await showUnsavedChangesDialog({ fileName, canSave: true });
      if (choice === 'save') {
        await view.flushInput();
        await download(sourceFormat);
      }
      return choice !== 'cancel';
    } catch (reason) {
      reportError(reason);
      return false;
    } finally {
      busy = false;
      if (active) {
        dialog.showModal();
        focus?.focus({preventScroll: true});
      }
    }
  }
  async function handoff(command?: 'file:print-to-pdf'): Promise<void> {
    const edits = await view.session.appliedEdits();
    dialog.close();
    try {
      await options.openFull(edits, change !== saved, view.cursorPosition, command);
      close();
    } finally {
      if (active) dialog.showModal();
    }
  }
  const saveButtons = {
    hwp: addButton(t('viewport.download', { p1: 'HWP' }), () => download('hwp')),
    hwpx: addButton(t('viewport.download', { p1: 'HWPX' }), () => download('hwpx')),
  };
  const print = addButton(t('viewport.print'), () => handoff('file:print-to-pdf'));
  addButton(t('viewport.fullEditor'), () => handoff());
  dialog.addEventListener('cancel', event => event.preventDefault());
  dialog.addEventListener('keydown', event => {
    event.stopPropagation();
    if (!(event.ctrlKey || event.metaKey) || event.shiftKey || event.altKey) return;
    const button = event.code === 'KeyS' ? saveButtons[sourceFormat] : event.code === 'KeyP' ? print : undefined;
    if (button) {
      event.preventDefault();
      button.click();
    }
  });
  controls.append(status, error);
  dialog.append(controls, view.element);
  options.signal.addEventListener('abort', abort, { once: true });
  try {
    options.signal.throwIfAborted();
    if (!options.background) await view.session.setBackgroundEnabled(false);
    sourceFormat = await view.open(bytes, fileName);
    options.signal.throwIfAborted();
    await recovery.beginDocument({fileName, sourceFormat});
    options.signal.throwIfAborted();
    document.body.append(dialog);
    dialog.showModal();
    options.signal.removeEventListener('abort', abort);
    window.addEventListener('beforeunload', beforeUnload);
    return {
      sourceFormat, confirmReplace, setReplacementPending,
      close: () => {
        void recovery.endDocument();
        close();
      },
    };
  } catch (reason) {
    close();
    throw reason;
  }
}
