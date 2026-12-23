import { t as uiText, getLocale } from '../i18n/index.ts';
import { ModalDialog } from './dialog';
import type { PdfImportLayout } from '../core/pdf-import-layout';
import { preparePdfForEditor, type PdfInputSource, type PreparedPdfDocument, type PdfImportPolicy } from '../core/pdf-open';
import type { PdfImportOptions, PdfPageProgress } from '../../../rhwp-shared/pdf/import-session.js';

/** Read options before File.arrayBuffer; cancellation never publishes a candidate. */
class PdfImportDialog extends ModalDialog {
  private body!: HTMLDivElement;
  private limitActions: HTMLButtonElement[] = [];
  private profile!: HTMLSelectElement;
  private limits!: HTMLTextAreaElement;
  private timeout!: HTMLInputElement;
  private password!: HTMLInputElement;
  private passwordArea!: HTMLDivElement;
  private details!: HTMLPreElement;
  private summary!: HTMLParagraphElement;
  private status!: HTMLParagraphElement;
  private error!: HTMLParagraphElement;
  private progress!: HTMLProgressElement;
  private policySummary!: HTMLDListElement;
  private controller: AbortController | null = null;
  private settled = false;
  private resolve!: (value: PreparedPdfDocument) => void;
  private reject!: (error: unknown) => void;

  constructor(private readonly source: PdfInputSource, private readonly fileName: string,
    private readonly policy: (options: PdfImportOptions) => PdfImportPolicy,
    private readonly onPrepared?: (result: PreparedPdfDocument, signal: AbortSignal) => Promise<void>,
    private readonly layout: PdfImportLayout = 'fidelity') {
    super(uiText('ui.pdf.import.dialog.xb417f6b08'), 520);
  }

