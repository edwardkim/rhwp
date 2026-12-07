import { RecoveryCipher } from '../../recovery/recovery-crypto';
import type { CommandDef, CommandServices } from '../types';
import {
  buildHtmlExportFile,
  HTML_EXPORT_DETAILS,
  type HtmlExportFormat,
} from '@/command/export-html';
import { PageSetupDialog } from '@/ui/page-setup-dialog';
import { AboutDialog } from '@/ui/about-dialog';
import { showSaveAs, type SaveAsDialogResult } from '@/ui/save-as-dialog';
import { showConfirm } from '@/ui/confirm-dialog';
import { showHwpSavePasswordDialog } from '@/ui/hwp-password-dialog';
import { showUnsavedChangesDialog } from '@/ui/unsaved-changes-dialog';
import { showHmlSaveFormatDialog } from '@/ui/hml-save-format-dialog';
import { showPdfSaveFormatDialog } from '@/ui/pdf-save-format-dialog';
import {
  fileNameForFormat,
  markConvertedHmlSaveHandle,
  markConvertedPdfSaveHandle,
  requiresSaveFormatChoice,
  resolveSaveTarget,
  type SaveFormat,
} from '@/command/save-target';
import {
  SAVE_FORMAT_DETAILS,
  isSaveFormat,
  type SaveAsChoice,
} from '@/command/save-format';
import {
  exportDocumentWithReportForFormat,
  exportPasswordProtectedDocumentWithReportForFormat,
  type SaveExportArtifact,
} from '@/command/save-document-format';
import {
  buildContentLossNotice,
  persistDownloadWithContentLoss,
  persistWithContentLoss,
  type ContentLossReport,
} from '@/core/export-content-loss';
import {
  readHmlSaveContext,
  resolveHmlSaveCapability,
} from '@/core/hml-save-capability';
import {
  appendPrintStyle,
  appendSvgPage,
  createPrintPage,
  pdfPrintTitle,
  printProgressText,
  printReadyText,
  type PrintPage,
} from '@/command/print-pages';
import {
  createPrintPreviewSurface,
  createPrintSurface,
  PrintPreviewBlockedError,
  waitForPrintSurfaceReady,
  type PrintPreviewSurface,
  type PrintSurface,
} from '@/command/print-surface';
import {
  readFileFromHandle,
  saveDocumentToFileSystem,
  isPickerGestureError,
  type FileSystemFileHandleLike,
  type SaveDocumentResult,
  type FileSystemWindowLike,
} from '@/command/file-system-access';
import { openDocumentViaPicker } from '../file-open-picker';
import { composePrintMemos, createPrintMemoOptions, type PrintMemoOptions } from '@/command/print-memo';
import { PdfPrintDialog } from '@/ui/pdf-print-dialog';
import { userSettings } from '@/core/user-settings';
import { showToast } from '@/ui/toast';
import { addRecentDoc, clearRecentDocs, listRecentDocs, removeRecentDoc } from '@/recent/recent-store';
import { openRecentEntry } from '@/recent/recent-open';
import { isDesktopFormat } from '@/desktop/desktop-host';

import { t } from '../../i18n/index.ts';
/**
 * 파일 열기 대화상자(File System Access picker, 미지원 시 숨김 input 폴백)를 열어
 * 문서를 로드한다. `file:open` 커맨드와 "최근 문서" 메타-only 항목 재열기가 공유한다.
 */
async function openFileViaPicker(services: CommandServices): Promise<void> {
  if (services.desktopFiles) {
    await services.desktopFiles.request('open');
    return;
  }
  await openDocumentViaPicker({
    pdfImportEnabled: services.wasm.hasPdfImportCapability?.() === true,
    canReplace: () => confirmSaveBeforeReplacingDocument(services),
    windowLike: window as FileSystemWindowLike,
    findFileInput: () => document.getElementById('file-input') as HTMLInputElement | null,
    emitOpenDocument: (payload) => services.eventBus.emit('open-document-bytes', payload),
    warn: (message, error) => console.warn(message, error),
    alert: (message) => alert(message),
  });
}

/** 최근 문서 핸들의 읽기 권한을 확인/요청한다. 최종 'granted' 여부 반환. */
async function ensureReadPermission(handle: FileSystemFileHandleLike): Promise<boolean> {
  try {
    if (typeof handle.queryPermission === 'function') {
      if ((await handle.queryPermission({ mode: 'read' })) === 'granted') return true;
    }
    if (typeof handle.requestPermission === 'function') {
      return (await handle.requestPermission({ mode: 'read' })) === 'granted';
    }
    // 권한 API 미지원 브라우저 → getFile() 시도로 위임(여기선 통과).
    return true;
  } catch {
    return false;
  }
}

/** [Task #833] 사용자 명시 cancel 에러 검출.
 * - AbortError: showSaveFilePicker / showOpenFilePicker 다이얼로그 취소
 * - NotAllowedError: writeBlobToHandle 권한 거부 (Chrome "변경사항 저장" 프롬프트 취소)
 *
 * 두 케이스 모두 fallback download 우회 — 사용자가 명시적으로 취소했으므로
 * 의도하지 않은 Downloads 폴더 저장 + chrome-extension viewer 자동 연결 차단. */
