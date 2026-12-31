import { log } from '../core/log.ts';
import { t } from '../i18n/index.ts';
/** input-handler text methods — extracted from InputHandler class */
/* eslint-disable @typescript-eslint/no-explicit-any */

import { fieldInfoAt } from './control-place';
import { CursorState } from './cursor';
import { normalizeTextNewlines } from '../core/text-newlines';
import {
  InsertTextCommand,
  DeleteTextCommand,
  MergeParagraphCommand,
  MergeNextParagraphCommand,
  MergeParagraphInCellCommand,
  MergeNextParagraphInCellCommand,
  InsertTextInHeaderFooterCommand,
  DeleteTextInHeaderFooterCommand,
  MergeParagraphInHeaderFooterCommand,
  InsertTextInFootnoteCommand,
  SnapshotCommand,
  applyCharShapeModsToRange,
  insertTextWithMutationEffects,
  deleteTextWithMutationEffects,
  replaceTextWithMutationEffects,
  canUseLocalBodyTextReplace,
  canUseDeferredCellTextReplace,
  captureStoredLayout,
  captureTextFragment,
  needsStoredLayout,
  cellParaIndexOf,
  IMMEDIATE_TEXT_MUTATION_EFFECTS,
  NO_TEXT_MUTATION_EFFECTS,
  TextMutationEffectAccumulator,
} from './command';
import type { EditCommand, TextMutationEffects } from './command';
import type { DocumentPosition } from '@/core/types';
import { showConfirm } from '@/ui/confirm-dialog';
import { tryConfirmDeleteHyperlink } from './input-handler-hyperlink-delete';
import type { NavigationKeyInput } from './navigation-keymap';
import type { InputHandler } from './input-handler.ts';

/**
 * [#2548] WASM 삭제/조회 count 는 Rust `Paragraph::delete_text_at` 의 char(Unicode
 * scalar) 단위다. JS `String.length`(UTF-16 code unit)를 넘기면 astral 문자(😀 등)에서
 * 실제보다 많이 지워 인접 문자를 잃는다 — [#2337-review] 가 undo/HF/FN 경로에 적용한
 * 계약을 IME 조합 경로에도 맞춘다. [#7489] 조합 뒤 캐럿 오프셋도 같은 scalar 단위다.
 */
function charCount(s: string): number {
  return [...s].length;
}

// Intl.Segmenter 가 없는 브라우저(Firefox 124 이하)에서는 모듈을 깨지 않고 code point 로 센다.
const GRAPHEMES = typeof Intl.Segmenter === 'function' ? new Intl.Segmenter(undefined, { granularity: 'grapheme' }) : null;

/** 문자소(grapheme) 단위로 나눈다 — 이모지·결합 문자열도 한 글자다. */
function graphemes(s: string): string[] {
  return GRAPHEMES ? Array.from(GRAPHEMES.segment(s), (g) => g.segment) : [...s];
}

/**
 * [#7489] 수정(덮어쓰기) 모드에서 `text`가 덮어쓸 캐럿 뒤 글자를 돌려준다. 삽입 모드면 ''.
 *
 * 한컴처럼 입력한 글자 수만큼 같은 문단의 일반 글자만 덮어쓴다. 글자는 입력과 문서 모두 문자소로
 * 센다. 문단 끝, 탭·강제 줄바꿈 같은 제어 문자, 본문의 글자처럼 취급한 개체를 만나면 멈추고
 * 나머지는 삽입한다. 누름틀 안에서는 그 끝을 넘지 않고, 누름틀 밖(빠져나온 끝 포함)에서는 누름틀
 * 글자와 빈 누름틀 앞에서 멈춘다. 빠져나온 누름틀 시작에서는 덮어쓰지 않는다. 양식 모드에서 지울
 * 수 없는 글자도 덮어쓰지 않는다. 머리말/꼬리말·각주는 글자를 읽는 API가 없어 삽입을 유지한다.
 * 조회가 실패해도 삽입한다.
 */
function overwrittenTextAt(this: InputHandler, pos: DocumentPosition, text: string): string {
  if (this.insertMode !== false || !text) return '';
  if (this.cursor.isInHeaderFooter() || this.cursor.isInFootnote()) return '';
  try {
    const limit = graphemes(text).length;
    const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
    let fieldEnd = Infinity; // 누름틀 안이면 그 끝
    if (fi.inField && fi.fieldType === 'clickhere') {
      if (this.isAtExitedFieldStart?.(pos, fi)) return '';
      if (!this.isAtExitedFieldEnd?.(pos, fi)) fieldEnd = fi.endCharIdx ?? 0;
    }
    // 마지막 글자가 잘리지 않게, 한 글자 더 보이거나 문단이 끝날 때까지 넓혀 읽는다.
    let next: string[];
    for (let n = limit + 1; ; n *= 2) {
      const read = this.getTextAt(pos, n);
      next = graphemes(read);
      if (next.length > limit || charCount(read) < n) break;
    }
    const inBody = pos.parentParaIndex === undefined;
    const logicalAt = (offset: number): number =>
      this.wasm.textToLogicalOffset(pos.sectionIndex, pos.paragraphIndex, offset);
    let offset = pos.charOffset;
    let logical = inBody ? logicalAt(offset) : 0;
    let before = fi; // offset 자리의 누름틀 조회
    let covered = '';
    for (const ch of next.slice(0, limit)) {
      if (ch < ' ') break;
      const end = offset + charCount(ch);
      if (end > fieldEnd) break;
      if (fieldEnd === Infinity) {
        // 누름틀 조회는 시작·끝 자리를 모두 안으로 치고 앞선 누름틀을 먼저 돌려준다.
        // 글자 양쪽 자리를 조회해 이 글자에 걸친 누름틀이 있으면 멈춘다. 빈 누름틀은 닿기만 해도
        // 멈춘다 — 글자를 지우면 삽입 자리로 당겨져 친 글자를 값으로 받는다.
        const after = this.wasm.getFieldInfoAt({ ...pos, charOffset: end });
        const blocks = (f: any) =>
          f.inField && (f.startCharIdx === f.endCharIdx || (f.startCharIdx < end && f.endCharIdx > offset));
        if (blocks(before) || blocks(after)) break;
        before = after;
      }
      if (inBody) {
        // 개체는 텍스트에 없고 논리 오프셋만 한 칸 차지한다 — 글자 길이보다 더 뛰면 개체가 끼어 있다.
        const after = logicalAt(end);
        if (after - logical > end - offset) break;
        logical = after;
      }
      covered += ch;
      offset = end;
    }
    if (!covered || !this.canDeleteTextInFormMode?.(pos, offset - pos.charOffset)) return '';
    return covered;
  } catch {
    return '';
  }
}




function tryConfirmRemoveClickHereAtBoundary(
  this: InputHandler,
  pos: DocumentPosition,
  direction: 'backward' | 'forward',
): boolean {
  if (this.isFormMode?.()) return false;
  try {
    const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
    if (!fi.inField || fi.fieldType !== 'clickhere') return false;
    const start = fi.startCharIdx ?? -1;
    const end = fi.endCharIdx ?? -1;
    if (start < 0 || end < 0) return false;

    const atBoundary = direction === 'forward'
      ? pos.charOffset >= end
      : pos.charOffset <= start || (pos.charOffset >= end && this.isAtExitedFieldEnd?.(pos, fi));
    if (!atBoundary) return false;

    return this.confirmRemoveCurrentField?.() ?? true;
  } catch {
    return false;
  }
}

/** IME 조합 종료 후에도 현재 편집 모드의 키보드 처리 경로를 사용한다. */
function processPendingNav(this: InputHandler, nav: NavigationKeyInput): boolean {
  const key = nav.code || nav.key || '';
  // 조합 확정 Enter는 줄바꿈을 추가하지 않는다. 일반 keydown을 재생하지 않으므로
  // 이 경로에서 pagination barrier를 수행한다. 다른 탐색 키의 barrier는 onKeyDown이 맡는다.
  if (key === 'Enter') {
    this.flushDeferredPaginationIfNeeded('before-navigation', false);
    return true;
  }

  // IME의 key='Process'와 조합 플래그를 넘기면 다시 보류된다. 물리 키와 수정자만
  // 재생해 머리말/꼬리말·각주·셀의 커서 소유자, 선택과 화면 이동을 일반 입력과 공유한다.
  let handled = false;
  this.onKeyDown({
    ...nav,
    key,
    code: key,
    isComposing: false,
    keyCode: 0,
    preventDefault() { handled = true; },
  } as KeyboardEvent);
  return handled;
}

