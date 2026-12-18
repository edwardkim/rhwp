//! 관계형·고정형 — 접수대장의 테두리·본문 끝 정렬과 원본 행 수, 선 문자 폭의 관계.
//! 주석 갱신 2026-12-17 22:05 KST (UTC+09:00).
//! 2026-12-17 한글 2024 Print 96 dpi, 색상 경계 보정 전 2px 실루엣.
//! samples/docs1199/venue-register.hwp, pdf/docs1199/venue-register-2024.pdf.
//! 9568626cd6의 1쪽(전체 1쪽, 최저 동일) Native 100.00%, fresh WASM 100.00%.
//! 근거 mydocs/pr/assets/docs1199/{native,wasm}.tsv 및 같은 이름의 PNG.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::document_core::DocumentCore;
use rhwp::renderer::{
    layout::{EmbeddedTextMeasurer, TextMeasurer},
    render_tree::{RenderNode, RenderNodeType as Kind},
    TextStyle,
};

fn register_lines<'a>(node: &'a RenderNode, lines: &mut Vec<(usize, &'a RenderNode)>) {
    if let Kind::TextLine(line) = &node.node_type {
        if let Some(index @ 4..=43) = line.para_index {
            lines.push((index, node));
        }
    }
    for child in &node.children {
        register_lines(child, lines);
    }
}

#[test]
fn register_rules_and_all_rows_share_the_same_edges() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs1199/venue-register.hwp"))
            .unwrap();
    doc.set_hangul2024_compat(true);
    assert_eq!(doc.page_count(), 1);
    let tree = doc.build_page_render_tree(0).unwrap();
    let mut lines = Vec::new();
    register_lines(&tree.root, &mut lines);
    assert_eq!(lines.len(), 40);
    let mut edges = None;
    for (i, (para, line)) in lines.into_iter().enumerate() {
        assert_eq!(para, i + 4);
        let mut text = String::new();
        let mut runs = line.children.iter().filter_map(|n| {
            if let Kind::TextRun(run) = &n.node_type {
                text.push_str(run.display_or_text());
                Some(&n.bbox)
            } else {
                None
            }
        });
        let first = runs.next().unwrap();
        let last = runs.last().unwrap_or(first);
        let (left, right) = edges.get_or_insert((first.x, last.x + last.width));
        assert!(
            (first.x - *left).abs() < 0.1 && (last.x + last.width - *right).abs() < 0.1,
            "문단 {para}의 좌우 끝이 첫 선과 다릅니다"
        );
        match para {
            4 => assert!(text.starts_with('┌') && text.ends_with('┐')),
            6 => assert!(text.starts_with('│') && text.ends_with('┤')),
            10 => assert!(text.starts_with('├') && text.ends_with('┤')),
            11..=42 => assert_eq!(text.trim().replace(' ', ""), "│".repeat(11)),
            43 => assert!(text.starts_with('└') && text.ends_with('┘')),
            _ => assert!(text.starts_with('│') && text.ends_with('│')),
        }
    }
}

#[test]
fn gulimche_double_rules_keep_their_half_em_advance() {
    let style = TextStyle {
        font_family: "GulimChe".into(),
        font_size: 32.0,
        source_font_is_ttf: true,
        ..Default::default()
    };
    let width = |text| EmbeddedTextMeasurer.estimate_text_width(text, &style);
    assert_eq!(width("─│┌"), width("가나다"));
    assert_eq!(width("═║"), width("─"));
}