function isUserCancelError(e: unknown): boolean {
  return e instanceof DOMException
      && (e.name === 'AbortError' || e.name === 'NotAllowedError');
}

/**
 * 변환이 오래 걸려 브라우저가 저장 위치 창을 막았을 때, 사용자에게 한 번 더 눌러 달라고
 * 해서 그 클릭으로 저장 위치 창을 다시 연다. 거절하면 null(다운로드로 저장).
 */
async function retryPickerWithFreshClick<T>(
  run: () => Promise<T>,
): Promise<T | 'cancelled' | null> {
  const confirmed = await showConfirm(
    t('command.file.pickLocation.title'),
    t('command.file.pickLocation.message'),
  );
  if (!confirmed) return null;
  try {
    return await run();
  } catch (error) {
    if (isUserCancelError(error)) return 'cancelled';
    console.warn('[file:save] 저장 위치 창 재시도 실패, 다운로드로 저장:', error);
    return null;
  }
}

function saveBaseNameFor(fileName: string, format: SaveFormat): string {
  return fileNameForFormat(fileName, format).replace(/\.(hwp|hwpx|hml)$/i, '');
}

export function flushDeferredPaginationBeforeExplicitOutput(
  services: CommandServices,
  reason: string,
): void {
  const inputHandler = services.getInputHandler();
  if (!inputHandler) return;
  inputHandler.flushDeferredPaginationIfNeeded(reason);
  if (inputHandler.hasDeferredPaginationPending()) {
    throw new Error(`출력 전 페이지네이션을 완료하지 못했습니다 (${reason})`);
  }
}

async function chooseSaveAsFormat(services: CommandServices): Promise<SaveFormat | null> {
  const sourceFormat = services.wasm.getSourceFormat();
  if (sourceFormat === 'pdf') return showPdfSaveFormatDialog();
  if (sourceFormat !== 'hml') return sourceFormat === 'hwpx' ? 'hwpx' : 'hwp';
  const context = getHmlSaveContext(services);
  return showHmlSaveFormatDialog(
    context.metadata,
    context.exporterAvailable,
  );
}

interface SavePayload {
  blob: Blob;
  contentLoss: ContentLossReport | null;
}

function createSavePayload(
  services: CommandServices,
  format: SaveFormat,
  password?: string,
): SavePayload {
  const artifact: SaveExportArtifact = password === undefined
    ? exportDocumentWithReportForFormat(services.wasm, format)
    : exportPasswordProtectedDocumentWithReportForFormat(
      services.wasm,
      requirePasswordSaveFormat(format),
      password,
    );
  return {
    blob: new Blob([artifact.bytes as unknown as BlobPart], {
      type: SAVE_FORMAT_DETAILS[format].mimeType,
    }),
    contentLoss: artifact.contentLoss,
  };
}

function showExportContentLoss(report: ContentLossReport): void {
  const message = buildContentLossNotice(report);
  if (!message) return;
  showToast({ message, durationMs: 0, confirmLabel: t('command.file.showExportContentLoss.message') });
}

function requirePasswordSaveFormat(format: SaveFormat): Exclude<SaveFormat, 'hml'> {
  if (format === 'hml') {
    throw new Error('암호 설정 저장은 HWP 또는 HWPX 형식에서만 지원합니다.');
  }
  return format;
}

function isHmlSaveEnabled(services: CommandServices): boolean {
  const context = getHmlSaveContext(services);
  return resolveHmlSaveCapability(
    context.metadata,
    context.exporterAvailable,
  ).hmlEnabled;
}

function getHmlSaveContext(services: CommandServices) {
  return readHmlSaveContext(
    () => services.wasm.getHmlOpenMetadata(),
    () => services.wasm.hasHmlExportCapability(),
  );
}

async function tryFileSystemSave(
  services: CommandServices,
  format: SaveFormat,
  blob: Blob,
  suggestedName: string,
  forceSaveAs: boolean,
  currentHandle: FileSystemFileHandleLike | null,
): Promise<SaveDocumentResult | 'cancelled'> {
  const save = () => saveDocumentToFileSystem({
    blob,
    suggestedName,
    currentHandle,
    windowLike: window as FileSystemWindowLike,
    forceSaveAs,
    saveFormat: format,
  });
  try {
    return await save();
  } catch (error) {
    if (isUserCancelError(error)) return 'cancelled';
    if (isPickerGestureError(error)) {
      const retried = await retryPickerWithFreshClick(save);
      if (retried !== null) return retried;
    }
    console.warn('[file:save] File System Access API 실패, 폴백:', error);
    return { method: 'fallback', handle: null, fileName: suggestedName };
  }
}

