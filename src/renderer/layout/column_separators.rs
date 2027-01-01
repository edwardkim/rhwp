//! 본문과 바탕쪽의 단 구분선에 같은 영역 계산·선 스타일을 적용한다.

use super::border_rendering::{
    border_line_type_from_code, border_width_to_px, create_border_line_nodes,
};
use crate::model::header_footer::MasterPage;
use crate::model::page::ColumnDef;
use crate::model::style::BorderLine;
use crate::renderer::page_layout::{calculate_column_areas, LayoutRect, PageLayoutInfo};
use crate::renderer::render_tree::{LineNode, PageLayoutContext, RenderNode, RenderNodeType};
use crate::renderer::{hwpunit_to_px, LineStyle, StrokeDash};

/// 바탕쪽의 저장 텍스트 프레임 전체를 점유하는 배경 구분선이다.
/// 본문 내용 끝이나 본문의 단 설정으로 바탕쪽 정의를 대신하지 않는다.
pub(super) fn master_page_nodes(
    tree: &mut PageLayoutContext,
    master: &MasterPage,
    definition: &ColumnDef,
    page: &PageLayoutInfo,
    dpi: f64,
) -> Vec<RenderNode> {
    if master.text_width == 0 || master.text_height == 0 {
        return Vec::new();
    }
    let frame = LayoutRect {
        x: page.body_area.x,
        y: page.body_area.y,
        width: hwpunit_to_px(master.text_width as i32, dpi),
        height: hwpunit_to_px(master.text_height as i32, dpi),
    };
    let mut layout = page.clone();
    layout.body_area = frame;
    layout.column_areas = calculate_column_areas(&frame, definition, dpi);
    layout.separator_type = definition.separator_type;
    layout.separator_width = definition.separator_width;
    layout.separator_color = definition.separator_color;
    // 저장 프레임 높이는 파일의 32비트 값 그대로다. 용지 밖은 보이지 않으므로, 점마다 경로를 만드는
    // 원형 점선이 용지보다 큰 프레임의 길이만큼 메모리를 쓰지 않게 용지 끝에서 멈춘다.
    let y_end = (frame.y + frame.height).min(page.page_height);
    separator_nodes(tree, &layout, frame.y, y_end)
}

/// 본문 zone과 바탕쪽에서 소비할 실제 선 기하를 한 번 계산한다.
///
/// 선 종류는 각주 구분선·테두리와 같은 코드다(2 `DOT` 긴 파선, 3 `DASH` 점선, 7 `CIRCLE`
/// 원형 점선). 굵기별 반복 구간은 표·테두리와 같은 표를 쓴다. 한컴 Print의 단 구분선과 견주면
/// 1/600 inch 단위로 0.12mm 점선의 4 잉크·6 공백(`issue9431`)과 0.5mm 원형 점선의 지름 18·
/// 간격 43(`basic/shortcut`)이 같다. 0.2mm 점선은 인쇄가 7 잉크·11 공백(`SO-SUEOP`)인데 표는
/// 7·10이라 공백이 한 칸 짧다. 단 구분선만 다른 이유를 확인할 다른 인쇄본이 없어 표를 따른다.
pub(super) fn separator_nodes(
    tree: &mut PageLayoutContext,
    layout: &PageLayoutInfo,
    y_start: f64,
    y_end: f64,
) -> Vec<RenderNode> {
    // 본문 zone의 기존 물리 프레임 하단 제한을 보존한다.
    let y_end = y_end.min(layout.body_area.y + layout.body_area.height);
    if layout.column_areas.len() < 2 || layout.separator_type == 0 || y_end <= y_start {
        return Vec::new();
    }
    let mut nodes = Vec::new();
    for pair in layout.column_areas.windows(2) {
        let (left, right) = if pair[0].x <= pair[1].x {
            (&pair[0], &pair[1])
        } else {
            (&pair[1], &pair[0])
        };
        let x = (left.x + left.width + right.x) / 2.0;
        if matches!(layout.separator_type, 2..=5 | 7) {
            let border = BorderLine {
                line_type: border_line_type_from_code(layout.separator_type),
                width: layout.separator_width,
                color: layout.separator_color,
            };
            nodes.extend(create_border_line_nodes(
                tree, &border, x, y_start, x, y_end,
            ));
            continue;
        }
        // 긴 파선(6)과 복선 계열은 단 구분선의 독립 Print가 없어 기존 선을 유지한다.
        let line = LineNode::new(
            x,
            y_start,
            x,
            y_end,
            LineStyle {
                color: layout.separator_color,
                width: border_width_to_px(layout.separator_width).max(0.5),
                dash: if layout.separator_type == 6 {
                    StrokeDash::Dash
                } else {
                    StrokeDash::Solid
                },
                ..Default::default()
            },
        );
        let bbox = line.ink_bbox();
        nodes.push(RenderNode::new(
            tree.next_id(),
            RenderNodeType::Line(line),
            bbox,
        ));
    }
    nodes
}
