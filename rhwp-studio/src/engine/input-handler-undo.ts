/**
 * undo/redo 와 이력 점프 후 선택·문맥 복원 — input-handler에서 순수 이동
 * (#11291 R2). 본문 바이트 불변·로직 무변경.
 */
import type { InputHandler } from './input-handler.ts';
import { IMMEDIATE_TEXT_MUTATION_EFFECTS } from './command';
import type { EditCommand, EditContext } from './command';
import type { DocumentPosition } from '@/core/types';
import { emitHeaderFooterModeChanged } from './header-footer-mode';

/** Undo 처리 */
export function handleUndo(this: InputHandler): void {
  this.finishIOSInput();
  if (this.isComposing) {
    this.finalizeCompositionBeforeCommand({ allowSyllableUpgrade: false });
  }
  if (this._earlyCommittedComposition) {
    this._earlyCommittedComposition.allowUpgrade = false;
  }
  this.withCommandErrorBoundary('undo', () => {
    this.flushDeferredPaginationIfNeeded('before-undo', false);
    let newPos: DocumentPosition | null;
    try { newPos = this.history.undo(this.wasm); }
    catch (error) { this.handleCharFormatError(error); return; }
    if (newPos) {
      this.prepareTextMutationBeforeCursor(IMMEDIATE_TEXT_MUTATION_EFFECTS);
      this.clearTableResizeRuntimeCache();
      this.resetDerivedStateAfterHistoryJump();
      // [Task #2337] 방금 되돌린 커맨드가 HF/FN 편집이면 그 커서 모드로 복원(본문 moveTo 대신).
      this.restoreEditContextAfterHistory(this.history.peekRedoTop(), newPos);
      // [Task #3416] 그 위에 "지우기 전 선택" 을 되살린다 — 커서 위치가 정해진 뒤라야
      // anchor 만 더해 범위가 완성된다. redo 쪽에는 두지 않는다(한컴도 redo 는 해제).
      this.restoreSelectionAfterUndo(this.history.peekRedoTop());
      this.caretLayoutReveal.requestFor(this.history.peekRedoTop()?.type ?? '');
      this.afterEdit();
    }
  });
}

/** Redo 처리 */
export function handleRedo(this: InputHandler): void {
  this.finishIOSInput();
  if (this.isComposing) {
    this.finalizeCompositionBeforeCommand({ allowSyllableUpgrade: true });
  }
  this.withCommandErrorBoundary('redo', () => {
    this.flushDeferredPaginationIfNeeded('before-redo', false);
    let newPos: DocumentPosition | null;
    try { newPos = this.history.redo(this.wasm); }
    catch (error) { this.handleCharFormatError(error); return; }
    if (newPos) {
      if (this._earlyCommittedComposition) {
        this._earlyCommittedComposition.allowUpgrade = false;
      }
      const boundaryHandled = this.prepareTextMutationBeforeCursor(
        this.history.consumeLastExecutionEffects(),
      );
      this.clearTableResizeRuntimeCache();
      this.resetDerivedStateAfterHistoryJump();
      // [Task #2337] 방금 다시 실행한 커맨드가 HF/FN 편집이면 그 커서 모드로 복원.
      this.restoreEditContextAfterHistory(this.history.peekUndoTop(), newPos);
      // HF 부분 서식은 redo 뒤에도 같은 논리 선택을 유지한다. 삭제·치환은 metadata가 없어
      // 해제된 상태로 남는다.
      this.restoreSelectionAfterRedo(this.history.peekUndoTop());
      this.caretLayoutReveal.requestFor(this.history.peekUndoTop()?.type ?? '');
      this.afterEdit(!boundaryHandled);
    }
  });
}

/**
 * [Task #2337] undo/redo 후 편집 컨텍스트(본문 vs HF/FN) 복원.
 *
 * 본문 커맨드(editContext 없음)는 기존대로 HF/FN 모드를 빠져나오고 본문 커서를
 * 이동한다. HF/FN 편집 커맨드는 해당 모드로 (재)진입해 커서 오프셋을 복원하며,
 * 이때 본문 moveTo 는 건너뛴다(HF/FN 커서는 별도 상태라 본문 위치 이동이 부적합).
 * 모드 전환 시 mode-change 이벤트를 emit 해 툴바/오버레이가 따라오게 한다.
 * enterHeaderFooterMode/enterFootnoteMode 는 _savedBodyPosition 을 덮어쓰므로 이미
 * 같은 모드일 때는 재진입하지 않고 switch/set 만 한다.
 */