function publishSaveProtection(services: CommandServices, protectedFile: boolean,
  cipher: RecoveryCipher | null, generation: number): void {
  if (services.wasm.documentGeneration !== generation) throw new Error('DOCUMENT_CHANGED_DURING_SAVE');
  if (protectedFile !== Boolean(cipher)) throw new Error('RECOVERY_PROTECTION_NOT_READY');
  services.wasm.setRecoveryCipher?.(cipher);
}

function completeHandleSave(
  services: CommandServices,
  sourceFormat: string,
  saveFormat: SaveFormat,
  result: SaveDocumentResult,
  reason: 'save' | 'save-as',
  passwordProtected = false,
  cipher: RecoveryCipher | null = null,
  generation = services.wasm.documentGeneration,
): void {
  publishSaveProtection(services, passwordProtected, cipher, generation);
  if (sourceFormat === 'hml') markConvertedHmlSaveHandle(result.handle);
  if (sourceFormat === 'pdf') markConvertedPdfSaveHandle(result.handle);
  services.wasm.currentFileHandle = result.handle;
  services.wasm.fileName = result.fileName;
  void addRecentDoc({
    fileName: result.fileName,
    sourceFormat: saveFormat,
    handle: result.handle,
  }).catch(() => undefined);
  services.refreshDocumentStatus();
  services.wasm.requiresPasswordForSave = passwordProtected;
  services.documentState.markClean(reason);
}

function exportHtmlBasedFile(services: CommandServices, format: HtmlExportFormat): void {
  const label = HTML_EXPORT_DETAILS[format].label;
  try {
    const file = buildHtmlExportFile(services.wasm, format, services.wasm.fileName);
    downloadBlob(new Blob([file.content], { type: file.mimeType }), file.fileName);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    alert(t('command.file.exportHtmlBasedFile.message', { p1: label, p2: message }));
  }
}

function downloadBlob(blob: Blob, fileName: string): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = fileName;
  try {
    anchor.click();
  } finally {
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
}

async function promptFallbackName(
  suggestedName: string,
  format: SaveFormat,
): Promise<string | null> {
  const result = await showSaveAs(saveBaseNameFor(suggestedName, format), format, {
    allowPassword: false,
    downloadFallback: true,
  });
  return result?.fileName ?? null;
}

interface SaveAsOptions {
  fileName: string;
  password: string | null;
}

async function promptSaveAsOptions(
  services: CommandServices,
  format: SaveFormat,
  preset: SaveAsDialogResult | null = null,
): Promise<SaveAsOptions | null> {
  const protectedDoc = services.wasm.requiresPasswordForSave;
  const passwordFormat = format !== 'hml';
  const selection = preset ?? await showSaveAs(
    saveBaseNameFor(services.wasm.fileName, format),
    format,
    {
      allowPassword: passwordFormat,
      inheritPassword: protectedDoc && passwordFormat,
    },
  );
  if (selection === null) return null;

  if (protectedDoc && format === 'hml') {
    const confirmed = await showConfirm(
      '보호 해제',
      'HML 형식은 문서 암호를 지원하지 않습니다. 암호 없이 저장하면 보호가 해제됩니다. 계속할까요?',
    );
    if (!confirmed) return null;
    return { fileName: selection.fileName, password: null };
  }

  if (!selection.configurePassword) {
    return { fileName: selection.fileName, password: null };
  }

  const password = await showHwpSavePasswordDialog(selection.fileName);
  if (password === null) return null;
  return { fileName: selection.fileName, password };
}

async function saveAsFormat(
  services: CommandServices,
  format: SaveFormat,
  preset: SaveAsDialogResult | null = null,
): Promise<void> {
  let password: string | null = null;
  let recoveryCipher: RecoveryCipher | null = null;
  const generation = services.wasm.documentGeneration;
  try {
    const sourceFormat = services.wasm.getSourceFormat();
    const options = await promptSaveAsOptions(services, format, preset);
    if (options === null) return;
    password = options.password;
    if (services.desktopFiles && password === null && isDesktopFormat(format)
      && isDesktopFormat(sourceFormat) && !services.wasm.requiresPasswordForSave) {
      if (services.wasm.documentGeneration !== generation) throw new Error('DOCUMENT_CHANGED_DURING_SAVE');
      await services.desktopFiles.request('saveAs', format, options.fileName);
      return;
    }

    flushDeferredPaginationBeforeExplicitOutput(services, 'save-as');
    const saveName = options.fileName;
    recoveryCipher = password !== null ? await RecoveryCipher.create(password) : null;
    if (services.wasm.documentGeneration !== generation) throw new Error('DOCUMENT_CHANGED_DURING_SAVE');
    const payload = createSavePayload(services, format, password ?? undefined);
    const originalHandle = sourceFormat === 'hml' || sourceFormat === 'pdf'
      ? services.wasm.currentFileHandle : null;
    const result = await persistWithContentLoss(
      payload.contentLoss,
      () => tryFileSystemSave(
        services,
        format,
        payload.blob,
        saveName,
        true,
        originalHandle,
      ),
      (saveResult) => saveResult !== 'cancelled' && saveResult.method !== 'fallback',
      (saveResult) => completeHandleSave(
        services,
        sourceFormat,
        format,
        saveResult as SaveDocumentResult,
        'save-as',
        password !== null, recoveryCipher, generation,
      ),
      showExportContentLoss,
    );
    if (result === 'cancelled') return;
    if (result.method !== 'fallback') {
      return;
    }
    const downloadName = await promptFallbackName(saveName, format);
    if (!downloadName) return;
    persistDownloadWithContentLoss(
      payload.contentLoss,
      () => downloadBlob(payload.blob, downloadName),
      () => {
        publishSaveProtection(services, password !== null, recoveryCipher, generation);
        // download 시작이 실패하면 현재 backing copy의 보호 의도를 유지한다 (#5986).
        services.wasm.fileName = downloadName;
        void addRecentDoc({
          fileName: downloadName,
          sourceFormat: format,
          handle: null,
        }).catch(() => undefined);
        services.refreshDocumentStatus();
        services.wasm.requiresPasswordForSave = password !== null;
        services.documentState.markClean('save-as');
      },
      showExportContentLoss,
    );
  } catch (error) {
    reportSaveError('file:save-as', error);
  } finally {
    if (services.wasm.recoveryCipher !== recoveryCipher) recoveryCipher?.dispose();
    password = '';
  }
}

