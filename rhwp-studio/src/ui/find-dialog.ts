import type { CommandServices } from '@/command/types';
import type { InputHandler } from '@/engine/input-handler';
import type { SearchResult, ReplaceResult, ReplaceAllResult } from '@/core/types';

import { t, localizeText } from '../i18n/index.ts';
export type FindMode = 'find' | 'replace';

/** searchText는 기준 위치보다 뒤에서 시작하는 매치만 찾는다.
 * 선택의 끝은 열린 경계라서 바로 이어지는 다음 낱말의 시작일 수 있다. */
export function nextSearchPosition(ih: InputHandler) {
  const pos = ih.getCursorPosition();
  const selection = ih.getSelection();
  if (selection && selection.start.sectionIndex === pos.sectionIndex
      && selection.start.paragraphIndex === pos.paragraphIndex
      && selection.start.charOffset < pos.charOffset && selection.end.charOffset === pos.charOffset) {
    return { ...pos, charOffset: pos.charOffset - 1 };
  }
  return pos;
}

/**
 * [#3865] 검색 히트로 커서를 옮기고 매치를 선택 표시한다.
 *
 * 찾기 대화상자와 대화상자 없는 다시 찾기(Ctrl+L)는 같은 이동 규칙을 쓴다.
 * 한쪽만 셀을 다루면 같은 문서에서 Ctrl+F 는 표 안을 찾는데 Ctrl+L은 못 찾는 상태가 된다.
 *
 * 표 셀 매치는 `cellContext` 가 셀 안 문단을 지목한다. 이때 `paragraphIndex` 는 표가
 * 놓인 바깥 문단이고, 실제 캐럿 위치는 `cellIndex` 계열 필드가 정한다.
 */
export function navigateToSearchHit(ih: ReturnType<CommandServices['getInputHandler']>, hit: SearchResult): boolean {
  if (!ih || !hit.found) return false;

  const cell = hit.cellContext;
  const startPos = cell
    ? {
        sectionIndex: hit.sec!,
        paragraphIndex: cell.parentPara,
        charOffset: hit.charOffset!,
        parentParaIndex: cell.parentPara,
        controlIndex: cell.ctrlIdx,
        cellIndex: cell.cellIdx,
        cellParaIndex: cell.cellPara,
      }
    : {
        sectionIndex: hit.sec!,
        paragraphIndex: hit.para!,
        charOffset: hit.charOffset!,
      };
  const endPos = { ...startPos, charOffset: hit.charOffset! + hit.length! };

  // 선택 영역으로 하이라이트: anchor → start, cursor → end
  const cursor = (ih as any).cursor;
  if (cell) {
    // moveCursorTo 의 사전 검증은 본문 좌표만 본다(getCursorRect). 셀 위치를 넘기면
    // 바깥 문단을 검사해 엉뚱하게 거절될 수 있으므로, 셀 매치는 커서를 직접 옮긴다 —
    // rhwpDev.goto 가 이미 쓰는 경로다.
    cursor?.clearSelection();
    cursor?.moveTo(startPos);
  } else if (!ih.moveCursorTo(startPos)) {
    // 이동하지 못한 매치 위에서 바꾸면 엉뚱한 위치가 치환된다 — 실패를 알려 준다.
    return false;
  }
  if (cursor) {
    cursor.setAnchor();
    cursor.moveTo(endPos);
  }
  // 캐럿 갱신 + 스크롤
  (ih as any).updateCaret?.();
  return true;
}

/**
 * 찾기/찾아바꾸기 모달리스 대화상자
 *
 * ModalDialog와 달리 편집 영역 조작이 가능하도록 overlay를 사용하지 않는다.
 */
export class FindDialog {
  static lastQuery = '';
  static lastCaseSensitive = false;

  private _open = false;
  private mode: FindMode;
  private services: CommandServices;

  private wrap!: HTMLDivElement;
  private queryInput!: HTMLInputElement;
  private replaceInput!: HTMLInputElement;
  private caseSensitiveCheck!: HTMLInputElement;
  private replaceRow!: HTMLDivElement;
  private replaceButtonRow!: HTMLDivElement;
  private matchCountLabel!: HTMLSpanElement;
  private statusLabel!: HTMLSpanElement;
  private titleLabel!: HTMLSpanElement;
  private keyCaptureHandler: ((e: KeyboardEvent) => void) | null = null;

