/**
 * 표 계산식 대화상자 (ModalDialog 패턴)
 *
 * 한컴 [표-계산식] 대화상자와 동일한 기능:
 * - 계산식 입력 (= 또는 @ 시작)
 * - 함수 목록 드롭다운
 * - 쉬운 범위 (left, right, above, below)
 * - 형식 (기본, 정수, 소수 등)
 * - 세 자리마다 쉼표 구분
 */
import { ModalDialog } from './dialog';
import { makeOption } from './dom-utils';
import type { EventBus } from '@/core/event-bus';
import type { CommandServices } from '@/command/types';

import { t } from '../i18n/index.ts';
interface FormulaContext {
  sec: number;
  ppi: number;
  ci: number;
  cellIndex: number;
}

const FUNCTIONS = [
  { name: 'SUM', get desc() { return t('ui.formula.dialog.x3dcb27eda'); } },
  { name: 'AVERAGE', get desc() { return t('ui.formula.dialog.x99420e35a'); } },
  { name: 'PRODUCT', get desc() { return t('ui.formula.dialog.x5ce6ee30c'); } },
  { name: 'MIN', get desc() { return t('ui.formula.dialog.xe4f481a86'); } },
  { name: 'MAX', get desc() { return t('ui.formula.dialog.xeeb8d1ae1'); } },
  { name: 'COUNT', get desc() { return t('ui.formula.dialog.xca2a046fc'); } },
  { name: 'ABS', get desc() { return t('ui.formula.dialog.xa85f9517e'); } },
  { name: 'SQRT', get desc() { return t('ui.formula.dialog.x4147ff176'); } },
  { name: 'ROUND', get desc() { return t('ui.formula.dialog.x7f5062ba7'); } },
  { name: 'CEILING', get desc() { return t('ui.formula.dialog.xcd2d1a3fb'); } },
  { name: 'FLOOR', get desc() { return t('ui.formula.dialog.x5356f0026'); } },
  { name: 'TRUNC', get desc() { return t('ui.formula.dialog.x40aaae792'); } },
  { name: 'MOD', get desc() { return t('ui.formula.dialog.x566a75d45'); } },
  { name: 'IF', get desc() { return t('ui.formula.dialog.x479ab3e8b'); } },
  { name: 'INT', get desc() { return t('ui.formula.dialog.x2d5655772'); } },
  { name: 'SIGN', get desc() { return t('ui.formula.dialog.xefef46ceb'); } },
  { name: 'EXP', get desc() { return t('ui.formula.dialog.x243f70db8'); } },
  { name: 'LN', get desc() { return t('ui.formula.dialog.x3388e265a'); } },
  { name: 'LOG', get desc() { return t('ui.formula.dialog.x0f2eb2566'); } },
  { name: 'LOG10', get desc() { return t('ui.formula.dialog.x0f2eb2566'); } },
  { name: 'SIN', get desc() { return t('ui.formula.dialog.x0246652d6'); } },
  { name: 'COS', get desc() { return t('ui.formula.dialog.x0f7d160bd'); } },
  { name: 'TAN', get desc() { return t('ui.formula.dialog.xa26cb9b12'); } },
];

const EASY_RANGES = [
  { value: '', get label() { return t('dialog.formula.label'); } },
  { value: 'left', get label() { return t('dialog.formula.label.x7d8044'); } },
  { value: 'right', get label() { return t('dialog.formula.label.xe04b72'); } },
  { value: 'above', get label() { return t('dialog.formula.label.xf89383'); } },
  { value: 'below', get label() { return t('dialog.formula.label.x73df79'); } },
];

const FORMATS = [
  { value: 'default', get label() { return t('dialog.formula.label.xa5b30c'); } },
  { value: 'integer', get label() { return t('dialog.formula.label.xf1039f'); } },
  { value: 'decimal1', get label() { return t('dialog.formula.label.xcb1e28'); } },
  { value: 'decimal2', get label() { return t('dialog.formula.label.xf5b781'); } },
];

export class FormulaDialog extends ModalDialog {
  private wasm: any;
  private eventBus: EventBus;
  private ctx: FormulaContext;
  private formulaInput!: HTMLInputElement;
  private funcSelect!: HTMLSelectElement;
  private formatSelect!: HTMLSelectElement;
  private commaCheck!: HTMLInputElement;
  private errorMsg!: HTMLDivElement;