function reportSaveError(scope: string, error: unknown): void {
  const message = error instanceof Error ? error.message : String(error);
  console.error(`[${scope}] 저장 실패:`, message);
  alert(t('command.file.reportSaveError.message', { p1: message }));
}

/**
 * 통합 '다른 이름으로 저장': 파일 이름과 함께 형식(HWP·HWPX·HML·PDF)을 고른다.
 * HWP/HWPX/HML 은 편집 문서의 새 저장 위치가 되고, PDF 는 인쇄 창으로 만드는 출력이라
 * 현재 문서의 파일 이름·저장 상태를 바꾸지 않는다.
 */
async function saveAsWithFormatChoice(services: CommandServices): Promise<void> {
  const sourceFormat = services.wasm.getSourceFormat();
  const choices: SaveAsChoice[] = ['hwp', 'hwpx'];
  let initial: SaveAsChoice = sourceFormat === 'hwpx' || sourceFormat === 'pdf' ? 'hwpx' : 'hwp';
  if (sourceFormat === 'hml') {
    if (getHmlSaveContext(services).exporterAvailable) {
      choices.push('hml');
      initial = 'hml';
    } else {
      initial = 'hwpx';
    }
  }
  choices.push('pdf');

  const selection = await showSaveAs(
    saveBaseNameFor(services.wasm.fileName, isSaveFormat(initial) ? initial : 'hwp'),
    initial,
    {
      allowPassword: true,
      inheritPassword: services.wasm.requiresPasswordForSave,
      formatChoices: choices,
    },
  );
  if (selection === null) return;
  const format = selection.format;
  if (format === 'pdf') {
    // PDF 는 문서 암호를 담지 못한다. 보호 문서는 평문으로 내보내기 전에 확인한다.
    if (services.wasm.requiresPasswordForSave) {
      const confirmed = await showConfirm(
        t('command.file.exportUnprotected.title'),
        t('command.file.exportUnprotected.message', { p1: format.toUpperCase() }),
      );
      if (!confirmed) return;
    }
    await runPdfPrint(services, selection.fileName);
    return;
  }
  await saveAsFormat(services, format, selection);
}

export type SaveCurrentDocumentResult = 'saved' | 'cancelled' | 'failed' | 'unsupported';