function tryDeleteBodyFootnoteAtCursor(
  this: InputHandler,
  pos: DocumentPosition,
  direction: 'backward' | 'forward',
): boolean {
  if (pos.parentParaIndex !== undefined || pos.cellPath || pos.isTextBox) return false;

  try {
    const hit = this.wasm.getFootnoteAtCursor(
      pos.sectionIndex,
      pos.paragraphIndex,
      pos.charOffset,
      direction,
    );
    if (!hit.hit || hit.controlIndex === undefined) return false;

    const sectionIndex = hit.sectionIndex ?? pos.sectionIndex;
    const paragraphIndex = hit.paragraphIndex ?? pos.paragraphIndex;
    const controlIndex = hit.controlIndex;

    void showConfirm(t('ui.footnote.deleteTitle'), t('ui.footnote.deleteConfirm'))
      .then((ok) => {
        if (!ok) {
          this.textarea?.focus();
          return;
        }
        this.executeOperation({
          kind: 'snapshot',
          operationType: 'deleteFootnote',
          operation: (wasm: any) => {
            const result = wasm.deleteFootnote(sectionIndex, paragraphIndex, controlIndex);
            return {
              sectionIndex: result.sectionIndex,
              paragraphIndex: result.paragraphIndex,
              charOffset: result.charOffset,
            };
          },
        });
        this.textarea?.focus();
      })
      .catch(() => {
        this.textarea?.focus();
      });
    return true;
  } catch {
    return false;
  }
}

export function handleBackspace(this: InputHandler, pos: DocumentPosition, inCell: boolean): void {
  if (this.isFormMode?.() && !this.canEditCurrentFormField?.()) return;
  // 머리말/꼬리말 편집 모드
  if (this.cursor.isInHeaderFooter()) {
    const isHeader = this.cursor.headerFooterMode === 'header';
    const hfOff = this.cursor.hfCharOffset;
    const target = {
      sectionIdx: this.cursor.hfSectionIdx, isHeader, applyTo: this.cursor.hfApplyTo,
      previewPage: this.cursor.hfPreviewPage,
    };
    const paraIdx = this.cursor.hfParaIdx;
    if (hfOff > 0) {
      // [Task #2337] 삭제 텍스트를 WASM 반환에서 확보해 역연산(재삽입) 기록. Backspace 이므로
      // undo 후 커서는 hfOff(삭제 전 위치)로 복귀.
      const res = JSON.parse(this.wasm.deleteTextInHeaderFooter(target.sectionIdx, isHeader, target.applyTo, paraIdx, hfOff - 1, 1));
      this.executeOperation({ kind: 'record', command: new DeleteTextInHeaderFooterCommand(target, paraIdx, hfOff - 1, res.deletedText ?? '', hfOff, res.restoreText) });
      this.cursor.setHfCursorPosition(paraIdx, hfOff - 1);
      this.afterEdit();
    } else if (paraIdx > 0) {
      // 문단 시작에서 Backspace → 이전 문단과 병합
      const result = JSON.parse(this.wasm.mergeParagraphInHeaderFooter(target.sectionIdx, isHeader, target.applyTo, paraIdx));
      // Backspace 병합: 병합 전 커서는 (paraIdx, 0).
      this.executeOperation({ kind: 'record', command: new MergeParagraphInHeaderFooterCommand(target, paraIdx, result.hfParaIndex, result.charOffset, paraIdx, 0, result.removedParaMeta) });
      this.cursor.setHfCursorPosition(result.hfParaIndex, result.charOffset);
      this.afterEdit();
    }
    return;
  }

  const { charOffset } = pos;

  if (tryConfirmDeleteHyperlink(this, pos, 'backward')) return;

  // 필드 경계 보호: 필드 시작 위치에서는 Backspace 차단
  try {
    const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
    if (fi.inField && this.isAtExitedFieldStart?.(pos, fi)) {
      // 누름틀 시작 바깥에서는 Backspace가 앞쪽 본문 글자를 지운다.
    } else if (fi.inField && fi.startCharIdx !== undefined && charOffset <= fi.startCharIdx) {
      if (tryConfirmRemoveClickHereAtBoundary.call(this, pos, 'backward')) return;
      return;
    }
    if (fi.inField && this.isAtExitedFieldEnd?.(pos, fi)) {
      if (tryConfirmRemoveClickHereAtBoundary.call(this, pos, 'backward')) return;
    }
  } catch { /* 무시 */ }

  if (inCell) {
    if (charOffset > 0) {
      const deletePos = { ...pos, charOffset: charOffset - 1 };
      this.executeOperation({ kind: 'command', command: new DeleteTextCommand(deletePos, 1, 'backward') });
    } else if (cellParaIndexOf(pos) > 0) {
      // 셀 문단 시작에서 Backspace → 이전 셀 문단과 병합.
      // [#2717] 중첩 셀에서 flat `pos.cellParaIndex` 는 hit-test 가 cellPath[0](최외곽)로 채운
      // 바깥 셀의 문단 인덱스라, 그대로 쓰면 안쪽 셀 2번째 문단에서 병합이 통째로 누락되고
      // (바깥이 0), 안쪽 첫 문단에서는 cellParaIndex:-1 경로로 병합이 실행된다(바깥이 ≥1).
      // 아래 handleDelete(:307 useCellPath) 와 동일하게 안쪽 축으로 판정한다.
      this.executeOperation({ kind: 'command', command: new MergeParagraphInCellCommand(pos) });
    }
  } else {
    const { sectionIndex: sec, paragraphIndex: para } = pos;
    if (tryDeleteBodyFootnoteAtCursor.call(this, pos, 'backward')) return;
    if (charOffset > 0) {
      const deletePos = { ...pos, charOffset: charOffset - 1 };
      this.executeOperation({ kind: 'command', command: new DeleteTextCommand(deletePos, 1, 'backward') });
    } else if (para > 0) {
      // 문단 시작에서 Backspace → 이전 문단과 병합
      this.executeOperation({ kind: 'command', command: new MergeParagraphCommand({ sectionIndex: sec, paragraphIndex: para, charOffset: 0 }) });
    }
  }
}

export function handleDelete(this: InputHandler, pos: DocumentPosition, inCell: boolean): void {
  if (this.isFormMode?.() && !this.canEditCurrentFormField?.()) return;
  // 머리말/꼬리말 편집 모드
  if (this.cursor.isInHeaderFooter()) {
    const isHeader = this.cursor.headerFooterMode === 'header';
    const target = {
      sectionIdx: this.cursor.hfSectionIdx, isHeader, applyTo: this.cursor.hfApplyTo,
      previewPage: this.cursor.hfPreviewPage,
    };
    try {
      const paraIdx = this.cursor.hfParaIdx;
      const info = JSON.parse(this.wasm.getHeaderFooterParaInfo(target.sectionIdx, isHeader, target.applyTo, paraIdx));
      const hfOff = this.cursor.hfCharOffset;
      if (hfOff < info.charCount) {
        // Delete(forward): 커서는 hfOff 유지 → undo 후에도 hfOff.
        const res = JSON.parse(this.wasm.deleteTextInHeaderFooter(target.sectionIdx, isHeader, target.applyTo, paraIdx, hfOff, 1));
        this.executeOperation({ kind: 'record', command: new DeleteTextInHeaderFooterCommand(target, paraIdx, hfOff, res.deletedText ?? '', hfOff, res.restoreText) });
        this.afterEdit();
      } else if (paraIdx + 1 < info.paraCount) {
        // 문단 끝에서 Delete → 다음 문단(paraIdx+1)을 현재 문단으로 병합. 병합 전 커서는 (paraIdx, 끝).
        const result = JSON.parse(this.wasm.mergeParagraphInHeaderFooter(target.sectionIdx, isHeader, target.applyTo, paraIdx + 1));
        this.executeOperation({ kind: 'record', command: new MergeParagraphInHeaderFooterCommand(target, paraIdx + 1, result.hfParaIndex, result.charOffset, result.hfParaIndex, result.charOffset, result.removedParaMeta) });
        this.cursor.setHfCursorPosition(result.hfParaIndex, result.charOffset);
        this.afterEdit();
      }
    } catch { /* ignore */ }
    return;
  }

  if (tryConfirmDeleteHyperlink(this, pos)) return;

  const { charOffset } = pos;

  // 필드 경계 보호: 필드 끝 위치에서는 Delete 차단
  try {
    const fi = fieldInfoAt(this.wasm, pos, this.f11Field);
    if (fi.inField && fi.endCharIdx !== undefined && charOffset >= fi.endCharIdx) {
      if (tryConfirmRemoveClickHereAtBoundary.call(this, pos, 'forward')) return;
      return;
    }
  } catch { /* 무시 */ }

  if (inCell) {
    const sec = pos.sectionIndex;
    const ppi = pos.parentParaIndex!;
    const ci = pos.controlIndex!;
    const cei = pos.cellIndex!;
    const useCellPath = (pos.cellPath?.length ?? 0) > 0;
    const cpi = useCellPath ? pos.cellPath![pos.cellPath!.length - 1].cellParaIndex : pos.cellParaIndex!;
    const pathJson = useCellPath ? JSON.stringify(pos.cellPath) : '';
    const paraLen = useCellPath
      ? this.wasm.getCellParagraphLengthByPath(sec, ppi, pathJson, true)
      : this.wasm.getCellParagraphLength(sec, ppi, ci, cei, cpi, true);
    if (charOffset < paraLen) {
      this.executeOperation({ kind: 'command', command: new DeleteTextCommand(pos, 1, 'forward') });
    } else {
      // 셀 문단 끝에서 Delete → 다음 셀 문단과 병합
      const paraCount = useCellPath
        ? this.wasm.getCellParagraphCountByPath(sec, ppi, pathJson)
        : this.wasm.getCellParagraphCount(sec, ppi, ci, cei);
      if (cpi + 1 < paraCount) {
        this.executeOperation({ kind: 'command', command: new MergeNextParagraphInCellCommand(pos) });
      }
    }
  } else {
    const { sectionIndex: sec, paragraphIndex: para } = pos;
    if (tryDeleteBodyFootnoteAtCursor.call(this, pos, 'forward')) return;
    const paraLen = this.wasm.getParagraphLength(sec, para, true);
    if (charOffset < paraLen) {
      this.executeOperation({ kind: 'command', command: new DeleteTextCommand(pos, 1, 'forward') });
    } else {
      // 문단 끝에서 Delete → 다음 문단과 병합
      const paraCount = this.wasm.getParagraphCount(sec);
      if (para + 1 < paraCount) {
        this.executeOperation({ kind: 'command', command: new MergeNextParagraphCommand(pos) });
      }
    }
  }
}

