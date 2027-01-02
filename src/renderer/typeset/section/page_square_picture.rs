//! 쪽·종이 기준 어울림 그림이 본문 맨 위부터 양옆 차선 없이 쪽을 덮으면, 그 쪽의 글줄은 모두 그림
//! 아래에서 시작한다. 저장 줄이 그 아래끝에서 다시 시작하면 그림이 놓인 새 쪽의 첫 줄이다.
use crate::model::control::Control;
use crate::model::paragraph::{ColumnBreakType, Paragraph};
use crate::renderer::typeset::{is_synthetic_line_seg, PageItem, TypesetState};

/// 저장 좌표와 개체 좌표의 밀리미터 반올림 차이(HWPUNIT).
const STORED_ROUNDING_HU: i32 = 8;

/// 본문 맨 위의 글줄까지 막는 그림의 아래끝(단 위끝 기준, HWPUNIT). 겹친 그림은 가장 아래끝을 쓴다.
fn covered_page_bottom_hu(st: &TypesetState, para: &Paragraph, dpi: f64) -> Option<i32> {
    use crate::renderer::{float_placement::ObjectPlacementFrame, page_layout::LayoutRect};
    let column = st.inline_flow_column();
    let paper = LayoutRect {
        x: 0.0,
        y: 0.0,
        width: st.layout.page_width,
        height: st.layout.page_height,
    };
    let frame = ObjectPlacementFrame {
        container: &column,
        column: &column,
        body: &st.layout.body_area,
        paper: &paper,
        paragraph_y: column.y,
        alignment: crate::model::style::Alignment::Left,
        dpi,
        page_number: 0,
    };
    let line = f64::from(para.line_segs.first()?.line_height) * dpi / 7200.0;
    para.controls
        .iter()
        .filter(|control| matches!(control, Control::Picture(_)))
        .filter_map(|control| frame.page_anchored_square_band(control))
        .filter(|(top, _)| *top < column.y + line)
        .map(|(_, bottom)| crate::renderer::px_to_hwpunit(bottom - column.y, dpi))
        .max()
}

fn stored_first_line(para: &Paragraph) -> Option<i32> {
    (!para.stored_text_partition_is_dirty()
        && !para.cell_format_vpos_dirty
        && !para.line_segs.iter().any(is_synthetic_line_seg))
    .then(|| para.line_segs.first().map(|line| line.vertical_pos))
    .flatten()
}

/// `para_idx` 가 새 쪽 첫 줄이면 그 쪽을 덮은 그림의 문단. 그림은 같은 쪽의 뒤 문단이나, 그림에 밀려
/// 그다음 쪽으로 넘어간 첫 문단에 있다.
fn opening_picture_host(
    st: &TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> Option<usize> {
    let opening = stored_first_line(paragraphs.get(para_idx)?)?;
    let mut previous = opening;
    for (index, para) in paragraphs.iter().enumerate().skip(para_idx) {
        let top = stored_first_line(para)?;
        if index > para_idx && para.column_type != ColumnBreakType::None
            || para.controls.iter().any(|c| matches!(c, Control::Table(_)))
        {
            return None;
        }
        if covered_page_bottom_hu(st, para, dpi)
            .is_some_and(|bottom| (bottom - opening).abs() <= STORED_ROUNDING_HU)
        {
            return Some(index);
        }
        if top < previous {
            return None;
        }
        previous = top;
    }
    None
}

/// 저장 줄이 앞으로 놓일 그림의 아래끝에서 시작해 새 쪽을 열어야 하는가. 이 문단의 그림이 떠나는 쪽을
/// 덮은 그림이면 줄만 넘기고 그림은 떠나는 쪽에 남긴다.
pub(super) fn opens_picture_covered_page(
    st: &mut TypesetState,
    paragraphs: &[Paragraph],
    para_idx: usize,
    dpi: f64,
) -> bool {
    if !(st.profile.hwp5_stored_pagination_layout() || st.profile.hwpx_stored_layout())
        || st.profile.session_edited()
        || st.col_count != 1
        || st.current_items.is_empty()
    {
        return false;
    }
    let Some(host) = opening_picture_host(st, paragraphs, para_idx, dpi) else {
        return false;
    };
    let para = &paragraphs[para_idx];
    let covers_leaving_page = host != para_idx
        && st.current_items.iter().any(|item| {
            matches!(item, PageItem::FullParagraph { para_index } if *para_index < para_idx
                && opening_picture_host(st, paragraphs, *para_index, dpi) == Some(para_idx))
        });
    if covers_leaving_page {
        for (control_index, control) in para.controls.iter().enumerate() {
            if matches!(control, Control::Picture(_)) {
                st.leave_picture_on_page(para_idx, control_index);
            }
        }
    }
    true
}