export function restoreEditContextAfterHistory(this: InputHandler, cmd: EditCommand | null, bodyPos: DocumentPosition): void {
  const ctx: EditContext | null = cmd?.editContext?.() ?? null;

  if (ctx?.mode === 'headerFooter') {
    if (this.cursor.isInFootnote()) {
      this.cursor.exitFootnoteMode();
      this.eventBus.emit('footnoteModeChanged', false);
    }
    const sameTarget = this.cursor.isInHeaderFooter()
      && this.cursor.hfSectionIdx === ctx.sectionIdx
      && (this.cursor.headerFooterMode === 'header') === ctx.isHeader
      && this.cursor.hfApplyTo === ctx.applyTo;
    if (!sameTarget) {
      if (this.cursor.isInHeaderFooter()) {
        this.cursor.switchHeaderFooterTarget(
          ctx.isHeader,
          ctx.sectionIdx,
          ctx.applyTo,
          ctx.previewPage,
        );
      } else {
        this.cursor.enterHeaderFooterMode(
          ctx.isHeader,
          ctx.sectionIdx,
          ctx.applyTo,
          ctx.previewPage,
        );
      }
      // 진입/전환 양쪽 모두 mode-change 를 알려 툴바/오버레이가 stale 하지 않게 한다.
      emitHeaderFooterModeChanged(this.eventBus, this.cursor);
    }
    this.cursor.setHfCursorPosition(ctx.paraIdx, ctx.charOffset);
    return;
  }

  if (ctx?.mode === 'footnote') {
    if (this.cursor.isInHeaderFooter()) {
      this.cursor.exitHeaderFooterMode();
      emitHeaderFooterModeChanged(this.eventBus, this.cursor);
    }
    const sameTarget = this.cursor.isInFootnote()
      && this.cursor.fnSectionIdx === ctx.sectionIdx
      && this.cursor.fnParaIdx === ctx.paraIdx
      && this.cursor.fnControlIdx === ctx.controlIdx;
    if (!sameTarget) {
      if (this.cursor.isInFootnote()) this.cursor.exitFootnoteMode();
      this.cursor.enterFootnoteMode(ctx.sectionIdx, ctx.paraIdx, ctx.controlIdx, ctx.footnoteIndex, ctx.pageNum);
      this.eventBus.emit('footnoteModeChanged', true);
    }
    this.cursor.setFnCursorPosition(ctx.innerParaIdx, ctx.charOffset);
    return;
  }

  // 본문 커맨드 — HF/FN 모드였으면 빠져나오고 본문 커서 이동.
  if (this.cursor.isInHeaderFooter()) {
    this.cursor.exitHeaderFooterMode();
    emitHeaderFooterModeChanged(this.eventBus, this.cursor);
  }
  if (this.cursor.isInFootnote()) {
    this.cursor.exitFootnoteMode();
    this.eventBus.emit('footnoteModeChanged', false);
  }
  this.cursor.moveTo(bodyPos);
}

/**
 * [Task #2303 → #2339] 히스토리 점프(undo/redo)는 문단/컨트롤 구성을 되돌리므로,
 * 위치 기반 파생 상태가 이전 문서를 가리킨 채 stale 로 남아 다음 조작에서 WASM 예외나
 * 무언 오편집을 일으킨다. 커서-소유 파생 상태(개체/표 선택·텍스트 선택·셀 블록 선택)를
 * 여기서 일괄 해제하고, 외부 모듈(find-dialog 등)이 정리할 수 있도록 'history-jumped'
 * 를 emit 한다. 이후 stale 파생 상태는 handleUndo/Redo 수정 없이 이 이벤트를 구독만
 * 하면 된다(계급 2 근절·확장점). 비선택/비활성 항목은 no-op.
 */
