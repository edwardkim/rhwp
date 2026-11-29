//! 관계형 검사. 한컴 Print에서 어울림 표의 저장된 세로 오프셋이 그림 배치에 반영되고 옆 본문의 저장 줄과 순서가 유지된다.
//! 주석 갱신 2026-11-29T11:32:19+09:00. 직전 파일 변경 86c4666dceb70254d69281d591a2f5d9b3b9888d 2026-11-29T11:16:29+09:00.
//! 2026-11-29, 96 DPI, Print 호환 모드 2022, 색상 경계 보정 전 2px 내용 실루엣.
//! 7쪽 Native 99.89%, fresh WASM 99.87%.
//! 15쪽 Native 99.55%, fresh WASM 99.55%.
//! 전체 17쪽 최저 Native 98.34%, fresh WASM 98.43%.
//! 기준 PDF와 전쪽 TSV·비교 PNG는 mydocs/pr/assets/issue_8236/layout-regression/measurement.json 참조.
//! 편집 대조군도 같은 방법으로 측정했다. 한컴 2020 Print에서 9쪽 어울림 표와 후속 본문을 대조했다.
//! 아래 여백 +750 HWPUNIT 전 17쪽 최저 Native 99.12%, fresh WASM 99.13%.
//! 9쪽 raw Native 99.98%, fresh WASM 99.97%.
//! 아래 여백 +1500 HWPUNIT 전 18쪽 최저 Native 99.12%, fresh WASM 99.13%.
//! 9쪽 raw Native 99.98%, fresh WASM 99.97%.
//! 대조군 TSV·인쇄 영수증·비교 PNG는 같은 자산의 margin-controls/measurement.json 참조.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use std::path::Path;

const DOC: &str =
    "mydocs/pr/assets/issue_8236/regulatory_sandbox/156492236-regulatory-sandbox-full.hwpx";
const ROUNDING: f64 = 0.5;

fn find_nodes(root: &RenderNode, matches: impl Fn(&RenderNode) -> bool) -> Vec<&RenderNode> {
    let mut nodes = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if matches(node) {
            nodes.push(node);
        }
        pending.extend(node.children.iter().rev());
    }
    nodes
}

#[test]
fn square_picture_tables_keep_stored_offsets_and_leave_the_neighbor_lane_clear() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join(DOC);
    let doc = DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap();

    for (page, pairs) in [(6, [(61, 0), (69, 0)]), (14, [(168, 0), (176, 1)])] {
        let tree = doc.build_page_render_tree(page).unwrap();
        let paragraphs = &doc.document().sections[0].paragraphs;
        for (pi, ci) in pairs {
            let Control::Table(table) = &paragraphs[pi].controls[ci] else {
                panic!("문단 {pi}의 어울림 표 누락");
            };
            let placed = find_nodes(&tree.root, |node| {
                matches!(&node.node_type, RenderNodeType::Table(t)
                    if t.para_index == Some(pi) && t.control_index == Some(ci))
            });
            assert_eq!(
                placed.len(),
                1,
                "문단 {pi}의 표는 이 쪽에 한 번만 있어야 한다"
            );
            let placed = placed[0];
            let beside = find_nodes(&tree.root, |node| {
                matches!(&node.node_type, RenderNodeType::TextLine(line)
                    if line.para_index == Some(pi + 1))
            });
            let first = beside.first().expect("표 옆 첫 본문 줄 누락");
            let anchor_vpos = paragraphs[pi].line_segs[0].vertical_pos;
            let first_vpos = paragraphs[pi + 1].line_segs[0].vertical_pos;
            let expected_delta = f64::from(
                table.common.vertical_offset as i32
                    + i32::from(table.outer_margin_top)
                    + anchor_vpos
                    - first_vpos,
            ) * 96.0
                / 7200.0;
            let actual_delta = placed.bbox.y - first.bbox.y;
            assert!(
                (actual_delta - expected_delta).abs() <= ROUNDING,
                "문단 {pi}의 저장 오프셋과 글줄 간격. {actual_delta} vs {expected_delta}"
            );
            assert!(
                first.bbox.x + first.bbox.width <= placed.bbox.x + ROUNDING,
                "어울림 글이 오른쪽 표 상자를 침범했다"
            );
            let pictures = find_nodes(placed, |node| {
                matches!(node.node_type, RenderNodeType::Image(_))
            });
            assert_eq!(pictures.len(), 1, "원본 표의 그림이 누락되거나 중복됐다");
            assert!(placed.bbox.contains(&pictures[0].bbox));
            if (pi, ci) == (176, 1) {
                let row_text = |line: &RenderNode| {
                    let mut text = String::new();
                    for node in &line.children {
                        if let RenderNodeType::TextRun(run) = &node.node_type {
                            text.push_str(&run.text);
                        }
                    }
                    text
                };
                assert_eq!(beside.len(), 6);
                assert_eq!(row_text(first), "건축물 현황도의 평면도를 활용하면");
                assert!(row_text(beside[1]).starts_with("시각장애인"));
                assert_eq!(row_text(beside[5]).trim(), "할 수 있습니다.");
            }
        }
    }
}