/** 입력 요소에 비춘 문단을 뺀, 사용자가 새로 넣은 글. */
export function typedText(this: InputHandler): string {
  return this.textMirror ? this.textMirror.typedText() : this.textarea.value;
}

export function setTypedText(this: InputHandler, value: string): void {
  if (this.textMirror) this.textMirror.setTypedText(value);
  else this.textarea.value = value;
}

function clearCellBlockLetterImeFollowup(this: InputHandler): void {
  setTypedText.call(this, '');
  this.isComposing = false;
  this.compositionAnchor = null;
  this.compositionLength = 0;
  this.compositionBodyLogical = false;
  this._lastCompositionText = '';
  this._lastComposedText = '';
  this._earlyCommittedComposition = null;
  this.caret.hideComposition();
  this.resetRawTextMutationEffects();
}

export function onCompositionStart(this: InputHandler): void {
  this.compositionBodyLogical = false;
  if (this._cellBlockLetterImeGuard?.consume('compositionstart')) {
    clearCellBlockLetterImeFollowup.call(this);
    return;
  }

  this._pendingEarlyCompositionEnd = false;
  this._earlyCommittedComposition = null;
  this._lastComposedText = '';
  this.resetRawTextMutationEffects();
  this.headerFooterSelectionComposition = false;
  // [#7489] null = 첫 조합 글자가 들어올 때 덮어쓸 글자를 정한다. 선택을 지웠으면 덮어쓰지 않는다.
  this._compositionCovered = this.cursor.hasSelection() ? '' : null;
  // 선택 영역이 있으면 삭제 후 조합 시작
  if (
    this.cursor.isInHeaderFooter()
    && this.getNonEmptyHeaderFooterSelection()
  ) {
    if (!this.beginHeaderFooterSelectionComposition()) {
      setTypedText.call(this, '');
      return;
    }
  } else if (!this.cursor.isInHeaderFooter() && this.cursor.hasSelection()) {
    if (!this.canDeleteSelectionInFormMode?.()) {
      setTypedText.call(this, '');
      return;
    }
    this.deleteSelection();
  }
  let basePos = this.cursor.isInHeaderFooter()
    ? { ...this.cursor.getPosition(), charOffset: this.cursor.hfCharOffset }
    : this.cursor.isInFootnote()
      ? { ...this.cursor.getPosition(), charOffset: this.cursor.fnCharOffset }
      : this.cursor.getPosition();
  if (!this.cursor.isInHeaderFooter() && !this.cursor.isInFootnote()) {
    basePos = this.prepareClickHereInputPosition?.() ?? basePos;
  }
  if (!this.canInsertTextInFormMode?.(basePos)) {
    setTypedText.call(this, '');
    this.isComposing = false;
    this.compositionAnchor = null;
    this.compositionLength = 0;
    return;
  }

  this.isComposing = true;
  this._lastComposedText = '';
  this._earlyCommittedComposition = null;
  this.compositionAreaTextStart = null;
  this.compositionBodyLogical = !this.cursor.isInHeaderFooter()
    && !this.cursor.isInFootnote()
    && basePos.parentParaIndex === undefined
    && !basePos.isTextBox
    && basePos.charOffset > this.wasm.getParagraphLength(basePos.sectionIndex, basePos.paragraphIndex)
    && basePos.charOffset >= this.wasm.getLogicalLength(basePos.sectionIndex, basePos.paragraphIndex);
  if (this.compositionBodyLogical) this._lastCompositionText = '';
  if (this.cursor.isInHeaderFooter()) {
    // 머리말/꼬리말 모드에서는 hfCharOffset을 anchor의 charOffset으로 사용
    this.compositionAnchor = basePos;
  } else if (this.cursor.isInFootnote()) {
    // 각주 모드에서는 fnCharOffset을 anchor의 charOffset으로 사용
    this.compositionAnchor = basePos;
  } else {
    this.compositionAnchor = basePos;
  }
  this.compositionLength = 0;
}

// #10395: 입력창에 중성만 남은 경우에도 같은 조합의 이벤트에는 완성 음절이
// 들어올 수 있다. 이전 키로 초성을 추측하거나 다른 모음을 덮어쓰지 않는다.
export function hangulCompositionText(value: string, data?: string | null): string {
  if (value.length !== 1 || data?.length !== 1 || value === data) return value;
  const syllable = data.charCodeAt(0) - 0xac00;
  if (syllable < 0 || syllable >= 19 * 21 * 28) return value;
  // 호환 자모 ㅏ(U+314F)부터 ㅣ까지의 순서는 완성형의 중성 순서와 같다.
  return value.charCodeAt(0) === 0x314f + Math.floor(syllable / 28) % 21 ? data : value;
}

function stillAtComposition(ih: any, anchor: DocumentPosition, length: number, text: string): boolean {
  const pos = ih.cursor.getPosition();
  // 셀 간 comparePositions는 구역 안에서의 경로를 비교한다.
  return pos.sectionIndex === anchor.sectionIndex
    && CursorState.comparePositions(pos, { ...anchor, charOffset: anchor.charOffset + length }) === 0
    && ih.getTextAt(anchor, length) === text;
}

