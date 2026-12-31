//! 관계형(번호 문단의 줄 경계, 글의 쪽 소속과 순서).
//! 주석 갱신: 2026-12-31 23:20 KST
//!
//! 측정일 2026-12-31, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 85d19f9d92 위의 #11239(f087862b92) Native 다.
//! 전체 489쪽으로 한컴과 같다.
//!
//! - `samples/issue11261/labor_standards_comparative_study.hwp`
//!   ↔ `pdf/issue11261/labor_standards_comparative_study-2020.pdf`:
//!   수정 전 / Native / fresh WASM
//!   214쪽 99.08/100.00/100.00, 241쪽 96.98/100.00/100.00, 273쪽 99.23/100.00/100.00,
//!   332쪽 98.73/100.00/100.00, 361쪽 99.14/100.00/100.00, 375쪽 100.00/100.00/100.00,
//!   376쪽 75.27/100.00/100.00, 377쪽 46.24/100.00/100.00, 378쪽 51.03/100.00/100.00,
//!   379쪽 58.90/100.00/100.00, 380쪽 69.16/100.00/100.00, 381쪽 59.07/98.96/98.96,
//!   382쪽 66.29/100.00/100.00, 383쪽 60.07/100.00/100.00, 384쪽 68.86/100.00/100.00,
//!   385쪽 62.35/100.00/100.00, 386쪽 100.00/100.00/100.00.
//!   전쪽 최저 46.24/98.87/98.90.
//!
//! 증거: `mydocs/pr/assets/issue_11261/{base,native,wasm}/labor_standards_comparative_study_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn source() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11261/labor_standards_comparative_study.hwp");
    std::fs::read(path).expect("원본 읽기")
}

fn load() -> DocumentCore {
    DocumentCore::from_bytes(&source()).expect("문서 열기")
}

/// 원본은 DocInfo를 압축하지 않으므로 글꼴 이름을 길이가 같은 다른 이름으로 바꿔 다시 연다.
fn load_with_unknown_body_face() -> DocumentCore {
    let utf16 =
        |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
    let (from, to) = (utf16("휴먼명조"), utf16("뷁쀍뗽뷁"));
    let mut bytes = source();
    let mut at = 0;
    let mut replaced = 0;
    while let Some(found) = bytes[at..].windows(from.len()).position(|w| w == from) {
        at += found;
        bytes[at..at + to.len()].copy_from_slice(&to);
        at += to.len();
        replaced += 1;
    }
    assert!(replaced > 0, "글꼴 이름을 찾지 못했다");
    let core = DocumentCore::from_bytes(&bytes).expect("글꼴 이름을 바꾼 문서 열기");
    let faces = &core.document().doc_info.font_faces[0];
    assert!(faces.iter().any(|font| font.name == "뷁쀍뗽뷁"));
    assert!(faces.iter().all(|font| font.name != "휴먼명조"));
    core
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
    let core = load_with_unknown_body_face();
    for (page, start) in [
        (214, "VatukolaJointMiningCompany사건에서와같이"),
        (241, "전문가위원회의권고에따라정부가즉시"),
        (273, "17년전채택된현재의헌법이"),
    ] {
        let stored: Vec<String> = core
            .document()
            .sections
            .iter()
            .flat_map(|section| &section.paragraphs)
            .filter(|para| para.line_segs.len() > 1)
            .map(|para| {
                para.text
                    .chars()
                    .zip(&para.char_offsets)
                    .take_while(|(_, offset)| **offset < para.line_segs[1].text_start)
                    .map(|(ch, _)| ch)
                    .filter(|ch| !ch.is_whitespace())
                    .collect()
            })
            .filter(|first: &String| first.starts_with(start))
            .collect();
        assert_eq!(stored.len(), 1, "{page}쪽 번호 문단: {stored:?}");
        let lines = body_lines(&core, page);
        let line = lines
            .iter()
            .find(|line| line.contains(start))
            .unwrap_or_else(|| panic!("{page}쪽 「{start}」 줄: {lines:?}"));
        assert!(
            line.ends_with(&stored[0]),
            "{page}쪽 저장 첫 줄 {}, 그린 줄 {line}",
            stored[0]
        );
    }
}
