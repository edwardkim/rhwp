/**
 * 양식(Form) 오버레이 — ComboBox 드롭다운·Edit 입력 오버레이. input-handler에서
 * 순수 이동(#11291 S4). 본문 바이트 불변·로직 무변경.
 */
import type { InputHandler } from './input-handler.ts';
import type { FormObjectHitResult } from '@/core/types';

/** 양식 개체 bbox를 scroll-content 내 절대 좌표로 변환 */
export function formBboxToOverlayRect(this: InputHandler, bbox: { x: number; y: number; w: number; h: number }, pageIdx: number): { left: number; top: number; width: number; height: number } {
  const zoom = this.viewportManager.getZoom();
  const pageOffset = this.virtualScroll.getPageOffset(pageIdx);
  const scrollContent = this.container.querySelector('#scroll-content');
  const contentWidth = scrollContent?.clientWidth ?? 0;
  const pageLeft = this.virtualScroll.getPageLeftResolved(pageIdx, contentWidth);

  return {
    left: pageLeft + bbox.x * zoom,
    top: pageOffset + bbox.y * zoom,
    width: bbox.w * zoom,
    height: bbox.h * zoom,
  };
}

/** 기존 양식 오버레이 제거 */
export function removeFormOverlay(this: InputHandler): void {
  if (this.formOverlay) {
    try { this.formOverlay.remove(); } catch { /* 이미 제거됨 */ }
    this.formOverlay = null;
  }
}

/** ComboBox 드롭다운 오버레이 */
export function showComboBoxOverlay(this: InputHandler, sec: number, para: number, ci: number, formHit: FormObjectHitResult, pageIdx: number): void {
  this.removeFormOverlay();
  if (!formHit.bbox) return;

  const info = this.wasm.getFormObjectInfo(sec, para, ci);
  if (!info.ok) return;

  // 항목 목록: 스크립트 InsertString 추출 결과 (WASM에서 제공)
  const items: string[] = info.items ?? [];
  const currentText = formHit.text ?? '';

  if (items.length === 0) {
    // 항목 없으면 Edit 오버레이로 대체
    this.showEditOverlay(sec, para, ci, formHit, pageIdx);
    return;
  }

  const rect = this.formBboxToOverlayRect(formHit.bbox, pageIdx);
  const fontSize = Math.max(rect.height * 0.6, 10);
  const itemHeight = fontSize * 1.6;

  // 컨테이너 (콤보박스 위치에 드롭다운 리스트 표시)
  const dropdown = document.createElement('div');
  dropdown.className = 'form-combo-dropdown';
  dropdown.style.left = `${rect.left}px`;
  dropdown.style.top = `${rect.top + rect.height}px`;
  dropdown.style.width = `${rect.width}px`;

  for (const item of items) {
    const row = document.createElement('div');
    row.className = 'form-combo-item' + (item === currentText ? ' selected' : '');
    row.textContent = item;
    row.style.fontSize = `${fontSize}px`;
    row.style.lineHeight = `${itemHeight}px`;
    row.addEventListener('mousedown', (e) => {
      e.preventDefault();
      this.wasm.setFormValue(sec, para, ci, JSON.stringify({ text: item }));
      // [Task #2374] 콤보 선택 기록(동일 항목 재선택은 no-op 제외).
      this.recordFormValueChanges([{
        sec, para, ci,
        beforeJson: JSON.stringify({ text: currentText }),
        afterJson: JSON.stringify({ text: item }),
      }]);
      this.removeFormOverlay();
      this.afterEdit();
    });
    dropdown.appendChild(row);
  }

  // 외부 클릭 시 닫기
  const onDocClick = (e: MouseEvent) => {
    if (!dropdown.contains(e.target as Node)) {
      this.removeFormOverlay();
      document.removeEventListener('mousedown', onDocClick, true);
    }
  };
  // 다음 프레임에 등록 (현재 클릭 이벤트 무시)
  requestAnimationFrame(() => {
    document.addEventListener('mousedown', onDocClick, true);
  });

  const scrollContent = this.container.querySelector('#scroll-content');
  (scrollContent ?? this.container).appendChild(dropdown);
  this.formOverlay = dropdown;
}

/** Edit 입력 오버레이 */
export function showEditOverlay(this: InputHandler, sec: number, para: number, ci: number, formHit: FormObjectHitResult, pageIdx: number): void {
  this.removeFormOverlay();
  if (!formHit.bbox) return;

  const rect = this.formBboxToOverlayRect(formHit.bbox, pageIdx);

  const input = document.createElement('input');
  input.type = 'text';
  input.value = formHit.text ?? '';
  input.className = 'form-edit-input';
  input.style.left = `${rect.left}px`;
  input.style.top = `${rect.top}px`;
  input.style.width = `${rect.width}px`;
  input.style.height = `${rect.height}px`;
  input.style.fontSize = `${rect.height * 0.6}px`;

  // Enter 커밋의 오버레이 제거가 blur 커밋을 재유발해도 이중 적용·이중 기록되지 않게 1회 가드.
  let committed = false;
  const commit = () => {
    if (committed) return;
    committed = true;
    // 셀 안 Edit 필드는 flat setFormValue 로 쓰면 표 컨트롤 슬롯을 가리켜 조용히 실패한다
    // (CheckBox 분기와 동일 조건 — formInCellLoc 참고). 기록에도 inCell 을 실어야 undo 가
    // 같은 슬롯을 되돌린다(SetFormValueCommand.apply 가 inCell 로 분기).
    const inCellLoc = this.formInCellLoc(formHit);
    const afterJson = JSON.stringify({ text: input.value });
    if (inCellLoc) {
      this.wasm.setFormValueInCell(sec, inCellLoc.tablePara, inCellLoc.tableCi,
        inCellLoc.cellIdx, inCellLoc.cellPara, ci, afterJson);
    } else {
      this.wasm.setFormValue(sec, para, ci, afterJson);
    }
    // [Task #2374] 편집 필드 커밋 기록(동일 텍스트는 no-op 제외).
    this.recordFormValueChanges([{
      sec, para, ci, inCell: inCellLoc,
      beforeJson: JSON.stringify({ text: formHit.text ?? '' }),
      afterJson,
    }]);
    this.removeFormOverlay();
    this.afterEdit();
  };

  input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      commit();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      // 취소는 blur가 뒤따라도 값을 적용하거나 히스토리를 기록하지 않아야 한다.
      committed = true;
      this.removeFormOverlay();
    }
  });
  input.addEventListener('blur', () => {
    commit();
  });

  const scrollContent = this.container.querySelector('#scroll-content');
  (scrollContent ?? this.container).appendChild(input);
  this.formOverlay = input;

  requestAnimationFrame(() => {
    input.focus();
    input.select();
  });
}
