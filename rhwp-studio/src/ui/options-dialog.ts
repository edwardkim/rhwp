/**
 * 환경 설정 대화상자 (도구 > 환경 설정)
 *
 * 탭 구조: [글꼴] (향후 [편집], [보기] 등 탭 추가 가능)
 */
import { ModalDialog } from './dialog';
import { userSettings } from '@/core/user-settings';
import { FontSetDialog } from './font-set-dialog';
import { LocalFontListDialog } from './local-font-list-dialog';
import {
  clearStoredLocalFonts,
  changedLocalFontNames,
  detectLocalFonts,
  getLocalFontRecords,
  getLocalFontState,
  isLocalFontAccessSupported,
  loadStoredLocalFonts,
  type LocalFontState,
} from '@/core/local-fonts';
import type { EventBus } from '@/core/event-bus';
import type { PdfImportLayout } from '@/core/pdf-import-layout';

import { t as i18nText, readLocalePreference, setPreferredLocale, type LocalePreference } from '../i18n/index.ts';
import { showToast } from './toast';
export class OptionsDialog extends ModalDialog {
  private localeSelect!: HTMLSelectElement;
  private showRecentCheck!: HTMLInputElement;
  private recentCountInput!: HTMLInputElement;
  private recoveryEnabledCheck!: HTMLInputElement;
  private recoveryIntervalInput!: HTMLInputElement;
  private idleSaveEnabledCheck!: HTMLInputElement;
  private idleDelayInput!: HTMLInputElement;
  private viewportLayoutCheck!: HTMLInputElement;
  private defaultHtmlTableBorderCheck!: HTMLInputElement;
  private pdfPrintGuidanceCheck!: HTMLInputElement;
  private pdfImportEditableRadio!: HTMLInputElement;

  constructor(private readonly eventBus?: EventBus, private readonly documentFontCandidates?: () => string[], private readonly initialTab: 'font' | 'general' = 'font') {
    super(i18nText('dialog.options.title'), 480);
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');
    body.className = 'opt-body';

    // 탭 헤더
    const tabs = document.createElement('div');
    tabs.className = 'dialog-tabs';

    const generalTab = document.createElement('button');
    generalTab.className = 'dialog-tab' + (this.initialTab === 'general' ? ' active' : '');
    generalTab.textContent = i18nText('dialog.options.generalTab');
    generalTab.dataset.tab = 'general';
    tabs.appendChild(generalTab);

    const fontTab = document.createElement('button');
    fontTab.className = 'dialog-tab' + (this.initialTab === 'font' ? ' active' : '');
    fontTab.textContent = i18nText('dialog.options.fontTab.text');
    fontTab.dataset.tab = 'font';
    tabs.appendChild(fontTab);

    const fileTab = document.createElement('button');
    fileTab.className = 'dialog-tab';
    fileTab.textContent = i18nText('dialog.options.fileTab.text');
    fileTab.dataset.tab = 'file';
    tabs.appendChild(fileTab);

    body.appendChild(tabs);

    const generalPanel = this.createGeneralPanel();
    generalPanel.className = 'dialog-tab-panel opt-tab-panel' + (this.initialTab === 'general' ? ' active' : '');
    generalPanel.dataset.tab = 'general';
    body.appendChild(generalPanel);

    // 글꼴 탭 패널
    const fontPanel = this.createFontPanel();
    fontPanel.className = 'dialog-tab-panel opt-tab-panel' + (this.initialTab === 'font' ? ' active' : '');
    fontPanel.dataset.tab = 'font';
    body.appendChild(fontPanel);

    const filePanel = this.createFilePanel();
    filePanel.className = 'dialog-tab-panel opt-tab-panel';
    filePanel.dataset.tab = 'file';
    body.appendChild(filePanel);

    // 탭 클릭 이벤트 (향후 탭 추가 대비)
    tabs.addEventListener('click', (e) => {
      const btn = (e.target as HTMLElement).closest('.dialog-tab') as HTMLElement | null;
      if (!btn) return;
      const tabId = btn.dataset.tab;
      tabs.querySelectorAll('.dialog-tab').forEach(t => t.classList.remove('active'));
      body.querySelectorAll('.dialog-tab-panel').forEach(p => p.classList.remove('active'));
      btn.classList.add('active');
      const panel = body.querySelector(`.dialog-tab-panel[data-tab="${tabId}"]`);
      panel?.classList.add('active');
    });

    return body;
  }

