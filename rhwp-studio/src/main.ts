import { applyExternalDefaultLevel, log, stopwatch } from './core/log.ts';
import { installMemoMarkers } from '@/ui/memo-markers';
import { DocumentOpenSession } from './core/document-open-session';
import { waitForNextPaint } from './core/next-paint';
import { setLinkHostHandler } from './core/link-navigation';
import { RecoveryCipher, sameRecoveryDraft } from './recovery/recovery-crypto';
import { setFormActionsEnabled } from './core/form-action-policy';
import { isPdfInput, type PdfInputSource } from './core/pdf-open';
import { showPdfImportDialog, cancelPdfImport } from './ui/pdf-import-dialog';
import { installCommandErrorGlobalRouting, StudioCommandError, inspectCommandError, type CommandErrorV1 } from '@/core/command-error';
import { hostFontLayoutEnabled, setHostFontProvider, onHostFontsChanged, hasHostFontProvider, prepareHostFontCatalog, getHostFontState, localFontFaceKey, type LocalFontRecord } from '@/core/local-fonts';
import { LEGACY_EQUATION_FAMILY, collectHostFontRequests, collectDocumentCanvasKitFontUsage, resolveDocumentCanvasKitFontUsage, type DocumentCanvasKitFontUsage } from '@/core/host-font-requests';
import { WasmBridge } from '@/core/wasm-bridge';
import { installDocumentTitle } from '@/ui/document-title';
import type { CanvasKitDocumentPreflight, DocumentInfo, PageInfo } from '@/core/types';
import { EventBus } from '@/core/event-bus';
import { assertRemoteDocumentBytes } from '@/core/document-signature';
import { CanvasView } from '@/view/canvas-view';
import { InputHandler } from '@/engine/input-handler';
import { Toolbar } from '@/ui/toolbar';
import { initIconToolbarScroller } from '@/ui/icon-toolbar-scroller';
import { initStyleToolbarOverflow } from '@/ui/style-toolbar-overflow';
import {
  closeToolbarSplitMenus,
  moveToolbarSplitFocus,
  setToolbarSplitOpen,
  toolbarSplitItems,
} from '@/ui/toolbar-split-menu';
import { MenuBar } from '@/ui/menu-bar';
import { loadWebFonts, resolveCanvasKitFontPlan } from '@/core/font-loader';
import { assertCanvasKitImageReplay, withCanvasKitSurfaceBlockers } from '@/core/canvaskit-document-preflight';
import { loadExtensionViewerSettings, type ExtensionViewerSettings } from '@/core/extension-settings';
import { CommandRegistry } from '@/command/registry';
import { AutomationHost } from '@/automation/host';
import { getChromeVisibility, setChromeVisibility } from '@/automation/chrome';
import type { ChromeVisibility } from '@/automation/types';
import { PluginHostRegistry } from '@/plugin/host';
import type { StudioPlugin } from '@/plugin/types';
import { CommandDispatcher } from '@/command/dispatcher';
import type { EditorContext, CommandServices, EditorEditMode } from '@/command/types';
import { defaultShortcuts, matchShortcut } from '@/command/shortcut-map';
import { handleDocumentSelectAllShortcut, isTextEditingTarget } from '@/command/document-shortcut-guard';
import { confirmSaveBeforeReplacingDocument, fileCommands, flushDeferredPaginationBeforeExplicitOutput } from '@/command/commands/file';
import { exportDocumentWithReportForFormat } from '@/command/save-document-format';
import { editCommands } from '@/command/commands/edit';
import { syncClipMenu, syncTextMarkMenu, syncToolboxMenu, viewCommands } from '@/command/commands/view';
import { formatCommands } from '@/command/commands/format';
import { insertCommands } from '@/command/commands/insert';
import { tableCommands } from '@/command/commands/table';
import { pageCommands } from '@/command/commands/page';
import { toolCommands } from '@/command/commands/tool';
import { installPwaFileHandling, type FileHandlingWindowLike } from '@/command/pwa-file-handling';
import {
  isSupportedDocumentFileName,
  documentFileInputAccept,
  unsupportedDocumentMessage,
  type FileSystemFileHandleLike,
} from '@/command/file-system-access';
import { forgetConvertedHmlSaveHandle, forgetConvertedPdfSaveHandle } from '@/command/save-target';
import { ContextMenu } from '@/ui/context-menu';
import { CommandPalette } from '@/ui/command-palette';
import { MODAL_DIALOG_CLOSED_EVENT } from '@/ui/dialog';
import { showHmlImportWarning } from '@/ui/hml-import-warning';
import { showToast } from '@/ui/toast';
import { addRecentDoc, listRecentDocs } from '@/recent/recent-store';
import { showDropConfirmDialog } from '@/ui/drop-confirm-dialog';
import { showHwpPasswordDialog } from '@/ui/hwp-password-dialog';
import {
  EMBED_HIDDEN_EDIT_COMMAND_IDS,
  EMBED_HIDDEN_FILE_COMMAND_IDS,
  isEmbedSwallowedFileShortcut,
  resolveChromeModeRequest,
} from '@/ui/chrome-mode';
import { initRhwpDev } from '@/core/rhwp-dev';
import { DocumentDirtyState } from '@/core/document-dirty-state';
import { initThemeSync, setThemeMode, getThemeMode, getEffectiveTheme } from '@/core/theme';
import { maybeShowSkinOnboarding } from '@/ui/skin-onboarding-dialog';
import { analyzeDocumentFonts } from '@/core/document-font-status';
import { clearDeclaredLocalPrograms } from '@/core/declared-font-environment';
import { showLocalFontsModalIfNeeded } from '@/ui/local-fonts-modal';
import { setDocumentFontSubstitutions } from '@/core/font-substitution';
import {
  clearStoredLocalFonts,
  detectLocalFonts,
  getLocalFontState,
  localFontNamesIntersect,
  loadStoredLocalFonts,
  resolveLocalFont,
  resolveRendererLocalFont,
} from '@/core/local-fonts';
import { userSettings } from '@/core/user-settings';
import { AutosaveManager, type AutosaveScheduleSettings, type AutosaveStatus } from '@/recovery/autosave-manager';
import { clearAutosaveDrafts, deleteAutosaveDraft, getAutosaveDraft, listAutosaveDrafts, type AutosaveDraft } from '@/recovery/autosave-store';
import { recoveryFileName } from '@/recovery/recovery-format';
import { showAutosaveRecoveryDialog } from '@/recovery/recovery-ui';
import { CellSelectionRenderer } from '@/engine/cell-selection-renderer';
import { cellSelectionPhaseLabel, type CellSelectionPhase } from '@/engine/cell-selection-phase';
import { TableObjectRenderer } from '@/engine/table-object-renderer';
import { TableResizeRenderer } from '@/engine/table-resize-renderer';
import { Ruler } from '@/view/ruler';
import { detectPlatformKind } from '@/engine/navigation-keymap';
import {
  headerFooterApplyToLabel,
  parseHeaderFooterModeChanged,
} from '@/engine/header-footer-mode';
import {
  percentToZoomSliderPosition,
  zoomPercentShortcutTitle,
  zoomSliderPositionToPercent,
} from '@/view/zoom-status-controls';
import { RendererSession, type RendererSessionDiagnostics } from '@/view/renderer-session';
import {
  resolveCanvasKitRenderModeRequest,
  resolveCanvasKitSurfaceRequest,
  resolveRenderBackendRequest,
  resolveRenderProfile,
  type RenderBackendFallbackReason,
} from '@/view/render-backend';
import { normalizeZoomFitMode, resolveZoomFitZoom, type ZoomFitMode } from '@/view/zoom-fit';
import { CENTER_ZOOM_ANCHOR } from '@/view/zoom-anchor';
import { withBusyCursor } from '@/view/busy-cursor';
import { formatPageIndicator } from '@/view/page-indicator';
import { installEmbedRuntime } from '@/embed/runtime';
import { StudioInitializationError } from '@/core/studio-init';
import { HostPasswordSave } from '@/embed/host-password-save';
import { PasswordSaveError } from '../../npm/editor/password-save-contract.js';
import { subscribeFieldChanges } from '@/embed/field-events';
import type { EmbedRendererRuntimeRequestV1 } from '@/embed/rpc-router';
import { enrichFontDecisionTrace } from '@/core/font-decision-trace';
import { DocumentAgentController } from '@/document-agent/controller';
import { initI18n, t, bindLocaleText, localizeText, captureLocaleText } from '@/i18n/index.ts';
import { SidePanelController, createDomSidePanelView } from '@/view/side-panel-host';
import { navigateToSearchHit } from '@/ui/find-dialog';
import { DesktopHost, getDesktopTransport, isDesktopFormat, type DesktopState } from '@/desktop/desktop-host';

// 언어팩 초기화 — 정적 마크업의 라벨을 결정된 로케일로 갱신한다. 카탈로그에 없는 키는
// 원문(ko)으로 물러나므로 번역이 없는 상태에서도 화면은 도입 전과 같다.
initI18n();

const desktopTransport = getDesktopTransport(window);

const wasm = new WasmBridge();
installDocumentTitle(wasm);
const eventBus = new EventBus();
const documentState = new DocumentDirtyState(eventBus);
installCommandErrorGlobalRouting(window);
// WKWebView 등 직접 호스트는 EventTarget을 구독하고 이 조회로 현재 문서 세션을 확인한다.
Object.defineProperty(window, 'rhwpCommandErrors', { value: Object.freeze({
  capability: 'command-error-v1',
  isHandledError: (error: unknown) => error instanceof StudioCommandError,
  inspect: inspectCommandError,
  getState: () => inputHandler?.getCommandErrorState() ?? null,
}), configurable: true });
if (!desktopTransport) documentState.installBeforeUnload(window);
const autosaveManager = new AutosaveManager({
  exportBytes: () => wasm.exportHwp(),
  // No plaintext persistence: protected documents need a session-only recovery key.
  isRecoveryBlocked: () => wasm.requiresPasswordForSave && !wasm.recoveryCipher,
  isDocumentBusy: () => canvasView?.hasPendingDocumentRefresh ?? false,
  protectDraft: async draft => {
    if (!wasm.requiresPasswordForSave) return draft;
    const cipher = wasm.recoveryCipher;
    if (!cipher) throw new Error('RECOVERY_LOCKED');
    return cipher.protect(draft);
  },
  schedule: autosaveScheduleFromUserSettings(),
  onStatus: handleAutosaveStatus,
});
autosaveManager.connect(eventBus);
autosaveManager.trackActivity(document);
wasm.onRecoveryProtectionChanged = () => { void autosaveManager.discardCurrentDraft('protection-changed'); };
initThemeSync((effective, mode) => {
  eventBus.emit('theme-changed', { mode, effective });
  eventBus.emit('command-state-changed');
});
// 저장된 도구 상자(기본/서식) 보이기·숨기기 복원 — 문서 로드와 무관하고, WASM 초기화보다
// 먼저 반영해야 숨긴 도구 모음이 잠깐 보였다 사라지지 않는다(모듈 스크립트라 DOM 은 이미 파싱됨).
syncToolboxMenu();
const iconToolbarScroller = initIconToolbarScroller(document.getElementById('icon-toolbar'));
initStyleToolbarOverflow(document.getElementById('style-bar'));

/**
 * 호스트 저장 완료 통지 (#2660).
 *
 * 호스트가 내보내기 바이트의 영속화(업로드/핸드오프)를 마친 뒤 호출한다.
 * draft 삭제 "완료"까지 await하므로, resolve 이후 팝업을 닫아도 IndexedDB
 * 삭제가 잘리지 않는다. export 시점에는 호출하지 않는다(실패 시 백업 보존).
 */
async function completeHostSave(fileName?: string): Promise<{ ok: true; wasDirty: boolean }> {
  const wasDirty = documentState.isDirty();
  if (fileName) wasm.fileName = fileName;
  documentState.markClean('host-save');
  await autosaveManager.discardCurrentDraft('host-save');
  return { ok: true, wasDirty };
}

// 호스트 통합용 공개 API — 팝업/포크 등 SDK 없이 스튜디오 페이지 안에서 통합하는
// 호스트를 위해 프로덕션 빌드에도 항상 노출한다 (iframe 호스트는 embed RPC 사용).
(window as any).rhwpStudio = {
  notifySaved: (fileName?: string) => completeHostSave(fileName),
  links: { setHandler: setLinkHostHandler },
  forms: { setActionsEnabled: setFormActionsEnabled },
  fonts: { setProvider: setHostFontProvider, getState: getHostFontState },
};

// E2E 테스트용 전역 노출 (개발 모드 전용)
if (import.meta.env.DEV) {
  (window as any).__wasm = wasm;
  (window as any).__eventBus = eventBus;
  (window as any).__documentState = documentState;
  (window as any).__autosaveManager = autosaveManager;
  (window as any).__theme = { getThemeMode, getEffectiveTheme, setThemeMode };
  (window as any).__localFonts = {
    clearStoredLocalFonts,
    detectLocalFonts,
    getLocalFontState,
    resolveLocalFont,
  };
  initRhwpDev(wasm);
}
let canvasView: CanvasView | null = null;
let viewportSession: import('./view/viewport-document-session').ViewportDocumentSession | undefined;

function retireViewportSession(): void {
  viewportSession?.close();
  viewportSession = undefined;
}
let inputHandler: InputHandler | null = null;
let documentAgent: DocumentAgentController | null = null;
let toolbar: Toolbar | null = null;
let ruler: Ruler | null = null;
let rendererSession: RendererSession | null = null;
let editMode: EditorEditMode = 'normal';
let rendererRuntimeRequest: EmbedRendererRuntimeRequestV1 | null = null;
let renderBackendFallbackReason: RenderBackendFallbackReason | null = null;
let rendererInitializationError: string | null = null;
let rendererInitialized = false;
let startupDocumentFlow: Promise<void> | undefined;
let desktopHost: DesktopHost | undefined;
let extensionViewerSettings: ExtensionViewerSettings = {
  disableExternalWebFonts: false,
};
/** DEV 동적 런타임의 realm 단위 해제선. 현재 Studio에는 뷰 교체 경로가 없어 호출하지 않는다. */
let stopDevelopmentRenderRuntime: (() => void) | null = null;

/**
 * 개발 전용 렌더 교체를 앱 조립점에서만 시작한다 (#4636, #4641).
 *
 * `WasmBridge`는 wasm 초기화와 문서 소유만, `CanvasView`는 화면 수명만 맡는다. 개발 소켓과
 * 리비전 감시는 여기서 DEV 동적 import로만 만들고 문서 리비전이 아닌 렌더 코드가 바뀌면 현재
 * 뷰를 직접 다시 그린다. 이 함수 전체는 production build에서 제거돼 runtime chunk도 남지 않는다.
 */
async function startDevelopmentRenderRuntime(): Promise<void> {
  if (!import.meta.env.DEV || stopDevelopmentRenderRuntime || !canvasView) return;
  try {
    const runtime = await import('@/core/subsecond-runtime');
    stopDevelopmentRenderRuntime = runtime.startDevelopmentRenderRuntime(
      wasm.getWasmModuleExports(),
      () => wasm.borrowDocumentHandle(),
      () => canvasView?.refreshPages(),
      { measureHeapBytes: () => wasm.getWasmLinearMemoryBytes() },
    );
  } catch (error) {
    // 개발 편의 기능 실패가 문서 편집기 초기화를 막으면 안 된다.
    log.warn('[main] 개발용 렌더 코드 교체를 시작하지 못했습니다:', error);
  }
}


// ─── UI chrome 프로파일 (#4564) ─────────────────────────────
// 문서 수명주기(열기/저장)를 호스트가 소유하는 임베드 구성용 opt-in 스위치.
// 파라미터가 없거나 미지원 값이면 full — 기존 표면 그대로다.
const chromeModeRequest = resolveChromeModeRequest(window.location.search);
const chromeMode = chromeModeRequest.mode;
if (chromeModeRequest.unsupportedReason) {
  log.warn(
    `[main] 지원하지 않는 chrome 값입니다: ${chromeModeRequest.requested}; full 프로파일을 사용합니다.`,
  );
}

// ─── 커맨드 시스템 ─────────────────────────────
const registry = new CommandRegistry();

