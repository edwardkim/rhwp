//! 관계형·고정형 회귀. 묶음 글상자의 현재 폭과 본문 줄 간격을 반영한다.
//! 주석 갱신 2026-12-30 15:25:48 KST. 직전 변경 2026-12-30 07:49:16 KST 1401a02fcf106255613fa378a2bf5a639e13eabb.
//! 2026-12-30 한컴 2020 Hancom PDF 인쇄본과 96 DPI Visual Sweep raw 실루엣(2px 이웃).
//! 각 입력의 쪽 순서로 Native / fresh WASM 일치율(%)을 기록했다.
//! widened-group.hwp 전체 1쪽 100.00 / 100.00.
//! 전쪽 최저 100.00 / 100.00.
//! 근거 mydocs/pr/assets/oldest3_20261230/10858/widened-group/{native,wasm}/silhouette.tsv.
//! height-only.hwp 전체 1쪽 100.00 / 100.00.
//! 전쪽 최저 100.00 / 100.00.
//! 근거 mydocs/pr/assets/oldest3_20261230/10858/height-only/{native,wasm}/silhouette.tsv.
//! vertical-scale.hwp 전체 1쪽 100.00 / 100.00.
//! 전쪽 최저 100.00 / 100.00.
//! 근거 mydocs/pr/assets/oldest3_20261230/10858/vertical-scale/{native,wasm}/silhouette.tsv.
//! research-613.hwp 전체 69쪽(한컴 2024 Hancom PDF, `--compat 2022`), 대표 53쪽 100.00 / 100.00
//! (수정 전 Native 97.18). 전쪽 최저 93.03 / 93.49(31쪽, 2024 인쇄본의 그림 크기 차이).
//! 근거 mydocs/pr/assets/issue_11055/{native,wasm}/research-613_silhouette.tsv.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::ShapeObject;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn collect<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for c in &node.children {
        collect(c, out);
    }
}