export function onCompositionEnd(this: InputHandler, event?: CompositionEvent): InsertTextCommand | undefined {
  if (this._cellBlockLetterImeGuard?.consume('compositionend', event?.data || typedText.call(this))) {
    clearCellBlockLetterImeFollowup.call(this);
    return;
  }
  // 단축키(Ctrl+Space/Alt+Space/Ctrl+Z/Chord 등)가 finalizeCompositionBeforeCommand로 조합을 먼저 확정한 뒤
  // 뒤따르는 브라우저 native compositionend는 _lastComposedText 유령 input 중복 가드를 유지한다.
  //   1) _pendingEarlyCompositionEnd가 켜져 있으면 완성 문자열(하→한, ㅎ→하, ㅏ→하 등 모두 포함)을
  //      승격 가능 여부·blur 여부·중간 커맨드 여부와 무관하게 _lastComposedText로 동기화해 유령 input을 1회 차단한다.
  //   2) [#10395] 이력·편집 문맥이 일치할 때만 원래 anchor에 직접 승격하고 예약 서식(#4162/#8146)과
  //      후속 덮어쓰기 조각(#7489)·스냅샷(미주·각주·감추기 등)을 원자적으로 함께 갱신한다.
  if (!this.isComposing && !this.compositionAnchor && this.compositionLength === 0) {
    const pendingEarlyEnd = this._pendingEarlyCompositionEnd === true;
    const early = this._earlyCommittedComposition;
    this._pendingEarlyCompositionEnd = false;
    this._earlyCommittedComposition = null;
    const nativeFinal = event?.data || typedText.call(this) || '';
    if (pendingEarlyEnd && nativeFinal) {
      this._lastComposedText = nativeFinal;
    }
    if (early && event?.data && this.active && !this._isIOS) {
      const upgraded = hangulCompositionText(early.text, event.data);
      if (upgraded !== early.text) {
        this._lastComposedText = upgraded;
        const expectedTop = early.followupCommand ?? early.command;
        const historyMatches = Boolean(expectedTop)
          && (!this.history?.peekUndoTop || this.history.peekUndoTop() === expectedTop);
        const isSnapshotFollowup = early.followupCommand instanceof SnapshotCommand;
        // isSnapshotFollowup 가드로 non-null·SnapshotCommand 확정(변수 경유라 TS 내로잉 불가).
        const allowNoteSnapshotUpgrade = isSnapshotFollowup
          && ((early.followupCommand as SnapshotCommand).type === 'snapshot:insertEndnote'
            || (early.followupCommand as SnapshotCommand).type === 'snapshot:insertFootnote');
        const isInsertFollowup = early.followupCommand instanceof InsertTextCommand;
        const supportedFollowup = early.followupCommand === null
          || isSnapshotFollowup
          || isInsertFollowup;
        const curPos = this.cursor?.getPosition?.();
        const inSameEditingMode = !this.cursor?.isInHeaderFooter?.()
          && !this.cursor?.isInFootnote?.();
        const sameOwner = !curPos || (
          curPos.sectionIndex === early.anchor.sectionIndex
          && curPos.paragraphIndex === early.anchor.paragraphIndex
          && curPos.parentParaIndex === early.anchor.parentParaIndex
          && curPos.controlIndex === early.anchor.controlIndex
          && curPos.cellIndex === early.anchor.cellIndex
          && curPos.cellParaIndex === early.anchor.cellParaIndex
        );
        const modeOk = allowNoteSnapshotUpgrade ? true : (inSameEditingMode && sameOwner);
        if (early.allowUpgrade
          && supportedFollowup
          && historyMatches
          && modeOk
          && (canUseLocalBodyTextReplace(early.anchor, 1, upgraded) || canUseDeferredCellTextReplace(early.anchor, 1, upgraded))
          && (this.canDeleteTextInFormMode ? this.canDeleteTextInFormMode(early.anchor, 1) : true)
          && this.getTextAt(early.anchor, 1) === early.text) {
          const applyDirectUpgrade = (): TextMutationEffects => {
            const eff = replaceTextWithMutationEffects(this.wasm, early.anchor, 1, upgraded);
            this.rawTextMutationEffects?.add?.(eff);
            if (early.charFormat) {
              applyCharShapeModsToRange(
                this.wasm,
                early.anchor,
                early.anchor.charOffset,
                early.anchor.charOffset + 1,
                early.charFormat,
              );
            }
            return eff;
          };
          this.resetRawTextMutationEffects();
          let upgradedOk = false;
          let boundaryHandled = false;
          if (isSnapshotFollowup) {
            const snapEffects = (early.followupCommand as SnapshotCommand).refreshBeforeForPriorUpgrade(
              this.wasm,
              applyDirectUpgrade,
              () => this.getTextAt(early.anchor, 1) === early.text,
            );
            this.history?.reconcileSnapshotBudget?.(this.wasm);
            if (snapEffects !== null) {
              upgradedOk = true;
              const normalizedEffects = early.charFormat && snapEffects.affectedPageIndex !== undefined && !snapEffects.documentPaginationPending
                ? IMMEDIATE_TEXT_MUTATION_EFFECTS
                : early.charFormat
                  ? { ...snapEffects, affectedPageIndex: undefined, bodyParagraph: undefined, focusedCursorGeometry: undefined }
                  : snapEffects;
              boundaryHandled = this.prepareTextMutationBeforeCursor?.(normalizedEffects) ?? false;
            }
          } else if (isInsertFollowup && (early.followupCommand as InsertTextCommand).hasDeleteFragments()) {
            const fragEffects = (early.followupCommand as InsertTextCommand).refreshFragmentForPriorUpgrade(
              this.wasm,
              applyDirectUpgrade,
            );
            this.history?.reconcileSnapshotBudget?.(this.wasm);
            if (fragEffects !== null) {
              upgradedOk = true;
              boundaryHandled = this.prepareTextMutationBeforeCursor?.(fragEffects) ?? false;
            }
          } else {
            applyDirectUpgrade();
            boundaryHandled = this.consumeRawTextMutationBeforeCursor?.(Boolean(early.charFormat)) ?? false;
            upgradedOk = true;
          }
          if (upgradedOk) {
            early.command?.upgradeComposedCharAt?.(early.anchor, early.text, upgraded);
            this.afterEdit(!boundaryHandled);
          }
        }
      }
    }
    setTypedText.call(this, '');
    return;
  }

  const anchor = this.compositionAnchor;
  // 확정 이벤트에만 음절이 있으면 이력 기록 전에 기존 조합 범위를 한 번 교체한다.
  if (anchor && this.active && this.isComposing && !this._isIOS && this.compositionLength === 1 && event?.data) {
    const last = this._lastCompositionText;
    const committed = hangulCompositionText(last, event.data);
    if (committed !== last && !anchor.isTextBox && !this.compositionBodyLogical && !this.cursor.hasSelection()
      && !this.cursor.isInHeaderFooter() && !this.cursor.isInFootnote()
      && (canUseLocalBodyTextReplace(anchor, 1, committed) || canUseDeferredCellTextReplace(anchor, 1, committed))
      && this.canDeleteTextInFormMode?.(anchor, 1)
      && stillAtComposition(this, anchor, 1, last)) {
      onInput.call(this, undefined, committed);
    }
  }
  const areaStart = this.compositionAreaTextStart ?? anchor?.charOffset;
  this.compositionAreaTextStart = null;
  const finalLength = this.compositionLength;
  const bodyLogical = this.compositionBodyLogical;
  const headerFooterSelectionComposition = this.headerFooterSelectionComposition === true;
  const covered: string = this._compositionCovered || '';
  const fragmentId: number | null = this._compositionFragment;
  this._compositionCovered = '';
  this._compositionFragment = null;

  this.isComposing = false;
  this.compositionAnchor = null;
  this.compositionLength = 0;
  this.compositionBodyLogical = false;
  setTypedText.call(this, '');
  this.caret.hideComposition();
  this.updateCaret();
  this.resetRawTextMutationEffects();

  // [#7489] 조합이 글자 없이 끝나면(취소) 덮었던 글자를 범위·글자 모양·줄 배치까지 되살린다.
  // 기록할 편집은 없다.
  if (anchor && finalLength === 0 && (covered || fragmentId !== null)) {
    if (fragmentId !== null) {
      // 되돌리기(handleUndo)와 같은 순서로 지연 조판을 먼저 끝내고 문단을 되돌린다.
      this.flushDeferredPaginationIfNeeded('before-undo', false);
      this.wasm.restoreDeleteFragment(fragmentId);
      this.prepareTextMutationBeforeCursor(IMMEDIATE_TEXT_MUTATION_EFFECTS);
    } else {
      this.insertTextAtRaw(anchor, covered);
      this.consumeRawTextMutationBeforeCursor();
    }
    this.afterEdit();
  }

  // 더블 자음 분리 방지: compositionEnd 시점에 조합 완료된 텍스트 기억
  // 직후 유령 input 이벤트에서 동일 텍스트가 오면 무시
  this._lastComposedText = (finalLength > 0 && this._lastCompositionText) ? this._lastCompositionText : '';

  // 조합 중 WASM 직접 호출로 이미 문서에 삽입된 텍스트를
  // Command로 기록하여 Undo 가능하게 한다.
  // [Task #2337] 머리말/꼬리말·각주 모드도 이제 기록한다(본문 스냅샷 undo 의 무언 파괴 차단).
  let recordedBodyCommand: InsertTextCommand | undefined;
  if (anchor && finalLength > 0 && !headerFooterSelectionComposition) {
    if (this.cursor.isInHeaderFooter()) {
      // HF 는 신뢰할 텍스트 read 가 없어 getTextAt(본문 리더)을 쓸 수 없으므로 조합 텍스트
      // (_lastCompositionText)를 그대로 기록한다. anchor.charOffset = 조합 시작 오프셋,
      // hfParaIdx 는 조합 중 불변.
      const composed = this._lastCompositionText || '';
      if (composed) {
        const target = {
          sectionIdx: this.cursor.hfSectionIdx,
          isHeader: this.cursor.headerFooterMode === 'header',
          applyTo: this.cursor.hfApplyTo,
          previewPage: this.cursor.hfPreviewPage,
        };
        this.executeOperation({ kind: 'record', command: new InsertTextInHeaderFooterCommand(target, this.cursor.hfParaIdx, anchor.charOffset, composed, areaStart) });
      }
    } else if (this.cursor.isInFootnote()) {
      const composed = this._lastCompositionText || '';
      if (composed) {
        const target = {
          sectionIdx: this.cursor.fnSectionIdx, paraIdx: this.cursor.fnParaIdx, controlIdx: this.cursor.fnControlIdx,
          footnoteIndex: this.cursor.fnFootnoteIndex, pageNum: this.cursor.fnPageNum,
        };
        this.executeOperation({ kind: 'record', command: new InsertTextInFootnoteCommand(target, this.cursor.fnInnerParaIdx, anchor.charOffset, composed, areaStart) });
      }
    } else {
      const textAnchor = bodyLogical ? {
        ...anchor,
        charOffset: this.wasm.logicalToTextOffset(anchor.sectionIndex, anchor.paragraphIndex, anchor.charOffset),
      } : anchor;
      const insertedText = this.getTextAt(textAnchor, finalLength);
      const recorded = insertedText && (!bodyLogical
        || (insertedText === this._lastCompositionText && charCount(insertedText) === finalLength));
      if (recorded) {
        // execute() 없이 히스토리에만 기록 (텍스트는 이미 문서에 있음). 덮어쓴 글자와 덮기 전
        // 문단 조각도 함께 기록해 한 번의 되돌리기로 되살린다.
        recordedBodyCommand = new InsertTextCommand(
          anchor, insertedText, undefined, this.getPendingCharShape?.(),
          covered, fragmentId === null ? [] : [fragmentId], bodyLogical,
        );
        if (fragmentId !== null && !covered && !bodyLogical) recordedBodyCommand.markLayoutFragment(this.wasm);
        this.executeOperation({
          kind: 'record',
          command: recordedBodyCommand,
        });
      } else {
        if (bodyLogical) this._lastComposedText = '';
        if (fragmentId !== null) this.wasm.discardDeleteFragment(fragmentId);
      }
    }
  }
  if (headerFooterSelectionComposition) {
    this.finishHeaderFooterSelectionComposition();
  }

  // 조합 종료 후 대기 중인 탐색 키 처리 (IME 조합 중 방향키 등)
  if (this._pendingNavAfterIME) {
    const nav = this._pendingNavAfterIME;
    this._pendingNavAfterIME = null;
    if (processPendingNav.call(this, nav)) {
      this._imeNavigationGuard?.markReplayed();
    } else {
      // 재생이 소비하지 않은 키(HF/FN Tab 등)는 native keydown의 기본 동작을 허용한다.
      this._imeNavigationGuard?.reset();
    }
  }
  return recordedBodyCommand;
}