function getContext(): EditorContext {
  const hasDoc = wasm.pageCount > 0;
  const canEditFormField = inputHandler?.canEditCurrentFormField() ?? false;
  const isFormMode = editMode === 'form';
  return {
    hasDocument: hasDoc,
    hasSelection: inputHandler?.hasSelection() ?? false,
    hasCopiedFormat: inputHandler?.hasCopiedFormat() ?? false,
    inTable: inputHandler?.isInTable() ?? false,
    inCellSelectionMode: inputHandler?.isInCellSelectionMode() ?? false,
    hasMultiCellSelection: inputHandler?.hasMultiCellSelection() ?? false,
    hasTableTransposeClipboard: wasm.hasTableTransposeClipboard(),
    inTableObjectSelection: inputHandler?.isInTableObjectSelection() ?? false,
    inPictureObjectSelection: inputHandler?.isInPictureObjectSelection() ?? false,
    inField: inputHandler?.isInField() ?? false,
    isEditable: !isFormMode || canEditFormField,
    editMode,
    isFormMode,
    canEditFormField,
    canUndo: inputHandler?.canUndo() ?? false,
    canRedo: inputHandler?.canRedo() ?? false,
    zoom: canvasView?.getViewportManager().getZoom() ?? 1.0,
    showControlCodes: wasm.getShowControlCodes(),
    showParagraphMarks: wasm.getShowParagraphMarks(),
    isDirty: documentState.isDirty(),
    sourceFormat: hasDoc ? (wasm.getSourceFormat() as 'hwp' | 'hwpx' | 'hml' | 'pdf') : undefined,
  };
}

function setEditMode(mode: EditorEditMode): void {
  editMode = mode;
  inputHandler?.setEditMode(mode);
  document.documentElement.dataset.editMode = mode;
  document.querySelectorAll('[data-cmd="view:form-mode"]').forEach(el => {
    el.classList.toggle('active', mode === 'form');
  });
  localizeText(sbMessage(), mode === 'form' ? 'ui.sbMessage.formMode' : 'ui.sbMessage.editMode');
  eventBus.emit('edit-mode-changed', mode);
  eventBus.emit('command-state-changed');
}

const commandServices: CommandServices = {
  eventBus,
  wasm,
  documentState,
  get desktopFiles() { return desktopHost; },
  getContext,
  getInputHandler: () => inputHandler,
  getViewportManager: () => canvasView?.getViewportManager() ?? null,
  gotoPage: (globalPage) => canvasView?.gotoPage(globalPage) ?? false,
  refreshDocumentStatus: () => {
    localizeText(sbMessage(), 'ui.sbMessage.filePages', { p1: wasm.fileName, p2: wasm.pageCount });
  },
  setEditMode,
};

const dispatcher = new CommandDispatcher(registry, commandServices, eventBus);

// 자동화 표면 — 외부 JavaScript 가 커맨드·메뉴를 다루는 자리. 실행은 메뉴·툴바·키보드와 같은
// dispatcher 를 타므로 게이트가 갈리지 않는다. 메뉴 컨테이너는 이 시점에 아직 없을 수 있어
// 함수로 넘긴다.
const automation = new AutomationHost({
  registry,
  dispatcher,
  getContext,
  getMenuContainer: () => document.getElementById('menu-bar'),
});
(window as any).rhwpStudio.automation = automation;

/**
 * 플러그인 allowlist.
 *
 * **프로덕션에서는 비어 있다** — 임의 URL 로드 경로를 만들지 않는다는 계약이고, 여기서 거절하면
 * 호스트가 `PLUGIN_NOT_ALLOWED` 로 답한다. 개발 빌드에만 계약 검증용 시험 플러그인이 있다.
 */
async function resolvePlugin(id: string): Promise<StudioPlugin> {
  // `__RHWP_HWPCTRL__` 이 false 인 빌드에서는 이 분기가 통째로 사라진다 — 청크도, npm 패키지
  // 의존도 남지 않는다. studio 만 떼어 배포하는 구성이다(`RHWP_WITHOUT_HWPCTRL=1`).
  if (__RHWP_HWPCTRL__ && id === 'hwpctrl') {
    // 번들에 있는 이름만 허용한다. 동적 import 라 올리지 않으면 코드도 로드되지 않는다.
    return (await import('@rhwp/hwpctrl/studio-plugin')).hwpctrlStudioPlugin as StudioPlugin;
  }
  // `RHWP_WITHOUT_AI=1` 빌드에서는 이 분기와 AI 청크·SDK 가 통째로 사라진다.
  if (__RHWP_AI__ && id === 'ai-assistant') {
    return (await import('@/ai/plugin')).createAiAssistantPlugin((page) => {
      const canvas = document.createElement('canvas');
      const { width, height } = wasm.getPageInfo(page);
      const scale = Math.min(1, 1100 / Math.max(width, height));
      wasm.renderPageToCanvas(page, canvas, scale);
      const url = canvas.toDataURL('image/png');
      return url.startsWith('data:image/png;base64,') ? url.slice('data:image/png;base64,'.length) : undefined;
    });
  }
  if (import.meta.env.DEV && id === 'dev-probe') {
    return (await import('@/plugin/dev-probe-plugin')).devProbePlugin;
  }
  throw new Error(`허용되지 않은 플러그인: ${id}`);
}

/**
 * 오른쪽 패널 자리. embed 모드에는 두지 않는다 — 문서를 어디로 보낼지는 embed 호스트가 정한다.
 */
const sidePanelRoot = document.getElementById('side-panel-host');
const sidePanels = chromeMode !== 'embed' && sidePanelRoot
  ? new SidePanelController(createDomSidePanelView(
    sidePanelRoot,
    t('ui.sidePanel.close'),
    () => document.getElementById('scroll-container')?.focus(),
  ))
  : undefined;
if (sidePanels) {
  const close = sidePanelRoot?.querySelector('.spl-close');
  close?.setAttribute('data-i18n-title', 'ui.sidePanel.close');
  close?.setAttribute('data-i18n-aria-label', 'ui.sidePanel.close');
  document.addEventListener('rhwp-locale-changed', () => sidePanels.refreshLocale());
}

const plugins = new PluginHostRegistry({
  wasm,
  automation,
  eventBus,
  getInputHandler: () => inputHandler,
  loadDocument: (bytes, fileName) => loadBytes(bytes, fileName ?? 'document.hwp', null),
  createBlankDocument: async (options) => {
    if (options?.confirmUnsaved && !await canReplaceCurrentDocument()) return false;
    await createNewDocument();
    return true;
  },
  resolve: resolvePlugin,
  sidePanels,
  selectTextRange: (range) => {
    if (!inputHandler) return false;
    navigateToSearchHit(inputHandler, {
      found: true,
      sec: range.section,
      para: range.paragraph,
      charOffset: range.charOffset,
      length: range.length,
      ...(range.cell ? {
        cellContext: {
          parentPara: range.cell.parentPara, ctrlIdx: range.cell.controlIndex,
          cellIdx: range.cell.cellIndex, cellPara: range.cell.cellPara,
        },
      } : {}),
    });
    return true;
  },
});
(window as any).rhwpStudio.plugins = plugins;

// 모든 내장 커맨드 등록. embed 프로파일에서는 문서 수명주기 커맨드를 등록하지 않는다 —
// registerAll이 메뉴 클릭·단축키·전역 단축키·커맨드 팔레트가 모두 지나는 choke point라
// 이 필터 하나로 충분하다. 파일 수명주기 커맨드에 더해 edit:compare-documents도 거른다:
// 비교 실행이 오른쪽 문서를 현재 에디터에 로드하는, 호스트가 감지할 수 없는 문서 교체
// 진입점이다. shortcut-map의 파일 매핑은 그대로 둔다: 매핑이 남아야 Ctrl+S/Ctrl+P가
// preventDefault로 계속 삼켜져 브라우저 저장/인쇄 대화상자로 빠지지 않는다.
// Ctrl+Shift+S의 셀 블록 문맥 라우터도 Save As가 미등록이면 이벤트만 소비하므로
// table:block-sum으로 폴스루하지 않는다. 미등록 커맨드 dispatch는 무해하게 false를 반환한다.
registry.registerAll(
  chromeMode === 'embed'
    ? fileCommands.filter((cmd) => !EMBED_HIDDEN_FILE_COMMAND_IDS.includes(cmd.id))
    : fileCommands,
);
registry.registerAll(
  chromeMode === 'embed'
    ? editCommands.filter((cmd) => !EMBED_HIDDEN_EDIT_COMMAND_IDS.includes(cmd.id))
    : editCommands,
);
registry.registerAll(viewCommands);
registry.registerAll(formatCommands);
registry.registerAll(insertCommands);
registry.registerAll(tableCommands);
registry.registerAll(pageCommands);
registry.registerAll(toolCommands);

/**
 * embed 프로파일의 메뉴·도구막대 정리 — index.html은 그대로 두고 부트 시 런타임에
 * 제거한다(기본 full 프로파일의 정적 마크업·테스트에 무회귀). 숨김 커맨드를 참조하는
 * 모든 표면(파일 메뉴 항목, 편집 메뉴의 문서 비교, 도구막대 버튼·split 메뉴 항목)을
 * data-cmd로 일괄 제거한다. 모듈 스크립트는 문서 파스 후 실행되므로 이 시점의 톱레벨
 * DOM 접근은 안전하고, MenuBar는 이후 initialize()에서 정리된 DOM을 읽는다.
 * `#file-input`은 커맨드 표면이 아니라 입력 채널이므로 건드리지 않는다 —
 * setupFileInput이 존재를 전제한다.
 */
function pruneEmbedChrome(): void {
  for (const id of [...EMBED_HIDDEN_FILE_COMMAND_IDS, ...EMBED_HIDDEN_EDIT_COMMAND_IDS]) {
    document.querySelectorAll(`[data-cmd="${id}"]`).forEach((item) => item.remove());
  }
  const dropdown = document.querySelector('.menu-item[data-menu="file"] .menu-dropdown');
  if (!dropdown) return;
  dropdown.querySelectorAll('.md-sub[data-recent]').forEach((sub) => sub.remove());
  // 고아가 된 구분선 정리: 선행 항목이 없거나 구분선끼리 연속이면 제거하고,
  // 말단에 남은 구분선도 제거한다.
  dropdown.querySelectorAll('.md-sep').forEach((sep) => {
    const prev = sep.previousElementSibling;
    if (!prev || prev.classList.contains('md-sep')) sep.remove();
  });
  const last = dropdown.lastElementChild;
  if (last?.classList.contains('md-sep')) last.remove();
}
if (chromeMode === 'embed') pruneEmbedChrome();

if (chromeMode === 'embed') {
  // 문서 로드 전에는 InputHandler가 없어 shortcut-map 경로가 저장·인쇄 단축키를
  // 삼키지 못하고 브라우저 저장/인쇄 대화상자로 빠진다. 초기화를 기다리지 않는
  // 모듈 최상위 등록이라 WASM 로딩 중에도 새지 않고, capture 단계라 다이얼로그
  // 등의 stopPropagation보다 먼저 돌며, preventDefault만 한다 — 대상 커맨드는
  // embed에서 미등록이고, InputHandler 활성 시의 중복 preventDefault는 무해하다.
  document.addEventListener('keydown', (e) => {
    if (isEmbedSwallowedFileShortcut(e)) e.preventDefault();
  }, true);
}

// 상태 바 요소
const sbMessage = () => document.getElementById('sb-message')!;
const sbPage = () => document.getElementById('sb-page')!;
const sbSection = () => document.getElementById('sb-section')!;
const sbZoomVal = () => document.getElementById('sb-zoom-val')!;
let autosaveStatusRestoreTimer: ReturnType<typeof setTimeout> | null = null;
let autosavePreviousMessage: (() => string) | null = null;

function autosaveScheduleFromUserSettings(): AutosaveScheduleSettings {
  const settings = userSettings.getAutosaveSettings();
  return {
    recoveryEnabled: settings.recoveryEnabled,
    recoveryIntervalMs: settings.recoveryIntervalMinutes * 60_000,
    idleEnabled: settings.idleSaveEnabled,
    idleDelayMs: settings.idleDelaySeconds * 1_000,
  };
}

function handleAutosaveStatus(status: AutosaveStatus): void {
  const message = document.getElementById('sb-message');
  if (!message) return;
  if (autosaveStatusRestoreTimer) {
    clearTimeout(autosaveStatusRestoreTimer);
    autosaveStatusRestoreTimer = null;
  }

  if (status.state === 'saving') {
    if (autosavePreviousMessage === null) {
      autosavePreviousMessage = captureLocaleText(message);
    }
    localizeText(message, 'ui.main.xa33c920f2');
    return;
  }

  const restoreTarget = autosavePreviousMessage
    ?? (status.state === 'blocked' ? captureLocaleText(message) : null);
  autosavePreviousMessage = null;
  let nextMessage: () => string;
  if (status.state === 'saved') {
    nextMessage = () => t(status.encrypted ? 'status.autosave.encryptedComplete' : 'status.autosave.complete', { size: formatBytes(status.byteLength) });
  } else if (status.state === 'blocked') {
    // 실패가 아니라 의도된 차단이므로 구분해서 알린다 (#5992).
    nextMessage = () => t('ui.main.x81a73a9e7');
  } else {
    nextMessage = () => t('ui.main.x31fac26fa');
  }
  bindLocaleText(message, nextMessage);
  if (restoreTarget !== null && restoreTarget() !== nextMessage()) {
    autosaveStatusRestoreTimer = setTimeout(() => {
      if (message.textContent === nextMessage()) {
        bindLocaleText(message, restoreTarget);
      }
      autosaveStatusRestoreTimer = null;
    }, status.state === 'saved' ? 1_600 : 4_000);
  }
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const kib = bytes / 1024;
  if (kib < 1024) return `${kib.toFixed(1)} KiB`;
  return `${(kib / 1024).toFixed(1)} MiB`;
}

const supersededOpen = new Error('새 문서 열기가 시작되었습니다.');
const documentOpenSession = new DocumentOpenSession(supersededOpen);
// 파싱된 문서와 편집 준비를 끝낸 문서는 다를 수 있다.
let pendingInitialization: { generation: number; signal: AbortSignal } | null = null;

function beginDocumentOpen(): AbortSignal {
  const signal = documentOpenSession.begin();
  viewportSession?.setReplacementPending(true);
  return signal;
}

function finishDocumentOpen(signal: AbortSignal): void {
  documentOpenSession.finish(signal);
  // A superseded open must never reactivate the editor while its successor is loading.
  if (documentOpenSession.signal === signal) viewportSession?.setReplacementPending(false);
}

async function updateLoadProgress(percent: number, label: string, signal: AbortSignal, status: HTMLElement | null = sbMessage()): Promise<void> {
  signal.throwIfAborted();
  if (!status) return;
  const safePercent = Math.max(0, Math.min(100, Math.round(percent)));
  status.textContent = t('ui.main.x5588194c6', { p1: String(safePercent), p2: String(label) });
  await waitForNextPaint();
  signal.throwIfAborted();
}

/**
 * CanvasKit은 browser CSS font fallback을 사용하지 않는다. 첫 replay의 preflight가 요구한
 * face는 prepareCanvasKitDocument에서 먼저 준비하고, 여기서는 문서 전체 face 및 사용자가
 * 새로 승인한 local face를 보충한 뒤 현재 뷰만 다시 그린다.
 */
function prepareCanvasKitLocalFonts(fontNames: readonly string[] | undefined, refresh = false): void {
  const renderer = canvasView?.getRenderBackend() === 'canvaskit'
    ? rendererSession?.getCanvasKitRenderer() ?? null
    : null;
  if (!renderer || (!fontNames?.length && !refresh)) return;
  const requestedFonts = [...(fontNames ?? [])];
  void (async () => {
    await loadStoredLocalFonts();
    await renderer.prepareLocalFonts(requestedFonts, { refresh });
    if (
      renderer === rendererSession?.getCanvasKitRenderer()
      && canvasView?.getRenderBackend() === 'canvaskit'
    ) {
      // 등록 성공 여부와 관계없이 pending 진단이 끝난 상태를 page snapshot에 반영한다.
      eventBus.emit('document-view-changed');
    }
  })().catch((error) => {
    log.warn('[CanvasKit] 로컬 Typeface 준비 실패, 기본 fallback으로 계속 표시합니다:', error);
  });
}