  private createGeneralPanel(): HTMLElement {
    const panel = document.createElement('div');
    const section = document.createElement('div');
    section.className = 'dialog-section';
    const label = document.createElement('label');
    label.htmlFor = 'opt-display-language';
    label.textContent = i18nText('dialog.options.displayLanguage');
    this.localeSelect = document.createElement('select');
    this.localeSelect.id = label.htmlFor;
    this.localeSelect.className = 'dialog-select opt-language-select';
    for (const [value, text] of [
      ['auto', i18nText('dialog.options.languageAuto')],
      ['ko', '한국어'],
      ['en', 'English'],
    ]) {
      const option = document.createElement('option');
      option.value = value;
      option.textContent = text;
      this.localeSelect.appendChild(option);
    }
    this.localeSelect.value = readLocalePreference();
    const row = document.createElement('div');
    row.className = 'dialog-row opt-row opt-language-row';
    row.append(label, this.localeSelect);
    const hint = document.createElement('p');
    hint.className = 'opt-desc';
    hint.textContent = i18nText('dialog.options.languageHint');
    section.append(row, hint);
    panel.appendChild(section);
    return panel;
  }

  private createFontPanel(): HTMLElement {
    const panel = document.createElement('div');
    const fs = userSettings.getFontSettings();

    // ── 글꼴 보기 섹션 ──
    const viewSection = document.createElement('div');
    viewSection.className = 'dialog-section';

    const viewTitle = document.createElement('div');
    viewTitle.className = 'dialog-section-title';
    viewTitle.textContent = i18nText('dialog.options.viewTitle.text');
    viewSection.appendChild(viewTitle);

    // 최근 사용 글꼴 보이기
    const recentRow = document.createElement('div');
    recentRow.className = 'dialog-row opt-row';

    this.showRecentCheck = document.createElement('input');
    this.showRecentCheck.type = 'checkbox';
    this.showRecentCheck.id = 'opt-show-recent';
    this.showRecentCheck.checked = fs.showRecentFonts;

    const recentLabel = document.createElement('label');
    recentLabel.htmlFor = 'opt-show-recent';
    recentLabel.textContent = i18nText('dialog.options.recentLabel.text');

    this.recentCountInput = document.createElement('input');
    this.recentCountInput.type = 'number';
    this.recentCountInput.className = 'dialog-input opt-count-input';
    this.recentCountInput.min = '1';
    this.recentCountInput.max = '5';
    this.recentCountInput.value = String(fs.recentFontCount);

    const countLabel = document.createElement('span');
    countLabel.className = 'opt-count-label';
    countLabel.textContent = i18nText('dialog.options.countLabel.text');

    recentRow.appendChild(this.showRecentCheck);
    recentRow.appendChild(recentLabel);
    recentRow.appendChild(this.recentCountInput);
    recentRow.appendChild(countLabel);
    viewSection.appendChild(recentRow);

    panel.appendChild(viewSection);

    // ── 대표 글꼴 등록 섹션 ──
    const fontSetSection = document.createElement('div');
    fontSetSection.className = 'dialog-section';

    const fontSetTitle = document.createElement('div');
    fontSetTitle.className = 'dialog-section-title';
    fontSetTitle.textContent = i18nText('dialog.options.fontSetTitle.text');
    fontSetSection.appendChild(fontSetTitle);

    const fontSetDesc = document.createElement('p');
    fontSetDesc.className = 'opt-desc';
    fontSetDesc.textContent = i18nText('dialog.options.fontSetDesc.text');
    fontSetSection.appendChild(fontSetDesc);

    const fontSetBtn = document.createElement('button');
    fontSetBtn.className = 'dialog-btn opt-fontset-btn';
    fontSetBtn.textContent = i18nText('dialog.options.fontSetBtn.text');
    fontSetBtn.addEventListener('click', () => {
      const dlg = new FontSetDialog();
      dlg.show();
    });
    fontSetSection.appendChild(fontSetBtn);

    panel.appendChild(fontSetSection);

    // ── 로컬 글꼴 섹션 ──
    const localSection = document.createElement('div');
    localSection.className = 'dialog-section';

    const localTitle = document.createElement('div');
    localTitle.className = 'dialog-section-title';
    localTitle.textContent = i18nText('dialog.options.localTitle.text');
    localSection.appendChild(localTitle);

    const localDesc = document.createElement('p');
    localDesc.className = 'opt-desc';
    localDesc.textContent = i18nText('dialog.options.localDesc.text');
    localSection.appendChild(localDesc);

    const localRow = document.createElement('div');
    localRow.className = 'dialog-row opt-row opt-local-actions';

    const localBtn = document.createElement('button');
    localBtn.className = 'dialog-btn opt-fontset-btn';
    localBtn.textContent = i18nText('dialog.options.localBtn.text');

    const listBtn = document.createElement('button');
    listBtn.className = 'dialog-btn opt-fontset-btn';
    listBtn.textContent = i18nText('dialog.localFontList.button');
    listBtn.addEventListener('click', async () => {
      try { await loadStoredLocalFonts(); } catch { /* 현재 메모리의 목록을 표시한다. */ }
      new LocalFontListDialog().show();
    });

    const resetBtn = document.createElement('button');
    resetBtn.className = 'dialog-btn opt-fontset-btn';
    resetBtn.textContent = i18nText('dialog.options.resetBtn.text');

    const localStatus = document.createElement('p');
    localStatus.className = 'opt-local-status';

    const updateLocalStatus = (message?: string): void => {
      const state = getLocalFontState();
      localStatus.textContent = message ?? formatLocalFontStatus(state);
      resetBtn.disabled = !state.stored;
      localBtn.textContent = state.stored ? i18nText('dialog.options.localBtn.text.x827ff8') : i18nText('dialog.options.localBtn.text');
    };

    updateLocalStatus(i18nText('dialog.options.updateLocalStatus.label'));
    void loadStoredLocalFonts().then(
      () => updateLocalStatus(),
      () => updateLocalStatus(i18nText('dialog.options.updateLocalStatus.label.x562451')),
    );

    localBtn.addEventListener('click', async () => {
      if (!isLocalFontAccessSupported()) {
        localStatus.textContent = getLocalFontState().method === 'font-presence-probe'
          ? i18nText('dialog.options.localStatus.text')
          : i18nText('dialog.options.localStatus.text.xc0a701');
        return;
      }
      localBtn.disabled = true;
      resetBtn.disabled = true;
      localStatus.textContent = i18nText('dialog.options.localStatus.text.xfd877c');
      try {
        const before = getLocalFontRecords({ includeRegistered: true });
        const fonts = await detectLocalFonts({ force: true, candidateFamilies: this.documentFontCandidates?.() });
        updateLocalStatus();
        const changedNames = changedLocalFontNames(before, getLocalFontRecords({ includeRegistered: true }));
        this.eventBus?.emit('local-fonts-changed', { fonts, changedNames, source: 'options-dialog' });
      } catch (error) {
        updateLocalStatus(describeLocalFontDetectionError(error));
      }
      localBtn.disabled = false;
    });

    resetBtn.addEventListener('click', async () => {
      localBtn.disabled = true;
      resetBtn.disabled = true;
      localStatus.textContent = i18nText('dialog.options.localStatus.text.x4e6625');
      try {
        const before = getLocalFontRecords({ includeRegistered: true });
        await clearStoredLocalFonts();
        updateLocalStatus(i18nText('dialog.options.updateLocalStatus.label.xcbeff3'));
        this.eventBus?.emit('local-fonts-changed', { fonts: [], changedNames: changedLocalFontNames(before, []), source: 'options-dialog-clear' });
      } catch {
        updateLocalStatus(i18nText('dialog.options.updateLocalStatus.label.x1ca5cc'));
      }
      localBtn.disabled = false;
    });

    localRow.appendChild(localBtn);
    localRow.appendChild(listBtn);
    localRow.appendChild(resetBtn);
    localSection.appendChild(localRow);
    localSection.appendChild(localStatus);

    panel.appendChild(localSection);

    return panel;
  }

