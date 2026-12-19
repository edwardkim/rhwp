/**
 * [#10403] 표 개체 손잡이 끌기로 표 크기 바꾸기 — 한/글 2022 실측 규칙.
 *
 *  - 크기 손잡이는 e(오른쪽 변)·s(아래 변)·se(오른쪽 아래) 셋뿐. nw·n·ne·w·sw 다섯은 한/글이 금지 표시(⊘)로 그리고
 *    끌면 크기 대신 표 옮기기가 된다.
 *  - se 는 너비·높이, e 는 너비만, s 는 높이만(대각선으로 끌어도 한 방향). Shift 는 무시(비율 유지 아님).
 *  - 끄는 동안 표는 다시 그리지 않고 마우스 자리에 편집 화면 끝에서 끝까지 점선 안내선만(se 십자, e 세로선, s 가로선).
 *    놓을 때 한 번 반영(엔진 `scaleTableByPath`, 칸 나누기·최소·표 안의 표 규칙은 엔진).
 *
 * 타입 말고는 import 가 없어 node --test 가 직접 불러 검증한다(tests/table-handle-resize.test.ts).
 */
import type { HandleDirection } from './table-object-renderer';

/** 크기를 바꾸는 손잡이. */
export type TableSizeHandle = 'e' | 's' | 'se';

/** 누른 뒤 이만큼(화면 px) 움직여야 끌기로 본다 — 표 선 끌기(`TABLE_BORDER_DRAG_START_PX`)와 같다. */
export const TABLE_HANDLE_DRAG_START_PX = 3;

/** 96dpi 화면 1px = 75 HWPUNIT. */
const HU_PER_PX = 75;

export function isTableSizeHandle(dir: HandleDirection | null | undefined): dir is TableSizeHandle {
  return dir === 'e' || dir === 's' || dir === 'se';
}

/** 금지 표시 손잡이(누르면 표 옮기기). 회전 손잡이는 표에 없다. */
export function isTableLockedHandle(dir: HandleDirection | null | undefined): boolean {
  return dir === 'nw' || dir === 'n' || dir === 'ne' || dir === 'w' || dir === 'sw';
}

/** 손잡이 위 마우스 커서 — 크기 손잡이는 크기 커서, 금지 손잡이는 옮기기 커서(한/글처럼). */
export function tableHandleCursor(dir: HandleDirection, sizeProtected = false): string {
  if (sizeProtected && isTableSizeHandle(dir)) return 'not-allowed';
  if (dir === 'e') return 'ew-resize';
  if (dir === 's') return 'ns-resize';
  if (dir === 'se') return 'nwse-resize';
  return 'move';
}

/** 누른 자리에서 이만큼(화면 px) 움직였으면 끌기 시작. */
export function isTableHandleDragStarted(dxClient: number, dyClient: number): boolean {
  return Math.hypot(dxClient, dyClient) >= TABLE_HANDLE_DRAG_START_PX;
}

/** 손잡이가 그리는 안내선 — e 세로선, s 가로선, se 둘 다. */
export function tableHandleGuides(handle: TableSizeHandle): { vertical: boolean; horizontal: boolean } {
  return { vertical: handle !== 's', horizontal: handle !== 'e' };
}

/**
 * 놓았을 때 엔진에 줄 새 표 크기(HWPUNIT, 표 선언 크기 sz 기준). 바꾸지 않는 방향은 0.
 * `startWidth`·`startHeight` = 끌기 전 표 선언 크기(HU), `dxClient`·`dyClient` = 화면 이동량(px), `zoom` = 확대 비율.
 * 아주 작게(1 HU 미만) 줄어든 크기도 엔진이 최소로 막으므로 여기서는 1 이상만 지킨다.
 */
export function tableHandleTargetSize(
  handle: TableSizeHandle,
  startWidth: number,
  startHeight: number,
  dxClient: number,
  dyClient: number,
  zoom: number,
): { width: number; height: number } {
  const z = zoom > 0 ? zoom : 1;
  const g = tableHandleGuides(handle);
  const width = g.vertical ? Math.max(1, Math.round(startWidth + (dxClient / z) * HU_PER_PX)) : 0;
  const height = g.horizontal ? Math.max(1, Math.round(startHeight + (dyClient / z) * HU_PER_PX)) : 0;
  return {
    width: width === startWidth ? 0 : width,
    height: height === startHeight ? 0 : height,
  };
}

/** 놓은 자리가 편집 화면(스크롤 영역) 밖이면 취소한다. */
export function isDropInsideView(
  clientX: number,
  clientY: number,
  view: { left: number; top: number; right: number; bottom: number },
): boolean {
  return clientX >= view.left && clientX <= view.right && clientY >= view.top && clientY <= view.bottom;
}
