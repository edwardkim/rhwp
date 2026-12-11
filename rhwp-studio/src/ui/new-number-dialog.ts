import { ModalDialog } from './dialog';
import type { EventBus } from '@/core/event-bus';
import type { CommandServices } from '@/command/types';
import { applyThroughRouter } from './dialog-apply';
import type { CellPathEntry } from '@/core/types';

import { t } from '../i18n/index.ts';
export class NewNumberDialog extends ModalDialog {
  private wasm: any;
  private eventBus: EventBus;
  /** 표 셀이면 para 는 표를 가진 본문 문단, cellPath 는 그 셀 문단 경로다(#9747). */
  private cursorPos: { sec: number; para: number; offset: number; cellPath?: CellPathEntry[] };
  private numInput!: HTMLInputElement;

  constructor(wasm: any, eventBus: EventBus, pos: { sec: number; para: number; offset: number; cellPath?: CellPathEntry[] }, private services?: CommandServices) {
    super(t('dialog.newNumber.title'), 300);
    this.wasm = wasm;
    this.eventBus = eventBus;
    this.cursorPos = pos;
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');
    body.style.padding = '16px';

    const row = document.createElement('div');
    row.style.display = 'flex';
    row.style.alignItems = 'center';
    row.style.gap = '8px';

    const label = document.createElement('label');
    label.textContent = t('dialog.newNumber.label.text');
    label.style.whiteSpace = 'nowrap';

    this.numInput = document.createElement('input');
    this.numInput.type = 'number';
    this.numInput.min = '1';
    this.numInput.max = '65535';
    this.numInput.value = '1';
    this.numInput.style.width = '80px';
    this.numInput.style.padding = '4px 8px';

    row.appendChild(label);
    row.appendChild(this.numInput);
    body.appendChild(row);

    return body;
  }

  show(): void {
    super.show();
    setTimeout(() => {
      this.numInput.focus();
      this.numInput.select();
    }, 50);
  }

  protected onConfirm(): boolean {
    const num = parseInt(this.numInput.value, 10);
    if (isNaN(num) || num < 1 || num > 65535) return false;
    // [새 번호 이관] snapshot 으로 라우팅(#2077 동형). services 미주입 시 직접 적용 fallback.
    const { sec, para, offset, cellPath } = this.cursorPos;
    const apply = () => (cellPath?.length
      ? this.wasm.insertNewNumberByPath(sec, para, JSON.stringify(cellPath), offset, num)
      : this.wasm.insertNewNumber(sec, para, offset, num));
    return applyThroughRouter({
      services: this.services,
      label: 'NewNumberDialog',
      operationType: 'insertNewNumber',
      operation: (ih) => { apply(); return ih.getCursorPosition(); },
      fallback: () => { apply(); this.eventBus.emit('document-changed'); },
    });
  }
}
