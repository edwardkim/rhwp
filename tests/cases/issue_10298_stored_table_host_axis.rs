//! 관계형 — [#10298] 넘어간 캡션 표 이월·캡션 사다리 앞 간격, 빈 host 표 바깥 위 여백, 줄 아래 그림의 쪽 원점, reset 앞 줄의 쪽 소속. 쪽수는 고정형.
//! 주석 갱신 2026-12-14 19:10 +0900.
//! 측정 2026-12-14, `scripts/visual_sweep.py --silhouette-only` raw 실루엣(2px 이웃, 96 DPI),
//! 한/글 2020 Print 120쪽 대 rhwp 120쪽. 대상 쪽 Native / fresh WASM:
//! 36쪽 100.00/100.00, 39쪽 99.65/99.68, 40~43쪽 99.97 이상/99.97 이상, 56쪽 99.00/98.99,
//! 97쪽 100.00/100.00, 98쪽 100.00/100.00, 110쪽 100.00/100.00.
//! 전쪽 최저 Native 91.79(1쪽)·WASM 92.00(1쪽) — 1·75쪽은 문서 글꼴('태 가는 헤드라인T',
//! 'HCI Poppy', '한양신명조') 부재로 글자 모양만 다른 글꼴 예외, 나머지 쪽 98 이상.
//! 증거: `mydocs/pr/assets/issue_10298/{native,wasm}/nqf_framework_study_silhouette.tsv`,
//! `mydocs/pr/assets/issue_10298/{review,overlay}/`, `font_mismatch_evidence.json`.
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
    section_lines(root, 1, true)
}

/// 한 구역의 본문 줄을 위에서부터. `visible` 이면 글자가 있는 줄만.
fn section_lines(
    root: &RenderNode,
    section: usize,
    visible: bool,
) -> Vec<(&TextLineNode, BoundingBox)> {
    let mut lines: Vec<(&TextLineNode, BoundingBox)> = nodes(root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line)
                if line.section_index == Some(section)
                    && (!visible || nodes(node).iter().any(|child| {
                        matches!(&child.node_type, RenderNodeType::TextRun(run) if !run.text.trim().is_empty())
                    })) =>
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

fn table_of(root: &RenderNode, section: usize, para: usize) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.section_index == Some(section) && table.para_index == Some(para))
        })
        .map(|node| node.bbox.clone())
        .expect("표")
}

fn line_of(root: &RenderNode, section: usize, para: usize, line: u32) -> Option<BoundingBox> {
    section_lines(root, section, false)
        .into_iter()
        .find(|(node, _)| {
            node.caption_owner.is_none()
                && node.para_index == Some(para)
                && node.line_index == Some(line)
        })
        .map(|(_, bbox)| bbox)
}

#[test]
fn page_hide_host_table_keeps_outer_top_margin() {
    // 110쪽 구역 2 문단 161: 쪽 감추기 + 자리차지 표(오프셋 0, 위 여백 283)만 있는 빈 host.
    // 문단 160 첫 줄 vpos 17196 + lh 1100 + ls 936 = 문단 161 시작 19232,
    // 다음 문단 162 vpos 40726 = 19232 + 283 + 표 20928 + 283 → 표 위끝 = 문단 시작 + 283.
    let root = core().build_page_render_tree(109).expect("110쪽").root;
    let line = line_of(&root, 2, 160, 0).expect("문단 160 첫 줄");
    let table = table_of(&root, 2, 161);
    let expected = line.y + (1100.0 + 936.0 + 283.0) * PX_PER_HU;
    assert!(
        (table.y - expected).abs() <= TOLERANCE_PX,
        "문단 161 표 위끝 {:.2}px, 문단 시작 + 바깥 위 여백 {expected:.2}px",
        table.y
    );
}