export async function saveCurrentDocument(services: CommandServices): Promise<SaveCurrentDocumentResult> {
  let password: string | null = null;
  let recoveryCipher: RecoveryCipher | null = null;
  const generation = services.wasm.documentGeneration;
  try {
    if (services.desktopFiles && isDesktopFormat(services.wasm.getSourceFormat()) && !services.wasm.requiresPasswordForSave) {
      const result = await services.desktopFiles.request('save');
      return result === 'completed' ? 'failed' : result;
    }
    flushDeferredPaginationBeforeExplicitOutput(services, 'save');
    const sourceFormat = services.wasm.getSourceFormat();
    let target = resolveSaveTarget(
      sourceFormat,
      services.wasm.fileName,
      services.wasm.currentFileHandle,
    );
    const hmlEnabled = target.format !== 'hml' || isHmlSaveEnabled(services);
    if (requiresSaveFormatChoice(target, hmlEnabled)) {
      const format = await chooseSaveAsFormat(services);
      if (format === null) return 'cancelled';
      target = {
        ...target,
        format,
        forceSaveAs: target.forceSaveAs || format !== target.format,
        suggestedName: fileNameForFormat(services.wasm.fileName, format),
      };
    }
    if (services.wasm.requiresPasswordForSave) {
      const passwordFormat = requirePasswordSaveFormat(target.format);
      password = await showHwpSavePasswordDialog(fileNameForFormat(services.wasm.fileName, passwordFormat));
      if (password === null) return 'cancelled';
    }
    recoveryCipher = password !== null ? await RecoveryCipher.create(password) : null;
    if (services.wasm.documentGeneration !== generation) throw new Error('DOCUMENT_CHANGED_DURING_SAVE');
    const payload = createSavePayload(services, target.format, password ?? undefined);
    const result = await persistWithContentLoss(
      payload.contentLoss,
      () => tryFileSystemSave(
        services,
        target.format,
        payload.blob,
        target.suggestedName,
        target.forceSaveAs,
        services.wasm.currentFileHandle,
      ),
      (saveResult) => saveResult !== 'cancelled' && saveResult.method !== 'fallback',
      (saveResult) => completeHandleSave(
        services,
        sourceFormat,
        target.format,
        saveResult as SaveDocumentResult,
        'save',
        password !== null, recoveryCipher, generation,
      ),
      showExportContentLoss,
    );
    if (result === 'cancelled') return 'cancelled';
    if (result.method !== 'fallback') {
      return 'saved';
    }
    const downloadName = await fallbackNameForCurrentSave(services, target);
    if (!downloadName) return 'cancelled';
    persistDownloadWithContentLoss(
      payload.contentLoss,
      () => downloadBlob(payload.blob, downloadName),
      () => {
        publishSaveProtection(services, password !== null, recoveryCipher, generation);
        services.wasm.requiresPasswordForSave = password !== null;
        services.documentState.markClean('save');
      },
      showExportContentLoss,
    );
    return 'saved';
  } catch (error) {
    reportSaveError('file:save', error);
    return 'failed';
  } finally {
    if (services.wasm.recoveryCipher !== recoveryCipher) recoveryCipher?.dispose();
    password = '';
  }
}

async function fallbackNameForCurrentSave(
  services: CommandServices,
  target: ReturnType<typeof resolveSaveTarget>,
): Promise<string | null> {
  if (!services.wasm.isNewDocument && !target.forceSaveAs) return target.suggestedName;
  const downloadName = await promptFallbackName(target.suggestedName, target.format);
  if (!downloadName) return null;
  services.wasm.fileName = downloadName;
  if (target.forceSaveAs) services.wasm.currentFileHandle = null;
  return downloadName;
}

export async function confirmSaveBeforeReplacingDocument(
  services: CommandServices,
  options: {
    /**
     * embed 프로파일용: false면 다이얼로그의 '저장' 선택지를 막는다. 이 경로의
     * 저장은 registry를 우회한 직접 호출이라 커맨드 미등록으로는 닫히지 않는다.
     * 자동 discard는 데이터 손실 위험이 있으므로 선택은 사용자에게 남긴다.
     */
    allowLocalSave?: boolean;
  } = {},
): Promise<boolean> {
  const ctx = services.getContext();
  if (!ctx.hasDocument || !ctx.isDirty) return true;

  const allowLocalSave = options.allowLocalSave !== false;
  const choice = await showUnsavedChangesDialog({
    fileName: services.wasm.fileName,
    canSave: allowLocalSave, // full: HWPX 직접 저장 활성화로 모든 출처 저장 가능
    ...(allowLocalSave ? {} : {
      saveUnavailableReason: '저장은 호스트 애플리케이션이 담당합니다.',
    }),
  });

  if (choice === 'cancel') return false;
  if (choice === 'discard') return true;
  // canSave=false면 다이얼로그가 'save'를 낼 수 없다 — 방어적으로 취소와 동일 취급.
  if (!allowLocalSave) return false;

  const result = await saveCurrentDocument(services);
  return result === 'saved';
}

function setupPrintDocument(
  doc: Document,
  fileName: string,
  printPages: PrintPage[],
  previewWindow: Window | null = null,
  updateMemos?: (options: PrintMemoOptions) => PrintPage[],
): void {
  doc.documentElement.lang = 'ko';

  doc.head.replaceChildren();
  const meta = doc.createElement('meta');
  meta.setAttribute('charset', 'UTF-8');
  const viewport = doc.createElement('meta');
  viewport.name = 'viewport';
  viewport.content = 'width=device-width, initial-scale=1.0';
  doc.head.append(meta, viewport);
  doc.title = previewWindow
    ? t('command.file.doc.tooltip', { p1: fileName })
    : pdfPrintTitle(fileName);
  appendPrintStyle(doc, printPages);

  doc.body.replaceChildren();
  doc.body.className = previewWindow ? 'rhwp-print-preview' : '';
  if (previewWindow) {
    appendPrintPreviewBar(doc, previewWindow, fileName, printPages.length, updateMemos);
  }
  for (const printPage of printPages) {
    appendSvgPage(doc, doc.body, printPage);
  }
}

