//! 통째 표와 이어받기의 선언 프레임이 저장 내용과 행 형상을 소유하는지 확인한다.
//!
//! 셀 안의 줄만 들어간다는 사실로 표 전체 수용을 판정하지 않는다.
//! 셀·표의 공통 유효 안 여백을 포함한 물리 점유가 선언 셀 안에 있어야 한다.

use crate::renderer::typeset::{hwpunit_to_px, is_synthetic_line_seg, raw_table_ctrl_height_px};

/// 실제 저장 글줄의 물리 점유가 선언 셀 상자 안에 들어가는지 확인한다.
/// 빈 문자열과 공백도 유효한 줄 상자를 가질 수 있다. 잉크의 존재로 줄 점유를
/// 대신하지 않으며, rowspan과 컨트롤의 별도 소유는 실측 행 경로에 남긴다.
pub(super) fn table_declared_height_has_stored_cell_content_frame(
    table: &crate::model::table::Table,
    dpi: f64,
) -> bool {
    !table.cells.is_empty()
        && table.cells.iter().all(|cell| {
            if cell.row_span != 1 || cell.height >= 0x8000_0000 {
                return false;
            }
            let mut needs_stored_frame = false;
            let mut stored_bottom = None;
            for para in &cell.paragraphs {
                if !para.controls.is_empty() {
                    return false;
                }
                let text = para.text.replace(|c: char| c.is_control(), "");
                needs_stored_frame |= !text.trim().is_empty();
                for seg in para
                    .line_segs
                    .iter()
                    .filter(|seg| !is_synthetic_line_seg(seg))
                    .filter(|seg| seg.vertical_pos >= 0 && seg.line_height > 0)
                {
                    needs_stored_frame = true;
                    let bottom =
                        hwpunit_to_px(seg.vertical_pos.saturating_add(seg.line_height), dpi);
                    stored_bottom =
                        Some(stored_bottom.map_or(bottom, |current: f64| current.max(bottom)));
                }
            }
            !needs_stored_frame
                || stored_bottom.is_some_and(|bottom| {
                    let padding = cell.effective_padding(&table.padding);
                    let physical_bottom = bottom
                        + hwpunit_to_px(i32::from(padding.top) + i32::from(padding.bottom), dpi);
                    physical_bottom <= hwpunit_to_px(cell.height as i32, dpi)
                })
        })
}

/// A cell-local stored frame proves that the cell's text fits its own box, but
/// not that the table object's declared frame owns every row.  Some native HWP
/// RowBreak tables retain a stale object height while their individual cells
/// carry the full multi-row geometry.  Treating that short object as the whole
/// table collapses a source-owned first fragment into one floating table.
///
/// This checks the other half of the source contract without relying on a
/// measured/declared ratio: each non-rowspan row must have a declared cell box
/// and their geometry, including cell spacing, must fit inside the declared
/// table object frame.
pub(super) fn table_declared_object_covers_cell_row_frames(
    table: &crate::model::table::Table,
    dpi: f64,
) -> bool {
    let row_count = table.row_count as usize;
    if row_count == 0 || table.cells.is_empty() {
        return false;
    }

    let declared_object_height = raw_table_ctrl_height_px(table, dpi)
        .unwrap_or_else(|| hwpunit_to_px(table.common.height as i32, dpi).max(0.0));
    if declared_object_height <= 0.0 {
        return false;
    }

    let mut row_heights: Vec<Option<f64>> = vec![None; row_count];
    for cell in &table.cells {
        let row = cell.row as usize;
        if row >= row_count || cell.row_span != 1 || cell.height >= 0x8000_0000 {
            return false;
        }
        let height = hwpunit_to_px(cell.height as i32, dpi);
        if height <= 0.0 {
            return false;
        }
        row_heights[row] = Some(row_heights[row].unwrap_or(0.0).max(height));
    }

    let declared_row_geometry =
        row_heights
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .map(|heights| {
                heights.iter().sum::<f64>()
                    + hwpunit_to_px(table.cell_spacing as i32, dpi)
                        * heights.len().saturating_sub(1) as f64
            });
    declared_row_geometry.is_some_and(|height| height <= declared_object_height + 0.5)
}

/// 저장 좌표의 이 끝이, 흐름이 밀리기 전 쪽의 바닥에서 닫힌 자리인가.
///
/// 저장 좌표는 쪽 본문 위끝이 0 이다. 앞 내용이 저장 때와 다른 자리에서 끝나면 지금 쪽은 저장
/// 좌표의 중간(`vpos_base > 0`)에서 시작한다. 밀리지 않은 저장 좌표에서 이 끝 뒤로 다음 줄
/// (`next_height`)이 본문에 들어가지 않으면, 그 끝은 옛 쪽 배치의 쪽 끝이고 지금 쪽의 경계가
/// 아니다. 지금 흐름에 자리가 남는지는 부르는 쪽이 함께 확인한다.
pub(in crate::renderer::typeset) fn stored_end_closed_unshifted_page(
    vpos_base: i32,
    stored_end_hu: i32,
    next_height: f64,
    body_height: f64,
    dpi: f64,
) -> bool {
    vpos_base > 0 && crate::renderer::hwpunit_to_px(stored_end_hu, dpi) + next_height > body_height
}