export function getTextAt(this: InputHandler, pos: DocumentPosition, count: number): string {
  try {
    if ((pos.cellPath?.length ?? 0) > 0 && pos.parentParaIndex !== undefined) {
      return this.wasm.getTextInCellByPath(pos.sectionIndex, pos.parentParaIndex, JSON.stringify(pos.cellPath), pos.charOffset, count);
    } else if (pos.parentParaIndex !== undefined) {
      return this.wasm.getTextInCell(pos.sectionIndex, pos.parentParaIndex, pos.controlIndex!, pos.cellIndex!, pos.cellParaIndex!, pos.charOffset, count);
    } else {
      return this.wasm.getTextRange(pos.sectionIndex, pos.paragraphIndex, pos.charOffset, count);
    }
  } catch {
    return '';
  }
}

/** iOS WebKit은 조합 이벤트 대신 마지막 문자소를 지우고 다시 넣는다. */
function iosInsertCommand(this: InputHandler, anchor: DocumentPosition, text: string, requestedOffset = anchor.charOffset): EditCommand {
  if (this.cursor.isInHeaderFooter()) {
    const target = {
      sectionIdx: this.cursor.hfSectionIdx, isHeader: this.cursor.headerFooterMode === 'header',
      applyTo: this.cursor.hfApplyTo, previewPage: this.cursor.hfPreviewPage,
    };
    return new InsertTextInHeaderFooterCommand(target, this.cursor.hfParaIdx, requestedOffset, text, anchor.charOffset);
  }
  if (this.cursor.isInFootnote()) {
    const target = {
      sectionIdx: this.cursor.fnSectionIdx, paraIdx: this.cursor.fnParaIdx, controlIdx: this.cursor.fnControlIdx,
      footnoteIndex: this.cursor.fnFootnoteIndex, pageNum: this.cursor.fnPageNum,
    };
    return new InsertTextInFootnoteCommand(target, this.cursor.fnInnerParaIdx, requestedOffset, text, anchor.charOffset);
  }
  return new InsertTextCommand(anchor, text);
}

/** 마지막 조합을 기록하고 WebKit 입력 버퍼를 새 편집 위치와 분리한다. */
export function finishIOSInput(this: InputHandler): void {
  const anchor = this._iosAnchor;
  if (!anchor) return;
  const text = this._iosPrevText;
  const requestedOffset = this._iosRequestedOffset;
  this._iosAnchor = null;
  this._iosRequestedOffset = undefined;
  this._iosLength = 0;
  this._iosPrevText = '';
  this._iosCommittedText = '';
  this._iosBeforePageIndex = undefined;
  this._iosRequiresFullRefresh = false;
  setTypedText.call(this, '');
  if (text) this.executeOperation({ kind: 'record', command: iosInsertCommand.call(this, anchor, text, requestedOffset) });
}

/** 브라우저가 이미 확정한 앞 문자열까지 바꾼 경우에는 새 편집으로 기록한다. */
function applyIOSBufferCorrection(this: InputHandler, value: string): void {
  const before = [...(this._iosCommittedText + this._iosPrevText)];
  const after = [...value];
  let common = 0;
  while (common < before.length && common < after.length && before[common] === after[common]) common++;
  // any 시절 의미 보존: _iosAnchor 미설정 호출이면 즉시 TypeError였다.
  const anchor = {
    ...this._iosAnchor!,
    charOffset: this._iosAnchor!.charOffset - charCount(this._iosCommittedText) + common,
  };
  const removed = before.slice(common).join('');
  const inserted = after.slice(common).join('');
  const context = iosInsertCommand.call(this, { ...anchor, charOffset: anchor.charOffset + charCount(removed) }, '').editContext?.();
  finishIOSInput.call(this);
  if (!this.canInsertTextInFormMode?.(anchor)
    || (removed && !this.canDeleteTextInFormMode?.(anchor, charCount(removed)))) return;
  if (!context) {
    const command = new InsertTextCommand(anchor, inserted, undefined, undefined, removed);
    this.executeOperation({ kind: 'command', command });
    return;
  }
  const newOffset = anchor.charOffset + charCount(inserted);
  this.executeOperation({
    kind: 'snapshot', operationType: 'iosTextCorrection', editContext: context,
    editContextAfter: { ...context, charOffset: newOffset },
    operation: () => {
      this.replaceTextAtRaw(anchor, charCount(removed), inserted);
      return this.cursor.getPosition();
    },
  });
}

