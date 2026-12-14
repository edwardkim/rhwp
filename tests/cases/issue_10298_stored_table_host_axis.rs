//! 관계형 — [#10298] 넘어간 캡션 표의 이월 판정 축과 캡션 저장 사다리의 앞 간격. 쪽수는 고정형.
//! __MEASURE__
//!
//! 원본 `samples/issue10298/nqf_framework_study.hwp`(HWP 5.0, 120쪽, 교육부 공개 연구보고서,
//! 한/글 2010 저장)와 같은 원본의 한/글 2020 Print `pdf/issue10298/nqf_framework_study-hancom2020.pdf`.
//! 기대값은 저장값(HWPUNIT)과 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   구역 1 문단 129: 빈 host(저장 줄 vpos 44680, 앞 간격 700) + 캡션 표(위 캡션, 바깥 여백 141)
//!     캡션: 빈 줄 (vpos 0, lh 100, ls 80) → 제목 줄 vpos 880 = 180 + 앞 간격 700, lh 1000
//!     캡션 간격 850, 표 높이 18614
//!   문단 130: 빈 줄 vpos 46980(38쪽), 문단 131: 빈 줄 vpos 21626 = 141 + 1880 + 850 + 18614 + 141
//!   문단 132: vpos 22486 = 21626 + 100 + 60 + 앞 간격 700
//!   → 한/글 2020 Print 39쪽: 표만 넘어가고 문단 131 은 표 바깥 상자 아래끝에서 다시 시작,
//!     제목 줄 위끝 = 캡션 위끝 + 880. 쪽 첫 줄은 저장 되감김 그대로
//!     (40쪽 문단 136, 41쪽 문단 140 셋째 줄, 42쪽 문단 148, 43쪽 문단 151 일곱째 줄).
//! ```
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextLineNode};

const SAMPLE: &str = "samples/issue10298/nqf_framework_study.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 120;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(9.3px)보다 작다.
const TOLERANCE_PX: f64 = 0.5;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("원문 읽기")).expect("원문 열기");
    assert_eq!(
        core.page_count(),
        PRINT_PAGE_COUNT,
        "독립 Print 의 전체 쪽수"
    );
    core
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

/// 글자가 있는 본문(구역 1) 줄을 위에서부터.
fn body_lines(root: &RenderNode) -> Vec<(&TextLineNode, BoundingBox)> {
    let mut lines: Vec<(&TextLineNode, BoundingBox)> = nodes(root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line)
                if line.section_index == Some(1)
                    && nodes(node).iter().any(|child| {
                        matches!(&child.node_type, RenderNodeType::TextRun(run) if !run.text.trim().is_empty())
                    }) =>
            {
                Some((line, node.bbox.clone()))
            }
            _ => None,
        })
        .collect();
    lines.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    lines
}

fn table_129(root: &RenderNode) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(129)))
        .map(|node| node.bbox.clone())
        .expect("문단 129 표")
}

#[test]
fn deferred_caption_table_restarts_successor_at_frame_bottom() {
    let core = core();
    let root = core.build_page_render_tree(38).expect("39쪽").root;
    let table = table_129(&root);
    let lines = body_lines(&root);
    let source = lines
        .iter()
        .find(|(line, _)| line.caption_owner.is_none() && line.para_index == Some(132))
        .map(|(_, bbox)| bbox.clone())
        .expect("39쪽 문단 132 줄");
    // 표 아래끝 + 바깥 아래 141 = 문단 131 줄(100 + 60) → 문단 132 앞 간격 700.
    let expected = table.y + table.height + (141.0 + 100.0 + 60.0 + 700.0) * PX_PER_HU;
    assert!(
        (source.y - expected).abs() <= TOLERANCE_PX,
        "문단 132 줄 위끝 {:.2}px, 표 바깥 상자 아래 저장 사다리 {expected:.2}px",
        source.y
    );
    // 쪽 첫 글줄은 저장 되감김을 따른다(앞 쪽 줄이 한 줄씩 밀려오지 않는다).
    for (page, para, line_index) in [(39, 136, 0), (40, 140, 3), (41, 148, 0), (42, 151, 6)] {
        let root = core.build_page_render_tree(page).expect("쪽").root;
        let (first, _) = body_lines(&root).into_iter().next().expect("첫 글줄");
        assert_eq!(
            (first.para_index, first.line_index),
            (Some(para), Some(line_index)),
            "{}쪽 첫 글줄",
            page + 1
        );
    }
}

#[test]
fn caption_stored_ladder_keeps_title_at_stored_line_top() {
    let root = core().build_page_render_tree(38).expect("39쪽").root;
    let table = table_129(&root);
    let title = body_lines(&root)
        .into_iter()
        .find(|(line, _)| line.caption_owner.is_some())
        .map(|(_, bbox)| bbox)
        .expect("표 캡션 제목 줄");
    // 캡션 위끝 = 표 위끝 - (캡션 높이 1880 + 캡션 간격 850), 제목 줄 위끝 = 캡션 위끝 + 880.
    let expected = table.y - (1880.0 + 850.0 - 880.0) * PX_PER_HU;
    assert!(
        (title.y - expected).abs() <= TOLERANCE_PX,
        "캡션 제목 줄 위끝 {:.2}px, 캡션 위끝 + 저장 vpos 880 {expected:.2}px",
        title.y
    );
}