  protected createBody(): HTMLElement {
    const body = this.body = document.createElement('div');
    body.className = 'dialog-pdf-import-body';
    const file = document.createElement('div'); file.className = 'dialog-pdf-import-file';
    const name = document.createElement('strong'); name.textContent = this.fileName;
    const description = document.createElement('p');
    description.textContent = uiText('ui.pdf.import.dialog.x239a5c2e7');
    file.append(name, description); body.append(file);

    const field = (text: string, control: HTMLElement, id: string, container: HTMLElement) => {
      const row = document.createElement('div'); row.className = 'dialog-pdf-import-field';
      const label = document.createElement('label'); label.textContent = text; label.htmlFor = id;
      control.id = id; row.append(label, control); container.append(row);
    };
    this.profile = document.createElement('select'); this.profile.dataset.pdfProfile = '';
    this.profile.className = 'dialog-select';
    for (const [value, text] of [['standard', uiText('ui.pdf.import.dialog.xad0d8214b')], ['constrained', uiText('ui.pdf.import.dialog.x865281486')]]) {
      const option = document.createElement('option'); option.value = value; option.textContent = text; this.profile.append(option);
    }
    field(uiText('ui.pdf.import.dialog.x10c991c58'), this.profile, 'pdf-import-profile', body);
    this.summary = document.createElement('p'); this.summary.id = 'pdf-import-profile-help';
    this.summary.className = 'dialog-pdf-import-help'; body.append(this.summary);
    this.profile.setAttribute('aria-describedby', this.summary.id);

    const advanced = document.createElement('details'); advanced.className = 'dialog-pdf-import-advanced';
    const heading = document.createElement('summary'); heading.textContent = uiText('ui.pdf.import.dialog.x772fa878e');
    const settings = document.createElement('div'); settings.className = 'dialog-pdf-import-settings';
    advanced.append(heading, settings); body.append(advanced);
    this.passwordArea = document.createElement('div'); this.passwordArea.hidden = true;
    this.password = document.createElement('input'); this.password.type = 'password';
    this.password.autocomplete = 'off'; this.password.maxLength = 1024;
    this.password.className = 'dialog-input'; this.password.oninput = () => this.clearError();
    field(uiText('ui.pdf.import.dialog.x804b46c1d'), this.password, 'pdf-import-password', this.passwordArea);
    body.append(this.passwordArea);
    this.timeout = document.createElement('input'); this.timeout.type = 'number'; this.timeout.min = '1';
    this.timeout.max = '300'; this.timeout.value = '30'; this.timeout.className = 'dialog-input';
    field(uiText('ui.pdf.import.dialog.xbfdbd75fd'), this.timeout, 'pdf-import-timeout', settings);
    const timeHelp = document.createElement('p'); timeHelp.id = 'pdf-import-timeout-help';
    timeHelp.className = 'dialog-pdf-import-help';
    timeHelp.textContent = uiText('ui.pdf.import.dialog.xaab7f9c79');
    settings.append(timeHelp); this.timeout.setAttribute('aria-describedby', timeHelp.id);
    const policyTitle = document.createElement('h3'); policyTitle.textContent = uiText('ui.pdf.import.dialog.x92d3b107d');
    this.policySummary = document.createElement('dl'); this.policySummary.className = 'dialog-pdf-import-policy';
    settings.append(policyTitle, this.policySummary);

    const expert = document.createElement('details'); expert.className = 'dialog-pdf-import-expert';
    const expertHeading = document.createElement('summary'); expertHeading.textContent = uiText('ui.pdf.import.dialog.x0e0575e40');
    const expertBody = document.createElement('div'); expertBody.className = 'dialog-pdf-import-settings';
    expert.append(expertHeading, expertBody); settings.append(expert);
    const limitsHelp = document.createElement('p'); limitsHelp.id = 'pdf-import-limits-help';
    limitsHelp.className = 'dialog-pdf-import-help';
    limitsHelp.textContent = uiText('ui.pdf.import.dialog.x398c47853');
    this.limits = document.createElement('textarea'); this.limits.rows = 4; this.limits.maxLength = 8192;
    this.limits.placeholder = '{}'; this.limits.className = 'dialog-pdf-import-json'; this.limits.spellcheck = false;
    this.limits.setAttribute('aria-describedby', limitsHelp.id);
    field(uiText('ui.pdf.import.dialog.x2bf166558'), this.limits, 'pdf-import-limits', expertBody); expertBody.append(limitsHelp);
    const help = document.createElement('p'); help.className = 'dialog-pdf-import-help';
    help.textContent = uiText('ui.pdf.import.dialog.xf8539af26');
    const example = { maxSelectedPages: 8, backend: { inputBytes: 8388608 } };
    const exampleText = document.createElement('p'); exampleText.className = 'dialog-pdf-import-help';
    exampleText.textContent = uiText('ui.pdf.import.dialog.x31355ab8a');
    const exampleCode = document.createElement('code'); exampleCode.className = 'dialog-pdf-import-example';
    exampleCode.textContent = JSON.stringify(example);
    const actions = document.createElement('div'); actions.className = 'dialog-pdf-import-actions';
    for (const [label, value] of [[uiText('ui.pdf.import.dialog.x05f8a34ca'), JSON.stringify(example, null, 2)], [uiText('ui.pdf.import.dialog.x1bb8044b4'), '']]) {
      const action = document.createElement('button'); action.type = 'button'; action.className = 'dialog-btn';
      action.textContent = label;
      action.onclick = () => { this.limits.value = value; this.refreshPolicy(); this.limits.focus(); };
      this.limitActions.push(action); actions.append(action);
    }
    expertBody.append(help, exampleText, exampleCode, actions);
    const detailsLabel = document.createElement('h3'); detailsLabel.textContent = uiText('ui.pdf.import.dialog.xf5d9839ae');
    this.details = document.createElement('pre'); this.details.className = 'dialog-pdf-import-json';
    this.details.tabIndex = 0; this.details.setAttribute('aria-label', uiText('ui.pdf.import.dialog.x2342a8b1f'));
    expertBody.append(detailsLabel, this.details);

    this.status = document.createElement('p'); this.status.setAttribute('role', 'status'); this.status.hidden = true;
    this.progress = document.createElement('progress'); this.progress.hidden = true;
    this.progress.max = 100; this.progress.value = 0;
    this.progress.setAttribute('aria-label', uiText('ui.pdf.import.dialog.x4706ba075'));
    this.error = document.createElement('p'); this.error.id = 'pdf-import-error';
    this.error.setAttribute('role', 'alert'); this.error.hidden = true;
    this.error.className = 'dialog-pdf-import-error';
    body.append(this.progress, this.status, this.error);
    this.profile.onchange = this.limits.oninput = () => this.refreshPolicy();
    this.timeout.oninput = () => this.clearError();
    this.refreshPolicy();
    return body;
  }

  private clearError(): void {
    this.error.hidden = true; this.error.textContent = '';
    for (const control of [this.limits, this.timeout, this.password]) {
      control.removeAttribute('aria-invalid'); control.removeAttribute('aria-errormessage');
    }
  }

  private showError(message: string, control?: HTMLElement, focus = false): void {
    (control?.parentElement ?? this.body).append(this.error);
    this.error.textContent = message; this.error.hidden = false;
    if (control) {
      control.setAttribute('aria-invalid', 'true'); control.setAttribute('aria-errormessage', this.error.id);
      if (focus) {
        for (let parent = control.parentElement; parent; parent = parent.parentElement) {
          if (parent instanceof HTMLDetailsElement) parent.open = true;
        }
        control.focus();
      }
    }
    if (this.dialog.isConnected) this.error.scrollIntoView({ block: 'nearest' });
  }