export function onInput(this: InputHandler, e?: InputEvent, committed?: string): boolean {
  if (!this.active) return false;

  if (this._cellBlockLetterImeGuard?.consume('input', typedText.call(this))) {
    e?.preventDefault();
    clearCellBlockLetterImeFollowup.call(this);
    return false;
  }

  const value = normalizeTextNewlines(typedText.call(this));
  const text = committed ?? (this.isComposing && this.compositionAnchor && !this._isIOS
    && e?.inputType === 'insertCompositionText' ? hangulCompositionText(value, e.data) : value);

  // IME 조합 중: 이전 조합 텍스트 삭제 → 현재 조합 텍스트 삽입 (실시간 렌더링)
  // Undo 스택에는 기록하지 않음 (compositionend에서 한 번에 기록)
  if (this.isComposing && this.compositionAnchor) {
    let anchor = this.compositionAnchor;
    const beforePageIndex = this.cursor.getRect()?.pageIndex;
    if (!this.canInsertTextInFormMode?.(anchor)) {
      setTypedText.call(this, '');
      return false;
    }
    // Chrome은 확정 직전 같은 조합 문자열을 input으로 다시 보낸다. 문서와 캐럿이
    // 실제로 그 범위를 가리키면 compositionend에서 이력만 기록하면 된다.
    const length = this.compositionLength;
    if (length > 0 && text && text === this._lastCompositionText
      && !this.compositionBodyLogical && !anchor.isTextBox
      && (anchor.parentParaIndex === undefined || (this.insertMode && !this.pendingCharShape && !this._isIOS))
      && !this.cursor.isInHeaderFooter() && !this.cursor.isInFootnote()
      && !this.getPendingCharShape?.() && !this.cursor.hasSelection()
      && stillAtComposition(this, anchor, length, text)) {
      return false;
    }
    this.resetRawTextMutationEffects();

    // [#7489] 수정 모드: 음절마다 첫 조합 글자가 캐럿 뒤 글자 하나를 덮는다. 그 글자를 조합
    // 길이에 더해 두면 아래 replace 한 번으로 함께 지워진다.
    const covering = this._compositionCovered === null && text;
    if (covering) {
      this._compositionCovered = overwrittenTextAt.call(this, anchor, text);
      if (this._compositionCovered) {
        this._compositionFragment = captureTextFragment(this.wasm, anchor);
        // 앵커가 누름틀 밖인지 편집기의 빠져나온 끝 상태로 지금 정한다(빠져나온 시작에서는 덮지 않는다).
        // 누름틀 조회는 끝 위치도 안으로 치고, 그 상태는 첫 갱신 뒤 캐럿이 다음 누름틀에 들어가면 지워진다.
        const fi = fieldInfoAt(this.wasm, anchor, this.f11Field);
        this._compositionOutsideField = !fi.inField || this.isAtExitedFieldEnd?.(anchor, fi);
      }
      this.compositionLength += charCount(this._compositionCovered);
    }
    // 조합은 명령을 거치지 않고 문서를 바꾸므로, 저장된 줄 배치도 음절의 첫 갱신 전에 남긴다.
    if (text && this.compositionLength === 0 && this._compositionFragment === null && !this.compositionBodyLogical
      && !this.cursor.isInHeaderFooter() && !this.cursor.isInFootnote()
      && needsStoredLayout(anchor, this.history?.peekUndoTop?.() ?? null)) {
      this._compositionFragment = captureStoredLayout(this.wasm, anchor);
    }
    // [#7489] 덮은 글자 뒤 캐럿이 누름틀 시작에 서면 그 누름틀이 활성화된다. 앵커가 누름틀 밖이면
    // replace 전마다 해제해, 지웠다 다시 넣는 조합 글자가 누름틀 안으로 끌려가지 않게 한다.
    if (this._compositionCovered && this._compositionOutsideField) this.wasm.clearActiveField();
    try {
      this.replaceTextAtRaw(anchor, this.compositionLength, text);
    } catch (err) {
      // 이미 입력한 모음의 확정 보정만 실패했다. 현재 캐럿에 다시 넣으면 두 글자가 된다.
      if (committed !== undefined) return false;
      if (this.compositionBodyLogical) {
        // 이 경로는 조각을 복구했으므로 같은 앵커에서 다음 조합 갱신을 받는다.
        log.warn('[InputHandler] 개체 뒤 조합 갱신 실패 — 이전 입력 유지:', err);
        setTypedText.call(this, this._lastCompositionText || '');
        this.prepareTextMutationBeforeCursor(IMMEDIATE_TEXT_MUTATION_EFFECTS);
        this.afterEdit();
        return false;
      }
      // wasm 의 deferred replace 범위 가드가 거부하면(외부 변이로 앵커·길이가 낡은
      // 경합) 여기서 던진 채 두면 onInput 전체가 죽어 조합 추적이 낡은 값으로
      // wedge 된다. 조합을 현재 캐럿에 재정박하고 이번 조합 텍스트를 새로 삽입해
      // 입력 스트림을 잇는다 — 실패분은 다음 캐럿 이동에서 자연 동기화된다.
      log.warn('[InputHandler] 조합 replace 거부 — 현재 캐럿에 재정박:', err);
      // 머리말/꼬리말·각주 모드에서는 cursor.getPosition()이 진입 전 본문 위치로
      // 고정돼 있고 실제 오프셋은 hfCharOffset/fnCharOffset에 있다(onCompositionStart와
      // 동일 규약). 이 override 없이 그대로 쓰면 insertTextAtRaw/deleteTextAt이 정확한
      // hfParaIdx/hfSectionIdx에 엉뚱한 본문 charOffset을 실어 보낸다.
      anchor = this.cursor.isInHeaderFooter()
        ? { ...this.cursor.getPosition(), charOffset: this.cursor.hfCharOffset }
        : this.cursor.isInFootnote()
          ? { ...this.cursor.getPosition(), charOffset: this.cursor.fnCharOffset }
          : { ...this.cursor.getPosition() };
      this.compositionAnchor = anchor;
      this.compositionLength = 0;
      // 거부된 replace는 이번에 덮으려던 글자도 지우지 않았다. 덮은 글자 없이 줄 배치만 담은 조각은
      // 옮기기 전 문단의 것이라 새 앵커를 되돌릴 수 없다.
      if (covering) this._compositionCovered = '';
      if (!this._compositionCovered) {
        if (this._compositionFragment != null) this.wasm.discardDeleteFragment(this._compositionFragment);
        this._compositionFragment = null;
      }
      try {
        this.replaceTextAtRaw(anchor, 0, text);
      } catch (err2) {
        log.warn('[InputHandler] 조합 재정박 삽입 실패 — 이번 업데이트 무시:', err2);
        setTypedText.call(this, '');
        return false;
      }
    }
    // 다음 조합 업데이트의 삭제 count는 scalar 단위다.
    this.compositionLength = charCount(text);
    if (text) this._lastCompositionText = text;
    // [#4162] 캐럿 대기 서식이 있으면 이번 조합 텍스트 전체(매 갱신마다 새로 깔린 range)에
    // 적용한다. Command 를 거치지 않는 raw 삽입이라 InsertTextCommand 의 서식 적용을 못 탄다.
    const characterFormatApplied = this.applyPendingCharShapeToRange?.(anchor, charCount(text));

    // cursor.moveTo() 내부의 exact lookup 전에 deferred mutation을 등록하고,
    // 실제 cell-flow 경계에서만 동기 flush한다.
    const boundaryHandled = this.consumeRawTextMutationBeforeCursor(characterFormatApplied);
    const newOffset = (this.compositionAreaTextStart ?? anchor.charOffset) + charCount(text);
    if (this.cursor.isInHeaderFooter()) {
      this.cursor.setHfCursorPosition(this.cursor.hfParaIdx, newOffset);
    } else if (this.cursor.isInFootnote()) {
      this.cursor.setFnCursorPosition(this.cursor.fnInnerParaIdx, newOffset);
    } else {
      this.cursor.moveTo({ ...anchor, charOffset: newOffset });
    }

    const afterPos = this.cursor.getPosition();
    const afterPageIndex = this.cursor.getRect()?.pageIndex;
    this.afterTextInputEdit(anchor, afterPos, {
      insertedText: text,
      beforePageIndex,
      afterPageIndex,
    }, boundaryHandled);
    return true;
  }

  // iOS 폴백: Safari의 한국어 키보드는 조합 이벤트 없이 deleteContentBackward와
  // insertText를 연속 발생시킨다. 실제 입력에서 받침 이동은 마지막 문자소를
  // 두 문자소로 바꾼다. 확정 앞부분과 마지막 조합만 분리해 역연산으로 기록한다.
  if (this._isIOS && !this.isComposing) {
    if (committed === undefined) {
      // contentEditable의 줄 끝 공백은 다음 입력까지 NBSP로 표현된다.
      const value = normalizeTextNewlines(typedText.call(this)).replace(/\u00a0/g, ' ');
      if (!this._iosAnchor) {
        if (!value) return false;
        this._iosRequiresFullRefresh = false;
        this._iosBeforePageIndex = this.cursor.getRect()?.pageIndex;
        if (this.cursor.isInHeaderFooter()) {
          this._iosAnchor = { ...this.cursor.getPosition(), charOffset: this.cursor.hfCharOffset };
        } else if (this.cursor.isInFootnote()) {
          this._iosAnchor = { ...this.cursor.getPosition(), charOffset: this.cursor.fnCharOffset };
        } else {
          this._iosAnchor = this.prepareClickHereInputPosition?.() ?? this.cursor.getPosition();
        }
        this._iosRequestedOffset = this._iosAnchor.charOffset;
        this._iosLength = 0;
        this._iosCommittedText = '';
      }
      if (!value.startsWith(this._iosCommittedText)) {
        applyIOSBufferCorrection.call(this, value);
        return true;
      }
      const text = value.slice(this._iosCommittedText.length);
      if (!this.canInsertTextInFormMode?.(this._iosAnchor)
        || (this._iosLength > 0 && !this.canDeleteTextInFormMode?.(this._iosAnchor, this._iosLength))) {
        finishIOSInput.call(this);
        return false;
      }
      if (text === this._iosPrevText) return false;
      this.resetRawTextMutationEffects();

      this.replaceTextAtRaw(this._iosAnchor, this._iosLength, text);
      this._iosLength = charCount(text);
      this._iosPrevText = text;

      const boundaryHandled = this.consumeRawTextMutationBeforeCursor();
      this._iosRequiresFullRefresh = this._iosRequiresFullRefresh || boundaryHandled;

      const iosAnchor = this._iosAnchor;
      const newOffset = iosAnchor.charOffset + this._iosLength;
      if (this.cursor.isInHeaderFooter()) {
        this.cursor.setHfCursorPosition(this.cursor.hfParaIdx, newOffset);
      } else if (this.cursor.isInFootnote()) {
        this.cursor.setFnCursorPosition(this.cursor.fnInnerParaIdx, newOffset);
      } else {
        this.cursor.moveTo({ ...iosAnchor, charOffset: newOffset });
      }

      // 한 키 입력이 새 음절을 시작하면 앞 문자소는 확정된다. 중간 삭제 이벤트가
      // 빈 suffix를 내보낼 때에는 기록하지 않고 뒤따르는 삽입을 기다린다.
      const units = graphemes(text);
      if (units.length > 1) {
        const stable = units.slice(0, -1).join('');
        this._iosCommittedText += stable;
        this._iosAnchor = { ...iosAnchor, charOffset: iosAnchor.charOffset + charCount(stable) };
        this._iosPrevText = units[units.length - 1];
        this._iosLength = charCount(this._iosPrevText);
        const requestedOffset = this._iosRequestedOffset;
        this._iosRequestedOffset = undefined;
        this.executeOperation({ kind: 'record', command: iosInsertCommand.call(this, iosAnchor, stable, requestedOffset) });
      }

      const iosAfterPos = this.cursor.getPosition();
      const beforePageIndex = this._iosBeforePageIndex;
      const afterPageIndex = this.cursor.getRect()?.pageIndex;
      const requiresFullRefresh = this._iosRequiresFullRefresh;
      this._iosRequiresFullRefresh = false;
      this.afterTextInputEdit(iosAnchor, iosAfterPos, {
        insertedText: text,
        beforePageIndex,
        afterPageIndex,
      }, requiresFullRefresh);
      this.textarea.focus();
      return true;
    }
  }

  // 일반 입력 (비조합) → Command로 실행
  if (!text) return false;

  // 더블 자음 분리 방지: compositionEnd 직후 유령 input 이벤트 감지
  // 각주/머리말꼬리말 모드 및 단축키 조합 확정 직후 동일 텍스트가 오면 무시
  if (committed === undefined) {
    // 조기 확정 뒤 브라우저 native compositionend가 아직 도착하기 전에 재전달되는
    // 조합 미리보기 input(isComposing=true / insertCompositionText)은 대기 중인
    // compositionend 가드(_pendingEarlyCompositionEnd / _earlyCommittedComposition)를
    // 유지한 채 소비한다.
    if (this._pendingEarlyCompositionEnd
      && (e?.isComposing === true || e?.inputType === 'insertCompositionText')) {
      setTypedText.call(this, '');
      return false;
    }
    if (this._lastComposedText && text === this._lastComposedText) {
      this._lastComposedText = '';
      if (!this._pendingEarlyCompositionEnd) {
        this._earlyCommittedComposition = null;
      }
      setTypedText.call(this, '');
      return false;
    }
    this._lastComposedText = '';
    this._pendingEarlyCompositionEnd = false;
    this._earlyCommittedComposition = null;
  }
  setTypedText.call(this, '');

  // 머리말/꼬리말 편집 모드
  if (this.cursor.isInHeaderFooter()) {
    const isHeader = this.cursor.headerFooterMode === 'header';
    try {
      if (this.getNonEmptyHeaderFooterSelection()) {
        this.replaceHeaderFooterSelection(text, {
          operationType: 'replaceSelectionInHeaderFooter',
        });
        return true;
      }
      const target = {
        sectionIdx: this.cursor.hfSectionIdx, isHeader, applyTo: this.cursor.hfApplyTo,
        previewPage: this.cursor.hfPreviewPage,
      };
      const paraIdx = this.cursor.hfParaIdx;
      const charOffset = this.cursor.hfCharOffset;
      const result = JSON.parse(this.wasm.insertTextInHeaderFooter(target.sectionIdx, isHeader, target.applyTo, paraIdx, charOffset, text));
      const insertedAt = result.charOffset - charCount(text);
      // [Task #2337] 히스토리 기록 → 본문 스냅샷 undo 가 이 편집을 무언 파괴하지 않게 한다.
      this.executeOperation({ kind: 'record', command: new InsertTextInHeaderFooterCommand(target, paraIdx, charOffset, text, insertedAt) });
      this.cursor.setHfCursorPosition(paraIdx, result.charOffset);
      this.afterEdit();
      return true;
    } catch (err) {
      log.error('[HF-input] insertTextInHeaderFooter 실패:', err);
      return false;
    }
  }

  // 각주 편집 모드
  if (this.cursor.isInFootnote()) {
    return insertFootnoteText.call(this, text);
  }

  // 누름틀 정규화는 선택을 해제할 수 있으므로 지원 범위를 먼저 검사한다.
  if (this.cursor.hasSelection() && !this.canDeleteSelectionInFormMode?.()) {
    setTypedText.call(this, '');
    return false;
  }

  // 선택 영역이 있으면 먼저 삭제
  let insertPos = this.prepareClickHereInputPosition?.() ?? this.cursor.getPosition();
  let refreshClickHereGuide = this.isClickHereGuidePosition?.(insertPos) === true;
  // 선택 영역은 삽입 모드와 똑같이 입력으로 바뀌고, 뒤 글자를 더 덮어쓰지 않는다.
  const hadSelection = this.cursor.hasSelection();
  if (hadSelection) {
    this.deleteSelection();
    insertPos = this.prepareClickHereInputPosition?.() ?? this.cursor.getPosition();
    refreshClickHereGuide = this.isClickHereGuidePosition?.(insertPos) === true;
  }
  if (!this.canInsertTextInFormMode?.(insertPos)) {
    setTypedText.call(this, '');
    return false;
  }
  // [#4162] 선택 없이 지정한 서식은 예약(pending)돼 있다 — 있으면 삽입 커맨드에 실어 보낸다.
  const replaced = hadSelection ? '' : overwrittenTextAt.call(this, insertPos, text);
  this.executeOperation({
    kind: 'command',
    command: new InsertTextCommand(insertPos, text, undefined, this.getPendingCharShape?.(), replaced),
  });
  if (refreshClickHereGuide) {
    this.refreshClickHereAfterFirstInput?.();
  }
  return true;
}

