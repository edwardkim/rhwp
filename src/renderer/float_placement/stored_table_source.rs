use crate::model::{
    control::{Control, FieldType},
    paragraph::{LineSeg, Paragraph},
    raw_provenance::record_digest,
    table::{Table, TablePageBreak},
};

/// 평문 셀의 저장 줄을 재사용할 자격만 확인한다.
/// 각 배치 계획은 원점·높이·분할 경계를 별도로 확인한다.
pub(crate) fn stored_plain_table_source_is_current(table: &Table) -> bool {
    stored_table_source_is_current(table, false)
}

/// 전체 표를 한 상자로 배치할 때 중첩 표까지 원본인지 확인한다.
/// 경계를 나눌 필요가 없는지는 호출자가 실측 높이와 저장 후속 줄로 확인한다.
pub(crate) fn stored_complete_table_source_is_current(table: &Table) -> bool {
    stored_table_source_is_current(table, true)
}

fn stored_row_grid_is_current(table: &Table) -> bool {
    table
        .raw_ctrl_seal
        .is_some_and(|sealed| sealed == record_digest(&table.common))
        && !table.cells.is_empty()
}

fn stored_table_header_is_current(table: &Table) -> bool {
    table.caption.is_none() && stored_row_grid_is_current(table)
}

fn stored_table_source_is_current(table: &Table, include_nested_tables: bool) -> bool {
    table.caption.is_none() && stored_row_source(table, include_nested_tables)
}

/// 위·아래 캡션은 조각 예산에서 따로 예약한다. 칸의 가로 폭과 저장된
/// 글줄은 그대로이므로 행을 자를 때는 그 줄의 소유권을 보존한다.
pub(crate) fn stored_row_content_is_current(table: &Table) -> bool {
    use crate::model::shape::CaptionDirection;
    table.caption.as_ref().is_none_or(|caption| {
        matches!(
            caption.direction,
            CaptionDirection::Top | CaptionDirection::Bottom
        )
    }) && stored_row_source(table, true)
}

fn stored_row_source(table: &Table, include_nested_tables: bool) -> bool {
    stored_row_grid_is_current(table)
        && table.cells.iter().all(|cell| {
            !cell.dirty_flag
                && !cell.paragraphs.is_empty()
                && cell.paragraphs.iter().all(|paragraph| {
                    stored_cell_lines_are_current(paragraph)
                        && paragraph.controls.iter().all(|control| match control {
                            Control::Table(nested) if include_nested_tables => {
                                super::is_para_topbottom_float(&nested.common)
                                    && nested.common.flow_with_text
                                    && !nested.common.allow_overlap
                                    && (nested.common.vertical_offset as i32) >= 0
                                    && nested.common.height > 0
                                    && nested.layout_page_break() == TablePageBreak::RowBreak
                                    && stored_complete_table_source_is_current(nested)
                            }
                            Control::Field(field) if field.field_type == FieldType::Hyperlink => {
                                true
                            }
                            _ => {
                                include_nested_tables
                                    && crate::renderer::cell_control_is_text_metadata(control)
                            }
                        })
                })
        })
}

/// 본문의 다른 글줄을 편집한 뒤에도 저장한 표의 분할을 뒷받침할 수 있는가.
/// 실제 선택한 컷과 물리 예산은 각 분할 경로에서 별도로 확인한다.
pub(crate) fn unchanged_split_source(
    table: &Table,
    row: usize,
    allow_inline_tables: bool,
    normalization: &crate::renderer::render_normalization::RenderNormalizationOverlay,
) -> bool {
    fn original(p: &Paragraph) -> bool {
        !p.cell_lines_edited
            && !p.rebuilt_source_line_frame
            && p.layout_space_metrics.is_empty()
            && !p.layout_object_projection
            && !p.layout_float_band
    }

    if table.row_count <= 1
        || table.layout_page_break() != TablePageBreak::RowBreak
        || !super::is_para_topbottom_float(&table.common)
        || normalization.table_text_reflowed(table)
        || normalization.row_frame_reflowed(table, row)
    {
        return false;
    }
    stored_table_header_is_current(table)
        && table.cells.iter().all(|cell| {
            cell.row_span == 1
                && !cell.dirty_flag
                && !normalization.cell_frame_reflowed(table, cell)
                && !cell.paragraphs.is_empty()
                && cell.paragraphs.iter().all(|p| {
                    if !original(p) || !stored_cell_lines_are_current(p) {
                        return false;
                    }
                    match p.controls.as_slice() {
                        [] => true,
                        // 첫 조각에서 자식 표 하나로 닫힌 저장 줄은 쪼개지지 않는다.
                        [Control::Table(child)] if allow_inline_tables => {
                            let outer_height = i64::from(child.common.height)
                                + i64::from(child.outer_margin_top)
                                + i64::from(child.outer_margin_bottom);
                            p.text.is_empty()
                                && child.common.treat_as_char
                                && child.common.height > 0
                                && child.outer_margin_top >= 0
                                && child.outer_margin_bottom >= 0
                                && matches!(p.line_segs.as_slice(), [line] if i64::from(line.line_height) == outer_height)
                                && stored_plain_table_source_is_current(child)
                                && !normalization.table_text_reflowed(child)
                                && child.cells.iter().all(|c| {
                                    !normalization.cell_frame_reflowed(child, c)
                                        && c.paragraphs.iter().all(original)
                                })
                        }
                        _ => false,
                    }
                })
        })
}

fn stored_cell_lines_are_current(paragraph: &Paragraph) -> bool {
    stored_line_origins_are_current(paragraph)
        && !paragraph.line_segs.is_empty()
        && paragraph.line_segs.iter().all(|line| {
            line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
                && line.vertical_pos >= 0
                && line.line_height > 0
                && line.line_spacing >= 0
        })
}

/// 문단의 저장 줄이 연 뒤 그대로인지 확인한다. 다른 문단만 편집했으면 참이다.
pub(crate) fn stored_line_origins_are_current(paragraph: &Paragraph) -> bool {
    !paragraph.stored_text_partition_is_dirty()
        && !paragraph.cell_format_vpos_dirty
        && paragraph
            .source_line_seg_vertical_pos
            .as_ref()
            .is_none_or(|source| {
                source
                    .iter()
                    .copied()
                    .eq(paragraph.line_segs.iter().map(|line| line.vertical_pos))
            })
}