async function initialize(): Promise<void> {
  const msg = sbMessage();
  try {
    extensionViewerSettings = await loadExtensionViewerSettings();
    // #11268: 확장 옵션의 뷰어 로그 수준 — URL·수동 지정이 없을 때만 기본값을 대체한다.
    if (extensionViewerSettings.viewerLogLevel) {
      applyExternalDefaultLevel(extensionViewerSettings.viewerLogLevel);
    }
    if (extensionViewerSettings.disableExternalWebFonts) {
      log.info('[main] 외부 웹폰트 사용 안 함 옵션이 켜져 있습니다.');
    }
    msg.textContent = extensionViewerSettings.disableExternalWebFonts
      ? t('ui.main.xa9387159b')
      : t('ui.main.xc5775c3b8');
    performance.mark('rhwp:boot:webfonts:start');
    await loadWebFonts([], undefined, extensionViewerSettings);  // CSS @font-face 등록 + CRITICAL 폰트만 로드
    performance.mark('rhwp:boot:webfonts:done');
    performance.measure('rhwp:boot:webfonts', 'rhwp:boot:webfonts:start', 'rhwp:boot:webfonts:done');
    msg.textContent = t('ui.main.x87d5df281');
    await wasm.initialize();
    if (import.meta.env.DEV) {
      initRhwpDev(wasm);
    }
    const renderBackendRequest = resolveRenderBackendRequest(window.location.search);
    const canvaskitModeRequest = resolveCanvasKitRenderModeRequest(window.location.search);
    const canvaskitMode = canvaskitModeRequest.mode;
    const canvaskitSurfaceRequest = resolveCanvasKitSurfaceRequest(window.location.search);
    const renderProfile = resolveRenderProfile(window.location.search);
    // Each renderer decision owns a fresh report (document/edit/resource revision).
    // Share declarations only; local/host availability is resolved again after preparation.
    const documentFontUsage = new WeakMap<CanvasKitDocumentPreflight, DocumentCanvasKitFontUsage[]>();
    const documentFontRequirements = (report: CanvasKitDocumentPreflight) => {
      const required = report.requiredFontFamilies;
      if (!report.complete || required.length === 0) return required;
      let usage = documentFontUsage.get(report);
      if (!usage) {
        // 설치된 대체 후보가 있을 때만 숫자와 전용 슬롯을 구분한다.
        const needsEquationUsage = required.includes(LEGACY_EQUATION_FAMILY)
          && !resolveRendererLocalFont(LEGACY_EQUATION_FAMILY)
          && !!resolveRendererLocalFont('HyhwpEQ');
        if (!needsEquationUsage && !wasm.getDocumentInfo().fontSubstitutions?.length) return required;
        function* pageTrees() {
          for (let page = 0; page < wasm.pageCount; page++) {
            yield wasm.getPageLayerTreeObject(page, renderProfile, { forScreenReplay: true });
          }
        }
        usage = collectDocumentCanvasKitFontUsage(pageTrees());
        documentFontUsage.set(report, usage);
      }
      return resolveDocumentCanvasKitFontUsage(required, usage);
    };
    const diagnosticsBackendRequest: EmbedRendererRuntimeRequestV1['backend'] =
      renderBackendRequest.backend === 'auto'
        ? { ...renderBackendRequest, backend: 'canvas2d' }
        : { ...renderBackendRequest, backend: renderBackendRequest.backend };
    rendererRuntimeRequest = {
      backend: diagnosticsBackendRequest,
      canvaskitMode: canvaskitModeRequest,
      canvaskitSurface: canvaskitSurfaceRequest,
      renderProfile,
    };
    if (renderBackendRequest.unsupportedReason) {
      log.warn(
        `[main] 지원하지 않는 renderer 값입니다: ${renderBackendRequest.requested}; Canvas2D를 사용합니다.`,
      );
    }
    if (canvaskitModeRequest.unsupportedReason) {
      log.warn(
        `[main] 지원하지 않는 CanvasKit mode입니다: ${canvaskitModeRequest.requested}; default를 사용합니다.`,
      );
    }
    renderBackendFallbackReason = renderBackendRequest.unsupportedReason ?? null;
    rendererSession = new RendererSession(
      renderBackendRequest,
      canvaskitModeRequest,
      canvaskitSurfaceRequest,
      renderProfile,
      async (mode, surface) => {
        msg.textContent = t('ui.main.xc14da1d86');
        const { CanvasKitLayerRenderer } = await import('@/view/canvaskit-renderer');
        return CanvasKitLayerRenderer.create(mode, surface, {
          requirePreparedFontFamilies: true,
        });
      },
      {
        transformCanvasKitPreflight(report) {
          if (!report.complete) return report;
          const plan = resolveCanvasKitFontPlan(
            documentFontRequirements(report),
            extensionViewerSettings,
          );
          const blockers = plan.unavailableFonts.map(font => `fontUnavailable:${font}`);
          const transformed = withCanvasKitSurfaceBlockers(report, blockers);
          const usage = documentFontUsage.get(report);
          if (usage) documentFontUsage.set(transformed, usage);
          return transformed;
        },
        async prepareCanvasKitDocument(renderer, report) {
          if (hasHostFontProvider()) {
            const documentGeneration = wasm.documentGeneration;
            const generation = getHostFontState().generation;
            await prepareHostFontCatalog();
            if (generation !== getHostFontState().generation || documentGeneration !== wasm.documentGeneration) return;
            const records = new Map<string, LocalFontRecord>();
            for (let page = 0; page < wasm.pageCount; page++) {
              for (const record of collectHostFontRequests(wasm.getPageLayerTreeObject(page, renderProfile, { forScreenReplay: true }))) {
                records.set(localFontFaceKey(record), record);
              }
            }
            await renderer.prepareHostFonts([...records.values()],
              (bytes, faceIndex) => wasm.prepareOrdinaryTextFont(bytes, faceIndex));
          }
          // Explicit selection bypasses auto eligibility, not resource preparation.
          const fontRequirements = report ?? wasm.getCanvasKitDocumentPreflight(
            canvaskitModeRequest.mode,
            renderProfile,
          );
          if (!fontRequirements.complete) {
            throw new Error('CanvasKit 문서 글꼴 요구 목록이 완전하지 않습니다');
          }
          assertCanvasKitImageReplay(fontRequirements);
          let requiredFontFamilies: readonly string[] = fontRequirements.requiredFontFamilies;
          try {
            // 저장된 Local Font Access 권한이 있으면 첫 replay부터 원 face의 SFNT bytes를
            // CanvasKit에 전달한다. CSS local()에서 EBDT face가 두부로 바뀌는 경로를 타지 않는다.
            await loadStoredLocalFonts();
            requiredFontFamilies = documentFontRequirements(fontRequirements);
            await renderer.prepareLocalFonts(requiredFontFamilies);
          } catch (error) {
            // 로컬 권한이 만료됐거나 face 읽기에 실패해도 portable bundled face로 계속 연다.
            log.warn(
              '[CanvasKit] 저장된 로컬 Typeface 사전 준비 실패, bundled fallback으로 계속합니다:',
              error,
            );
          }
          const plan = resolveCanvasKitFontPlan(
            requiredFontFamilies,
            extensionViewerSettings,
          );
          const unavailableFonts = plan.unavailableFonts.filter(
            family => !renderer.hasPreparedFontFamily(family),
          );
          if (unavailableFonts.length > 0) {
            throw new Error(`CanvasKit font family가 준비되지 않았습니다: ${unavailableFonts.join(', ')}`);
          }
          await renderer.prepareBundledFonts(plan.sources);
        },
      },
    );
    msg.textContent = t('ui.main.xff600b3ff');

    const container = document.getElementById('scroll-container')!;
    canvasView = new CanvasView(
      container,
      wasm,
      eventBus,
      rendererSession,
    );
    await startDevelopmentRenderRuntime();

    // [#3313] 외부 연결 그림(HWP3 pic_type=0)의 비동기 주입이 첫 렌더 이후에 끝나면
    // 화면이 이전 프레임(그림 없는 상태)에 머무른다. 주입 완료 시 뷰 문서를 다시
    // 로드해 페이지 트리를 재구성한다 — dirty 마킹 없는 뷰 전용 갱신.
    wasm.onExternalImagesInjected = () => {
      void canvasView?.loadDocument().catch(showLoadErrorUnlessCancelled);
    };

    // 눈금자 초기화
    ruler = new Ruler(
      document.getElementById('h-ruler') as HTMLCanvasElement,
      document.getElementById('v-ruler') as HTMLCanvasElement,
      container,
      eventBus,
      wasm,
      canvasView.getVirtualScroll(),
      canvasView.getViewportManager(),
    );

    inputHandler = new InputHandler(
      container, wasm, eventBus,
      canvasView.getVirtualScroll(),
      canvasView.getViewportManager(),
    );
    installMemoMarkers(container, canvasView, wasm, eventBus,
      (memoId, compose) => dispatcher.dispatch('insert:comment', { memoId, compose }));
    inputHandler.configureCommandErrors({
      isDirty: () => documentState.isDirty(),
      render: () => canvasView!.refreshDocumentAgentMutation(),
      publish: (payload: CommandErrorV1) => {
        window.dispatchEvent(new CustomEvent('rhwp-command-error', { detail: payload }));
        eventBus.emit('command-error', payload);
        if (payload.documentSessionId !== inputHandler?.getCommandErrorState()?.documentSessionId) return;
        showToast({ message: payload.recovery === 'succeeded'
          ? t('ui.main.xbf659ce1d')
          : t('ui.main.x363f009e1') });
      },
    });
    inputHandler.setEditMode(editMode);
    documentAgent?.dispose();
    documentAgent = new DocumentAgentController({
      wasm,
      input: inputHandler,
      eventBus,
      isDirty: () => documentState.isDirty(),
      render: () => canvasView!.refreshDocumentAgentMutation(),
    });

    // 눈금자 핀 드래그 커밋 — 종류(문단 서식/쪽 여백)에 따라 InputHandler 호출은 다르지만
    // 진입점은 하나다. 콜백 두 개로 나뉘어 있었을 때 한쪽만 executeOperation 커밋 경로를
    // 타고 다른 쪽은 wasm을 직접 호출하는 어긋남이 실제로 발생했었다 — 쪽 여백 핀 드래그가
    // 모델은 바꿨지만 CanvasView를 재플로우시키지 못한 사례. 여기서 그 어긋남을 구조적으로
    // 막는다: 두 갈래 모두 이 한 함수 안에서, 같은 InputHandler 커밋 원리(executeOperation)
    // 를 거친다.
    ruler.onCommitPin = (commit) => {
      if (!inputHandler) return;
      if (commit.kind === 'paraProps') {
        inputHandler.applyParaPropsAtCursor(commit.props);
        return;
      }
      inputHandler.executeOperation({
        kind: 'snapshot',
        operationType: 'pageMargin',
        operation: (wasm) => {
          wasm.setPageMargin(commit.pageIdx, commit.marginKind, commit.hwpunit);
          return inputHandler!.getCursorPosition();
        },
      });
    };

    // [#4180] 저장 시점 캐럿 스탬핑 — 셀/글상자 캐럿은 현행 캐럿 필드(list_id 를
    // 구역 인덱스로 쓰는 rhwp 관례)로 표현 불가 → 호스트 문단 시작으로 강등.
    wasm.onBeforeExport = () => {
      const p = inputHandler?.getCursorPosition();
      if (!p) return;
      wasm.setCaretPosition(
        p.sectionIndex,
        p.parentParaIndex ?? p.paragraphIndex,
        p.parentParaIndex !== undefined ? 0 : p.charOffset,
      );
    };

    toolbar = new Toolbar(document.getElementById('style-bar')!, wasm, eventBus, dispatcher);
    toolbar.setEnabled(false);

    // InputHandler에 커맨드 디스패처 및 컨텍스트 메뉴 주입
    inputHandler.setDispatcher(dispatcher);
    inputHandler.setContextMenu(new ContextMenu(dispatcher, registry));
    inputHandler.setCommandPalette(new CommandPalette(registry, dispatcher));
    inputHandler.setCellSelectionRenderer(
      new CellSelectionRenderer(
        container,
        canvasView.getVirtualScroll(),
        (phase) => eventBus.emit('cell-selection-phase-changed', phase),
      ),
    );
    inputHandler.setTableObjectRenderer(
      new TableObjectRenderer(container, canvasView.getVirtualScroll()),
    );
    inputHandler.setTableResizeRenderer(
      new TableResizeRenderer(container, canvasView.getVirtualScroll()),
    );
    inputHandler.setPictureObjectRenderer(
      new TableObjectRenderer(container, canvasView.getVirtualScroll(), true),
    );

    new MenuBar(document.getElementById('menu-bar')!, eventBus, dispatcher, registry, {
      onMenuOpen: (menuName) => {
        if (menuName === 'file') void renderRecentSubmenu();
      },
    });

    // 툴바 내 data-cmd 버튼 클릭 → 커맨드 디스패치
    document.querySelectorAll('.tb-btn[data-cmd]').forEach(btn => {
      btn.addEventListener('mousedown', (e) => {
        e.preventDefault();
        const cmd = (btn as HTMLElement).dataset.cmd;
        if (cmd) dispatcher.dispatch(cmd, { anchorEl: btn as HTMLElement });
      });
      btn.addEventListener('click', (event) => {
        if ((event as MouseEvent).detail !== 0) return;
        const cmd = (btn as HTMLElement).dataset.cmd;
        if (cmd) dispatcher.dispatch(cmd, { anchorEl: btn as HTMLElement });
      });
    });

    document.querySelectorAll('.tb-split').forEach(split => {
      const arrow = split.querySelector<HTMLButtonElement>('.tb-split-arrow');
      const menu = split.querySelector<HTMLElement>('.tb-split-menu');
      if (arrow) {
        arrow.setAttribute('aria-haspopup', 'menu');
        arrow.setAttribute('aria-expanded', 'false');
        arrow.addEventListener('click', (e) => {
          e.preventDefault();
          e.stopPropagation();
          closeToolbarSplitMenus(document, split);
          const open = !split.classList.contains('open');
          setToolbarSplitOpen(split, open, {
            focus: open && (e as MouseEvent).detail === 0 ? 'first' : undefined,
          });
        });
        arrow.addEventListener('keydown', (event) => {
          if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
          event.preventDefault();
          closeToolbarSplitMenus(document, split);
          setToolbarSplitOpen(split, true, {
            focus: event.key === 'ArrowDown' ? 'first' : 'last',
          });
        });
      }
      split.querySelectorAll('.tb-split-item[data-cmd]').forEach(item => {
        item.addEventListener('click', (e) => {
          e.preventDefault();
          setToolbarSplitOpen(split, false, { returnFocus: (e as MouseEvent).detail === 0 });
          const cmd = (item as HTMLElement).dataset.cmd;
          if (cmd) dispatcher.dispatch(cmd, { anchorEl: item as HTMLElement });
        });
      });
      menu?.addEventListener('keydown', (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        if (event.key === 'Escape') {
          event.preventDefault();
          event.stopPropagation();
          setToolbarSplitOpen(split, false, { returnFocus: true });
        } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
          event.preventDefault();
          moveToolbarSplitFocus(split, target, event.key === 'ArrowDown' ? 1 : -1);
        } else if (event.key === 'Home' || event.key === 'End') {
          event.preventDefault();
          const items = toolbarSplitItems(split);
          (event.key === 'Home' ? items[0] : items.at(-1))?.focus({ preventScroll: true });
        }
      });
    });
    // 외부 클릭 시 스플릿 메뉴 닫기
    document.addEventListener('mousedown', () => {
      closeToolbarSplitMenus(document);
    });

    // #780: 도구 모음/서식 도구 모음 영역 mousedown 시 focus 이동 방지
    // — 편집 영역의 텍스트 선택(cursor.anchor)이 보존되어야 서식 적용이 동작함
    for (const id of ['icon-toolbar', 'style-bar']) {
      const el = document.getElementById(id);
      if (el) el.addEventListener('mousedown', (e) => {
        if ((e.target as HTMLElement).tagName !== 'INPUT' && (e.target as HTMLElement).tagName !== 'SELECT') {
          e.preventDefault();
        }
      });
    }

    setupFileInput();
    setupZoomControls();
    setupEventListeners();
    setupModalFocusRestore();
    setupGlobalShortcuts();
    // 시작 진입점은 순서를 지켜야 한다 — ?url= 로드와 자동저장 복구가 문서를 열 기회를
    // 먼저 갖고, 아무도 열지 않았을 때만 빈 문서를 연다.
    startupDocumentFlow = (async () => {
      await loadFromUrlParam();
      // embed 프로파일: 자동저장 복구 다이얼로그의 드래프트 복원도 호스트가 감지할 수
      // 없는 문서 교체 경로이므로 띄우지 않는다 (드래프트 기록 자체는 유지).
      if (chromeMode !== 'embed') await offerAutosaveRecoveryIfIdle();
      await openBlankDocumentIfIdle();
    })();
    // embed 프로파일: PWA launch queue로 문서를 넘겨받는 진입도 문서 교체 경로이므로
    // 설치하지 않는다.
    if (chromeMode !== 'embed') {
      installPwaFileHandling(window as FileHandlingWindowLike, {
        openDocumentBytes(payload) {
          eventBus.emit('open-document-bytes', payload);
        },
        notifyUnsupportedFile(fileName) {
          showLoadError(new Error(t('ui.main.x0e3a93eaa', { p1: String(fileName) })));
        },
        notifyError(error) {
          showLoadErrorUnlessCancelled(error);
        },
        notifyMultipleFiles(count) {
          log.warn(`[pwa-file-handling] 여러 파일(${count}개)이 전달되어 첫 번째 파일만 엽니다.`);
        },
      });
    }

    // E2E 테스트용 전역 노출 (개발 모드 전용)
    if (import.meta.env.DEV) {
      if (new URLSearchParams(window.location.search).get('scrollProbe') === '1') {
        const { installPageScrollProbe } = await import('./dev/page-scroll-probe');
        installPageScrollProbe(canvasView, ruler, wasm, eventBus, async path => {
          const response = await fetch(`/samples/${encodeURI(path)}`);
          if (!response.ok) throw new Error(`fixture ${response.status}: ${path}`);
          await loadBytes(new Uint8Array(await response.arrayBuffer()), path.split('/').pop()!, null,
            performance.now(), { skipRecent: true, suppressDialogs: true });
        });
      }
      (window as any).__inputHandler = inputHandler;
      (window as any).__canvasView = canvasView;
      (window as any).__renderBackend = null;
      (window as any).__renderBackendRequest = renderBackendRequest;
      (window as any).__rendererRuntimeRequest = rendererRuntimeRequest;
      (window as any).__renderBackendFallbackReason = renderBackendFallbackReason;
      (window as any).__canvaskitRenderMode = canvaskitMode;
      (window as any).__canvaskitSurfaceRequest = canvaskitSurfaceRequest;
      (window as any).__renderProfile = renderProfile;
    }
    // #11253: 개발자 디버깅 출력 레이어. `?rhwp-dev=0~5`는 로그 레벨 숫자
    // 다이얼(log.ts가 해석)이고, 그중 5와 `?mode=dev`가 레이어를 연다.
    // 프로덕션 빌드에도 lazy chunk로 포함하되(현장 진단 — window.rhwpLog와
    // 같은 취지) 매개변수가 없으면 로드하지 않는다.
    {
      const devParams = new URLSearchParams(window.location.search);
      const dial = devParams.get('rhwp-dev') ?? devParams.get('rhwp_dev');
      if (dial === '5' || devParams.get('mode') === 'dev') {
        try {
          const { installDebugLayer } = await import('./dev/debug-layer');
          installDebugLayer({ getCanvasView: () => canvasView });
        } catch (error) {
          // 개발 편의 기능 실패(chunk 404·오프라인 등)가 편집기 초기화를 막으면 안 된다.
          log.warn('[main] 디버깅 레이어를 시작하지 못했습니다:', error);
        }
      }
    }
    rendererInitialized = true;
  } catch (error) {
    rendererInitializationError = error instanceof Error ? error.message : String(error);
    msg.textContent = t('ui.main.x4a2a8772a', { p1: String(error) });
    log.error('[main] WASM 초기화 실패:', error);
  }
}