  constructor(wasm: any, eventBus: EventBus, ctx: FormulaContext, private services?: CommandServices) {
    super(t('dialog.formula.title'), 420);
    this.wasm = wasm;
    this.eventBus = eventBus;
    this.ctx = ctx;
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');
    body.className = 'formula-dialog-body';

    // 계산식 입력
    body.appendChild(this.createRow(t('dialog.formula.createRow.label'), () => {
      this.formulaInput = document.createElement('input');
      this.formulaInput.type = 'text';
      this.formulaInput.className = 'formula-input';
      this.formulaInput.value = '=';
      this.formulaInput.placeholder = '=SUM(A1:A5)';
      return this.formulaInput;
    }));

    // 함수 선택
    body.appendChild(this.createRow(t('dialog.formula.createRow.label.xe97392'), () => {
      this.funcSelect = document.createElement('select');
      this.funcSelect.className = 'formula-select';
      this.funcSelect.appendChild(makeOption('', t('dialog.formula.makeOption.label')));
      FUNCTIONS.forEach(f => this.funcSelect.appendChild(makeOption(f.name, `${f.name} - ${f.desc}`)));
      this.funcSelect.addEventListener('change', () => {
        const func = this.funcSelect.value;
        if (func) {
          const pos = this.formulaInput.selectionStart ?? this.formulaInput.value.length;
          const before = this.formulaInput.value.substring(0, pos);
          const after = this.formulaInput.value.substring(pos);
          this.formulaInput.value = before + func + '()' + after;
          this.formulaInput.focus();
          this.formulaInput.selectionStart = this.formulaInput.selectionEnd = pos + func.length + 1;
          this.funcSelect.value = '';
        }
      });
      return this.funcSelect;
    }));

    // 쉬운 범위
    body.appendChild(this.createRow(t('dialog.formula.createRow.label.x7dcf38'), () => {
      const sel = document.createElement('select');
      sel.className = 'formula-select';
      EASY_RANGES.forEach(r => sel.appendChild(makeOption(r.value, r.label)));
      sel.addEventListener('change', () => {
        if (sel.value) {
          const pos = this.formulaInput.selectionStart ?? this.formulaInput.value.length;
          const before = this.formulaInput.value.substring(0, pos);
          const after = this.formulaInput.value.substring(pos);
          this.formulaInput.value = before + sel.value + after;
          this.formulaInput.focus();
          sel.value = '';
        }
      });
      return sel;
    }));

    // 형식
    body.appendChild(this.createRow(t('dialog.formula.createRow.label.xb85e7a'), () => {
      this.formatSelect = document.createElement('select');
      this.formatSelect.className = 'formula-select';
      FORMATS.forEach(f => this.formatSelect.appendChild(makeOption(f.value, f.label)));
      return this.formatSelect;
    }));

    // 쉼표 구분
    const commaRow = document.createElement('div');
    commaRow.className = 'formula-row';
    const commaLabel = document.createElement('label');
    this.commaCheck = document.createElement('input');
    this.commaCheck.type = 'checkbox';
    this.commaCheck.checked = true;
    commaLabel.appendChild(this.commaCheck);
    commaLabel.appendChild(document.createTextNode(t('dialog.formula.createBody.text')));
    commaRow.appendChild(commaLabel);
    body.appendChild(commaRow);

    // 오류 메시지 영역
    this.errorMsg = document.createElement('div');
    this.errorMsg.className = 'formula-error';
    this.errorMsg.style.display = 'none';
    body.appendChild(this.errorMsg);

    return body;
  }

  private createRow(labelText: string, createControl: () => HTMLElement): HTMLElement {
    const row = document.createElement('div');
    row.className = 'formula-row';
    const label = document.createElement('label');
    label.textContent = labelText;
    row.appendChild(label);
    row.appendChild(createControl());
    return row;
  }

  show(): void {
    super.show();
    setTimeout(() => this.formulaInput?.focus(), 100);
  }

