// #10426. 드래그 중에는 캐럿만 표시하고 놓은 위치에서 한 번만 이동한다.
import type { CellPathEntry, CellPathLike, DocumentPosition, HitTestResult } from '@/core/types';
import type { WasmBridge } from '@/core/wasm-bridge';

type Step = [number, number, number];
type Owner = { kind: 'body'; sectionIndex: number; paragraphIndex: number; cellPath: Step[] };
export type InlineSource = { owner: Owner; controlIndex: number };
export type InlineDestination = { owner: Owner; charOffset: number };
export type InlineMove = { changed: boolean; address: InlineSource; charOffset: number };
export type InlineDrag = {
  source: InlineSource;
  startX: number;
  startY: number;
  moved: boolean;
  table: boolean;
};

function steps(path: CellPathLike): Step[] {
  return path.map(item => 'controlIndex' in item
    ? [item.controlIndex, item.cellIndex, item.cellParaIndex]
    : [item.controlIdx, item.cellIdx, item.cellParaIdx]);
}

function entries(path: Step[]): CellPathEntry[] {
  return path.map(([controlIndex, cellIndex, cellParaIndex]) => ({ controlIndex, cellIndex, cellParaIndex }));
}

export function inlineSource(ref: { sec: number; ppi: number; ci: number; cellPath?: CellPathLike }, table: boolean): InlineSource {
  const path = steps(ref.cellPath ?? []);
  const controlIndex = table && path.length > 1 ? path.pop()![0] : ref.ci;
  return { owner: { kind: 'body', sectionIndex: ref.sec, paragraphIndex: ref.ppi, cellPath: path }, controlIndex };
}

export function inlineDestination(hit: HitTestResult): InlineDestination | null {
  if (hit.isTextBox) return null;
  const path = steps(hit.cellPath ?? []);
  if (hit.parentParaIndex !== undefined && !path.length) {
    if (hit.controlIndex === undefined || hit.cellIndex === undefined) return null;
    path.push([hit.controlIndex, hit.cellIndex, hit.cellParaIndex ?? 0]);
  }
  return {
    owner: { kind: 'body', sectionIndex: hit.sectionIndex,
      paragraphIndex: hit.parentParaIndex ?? hit.paragraphIndex, cellPath: path },
    charOffset: hit.charOffset,
  };
}

export function insideSource(source: InlineSource, target: InlineDestination): boolean {
  const from = source.owner;
  const to = target.owner;
  return from.sectionIndex === to.sectionIndex && from.paragraphIndex === to.paragraphIndex
    && to.cellPath[from.cellPath.length]?.[0] === source.controlIndex
    && from.cellPath.every((step, i) => step.every((value, j) => value === to.cellPath[i]?.[j]));
}

export function inlinePosition(result: InlineMove): DocumentPosition {
  const { sectionIndex, paragraphIndex, cellPath } = result.address.owner;
  const position = { sectionIndex, paragraphIndex, charOffset: result.charOffset };
  if (!cellPath.length) return position;
  const path = entries(cellPath);
  return { ...position, parentParaIndex: paragraphIndex, paragraphIndex: path.at(-1)!.cellParaIndex,
    ...path[0], cellPath: path };
}

export function previewInlineDrop(wasm: WasmBridge, hit: HitTestResult) {
  const destination = inlineDestination(hit);
  if (!destination) return null;
  const { sectionIndex, paragraphIndex, cellPath } = destination.owner;
  const rect = cellPath.length
    ? wasm.getCursorRectByPath(sectionIndex, paragraphIndex, JSON.stringify(entries(cellPath)), destination.charOffset)
    : wasm.getCursorRect(sectionIndex, paragraphIndex, destination.charOffset);
  return { destination, rect };
}
