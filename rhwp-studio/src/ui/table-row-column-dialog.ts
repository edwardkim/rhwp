import { ModalDialog } from './dialog';

import { t } from '../i18n/index.ts';
export type TableInsertRowColumnMode = 'row-above' | 'row-below' | 'col-left' | 'col-right';
export type TableDeleteRowColumnMode = 'row' | 'col';

export interface TableInsertRowColumnResult {
  mode: TableInsertRowColumnMode;
  count: number;
}

export interface TableDeleteRowColumnResult {
  mode: TableDeleteRowColumnMode;
}

const MAX_INSERT_COUNT = 63;

function clampInsertCount(value: string): number {
  const n = Number.parseInt(value, 10);
  if (!Number.isFinite(n)) return 1;
  return Math.max(1, Math.min(MAX_INSERT_COUNT, n));
}

function createRadio(
  name: string,
  value: string,
  label: string,
  checked: boolean,
  onChange: (value: string) => void,
): HTMLLabelElement {
  const wrapper = document.createElement('label');
  wrapper.style.display = 'flex';
  wrapper.style.alignItems = 'center';
  wrapper.style.gap = '6px';
  wrapper.style.minHeight = '24px';

  const radio = document.createElement('input');
  radio.type = 'radio';
  radio.name = name;
  radio.value = value;
  radio.checked = checked;
  radio.addEventListener('change', () => {
    if (radio.checked) onChange(value);
  });

  wrapper.appendChild(radio);
  wrapper.appendChild(document.createTextNode(label));
  return wrapper;
}

export class TableInsertRowColumnDialog extends ModalDialog {
  onApply: ((result: TableInsertRowColumnResult) => void) | null = null;

  private mode: TableInsertRowColumnMode;
  private countInput!: HTMLInputElement;
  private readonly radioName = `table-insert-row-column-${Math.random().toString(36).slice(2)}`;

  constructor(defaultMode: TableInsertRowColumnMode = 'row-above') {
    super(t('dialog.tableRowColumn.clampInsertCount.title'), 360);
    this.mode = defaultMode;
  }

  show(): void {
    super.show();
    const confirmBtn = this.dialog.querySelector('.dialog-btn-primary') as HTMLButtonElement | null;
    if (confirmBtn) confirmBtn.textContent = t('dialog.tableRowColumn.confirmBtn.text');
    this.countInput.focus();
    this.countInput.select();
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');

    const addSection = document.createElement('div');
    addSection.className = 'dialog-section';

    const title = document.createElement('div');
    title.className = 'dialog-section-title';
    title.textContent = t('dialog.tableRowColumn.title.text');
    addSection.appendChild(title);

    const radioGroup = document.createElement('div');
    radioGroup.style.display = 'grid';
    radioGroup.style.gridTemplateColumns = '1fr 1fr';
    radioGroup.style.columnGap = '12px';
    radioGroup.style.rowGap = '2px';
    const setMode = (value: string) => {
      this.mode = value as TableInsertRowColumnMode;
    };
    radioGroup.appendChild(createRadio(this.radioName, 'row-above', t('ui.table.row.column.dialog.x972d5618f'), this.mode === 'row-above', setMode));
    radioGroup.appendChild(createRadio(this.radioName, 'row-below', t('ui.table.row.column.dialog.xa67b0de80'), this.mode === 'row-below', setMode));
    radioGroup.appendChild(createRadio(this.radioName, 'col-left', t('ui.table.row.column.dialog.x09538c6df'), this.mode === 'col-left', setMode));
    radioGroup.appendChild(createRadio(this.radioName, 'col-right', t('ui.table.row.column.dialog.x04ad3417a'), this.mode === 'col-right', setMode));
    addSection.appendChild(radioGroup);

    const countRow = document.createElement('div');
    countRow.className = 'dialog-row';
    countRow.style.marginTop = '10px';

    const countLabel = document.createElement('label');
    countLabel.className = 'dialog-label';
    countLabel.textContent = t('dialog.tableRowColumn.countLabel.text');
    countLabel.style.width = '78px';

    this.countInput = document.createElement('input');
    this.countInput.type = 'number';
    this.countInput.className = 'dialog-input';
    this.countInput.min = '1';
    this.countInput.max = String(MAX_INSERT_COUNT);
    this.countInput.value = '1';
    this.countInput.style.width = '64px';
    this.countInput.addEventListener('input', () => {
      this.countInput.value = String(clampInsertCount(this.countInput.value));
    });
    this.countInput.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        this.onConfirm();
        this.hide();
      }
    });

    const hint = document.createElement('span');
    hint.className = 'dialog-unit';
    hint.textContent = t('dialog.tableRowColumn.hint.text', { p1: MAX_INSERT_COUNT });

    countRow.appendChild(countLabel);
    countRow.appendChild(this.countInput);
    countRow.appendChild(hint);
    addSection.appendChild(countRow);

    body.appendChild(addSection);
    return body;
  }

  protected onConfirm(): void {
    this.onApply?.({
      mode: this.mode,
      count: clampInsertCount(this.countInput.value),
    });
  }
}

export class TableDeleteRowColumnDialog extends ModalDialog {
  onApply: ((result: TableDeleteRowColumnResult) => void) | null = null;

  private mode: TableDeleteRowColumnMode;
  private readonly radioName = `table-delete-row-column-${Math.random().toString(36).slice(2)}`;

  constructor(defaultMode: TableDeleteRowColumnMode = 'row') {
    super(t('dialog.tableRowColumn.onConfirm.title'), 320);
    this.mode = defaultMode;
  }

  show(): void {
    super.show();
    const confirmBtn = this.dialog.querySelector('.dialog-btn-primary') as HTMLButtonElement | null;
    if (confirmBtn) confirmBtn.textContent = t('dialog.tableRowColumn.confirmBtn.text.x5c6c6e');
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');

    const delSection = document.createElement('div');
    delSection.className = 'dialog-section';

    const title = document.createElement('div');
    title.className = 'dialog-section-title';
    title.textContent = t('dialog.tableRowColumn.title.text.x5c6c6e');
    delSection.appendChild(title);

    const radioGroup = document.createElement('div');
    radioGroup.style.display = 'grid';
    radioGroup.style.gridTemplateColumns = '1fr 1fr';
    radioGroup.style.columnGap = '12px';
    const setMode = (value: string) => {
      this.mode = value as TableDeleteRowColumnMode;
    };
    radioGroup.appendChild(createRadio(this.radioName, 'row', t('ui.table.row.column.dialog.x6d3bcb629'), this.mode === 'row', setMode));
    radioGroup.appendChild(createRadio(this.radioName, 'col', t('ui.table.row.column.dialog.x479a1353a'), this.mode === 'col', setMode));
    delSection.appendChild(radioGroup);

    body.appendChild(delSection);
    return body;
  }

  protected onConfirm(): void {
    this.onApply?.({ mode: this.mode });
  }
}