function appendPrintPreviewBar(
  doc: Document,
  printWindow: Window,
  fileName: string,
  pageCount: number,
  updateMemos?: (options: PrintMemoOptions) => PrintPage[],
): void {
  const bar = doc.createElement('div');
  bar.className = 'print-preview-bar';
  bar.setAttribute('role', 'toolbar');
  bar.setAttribute('aria-label', t('command.file.appendPrintPreviewBar.label'));

  const printButton = doc.createElement('button');
  printButton.id = 'print-btn';
  printButton.type = 'button';
  printButton.className = 'print-preview-primary';
  printButton.textContent = t('command.file.printButton.text');
  printButton.addEventListener('click', () => printWindow.print());

  const closeButton = doc.createElement('button');
  closeButton.id = 'close-btn';
  closeButton.type = 'button';
  closeButton.textContent = t('command.file.closeButton.text');
  closeButton.addEventListener('click', () => printWindow.close());

  const title = doc.createElement('span');
  title.className = 'print-preview-title';
  title.textContent = t('command.file.title.text', { p1: fileName, p2: pageCount });

  bar.append(printButton, closeButton, title);
  if (updateMemos) {
    const options = createPrintMemoOptions(doc);
    const disclosure = doc.createElement('details');
    const summary = doc.createElement('summary');
    summary.textContent = t('dialog.memo.printOptions');
    disclosure.append(summary, options.fieldset);
    const feedback = doc.createElement('span');
    feedback.setAttribute('role', 'status');
    options.fieldset.addEventListener('change', () => {
      try {
        const pages = updateMemos(options.value());
        const replacement = doc.createDocumentFragment();
        for (const page of pages) appendSvgPage(doc, replacement, page);
        doc.querySelector('style')?.remove();
        appendPrintStyle(doc, pages);
        doc.body.querySelectorAll(':scope > .page').forEach(page => page.remove());
        doc.body.append(replacement);
        title.textContent = t('command.file.title.text', { p1: fileName, p2: pages.length });
        feedback.textContent = '';
        printButton.disabled = false;
      } catch (error) {
        feedback.textContent = String(error);
        printButton.disabled = true;
      }
    });
    bar.append(disclosure, feedback);
  }
  doc.body.appendChild(bar);
}

function waitForHostAnimationFrame(): Promise<void> {
  return new Promise((resolve) => {
    window.requestAnimationFrame(() => resolve());
  });
}

async function waitForHostPaint(): Promise<void> {
  await waitForHostAnimationFrame();
  await waitForHostAnimationFrame();
}

function setPrintPreviewLoading(
  surface: PrintPreviewSurface,
  message: string,
): void {
  const loadingMessage = surface.document.getElementById('print-loading-message');
  if (loadingMessage) loadingMessage.textContent = message;
}

function capturePrintSource(services: CommandServices, captureMemos: boolean) {
  const wasm = services.wasm;
  // 기준 글자와 본문은 같은 portable print 쪽 배치에서 읽는다.
  return wasm.withPrintJobContext(() => wasm.withPortableMetrics(() => ({
    pages: Array.from({ length: wasm.pageCount }, (_, i) => ({
      svg: wasm.renderPageSvgWithProfile(i, 'print'),
      info: wasm.getPageInfo(i),
    })),
    memos: captureMemos ? wasm.getMemos().map(memo => ({ memo, rect: wasm.getMemoTarget(memo)?.rect ?? null })) : [],
  })));
}

function makePrintPages(source: ReturnType<typeof capturePrintSource>, options: PrintMemoOptions): PrintPage[] {
  return composePrintMemos(source.pages, source.memos, options)
    .map(({ svg, info }, index) => createPrintPage(svg, info, index));
}

async function reportPreparedPages(
  pages: PrintPage[], onProgress: (current: number, total: number) => void,
): Promise<PrintPage[]> {
  for (let i = 0; i < pages.length; i++) {
    onProgress(i + 1, pages.length);
    if (i % 5 === 0) await new Promise(resolve => setTimeout(resolve, 0));
  }
  return pages;
}

let printJobActive = false;

function beginPrintJob(): boolean {
  if (printJobActive) {
    showToast({ message: t('command.file.beginPrintJob.message'), durationMs: 2500 });
    return false;
  }
  printJobActive = true;
  return true;
}

