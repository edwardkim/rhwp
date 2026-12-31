import { log } from '../core/log.ts';
import { ModalDialog } from './dialog';
import type { WasmBridge } from '@/core/wasm-bridge';
import type { EventBus } from '@/core/event-bus';
import type { CommandServices } from '@/command/types';
import { applyThroughRouter } from './dialog-apply';

import { t } from '../i18n/index.ts';
const HWPUNIT_PER_MM = 7200 / 25.4;

function hwpunitToMm(hu: number): number {
  return Math.round(hu / HWPUNIT_PER_MM * 10) / 10;
}

function mmToHwpunit(mm: number): number {
  return Math.round(mm * HWPUNIT_PER_MM);
}

const LABEL_MIN_W = '80px';

export class ColumnSettingsDialog extends ModalDialog {
  private wasm: WasmBridge;
  private eventBus: EventBus;
  private sectionIdx: number;

  private countInput!: HTMLInputElement;
  private typeSelect!: HTMLSelectElement;
  private sameWidthCheck!: HTMLInputElement;
  private spacingInput!: HTMLInputElement;
  private feedback!: HTMLParagraphElement;
  private original: ReturnType<WasmBridge['getColumnDef']> | null = null;

  constructor(wasm: WasmBridge, eventBus: EventBus, sectionIdx: number, private services?: CommandServices) {
    super(t('dialog.columnSettings.mmToHwpunit.title'), 360);
    this.wasm = wasm;
    this.eventBus = eventBus;
    this.sectionIdx = sectionIdx;
  }

  show(): void {
    super.show();
    this.populateFields();
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');

    const addRow = (label: string): HTMLElement => {
      const row = document.createElement('div');
      row.style.cssText = 'display:flex;align-items:center;margin-bottom:10px;gap:8px;';
      const lbl = document.createElement('label');
      lbl.textContent = label;
      lbl.style.cssText = `min-width:${LABEL_MIN_W};font-size:13px;`;
      row.appendChild(lbl);
      body.appendChild(row);
      return row;
    };

    // 단 수
    const countRow = addRow(t('dialog.columnSettings.addRow.label'));
    this.countInput = document.createElement('input');
    this.countInput.type = 'number';
    this.countInput.min = '1';
    this.countInput.max = '8';
    this.countInput.style.cssText = 'width:60px;padding:4px 6px;font-size:13px;';
    countRow.appendChild(this.countInput);

    // 단 종류
    const typeRow = addRow(t('dialog.columnSettings.addRow.label.x2ec5ae'));
    this.typeSelect = document.createElement('select');
    this.typeSelect.style.cssText = 'width:120px;padding:4px;font-size:13px;';
    for (const [val, text] of [['0', t('dialog.columnSettings.createBody.label')], ['1', t('dialog.columnSettings.createBody.label.x88b36c')], ['2', t('dialog.columnSettings.createBody.label.xb86927')]]) {
      const opt = document.createElement('option');
      opt.value = val;
      opt.textContent = text;
      this.typeSelect.appendChild(opt);
    }
    typeRow.appendChild(this.typeSelect);

    // 너비 동일
    const sameRow = addRow(t('dialog.columnSettings.addRow.label.x1ce391'));
    this.sameWidthCheck = document.createElement('input');
    this.sameWidthCheck.type = 'checkbox';
    sameRow.appendChild(this.sameWidthCheck);

    // 단 간격
    const spacingRow = addRow(t('dialog.columnSettings.addRow.label.x35c51a'));
    this.spacingInput = document.createElement('input');
    this.spacingInput.type = 'number';
    this.spacingInput.min = '0';
    this.spacingInput.step = '0.5';
    this.spacingInput.style.cssText = 'width:80px;padding:4px 6px;font-size:13px;';
    spacingRow.appendChild(this.spacingInput);

    this.feedback = document.createElement('p');
    this.feedback.setAttribute('role', 'alert');
    body.appendChild(this.feedback);
    return body;
  }

  private populateFields(): void {
    this.original = null;
    this.feedback.textContent = '';
    try {
      const def = this.wasm.getColumnDef(this.sectionIdx);
      this.original = def;
      this.countInput.value = String(Math.max(def.columnCount, 1));
      this.typeSelect.value = String(def.columnType);
      this.sameWidthCheck.checked = def.sameWidth;
      // 소수 1자리 표시는 미리보기일 뿐이다. 수정하지 않았다면 원본 HU를 그대로 보존한다.
      this.spacingInput.value = String(hwpunitToMm(def.spacing));
    } catch (err) {
      log.warn('[ColumnSettingsDialog] 다단 설정을 읽지 못했습니다:', err);
      this.countInput.value = '1';
      this.typeSelect.value = '0';
      this.sameWidthCheck.checked = true;
      this.spacingInput.value = '';
      this.feedback.textContent = t('dialog.columnSettings.populateFields.message');
    }
  }

  protected onConfirm(): boolean {
    const original = this.original;
    if (!original) return false;

    const count = this.countInput.valueAsNumber;
    const type = Number(this.typeSelect.value);
    const sameWidth = this.sameWidthCheck.checked;
    const mm = this.spacingInput.valueAsNumber;
    const keepsOriginalSpacing = mm === hwpunitToMm(original.spacing);
    const spacingHu = keepsOriginalSpacing ? original.spacing : mmToHwpunit(mm);
    // 입력값 자체를 먼저 검증한다 — 새로 넣은 음수 간격이 저장된 0 간격으로 반올림되어
    // "변경 없음"으로 오인되지 않게 한다.
    if (!Number.isFinite(mm) || (!keepsOriginalSpacing && (mm < 0 || spacingHu > 32767))) {
      this.feedback.textContent = t('dialog.columnSettings.onConfirm.message.spacing');
      this.spacingInput.focus();
      return false;
    }
    if (count === Math.max(original.columnCount, 1) && type === original.columnType &&
        sameWidth === original.sameWidth && spacingHu === original.spacing) {
      return true;
    }
    if (!Number.isInteger(count) || count < 1 || count > 8) {
      this.feedback.textContent = t('dialog.columnSettings.onConfirm.message.count');
      this.countInput.focus();
      return false;
    }
    // 이 창에는 단별 너비·간격 입력이 없다. 입력할 수 없는 너비를 필요로 하거나
    // 새 간격을 말없이 버리는 설정은 적용하지 않는다.
    if (!sameWidth && count > 1 &&
        (original.sameWidth || count !== original.columnCount || !keepsOriginalSpacing)) {
      this.feedback.textContent = t('dialog.columnSettings.onConfirm.message.widths');
      this.sameWidthCheck.focus();
      return false;
    }
    // [다단 설정 이관] snapshot 으로 라우팅(#2077 동형). services 미주입 시 직접 적용 fallback.
    const apply = () => this.wasm.setColumnDef(this.sectionIdx, count, type, sameWidth ? 1 : 0, spacingHu);
    return applyThroughRouter({
      services: this.services,
      label: 'ColumnSettingsDialog',
      operationType: 'columnSettings',
      operation: (ih) => { apply(); return ih.getCursorPosition(); },
      fallback: () => { apply(); this.eventBus.emit('document-changed'); },
    }) || this.reportApplyFailure();
  }

  /** 적용에 실패하면 다이얼로그를 닫지 않고 입력을 유지한 채 이유를 보여 준다. */
  private reportApplyFailure(): false {
    this.feedback.textContent = t('dialog.columnSettings.onConfirm.message.apply');
    return false;
  }
}