  /** 현재 검색 결과 (바꾸기 시 위치 참조용) */
  private currentHit: (SearchResult & { documentGeneration: number }) | null = null;
  private searchedQuery: string | null = null;
  private queryComposing = false;
  private pendingSearchDirection: boolean | null = null;

  /** [Task #2339] history-jumped 구독 해제 핸들 (열려 있는 동안만 구독). */
  private historyJumpOff: (() => void) | null = null;
  private documentMutationOff: (() => void) | null = null;
  private documentSwappedOff: (() => void) | null = null;
  private documentReplacedOff: (() => void) | null = null;

  constructor(services: CommandServices, mode: FindMode) {
    this.services = services;
    this.mode = mode;
  }

  isOpen(): boolean { return this._open; }

  show(): void {
    if (this._open) { this.focusInput(); return; }
    this._open = true;
    this.build();
    document.body.appendChild(this.wrap);
    this.queryInput.value = FindDialog.lastQuery;
    this.caseSensitiveCheck.checked = FindDialog.lastCaseSensitive;
    this.applyMode();
    this.installKeyCaptureHandler();
    // [Task #2339] undo/redo 로 문서가 되돌려지면 currentHit(sec/para/charOffset)이 stale 이
    // 되어 바꾸기가 엉뚱한 위치를 치환한다 → history-jumped 구독으로 무효화(열려 있는 동안만).
    this.historyJumpOff = this.services.eventBus.on('history-jumped', () => {
      this.currentHit = null;
      this.clearMatchCount();
      this.statusLabel.textContent = '';
      // undo/redo는 afterEdit의 document-mutated에서 count를 한 번 갱신한다.
    });
    this.documentMutationOff = this.services.eventBus.on('document-mutated', () => {
      this.currentHit = null;
      this.statusLabel.textContent = '';
      this.refreshMatchCount();
    });
    // 교체 직후부터 비동기 초기화 전까지도 바꾸기 버튼을 누를 수 있다.
    const reset = () => this.resetSearch();
    this.documentSwappedOff = this.services.eventBus.on('document-swapped', reset);
    this.documentReplacedOff = this.services.eventBus.on('document-replaced', reset);
    this.focusInput();
  }

  hide(): void {
    this._open = false;
    this.queryComposing = false;
    this.pendingSearchDirection = null;
    this.searchedQuery = null;
    this.currentHit = null;
    this.removeKeyCaptureHandler();
    this.historyJumpOff?.();
    this.historyJumpOff = null;
    this.documentMutationOff?.();
    this.documentMutationOff = null;
    this.documentSwappedOff?.();
    this.documentSwappedOff = null;
    this.documentReplacedOff?.();
    this.documentReplacedOff = null;
    this.wrap?.remove();
  }

  focusInput(): void {
    this.queryInput?.focus();
    this.queryInput?.select();
  }

  switchMode(mode: FindMode): void {
    this.mode = mode;
    this.applyMode();
  }

  findNext(): void {
    this.doSearch(true);
  }

  findPrev(): void {
    this.doSearch(false);
  }

  // ── 내부 구현 ──