/**
 * 단축키·코드(Chord)·특수 빈칸 실행 직전에 진행 중인 IME 조합을 원래 편집 문맥에서 확정한다.
 * - allowSyllableUpgrade=true: 직후 native compositionend.data에만 완성 음절이 도착하는 IME(#10395)
 *   에서 조기 확정된 1글자를 완성 음절로 승격할 수 있도록 앵커와 이력 커맨드를 보관한다.
 */
export function finalizeCompositionBeforeCommand(
  this: InputHandler,
  opts?: { allowSyllableUpgrade?: boolean },
): boolean {
  if (!this.isComposing) return false;
  const anchor = this.compositionAnchor;
  const inHeaderFooter = Boolean(this.cursor?.isInHeaderFooter?.());
  const inFootnote = Boolean(this.cursor?.isInFootnote?.());
  const prevText = this._lastCompositionText || '';
  const canUpgrade = opts?.allowSyllableUpgrade === true
    && anchor != null
    && !this._isIOS
    && this.compositionLength === 1
    && !anchor.isTextBox
    && !this.compositionBodyLogical
    && !this.cursor.hasSelection()
    && !inHeaderFooter
    && !inFootnote;
  const prevAnchor = anchor ? { ...anchor } : null;
  const pendingShape = canUpgrade ? this.getPendingCharShape?.() : undefined;

  this._earlyCommittedComposition = null;
  this._pendingEarlyCompositionEnd = false;
  const recordedCmd = onCompositionEnd.call(this);
  const undoTop = this.history?.peekUndoTop?.();
  const trackedCmd = undoTop instanceof InsertTextCommand ? undoTop : (recordedCmd ?? null);
  const rawFormat = recordedCmd?.getCharFormat?.() ?? trackedCmd?.getCharFormat?.() ?? pendingShape;
  const clonedFormat = rawFormat
    ? {
        ...rawFormat,
        ...(rawFormat.fontSlotIds ? { fontSlotIds: [...rawFormat.fontSlotIds] } : {}),
      }
    : undefined;
  this._pendingEarlyCompositionEnd = Boolean(prevText);
  this._earlyCommittedComposition = (canUpgrade && prevText && prevAnchor && trackedCmd)
    ? {
        anchor: prevAnchor,
        text: prevText,
        command: trackedCmd,
        followupCommand: null,
        charFormat: clonedFormat,
        allowUpgrade: true,
      }
    : null;
  return true;
}

/**
 * 확정 텍스트를 현재 편집 문맥(본문·셀·글상자·머리말/꼬리말·각주)에 삽입하고
 * 실행 취소 이력에 기록한다. 조합 중이면 먼저 조합을 확정한 뒤 이어서 삽입한다.
 */