/** 마지막 모달 종료 뒤 활성 편집기의 키보드 진입점을 textarea로 되돌린다 (#3414). */
function setupModalFocusRestore(): void {
  document.addEventListener(MODAL_DIALOG_CLOSED_EVENT, () => {
    if (inputHandler?.isActive()) inputHandler.focus();
  });
}

/** 포커스 주인과 무관하게 문서를 움직여야 하는 키 — 편집기 경로로 넘긴다. */
const DOCUMENT_NAVIGATION_KEYS = new Set(['PageUp', 'PageDown', 'Home', 'End']);
const GLOBAL_VIEW_SHORTCUTS = new Set([
  'view:zoom-in',
  'view:zoom-out',
  'view:zoom-100',
  'view:toolbox-basic',
]);
/** 놓치면 브라우저가 페이지 단위 동작(HTML 저장·파일 열기·인쇄·찾기)을 하는 키 — 앱 명령으로 보낸다. */
const PAGE_LEVEL_SHORTCUTS = new Set(['file:save', 'file:open', 'file:print', 'edit:find']);

function matchPageShortcut(e: KeyboardEvent): string | null {
  if (!(e.ctrlKey || e.metaKey)) return null;
  const command = matchShortcut(e, defaultShortcuts);
  if (!command || !PAGE_LEVEL_SHORTCUTS.has(command)) return null;
  // macOS Ctrl+F/P/O는 일반 입력란의 기본 편집키다. 본문 편집기의 한컴 호환 키와
  // 기존 Ctrl+S 저장 계약은 유지하고, 일반 입력란에서는 Command 조합으로 앱 명령을 실행한다.
  if (command !== 'file:save' && detectPlatformKind() === 'mac' && e.ctrlKey && !e.metaKey
    && isTextEditingTarget(e.target) && !inputHandler?.isEditorFocused()) return null;
  return command;
}

/**
 * 전역 단축키 핸들러 — InputHandler.active 여부와 무관하게 동작해야 하는 단축키.
 * 예: 문서 미로드 상태에서도 Alt+N(새 문서), Ctrl+O(열기) 등.
 */
function setupGlobalShortcuts(): void {
  // Dialog·커맨드 팔레트·찾기 창(포커스가 안에 있을 때)은 전파를 끊고 입력란의 기본 키 동작은
  // 허용하므로, 아래 bubble 단계의 처리에 닿지 않는다. 화면을 덮는 Dialog·커맨드 팔레트는
  // 명령을 실행하지 않고 브라우저의 페이지 단위 동작만 차단한다. 찾기 창은 편집과 함께 쓰는
  // 비모달 창이므로 여기서 같은 명령(저장·열기·인쇄·찾기)을 실행한다.
  document.addEventListener('keydown', (e) => {
    const pageCommand = matchPageShortcut(e);
    if (!pageCommand) return;
    if (document.querySelector('.modal-overlay, .cp-overlay')) {
      e.preventDefault();
    } else if (e.target instanceof Element && e.target.closest('.find-dialog')) {
      e.preventDefault();
      if (!e.repeat) dispatcher.dispatch(pageCommand);
    }
  }, true);
  document.addEventListener('keydown', (e) => {
    // Ctrl+S를 놓치면 브라우저의 페이지 저장(HTML)이 열린다. Ctrl+O·P·F도 파일 열기·페이지 인쇄·
    // 브라우저 찾기로 샌다. 편집기 textarea가 이미 처리한 키를 빼고, 툴바 입력란을 포함해
    // 포커스가 어디에 있든 같은 앱 명령으로 보낸다. 문서 미로드 상태의 Ctrl+O도 여기서 처리한다.
    const pageCommand = !e.defaultPrevented ? matchPageShortcut(e) : null;
    if (pageCommand) {
      e.preventDefault();
      if (e.repeat || document.querySelector('.modal-overlay')) return;
      // 줄 간격 직접 입력·양식 칸처럼 blur 때 값을 확정하는 입력란이 있으므로, 메뉴로 실행할 때
      // 클릭이 포커스를 가져가는 것과 같이 먼저 포커스를 빼서 값을 문서에 반영한 뒤 실행한다.
      // 편집기 textarea는 blur하지 않는다 — 그리기 모드처럼 textarea가 Ctrl 조합을 흘려보내는
      // 상태에서 포커스를 잃으면 이후 Esc·Backspace가 닿지 않는다.
      if (!inputHandler?.isEditorFocused()) (document.activeElement as HTMLElement | null)?.blur?.();
      dispatcher.dispatch(pageCommand);
      return;
    }
    // 네이티브 입력 및 contentEditable 내부의 키는 해당 요소가 소유한다.
    if (isTextEditingTarget(e.target)) return;

    // PgUp/PgDn·Home/End 는 문서를 보며 움직이는 키다. 툴바 버튼·서식 콤보를 한 번
    // 누르면 포커스가 편집기 textarea 를 떠나 InputHandler 가 키를 받지 못하고, 스크롤
    // 컨테이너도 포커스 대상이 아니라 브라우저 기본 동작조차 없어 통째로 무동작이 된다.
    // 편집기가 활성이면 keydown 을 그대로 편집기 경로에 넘겨, 포커스가 어디에 있든 같은
    // 분기·같은 결과(캐럿 이동 + 화면 이동)를 준다 — 여기에 로직을 복제하지 않는다.
    // (글자 편집 요소가 target 이면 위에서 이미 return 하므로 이중 실행되지 않고,
    //  모달이 떠 있으면 Dialog 의 capture 핸들러가 먼저 전파를 끊는다.)
    // select 등 이 키를 자체 소비하는 위젯보다 문서 이동을 우선한다 — studio 에서
    // chrome 위젯은 스쳐 가는 대상이고 사용자가 보고 있는 것은 문서다.
    if (DOCUMENT_NAVIGATION_KEYS.has(e.key) && !e.altKey) {
      if (inputHandler?.isActive()) {
        inputHandler.handleDocumentNavigationKey(e);
        return;
      }
      if (e.key === 'PageUp' || e.key === 'PageDown') {
        // 문서는 떠 있지만 편집기가 활성이 아닌 보기 상태 — 화면만 옮긴다.
        e.preventDefault();
        canvasView?.scrollByPage(e.key === 'PageUp' ? -1 : 1);
        return;
      }
    }
    // 배율·도구 상자 키는 편집 textarea에서는 InputHandler가 소유하고, 그 밖의 포커스에서는
    // 이 전역 경로가 같은 커맨드를 한 번만 실행한다. 브라우저 기본 페이지 줌은 막는다.
    const globalShortcutId = matchShortcut(e, defaultShortcuts);
    if (globalShortcutId && GLOBAL_VIEW_SHORTCUTS.has(globalShortcutId)) {
      e.preventDefault();
      dispatcher.dispatch(globalShortcutId);
      return;
    }
    // textarea가 아닌 곳에 포커스가 빠진 활성 편집기는 자체 keydown을 받지 못한다.
    // 이때 undo/redo만 dispatcher로 보완한다. textarea가 target이면 위에서 이미 return하므로
    // InputHandler와 이중 실행되지 않으며, 다른 단축키의 기존 전역 소유 범위도 넓히지 않는다.
    if (inputHandler?.isActive()) {
      const commandId = matchShortcut(e, defaultShortcuts);
      if (commandId === 'edit:undo' || commandId === 'edit:redo') {
        if (document.querySelector('.modal-overlay')) return;
        const result = dispatcher.dispatchWithResult(commandId);
        if (result.ok || result.reason === 'threw') e.preventDefault();
      } else if (commandId === 'edit:select-all') {
        handleDocumentSelectAllShortcut(
          e,
          document.querySelector('.modal-overlay'),
          () => { dispatcher.dispatchWithResult(commandId); },
          () => { inputHandler?.focus(); },
        );
      }
      return;
    }

    const ctrlOrMeta = e.ctrlKey || e.metaKey;

    // Alt+N / Alt+ㅜ → 새 문서 (문서 미로드 상태에서도 동작)
    if (e.altKey && !ctrlOrMeta && !e.shiftKey) {
      if (e.key === 'n' || e.key === 'N' || e.key === 'ㅜ') {
        e.preventDefault();
        dispatcher.dispatch('file:new-doc');
        return;
      }
    }
  }, false);
}

function setupFileInput(): void {
  const fileInput = document.getElementById('file-input') as HTMLInputElement;
  fileInput.accept = documentFileInputAccept(wasm.hasPdfImportCapability());

  fileInput.addEventListener('change', async (e) => {
    const input = e.target as HTMLInputElement;
    const skipUnsavedGuard = input.dataset.skipUnsavedGuard === 'true';
    delete input.dataset.skipUnsavedGuard;
    const file = input.files?.[0];
    if (!file) return;
    if (!isSupportedDocumentFileName(file.name, wasm.hasPdfImportCapability())) {
      alert(unsupportedDocumentMessage(file.name, wasm.hasPdfImportCapability()));
      fileInput.value = '';
      return;
    }
    await loadFile(file, { skipUnsavedGuard });
    fileInput.value = '';
  });

  // 문서 전체에서 브라우저 기본 드롭 동작 방지 (파일 열기/다운로드 방지)
  document.addEventListener('dragover', (e) => e.preventDefault());
  document.addEventListener('drop', (e) => e.preventDefault());

  // 드래그 앤 드롭 지원 (scroll-container 영역)
  const container = document.getElementById('scroll-container')!;
  container.addEventListener('dragover', (e) => {
    e.preventDefault();
    container.classList.add('drag-over');
  });
  container.addEventListener('dragleave', () => {
    container.classList.remove('drag-over');
  });
  container.addEventListener('drop', async (e) => {
    e.preventDefault();
    container.classList.remove('drag-over');
    const file = e.dataTransfer?.files[0];
    if (!file) return;
    const dropName = file.name.toLowerCase();
    const imageExts = ['.png', '.jpg', '.jpeg', '.gif', '.bmp', '.webp'];
    const isImage = imageExts.some(ext => dropName.endsWith(ext));
    const isDoc = isSupportedDocumentFileName(dropName, wasm.hasPdfImportCapability());
    // embed 프로파일: 문서 드롭은 호스트가 감지할 수 없는 문서 교체 경로이므로 무시한다.
    // 이미지 드롭은 수명주기가 아니라 편집 기능이라 그대로 둔다.
    if (chromeMode === 'embed' && isDoc) return;
    if (!isImage && !isDoc) {
      alert(unsupportedDocumentMessage(dropName, wasm.hasPdfImportCapability(), true));
      return;
    }

    if (isImage) {
      // [#1439] 이미지 드롭은 로컬 파일을 읽어 편집 중인 문서에 끼워 넣는 편집 동작이므로
      // 명시 동의를 유지한다. 문서 드롭은 열기 동작이라 확인 없이 바로 연다.
      if (!await showDropConfirmDialog(file.name)) return;
      if (!inputHandler || wasm.pageCount === 0) return;
      const data = new Uint8Array(await file.arrayBuffer());
      const ext = file.name.split('.').pop()?.toLowerCase() || 'png';
      const img = new Image();
      const url = URL.createObjectURL(file);
      try {
        img.src = url;
        await img.decode();
        const result = inputHandler.insertDroppedImageAtClientPoint(
          data,
          ext,
          img.naturalWidth,
          img.naturalHeight,
          file.name,
          e.clientX,
          e.clientY,
        );
        if (!result.ok) {
          showToast({
            message: t('ui.main.insertImageFailed', { detail: result.error ?? t('ui.main.x12dc14846') }),
            durationMs: 6000,
          });
        }
      } catch {
        log.warn('[drop] 이미지 디코딩 실패:', file.name);
        showToast({
          message: t('ui.main.imageUnreadable'),
          durationMs: 6000,
        });
      } finally {
        URL.revokeObjectURL(url);
      }
      return;
    }

    // HWP/HWPX/HML — 드롭 열기는 확인 대화상자 없이 바로 연다. 드롭 자체가 명시적인
    // 사용자 제스처이고, 파일을 열 때마다 확인을 받으면 열기 흐름이 끊긴다.
    // Finder/Explorer drop에서는 File System Access handle을 capture하지
    // 않는다. macOS Chromium에서 encrypted HWPX drag/drop 시 해당 IPC가 renderer를 종료시키는
    // 사례가 있어, 열기에 충분한 File bytes만 사용한다. 저장은 이후 save-as 경로로 진행한다.
    await loadFile(file);
  });
}