  private build(): void {
    this.wrap = document.createElement('div');
    this.wrap.className = 'find-dialog';

    // 타이틀 바
    const titleBar = document.createElement('div');
    titleBar.className = 'find-dialog-title';
    this.titleLabel = document.createElement('span');
    titleBar.appendChild(this.titleLabel);
    const closeBtn = document.createElement('button');
    closeBtn.className = 'dialog-close';
    closeBtn.textContent = '\u00D7';
    closeBtn.addEventListener('click', () => this.hide());
    titleBar.appendChild(closeBtn);
    this.wrap.appendChild(titleBar);

    // 본문
    const body = document.createElement('div');
    body.className = 'find-dialog-body';

    // 찾기 행
    const findRow = document.createElement('div');
    findRow.className = 'find-dialog-row';
    const findLabel = document.createElement('label');
    localizeText(findLabel, 'dialog.find.findLabel.text');
    findLabel.className = 'find-dialog-label';
    this.queryInput = document.createElement('input');
    this.queryInput.type = 'text';
    this.queryInput.className = 'find-dialog-input';
    this.queryInput.addEventListener('keydown', (e) => e.stopPropagation());
    this.queryInput.addEventListener('keyup', (e) => e.stopPropagation());
    this.queryInput.addEventListener('keypress', (e) => e.stopPropagation());
    this.queryInput.addEventListener('input', () => {
      // IME 종료의 늦은 input이 같은 문자열의 검색 결과를 지우지 않도록 한다.
      if (this.queryInput.value === this.searchedQuery) return;
      this.resetSearch();
    });
    this.queryInput.addEventListener('compositionstart', () => {
      this.queryComposing = true;
    });
    this.queryInput.addEventListener('compositionend', () => {
      this.queryComposing = false;
      const forward = this.pendingSearchDirection;
      this.pendingSearchDirection = null;
      if (forward === null) return;
      const input = this.queryInput;
      setTimeout(() => {
        if (this._open && this.queryInput === input) this.doSearch(forward);
      }, 0);
    });
    findRow.appendChild(findLabel);
    findRow.appendChild(this.queryInput);
    body.appendChild(findRow);

    // 바꾸기 행
    this.replaceRow = document.createElement('div');
    this.replaceRow.className = 'find-dialog-row';
    const replaceLabel = document.createElement('label');
    localizeText(replaceLabel, 'dialog.find.replaceLabel.text');
    replaceLabel.className = 'find-dialog-label';
    this.replaceInput = document.createElement('input');
    this.replaceInput.type = 'text';
    this.replaceInput.className = 'find-dialog-input';
    this.replaceInput.addEventListener('keydown', (e) => e.stopPropagation());
    this.replaceInput.addEventListener('keyup', (e) => e.stopPropagation());
    this.replaceInput.addEventListener('keypress', (e) => e.stopPropagation());
    this.replaceRow.appendChild(replaceLabel);
    this.replaceRow.appendChild(this.replaceInput);
    body.appendChild(this.replaceRow);

    // 옵션 행
    const optRow = document.createElement('div');
    optRow.className = 'find-dialog-row';
    this.caseSensitiveCheck = document.createElement('input');
    this.caseSensitiveCheck.type = 'checkbox';
    this.caseSensitiveCheck.id = 'find-case-sensitive';
    this.caseSensitiveCheck.addEventListener('change', () => {
      this.resetSearch();
    });
    const caseLabel = document.createElement('label');
    caseLabel.htmlFor = 'find-case-sensitive';
    localizeText(caseLabel, 'dialog.find.caseLabel.text');
    optRow.appendChild(this.caseSensitiveCheck);
    optRow.appendChild(caseLabel);

    this.matchCountLabel = document.createElement('span');
    this.matchCountLabel.className = 'find-dialog-match-count';
    this.matchCountLabel.hidden = true;
    optRow.appendChild(this.matchCountLabel);

    this.statusLabel = document.createElement('span');
    this.statusLabel.className = 'find-dialog-status';
    this.statusLabel.setAttribute('role', 'status');
    body.appendChild(optRow);
    const statusRow = document.createElement('div');
    statusRow.className = 'find-dialog-status-row';
    statusRow.appendChild(this.statusLabel);
    body.appendChild(statusRow);

    this.wrap.appendChild(body);

    // 버튼 행
    const btnRow = document.createElement('div');
    btnRow.className = 'find-dialog-buttons';

    const prevBtn = this.createSearchButton(t('dialog.find.previous'), false);
    prevBtn.setAttribute('data-i18n', 'dialog.find.previous');
    const nextBtn = this.createSearchButton(t('dialog.find.next'), true);
    nextBtn.setAttribute('data-i18n', 'dialog.find.next');
    prevBtn.title = t('dialog.find.createButton.label');
    nextBtn.title = t('dialog.find.createButton.label.xa65469');
    prevBtn.setAttribute('aria-label', prevBtn.title);
    prevBtn.setAttribute('data-i18n-title', 'dialog.find.createButton.label');
    prevBtn.setAttribute('data-i18n-aria-label', 'dialog.find.createButton.label');
    nextBtn.setAttribute('aria-label', nextBtn.title);
    nextBtn.setAttribute('data-i18n-title', 'dialog.find.createButton.label.xa65469');
    nextBtn.setAttribute('data-i18n-aria-label', 'dialog.find.createButton.label.xa65469');
    btnRow.appendChild(prevBtn);
    btnRow.appendChild(nextBtn);
    this.wrap.appendChild(btnRow);

    // 바꾸기 버튼 행
    this.replaceButtonRow = document.createElement('div');
    this.replaceButtonRow.className = 'find-dialog-buttons';
    const replaceBtn = this.createButton(t('dialog.find.createButton.label.x51f3cf'), () => this.doReplace());
    replaceBtn.setAttribute('data-i18n', 'dialog.find.createButton.label.x51f3cf');
    const replaceAllBtn = this.createButton(t('dialog.find.createButton.label.x8e3a35'), () => this.doReplaceAll());
    replaceAllBtn.setAttribute('data-i18n', 'dialog.find.createButton.label.x8e3a35');
    this.replaceButtonRow.appendChild(replaceBtn);
    this.replaceButtonRow.appendChild(replaceAllBtn);
    this.wrap.appendChild(this.replaceButtonRow);

    // 드래그 이동
    this.makeDraggable(titleBar);
  }

