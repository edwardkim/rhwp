/** input-handler table relocation methods — extracted from InputHandler class */
import { log } from '../core/log.ts';
import type { WasmBridge } from '@/core/wasm-bridge';
import type { InputHandler } from './input-handler.ts';

/* eslint-disable @typescript-eslint/no-explicit-any */

/**
 * 다른 쪽에 놓은 표를 그 쪽의 본문 문단으로 옮겨 붙인다.
 *
 * 한컴은 떠 있는 표를 끌어 놓으면 조판 부호를 표 윗선이 놓인 줄의 문단 첫머리로 옮긴다. 조판 부호가 원래 쪽에
 * 남으면 세로 위치값만 커져 표가 원래 쪽을 벗어나지 못한다.
 */
export function relocateTableToDropPage(this: InputHandler, state: any): void {
  const { tableRef, startPpi, totalDeltaH, totalDeltaV } = state;
  const { sec } = tableRef;
  const drop = { ...state.drop };
  try {
    // 시작한 쪽 안에서 끄는 동안 옮긴 만큼 되돌려, 되돌리기 한 번이 끌기 전 문서로 가게 한다.
    if (totalDeltaH !== 0 || totalDeltaV !== 0) {
      this.wasm.moveTableOffset(sec, tableRef.ppi, tableRef.ci, -totalDeltaH, -totalDeltaV);
      this.cursor.updateSelectedTableRef(sec, startPpi, tableRef.ci);
      this.eventBus.emit('document-changed');
    }
    // 쪽 여백까지 끌어도 표와 바깥 여백이 본문 안에 들게 놓는다. 넘친 채 두면 표가 앞뒤 쪽으로 밀려난다.
    const page = this.wasm.getPageInfo(drop.pageIndex);
    const { outerTop = 0, outerBottom = 0, textWrap } = this.wasm.getTableProperties(sec, startPpi, tableRef.ci);
    const top = page.marginTop + page.marginHeader + outerTop / 75;
    const bottom = page.height - page.marginBottom - page.marginFooter - outerBottom / 75;
    drop.y = Math.max(top, Math.min(drop.y, bottom - state.startBox.height));
    // 셀 위에 놓아도 그 표가 붙은 본문 문단을 쓴다.
    const hostAt = (y: number): number | null => {
      const hit = this.wasm.hitTest(drop.pageIndex, drop.x, y);
      if (!hit || hit.sectionIndex !== sec) return null;
      return hit.parentParaIndex ?? hit.paragraphIndex;
    };
    const first = hostAt(drop.y);
    if (first === null) {
      this.renderTableObjectSelection();
      return;
    }
    this.executeOperation({ kind: 'snapshot', operationType: 'relocateTable', operation: (wasm: WasmBridge) => {
      const relocate = (ppi: number, ci: number, host: number): { ppi: number; ci: number } => {
        const moved = wasm.relocateFloatingControl(sec, ppi, '[]', ci, sec, host, 0, '[]', 0, 0);
        return { ppi: moved.paraIdx, ci: moved.controlIdx };
      };
      let ref = relocate(startPpi, tableRef.ci, first);
      // 원래 자리에서 표가 빠지면 놓은 쪽의 줄이 올라오고, 새 자리의 자리 차지 표는 뒤 줄을 밀어 낸다.
      // 표가 없을 때 놓은 높이에 있던 문단이 될 때까지 다시 붙인다.
      for (let round = 0; round < 3; round += 1) {
        const box = wasm.getTableBBox(sec, ref.ppi, ref.ci);
        const pushed = textWrap === 'TopAndBottom' && box.pageIndex === drop.pageIndex && drop.y >= box.y ? box.height : 0;
        let host = hostAt(drop.y + pushed);
        // 붙은 문단이 앞쪽으로 올라갔으면 다음 문단부터 놓은 쪽이다.
        if (host === ref.ppi && box.pageIndex < drop.pageIndex) host += 1;
        if (host === null || host === ref.ppi || host >= wasm.getParagraphCount(sec)) break;
        ref = relocate(ref.ppi, ref.ci, host);
      }
      const box = wasm.getTableBBox(sec, ref.ppi, ref.ci);
      if (box.pageIndex === drop.pageIndex) {
        wasm.moveTableOffset(sec, ref.ppi, ref.ci,
          Math.round((drop.x - box.x) * 75), Math.round((drop.y - box.y) * 75));
      }
      this.cursor.enterTableObjectSelectionDirect(sec, ref.ppi, ref.ci);
      return { sectionIndex: sec, paragraphIndex: ref.ppi, charOffset: 0 };
    }});
  } catch (err) {
    log.warn('[InputHandler] 다른 쪽으로 표 옮겨 붙이기 실패:', err);
  }
  this.renderTableObjectSelection();
}