function setupZoomControls(): void {
  if (!canvasView) return;
  const vm = canvasView.getViewportManager();
  const zoomIn = document.getElementById('sb-zoom-in') as HTMLButtonElement;
  const zoomOut = document.getElementById('sb-zoom-out') as HTMLButtonElement;
  const zoomRange = document.getElementById('sb-zoom-range') as HTMLInputElement;
  const platform = detectPlatformKind();

  const refreshZoomTitles = () => {
    zoomIn.title = zoomPercentShortcutTitle('zoomIn', 'Ctrl++', platform);
    zoomOut.title = zoomPercentShortcutTitle('zoomOut', 'Ctrl+-', platform);
  };
  refreshZoomTitles();
  document.addEventListener('rhwp-locale-changed', refreshZoomTitles);
  zoomIn.addEventListener('click', () => {
    dispatcher.dispatch('view:zoom-in');
  });
  zoomOut.addEventListener('click', () => {
    dispatcher.dispatch('view:zoom-out');
  });
  zoomRange.addEventListener('input', () => {
    const percent = zoomSliderPositionToPercent(Number(zoomRange.value));
    zoomRange.value = String(percentToZoomSliderPosition(percent));
    zoomRange.setAttribute('aria-valuetext', `${percent}%`);
    vm.setZoom(percent / 100);
  });
  zoomRange.addEventListener('keydown', (event) => {
    const current = Math.round(vm.getZoom() * 100);
    let next: number | null = null;
    switch (event.key) {
      case 'ArrowLeft':
      case 'ArrowDown':
        next = current - 1;
        break;
      case 'ArrowRight':
      case 'ArrowUp':
        next = current + 1;
        break;
      case 'PageDown':
        next = current - 10;
        break;
      case 'PageUp':
        next = current + 10;
        break;
      case 'Home':
        next = 10;
        break;
      case 'End':
        next = 500;
        break;
      default:
        return;
    }
    event.preventDefault();
    vm.setZoom(next / 100);
  });

  // 폭 맞춤·쪽 맞춤은 메뉴/단축키와 같은 커맨드를 탄다 — 계산과 저장 자리가 하나여야 한다.
  document.getElementById('sb-zoom-fit-width')!.addEventListener('click', () => {
    dispatcher.dispatch('view:zoom-fit-width');
  });
  document.getElementById('sb-zoom-fit')!.addEventListener('click', () => {
    dispatcher.dispatch('view:zoom-fit-page');
  });

  // 한컴 상황 선처럼 돋보기와 배율 표시 전체가 하나의 대화상자 진입점이다.
  document.getElementById('sb-zoom-display')!.addEventListener('click', () => {
    dispatcher.dispatch('view:zoom-dialog');
  });
}

let totalSections = 1;
let currentDocumentFonts: string[] = [];
let lastAppliedLocalFontGeneration: string | null = null;

function setupEventListeners(): void {
  sbPage().addEventListener('click', () => {
    dispatcher.dispatch('edit:goto');
  });

  eventBus.on('current-page-changed', (page, _total) => {
    const pageIdx = page as number;
    // 쪽 정보 한 번으로 쪽번호와 구역을 함께 갱신한다.
    let pageInfo: PageInfo | null = null;
    if (wasm.pageCount > 0) {
      try {
        pageInfo = wasm.getPageInfo(pageIdx);
      } catch { /* 무시 */ }
    }
    // 현재 쪽은 문서가 매기는 쪽번호를 쓴다 — 한글과 같은 규칙이다 (#5749).
    bindLocaleText(sbPage(), () => formatPageIndicator({
      pageIndex: pageIdx,
      totalPages: _total as number,
      documentPageNumber: pageInfo?.pageNumber,
    }));
    if (pageInfo) {
      localizeText(sbSection(), 'ui.sbSection.text', { p1: pageInfo.sectionIndex + 1, p2: totalSections });
    }
  });

  // 맞춤 선택은 배율 수치가 아니라 규칙이므로 그 자체를 저장한다 — 휠·가로바·수치 배율은
  // 뷰포트가 'none' 을 알려 저장된 맞춤을 푼다.
  eventBus.on('zoom-fit-mode-changed', (mode) => {
    userSettings.setZoomFitMode(normalizeZoomFitMode(mode));
  });

  eventBus.on('zoom-level-display', (zoom) => {
    const percent = Math.round((zoom as number) * 100);
    sbZoomVal().textContent = `${percent}%`;
    const range = document.getElementById('sb-zoom-range') as HTMLInputElement | null;
    if (range) {
      range.value = String(percentToZoomSliderPosition(percent));
      range.setAttribute('aria-valuetext', `${percent}%`);
    }
  });

  // 삽입/수정 모드 토글
  eventBus.on('insert-mode-changed', (insertMode) => {
    localizeText(document.getElementById('sb-mode')!, (insertMode as boolean) ? 'ui.sbMode.label' : 'ui.sbMode.label.overwrite');
  });

  eventBus.on('cell-selection-phase-changed', (nextPhase) => {
    const selectionStatus = document.getElementById('sb-cell-selection')!;
    const phase = nextPhase as CellSelectionPhase | null;
    selectionStatus.hidden = phase === null;
    // zoom·방향키로 동일 단계를 다시 그릴 때 live region을 반복 발화하지 않는다.
    bindLocaleText(selectionStatus, () => phase === null ? '' : cellSelectionPhaseLabel(phase));
  });

  eventBus.on('document-mutated', (reason) => {
    documentState.markDirty(typeof reason === 'string' ? reason : 'document-mutated');
  });

  eventBus.on('document-changed', (reason) => {
    documentState.markDirty(typeof reason === 'string' ? reason : 'document-changed');
  });

  eventBus.on('renderer-selection-changed', (payload) => {
    const diagnostics = payload as RendererSessionDiagnostics;
    renderBackendFallbackReason = diagnostics.fallbackReason;
    if (import.meta.env.DEV) {
      (window as any).__renderBackend = diagnostics.effectiveBackend;
      (window as any).__renderBackendFallbackReason = diagnostics.fallbackReason;
      (window as any).__rendererSelection = diagnostics;
    }
  });

  onHostFontsChanged(() => {
    if (!canvasView || wasm.pageCount === 0) return;
    wasm.invalidateCanvasMetricFonts();
    const documentGeneration = wasm.documentGeneration;
    const hostGeneration = getHostFontState().generation;
    const prepare = hostFontLayoutEnabled() || wasm.hasHostFontLayoutEnvironment
      ? wasm.prepareDeclaredFontEnvironment(canvasView.getRenderBackend())
      : Promise.resolve(false);
    void prepare.then(changed => {
      if (!canvasView || wasm.documentGeneration !== documentGeneration
        || getHostFontState().generation !== hostGeneration) return;
      if (changed) {
        const info = wasm.getDocumentInfo();
        setDocumentFontSubstitutions(info.fontSubstitutions);
        currentDocumentFonts = [...new Set([
          ...(info.fontsUsed ?? []),
          ...(info.fontSubstitutions ?? []).map(([, target]) => target),
        ])];
      }
      return canvasView.refreshFontResources();
    }).catch(error => {
      log.warn('[HostFonts] View refresh failed:', error);
    });
  });

  eventBus.on('local-fonts-changed', (payload) => {
    const source = (payload as { source?: string } | undefined)?.source;
    if (source === 'options-dialog-clear' || source === 'options-dialog') {
      // 명시 재감지는 실제 파일 목록을 새로 수집한다. 이전 감지에서 등록한
      // HY/한양 CSS 별칭·프로그램 바이트가 새 목록과 섞이지 않게 함께 해제한다.
      clearDeclaredLocalPrograms();
    }
    if (!canvasView || wasm.pageCount === 0) return;
    const state = getLocalFontState();
    const generation = `${state.detectedAt ?? 'none'}:${state.source ?? 'none'}:${state.count}`;
    if (generation === lastAppliedLocalFontGeneration) return;
    lastAppliedLocalFontGeneration = generation;
    const changedNames = (payload as { changedNames?: string[] } | undefined)?.changedNames;
    const relevant = !changedNames || localFontNamesIntersect(wasm.getDocumentFontCandidates(), changedNames);
    const documentGeneration = wasm.documentGeneration;

    // 새로 감지한 프로그램을 두 backend의 공통 조판 환경에도 반영한다.
    void wasm.prepareDeclaredFontEnvironment(canvasView.getRenderBackend()).then(changed => {
      if (!canvasView || wasm.pageCount === 0 || wasm.documentGeneration !== documentGeneration) return;
      if (!changed && !relevant) return;
      if (!changed) {
        wasm.invalidateCanvasMetricFonts();
        wasm.refreshLayout();
      }
      const info = wasm.getDocumentInfo();
      setDocumentFontSubstitutions(info.fontSubstitutions);
      currentDocumentFonts = [...new Set([
        ...(info.fontsUsed ?? []),
        ...(info.fontSubstitutions ?? []).map(([, target]) => target),
      ])];
      if (canvasView.getRenderBackend() === 'canvaskit') {
        prepareCanvasKitLocalFonts(currentDocumentFonts, true);
      } else {
        eventBus.emit('document-view-changed');
      }
    }).catch(error => log.warn('[LocalFonts] View refresh failed:', error));
  });

  document.fonts.addEventListener('loadingdone', () => {
    if (!canvasView || wasm.pageCount === 0) return;
    wasm.invalidateCanvasMetricFonts();
    eventBus.emit('document-view-changed');
  });

  eventBus.on('document-dirty-changed', () => {
    eventBus.emit('command-state-changed');
  });

  eventBus.on('autosave-settings-changed', () => {
    autosaveManager.updateSchedule(autosaveScheduleFromUserSettings());
  });

  // 필드 정보 표시
  const sbField = document.getElementById('sb-field');
  eventBus.on('field-info-changed', (info) => {
    if (!sbField) return;
    const fi = info as { fieldId: number; fieldType: string; guideName?: string } | null;
    if (fi) {
      const label = fi.guideName || `#${fi.fieldId}`;
      sbField.textContent = t('ui.main.x3c8ed4019', { p1: String(label) });
      sbField.style.display = '';
    } else {
      sbField.textContent = '';
      sbField.style.display = 'none';
    }
  });

  // 개체 선택 시 회전/대칭 버튼 그룹 표시/숨김
  const rotateGroup = document.querySelector('.tb-rotate-group') as HTMLElement | null;
  let noteToolbarActive = false;
  let headerFooterToolbarActive = false;
  let pictureObjectSelected = false;
  const syncRotateGroup = (): void => {
    if (rotateGroup) {
      rotateGroup.hidden = !pictureObjectSelected || noteToolbarActive || headerFooterToolbarActive;
    }
  };
  if (rotateGroup) {
    eventBus.on('picture-object-selection-changed', (selected) => {
      pictureObjectSelected = selected as boolean;
      syncRotateGroup();
    });
  }

  // 머리말/꼬리말 편집 모드 시 도구상자 전환 + 본문 dimming
  const hfGroup = document.querySelector('.tb-headerfooter-group') as HTMLElement | null;
  const hfLabel = hfGroup?.querySelector('.tb-hf-label') as HTMLElement | null;
  const noteGroup = document.querySelector('.tb-note-group') as HTMLElement | null;
  const defaultTbGroups = document.querySelectorAll('#icon-toolbar .tb-scroll-track > .tb-group:not(.tb-headerfooter-group):not(.tb-note-group):not(.tb-rotate-group), #icon-toolbar .tb-scroll-track > .tb-sep');
  const scrollContainer = document.getElementById('scroll-container');

  const hfLiveStatus = document.getElementById('hf-edit-status-live');
  eventBus.on('headerFooterModeChanged', (payload) => {
    const state = parseHeaderFooterModeChanged(payload);
    const isActive = state !== 'none';
    headerFooterToolbarActive = isActive;
    iconToolbarScroller?.resetToStart();
    // 도구상자 전환
    if (hfGroup) {
      hfGroup.hidden = !isActive;
    }
    if (hfLabel) {
      const kind = state === 'none' ? '' : state.mode === 'header' ? t('ui.tbHfLabel.header') : t('ui.tbHfLabel.footer');
      const target = state === 'none' ? '' : headerFooterApplyToLabel(state.applyTo);
      hfLabel.textContent = state === 'none' ? '' : t('ui.tbHfLabel.editing', { p1: kind, p2: target });
      hfLabel.dataset.mode = state === 'none' ? '' : state.mode;
      hfLabel.dataset.applyTo = state === 'none' ? '' : String(state.applyTo);
      if (hfLiveStatus) {
        hfLiveStatus.textContent = state === 'none'
          ? t('ui.hfLiveStatus.ended')
          : t('ui.hfLiveStatus.editing', { p1: kind, p2: target, p3: state.sectionIdx + 1 });
      }
    }
    defaultTbGroups.forEach((el) => {
      (el as HTMLElement).hidden = isActive;
    });
    syncRotateGroup();
    // 서식 도구 모음은 머리말/꼬리말 편집 시에도 유지 (문단/글자 모양 설정 필요)
    // 본문 dimming
    if (scrollContainer) {
      if (isActive) {
        scrollContainer.classList.add('hf-editing');
      } else {
        scrollContainer.classList.remove('hf-editing');
      }
    }
  });

  eventBus.on('footnoteModeChanged', (active) => {
    const isActive = active as boolean;
    noteToolbarActive = isActive;
    iconToolbarScroller?.resetToStart();
    if (noteGroup) {
      noteGroup.hidden = !isActive;
    }
    defaultTbGroups.forEach((el) => {
      (el as HTMLElement).hidden = isActive;
    });
    syncRotateGroup();
  });
}

/**
 * 저장된 쪽 맞춤/폭 맞춤을 새로 연 문서에 되돌린다.
 *
 * 저장값은 배율 수치가 아니라 맞춤 규칙이라, 쪽 크기가 다른 문서에서도 그 문서의 쪽으로
 * 다시 계산한다. 수치 배율('none')이면 지금 배율을 건드리지 않는다.
 *
 * 되돌릴 맞춤은 문서를 열기 **전에** 읽어 인자로 받는다 — 좁은 창의 자동 폭 맞춤처럼
 * 로드 중에 배율을 정하는 경로가 저장값을 먼저 'none' 으로 지워 버리기 때문이다.
 */
function applySavedZoomFitMode(mode: ZoomFitMode): void {
  if (mode === 'none') return;
  const vm = canvasView?.getViewportManager();
  const container = document.getElementById('scroll-container');
  if (!vm || !container || wasm.pageCount === 0) return;
  try {
    // getPageInfo 의 width/height 는 이미 px 단위 (96dpi 기준)
    const pageInfo = wasm.getPageInfo(0);
    const zoom = resolveZoomFitZoom(mode, {
      containerWidth: container.clientWidth,
      containerHeight: container.clientHeight,
      pageWidth: pageInfo.width,
      pageHeight: pageInfo.height,
      arrangement: userSettings.getViewSettings().pageArrangement,
    });
    if (zoom !== null) vm.setZoom(zoom, CENTER_ZOOM_ANCHOR, mode);
  } catch (error) {
    log.warn('[main] 저장된 맞춤 배율 복원 실패:', error);
  }
}

/** 문서 초기화 공통 시퀀스 (loadFile, createNewDocument 양쪽에서 사용) */
function applySavedTextMarkSettings(): void {
  const view = userSettings.getViewSettings();
  wasm.setShowControlCodes(view.showControlCodes);
  wasm.setShowParagraphMarks(view.showParagraphMarks);
  syncTextMarkMenu(view.showControlCodes, view.showParagraphMarks);
  // #2204: 짤림보기(잘림 보기) 저장 설정 복원. clipView=켜짐 => clip 미적용(clipEnabled=false).
  const clipEnabled = !view.clipView;
  wasm.setClipEnabled(clipEnabled);
  syncClipMenu(clipEnabled);
}

