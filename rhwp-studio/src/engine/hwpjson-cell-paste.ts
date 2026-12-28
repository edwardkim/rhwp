import type { DocumentPosition } from '@/core/types';
import type { WasmBridge } from '@/core/wasm-bridge';

/**
 * 한글 클립보드 문서모델을 표 칸 안 캐럿 자리에 붙인다(#7944). 부르는 쪽이 snapshot 을 연다.
 * 바깥 표의 칸이면 평면 번호로 한 단계 경로를 만든다.
 */
export function pasteHwpJsonInCell(wasm: WasmBridge, pos: DocumentPosition, model: string): string {
  const path = pos.cellPath?.length
    ? pos.cellPath
    : [{ controlIndex: pos.controlIndex!, cellIndex: pos.cellIndex!, cellParaIndex: pos.cellParaIndex! }];
  return wasm.pasteHwpJsonInCellByPath(
    pos.sectionIndex, pos.parentParaIndex!, JSON.stringify(path), pos.charOffset, model,
  );
}