  private createFilePanel(): HTMLElement {
    const panel = document.createElement('div');
    const autosave = userSettings.getAutosaveSettings();
    const dialogSettings = userSettings.getDialogSettings();

    const saveSection = document.createElement('div');
    saveSection.className = 'dialog-section';

    const saveTitle = document.createElement('div');
    saveTitle.className = 'dialog-section-title';
    saveTitle.textContent = i18nText('dialog.options.saveTitle.text');
    saveSection.appendChild(saveTitle);

    const desc = document.createElement('p');
    desc.className = 'opt-desc';
    desc.textContent = i18nText('dialog.options.desc.text');
    saveSection.appendChild(desc);

    this.recoveryEnabledCheck = document.createElement('input');
    this.recoveryEnabledCheck.type = 'checkbox';
    this.recoveryEnabledCheck.id = 'opt-recovery-enabled';
    this.recoveryEnabledCheck.checked = autosave.recoveryEnabled;

    this.recoveryIntervalInput = document.createElement('input');
    this.recoveryIntervalInput.type = 'number';
    this.recoveryIntervalInput.className = 'dialog-input opt-interval-input';
    this.recoveryIntervalInput.min = '1';
    this.recoveryIntervalInput.max = '120';
    this.recoveryIntervalInput.value = String(autosave.recoveryIntervalMinutes);

    saveSection.appendChild(createAutosaveNumberRow({
      checkbox: this.recoveryEnabledCheck,
      labelText: i18nText('dialog.options.createFilePanel.label'),
      numberInput: this.recoveryIntervalInput,
      unitText: i18nText('dialog.options.createFilePanel.label.x3f334d'),
    }));

    this.idleSaveEnabledCheck = document.createElement('input');
    this.idleSaveEnabledCheck.type = 'checkbox';
    this.idleSaveEnabledCheck.id = 'opt-idle-save-enabled';
    this.idleSaveEnabledCheck.checked = autosave.idleSaveEnabled;

    this.idleDelayInput = document.createElement('input');
    this.idleDelayInput.type = 'number';
    this.idleDelayInput.className = 'dialog-input opt-interval-input';
    this.idleDelayInput.min = '5';
    this.idleDelayInput.max = '600';
    this.idleDelayInput.value = String(autosave.idleDelaySeconds);

    saveSection.appendChild(createAutosaveNumberRow({
      checkbox: this.idleSaveEnabledCheck,
      labelText: i18nText('dialog.options.createFilePanel.label.xa5fe57'),
      numberInput: this.idleDelayInput,
      unitText: i18nText('dialog.options.createFilePanel.label.xa1f9e7'),
    }));

    const syncDisabled = (): void => {
      this.recoveryIntervalInput.disabled = !this.recoveryEnabledCheck.checked;
      this.idleDelayInput.disabled = !this.idleSaveEnabledCheck.checked;
    };
    this.recoveryEnabledCheck.addEventListener('change', syncDisabled);
    this.idleSaveEnabledCheck.addEventListener('change', syncDisabled);
    syncDisabled();

    const layoutLabel = document.createElement('label');
    layoutLabel.className = 'dialog-row opt-row';
    this.viewportLayoutCheck = document.createElement('input');
    this.viewportLayoutCheck.type = 'checkbox';
    this.viewportLayoutCheck.id = 'opt-viewport-layout';
    this.viewportLayoutCheck.checked = userSettings.getAll().import.viewportLayout;
    layoutLabel.append(this.viewportLayoutCheck, i18nText('dialog.options.viewportLayout'));
    const tableBorderLabel = document.createElement('label');
    tableBorderLabel.className = 'dialog-row opt-row';
    this.defaultHtmlTableBorderCheck = document.createElement('input');
    this.defaultHtmlTableBorderCheck.type = 'checkbox';
    this.defaultHtmlTableBorderCheck.id = 'opt-default-html-table-border';
    this.defaultHtmlTableBorderCheck.checked = userSettings.getAll().import.defaultHtmlTableBorder;
    tableBorderLabel.append(this.defaultHtmlTableBorderCheck, i18nText('dialog.options.defaultHtmlTableBorder'));
    panel.append(layoutLabel, tableBorderLabel, saveSection);

    const pdfSection = document.createElement('div');
    pdfSection.className = 'dialog-section';

    const pdfTitle = document.createElement('div');
    pdfTitle.className = 'dialog-section-title';
    pdfTitle.textContent = i18nText('dialog.options.pdfTitle.text');
    pdfSection.appendChild(pdfTitle);

    const pdfDesc = document.createElement('p');
    pdfDesc.className = 'opt-desc';
    pdfDesc.textContent =
      i18nText('dialog.options.pdfDesc.text');
    pdfSection.appendChild(pdfDesc);

    const pdfRow = document.createElement('div');
    pdfRow.className = 'dialog-row opt-row';

    this.pdfPrintGuidanceCheck = document.createElement('input');
    this.pdfPrintGuidanceCheck.type = 'checkbox';
    this.pdfPrintGuidanceCheck.id = 'opt-pdf-print-guidance';
    this.pdfPrintGuidanceCheck.checked = dialogSettings.showPdfPrintGuidance;

    const pdfLabel = document.createElement('label');
    pdfLabel.htmlFor = 'opt-pdf-print-guidance';
    pdfLabel.textContent = i18nText('dialog.options.pdfLabel.text');

    pdfRow.append(this.pdfPrintGuidanceCheck, pdfLabel);
    pdfSection.appendChild(pdfRow);
    panel.appendChild(pdfSection);

    panel.appendChild(this.createPdfImportSection());

    return panel;
  }