async function initializeDocument(
  docInfo: DocumentInfo,
  renderDisplayName: () => string,
  signal: AbortSignal,
  options: { suppressDialogs?: boolean; suppressLocalFontPrompt?: boolean; preserveStatus?: boolean } = {},
): Promise<void> {
  const msg = options.preserveStatus ? null : sbMessage();
  const displayName = renderDisplayName();
  // 문서를 새로 열거나 새 문서를 만들면 이전 문서 기준 파생 상태를 무효화한다.
  eventBus.emit('document-replaced');
  try {
    signal.throwIfAborted();
    // 이미 승인된 snapshot을 권한 prompt 없이 준비한 뒤 프로그램을 선택한다.
    await loadStoredLocalFonts();
    signal.throwIfAborted();
    // 초기화 후 첫 문서 로드의 선택을 프로그램 공급·조판보다 먼저 확정한다.
    // 감지 완료와 이전 대체 환경의 비동기 갱신이 경합하지 않게 한다.
    if (!options.suppressDialogs && !options.suppressLocalFontPrompt) {
      await promptLocalFontsIfNeeded(displayName);
      signal.throwIfAborted();
    }
    // 실제 프로그램을 먼저 확정한 뒤 같은 문서 정보로 공급과 view를 준비한다.
    await wasm.prepareDeclaredFontEnvironment(canvasView?.getRenderBackend());
    signal.throwIfAborted();
    docInfo = wasm.getDocumentInfo();
    setDocumentFontSubstitutions(docInfo.fontSubstitutions);
    currentDocumentFonts = [...new Set([
      ...(docInfo.fontsUsed ?? []),
      ...(docInfo.fontSubstitutions ?? []).map(([, target]) => target),
    ])];
    lastAppliedLocalFontGeneration = null;
    const sw = stopwatch('initDoc');
    await updateLoadProgress(55, t('ui.main.x00a242b22'), signal, msg);
    if (currentDocumentFonts.length) {
      await loadWebFonts(currentDocumentFonts, (loaded, total) => {
        if (signal.aborted || !msg) return;
        const fontPercent = total > 0 ? 55 + Math.round((loaded / total) * 20) : 65;
        msg.textContent = t('ui.main.x5dff20f66', { p1: String(fontPercent), p2: String(loaded), p3: String(total) });
      }, extensionViewerSettings);
    }
    sw.lap('폰트 로딩');
    await updateLoadProgress(75, t('ui.main.xb8d867bb3'), signal, msg);
    totalSections = docInfo.sectionCount ?? 1;
    localizeText(sbSection(), 'ui.sbSection.text', { p1: 1, p2: totalSections });
    applySavedTextMarkSettings();
    inputHandler?.deactivate();
    await updateLoadProgress(82, t('ui.main.x47310f756'), signal, msg);
    if (!canvasView) throw new Error(t('ui.main.x6b8db90f6'));
    const savedZoomFitMode = userSettings.getViewSettings().zoomFitMode;
    await canvasView?.loadDocument();
    signal.throwIfAborted();
    // 쪽 크기를 알 수 있는 첫 시점이다 — 저장된 맞춤은 이 문서의 쪽으로 다시 계산한다.
    applySavedZoomFitMode(savedZoomFitMode);
    prepareCanvasKitLocalFonts(docInfo.fontsUsed);
    sw.lap('문서 로드·배치');
    await updateLoadProgress(90, t('ui.main.x2f5a8a329'), signal, msg);
    toolbar?.setEnabled(true);
    toolbar?.initFontDropdown(docInfo.fontsUsed);
    toolbar?.initStyleDropdown();
    sw.lap('툴바 초기화');
    await updateLoadProgress(94, t('ui.main.x657715a41'), signal, msg);

    // #177: HWPX 비표준 lineseg 감지 (진단 로그).
    // #2527: 자동 보정(reflowLinesegs)이 빈-lineseg 문서에서 글리프 좌표를 붕괴시켜
    // 글자가 대량으로 겹치므로, 모달을 띄우지 않고 항상 '그대로 보기'로 연다.
    // reflow 근본 수정 후 모달/자동 보정 재도입을 검토한다.
    try {
      if (wasm.getSourceFormat() === 'hwpx') {
        const report = wasm.getValidationWarnings();
        if (report.count > 0) {
          log.info(`[validation] ${report.count} warnings — 그대로 보기 (#2527)`, report.summary);
        }
      } else if (wasm.getSourceFormat() === 'hml') {
        const metadata = wasm.getHmlOpenMetadata();
        if (metadata) showHmlImportWarning(metadata);
      }
    } catch (e) {
      log.warn('[validation] 감지 실패 (치명적이지 않음):', e);
    }

    // 로컬 글꼴 감지 결과가 뷰를 갱신한 뒤에 캐럿을 연결해야 입력 포커스가 재설정과 경합하지 않는다.
    sw.lap('사전 검증·로컬 글꼴');
    await updateLoadProgress(96, t('ui.main.x70b01c16e'), signal, msg);
    signal.throwIfAborted();
    inputHandler?.activateWithCaretPosition();
    // 최종 단계 뒤에는 비동기 작업이 없으므로 100% progress paint를 기다리지 않는다.
    if (msg) bindLocaleText(msg, renderDisplayName);
    pendingInitialization = null;
    sw.lap('캐럿 연결');
    sw.stop();

    // #2527: 자동 보정을 하지 않으므로 로드 직후 문서는 항상 clean.
    documentState.markClean('document-initialized');
  } catch (error) {
    signal.throwIfAborted();
    log.error('[initDoc] 오류:', error);
    throw error;
  }
}

async function promptLocalFontsIfNeeded(displayName: string): Promise<void> {
  try {
    if (!getLocalFontState().loaded) await loadStoredLocalFonts();
    if (getLocalFontState().stored) return;
    const candidates = wasm.getDocumentFontCandidates();
    if (!candidates.length) return;
    const report = analyzeDocumentFonts(candidates);
    if (!report.shouldPromptLocalAccess) return;
    const choice = await showLocalFontsModalIfNeeded(report, extensionViewerSettings);
    if (choice !== 'detect') return;
    // 호출한 문서 초기화가 이 결과로 공급·조판·뷰를 순서대로 준비한다.
    await detectLocalFonts({ force: true, candidateFamilies: candidates });
  } catch (error) {
    log.warn('[local-fonts] %s 글꼴 확인 실패:', displayName, error);
  }
}

/**
 * 사용자가 암호 입력 대화상자에서 취소한 경우다. 일반 파싱 실패와 달리 오류 토스트나
 * 최근 문서·자동저장 변경을 만들지 않는다 (#3474).
 */
class DocumentOpenCancelledError extends Error {
  constructor() {
    super(t('ui.main.xdaeef5eaf'));
    this.name = 'DocumentOpenCancelledError';
  }
}

const PASSWORD_REQUIRED_MESSAGE = '비밀번호가 필요한 암호 문서';
const PASSWORD_REJECTED_MESSAGE = '비밀번호가 일치하지 않거나 암호화 데이터가 손상되었습니다';

function isDocumentOpenCancelled(error: unknown): error is DocumentOpenCancelledError {
  return error === supersededOpen || error instanceof DocumentOpenCancelledError || (error as { code?: string })?.code === 'PDF_IMPORT_CANCELLED';
}

function isPasswordRequiredError(error: unknown): boolean {
  return String(error).includes(PASSWORD_REQUIRED_MESSAGE);
}

function isPasswordRejectedError(error: unknown): boolean {
  return String(error).includes(PASSWORD_REJECTED_MESSAGE);
}

function passwordOpenFailure(error: unknown): Error {
  const message = String(error);
  if (message.includes('지원하지 않는 암호화 방식')) {
    return new Error(t('ui.main.x5fe608dc8'));
  }
  if (message.includes('DRM')) {
    return new Error(t('ui.main.x685abfb4e'));
  }
  // 입력값이 포함될 수 있는 원본 오류는 사용자 화면이나 콘솔에 전달하지 않는다. 현재
  // 암호화 포맷은 오입력과 암호문 훼손을 암호학적으로 판별할 수 없으므로 안전한 일반
  // 안내로 축약한다.
  return new Error(t('ui.main.x2b0215ba7'));
}

/**
 * 일반 열기를 먼저 시도하고, 지원되는 HWP3/HWP5 암호 문서가 감지된 경우에만 암호
 * 입력 UI로 전환한다. 암호 문자열은 이 함수의 단일 시도 범위를 벗어나 보관하지 않는다.
 */
async function openPasswordProtectedDocument(
  data: Uint8Array,
  fileName: string,
  signal: AbortSignal,
  validateBeforeOpen?: () => Promise<void>,
): Promise<void> {
  let retryMessage: string | undefined;
  const generation = wasm.documentGeneration;

  while (true) {
    let password = await showHwpPasswordDialog(fileName, retryMessage);
    signal.throwIfAborted();
    if (password === null) throw new DocumentOpenCancelledError();

    let cipher: RecoveryCipher | null = null;
    try {
      if (wasm.documentGeneration !== generation) throw new DocumentOpenCancelledError();
      cipher = await RecoveryCipher.create(password);
      if (validateBeforeOpen) await validateBeforeOpen();
      signal.throwIfAborted();
      if (wasm.documentGeneration !== generation) throw new DocumentOpenCancelledError();
      wasm.loadDocumentWithPassword(data, password, fileName);
      wasm.setRecoveryCipher(cipher);
      cipher = null;
      return;
    } catch (error) {
      if (isDocumentOpenCancelled(error)) throw error;
      // CFB 암호문은 인증 태그가 없으므로 오입력과 암호화 데이터 손상을 완전히 구분할 수
      // 없다. 두 경우만 재입력 상태로 안내하고, 지원하지 않는 암호화/DRM 등은 원래의
      // 명시적 거부 오류를 유지한다.
      if (isPasswordRejectedError(error)) {
        retryMessage = t('ui.main.x71ae13062');
        continue;
      }
      throw passwordOpenFailure(error);
    } finally {
      // JavaScript 문자열을 확실히 zeroize할 수는 없지만, 대화상자 DOM과 이 지역 참조는
      // 시도 직후 해제한다. 최근 문서·URL·저장소·문서 메타데이터에는 전달하지 않는다.
      cipher?.dispose();
      password = '';
    }
  }
}

async function loadDocumentForOpen(
  data: Uint8Array,
  fileName: string,
  openSignal: AbortSignal,
  pdfSource?: PdfInputSource,
  validateBeforeOpen?: () => Promise<void>,
): Promise<DocumentInfo> {
  if (pdfSource || isPdfInput(data, fileName)) {
    if (!wasm.hasPdfImportCapability()) throw new Error(t('ui.main.x7ca9897bc'));
    const generation = wasm.documentGeneration;
    let imported: DocumentInfo | undefined;
    await showPdfImportDialog(pdfSource ?? { byteLength: data.byteLength, read: async () => data },
      fileName, options => wasm.getPdfImportPolicy(options), async (prepared, signal) => {
        if (validateBeforeOpen) await validateBeforeOpen();
        openSignal.throwIfAborted();
        imported = await wasm.loadImportedPdf(prepared, fileName, signal, generation);
      }, userSettings.getPdfImportLayout());
    openSignal.throwIfAborted();
    if (!imported) throw new Error('PDF_IMPORT_CANCELLED');
    return imported;
  }
  try {
    return wasm.loadDocument(data, fileName);
  } catch (error) {
    if (!isPasswordRequiredError(error)) throw error;
    await openPasswordProtectedDocument(data, fileName, openSignal, validateBeforeOpen);
    return wasm.getDocumentInfo();
  }
}

/**
 * 문서 열기가 실패하면 빈 쪽 상태로 남는다. WASM이 아직 이전 문서를 쥐고 있으면 그 뷰를
 * 되살려, 열기 실패가 이미 열어 둔 문서를 잃는 일로 번지지 않게 한다.
 */
function restoreViewAfterFailedOpen(): void {
  if (!canvasView || wasm.pageCount === 0) return;
  const signal = documentOpenSession.signal;
  const interrupted = pendingInitialization;
  if (signal && interrupted?.generation === wasm.documentGeneration && interrupted.signal.aborted) {
    pendingInitialization = { generation: interrupted.generation, signal };
    // 같은 문서의 툴바·캐럿까지 복원한다. 실패한 열기의 오류 메시지는 유지한다.
    void withBusyCursor(document.documentElement, () => initializeDocument(
      wasm.getDocumentInfo(), () => wasm.fileName, signal, { suppressDialogs: true, preserveStatus: true },
    )).catch(error => {
      if (!signal.aborted) log.warn('[main] 중단된 문서 초기화 복구 실패:', error);
    });
    return;
  }
  void canvasView.loadDocument().catch((error) => {
    log.warn('[main] 열기 실패 후 이전 문서 뷰 복구 실패:', error);
  });
}

function showLoadErrorUnlessCancelled(error: unknown): void {
  if (error === supersededOpen) return;
  if (isDocumentOpenCancelled(error)) {
    sbMessage().textContent = t('ui.main.x7f19973d4');
    restoreViewAfterFailedOpen();
    return;
  }
  showLoadError(error);
}

async function loadFile(
  file: File,
  options: { skipUnsavedGuard?: boolean; fileHandle?: FileSystemFileHandleLike | null } = {},
): Promise<boolean> {
  let signal: AbortSignal | undefined;
  try {
    if (!await canReplaceCurrentDocument(options.skipUnsavedGuard)) return false;
    const openSignal = beginDocumentOpen();
    signal = openSignal;
    const startTime = performance.now();
    // 파일 읽기만 감싼다. loadBytes가 여는 PDF 선택 대화창까지 busy를 소유하지 않는다.
    const { pdf, data } = await withBusyCursor(document.documentElement, async () => {
      await updateLoadProgress(0, t('ui.main.xd8d502959'), openSignal);
      const pdf = /\.pdf$/i.test(file.name)
        || isPdfInput(new Uint8Array(await file.slice(0, 1024).arrayBuffer()), file.name);
      const data = pdf ? new Uint8Array() : new Uint8Array(await file.arrayBuffer());
      if (!pdf) await updateLoadProgress(15, t('ui.main.x5e8b8bd01'), openSignal);
      return { pdf, data };
    });
    await loadBytes(data, file.name, options.fileHandle ?? null, startTime, { dataReadProgressShown: true, signal,
      ...(pdf ? { pdfSource: { byteLength: file.size, read: async () => new Uint8Array(await file.arrayBuffer()) } } : {}),
    });
    return true;
  } catch (error) {
    if (signal?.aborted) return false;
    showLoadErrorUnlessCancelled(error);
    return false;
  } finally {
    if (signal) finishDocumentOpen(signal);
  }
}

function prepareCanvasRendererDocument(signal: AbortSignal): void {
  pendingInitialization = { generation: wasm.documentGeneration, signal };
  canvasView?.prepareDocumentLoad();
}

