/**
 * 다른 이름으로 저장 대화상자
 *
 * 새 문서 저장 시 파일 이름과 선택 암호 설정 요청을 받는다.
 * 이미 보호된 문서는 기본 확인이 암호를 계승하고, 평문은 명시적 선택만 허용한다 (#5991).
 * showSaveAs() 헬퍼로 간단히 사용 가능.
 */
import { ModalDialog } from './dialog';
import { fileNameForChoice, type SaveAsChoice } from '@/command/save-format';

import { t } from '../i18n/index.ts';
export interface SaveAsDialogResult {
  fileName: string;
  configurePassword: boolean;
  /** 고른 파일 형식. 형식 선택이 없는 대화상자에서는 호출 시 형식 그대로다. */
  format: SaveAsChoice;
}

export interface SaveAsDialogOptions {
  /** HWP/HWPX 저장에서 `암호 설정...`을 허용한다. */
  allowPassword?: boolean;
  inheritPassword?: boolean;
  /**
   * 주어지면 '파일 형식' 선택 목록을 보여 준다. 첫 형식이 아니라 호출 시 `format`이
   * 기본 선택이다. 암호 관련 버튼은 HWP/HWPX를 고른 동안에만 보인다.
   */
  formatChoices?: SaveAsChoice[];
  /**
   * 저장 위치 창으로 저장하지 못해 다운로드로 대신 저장할 때 참. 안내 문구가 저장 위치 창 대신
   * 다운로드 폴더에 저장한다고 알려 준다.
   */
  downloadFallback?: boolean;
}

const FORMAT_LABEL_KEYS: Record<SaveAsChoice, string> = {
  hwp: 'dialog.saveAs.format.hwp',
  hwpx: 'dialog.saveAs.format.hwpx',
  hml: 'dialog.saveAs.format.hml',
  pdf: 'dialog.saveAs.format.pdf',
};

function passwordCapable(choice: SaveAsChoice): boolean {
  return choice === 'hwp' || choice === 'hwpx';
}

class SaveAsDialog extends ModalDialog {
  private defaultName: string;
  private input!: HTMLInputElement;
  private resolve!: (value: SaveAsDialogResult | null) => void;
  private format: SaveAsChoice;
  private passwordSection: HTMLElement | null = null;
  private locationHint: HTMLElement | null = null;

  constructor(
    defaultName: string,
    format: SaveAsChoice,
    private readonly allowPassword: boolean,
    private readonly inheritPassword: boolean,
    private readonly formatChoices: SaveAsChoice[] | null,
    private readonly downloadFallback: boolean,
  ) {
    super(t('dialog.saveAs.title'), 380);
    this.defaultName = defaultName;
    this.format = format;
  }

