/**
 * 표 뒤집기 대화상자 (한컴 [표 - 표 뒤집기], 셀 블록 T)
 *
 *  ┌──────────────────────────────────────┐
 *  │ 표 뒤집기                       [×]  │
 *  ├──────────────────────────┬───────────┤
 *  │ 대칭                     │ [뒤집기]  │
 *  │  ◉ 줄 기준  ○ 칸 기준    │ [ 취소 ]  │
 *  │  ○ 줄/칸 바꾸기          │           │
 *  │ 회전                     │           │
 *  │  ○ 반시계 90° ○ 180° ○ 시계 90°      │
 *  │ ☐ 셀 안 여백 뒤집기      │           │
 *  └──────────────────────────┴───────────┘
 */

import { enableDialogDrag } from './dialog-drag';
import type { TableFlipMode } from '@/core/wasm-bridge';
import { t as i18nText } from '../i18n/index.ts';

let lastMode: TableFlipMode = 'rows';
let lastMargin = false;

/**
 * 대화상자를 띄운다. 뒤집기를 누르면 `onApply(mode, flipMargin)`, 닫으면 `onCancel()`.
 */
export function showTableFlipDialog(
  onApply: (mode: TableFlipMode, flipMargin: boolean) => void,
  onCancel: () => void,
): void {
  const overlay = document.createElement('div');
  overlay.className = 'modal-overlay';
  const dlg = document.createElement('div');
  dlg.className = 'dialog-wrap';
  dlg.style.width = '380px';
  overlay.appendChild(dlg);

  const title = document.createElement('div');
  title.className = 'dialog-title';
  title.textContent = i18nText('dialog.tableFlip.title.text');
  const closeBtn = document.createElement('button');
  closeBtn.className = 'dialog-close';
  closeBtn.textContent = '×';
  closeBtn.addEventListener('click', () => close());
  title.appendChild(closeBtn);
  dlg.appendChild(title);
  enableDialogDrag(dlg, title);

  const body = document.createElement('div');
  body.className = 'dialog-body';
  body.style.cssText = 'display:flex;gap:16px;padding:12px 16px;';
  const form = document.createElement('div');
  form.style.cssText = 'flex:1;';

  const radios: HTMLInputElement[] = [];
  const section = (labelKey: string, modes: Array<[TableFlipMode, string]>) => {
    const sec = document.createElement('div');
    sec.className = 'dialog-section';
    const head = document.createElement('div');
    head.className = 'dialog-section-title';
    head.textContent = i18nText(labelKey);
    sec.appendChild(head);
    const row = document.createElement('div');
    row.style.cssText = 'display:flex;flex-wrap:wrap;gap:6px 14px;font-size:12px;';
    for (const [mode, key] of modes) {
      const label = document.createElement('label');
      label.style.cssText = 'display:inline-flex;align-items:center;gap:4px;cursor:pointer;';
      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'table-flip-mode';
      radio.value = mode;
      radio.checked = mode === lastMode;
      radios.push(radio);
      label.appendChild(radio);
      label.appendChild(document.createTextNode(i18nText(key)));
      row.appendChild(label);
    }
    sec.appendChild(row);
    form.appendChild(sec);
  };
  section('dialog.tableFlip.mirror.label', [
    ['rows', 'dialog.tableFlip.rows.label'],
    ['cols', 'dialog.tableFlip.cols.label'],
    ['diagonal', 'dialog.tableFlip.diagonal.label'],
  ]);
  section('dialog.tableFlip.rotate.label', [
    ['ccw', 'dialog.tableFlip.ccw.label'],
    ['180', 'dialog.tableFlip.half.label'],
    ['cw', 'dialog.tableFlip.cw.label'],
  ]);

  const marginRow = document.createElement('label');
  marginRow.style.cssText = 'display:flex;align-items:center;gap:4px;font-size:12px;margin-top:8px;cursor:pointer;';
  const marginChk = document.createElement('input');
  marginChk.type = 'checkbox';
  marginChk.checked = lastMargin;
  marginRow.appendChild(marginChk);
  marginRow.appendChild(document.createTextNode(i18nText('dialog.tableFlip.margin.label')));
  form.appendChild(marginRow);
  body.appendChild(form);

  const btnCol = document.createElement('div');
  btnCol.style.cssText = 'display:flex;flex-direction:column;gap:6px;padding-top:2px;';
  const okBtn = document.createElement('button');
  okBtn.className = 'dialog-btn dialog-btn-primary';
  okBtn.textContent = i18nText('dialog.tableFlip.ok.text');
  okBtn.style.width = '72px';
  okBtn.addEventListener('click', () => apply());
  const cancelBtn = document.createElement('button');
  cancelBtn.className = 'dialog-btn';
  cancelBtn.textContent = i18nText('dialog.tableFlip.cancel.text');
  cancelBtn.style.width = '72px';
  cancelBtn.addEventListener('click', () => close());
  btnCol.appendChild(okBtn);
  btnCol.appendChild(cancelBtn);
  body.appendChild(btnCol);
  dlg.appendChild(body);

  dlg.addEventListener('keydown', (e: KeyboardEvent) => {
    if (e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); apply(); }
    else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); close(); }
  });

  function close(): void {
    overlay.remove();
    onCancel();
  }
  function apply(): void {
    const mode = (radios.find((r) => r.checked)?.value ?? 'rows') as TableFlipMode;
    lastMode = mode;
    lastMargin = marginChk.checked;
    overlay.remove();
    onApply(mode, marginChk.checked);
  }

  document.body.appendChild(overlay);
  (radios.find((r) => r.checked) ?? radios[0]).focus();
}
