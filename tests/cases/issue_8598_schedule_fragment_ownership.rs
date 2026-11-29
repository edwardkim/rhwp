//! 관계형 검사. 한컴 Print에서 일정표가 다음 쪽에 이어지고, 부록 다음 소제목의 저장 간격과 차트의 인쇄 이미지가 유지된다.
//! 주석 작성 2026-11-29T11:18:10+09:00.
//! 2026-11-29, 96 DPI, Print 호환 모드 2022, 색상 경계 보정 전 2px 내용 실루엣.
//! 24쪽 Native 100.00%, fresh WASM 100.00%.
//! 31쪽 Native 100.00%, fresh WASM 100.00%.
//! 32쪽 Native 100.00%, fresh WASM 100.00%.
//! 33쪽 Native 100.00%, fresh WASM 100.00%.
//! 전체 35쪽 최저 Native 99.23%, fresh WASM 99.29%.
//! 기준 PDF와 전쪽 TSV·비교 PNG는 mydocs/pr/assets/issue_8598/layout-regression/measurement.json 참조.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

const DOC: &str = "samples/2022년 국립국어원 업무계획.hwp";
const SCHEDULE: usize = 586;
const ROUNDING: f64 = 0.5;

fn tables(root: &RenderNode) -> impl Iterator<Item = &RenderNode> {
    root.children
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .flat_map(|body| &body.children)
        .filter(|node| matches!(node.node_type, RenderNodeType::Column(_)))
        .flat_map(|column| &column.children)
        .filter(|node| matches!(node.node_type, RenderNodeType::Table(_)))
}

fn cell_text(root: &RenderNode) -> String {
    let mut text = String::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            text.push_str(&run.text);
        }
        pending.extend(node.children.iter().rev());
    }
    text
}

#[test]
fn schedule_continues_in_order_and_the_tail_heading_keeps_its_stored_gap() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(DOC);
    let doc = DocumentCore::from_bytes(&std::fs::read(file).unwrap()).unwrap();

    let paragraphs = &doc.document().sections[0].paragraphs;
    let title = paragraphs[585].line_segs.first().unwrap();
    let appendix = paragraphs[SCHEDULE].line_segs.last().unwrap();
    let subtitle = paragraphs[588].line_segs.first().unwrap();
    let table_at = |para: usize, index: usize| match &paragraphs[para].controls[index] {
        rhwp::model::control::Control::Table(table) => table.as_ref(),
        _ => panic!("문단 {para}의 컨트롤 {index}는 표여야 한다"),
    };
    let title_to_schedule = f64::from(
        i32::from(table_at(585, 0).outer_margin_bottom)
            + title.line_spacing
            + i32::from(table_at(SCHEDULE, 0).outer_margin_top),
    ) * 96.0
        / 7200.0;
    let appendix_to_subtitle = f64::from(
        subtitle.vertical_pos - appendix.vertical_pos
            + i32::from(table_at(588, 0).outer_margin_top)
            - i32::from(table_at(SCHEDULE, 1).outer_margin_top),
    ) * 96.0
        / 7200.0;

    let mut anchors = Vec::<(u32, usize, usize, BoundingBox)>::new();
    let mut row_eight = Vec::new();
    for page in 0..doc.page_count() {
        let tree = doc.build_page_render_tree(page).unwrap();
        for node in tables(&tree.root) {
            let RenderNodeType::Table(table) = &node.node_type else {
                unreachable!()
            };
            match table.para_index.zip(table.control_index) {
                Some((para @ (585 | 586 | 588), index)) => {
                    anchors.push((page, para, index, node.bbox))
                }
                _ => continue,
            }
            if table.para_index == Some(SCHEDULE) && table.control_index == Some(0) {
                for child in &node.children {
                    if let RenderNodeType::TableCell(cell) = &child.node_type {
                        if cell.row == 8 {
                            row_eight.push((page, cell.col, cell_text(child)));
                        }
                    }
                }
            }
        }
    }

    let [(title_page, 585, 0, title), (opening_page, 586, 0, opening), (continued_page, 586, 0, _), (appendix_page, 586, 1, appendix), (subtitle_page, 588, 0, subtitle)] =
        anchors.as_slice()
    else {
        panic!("표제·첫 조각·이어지는 조각·다음 표제의 순서가 바뀌었다. {anchors:?}")
    };
    assert_eq!(title_page, opening_page);
    assert_eq!(*continued_page, opening_page + 1);
    assert_eq!(*appendix_page, continued_page + 1);
    assert_eq!(appendix_page, subtitle_page);

    let actual_gap = opening.y - (title.y + title.height);
    assert!((actual_gap - title_to_schedule).abs() <= ROUNDING,
        "앞 제목의 후행 간격과 다음 개체의 바깥 위 여백을 한 번씩 소비한다. {actual_gap} vs {title_to_schedule}");
    let actual_gap = subtitle.y - appendix.y;
    assert!(
        (actual_gap - appendix_to_subtitle).abs() <= ROUNDING,
        "다음 쪽에서 제목 줄의 저장 간격을 한 번 소비한다. {actual_gap} vs {appendix_to_subtitle}"
    );

    row_eight.sort_by_key(|(_, column, _)| *column);
    let expected = [
        "한국어교육",
        "사업 수요조사",
        "심사",
        "개인자격",
        "개인자격",
    ];
    assert_eq!(row_eight.len(), expected.len());
    for (column, ((page, actual_column, text), needle)) in
        row_eight.iter().zip(expected).enumerate()
    {
        assert_eq!(page, continued_page);
        assert_eq!(usize::from(*actual_column), column);
        assert!(
            text.contains(needle),
            "행 8 열 {column}에 {needle}가 있어야 한다. {text}"
        );
    }
}

#[test]
fn short_saved_ole_uses_its_presentation_when_printing() {
    use rhwp::paint::RenderProfile;

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(DOC);
    let doc = DocumentCore::from_bytes(&std::fs::read(file).unwrap()).unwrap();
    let screen = doc
        .render_page_svg_layer_with_profile_native(23, RenderProfile::Screen)
        .unwrap();
    let print = doc
        .render_page_svg_layer_with_profile_native(23, RenderProfile::Print)
        .unwrap();
    assert!(screen.contains("class=\"hwp-ooxml-chart\""));
    assert!(screen.contains("영역별 평균 점수"));
    assert!(print.contains("data:image/png;base64,"));
    assert!(!print.contains("class=\"hwp-ooxml-chart\""));
}
