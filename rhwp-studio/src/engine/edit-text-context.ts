import type { WasmBridge } from '../core/wasm-bridge.ts';
import type { CellPathEntry, DocumentPosition } from '../core/types.ts';
import type { CursorState } from './cursor.ts';
import { scalarLength } from '../core/page-text.ts';
import { EDIT_TEXT_MIRROR_LIMIT, type EditTextContext } from './edit-text-mirror.ts';

interface Place {
  paragraph: number;
  offset: number;
}

/**
 * 선택이 걸친 문단들을 줄바꿈으로 이어 하나의 글로 만든다. 선택이 너무 길면 초점이 있는
 * 문단만 남기고 선택을 그 문단 안으로 맞춘다.
 */
export function joinEditText(
  anchor: Place,
  focus: Place,
  read: (paragraph: number) => string,
): EditTextContext {
  const first = Math.min(anchor.paragraph, focus.paragraph);
  const last = Math.max(anchor.paragraph, focus.paragraph);
  let text = '';
  let length = 0;
  let anchorAt = 0;
  let focusAt = 0;
  for (let paragraph = first; paragraph <= last; paragraph++) {
    if (paragraph > first) {
      text += '\n';
      length++;
    }
    const part = read(paragraph);
    const size = scalarLength(part);
    if (paragraph === anchor.paragraph) anchorAt = length + Math.min(anchor.offset, size);
    if (paragraph === focus.paragraph) focusAt = length + Math.min(focus.offset, size);
    text += part;
    length += size;
    if (paragraph < last && text.length > EDIT_TEXT_MIRROR_LIMIT) {
      const own = read(focus.paragraph);
      return {
        text: own,
        anchor: anchor.paragraph < focus.paragraph ? 0 : scalarLength(own),
        focus: focus.offset,
      };
    }
  }
  return { text, anchor: anchorAt, focus: focusAt };
}

function cellPath(position: DocumentPosition): CellPathEntry[] {
  if (position.parentParaIndex === undefined) return [];
  if (position.cellPath?.length) return position.cellPath;
  return [{
    controlIndex: position.controlIndex!,
    cellIndex: position.cellIndex!,
    cellParaIndex: position.cellParaIndex!,
  }];
}

/** 같은 문단 목록(본문 구역이나 한 셀)이면 같은 값이다. */
function containerKey(position: DocumentPosition, path: readonly CellPathEntry[]): string {
  return JSON.stringify([position.sectionIndex, position.parentParaIndex ?? null,
    path.map((entry, depth) => [entry.controlIndex, entry.cellIndex,
      depth === path.length - 1 ? null : entry.cellParaIndex])]);
}

/** 지금 편집하는 문단과 선택. 읽을 수 없으면 null이다. 문서를 바꾸지 않는다. */
export function currentEditText(cursor: CursorState, wasm: WasmBridge): EditTextContext | null {
  if (cursor.isInHeaderFooter()) {
    const target = [cursor.hfSectionIdx, cursor.headerFooterMode === 'header', cursor.hfApplyTo] as const;
    const read = (paragraph: number): string =>
      JSON.parse(wasm.getHeaderFooterParaInfo(...target, paragraph)).text ?? '';
    const focus = { paragraph: cursor.hfParaIdx, offset: cursor.hfCharOffset };
    const selection = cursor.getHeaderFooterSelectionOrdered();
    if (!selection) return joinEditText(focus, focus, read);
    const start = { paragraph: selection.start.paraIdx, offset: selection.start.charOffset };
    const end = { paragraph: selection.end.paraIdx, offset: selection.end.charOffset };
    const backward = start.paragraph === focus.paragraph && start.offset === focus.offset;
    return backward ? joinEditText(end, start, read) : joinEditText(start, end, read);
  }
  if (cursor.isInFootnote()) {
    const { texts } = wasm.getFootnoteInfo(cursor.fnSectionIdx, cursor.fnParaIdx, cursor.fnControlIdx);
    const focus = { paragraph: cursor.fnInnerParaIdx, offset: cursor.fnCharOffset };
    const anchor = cursor.getFootnoteSelection()?.anchor;
    return joinEditText(
      anchor ? { paragraph: anchor.fnParaIdx, offset: anchor.charOffset } : focus,
      focus,
      paragraph => texts[paragraph] ?? '',
    );
  }
  const position = cursor.getPosition();
  const path = cellPath(position);
  let supported = true;
  const read = (paragraph: number): string => {
    const text = path.length === 0
      ? wasm.getCaretParagraphText(position.sectionIndex, paragraph)
      : wasm.getCaretParagraphText(position.sectionIndex, position.parentParaIndex!, JSON.stringify(
        path.map((entry, depth) => depth === path.length - 1 ? { ...entry, cellParaIndex: paragraph } : entry)));
    supported = text !== null;
    return text ?? '';
  };
  const place = (at: DocumentPosition, itsPath: readonly CellPathEntry[]): Place => ({
    paragraph: itsPath.length === 0 ? at.paragraphIndex : itsPath[itsPath.length - 1].cellParaIndex,
    offset: at.charOffset,
  });
  const focus = place(position, path);
  const anchor = cursor.getSelection()?.anchor;
  const anchorPath = anchor ? cellPath(anchor) : [];
  // 서로 다른 셀이나 구역에 걸친 선택은 이어진 글이 아니므로 캐럿만 전한다.
  const context = joinEditText(
    anchor && containerKey(anchor, anchorPath) === containerKey(position, path)
      ? place(anchor, anchorPath) : focus,
    focus, read);
  return supported ? context : null;
}
