//! 고정형. 문서 #841에서 구역 끝 빈 문단의 단 나누기가 저장된 빈 쪽을 열고, 통째로 놓인 표의 칸 각주가 표 아래 호스트 줄을 덮지 않는지 검사한다. 전체 쪽수와 글줄의 기준선은 인쇄본 PDF에서 읽은 고정형(±2px)이다.
//! 주석 갱신 2027-01-02 09:19 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #841 `ip-development-cooperation-study.hwp` 285쪽: 전쪽 최저 Native 98.90%(70쪽)·fresh WASM 98.89%(70쪽); 4쪽 100.00·100.00, 5쪽 99.98·99.98, 128쪽 100.00·100.00, 129쪽 99.99·99.99.
//! 증거: mydocs/pr/assets/issue_685_group_line_spacing/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const ODA: &str = "samples/docs841/ip-development-cooperation-study.hwp";

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn runs(core: &DocumentCore, number: u32) -> Vec<(TextRunNode, BoundingBox)> {
    fn collect(node: &RenderNode, found: &mut Vec<(TextRunNode, BoundingBox)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            found.push((run.clone(), node.bbox));
        }
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

/// 쪽에서 `needle`(빈칸 없는 글)이 시작하는 줄들의 기준선.
fn baselines(core: &DocumentCore, number: u32, needle: &str) -> Vec<f64> {
    let mut text = String::new();
    let mut owners = Vec::new();
    for (run, bbox) in runs(core, number) {
        for ch in run.text.chars().filter(|ch| !ch.is_whitespace()) {
            text.push(ch);
            owners.extend(std::iter::repeat_n(bbox.y + run.baseline, ch.len_utf8()));
        }
    }
    text.match_indices(needle)
        .map(|(at, _)| owners[at])
        .collect()
}

/// 인쇄본의 (쪽, 글, 기준선 px)과 견준다.
fn assert_printed(core: &DocumentCore, printed: &[(u32, &str, f64)]) {
    let mut wrong = Vec::new();
    for &(page, needle, expected) in printed {
        let found = baselines(core, page, needle);
        if !found.iter().any(|y| (y - expected).abs() <= 2.0) {
            wrong.push(format!("{page}쪽 {needle}: {found:?} ≠ {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 구역 끝 빈 문단의 [단 나누기]가 저장 좌표에서 쪽 위로 되감겼으면 한/글은 빈 쪽을 연다.
#[test]
fn docs_841_column_break_at_the_section_end_opens_a_blank_page() {
    let core = open(ODA, 285);
    assert!(runs(&core, 4)
        .iter()
        .all(|(run, _)| run.text.trim().is_empty()));
    assert_printed(&core, &[(5, "요약", 159.4), (5, "□연구의필요성", 248.7)]);
}

/// 칸 각주 23을 더하면 각주 영역이 표 아래 빈 호스트 줄을 덮으므로 각주만 다음 쪽으로 간다.
#[test]
fn docs_841_cell_note_that_would_cover_the_host_line_moves_on() {
    let core = open(ODA, 285);
    assert_printed(
        &core,
        &[
            (128, "한공여자의원조를", 898.6),
            (128, "InternationalAidTransparencyInitiative", 1007.2),
            (129, "공여국보고시스템", 933.1),
            (129, "모니터링과평가", 1007.2),
        ],
    );
    assert!(baselines(&core, 128, "공여국보고시스템").is_empty());
}