  protected onConfirm(): boolean {
    const formula = this.formulaInput.value;
    this.clearError();

    if (!formula || formula === '=' || formula === '@') {
      this.showError(t('dialog.formula.showError.label'));
      return false;
    }

    try {
      let colCount = 1;
      try {
        const props = this.wasm.getTableProperties(this.ctx.sec, this.ctx.ppi, this.ctx.ci);
        colCount = props.colCount || props.cols || 1;
      } catch {
        colCount = Math.max(1, this.ctx.cellIndex + 1);
      }
      const row = Math.floor(this.ctx.cellIndex / colCount);
      const col = this.ctx.cellIndex % colCount;

      // 먼저 검증 (write_result=false)
      const validateResult = this.wasm.evaluateTableFormula(
        this.ctx.sec, this.ctx.ppi, this.ctx.ci,
        row, col, formula, false,
      );
      const validated = JSON.parse(validateResult);

      if (!validated.ok) {
        this.showError(validated.error || t('dialog.formula.onConfirm.label'));
        return false;
      }

      // 형식 + 쉼표 문자열은 dry-run 결과만으로 산출 가능 → 뮤테이션 전에 계산.
      let displayValue = validated.result;
      const fmt = this.formatSelect.value;
      if (fmt === 'integer') displayValue = Math.round(displayValue);
      else if (fmt === 'decimal1') displayValue = Number(displayValue.toFixed(1));
      else if (fmt === 'decimal2') displayValue = Number(displayValue.toFixed(2));

      let formatted: string | null = null;
      if (this.commaCheck.checked && typeof displayValue === 'number') {
        const parts = displayValue.toString().split('.');
        parts[0] = parts[0].replace(/\B(?=(\d{3})+(?!\d))/g, ',');
        formatted = parts.join('.');
      }

      // 검증 통과 → 실제 적용 (write_result=true) + 쉼표 기록.
      // [계산식 이관] 두 뮤테이션(commit + insertTextInCell)이 미기록이면 undo 불가에 더해
      // 셀 문자 수 변화로 후속 undo 오프셋이 오염된다(#2344 계열) → 하나의 snapshot 으로
      // 원자화해 라우팅(#2077 동형). services 미주입 시 직접 적용 fallback.
      const commit = () => {
        this.wasm.evaluateTableFormula(
          this.ctx.sec, this.ctx.ppi, this.ctx.ci,
          row, col, formula, true,
        );
        if (formatted !== null) {
          try {
            // [#2367] 위 evaluateTableFormula(write_result=true) 가 이미 원시 결과를 셀에
            // 기록했다. 지우지 않고 offset 0 에 삽입하면 두 값이 겹쳐 남는다
            // ("6,912" + "6912" → "6,9126912"). #2344 계열과 동형으로 delete 후 insert 한다.
            // 같은 commit() 안이라 두 뮤테이션은 하나의 snapshot 으로 원자화된다.
            const len = this.wasm.getCellParagraphLength(
              this.ctx.sec, this.ctx.ppi, this.ctx.ci,
              this.ctx.cellIndex, 0,
            );
            if (len > 0) {
              this.wasm.deleteTextInCell(
                this.ctx.sec, this.ctx.ppi, this.ctx.ci,
                this.ctx.cellIndex, 0, 0, len,
              );
            }
            this.wasm.insertTextInCell(
              this.ctx.sec, this.ctx.ppi, this.ctx.ci,
              this.ctx.cellIndex, 0, 0, formatted,
            );
          } catch { /* 쉼표 포맷 기록 실패 시 기본값 유지 */ }
        }
      };
      const ih = this.services?.getInputHandler();
      if (ih) {
        ih.executeOperation({
          kind: 'snapshot',
          operationType: 'tableFormula',
          operation: () => { commit(); return ih.getCursorPosition(); },
        });
      } else {
        commit();
        this.eventBus.emit('document-changed');
      }
      return true; // 성공 → 대화상자 닫기
    } catch (e: any) {
      this.showError(t('dialog.formula.showError.label.xe4e00d') + (e.message || e));
      return false; // 실패 → 대화상자 유지
    }
  }

  private showError(msg: string): void {
    this.errorMsg.textContent = '⚠ ' + msg;
    this.errorMsg.style.display = 'block';
    this.formulaInput.classList.add('formula-input-error');
    this.formulaInput.focus();
  }

  private clearError(): void {
    this.errorMsg.style.display = 'none';
    this.errorMsg.textContent = '';
    this.formulaInput.classList.remove('formula-input-error');
  }
}
