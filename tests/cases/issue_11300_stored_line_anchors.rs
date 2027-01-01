//! 관계형(저장 줄 사다리와 표·차트·뒤 문단의 자리).
//! 주석 갱신: 2027-01-01 14:34 KST
//!
//! 측정일 2027-01-01, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 Print 다.
//! 수정 전은 devel e88f5eb739 Native 다. 값은 수정 전 / Native / fresh WASM.
//!
//! - `samples/issue11300/legislative_capacity_study.hwp`
//!   ↔ `pdf/issue11300/legislative_capacity_study-2020.pdf`(295쪽):
//!   1쪽 0.00/99.27/99.12, 234쪽 63.84/100.00/100.00, 235쪽 49.53/100.00/100.00, 239쪽 57.18/100.00/100.00,
//!   전쪽 최저 0.00/99.27/99.12.
//!
//! 증거: `mydocs/pr/assets/issue_11300/{base,native,wasm}/<문서>_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use std::sync::OnceLock;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const STUDY: &str = "samples/issue11300/legislative_capacity_study.hwp";

fn bytes() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    BYTES.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(STUDY);
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    })
}

fn open() -> DocumentCore {
    let core = DocumentCore::from_bytes(bytes()).expect("open");
    assert_eq!(core.page_count(), 295, "한컴 2020 Print 295쪽");
    core
}

fn px(hwpunit: i32) -> f64 {
    f64::from(hwpunit) / 75.0
}

fn near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{what}: {actual} != {expected}"
    );
}

fn find(node: &RenderNode, matches: &dyn Fn(&RenderNode) -> bool) -> Option<BoundingBox> {
    if matches(node) {
        return Some(node.bbox);
    }
    // 칸 안의 줄과 표는 따로 센 문단 번호를 쓴다.
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        return None;
    }
    node.children.iter().find_map(|child| find(child, matches))
}

fn body(root: &RenderNode) -> &RenderNode {
    root.children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("본문")
}

fn line(root: &RenderNode, para: usize) -> BoundingBox {
    find(body(root), &|node| {
        matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(para))
    })
    .unwrap_or_else(|| panic!("문단 {para} 줄"))
}

fn table(root: &RenderNode, para: usize) -> BoundingBox {
    find(body(root), &|node| {
        matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para))
    })
    .unwrap_or_else(|| panic!("문단 {para} 표"))
}

/// 1쪽: 구역을 여는 문단은 공백과 자리차지 표뿐이다. 저장 줄이 표 바깥 상자의 끝이므로 표는
/// 본문 위끝에서 시작하고, 그 줄과 뒤 문단은 저장 사다리대로 놓인다.
#[test]
fn whitespace_host_opens_the_page_with_its_table() {
    let core = open();
    let paragraphs = &core.document().sections[0].paragraphs;
    let stored = |para: usize| paragraphs[para].line_segs[0].vertical_pos;
    assert!(!paragraphs[0].text.is_empty() && paragraphs[0].text.trim().is_empty());

    let tree = core.build_page_render_tree(0).unwrap();
    let top = body(&tree.root).bbox.y;
    let cover = table(&tree.root, 0);
    // 표 바깥 상자 = 저장 줄. 위·아래 여백은 283 HWPUNIT으로 같다.
    near(
        cover.y - top,
        px(stored(0)) - cover.height - px(283),
        "표지 표",
    );
    for para in [0, 1, 3, 8] {
        near(line(&tree.root, para).y - top, px(stored(para)), "저장 줄");
    }
}

/// 234쪽: 앞 쪽에서 이어진 표 조각의 끝이 다음 빈 문단의 저장 줄이다. 그 문단의 표는 저장 줄에서
/// 문단 앞 간격을 뺀 자리를 기준으로 놓이고, 뒤 문단의 저장 줄에서 바깥 상자가 끝난다.
/// 쪽 끝 표는 남은 자리에 들어가는 두 행을 모두 이 쪽에 둔다.
#[test]
fn table_after_a_continued_fragment_uses_the_stored_line() {
    let core = open();
    let paragraphs = &core.document().sections[0].paragraphs;
    let stored = |para: usize| paragraphs[para].line_segs[0].vertical_pos;
    let tree = core.build_page_render_tree(233).unwrap();
    let top = body(&tree.root).bbox.y;
    let (continued, whole, last) = (
        table(&tree.root, 1992),
        table(&tree.root, 1993),
        table(&tree.root, 1994),
    );
    near(
        continued.y + continued.height + px(141) - top,
        px(stored(1993)),
        "이어진 조각",
    );
    // 앞 간격 1416, 세로 오프셋 2584, 바깥 위 여백 141 HWPUNIT.
    near(
        whole.y - top,
        px(stored(1993) - 1416 + 2584 + 141),
        "이어진 조각 뒤 표",
    );
    near(
        whole.y + whole.height + px(141) - top,
        px(stored(1994)),
        "표 바깥 상자의 끝",
    );
    near(last.height, px(5256), "쪽 끝 표의 첫 조각");

    let next = core.build_page_render_tree(234).unwrap();
    near(
        line(&next.root, 1996).y - body(&next.root).bbox.y,
        px(stored(1996)),
        "다음 쪽 본문",
    );
}

/// 239쪽: 자리차지 표와 글자처럼 취급한 차트만 있는 문단의 저장 줄은 표 아래 빈 줄과 차트 줄이다.
/// 차트는 둘째 줄에 놓이고 첫 줄 들여쓰기를 받지 않으며, 뒤 문단은 차트 줄 아래에서 시작한다.
#[test]
fn inline_chart_keeps_its_own_line_below_the_table() {
    let core = open();
    let paragraphs = &core.document().sections[0].paragraphs;
    let [pushed, chart_line] = paragraphs[2023].line_segs.as_slice() else {
        panic!("저장 줄 두 개");
    };
    let tree = core.build_page_render_tree(238).unwrap();
    let body_box = body(&tree.root).bbox;
    let chart = find(body(&tree.root), &|node| {
        matches!(&node.node_type, RenderNodeType::RawSvg(_))
    })
    .expect("차트");
    near(chart.y - body_box.y, px(chart_line.vertical_pos), "차트 줄");
    near(chart.x, body_box.x, "차트 왼쪽 끝");
    let above = table(&tree.root, 2023);
    assert!(
        above.y + above.height <= body_box.y + px(pushed.vertical_pos) + 0.5
            && above.y + above.height < chart.y,
        "{above:?} {chart:?}"
    );
    for para in [2024, 2025] {
        near(
            line(&tree.root, para).y - body_box.y,
            px(paragraphs[para].line_segs[0].vertical_pos),
            "차트 뒤 문단",
        );
    }
    assert!(chart.y + chart.height <= line(&tree.root, 2024).y + 0.5);
}