async function loadBytes(
  data: Uint8Array,
  fileName: string,
  fileHandle: typeof wasm.currentFileHandle,
  startTime = performance.now(),
  options: { standardEditor?: boolean; viewportEdits?: import('./core/viewport-document-protocol').ViewportReplacement[]; signal?: AbortSignal; dataReadProgressShown?: boolean; skipRecent?: boolean; suppressDialogs?: boolean; pdfSource?: PdfInputSource; recoveryCipher?: RecoveryCipher; validateBeforeOpen?: () => Promise<void> } = {},
): Promise<void> {
  // 바이트로 여는 모든 경로(파일 열기 · ?url= · 자동저장 복구 · 호스트 API)의 공통 깔때기다.
  const signal = options.signal ?? beginDocumentOpen();
  try {
    signal.throwIfAborted();
    const pdf = Boolean(options.pdfSource) || isPdfInput(data, fileName);
    cancelPdfImport();
    const parameters = new URLSearchParams(window.location.search);
    const viewportLayout = parameters.has('layout')
      ? parameters.get('layout') === 'viewport' : userSettings.getAll().import.viewportLayout;
    if (viewportLayout && typeof Worker !== 'undefined' && typeof OffscreenCanvas !== 'undefined' && !options.standardEditor
        && !desktopTransport && chromeMode !== 'embed' && !pdf && !options.recoveryCipher
        && /\.hwpx?$/i.test(fileName)) {
      const { openViewportDocument } = await import('./view/viewport-document-session');
      await options.validateBeforeOpen?.();
      signal.throwIfAborted();
      try {
        const next = await openViewportDocument(data, fileName, {
          signal, background: parameters.get('background') !== 'paused',
          helperCount: parameters.get('helpers') === '2' ? 2 : parameters.get('helpers') === '1' ? 1 : 0,
          rendering: parameters.get('viewportRenderer') === 'svg' ? 'svg' : 'canvas2d',
          schedule: autosaveScheduleFromUserSettings(), webFonts: extensionViewerSettings,
          openFull: async (edits, dirty, position, command) => {
            await loadBytes(data, fileName, fileHandle, performance.now(), { standardEditor: true, viewportEdits: edits });
            if (dirty) documentState.markDirty('viewport-edit');
            if (position) inputHandler?.moveCursorTo(position);
            if (command) dispatcher.dispatch(command);
          },
        });
        retireViewportSession();
        viewportSession = next;
        canvasView?.prepareDocumentLoad();
        void autosaveManager.endDocument();
        wasm.releaseDocument();
        plugins.notifyDocumentSwap();
        eventBus.emit('document-swapped');
        documentState.markClean('document-replaced');
        if (!options.skipRecent) {
          recentSubmenuExpanded = false;
          void addRecentDoc({ fileName, sourceFormat: next.sourceFormat, handle: fileHandle })
            .catch(error => log.warn('[recent] 최근 문서 기록 실패:', error));
        }
        return;
      } catch (error) {
        if (!isPasswordRequiredError(error) && !String(error).includes('VIEWPORT_STANDARD_EDITOR_REQUIRED:')) throw error;
      }
    }
    let imported: DocumentInfo | undefined;
    if (pdf) {
      // 선택·재시도 대기는 처리 중이 아니다. 변환 진행은 취소 가능한 PDF 대화창이
      // 표시하며, 성공 뒤의 뷰 초기화부터 아래 busy 범위가 소유한다 (#8398).
      sbMessage().textContent = t('ui.main.xb417f6b08');
      await options.validateBeforeOpen?.();
      signal.throwIfAborted();
      imported = await loadDocumentForOpen(data, fileName, signal, options.pdfSource, options.validateBeforeOpen);
      signal.throwIfAborted();
    }
    // 일반 문서의 파싱·쪽 계산과 성공한 PDF의 뷰 초기화 동안 대기 커서를 든다.
    await withBusyCursor(document.documentElement, async () => {
      // 파싱 전에 먼저 빈 쪽 상태로 만든다 — 이전 문서를 붙잡고 있다가 한 번에 갈아치우면
      // 화면이 튀어 보인다. 파싱이 실패하면 아래 catch가 이전 문서 뷰를 되살린다.
      if (!pdf) canvasView?.showBlankPage();
      if (!pdf) {
        if (!options.dataReadProgressShown) {
          await updateLoadProgress(0, t('ui.main.x719b92c90'), signal);
        }
        await updateLoadProgress(25, t('ui.main.x6f379d794'), signal);
        await options.validateBeforeOpen?.();
      }
      signal.throwIfAborted();
      let docInfo = imported ?? await loadDocumentForOpen(data, fileName, signal, undefined, options.validateBeforeOpen);
      signal.throwIfAborted();
      if (options.viewportEdits?.length) {
        const edits = options.viewportEdits;
        wasm.runInBatch(() => {
          for (const {position, deleteCount, text} of edits) {
            const result = wasm.replaceText(position.sectionIndex, position.paragraphIndex, position.charOffset, deleteCount, text);
            if (!result.ok) throw new Error(t('ui.main.x0cd9d960e'));
          }
        });
        docInfo = wasm.getDocumentInfo();
      }
      if (options.recoveryCipher) {
        wasm.requiresPasswordForSave = true;
        wasm.setRecoveryCipher(options.recoveryCipher);
      }
      prepareCanvasRendererDocument(signal);
      // 문서가 갈렸다 — 빌린 핸들을 쥔 플러그인에 새 lease 를 준다. 알리지 않으면 그쪽만 옛
      // 문서를 계속 만진다(세대 검사가 잡아 DOCUMENT_RELEASED 로 끊긴다).
      plugins.notifyDocumentSwap();
      // [#7194] 같은 사실을 앱 안쪽에도 알린다. 종전에는 문서 교체 신호가
      // `open-document-bytes` 이벤트뿐이었는데, 그 이벤트를 거치는 열기 경로는 여섯 중
      // 하나(`open-document-bytes` 핸들러)뿐이다 — 드롭·파일 input·`?url=`·자동저장 복구·
      // 호스트 API 는 이 깔때기를 직접 부른다. 그래서 표 resize 런타임 캐시가 이전 문서의
      // 칸 좌표를 그대로 들고 살아남았다(`cachedTableRef` 는 `{sec, ppi, ci}` 라 문서가
      // 바뀌어도 신선도 검사를 통과한다 — 3184241).
      eventBus.emit('document-swapped');
      await updateLoadProgress(45, t('ui.main.x5facedde1'), signal);
      forgetConvertedHmlSaveHandle(fileHandle);
      forgetConvertedPdfSaveHandle(fileHandle);
      // Imported PDF handles are retained for identity checks/recent files; resolveSaveTarget
      // forces a different output until a converted HWP/HWPX handle has been published.
      wasm.currentFileHandle = fileHandle;

      // 최근 문서 기록 — 문서 로드 성공 직후, 폰트/모달 등 블로킹 UI 단계 이전에 기록한다.
      // 핸들이 있으면 라이브 재열기용으로 함께 기록하고, 없으면(드롭/input/URL 로드)
      // 메타-only 로 기록한다 — 목록에는 남기되 자동 재열기는 핸들 있는 항목만 가능하다.
      // 자동저장 복구본은 options.skipRecent 로 제외.
      if (!options.skipRecent) {
        recentSubmenuExpanded = false;
        void addRecentDoc({
          fileName: wasm.fileName,
          sourceFormat: wasm.getSourceFormat(),
          handle: fileHandle,
        }).catch((err) => log.warn('[recent] 최근 문서 기록 실패:', err));
      }

      await autosaveManager.beginDocument(
        { fileName: wasm.fileName, sourceFormat: wasm.getSourceFormat() },
        { discardPreviousDraft: true },
      );
      await updateLoadProgress(50, t('ui.main.x5df34be97'), signal);
      const elapsed = performance.now() - startTime;
      await initializeDocument(docInfo, () => t('ui.sbMessage.filePagesTimed', { p1: fileName, p2: docInfo.pageCount, p3: elapsed.toFixed(1) }), signal, {
        suppressDialogs: options.suppressDialogs,
      });
      retireViewportSession();
    });
  } finally {
    if (!options.signal) finishDocumentOpen(signal);
  }
}

const RECENT_SUBMENU_COLLAPSED_LIMIT = 8;
let recentSubmenuExpanded = false;

/** 파일 메뉴 "최근 문서" 서브패널을 최신 목록으로 다시 렌더한다(메뉴 open 시 호출). */
async function renderRecentSubmenu(): Promise<void> {
  const panel = document.getElementById('recent-docs-panel');
  if (!panel) return;

  let recents;
  try {
    recents = await listRecentDocs();
  } catch (err) {
    log.warn('[recent] 최근 문서 조회 실패:', err);
    return;
  }

  const makeItem = (opts: {
    label: string;
    cmd?: string;
    id?: string;
    right?: string;
    disabled?: boolean;
    title?: string;
    onClick?: () => void;
  }): HTMLElement => {
    const item = document.createElement('div');
    item.className = opts.disabled ? 'md-item disabled' : 'md-item';
    if (opts.cmd) item.dataset.cmd = opts.cmd;
    if (opts.id) item.dataset.id = opts.id;
    if (opts.title) item.title = opts.title;
    const icon = document.createElement('span');
    icon.className = 'md-icon';
    const label = document.createElement('span');
    label.className = 'md-label';
    label.textContent = opts.label;
    item.append(icon, label);
    if (opts.right) {
      const right = document.createElement('span');
      right.className = 'md-shortcut';
      right.textContent = opts.right;
      item.append(right);
    }
    if (opts.onClick) {
      item.addEventListener('click', (event) => {
        event.preventDefault();
        event.stopPropagation();
        opts.onClick?.();
      });
    }
    return item;
  };

  const frag = document.createDocumentFragment();
  if (recents.length === 0) {
    frag.append(makeItem({ label: t('menu.file.label.x46b91c'), disabled: true }));
  } else {
    const visibleRecents = recentSubmenuExpanded
      ? recents
      : recents.slice(0, RECENT_SUBMENU_COLLAPSED_LIMIT);
    for (const doc of visibleRecents) {
      frag.append(
        makeItem({
          label: doc.fileName,
          cmd: 'file:open-recent',
          id: doc.id,
          right: doc.sourceFormat.toUpperCase(),
          title: doc.fileName,
        }),
      );
    }
    if (!recentSubmenuExpanded && recents.length > RECENT_SUBMENU_COLLAPSED_LIMIT) {
      frag.append(makeItem({
        label: t('ui.main.x780587b65', { p1: String(recents.length - RECENT_SUBMENU_COLLAPSED_LIMIT) }),
        onClick: () => {
          recentSubmenuExpanded = true;
          void renderRecentSubmenu();
        },
      }));
    }
    const sep = document.createElement('div');
    sep.className = 'md-sep';
    frag.append(sep);
    frag.append(makeItem({ label: t('ui.main.x4c48e2422'), cmd: 'file:clear-recent' }));
  }

  panel.replaceChildren(frag);
  // 목록이 비면 서브메뉴 자체를 비활성(hover 열림 차단). updateMenuStates가
  // 렌더 이전(스테일) 내용으로 판정하므로 여기서 직접 갱신한다.
  panel.closest('.md-sub')?.classList.toggle('disabled', recents.length === 0);
}

function shouldSkipInitialAutosaveRecovery(): boolean {
  const params = new URLSearchParams(window.location.search);
  return params.has('url');
}

async function offerAutosaveRecoveryIfIdle(): Promise<void> {
  if (shouldSkipInitialAutosaveRecovery()) return;
  if (documentOpenSession.pending || viewportSession) return;

  try {
    const drafts = (await listAutosaveDrafts()).filter((draft) => draft.data.byteLength > 0);
    if (drafts.length === 0) return;
    if (documentOpenSession.pending || viewportSession) return;
    if (wasm.pageCount > 0 || documentState.isDirty()) return;

    const choice = await showAutosaveRecoveryDialog(drafts);
    if (choice.action === 'later') return;
    if (documentOpenSession.pending || wasm.pageCount > 0 || documentState.isDirty()) return;
    if (viewportSession) return;
    if (choice.action === 'delete-all') {
      await clearAutosaveDrafts();
      showToast({ message: t('ui.main.x45fab36a2'), durationMs: 2200 });
      return;
    }

    const draft = drafts.find((item) => item.id === choice.draftId);
    if (!draft) return;
    try {
      await restoreAutosaveDraft(draft);
    } catch (error) {
      showLoadErrorUnlessCancelled(error);
    }
  } catch (error) {
    log.warn('[autosave] 복구 후보 확인 실패:', error);
  }
}

async function restoreAutosaveDraft(draft: AutosaveDraft): Promise<void> {
  const fileName = recoveryFileName(draft.fileName);
  const generation = wasm.documentGeneration;
  let data: Uint8Array = new Uint8Array(draft.data);
  let cipher: RecoveryCipher | undefined;
  if (draft.protection) {
    let retryMessage: string | undefined;
    while (true) {
      let password = await showHwpPasswordDialog(fileName, retryMessage);
      if (password === null) throw new DocumentOpenCancelledError();
      try {
        const unlocked = await RecoveryCipher.unlock(draft, password);
        data = unlocked.data; cipher = unlocked.cipher; break;
      } catch { retryMessage = t('ui.main.x3c40fb53f'); }
      finally { password = ''; }
    }
  }
  try {
    await loadBytes(data, fileName, null, performance.now(), { standardEditor: true, skipRecent: true, recoveryCipher: cipher,
      validateBeforeOpen: async () => {
        if (wasm.documentGeneration !== generation) throw new DocumentOpenCancelledError();
        if (!sameRecoveryDraft(draft, await getAutosaveDraft(draft.id))) throw new Error(t('ui.main.xfc46a5eca'));
        if (wasm.documentGeneration !== generation) throw new DocumentOpenCancelledError();
      },
    });
  } catch (error) { cipher?.dispose(); throw error; }
  finally { if (draft.protection) data.fill(0); }
  await deleteAutosaveDraft(draft.id);
  documentState.markDirty('autosave-recovered');
  showToast({
    message: t('ui.main.recoveredOpen', { name: fileName }),
    durationMs: 5000,
  });
}


async function createNewDocument(): Promise<void> {
  performance.mark('rhwp:boot:new-doc:start');
  const signal = beginDocumentOpen();
  cancelPdfImport();
  const msg = sbMessage();
  try {
    await withBusyCursor(document.documentElement, async () => {
      msg.textContent = t('ui.main.x3fd6c0908');
      const docInfo = wasm.createNewDocument();
      performance.mark('rhwp:boot:new-doc:engine');
      performance.measure('rhwp:boot:new-doc-engine', 'rhwp:boot:new-doc:start', 'rhwp:boot:new-doc:engine');
      eventBus.emit('document-swapped');
      prepareCanvasRendererDocument(signal);
      plugins.notifyDocumentSwap();
      await autosaveManager.beginDocument(
        { fileName: wasm.fileName, sourceFormat: wasm.getSourceFormat() },
        { discardPreviousDraft: true },
      );
      // 빈 문서는 사용자 파일의 원본 글꼴이 없으므로 확인창 없이 바로 편집한다.
      await initializeDocument(docInfo, () => t('ui.sbMessage.filePages', { p1: wasm.fileName, p2: docInfo.pageCount }), signal, {
        suppressLocalFontPrompt: true,
      });
      retireViewportSession();
    });
  } catch (error) {
    if (signal.aborted) return;
    msg.textContent = t('ui.main.xd402eb822', { p1: String(error) });
    log.error('[main] 새 문서 생성 실패:', error);
  } finally {
    finishDocumentOpen(signal);
  }
}

/**
 * WASM 초기화 뒤 아무 문서도 열리지 않았으면 빈 문서를 열어 바로 편집할 수 있게 한다.
 * 회색 작업 영역만 남은 시작 화면은 편집기가 준비되지 않은 것처럼 보인다.
 * 문서를 넘겨받는 진입점(?url=, 자동저장 복구, PWA launch queue)이 이미 문서를 열었으면
 * 건드리지 않는다. embed 프로파일은 호스트가 문서 교체를 통제하므로 제외한다.
 */
async function openBlankDocumentIfIdle(): Promise<void> {
  if (chromeMode === 'embed') return;
  if (documentOpenSession.pending || viewportSession) return;
  if (wasm.pageCount > 0 || documentState.isDirty()) return;
  await createNewDocument();
}

async function canReplaceCurrentDocument(skipUnsavedGuard?: boolean): Promise<boolean> {
  if (skipUnsavedGuard) return true;
  if (viewportSession) return viewportSession.confirmReplace();
  return confirmSaveBeforeReplacingDocument(commandServices, {
    // embed: unsaved guard의 '저장'은 registry를 우회한 직접 호출이라 커맨드 필터로는
    // 닫히지 않고, 로컬 저장은 호스트 저장소에 반영되지 않은 채 dirty만 해제한다 —
    // 다이얼로그에서 로컬 저장 선택지를 막고, 버릴지/취소할지는 사용자가 고른다.
    allowLocalSave: chromeMode !== 'embed',
  });
}

// 커맨드에서 새 문서 생성 호출
eventBus.on('create-new-document', (payload) => {
  void (async () => {
    const options = payload as { skipUnsavedGuard?: boolean } | undefined;
    if (!await canReplaceCurrentDocument(options?.skipUnsavedGuard)) return;
    await createNewDocument();
  })();
});
eventBus.on('open-document-bytes', async (payload) => {
  const data = payload as {
    bytes: Uint8Array;
    fileName: string;
    fileHandle: typeof wasm.currentFileHandle;
    skipUnsavedGuard?: boolean;
    /** 문서 비교 등: 로드 완료를 기다리는 쪽과 짝을 맞출 때만 전달 */
    requestId?: string;
  };
  const notifyDone = (ok: boolean, error?: string) => {
    if (!data.requestId) return;
    eventBus.emit('open-document-bytes:done', { requestId: data.requestId, ok, error });
  };
  try {
    if (!await canReplaceCurrentDocument(data.skipUnsavedGuard)) {
      notifyDone(false, t('ui.main.xdaeef5eaf'));
      return;
    }
    await loadBytes(data.bytes, data.fileName, data.fileHandle);
    notifyDone(true);
  } catch (error) {
    // #265: WASM 파서 에러 (예: HWP 3.0 미지원) 를 사용자에게 전파
    showLoadErrorUnlessCancelled(error);
    const msg = isDocumentOpenCancelled(error)
      ? t('ui.main.xdaeef5eaf')
      : error instanceof Error ? error.message : String(error);
    notifyDone(false, msg);
  }
});

// 수식 더블클릭 → 수식 편집 대화상자
eventBus.on('equation-edit-request', () => {
  dispatcher.dispatch('insert:equation-edit');
});

// [#4694] 차트 더블클릭 → 차트 데이터 편집 대화상자
eventBus.on('chart-data-edit-request', () => {
  dispatcher.dispatch('insert:chart-data-edit');
});