  /** PDF를 열 때 본문 문단 배치를 고르는 구역. 다음에 여는 PDF부터 적용된다. */
  private createPdfImportSection(): HTMLElement {
    const section = document.createElement('div');
    section.className = 'dialog-section';

    const title = document.createElement('div');
    title.className = 'dialog-section-title';
    title.textContent = i18nText('dialog.options.pdfImportTitle.text');
    section.appendChild(title);

    const desc = document.createElement('p');
    desc.className = 'opt-desc';
    desc.textContent = i18nText('dialog.options.pdfImportDesc.text');
    section.appendChild(desc);

    const current = userSettings.getPdfImportLayout();
    const choices: { value: PdfImportLayout; labelKey: string }[] = [
      { value: 'fidelity', labelKey: 'dialog.options.pdfImportFidelity.text' },
      { value: 'editable', labelKey: 'dialog.options.pdfImportEditable.text' },
    ];
    for (const choice of choices) {
      const row = document.createElement('div');
      row.className = 'dialog-row opt-row';
      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'opt-pdf-import-layout';
      radio.id = `opt-pdf-import-${choice.value}`;
      radio.value = choice.value;
      radio.checked = current === choice.value;
      const label = document.createElement('label');
      label.htmlFor = radio.id;
      label.textContent = i18nText(choice.labelKey);
      row.append(radio, label);
      section.appendChild(row);
      if (choice.value === 'editable') this.pdfImportEditableRadio = radio;
    }
    return section;
  }

