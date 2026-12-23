/**
 * 그림 설명 대화상자
 *
 * 문서의 그림을 모아 보여 주고 화면 낭독기와 태그 PDF가 읽을 설명을 한자리에서 적는다.
 * 고친 설명은 확인할 때 한 번에 적용하고 한 번에 되돌린다.
 */
import type { CommandServices } from '@/command/types';
import type { DescribedObject } from '@/core/types';
import { ModalDialog } from './dialog';
import { t } from '../i18n/index.ts';
import { MAX_OBJECT_DESCRIPTION_LEN } from './picture-props-dialog';

interface Row {
  object: DescribedObject;
  element: HTMLLIElement;
  input: HTMLTextAreaElement;
  error: HTMLElement;
}

export class ObjectDescriptionDialog extends ModalDialog {
  private rows: Row[] = [];
  private readonly urls: string[] = [];
  private observer: IntersectionObserver | null = null;
  private summary!: HTMLElement;
  private missingOnly!: HTMLInputElement;
  private empty!: HTMLElement;

  constructor(private readonly services: CommandServices) {
    super(t('dialog.objectDescription.title'), 560);
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');
    body.classList.add('od-body');

    const guide = document.createElement('p');
    guide.className = 'od-guide';
    guide.textContent = t('dialog.objectDescription.guide');

    const bar = document.createElement('div');
    bar.className = 'od-bar';
    this.summary = document.createElement('span');
    this.summary.setAttribute('role', 'status');
    const filter = document.createElement('label');
    this.missingOnly = document.createElement('input');
    this.missingOnly.type = 'checkbox';
    this.missingOnly.addEventListener('change', () => this.filter());
    filter.append(this.missingOnly, t('dialog.objectDescription.missingOnly'));
    bar.append(this.summary, filter);

    this.empty = document.createElement('p');
    this.empty.className = 'od-empty';

    const list = document.createElement('ul');
    list.className = 'od-list';
    this.rows = this.services.wasm.getDescribedObjects().map((object, index) => this.createRow(object, index));
    list.append(...this.rows.map(row => row.element));

    // 그림이 많은 문서에서도 보이는 것만 읽는다.
    this.observer = new IntersectionObserver(entries => {
      for (const { isIntersecting, target } of entries) {
        if (!isIntersecting) continue;
        this.observer?.unobserve(target);
        this.loadPreview(this.rows.find(row => row.element === target));
      }
    }, { root: list, rootMargin: '200px' });
    for (const row of this.rows) this.observer.observe(row.element);

    this.missingOnly.checked = this.rows.some(row => !row.object.description);
    this.filter();
    body.append(guide, bar, this.empty, list);
    return body;
  }

  private createRow(object: DescribedObject, index: number): Row {
    const element = document.createElement('li');
    element.className = 'od-row';

    const preview = document.createElement('div');
    preview.className = 'od-preview';
    preview.setAttribute('aria-hidden', 'true');

    const field = document.createElement('div');
    field.className = 'od-field';
    const label = document.createElement('label');
    label.textContent = t('dialog.objectDescription.item', {
      n: index + 1, page: object.page + 1, kind: t(`dialog.objectDescription.kind.${object.kind}`),
    });
    const input = document.createElement('textarea');
    input.id = `od-input-${index}`;
    input.rows = 2;
    input.maxLength = MAX_OBJECT_DESCRIPTION_LEN;
    input.value = object.description ?? '';
    input.addEventListener('input', () => this.updateSummary());
    label.htmlFor = input.id;
    const error = document.createElement('div');
    error.className = 'od-error';
    error.id = `od-error-${index}`;
    error.setAttribute('role', 'alert');
    field.append(label, input, error);

    element.append(preview, field);
    return { object, element, input, error };
  }

  private loadPreview(row: Row | undefined): void {
    const image = row && this.services.wasm.getObjectPreview(row.object.address);
    if (!row || !image) return;
    const url = URL.createObjectURL(image);
    this.urls.push(url);
    const element = document.createElement('img');
    element.alt = '';
    element.src = url;
    element.addEventListener('error', () => element.remove());
    row.element.querySelector('.od-preview')?.append(element);
  }

  /** 거르는 기준은 문서에 저장된 설명이다. 적는 도중에 줄이 사라지지 않는다. */
  private filter(): void {
    let shown = 0;
    for (const { object, element } of this.rows) {
      element.hidden = this.missingOnly.checked && !!object.description;
      if (!element.hidden) shown++;
    }
    this.empty.hidden = shown > 0;
    this.empty.textContent = t(this.rows.length
      ? 'dialog.objectDescription.allDescribed' : 'dialog.objectDescription.noObjects');
    this.updateSummary();
  }

  private updateSummary(): void {
    this.summary.textContent = t('dialog.objectDescription.summary', {
      total: this.rows.length, missing: this.rows.filter(row => !row.input.value.trim()).length,
    });
  }

  override show(): void {
    super.show();
    this.dialog.setAttribute('role', 'dialog');
    this.dialog.setAttribute('aria-modal', 'true');
    this.dialog.setAttribute('aria-label', t('dialog.objectDescription.title'));
    this.rows.find(row => !row.element.hidden)?.input.focus();
  }

  override hide(): void {
    this.observer?.disconnect();
    for (const url of this.urls.splice(0)) URL.revokeObjectURL(url);
    super.hide();
  }

  /** Tab이 대화상자 밖의 편집 화면으로 나가지 않게 한다. */
  protected override onTabKey(e: KeyboardEvent): boolean {
    const stops = [...this.dialog.querySelectorAll<HTMLElement>('button, input, textarea')]
      .filter(element => element.offsetParent !== null);
    const [first, last] = [stops[0], stops[stops.length - 1]];
    if (document.activeElement !== (e.shiftKey ? first : last)) return false;
    (e.shiftKey ? last : first)?.focus();
    return true;
  }

  protected onConfirm(): boolean {
    const changed = this.rows.filter(row => row.input.value.trim() !== (row.object.description ?? ''));
    if (!changed.length) return true;
    const input = this.services.getInputHandler();
    if (!input) return false;

    const failed: Row[] = [];
    input.executeOperation({
      kind: 'snapshot',
      operationType: 'objectProps',
      operation: () => {
        let applied = false;
        for (const row of changed) {
          row.error.textContent = '';
          row.input.removeAttribute('aria-invalid');
          row.input.removeAttribute('aria-describedby');
          try {
            const text = row.input.value.trim();
            if (this.services.wasm.setObjectDescription(row.object.address, text)) applied = true;
            row.object.description = text || undefined;
          } catch {
            failed.push(row);
          }
        }
        return applied ? input.getCursorPosition() : null;
      },
    });
    for (const { input: field, error } of failed) {
      error.textContent = t('dialog.objectDescription.invalid');
      field.setAttribute('aria-invalid', 'true');
      field.setAttribute('aria-describedby', error.id);
    }
    failed[0]?.input.focus();
    return failed.length === 0;
  }
}