#[test]
fn moved_square_anchor_preserves_continuation_and_following_paragraph() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join(DOC);
    let source = DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap();
    let original = source.build_page_render_tree(8).unwrap();
    let table = |root: &RenderNode, paragraph| {
        let nodes = find_nodes(root, |node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.para_index == Some(paragraph) && table.control_index == Some(0))
        });
        assert_eq!(nodes.len(), 1);
        nodes[0].bbox
    };
    let text_trace = |root: &RenderNode, paragraph: usize| {
        let lines = find_nodes(root, |node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.para_index == Some(paragraph))
        });
        lines
            .into_iter()
            .map(|line| {
                let RenderNodeType::TextLine(text_line) = &line.node_type else {
                    unreachable!()
                };
                let text = line
                    .children
                    .iter()
                    .filter_map(|node| match &node.node_type {
                        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                        _ => None,
                    })
                    .collect::<String>();
                (text_line.line_index, text, line.bbox)
            })
            .collect::<Vec<_>>()
    };
    let original_table = table(&original.root, 76);
    for margin_delta in [750_i16, 1500] {
        let mut document = source.document().clone();
        let Control::Table(title) = &mut document.sections[0].paragraphs[75].controls[0] else {
            panic!("선행 제목 표 누락");
        };
        title.outer_margin_bottom += margin_delta;
        let mut moved = DocumentCore::new_empty();
        moved.set_document(document);
        let moved_tree = moved.build_page_render_tree(8).unwrap();
        let shift = f64::from(margin_delta) * 96.0 / 7200.0;
        let moved_table = table(&moved_tree.root, 76);
        assert!((table(&moved_tree.root, 75).y - table(&original.root, 75).y).abs() <= ROUNDING);
        assert!((moved_table.y - original_table.y - shift).abs() <= ROUNDING);

        for paragraph in [81, 82, 85] {
            let before = text_trace(&original.root, paragraph);
            let after = text_trace(&moved_tree.root, paragraph);
            let stored = &source.document().sections[0].paragraphs[paragraph].line_segs;
            assert_eq!(before.len(), stored.len(), "문단 {paragraph}의 원본 줄 수");
            assert_eq!(after.len(), before.len(), "문단 {paragraph}의 줄 누락·중복");
            for ((before_index, before_text, before_bbox), (after_index, after_text, after_bbox)) in
                before.iter().zip(&after)
            {
                assert_eq!(after_index, before_index, "문단 {paragraph}의 줄 소유");
                assert_eq!(after_text, before_text, "문단 {paragraph}의 내용 순서");
                assert!(
                    (after_bbox.y - before_bbox.y - shift).abs() <= ROUNDING,
                    "문단 {paragraph} 본문은 어울림 표와 같은 만큼 이동한다"
                );
            }
            if paragraph == 81 {
                let beside = after[0].2;
                let continuation = after[1].2;
                assert!(beside.x + beside.width <= moved_table.x + ROUNDING);
                assert!(beside.y < moved_table.y + moved_table.height);
                assert!(continuation.y >= moved_table.y + moved_table.height - ROUNDING);
            }
        }
    }
}