  protected onConfirm(): void {
    const preference = this.localeSelect.value as LocalePreference;
    if (preference !== readLocalePreference()) {
      const result = setPreferredLocale(preference);
      if (result.appliesOnNextLaunch) {
        showToast({ message: i18nText('dialog.options.languageSaved') });
      }
    }
    const count = Math.min(5, Math.max(1, parseInt(this.recentCountInput.value) || 3));
    userSettings.updateFontSettings({
      showRecentFonts: this.showRecentCheck.checked,
      recentFontCount: count,
    });
    userSettings.updateAutosaveSettings({
      recoveryEnabled: this.recoveryEnabledCheck.checked,
      recoveryIntervalMinutes: clampInteger(this.recoveryIntervalInput.value, 10, 1, 120),
      idleSaveEnabled: this.idleSaveEnabledCheck.checked,
      idleDelaySeconds: clampInteger(this.idleDelayInput.value, 10, 5, 600),
    });
    userSettings.setViewportLayout(this.viewportLayoutCheck.checked);
    userSettings.setDefaultHtmlTableBorder(this.defaultHtmlTableBorderCheck.checked);
    userSettings.setShowPdfPrintGuidance(this.pdfPrintGuidanceCheck.checked);
    userSettings.setPdfImportLayout(this.pdfImportEditableRadio.checked ? 'editable' : 'fidelity');
    this.eventBus?.emit('autosave-settings-changed', { source: 'options-dialog' });
  }
}