  private showStatus(text: string): void {
    this.status.textContent = text; this.status.hidden = !text;
    if (text && this.dialog.isConnected) this.status.scrollIntoView({ block: 'nearest' });
  }

  protected override onTabKey(event: KeyboardEvent): boolean {
    const controls = [...this.dialog.querySelectorAll<HTMLElement>(
      'button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), summary, [tabindex="0"]',
    )].filter(control => control.checkVisibility({ checkVisibilityCSS: true }));
    if (!controls.length) return false;
    const index = controls.indexOf(document.activeElement as HTMLElement);
    const next = index < 0 ? (event.shiftKey ? controls.length - 1 : 0)
      : (index + (event.shiftKey ? -1 : 1) + controls.length) % controls.length;
    controls[next].focus();
    return true;
  }

  private options(): PdfImportOptions {
    if (this.limits.value.length > 8192) throw new Error(uiText('ui.pdf.import.dialog.x9b72612a1'));
    return { ...(this.password.value ? { password: this.password.value } : {}), ...(this.layout === 'editable' ? { layout: this.layout } : {}), resourceProfile: this.profile.value as 'standard' | 'constrained',
      ...(this.limits.value.trim() ? { resourceLimits: JSON.parse(this.limits.value) } : {}) };
  }
  private refreshPolicy(): void {
    this.clearError();
    try {
      const policy = this.policy(this.options());
      const bytes = policy.backend.inputBytes;
      const unit = bytes >= 1048576 ? 'MiB' : bytes >= 1024 ? 'KiB' : 'B';
      const size = `${Number((bytes / (unit === 'MiB' ? 1048576 : unit === 'KiB' ? 1024 : 1)).toFixed(2)).toLocaleString(getLocale() === 'ko' ? 'ko-KR' : 'en-US')} ${unit}`;
      const pages = Number(policy.maxSelectedPages).toLocaleString(getLocale() === 'ko' ? 'ko-KR' : 'en-US');
      this.summary.textContent = uiText('ui.pdf.import.dialog.x9fe324fbc', { p1: String(this.profile.value === 'constrained' ? uiText('ui.pdf.import.dialog.xec1c9cecb') : uiText('ui.pdf.import.dialog.x69237ab45')), p2: String(size), p3: String(pages) });
      this.policySummary.replaceChildren();
      for (const [name, value] of [[uiText('ui.pdf.import.dialog.x7c853e9fc'), size], [uiText('ui.pdf.import.dialog.xee48edced'), uiText('ui.pdf.import.dialog.xa75530053', { p1: String(pages) })]]) {
        const term = document.createElement('dt'); term.textContent = name;
        const detail = document.createElement('dd'); detail.textContent = value;
        this.policySummary.append(term, detail);
      }
      this.details.textContent = JSON.stringify(policy, null, 2);
    } catch {
      this.details.textContent = ''; this.policySummary.replaceChildren();
      this.summary.textContent = uiText('ui.pdf.import.dialog.xc08d9ca8e');
      this.showError(uiText('ui.pdf.import.dialog.xe89402602'), this.limits);
    }
  }
  protected override shouldConfirmOnEnter(target: HTMLElement): boolean {
    return target === this.password;
  }