/**
 * URL 파라미터(?url=)로 전달된 HWP 파일을 자동 로드한다.
 * Chrome 확장 프로그램에서 뷰어 탭을 열 때 사용.
 */
async function loadFromUrlParam(): Promise<void> {
  const params = new URLSearchParams(window.location.search);
  const fileUrl = params.get('url');
  if (!fileUrl) return;

  const fileName = params.get('filename') || fileUrl.split('/').pop()?.split('?')[0] || 'document.hwp';
  const msg = sbMessage();

  try {
    msg.textContent = t('ui.main.xada96047a');
    log.info(`[loadFromUrlParam] ${fileUrl}`);

    let response: Response;

    // Chrome 확장 환경: Service Worker를 통한 CORS 우회 fetch
    if (typeof chrome !== 'undefined' && chrome.runtime?.sendMessage) {
      try {
        response = await fetch(fileUrl);
      } catch {
        // 직접 fetch 실패 시 Service Worker 프록시
        const result = await chrome.runtime.sendMessage({ type: 'fetch-file', url: fileUrl });
        if (result.error) throw new Error(result.error);
        const data = new Uint8Array(result.data);
        assertRemoteDocumentBytes(data);
        await loadBytes(data, fileName, null);
        return;
      }
    } else {
      response = await fetch(fileUrl);
    }

    if (!response.ok) throw new Error(`HTTP ${response.status}: ${response.statusText}`);
    const contentType = response.headers.get('content-type');
    const buffer = await response.arrayBuffer();
    const data = new Uint8Array(buffer);
    assertRemoteDocumentBytes(data, contentType);
    await loadBytes(data, fileName, null);
  } catch (error) {
    if (isDocumentOpenCancelled(error)) {
      showLoadErrorUnlessCancelled(error);
      return;
    }
    // 로컬 file:// 로드 실패 + "파일 URL 액세스 허용" 미허용 → 전용 안내 (#1131)
    if (fileUrl.startsWith('file:') && typeof chrome !== 'undefined') {
      const allowed = await isFileSchemeAccessAllowed();
      if (allowed === false) {
        showFileUrlAccessGuidance();
        return;
      }
    }
    showLoadErrorUnlessCancelled(error);
  }
}

/**
 * 확장 프로그램의 "파일 URL에 대한 액세스 허용" 권한 상태를 조회한다 (#1131).
 *
 * 확장 페이지에서만 의미가 있다. API 부재(비-확장 환경 등) 시 판정 불가로
 * `null` 을 반환하여 호출부가 기존 동작(일반 에러)으로 폴백하도록 한다.
 *
 * @returns 허용=true, 미허용=false, 판정 불가=null
 */
async function isFileSchemeAccessAllowed(): Promise<boolean | null> {
  const ext = (typeof chrome !== 'undefined' ? chrome.extension : undefined) as
    | { isAllowedFileSchemeAccess?: () => Promise<boolean> }
    | undefined;
  if (!ext?.isAllowedFileSchemeAccess) return null;
  try {
    return await ext.isAllowedFileSchemeAccess();
  } catch {
    return null;
  }
}

/**
 * 로컬 file:// 문서를 열 때 "파일 URL 액세스 허용" 권한이 꺼져 있어 로드가
 * 실패한 경우, 일반 "Failed to fetch" 대신 원인과 해결 방법을 안내한다 (#1131).
 *
 * 설정 화면(chrome://extensions/?id=...)은 일반 링크로는 열리지 않으므로
 * 확장 컨텍스트의 chrome.tabs.create 로 연다.
 */
function showFileUrlAccessGuidance(): void {
  const errMsg = t('message.fileUrlAccessRequired');
  const sb = sbMessage();
  if (sb) sb.textContent = t('ui.main.x119359d4f');
  log.error('[main] file:// 로드 실패 — 파일 URL 액세스 미허용 (#1131)');
  showToast({
    message: errMsg,
    durationMs: 0, // 사용자가 읽고 직접 닫기
    confirmLabel: t('ui.main.x468266d63'),
    action: {
      label: t('ui.main.x9009d3119'),
      onClick: () => {
        if (typeof chrome !== 'undefined' && chrome.tabs?.create && chrome.runtime?.id) {
          chrome.tabs.create({ url: `chrome://extensions/?id=${chrome.runtime.id}` });
        }
      },
    },
  });
}

/**
 * 파일 로드 실패 시 사용자에게 에러를 명확히 알린다 (#265).
 *
 * 상태 표시줄은 22px 한 줄로 긴 에러 메시지가 ellipsis 로 잘리므로,
 * 우상단 토스트 (긴 메시지 줄바꿈 지원 · 사용자 닫기 · action 링크) 를
 * 병행 사용한다.
 */
function showLoadError(error: unknown): void {
  const raw = String(error).replace(/^Error:\s*/, '');
  const errMsg = t('ui.main.x926eaf58a', { p1: String(raw) });
  const sb = sbMessage();
  if (sb) sb.textContent = errMsg;
  log.error('[main] 파일 로드 실패:', error);
  restoreViewAfterFailedOpen();
  showToast({
    message: errMsg,
    durationMs: 0, // 에러는 자동 페이드 없음 — 사용자가 읽고 닫기
    confirmLabel: t('ui.main.x468266d63'),
  });
}

const initPromise = initialize();

if (desktopTransport) {
  let savedFormat: { documentEpoch: number; format: 'hwp' | 'hwpx' } | undefined;
  let composing = false;
  document.addEventListener('compositionstart', () => { composing = true; }, true);
  document.addEventListener('compositionend', () => { composing = false; }, true);

  const state = (): DesktopState => {
    const hasDocument = wasm.hasLoadedDocument();
    const revision = documentAgent?.getDocumentRevision() ?? { documentEpoch: 0, changeSeq: 0 };
    const sourceFormat = wasm.getSourceFormat();
    const format = savedFormat?.documentEpoch === revision.documentEpoch
      ? savedFormat.format : isDesktopFormat(sourceFormat) ? sourceFormat : null;
    return {
      ...revision,
      hasDocument,
      fileName: hasDocument ? wasm.fileName : '',
      format: hasDocument ? format : null,
      dirty: documentState.isDirty(),
      canNativeSave: hasDocument && isDesktopFormat(sourceFormat) && !wasm.requiresPasswordForSave,
    };
  };

  const host = new DesktopHost(desktopTransport, {
    state,
    async load(bytes, fileName, validate) {
      try {
        await loadBytes(bytes, fileName, null, performance.now(), {
          validateBeforeOpen: async () => validate(),
        });
      } catch (error) {
        restoreViewAfterFailedOpen();
        if (isDocumentOpenCancelled(error)) throw new Error(t('ui.main.xdaeef5eaf'));
        throw error;
      }
    },
    export(format) {
      flushDeferredPaginationBeforeExplicitOutput(commandServices, 'desktop-save');
      const artifact = exportDocumentWithReportForFormat(wasm, format);
      if (artifact.contentLoss && artifact.contentLoss.count > 0) {
        throw new Error(t('ui.main.x1841740ab', { p1: String(artifact.contentLoss.count) }));
      }
      return artifact.bytes;
    },
    async saved(fileName, format) {
      savedFormat = { documentEpoch: state().documentEpoch, format };
      await completeHostSave(fileName);
      commandServices.refreshDocumentStatus();
    },
    async discard() {
      documentState.markClean('host-discard');
      await autosaveManager.discardCurrentDraft('host-discard');
    },
    theme(theme) {
      document.documentElement.dataset.rhwpDesktopTheme = theme;
      const mode = theme === 'highContrast' ? 'system' : theme;
      const effective = setThemeMode(mode);
      eventBus.emit('theme-changed', { mode, effective });
      eventBus.emit('command-state-changed');
    },
    lock() {
      if (documentOpenSession.pending) throw new Error(t('ui.main.x345ed86a7'));
      if (composing) throw new Error(t('ui.main.xc69bf551c'));
      const focus = document.activeElement;
      const wasInert = document.body.inert;
      const blockShortcuts = (event: KeyboardEvent) => {
        event.preventDefault();
        event.stopImmediatePropagation();
      };
      window.addEventListener('keydown', blockShortcuts, true);
      document.body.inert = true;
      return () => {
        window.removeEventListener('keydown', blockShortcuts, true);
        document.body.inert = wasInert;
        if (focus instanceof HTMLElement && focus.isConnected) focus.focus({ preventScroll: true });
      };
    },
  });
  desktopHost = host;

  const onFileNameChanged = wasm.onFileNameChanged;
  let notificationQueued = false;
  const notifyDesktop = () => {
    if (notificationQueued) return;
    notificationQueued = true;
    queueMicrotask(() => {
      notificationQueued = false;
      host.notifyChanged();
    });
  };
  wasm.onFileNameChanged = fileName => {
    onFileNameChanged?.(fileName);
    notifyDesktop();
  };
  eventBus.on('document-dirty-changed', notifyDesktop);
  eventBus.on('document-mutated', notifyDesktop);
  eventBus.on('document-agent-changed', notifyDesktop);
  eventBus.on('document-swapped', notifyDesktop);
  void initPromise.then(async () => {
    await startupDocumentFlow;
    if (rendererInitialized) host.notifyReady();
    else host.notifyFailed();
  }).catch(error => {
    log.error('[desktop] Studio initialization failed', error);
    host.notifyFailed();
  });
}

// 첫 실행이면 스킨 선택을 안내한다 (초기화 성공 후, 임베드 모드 제외).
// initialize() 는 실패해도 내부에서 삼키고 resolve 하므로, 렌더러가 실제로
// 준비된 경우에만 띄운다 — 실패 화면 위에 안내가 겹치고 1회성 플래그가
// 소모되는 것을 막는다.
void initPromise.then(() => {
  if (!rendererInitialized) return;
  if (!desktopTransport) maybeShowSkinOnboarding();
  // 내장 AI 도우미. 최상위 창의 studio 에서만 자동으로 올린다 — iframe 으로 넣은 studio 는
  // 호스트가 고른 플러그인만 가진다(`plugins.load('ai-assistant')` 로 직접 올릴 수는 있다).
  // 실패해도 편집기는 그대로 쓸 수 있어야 하므로 로그만 남긴다.
  if (__RHWP_AI__ && sidePanels && window.parent === window) {
    plugins.load('ai-assistant').catch((error) => log.error('[main] AI 도우미 로드 실패', error));
  }
});

const hostPasswordSave = new HostPasswordSave({
  wasm,
  revision: () => {
    if (documentOpenSession.pending) throw new PasswordSaveError('DOCUMENT_OPEN_PENDING');
    if (!documentAgent) throw new PasswordSaveError('NO_DOCUMENT');
    return documentAgent.getDocumentRevision();
  },
  completeHostSave,
});

installEmbedRuntime({
  hostWindow: window,
  parentWindow: window.parent,
  subscribeCommandError: (listener) => eventBus.on('command-error', listener),
  subscribeDocumentChanged: (listener) => eventBus.on('document-agent-changed', listener),
  subscribeFieldChanged: (listener) => {
    // 연결마다 새로 센다 — 직전 누름틀 기억이 다른 세션으로 새지 않게.
    return subscribeFieldChanges(eventBus, (fieldId) => {
      try {
        return wasm.getFieldList().find((field) => field.fieldId === fieldId && !field.cellField)?.name ?? '';
      } catch {
        return '';
      }
    }, listener);
  },
  handlers: {
    async ready() {
      await initPromise;
      if (rendererInitializationError !== null) {
        throw new StudioInitializationError(rendererInitializationError);
      }
      return true;
    },
    async loadFile(data, fileName, skipUnsavedGuard, suppressDialogs) {
      await initPromise;
      if (!await canReplaceCurrentDocument(skipUnsavedGuard)) {
        throw new Error(t('ui.main.xdaeef5eaf'));
      }
      await loadBytes(data, fileName, null, undefined, { suppressDialogs });
      return { pageCount: wasm.pageCount };
    },
    async getCommandErrorState() {
      await initPromise;
      return inputHandler?.getCommandErrorState() ?? null;
    },
    async pageCount() {
      await initPromise;
      return wasm.pageCount;
    },
    async getRendererDiagnostics(pageIndex) {
      await initPromise;
      const selection = canvasView?.getRendererSessionDiagnostics() ?? null;
      return {
        schemaVersion: 1 as const,
        request: rendererRuntimeRequest,
        initialized: rendererInitialized,
        initializationError: rendererInitializationError,
        effectiveBackend: selection?.effectiveBackend ?? null,
        backendFallbackReason: selection?.fallbackReason ?? renderBackendFallbackReason,
        selection,
        page: {
          index: pageIndex,
          canvaskit: canvasView?.getCanvasKitRenderDiagnostics(pageIndex) ?? null,
        },
      };
    },
    async getFontDecisionTrace(pageIndex, maxCharacters) {
      await initPromise;
      return enrichFontDecisionTrace(
        wasm.getFontDecisionTrace(pageIndex, maxCharacters),
        {
          canvasKitEvidence: record =>
            canvasView?.getCanvasKitFontDecisionEvidence(pageIndex, record) ?? null,
        },
      );
    },
    async getPageSvg(page, profile) {
      await initPromise;
      // 인자 없는 기존 호출은 종전 경로 그대로(화면 렌더). 인쇄·PDF 호스트는 'print' 를 넘겨
      // editor_only 노드(#3375/#4379)를 뺀 SVG 를 받는다.
      return profile === undefined ? wasm.renderPageSvg(page) : wasm.renderPageSvgWithProfile(page, profile);
    },
    async exportHwp() {
      await initPromise;
      return wasm.exportHwp();
    },
    async exportHwpx() {
      await initPromise;
      return wasm.exportHwpx();
    },
    async exportHml() {
      await initPromise;
      return wasm.exportHml();
    },
    async getHmlSaveState() {
      await initPromise;
      return wasm.getHmlSaveState();
    },
    async exportHwpVerify() {
      await initPromise;
      return JSON.parse(wasm.exportHwpVerify());
    },
    async notifySaved(fileName) {
      await initPromise;
      return completeHostSave(fileName);
    },
    passwordSave: {
      async getState() {
        await initPromise;
        return hostPasswordSave.getState();
      },
      async export(request) {
        await initPromise;
        return hostPasswordSave.export(request);
      },
      async acknowledge(request) {
        await initPromise;
        return hostPasswordSave.acknowledge(request);
      },
    },
    async getDocumentState() {
      await initPromise;
      if (!documentAgent) throw new Error('Document agent is not initialized');
      return documentAgent.getDocumentState();
    },
    async getSelectionContext() {
      await initPromise;
      if (!documentAgent) throw new Error('Document agent is not initialized');
      return documentAgent.getSelectionContext();
    },
    async applyTextCommand(command) {
      await initPromise;
      if (!documentAgent) throw new Error('Document agent is not initialized');
      return documentAgent.applyTextCommand(command);
    },
    async revertTextCommand(command) {
      await initPromise;
      if (!documentAgent) throw new Error('Document agent is not initialized');
      return documentAgent.revertTextCommand(command);
    },
    async focusTarget(target) {
      await initPromise;
      if (!documentAgent) throw new Error('Document agent is not initialized');
      return documentAgent.focusTarget(target);
    },

    // ── 브리지 확장 (P4) — 자동화·플러그인·창 제어 ─────────
    // 부모가 보내는 것은 데이터뿐이다. 함수를 받는 표면(확장 커맨드 등록)은 iframe 안의
    // 플러그인만 쓸 수 있고, 그래서 RPC 에 없다.
    async automationList() { await initPromise; return automation.listCommands(); },
    async automationMenuModel() { await initPromise; return automation.getMenuModel(); },
    async automationIsEnabled(id) { await initPromise; return automation.isEnabled(id); },
    async automationExecute(id, params, options) {
      await initPromise;
      return automation.execute(id, params, options);
    },
    async automationContext() { await initPromise; return automation.getContext(); },
    async pluginList() { await initPromise; return plugins.list(); },
    async pluginLoad(id) { await initPromise; return plugins.load(id); },
    async pluginUnload(id) { await initPromise; await plugins.unload(id); return { ok: true }; },
    async pluginInvoke(id, method, args) { await initPromise; return plugins.invoke(id, method, args); },
    async chromeGet() { return getChromeVisibility(); },
    async chromeSet(next) { return setChromeVisibility(next as Partial<ChromeVisibility>); },
  },
});