fn check(bytes: &[u8], expected: &[&str]) {
    let doc = DocumentCore::from_bytes(bytes).unwrap();
    assert_eq!(doc.page_count(), 1);
    let tree = doc.build_page_render_tree(0).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let group = nodes
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Group(_)))
        .unwrap();
    let after = nodes
        .iter()
        .find(|n| matches!(&n.node_type,RenderNodeType::TextRun(run) if run.text=="End"))
        .unwrap();
    let mut inside = Vec::new();
    collect(group, &mut inside);
    let rows = inside
        .iter()
        .filter_map(|n| match &n.node_type {
            RenderNodeType::TextRun(run) if !run.text.is_empty() => Some(run.text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(rows, expected);
    let paragraph = &doc.document().sections[0].paragraphs[1];
    let style = &doc.document().doc_info.para_shapes[paragraph.para_shape_id as usize];
    let expected_height = group.bbox.height * f64::from(style.line_spacing) / 100.0;
    assert!(
        (after.bbox.y - group.bbox.y - expected_height).abs() < 1.0,
        "묶음 높이와 문단 간격에 따라 뒤 글줄이 이어져야 한다"
    );
    assert_eq!(
        paragraph.line_segs[0].line_spacing, 600,
        "조판에서 원문 줄 간격을 고치면 안 된다"
    );
}

#[test]
fn wider_group_reflows_the_last_character_and_advances_the_host() {
    check(
        include_bytes!("../../samples/issue10858/widened-group.hwp"),
        &[
            "봄빛여름가을겨울새벽아침낮빛저녁별빛달빛하늘바람구름이슬안개노을강물파",
            "도햇살나무연못바다모래",
        ],
    );
}

#[test]
fn taller_group_preserves_a_matching_stored_width() {
    check(
        include_bytes!("../../samples/issue10858/height-only.hwp"),
        &[
            "봄빛여름가을겨울새벽아침낮빛저녁별빛달빛하늘바람구름이슬안개노을강물",
            "파도햇살나무연못바다모래",
        ],
    );
}

#[test]
fn declared_inner_width_replaces_obsolete_single_character_rows() {
    check(
        include_bytes!("../../samples/issue10858/vertical-scale.hwp"),
        &["봄빛", "바람", "달빛", "별"],
    );
}

fn textbox_lines(node: &RenderNode) -> Option<Vec<String>> {
    if !matches!(node.node_type, RenderNodeType::TextBox) {
        return node.children.iter().find_map(textbox_lines);
    }
    Some(
        node.children
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
            .map(|line| {
                line.children
                    .iter()
                    .filter_map(|run| match &run.node_type {
                        RenderNodeType::TextRun(text) => Some(text.text.as_str()),
                        _ => None,
                    })
                    .collect()
            })
            .collect(),
    )
}

fn check_stored_breaks(inside_extra: i16, paragraph_margin: i32, mixed: bool) {
    let mut core =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue10858/height-only.hwp"))
            .unwrap();
    let mut doc = core.document().clone();
    let Control::Shape(shape) = &mut doc.sections[0].paragraphs[1].controls[0] else {
        panic!("묶음 개체");
    };
    let ShapeObject::Group(group) = shape.as_mut() else {
        panic!("묶음 개체");
    };
    let frame = group.children[1]
        .drawing_mut()
        .unwrap()
        .text_box
        .as_mut()
        .unwrap();
    // 35,080 - 100 - 100 = 34,880 HU. 1 HU 덜 뺀 여백은 4 HU 격자에서 사라진다.
    frame.margin_right -= inside_extra;
    let para = &mut frame.paragraphs[0];
    let style = &mut doc.doc_info.para_shapes[usize::from(para.para_shape_id)];
    style.margin_right = paragraph_margin * 2;
    style.raw_data = None;
    let original = para.text.clone();
    let split = 31;
    para.line_segs[1].text_start = split;
    for line in &mut para.line_segs {
        line.segment_width -= paragraph_margin;
    }
    // 마지막 문단의 저장 폭은 현재 문단 폭과 같다. 앞에 더 좁은 줄을 가진 문단을 둬도
    // 이 문단의 첫 줄 글자 수는 저장 경계 그대로 남아야 한다.
    if mixed {
        let mut second = para.clone();
        for line in &mut second.line_segs {
            line.vertical_pos += 3200;
        }
        for line in &mut para.line_segs {
            line.segment_width = 31000;
        }
        frame.paragraphs.push(second);
    }
    core.set_document(doc);
    let tree = core.build_page_render_tree(0).unwrap();
    let rows = textbox_lines(&tree.root).expect("글상자의 글줄");
    let groups = if mixed { 2 } else { 1 };
    assert_eq!(rows.len(), groups * 2, "{rows:?}");
    assert_eq!(rows.concat(), original.repeat(groups));
    assert_eq!(
        rows[rows.len() - 2].chars().count(),
        split as usize,
        "{rows:?}"
    );
    if mixed {
        assert!(rows[0].chars().count() > split as usize, "{rows:?}");
    }
}

#[test]
fn grid_remainder_does_not_expand_the_paragraph() {
    check_stored_breaks(1, 0, false);
}

#[test]
fn paragraph_margin_is_not_extra_line_width() {
    check_stored_breaks(0, 1000, false);
}

#[test]
fn a_narrower_paragraph_cannot_invalidate_a_sibling_at_full_width() {
    check_stored_breaks(0, 0, true);
}

/// 묶음을 늘인 뒤 저장한 줄은 이미 지금 문단 폭에서 나뉘어 있다. 한/글 인쇄본처럼
/// 그 경계를 지키고 “고용”을 앞 줄로 끌어올리지 않는다.
#[test]
fn expanded_group_keeps_rows_already_wrapped_in_the_current_frame() {
    let doc = DocumentCore::from_bytes(include_bytes!("../../samples/issue8483/research-613.hwp"))
        .unwrap();
    let tree = doc.build_page_render_tree(52).unwrap();
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let rows = nodes
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TextBox))
        .filter_map(|node| textbox_lines(node))
        .find(|rows| rows.iter().any(|row| row.contains("교육위원회 사무국")))
        .expect("승인 및 질 관리 글상자");
    let at = rows
        .iter()
        .position(|row| row.contains("교육위원회 사무국"))
        .unwrap();
    assert!(rows[at].trim_end().ends_with("매니저"), "{rows:?}");
    assert_eq!(rows[at + 1].trim(), "고용", "{rows:?}");
}
