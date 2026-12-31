//! 관계형(번호 문단의 줄 경계, 글의 쪽 소속과 순서).
//! 측정 기록은 증거와 함께 채운다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11261/labor_standards_comparative_study.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// 본문의 글줄을 그린 순서대로 모은다. 공백은 뺀다.
fn body_lines(core: &DocumentCore, page: u32) -> Vec<String> {
    let root = core
        .build_page_render_tree(page - 1)
        .expect("렌더 트리")
        .root;
    let body = root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("본문");
    let mut lines = Vec::new();
    walk(body, &mut |node| {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            let mut text = String::new();
            walk(node, &mut |child| {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    text.extend(run.text.chars().filter(|c| !c.is_whitespace()));
                }
            });
            if !text.is_empty() {
                lines.push(text);
            }
        }
    });
    lines
}

/// 번호 문단의 줄은 저장 줄이 아니라 한컴 인쇄본과 같은 글자에서 나뉜다. 376쪽 4)는 저장된
/// 두 줄이 한 줄로 들어가고, 241쪽 3)은 줄 수가 같은 채 경계만 옮겨진다.
#[test]
fn numbered_paragraphs_break_on_the_hancom_line() {
    let core = load();
    for (page, start, end) in [
        (241, "3)정부가", "헌법의개정을포함한입"),
        (376, "4)일당사자의", "처벌(노동법제510조2항)."),
        (376, "5)10일간의", "파업일수에해당하는임"),
    ] {
        let lines = body_lines(&core, page);
        let line = lines
            .iter()
            .find(|line| line.starts_with(start))
            .unwrap_or_else(|| panic!("{page}쪽 「{start}」 줄: {lines:?}"));
        assert!(line.ends_with(end), "{page}쪽 줄 끝: {line}");
    }
}

/// 번호 문단이 한 줄 줄면 뒤의 저장된 쪽 경계도 다시 정한다. 376~384쪽의 마지막 글줄이 한컴과
/// 같고, 385쪽에서 저장된 쪽 배치로 돌아온다.
#[test]
fn pages_after_a_refilled_number_end_on_the_hancom_line() {
    let core = load();
    for (page, tail) in [
        (375, "의지속적인태만의사례로언급하기로결정함."),
        (376, "강제중재"),
        (377, "순응을요구한다는핑계로결사의자유와파업권의행사를보"),
        (378, "공익사업연맹들이민간부문단체들을"),
        (379, "음."),
        (380, "노조원들의민주적권리를지키는기"),
        (381, "계속되도록허용되어야할파업의기간을고"),
        (382, "사용자위원단"),
        (383, "정부대표는자국의결백이증명될수있도록"),
        (384, "그들의권리에대한침해이며노조권행사를"),
        (385, "정부가취한긍정적인조치들은주목할만한것이라고평가함."),
    ] {
        let lines = body_lines(&core, page);
        let last = lines.last().expect("글줄");
        assert!(last.ends_with(tail), "{page}쪽 마지막 줄: {last}");
    }
}

/// 글머리표 문단과 일반 문단은 저장 줄을 그대로 쓴다(대조군).
#[test]
fn bullet_and_plain_paragraphs_keep_their_stored_rows() {
    let core = load();
    let lines = body_lines(&core, 241);
    for end in [
        "콜롬비아에",
        "보다복잡한상황",
        "노동,사회보장정책모두에부정",
        "경제의핵심부문들",
        "조합원암살이줄어들었다는사실이반드시발전적인것이라고생",
    ] {
        assert!(
            lines.iter().any(|line| line.ends_with(end)),
            "241쪽 「{end}」로 끝나는 줄: {lines:?}"
        );
    }
}

/// 폭 자료가 없는 글꼴의 번호 문단은 저장 줄을 그대로 쓴다. 어림한 폭으로 다시 채우면 한컴과
/// 다른 글자에서 나뉜다(-윤명조120을 쓴 보고서에서 세 줄 문단이 두 줄이 됐다).
#[test]
fn numbered_paragraphs_without_font_metrics_keep_their_stored_rows() {
    let mut core = load();
    let mut document = core.document().clone();
    for font in document.doc_info.font_faces.iter_mut().flatten() {
        font.name = "폭자료없는글꼴".to_string();
        font.alt_name = None;
        font.subst_font = None;
    }
    core.set_document(document);
    let stored = core
        .document()
        .sections
        .iter()
        .flat_map(|section| &section.paragraphs)
        .find(|para| para.text.starts_with("일 당사자의 단체협약 철회"))
        .expect("번호 문단");
    assert_eq!(stored.line_segs.len(), 2, "저장 줄 수");
    let first: String = stored
        .text
        .chars()
        .zip(&stored.char_offsets)
        .take_while(|(_, offset)| **offset < stored.line_segs[1].text_start)
        .map(|(ch, _)| ch)
        .filter(|ch| !ch.is_whitespace())
        .collect();
    let lines: Vec<_> = (375..=377)
        .flat_map(|page| body_lines(&core, page))
        .collect();
    let line = lines
        .iter()
        .find(|line| line.contains("일당사자의단체협약철회"))
        .expect("번호 문단 첫 줄");
    assert!(line.ends_with(&first), "저장 첫 줄 {first}, 그린 줄 {line}");
}