  protected onConfirm(): boolean {
    if (this.controller) return false;
    this.clearError();
    let options: PdfImportOptions, policy: PdfImportPolicy;
    if (new TextEncoder().encode(this.password.value).length > 1024) {
      this.passwordArea.hidden = false;
      this.showError(uiText('ui.pdf.import.dialog.x8c43d67ce'), this.password, true);
      return false;
    }
    const seconds = Number(this.timeout.value);
    if (!Number.isFinite(seconds) || seconds < 1 || seconds > 300) {
      this.showError(uiText('ui.pdf.import.dialog.x760f47f8f'), this.timeout, true); return false;
    }
    try { options = this.options(); policy = this.policy(options); }
    catch {
      this.showError(uiText('ui.pdf.import.dialog.xe89402602'), this.limits, true);
      return false;
    }
    this.controller = new AbortController();
    this.password.disabled = this.profile.disabled = this.limits.disabled = this.timeout.disabled = true;
    for (const action of this.limitActions) action.disabled = true;
    const button = this.dialog.querySelector<HTMLButtonElement>('.dialog-btn-primary')!;
    button.disabled = true;
    const phases: Record<string, string> = { initializing: uiText('ui.pdf.import.dialog.xf794548cb'), importing: uiText('ui.pdf.import.dialog.xb2fe7cd59'),
      ready: uiText('ui.pdf.import.dialog.xd513d7d57'), serializing: uiText('ui.pdf.import.dialog.x16e9a83d3') };
    this.progress.hidden = false; this.progress.value = 0;
    this.progress.removeAttribute('aria-valuetext');
    let pageProgress: PdfPageProgress | undefined;
    this.showStatus(uiText('ui.pdf.import.dialog.x779bfdf90'));
    void preparePdfForEditor(this.source, options, policy, { signal: this.controller.signal,
      timeoutMs: seconds * 1000, onProgress: (phase, update) => {
        if (this.settled || this.controller?.signal.aborted) return;
        if (update) pageProgress = update;
        if (pageProgress) {
          const p = pageProgress;
          const percent = Math.floor(p.completedPages * 100 / p.totalPages);
          this.progress.value = percent;
          const selection = p.totalPages !== p.sourcePageCount
            ? uiText('ui.pdf.import.dialog.x9f1bb36eb', { p1: String(p.completedPages), p2: String(p.totalPages) }) : uiText('ui.pdf.import.dialog.x25cd83011', { p1: String(p.completedPages) });
          const message = phase === 'importing'
            ? uiText('ui.pdf.import.dialog.xa682d0f5d', { p1: String(p.sourcePage), p2: String(p.sourcePageCount), p3: String(p.completedPages === p.totalPages ? uiText('ui.pdf.import.dialog.x58b6eb815') : uiText('ui.pdf.import.dialog.xbd04d7e49')), p4: String(percent), p5: String(selection) })
            : uiText('ui.pdf.import.dialog.x72b324234', { p1: String(p.totalPages), p2: String(p.totalPages), p3: String(phases[phase] ?? phase) });
          this.progress.setAttribute('aria-valuetext', message);
          this.showStatus(message);
        } else {
          this.showStatus(uiText('ui.pdf.import.dialog.x64b810596', { p1: String(phases[phase] ?? phase) }));
        }
      },
    }).then(async result => {
      if (this.settled) return;
      this.progress.value = 100;
      const message = uiText('ui.pdf.import.dialog.xe93fd59b0', { p1: String(result.pageCount) });
      this.progress.setAttribute('aria-valuetext', message); this.showStatus(message);
      await this.onPrepared?.(result, this.controller!.signal);
      return result;
    }).then(result => {
      if (this.settled || !result) return;
      this.password.value = ''; this.settled = true; this.resolve(result); super.hide();
    }, error => {
      if (this.settled) return;
      this.progress.hidden = true; this.showStatus('');
      this.controller = null; this.password.disabled = this.profile.disabled = this.limits.disabled = this.timeout.disabled = false;
      const message = String(error);
      if (/PDF_PASSWORD_(REQUIRED|INVALID)/.test(message)) {
        this.passwordArea.hidden = false; this.password.value = '';
        this.showError(message.includes('PDF_PASSWORD_INVALID')
          ? uiText('ui.pdf.import.dialog.x240ae43b6')
          : uiText('ui.pdf.import.dialog.x5d2711cf3'), this.password, true);
      } else {
        this.password.value = '';
        this.showError(uiText('ui.pdf.import.dialog.x340b23746', { p1: String(message) }));
      }
      for (const action of this.limitActions) action.disabled = false;
      button.disabled = false; button.textContent = uiText('ui.pdf.import.dialog.x0c767cecf');
    });
    return false;
  }
  override hide(): void {
    this.controller?.abort();
    if (this.password) this.password.value = '';
    if (!this.settled) {
      this.settled = true;
      this.reject(Object.assign(new Error('PDF_IMPORT_CANCELLED'), { code: 'PDF_IMPORT_CANCELLED' }));
    }
    super.hide();
  }
  showAsync(): Promise<PreparedPdfDocument> {
    return new Promise((resolve, reject) => {
      this.resolve = resolve; this.reject = reject; super.show();
      this.dialog.classList.add('dialog-pdf-import');
      this.dialog.querySelector('.dialog-btn-primary')!.textContent = uiText('ui.pdf.import.dialog.x7cf2b30a5');
    });
  }
}

let active: PdfImportDialog | null = null;
export function cancelPdfImport(): void { active?.hide(); active = null; }
export async function showPdfImportDialog(source: PdfInputSource, fileName: string,
  policy: (options: PdfImportOptions) => PdfImportPolicy,
  onPrepared?: (result: PreparedPdfDocument, signal: AbortSignal) => Promise<void>,
  layout: PdfImportLayout = 'fidelity'): Promise<PreparedPdfDocument> {
  cancelPdfImport();
  const dialog = new PdfImportDialog(source, fileName, policy, onPrepared, layout); active = dialog;
  try { return await dialog.showAsync(); }
  finally { if (active === dialog) active = null; }
}