export function resetDerivedStateAfterHistoryJump(this: InputHandler): void {
  this.f11Field = null;
  // [#2303] 위치 기반 개체/표 선택 ref({sec, ppi, ci})는 undo 로 어긋나 이후 개체 속성
  // 커맨드가 WASM 예외("지정된 컨트롤이 그림이 아닙니다")로 실패 → 선택 모드 해제.
  if (this.cursor.isInPictureObjectSelection()) {
    this.cursor.exitPictureObjectSelection();
    this.pictureObjectRenderer?.clear();
    this.eventBus.emit('picture-object-selection-changed', false);
  }
  if (this.cursor.isInTableObjectSelection()) {
    this.cursor.exitTableObjectSelection();
    this.eventBus.emit('table-object-selection-changed', false);
  }
  // [#2339] 텍스트 선택 anchor/focus 는 undo 로 축소된 문서에서 유령 범위가 되어 이후
  // Bold/Backspace 시 WASM 예외·본 적 없는 범위 무언 삭제를 유발한다. 본문 블록 선택
  // (F3 확장 단계·F5)도 _blockSelectionMode/_expandPhase 가 stale 로 남으면 이후 F5 첫
  // 입력이 모드 종료에만 소비되고 F3 이 미처리 단계로 넘어가므로, 선택만이 아니라 단계까지
  // 초기화하는 exitBlockSelectionMode 로 해제(내부에서 clearSelection 수행 — 안전 최소).
  this.cursor.exitBlockSelectionMode();
  // [#2339] F5 셀 블록 선택은 커서 ctx 해제만으로 stale 병합을 막지만, 하이라이트 DIV 는
  // 렌더러 clear 까지 해야 사라진다(afterEdit·document-changed 경로가 셀 렌더러 미처리) →
  // 고스트 오버레이 제거를 위해 렌더러도 함께 clear.
  this.cursor.exitCellSelectionMode();
  this.cellSelectionRenderer?.clear();
  // [#2339] 외부 위치-기반 파생 상태(find currentHit 등)를 구독으로 정리하는 확장점.
  this.eventBus.emit('history-jumped');
}

/**
 * [Task #3416] undo 뒤 "지우기 전 선택" 을 되살린다.
 *
 * 한컴 2024 실측 — 선택을 지우고 undo 하면 지우기 전 범위가 그대로 복원되고(캐럿은 선택 끝),
 * redo 하면 해제된다. 선택 위에 타이핑해 대체한 경우의 undo 는 복원하지 않는다. 그래서 이
 * 복원은 `selectionBefore()` 를 구현한 커맨드(선택 삭제)에만 걸리고, 나머지는
 * `resetDerivedStateAfterHistoryJump` 의 해제가 그대로 최종 상태다.
 *
 * **복원 전에 현재 문서에서 유효한 범위인지 반드시 확인한다.** #2339 가 해제를 넣은 이유가
 * 유령 범위이기 때문이다 — 문서에 없는 anchor/focus 를 세우면 이후 Bold·Backspace 가 본 적
 * 없는 범위를 만진다. 유효하지 않으면 해제된 상태로 둔다(종전 동작).
 */
export function restoreSelectionAfterUndo(this: InputHandler, cmd: EditCommand | null): void {
  const range = cmd?.selectionBefore?.();
  if (!range) return;
  if ('mode' in range) {
    if (range.mode === 'headerFooter') {
      this.cursor.selectHeaderFooterRange(range.start, range.end, range.previewPage);
    } else if (range.mode === 'cellBlock') {
      // [Task #6741] 한컴은 셀 블록에서 지운 뒤 되돌리면 지우기 전 블록을 되살린다(실측).
      // `resetDerivedStateAfterHistoryJump` 가 방금 해제한 것을 여기서 다시 세운다 —
      // F3 확장 단계를 본문 범위와 같은 호출로 되살리는 것과 같은 자리다.
      // 표가 사라졌거나 범위가 밖으로 나가면 `restoreCellSelection` 이 거절한다(#2339 규약).
      if (this.cursor.restoreCellSelection(range.state)) {
        this.caret.hide();
        this.selectionRenderer.clear();
        this.updateCellSelection();
      }
    }
    return;
  }
  // 구역을 걸치는 범위는 되살리지 않는다 — 한컴 실측을 한 구역 안에서만 했다. 이건 실재
  // 여부가 아니라 "어디까지 맞출지" 의 판단이라 여기 남는다.
  if (range.start.sectionIndex !== range.end.sectionIndex) return;
  // 범위가 현재 문서에 실재하는지는 `selectRange` 가 판정하고 거절한다(#2339 유령 범위
  // 차단은 anchor/focus 소유자의 계약이다). 거절되면 해제된 상태 그대로 둔다.
  // 블록 단계는 범위와 같은 호출로 세운다 — `resetDerivedStateAfterHistoryJump` 의
  // `exitBlockSelectionMode()` 가 방금 0 으로 되돌린 것을 여기서 되살린다.
  this.cursor.selectRange(range.start, range.end, range.blockPhase);
}

/** redo 뒤 선택 유지가 명시된 명령(HF 부분 서식)의 범위를 복원한다. */
export function restoreSelectionAfterRedo(this: InputHandler, cmd: EditCommand | null): void {
  const range = cmd?.selectionAfter?.();
  if (!range) return;
  if ('mode' in range && range.mode === 'headerFooter') {
    this.cursor.selectHeaderFooterRange(range.start, range.end, range.previewPage);
  }
}
