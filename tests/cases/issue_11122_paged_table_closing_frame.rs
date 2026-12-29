//! 관계형(끝 조각 아래끝과 뒤 문단의 저장 위치) — 세 쪽 이상 이어진 표의 끝 조각(#11122).
//! 주석 갱신: 2026-12-29 17:16 KST
//!
//! 측정일 2026-12-29, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 61eb762bc3 과 소스가 같은 3142bedbc2 의 Native 다. 전체 6쪽으로 한컴과 같다.
//!
//! - `samples/issue11122/pension_press.hwp`(금융위 공개 보도자료)
//!   ↔ `pdf/issue11122/pension_press-2020.pdf`:
//!   6쪽 수정 전 77.76, 수정 후 Native 100.00, fresh WASM 100.00
//! - 전쪽 최저는 Native 99.35, fresh WASM 99.37 이다(둘 다 5쪽).
//!
//! 증거: `mydocs/pr/assets/issue_11122/{devel,native,wasm}/pension_press_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const HU_PER_PX: f64 = 7200.0 / 96.0;
/// 본문 전체를 담은 2행 표의 문단과 그 뒤 빈 문단.
const TABLE_PARA: usize = 5;
const NEXT_PARA: usize = 6;
/// 표가 끝나는 쪽(0부터).
const LAST_PAGE: u32 = 5;

fn load() -> DocumentCore {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/issue11122/pension_press.hwp"
    ))
    .expect("원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 열기")
}

/// 마지막 쪽에서 (본문 상자, 표의 끝 조각 상자, 조각 안 마지막 글줄 아래끝).
fn closing_fragment(core: &DocumentCore) -> (BoundingBox, BoundingBox, f64) {
    fn body(node: &RenderNode) -> Option<BoundingBox> {
        if matches!(node.node_type, RenderNodeType::Body { .. }) {
            return Some(node.bbox);
        }
        node.children.iter().find_map(body)
    }
    fn table(node: &RenderNode) -> Option<&RenderNode> {
        if let RenderNodeType::Table(found) = &node.node_type {
            if found.para_index == Some(TABLE_PARA) {
                return Some(node);
            }
        }
        node.children.iter().find_map(table)
    }
    fn last_line(node: &RenderNode, bottom: &mut f64) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            *bottom = bottom.max(node.bbox.y + node.bbox.height);
        }
        for child in &node.children {
            last_line(child, bottom);
        }
    }
    let tree = core.build_page_render_tree(LAST_PAGE).expect("렌더 트리");
    let fragment = table(&tree.root).expect("표의 끝 조각");
    let mut ink = 0.0;
    last_line(fragment, &mut ink);
    (body(&tree.root).expect("본문"), fragment.bbox, ink)
}

/// 뒤 문단의 저장 위치만 옮긴 문서.
fn with_next_paragraph_moved(delta: i32) -> DocumentCore {
    let mut document = load().document().clone();
    document.sections[0].paragraphs[NEXT_PARA].line_segs[0].vertical_pos += delta;
    let mut edited = DocumentCore::new_empty();
    edited.set_document(document);
    edited
}

/// 여섯 쪽에 이어진 표의 끝 조각은 선언 높이에서 앞 조각들을 뺀 나머지로 닫히고, 그 아래끝은
/// 뒤 문단의 저장 위치에서 바깥 아래 여백만큼 위다.
#[test]
fn closing_fragment_reaches_the_stored_origin_of_the_next_paragraph() {
    let core = load();
    let paragraphs = &core.document().sections[0].paragraphs;
    let Some(Control::Table(table)) = paragraphs[TABLE_PARA].controls.first() else {
        panic!("본문 표")
    };
    let next = paragraphs[NEXT_PARA].line_segs[0].vertical_pos;
    let stored_end = f64::from(next - i32::from(table.outer_margin_bottom)) / HU_PER_PX;

    let (body, fragment, ink) = closing_fragment(&core);
    let bottom = fragment.y + fragment.height;
    assert!(
        (bottom - body.y - stored_end).abs() <= 1.0,
        "끝 조각 아래끝 {:.2}, 저장 위치 {stored_end:.2}",
        bottom - body.y
    );
    assert!(
        bottom - ink > 20.0,
        "마지막 글줄 {ink:.2} 아래에 남은 선언 높이가 빈 띠로 남는다: {bottom:.2}"
    );
}

/// 반례: 가운데 조각들이 쪽 전체 상자의 정수 배로 나뉘지 않으면 뒤 문단의 저장 위치는 이
/// 조각의 끝을 말하지 않는다. 내용 높이로 닫는다.
#[test]
fn an_unbalanced_successor_does_not_stretch_the_fragment() {
    for delta in [-1500, 1500] {
        let (_, fragment, ink) = closing_fragment(&with_next_paragraph_moved(delta));
        let gap = fragment.y + fragment.height - ink;
        assert!(gap < 20.0, "{delta}: 마지막 글줄 아래 {gap:.2}");
    }
}

/// 저장 위치의 산술 관계가 같아도 뒤 문단이 본문을 담으면 빈 종료 표식이 아니다.
#[test]
fn successor_with_text_does_not_supply_a_closing_frame() {
    let mut document = load().document().clone();
    let next = &mut document.sections[0].paragraphs[NEXT_PARA];
    assert!(next.text.trim().is_empty());
    next.text = "글".to_owned();
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    let (_, fragment, ink) = closing_fragment(&core);
    let gap = fragment.y + fragment.height - ink;
    assert!(gap < 20.0, "뒤 글을 빈 종료 표식으로 판단했다: {gap:.2}");
}