  /** 지금 고른 형식에서 암호 관련 동작이 유효한가. */
  private get passwordActive(): boolean {
    return passwordCapable(this.format);
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');
    body.style.padding = '16px 20px';

    const label = document.createElement('label');
    label.textContent = t('dialog.saveAs.label.text');
    label.style.display = 'block';
    label.style.marginBottom = '6px';
    label.style.fontSize = '13px';
    body.appendChild(label);

    this.input = document.createElement('input');
    this.input.type = 'text';
    this.input.value = this.defaultName;
    this.input.style.width = '100%';
    this.input.style.boxSizing = 'border-box';
    this.input.style.height = '26px';
    this.input.style.padding = '2px 6px';
    this.input.style.border = '1px solid #b4b4b4';
    this.input.style.fontSize = '13px';
    this.input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        if (this.onConfirm()) this.hide();
      }
    });
    body.appendChild(this.input);

    if (this.formatChoices && this.formatChoices.length > 0) {
      const formatLabel = document.createElement('label');
      formatLabel.textContent = t('dialog.saveAs.format.label');
      formatLabel.style.display = 'block';
      formatLabel.style.margin = '12px 0 6px';
      formatLabel.style.fontSize = '13px';
      body.appendChild(formatLabel);

      const select = document.createElement('select');
      select.className = 'save-as-format-select';
      select.style.width = '100%';
      select.style.height = '26px';
      select.style.fontSize = '13px';
      for (const choice of this.formatChoices) {
        const option = document.createElement('option');
        option.value = choice;
        option.textContent = t(FORMAT_LABEL_KEYS[choice]);
        option.selected = choice === this.format;
        select.appendChild(option);
      }
      select.addEventListener('change', () => {
        this.format = select.value as SaveAsChoice;
        const name = this.input.value.trim();
        if (name) this.input.value = fileNameForChoice(name, this.format).replace(/\.[^.]+$/, '');
        if (this.passwordSection) {
          this.passwordSection.style.display = this.passwordActive ? '' : 'none';
        }
        this.updateLocationHint();
      });
      formatLabel.htmlFor = select.id = 'save-as-format-select';
      body.appendChild(select);
    }

    // 저장 위치는 이 창 다음에 여는 운영체제 저장 창에서 고른다. 사용자가 알 수 있게 안내한다.
    const locationHint = document.createElement('p');
    locationHint.className = 'save-as-location-hint';
    locationHint.style.margin = '10px 0 0';
    locationHint.style.fontSize = '12px';
    locationHint.style.lineHeight = '1.5';
    locationHint.style.color = 'var(--color-text-secondary, #555)';
    this.locationHint = locationHint;
    body.appendChild(locationHint);
    this.updateLocationHint();

    const passwordSection = document.createElement('div');
    this.passwordSection = passwordSection;
    passwordSection.style.display = this.passwordActive ? '' : 'none';
    body.appendChild(passwordSection);

    if (this.inheritPassword) {
      const note = document.createElement('p');
      note.style.margin = '12px 0 0';
      note.style.fontSize = '12px';
      note.style.lineHeight = '1.5';
      note.textContent =
        t('dialog.saveAs.note.text');
      passwordSection.appendChild(note);
    }

    if (this.allowPassword) {
      const passwordButton = document.createElement('button');
      passwordButton.type = 'button';
      passwordButton.className = 'dialog-btn';
      passwordButton.textContent = t('dialog.saveAs.passwordButton.text');
      passwordButton.style.marginTop = '12px';
      passwordButton.addEventListener('click', () => {
        const value = this.confirmValue();
        if (value === null) return;
        this.resolve({ fileName: value, configurePassword: true, format: this.format });
        this.hide();
      });
      passwordSection.appendChild(passwordButton);

      if (this.inheritPassword) {
        const plaintextButton = document.createElement('button');
        plaintextButton.type = 'button';
        plaintextButton.className = 'dialog-btn';
        plaintextButton.textContent = t('dialog.saveAs.plaintextButton.text');
        plaintextButton.style.marginTop = '8px';
        plaintextButton.addEventListener('click', () => {
          const value = this.confirmValue();
          if (value === null) return;
          this.resolve({ fileName: value, configurePassword: false, format: this.format });
          this.hide();
        });
        passwordSection.appendChild(plaintextButton);
      }
    }

    return body;
  }

  private updateLocationHint(): void {
    if (!this.locationHint) return;
    const canPick = typeof window !== 'undefined'
      && typeof (window as { showSaveFilePicker?: unknown }).showSaveFilePicker === 'function';
    // 저장 위치 창을 쓸 수 있는데 다운로드로 대신 저장하는 경우는 앞선 저장이 실패한 때다.
    // 저장 위치 창이 없는 브라우저는 처음부터 다운로드로 저장한다.
    this.locationHint.textContent = this.format === 'pdf'
      ? t('dialog.saveAs.location.pdf')
      : !canPick
        ? t('dialog.saveAs.location.download')
        : this.downloadFallback
          ? t('dialog.saveAs.location.fallback')
          : t('dialog.saveAs.location.picker');
  }

  private confirmValue(): string | null {
    const name = this.input.value.trim();
    if (!name) {
      this.input.focus();
      return null;
    }
    return fileNameForChoice(name, this.format);
  }

  protected onConfirm(): boolean {
    const fileName = this.confirmValue();
    if (fileName === null) return false;
    // 보호된 문서의 기본 확인은 암호를 계승한다. 평문은 `암호 없이 저장`만.
    this.resolve({
      fileName,
      configurePassword: this.inheritPassword && this.passwordActive,
      format: this.format,
    });
    return true;
  }

  override hide(): void {
    this.resolve(null);
    super.hide();
  }

  showAsync(): Promise<SaveAsDialogResult | null> {
    return new Promise((resolve) => {
      let resolved = false;
      this.resolve = (v: SaveAsDialogResult | null) => {
        if (!resolved) {
          resolved = true;
          resolve(v);
        }
      };
      super.show();
      requestAnimationFrame(() => {
        this.input.focus();
        this.input.select();
      });
    });
  }
}

/**
 * 파일 이름 입력 대화상자를 표시한다. HWP/HWPX에서 `allowPassword`를 켜면 사용자가
 * `암호 설정...`을 선택해 다음 암호 입력 대화상자로 진행할 수 있다.
 * `inheritPassword`가 켜지면 기본 확인이 암호 입력으로 이어지고, 평문은
 * `암호 없이 저장`을 눌러야 한다 (#5991).
 */
export function showSaveAs(
  defaultName: string,
  format: SaveAsChoice = 'hwp',
  options: SaveAsDialogOptions = {},
): Promise<SaveAsDialogResult | null> {
  return new SaveAsDialog(
    defaultName,
    format,
    options.allowPassword === true,
    options.inheritPassword === true,
    options.formatChoices ?? null,
    options.downloadFallback === true,
  ).showAsync();
}