export function insertCommittedText(this: InputHandler, text: string): boolean {
  if (!this.active || !text) return false;
  const wasComposing = finalizeCompositionBeforeCommand.call(this, { allowSyllableUpgrade: true });
  if (this._isIOS && this._iosAnchor) {
    finishIOSInput.call(this);
  }
  // 조기 확정 뒤 브라우저 native compositionend가 아직 대기 중이면 후속 커맨드(연속 빈칸 등)가
  // _lastComposedText와 1회 억제 플래그를 지우지 않게 유지하고, 문서 승격만 안전하게 비활성화한다.
  if (!wasComposing) {
    if (!this._pendingEarlyCompositionEnd) {
      this._lastComposedText = '';
    }
    if (this._earlyCommittedComposition) {
      this._earlyCommittedComposition.allowUpgrade = false;
    }
  }
  setTypedText.call(this, '');
  const runInsert = () => onInput.call(this, undefined, text) === true;
  const inserted = wasComposing && this.captureEarlyCompositionFollowup
    ? this.captureEarlyCompositionFollowup(runInsert)
    : runInsert();
  if (wasComposing && this._earlyCommittedComposition) {
    if (inserted) {
      const topAfter = this.history?.peekUndoTop?.();
      if (this._earlyCommittedComposition.followupCommand === null
        && topAfter && topAfter !== this._earlyCommittedComposition.command) {
        this._earlyCommittedComposition.followupCommand = topAfter;
      }
    } else {
      this._earlyCommittedComposition.allowUpgrade = false;
    }
  }
  return inserted;
}

/** 각주·미주의 일반 입력과 Tab은 같은 저장·히스토리 경로를 공유한다. */
export function insertFootnoteText(this: InputHandler, text: string): boolean {
  try {
    const target = {
      sectionIdx: this.cursor.fnSectionIdx, paraIdx: this.cursor.fnParaIdx, controlIdx: this.cursor.fnControlIdx,
      footnoteIndex: this.cursor.fnFootnoteIndex, pageNum: this.cursor.fnPageNum,
    };
    const innerParaIdx = this.cursor.fnInnerParaIdx;
    const charOffset = this.cursor.fnCharOffset;
    const result = this.wasm.insertTextInFootnote(target.sectionIdx, target.paraIdx, target.controlIdx, innerParaIdx, charOffset, text);
    const insertedAt = result.charOffset - charCount(text);
    this.executeOperation({ kind: 'record', command: new InsertTextInFootnoteCommand(target, innerParaIdx, charOffset, text, insertedAt) });
    this.cursor.setFnCursorPosition(innerParaIdx, result.charOffset);
    this.afterEdit();
    return true;
  } catch (err) {
    log.error('[FN-input] insertTextInFootnote 실패:', err);
    return false;
  }
}

export function insertTextAtRaw(this: InputHandler, pos: DocumentPosition, text: string): TextMutationEffects {
  if (!this.canInsertTextInFormMode?.(pos)) return NO_TEXT_MUTATION_EFFECTS;
  // 머리말/꼬리말 편집 모드
  if (this.cursor.isInHeaderFooter()) {
    const isHeader = this.cursor.headerFooterMode === 'header';
    const result = JSON.parse(this.wasm.insertTextInHeaderFooter(
      this.cursor.hfSectionIdx, isHeader, this.cursor.hfApplyTo,
      this.cursor.hfParaIdx, pos.charOffset, text,
    ));
    if (this.isComposing) this.compositionAreaTextStart = result.charOffset - charCount(text);
    else if (this._iosAnchor) {
      this._iosAnchor = { ...pos, charOffset: result.charOffset - charCount(text) };
    }
    return IMMEDIATE_TEXT_MUTATION_EFFECTS;
  }
  // 각주 편집 모드
  if (this.cursor.isInFootnote()) {
    const result = this.wasm.insertTextInFootnote(
      this.cursor.fnSectionIdx, this.cursor.fnParaIdx, this.cursor.fnControlIdx,
      this.cursor.fnInnerParaIdx, pos.charOffset, text,
    );
    if (this.isComposing) this.compositionAreaTextStart = result.charOffset - charCount(text);
    else if (this._iosAnchor) {
      this._iosAnchor = { ...pos, charOffset: result.charOffset - charCount(text) };
    }
    return IMMEDIATE_TEXT_MUTATION_EFFECTS;
  }
  return insertTextWithMutationEffects(this.wasm, pos, text);
}

export function replaceTextAtRaw(
  this: InputHandler,
  pos: DocumentPosition,
  deleteCount: number,
  text: string,
): TextMutationEffects {
  if (!this.canInsertTextInFormMode?.(pos)) {
    if (this.isComposing && this.compositionBodyLogical) throw new Error('이 위치에는 조합을 넣지 못합니다');
    return NO_TEXT_MUTATION_EFFECTS;
  }
  if (deleteCount > 0 && !this.canDeleteTextInFormMode?.(pos, deleteCount)) {
    if (this.isComposing && this.compositionBodyLogical) throw new Error('이 위치의 조합을 바꾸지 못합니다');
    return NO_TEXT_MUTATION_EFFECTS;
  }
  if (this.isComposing && this.compositionBodyLogical) {
    const scalar = this.wasm.logicalToTextOffset(pos.sectionIndex, pos.paragraphIndex, pos.charOffset);
    const textPos = { ...pos, charOffset: scalar };
    if (!Number.isInteger(pos.charOffset) || pos.charOffset < 0
      || pos.charOffset > this.wasm.getLogicalLength(pos.sectionIndex, pos.paragraphIndex)
      || !Number.isInteger(deleteCount) || deleteCount < 0
      || scalar + deleteCount > this.wasm.getParagraphLength(pos.sectionIndex, pos.paragraphIndex)) {
      throw new Error('조합 범위가 바뀌었습니다');
    }
    if (deleteCount > 0 && !this.canDeleteTextInFormMode?.(textPos, deleteCount)) {
      throw new Error('이 위치의 조합을 바꾸지 못합니다');
    }
    // 한 오프셋을 받는 local replace는 개체 뒤 삽입과 텍스트 삭제를 함께 표현하지 못한다.
    const fragment = captureTextFragment(this.wasm, pos);
    if (fragment === null) throw new Error('이 위치에서는 조합을 바꾸지 못했습니다');
    try {
      this.wasm.runInBatch(() => {
        if (deleteCount > 0) this.wasm.deleteText(pos.sectionIndex, pos.paragraphIndex, scalar, deleteCount);
        if (text) this.wasm.insertTextLogical(pos.sectionIndex, pos.paragraphIndex, pos.charOffset, text);
      });
      // 예약 서식이 빈 run까지 바꾸므로 첫 원문 조각을 Undo·취소에 넘긴다.
      if (this._compositionFragment === null && this.getPendingCharShape?.()) {
        this._compositionFragment = fragment;
      }
    } catch (error) {
      this.wasm.restoreDeleteFragment(fragment);
      throw error;
    } finally {
      if (this._compositionFragment !== fragment) this.wasm.discardDeleteFragment(fragment);
    }
    return IMMEDIATE_TEXT_MUTATION_EFFECTS;
  }
  if (!this.cursor.isInHeaderFooter() && !this.cursor.isInFootnote()) {
    return replaceTextWithMutationEffects(this.wasm, pos, deleteCount, text);
  }

  const effects = new TextMutationEffectAccumulator();
  if (deleteCount > 0) {
    const deletePos = this.isComposing && this.compositionAreaTextStart != null
      ? { ...pos, charOffset: this.compositionAreaTextStart }
      : pos;
    effects.add(deleteTextAt.call(this, deletePos, deleteCount));
  }
  if (text.length > 0) {
    effects.add(insertTextAtRaw.call(this, pos, text));
  }
  return effects.consume();
}

export function deleteTextAt(this: InputHandler, pos: DocumentPosition, count: number): TextMutationEffects {
  if (!this.canDeleteTextInFormMode?.(pos, count)) return NO_TEXT_MUTATION_EFFECTS;
  // 머리말/꼬리말 편집 모드
  if (this.cursor.isInHeaderFooter()) {
    const isHeader = this.cursor.headerFooterMode === 'header';
    this.wasm.deleteTextInHeaderFooter(
      this.cursor.hfSectionIdx, isHeader, this.cursor.hfApplyTo,
      this.cursor.hfParaIdx, pos.charOffset, count,
    );
    return NO_TEXT_MUTATION_EFFECTS;
  }
  // 각주 편집 모드
  if (this.cursor.isInFootnote()) {
    this.wasm.deleteTextInFootnote(
      this.cursor.fnSectionIdx, this.cursor.fnParaIdx, this.cursor.fnControlIdx,
      this.cursor.fnInnerParaIdx, pos.charOffset, count,
    );
    return NO_TEXT_MUTATION_EFFECTS;
  }
  return deleteTextWithMutationEffects(this.wasm, pos, count);
}