/** `fileName` 은 다른 이름으로 저장 창에서 고른 이름 — PDF 기본 파일명으로 쓴다. */
async function runPdfPrint(services: CommandServices, fileName?: string): Promise<void> {
  if (!beginPrintJob()) return;

  const wasm = services.wasm;
  const statusEl = document.getElementById('sb-message');
  const originalStatus = statusEl?.textContent || '';
  let dialog: PdfPrintDialog | null = null;
  let surface: PrintSurface | null = null;
  let restoreStatus = true;
  let dialogVisible = false;
  let originalDocumentTitle: string | null = null;

  try {
    flushDeferredPaginationBeforeExplicitOutput(services, 'print-pdf');
    const pageCount = wasm.pageCount;
    if (pageCount === 0) return;

    const showGuidance = userSettings.getShowPdfPrintGuidance();
    dialog = new PdfPrintDialog(pageCount, showGuidance, wasm.getMemos().length > 0);
    dialogVisible = true;
    const decision = await dialog.showAsync();
    if (!decision.confirmed) return;
    if (decision.hideFutureGuidance) {
      try {
        userSettings.setShowPdfPrintGuidance(false);
      } catch (error) {
        console.warn('[file:print-to-pdf] 안내 표시 설정을 저장하지 못했습니다:', error);
      }
    }

    const initialProgress = printProgressText('pdf', 0, pageCount);
    if (statusEl) statusEl.textContent = initialProgress;
    dialog.updateProgress(0);
    await waitForHostPaint();

    surface = await createPrintSurface();
    const source = capturePrintSource(services, decision.memos.include);
    const printPages = await reportPreparedPages(makePrintPages(source, decision.memos), (current, total) => {
      if (statusEl) statusEl.textContent = printProgressText('pdf', current, total);
      dialog?.updateProgress(Math.min(current, source.pages.length));
    });

    setupPrintDocument(surface.document, wasm.fileName, printPages);
    await waitForPrintSurfaceReady(surface);
    if (statusEl) statusEl.textContent = printReadyText('pdf');

    dialog.closeBeforePrint();
    dialogVisible = false;
    await waitForHostPaint();

    console.info(
      `[file:print-to-pdf] 브라우저 인쇄 호출 `
      + `(surface=iframe, pages=${pageCount}, profile=print)`,
    );
    // Chromium/Edge는 iframe을 인쇄해도 최상위 문서 제목을 PDF 기본 파일명으로
    // 사용한다. native print()가 열린 동안에만 원본 파일의 basename을 노출한다.
    originalDocumentTitle = document.title;
    document.title = pdfPrintTitle(fileName || wasm.fileName);
    surface.window.print();
  } catch (err) {
    restoreStatus = false;
    const msg = err instanceof Error ? err.message : String(err);
    console.error('[file:print-to-pdf]', msg);
    if (statusEl) statusEl.textContent = t('command.file.statusEl.text', { p1: msg });
    if (dialogVisible && dialog) {
      dialog.showError(msg);
    } else {
      showToast({ message: t('command.file.runPdfPrint.message', { p1: msg }), durationMs: 5000 });
    }
  } finally {
    if (originalDocumentTitle !== null) {
      document.title = originalDocumentTitle;
    }
    surface?.dispose();
    printJobActive = false;
    if (restoreStatus && statusEl) statusEl.textContent = originalStatus;
  }
}

async function runPrintPreview(services: CommandServices): Promise<void> {
  if (!beginPrintJob()) return;

  const wasm = services.wasm;
  const statusEl = document.getElementById('sb-message');
  const originalStatus = statusEl?.textContent || '';
  let surface: PrintPreviewSurface | null = null;
  let keepPreviewOpen = false;
  let restoreStatus = true;

  try {
    flushDeferredPaginationBeforeExplicitOutput(services, 'print');
    const pageCount = wasm.pageCount;
    if (pageCount === 0) return;

    // popup 허용을 위해 사용자 클릭에서 첫 await 전에 창을 연다.
    const surfacePromise = createPrintPreviewSurface();
    const initialProgress = printProgressText('print', 0, pageCount);
    if (statusEl) statusEl.textContent = initialProgress;

    surface = await surfacePromise;
    if (!surface) return;
    setPrintPreviewLoading(surface, initialProgress);

    const source = capturePrintSource(services, true);
    const updateMemos = (options: PrintMemoOptions) => makePrintPages(source, options);
    const printPages = await reportPreparedPages(updateMemos({ include: false, list: false }), (current, total) => {
      const progressText = printProgressText('print', current, total);
      if (statusEl) statusEl.textContent = progressText;
      if (surface) setPrintPreviewLoading(surface, progressText);
    });
    setupPrintDocument(surface.document, wasm.fileName, printPages, surface.window,
      source.memos.length ? updateMemos : undefined);
    await waitForPrintSurfaceReady(surface);
    if (statusEl) statusEl.textContent = printReadyText('print');
    keepPreviewOpen = true;

    console.info(
      `[file:print] 인쇄 미리보기 준비 완료 `
      + `(surface=window, pages=${pageCount}, profile=print)`,
    );
  } catch (err) {
    restoreStatus = false;
    const msg = err instanceof Error ? err.message : String(err);
    console.error('[file:print]', msg);
    if (statusEl) statusEl.textContent = t('command.file.statusEl.text.x2f5125', { p1: msg });
    if (err instanceof PrintPreviewBlockedError) {
      alert(t('command.file.runPrintPreview.message'));
    } else {
      showToast({ message: t('command.file.runPrintPreview.message.xc4753b', { p1: msg }), durationMs: 5000 });
    }
  } finally {
    if (!keepPreviewOpen) surface?.close();
    printJobActive = false;
    if (restoreStatus && statusEl) statusEl.textContent = originalStatus;
  }
}