function createAutosaveNumberRow(options: {
  checkbox: HTMLInputElement;
  labelText: string;
  numberInput: HTMLInputElement;
  unitText: string;
}): HTMLElement {
  const row = document.createElement('div');
  row.className = 'dialog-row opt-row opt-autosave-row';

  const label = document.createElement('label');
  label.htmlFor = options.checkbox.id;
  label.textContent = options.labelText;

  const unit = document.createElement('span');
  unit.className = 'opt-count-label';
  unit.textContent = options.unitText;

  row.appendChild(options.checkbox);
  row.appendChild(label);
  row.appendChild(options.numberInput);
  row.appendChild(unit);
  return row;
}

function clampInteger(value: string, fallback: number, min: number, max: number): number {
  const parsed = Number.parseInt(value, 10);
  if (!Number.isFinite(parsed)) return fallback;
  return Math.min(max, Math.max(min, parsed));
}

function formatLocalFontStatus(state: LocalFontState): string {
  if (state.lastError) {
    return i18nText('ui.options.dialog.x4b7ec50ad', { p1: String(state.lastError) });
  }
  if (!state.stored) {
    if (state.method === 'font-presence-probe') {
      return i18nText('dialog.options.localStatus.noStoredFirefox');
    }
    if (!state.supported) {
      return i18nText('dialog.options.localStatus.unsupported');
    }
    return i18nText('dialog.options.localStatus.noStored');
  }

  const detectedAt = formatDetectedAt(state.detectedAt);
  const dateSuffix = detectedAt ? ` · ${detectedAt}` : '';
  if (state.source === 'font-presence-probe') {
    return i18nText('ui.options.dialog.xc0c44ae4f', { p1: String(state.count), p2: String(state.checkedFamilies.length), p3: String(dateSuffix) });
  }
  if (state.checkedFamilies.length > 0) {
    return i18nText('ui.options.dialog.xd80002cfc', { p1: String(state.count), p2: String(state.checkedFamilies.length), p3: String(state.probedFamilies.length), p4: String(dateSuffix) });
  }
  return i18nText('ui.options.dialog.xdeb7c6434', { p1: String(state.count), p2: String(dateSuffix) });
}

function formatDetectedAt(value: string | null): string {
  if (!value) return '';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '';
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}.${pad(date.getMonth() + 1)}.${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

function describeLocalFontDetectionError(error: unknown): string {
  const name = typeof error === 'object' && error !== null && 'name' in error
    ? String((error as { name?: unknown }).name ?? '')
    : '';
  const message = error instanceof Error ? error.message : String(error ?? '');
  const normalized = `${name} ${message}`.toLowerCase();
  if (name === 'NotAllowedError' || normalized.includes('permission') || normalized.includes('denied')) {
    return i18nText('ui.options.dialog.x45d8fbfb2');
  }
  return i18nText('ui.options.dialog.x9027dd1f9');
}