  private createButton(text: string, handler: () => void): HTMLButtonElement {
    const btn = document.createElement('button');
    btn.className = 'dialog-btn';
    btn.textContent = text;
    btn.addEventListener('click', handler);
    return btn;
  }

  private createSearchButton(text: string, forward: boolean): HTMLButtonElement {
    const btn = this.createButton(text, () => this.doSearch(forward));
    let handledImeRelease = false;
    btn.addEventListener('pointerdown', () => { handledImeRelease = false; });
    btn.addEventListener('mouseup', (e) => {
      // macOS IME가 down/click을 소비하면 detail=0인 up만 남고 입력창에 포커스가 유지된다.
      if (e.button !== 0 || e.detail !== 0 || document.activeElement !== this.queryInput) return;
      handledImeRelease = true;
      this.doSearch(forward);
    });
    btn.addEventListener('click', (e) => {
      const alreadyRequested = handledImeRelease
        && (e.detail > 0 || (e instanceof PointerEvent && e.pointerType !== ''));
      handledImeRelease = false;
      if (alreadyRequested) e.stopImmediatePropagation();
    }, true);
    return btn;
  }

  private installKeyCaptureHandler(): void {
    if (this.keyCaptureHandler) return;
    this.keyCaptureHandler = (e: KeyboardEvent) => {
      if (!this._open) return;
      const target = e.target as Node | null;
      const isInDialog = Boolean(target && this.wrap.contains(target));

      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        this.hide();
        return;
      }

      if (isInDialog && target instanceof HTMLButtonElement && e.key === 'Enter') {
        e.stopPropagation();
        return;
      }

      if (this.isFindEnter(e)) {
        e.preventDefault();
        e.stopPropagation();
        if (target === this.replaceInput && !e.shiftKey) this.doReplace();
        else this.doSearch(!e.shiftKey);
        this.focusInput();
        return;
      }

      if (isInDialog) e.stopPropagation();
    };
    document.addEventListener('keydown', this.keyCaptureHandler, true);
  }

  private removeKeyCaptureHandler(): void {
    if (!this.keyCaptureHandler) return;
    document.removeEventListener('keydown', this.keyCaptureHandler, true);
    this.keyCaptureHandler = null;
  }

  private isFindEnter(e: KeyboardEvent): boolean {
    return e.key === 'Enter'
      && !e.altKey
      && !e.ctrlKey
      && !e.metaKey
      && !e.isComposing;
  }

  private applyMode(): void {
    const isReplace = this.mode === 'replace';
    localizeText(this.titleLabel, isReplace ? 'dialog.find.titleLabel.text' : 'dialog.find.titleLabel.text.xcea914');
    this.replaceRow.style.display = isReplace ? '' : 'none';
    this.replaceButtonRow.style.display = isReplace ? '' : 'none';
  }

  private resetSearch(): void {
    this.currentHit = null;
    this.searchedQuery = null;
    this.clearMatchCount();
    this.statusLabel.textContent = '';
  }

  private doSearch(forward: boolean): void {
    if (this.queryComposing) {
      this.pendingSearchDirection = forward;
      return;
    }
    const query = this.queryInput.value;
    if (!query) {
      this.resetSearch();
      return;
    }

    FindDialog.lastQuery = query;
    FindDialog.lastCaseSensitive = this.caseSensitiveCheck.checked;
    this.searchedQuery = query;

    const ih = this.services.getInputHandler();
    if (!ih) return;
    const pos = forward ? nextSearchPosition(ih) : ih.getCursorPosition();

    // 역방향 검색 시: 현재 선택 영역의 시작 위치를 기준으로 해야
    // 현재 매치를 건너뛰고 이전 매치를 찾을 수 있다.
    let fromSec = pos.sectionIndex;
    let fromPara = pos.paragraphIndex;
    let fromChar = pos.charOffset;

    if (!forward && this.currentHit?.found) {
      fromSec = this.currentHit.sec!;
      fromPara = this.currentHit.para!;
      fromChar = this.currentHit.charOffset!;
    }

    const hadHit = Boolean(this.currentHit?.found);
    const documentGeneration = this.services.wasm.documentGeneration;
    const result = this.services.wasm.searchText(
      query,
      fromSec,
      fromPara,
      fromChar,
      forward,
      this.caseSensitiveCheck.checked,
      // [#3865] 표 셀 안 텍스트도 찾는다. 아래 navigateToHit 이 cellContext 를 셀 좌표로
      // 옮길 수 있으므로 켤 수 있다 — 못 옮기면 "찾았다는데 화면은 안 움직임"이 된다.
      true,
    );

    if (result.found) {
      if (!this.navigateToHit(result)) {
        this.currentHit = null;
        this.clearMatchCount();
        this.statusLabel.dataset.state = '';
        localizeText(this.statusLabel, 'dialog.find.statusLabel.message');
        return;
      }
      this.currentHit = { ...result, documentGeneration };
      if (typeof result.totalMatchCount === 'number') {
        this.showMatchCount(result.totalMatchCount);
      } else {
        this.clearMatchCount();
      }
      const wrapped = result.wrapped && hadHit;
      this.statusLabel.dataset.state = wrapped ? 'wrapped' : '';
      if (wrapped) {
        localizeText(this.statusLabel, forward ? 'dialog.find.statusLabel.text' : 'dialog.find.statusLabel.text.x2dd4d3');
      } else {
        this.statusLabel.textContent = '';
      }
    } else {
      this.currentHit = null;
      this.showMatchCount(0);
      this.statusLabel.dataset.state = '';
      localizeText(this.statusLabel, 'dialog.find.statusLabel.text.x88cec1');
    }
  }

  /** 편집 후 count만 갱신한다. 검색 히트 선택이나 본문 커서를 움직이지 않는다. */
  private refreshMatchCount(): void {
    const query = this.queryInput.value;
    if (!query) { this.clearMatchCount(); return; }
    const result = this.services.wasm.searchText(
      query, 0, 0, 0, true, this.caseSensitiveCheck.checked, true,
    );
    if (!result.found) this.showMatchCount(0);
    else if (typeof result.totalMatchCount === 'number') this.showMatchCount(result.totalMatchCount);
    else this.clearMatchCount();
  }

  private showMatchCount(count: number): void {
    localizeText(this.matchCountLabel, 'dialog.find.matchCountLabel.text', { p1: count });
    this.matchCountLabel.hidden = false;
  }

  private clearMatchCount(): void {
    if (!this.matchCountLabel) return;
    this.matchCountLabel.textContent = '';
    this.matchCountLabel.hidden = true;
  }

  private navigateToHit(hit: SearchResult): boolean {
    return navigateToSearchHit(this.services.getInputHandler(), hit);
  }

  private doReplace(): void {
    // 교체 알림이 도착하기 전이라도 다른 문서의 위치를 사용하지 않는다.
    if (!this.currentHit?.found || this.searchedQuery !== this.queryInput.value
        || this.currentHit.documentGeneration !== this.services.wasm.documentGeneration) {
      this.currentHit = null;
      this.doSearch(true);
      return;
    }

    const newText = this.replaceInput.value;
    const hit = this.currentHit;

    // 텍스트 치환도 undo 대상 — 편집 라우터의 snapshot 명령으로 기록한다
    // (#1320 계약, pasteImage/objectProps 와 동일 패턴). services 미주입
    // 환경에서만 직접 적용 fallback.
    //
    // [#3865] 표 셀 매치는 반드시 셀 전용 경로로 바꿔야 한다. replaceText 는 본문 좌표만
    // 받으므로 셀 히트의 (sec, para) 를 그대로 넘기면 **표가 놓인 바깥 문단**을 고치게 되어
    // 엉뚱한 곳이 손상된다. 찾기가 셀 매치를 반환하기 시작했으니 여기도 함께 갈라야 한다.
    const cell = hit.cellContext;
    const applyReplace = (wasm: typeof this.services.wasm): ReplaceResult => {
      if (cell) {
        const r = wasm.replaceTextInCellDeferredPagination(
          hit.sec!, cell.parentPara, cell.ctrlIdx, cell.cellIdx, cell.cellPara,
          hit.charOffset!, hit.length!, newText,
        );
        return { ok: r.ok };
      }
      return wasm.replaceText(
        hit.sec!, hit.para!, hit.charOffset!, hit.length!, newText,
      );
    };

    let result: ReplaceResult = { ok: false };
    const ih = this.services.getInputHandler();
    if (ih) {
      ih.executeOperation({ kind: 'snapshot', operationType: 'replaceText', operation: (wasm) => {
        result = applyReplace(wasm);
        return ih.getCursorPosition();
      }});
    } else {
      result = applyReplace(this.services.wasm);
      this.services.eventBus.emit('document-changed');
    }

    if (result.ok) {
      // 바꾼 뒤 다음 검색
      this.currentHit = null;
      this.doSearch(true);
    }
  }

  private doReplaceAll(): void {
    const query = this.queryInput.value;
    if (!query) return;

    const newText = this.replaceInput.value;

    // 모두 바꾸기는 문서 전역 치환 — snapshot 으로 기록해야 Ctrl+Z 로
    // 한 번에 되돌릴 수 있다.
    let result: ReplaceAllResult = { ok: false };
    const ih = this.services.getInputHandler();
    if (ih) {
      ih.executeOperation({ kind: 'snapshot', operationType: 'replaceAll', operation: (wasm) => {
        result = wasm.replaceAll(query, newText, this.caseSensitiveCheck.checked);
        return ih.getCursorPosition();
      }});
    } else {
      result = this.services.wasm.replaceAll(
        query, newText, this.caseSensitiveCheck.checked,
      );
      this.services.eventBus.emit('document-changed');
    }

    if (result.ok) {
      localizeText(this.statusLabel, 'dialog.find.statusLabel.text.xf6f3e3', { p1: result.count });
      this.currentHit = null;
      this.clearMatchCount();
    }
  }

  private makeDraggable(handle: HTMLElement): void {
    let startX = 0, startY = 0, origX = 0, origY = 0;

    handle.style.cursor = 'move';
    handle.addEventListener('mousedown', (e: MouseEvent) => {
      e.preventDefault();
      startX = e.clientX;
      startY = e.clientY;
      const rect = this.wrap.getBoundingClientRect();
      origX = rect.left;
      origY = rect.top;

      const onMove = (ev: MouseEvent) => {
        this.wrap.style.left = `${origX + ev.clientX - startX}px`;
        this.wrap.style.top = `${origY + ev.clientY - startY}px`;
        this.wrap.style.right = 'auto';
      };
      const onUp = () => {
        document.removeEventListener('mousemove', onMove);
        document.removeEventListener('mouseup', onUp);
      };
      document.addEventListener('mousemove', onMove);
      document.addEventListener('mouseup', onUp);
    });
  }
}