export const fileCommands: CommandDef[] = [
  {
    id: 'file:new-doc',
    label: t('command.file.newDoc.label'),
    icon: 'icon-new-doc',
    shortcutLabel: 'Alt+N',
    canExecute: () => true,
    execute(services) {
      services.eventBus.emit('create-new-document');
    },
  },
  {
    id: 'file:open',
    label: t('command.file.open.label'),
    execute: openFileViaPicker,
  },
  {
    // 최근 문서 재열기 — 저장된 핸들 권한 재확인 후 라이브 파일 로드. params.id로 레코드 지정.
    // #2285 범위: 바이트 스냅샷 폴백 없음. 권한 거부는 항목 유지(다음에 다시 시도 가능),
    // 파일 이동/삭제(getFile 실패)는 항목 제거 + 안내. 결과 규칙은
    // recent-open.ts(openRecentEntry) — 테스트 가능한 순수 로직으로 분리.
    id: 'file:open-recent',
    label: t('command.file.openRecent.registryLabel'),
    async execute(services, params) {
      const id = typeof params?.id === 'string' ? params.id : undefined;
      if (!id) return;
      const recents = await listRecentDocs();
      const entry = recents.find((r) => r.id === id);
      if (!entry) {
        showToast({ message: t('command.file.execute.message'), durationMs: 2500 });
        return;
      }

      await openRecentEntry(entry, {
        ensurePermission: ensureReadPermission,
        readFile: readFileFromHandle,
        remove: removeRecentDoc,
        toast: (message, durationMs) => showToast({ message, durationMs }),
        emitOpen: (payload) => services.eventBus.emit('open-document-bytes', payload),
        // 메타-only 항목: 핸들이 없어 자동 재열기 불가 → 열기 대화상자를 다시 연다.
        requestReopen: () => { void openFileViaPicker(services); },
      });
    },
  },
  {
    // 최근 문서 목록 전체 삭제.
    id: 'file:clear-recent',
    label: t('command.file.clearRecent.registryLabel'),
    async execute() {
      if (!confirm(t('command.file.execute.message.xb74439'))) return;
      await clearRecentDocs();
      showToast({ message: t('command.file.execute.message.x93673a'), durationMs: 2200 });
    },
  },
  {
    id: 'file:save',
    label: t('command.file.save.label'),
    icon: 'icon-save',
    shortcutLabel: 'Ctrl+S',
    canExecute: (ctx) => ctx.hasDocument,
    async execute(services) {
      await saveCurrentDocument(services);
    },
  },
  {
    // [Task #833] 다른 이름으로 저장 — currentFileHandle 무시 + 항상 picker.
    // 출처 포맷 유지(HWPX→HWPX, HWP→HWP).
    id: 'file:save-as',
    label: t('command.file.saveAs.registryLabel'),
    shortcutLabel: 'Ctrl+Shift+S',
    canExecute: (ctx) => ctx.hasDocument,
    async execute(services) {
      await saveAsWithFormatChoice(services);
    },
  },
  {
    // [#1613] HWP 형식으로 저장 — 출처 무관 HWP 출력.
    id: 'file:save-as-hwp',
    label: t('command.file.saveAsHwp.registryLabel'),
    canExecute: (ctx) => ctx.hasDocument,
    async execute(services) {
      await saveAsFormat(services, 'hwp');
    },
  },
  {
    // [#1613] HWPX 형식으로 저장 — 출처 무관 HWPX 출력.
    id: 'file:save-as-hwpx',
    label: t('command.file.saveAsHwpx.registryLabel'),
    canExecute: (ctx) => ctx.hasDocument,
    async execute(services) {
      await saveAsFormat(services, 'hwpx');
    },
  },
  {
    id: 'file:page-setup',
    opensDialog: true,
    label: t('command.file.pageSetup.label'),
    icon: 'icon-page-setup',
    shortcutLabel: 'F7',
    canExecute: (ctx) => ctx.hasDocument,
    execute(services) {
      const dialog = new PageSetupDialog(services.wasm, services.eventBus, 0, services);
      dialog.show();
    },
  },
  {
    id: 'file:print-to-pdf',
    label: t('command.file.printToPdf.label'),
    canExecute: (ctx) => ctx.hasDocument,
    async execute(services) {
      await runPdfPrint(services);
    },
  },
  {
    // 문서 전체를 selection HTML 조립 기반의 단일 HTML 파일로 내보낸다.
    id: 'file:export-html',
    label: t('command.file.exportHtml.label'),
    canExecute: (ctx) => ctx.hasDocument,
    execute(services) {
      exportHtmlBasedFile(services, 'html');
    },
  },
  {
    // Word 가 여는 HTML 기반 .doc 문서로 내보낸다 (OOXML 아님).
    id: 'file:export-doc',
    label: t('command.file.exportDoc.label'),
    canExecute: (ctx) => ctx.hasDocument,
    execute(services) {
      exportHtmlBasedFile(services, 'doc');
    },
  },
  {
    id: 'file:print',
    label: t('command.file.print.label'),
    icon: 'icon-print',
    shortcutLabel: 'Ctrl+P',
    canExecute: (ctx) => ctx.hasDocument,
    async execute(services) {
      await runPrintPreview(services);
    },
  },
  {
    id: 'file:about',
    opensDialog: true,
    label: t('command.file.about.label'),
    icon: 'icon-help',
    execute() {
      new AboutDialog().show();
    },
  },
];