#[test]
fn mid_page_float_table_keeps_outer_top_margin() {
    // 56쪽 구역 1 문단 212: 쪽 중간 빈 host 의 위 캡션 자리차지 표(오프셋 2490, 위 여백 283).
    // 문단 211 마지막 줄 vpos 26040 + 1100 + 660 = 문단 212 시작 27800(저장 vpos 28500 − 앞 간격 700).
    // 캡션 저장 줄 vpos 700 + lh 1000 = 캡션 높이 1700, 캡션 간격 850 뒤가 표 본체 위끝.
    let root = core().build_page_render_tree(55).expect("56쪽").root;
    let line = line_of(&root, 1, 211, 6).expect("문단 211 마지막 줄");
    let table = table_of(&root, 1, 212);
    let expected = line.y + (1100.0 + 660.0 + 2490.0 + 283.0 + 1700.0 + 850.0) * PX_PER_HU;
    assert!(
        (table.y - expected).abs() <= TOLERANCE_PX,
        "문단 212 표 위끝 {:.2}px, 문단 시작 + 오프셋 + 바깥 위 여백 {expected:.2}px",
        table.y
    );
}

#[test]
fn mid_page_float_table_with_zero_offset_keeps_the_stored_anchor() {
    // 56쪽 표에서 오프셋만 0으로 만든 관계형 대조군이다.
    // 양의 오프셋을 해석하는 갈래가 오프셋 없는 저장 앵커에 여백을 다시 더하면 실패한다.
    let mut core = core();
    let mut document = core.document().clone();
    let host = &mut document.sections[1].paragraphs[212];
    let table = host
        .controls
        .iter_mut()
        .find_map(|control| match control {
            rhwp::model::control::Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("문단 212 표");
    assert_eq!(table.common.vertical_offset, 2490);
    table.common.vertical_offset = 0;
    core.set_document(document);

    let root = core.build_page_render_tree(55).expect("56쪽").root;
    let line = line_of(&root, 1, 211, 6).expect("문단 211 마지막 줄");
    let table = table_of(&root, 1, 212);
    let expected = line.y + (1100.0 + 660.0 + 1700.0 + 850.0) * PX_PER_HU;
    assert!(
        (table.y - expected).abs() <= TOLERANCE_PX,
        "오프셋 없는 표 위끝 {:.2}px, 저장 앵커와 위 캡션을 따른 위끝 {expected:.2}px",
        table.y
    );
}

#[test]
fn page_top_picture_frame_closes_caption_at_stored_line() {
    // 36쪽 구역 1 문단 109: 쪽 첫 문단(앞 간격 700 = 첫 줄 vpos), 줄 아래 그림(오프셋 2017,
    // 높이 29580). 다음 저장 줄 31597 = 2017 + 29580 → 쪽 원점 0.
    // 캡션 문단 111 vpos 33097 = 31597 + 문단 110 줄(500 + 300) + 앞 간격 700.
    let root = core().build_page_render_tree(35).expect("36쪽").root;
    let picture = nodes(&root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Image(image)
                if image.section_index == Some(1) && image.para_index == Some(109))
        })
        .map(|node| node.bbox.clone())
        .expect("문단 109 그림");
    let caption = line_of(&root, 1, 111, 0).expect("문단 111 캡션 줄");
    let expected = picture.y + (29580.0 + 500.0 + 300.0 + 700.0) * PX_PER_HU;
    assert!(
        (caption.y - expected).abs() <= TOLERANCE_PX,
        "문단 111 줄 위끝 {:.2}px, 그림 위끝 + 그림 + 문단 110 + 앞 간격 {expected:.2}px",
        caption.y
    );
}

#[test]
fn line_before_reset_stays_when_next_line_holds_inline_picture() {
    // 구역 2 문단 92: 공백 줄 0(vpos 40736, lh 17989, th 800) + reset 줄 1(vpos 0, 글자처럼 그림).
    // 한/글은 줄 0 을 97쪽 끝에, 그림 줄을 98쪽 첫머리에 둔다.
    let core = core();
    let page97 = core.build_page_render_tree(96).expect("97쪽").root;
    assert!(
        line_of(&page97, 2, 92, 0).is_some(),
        "문단 92 줄 0 은 97쪽에 남는다"
    );
    let page98 = core.build_page_render_tree(97).expect("98쪽").root;
    assert!(
        line_of(&page98, 2, 92, 0).is_none(),
        "98쪽에는 문단 92 줄 0 이 없다"
    );
    let first = section_lines(&page98, 2, false)
        .into_iter()
        .next()
        .map(|(line, _)| (line.para_index, line.line_index));
    assert_eq!(
        first,
        Some((Some(92), Some(1))),
        "98쪽 첫 줄은 그림 reset 줄"
    );
}
