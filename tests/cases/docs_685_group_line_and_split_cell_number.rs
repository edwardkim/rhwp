//! 고정형. 문서 #685에서 글자처럼 취급한 묶음 줄, 칸 글에 낀 쪽 새 번호, 나뉜 표 뒤 문단이 한글 인쇄본과 같은 쪽, 같은 기준선에 놓이는지 검사한다. 전체 쪽수와 글줄의 기준선은 인쇄본 PDF에서 읽은 고정형(±2px)이다.
//! 주석 갱신 2027-01-02 09:19 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #685 `environment-policy-forum-report.hwp` 186쪽: 전쪽 최저 Native 99.80%(18쪽)·fresh WASM 99.80%(18쪽); 5쪽 100.00·99.98, 6쪽 100.00·100.00, 87쪽 100.00·100.00, 88쪽 100.00·100.00, 167쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_685_group_line_spacing/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const FORUM: &str = "samples/docs685/environment-policy-forum-report.hwp";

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

/// 묶음 하나만 글자처럼 든 제목 줄은 아래 간격이 줄 높이보다 커도 줄 높이를 모두 차지한다.
#[test]
fn docs_685_group_only_title_line_keeps_its_height() {
    let core = open(FORUM, 186);
    assert_printed(
        &core,
        &[
            (5, "제1장서론", 275.4),
            (5, "제2절향후과제", 842.9),
            (6, "포럼위원구성", 273.8),
            (6, "현행법과개정안의", 326.6),
        ],
    );
}

/// 칸 글 사이의 쪽 새 번호는 줄에 자리를 차지하지 않는다. 그 문단도 저장 줄이 새 쪽 원점에서
/// 시작하는 자리에서 나뉘고, 마지막 줄 간격은 앞 쪽에 남지 않아도 된다.
#[test]
fn docs_685_cell_text_with_a_new_page_number_breaks_at_the_stored_restart() {
    let core = open(FORUM, 186);
    assert_printed(
        &core,
        &[
            (87, "조례로제2항에따른환경기준", 1022.1),
            (88, "고인정할때에는", 179.5),
            (88, "보다확대", 194.9),
            (88, "보다확대", 219.5),
        ],
    );
}

/// 이어진 표의 마지막 조각 뒤 문단은 표 바깥 여백과 기준 줄 간격을 한 번만 지난다.
#[test]
fn docs_685_text_after_the_last_table_fragment_is_spaced_once() {
    let core = open(FORUM, 186);
    assert_printed(&core, &[(167, "조건하에사업자정보공개", 1009.0)]);
}

/// 9pt `KoPub돋움체 Medium` 쪽번호의 기준선은 글꼴의 내림 250/1000em 만큼 글자 칸 아래끝에서 올라온다.
#[test]
fn docs_685_page_number_uses_the_kopub_descent() {
    let core = open(FORUM, 186);
    let found = baselines(&core, 4, "4");
    assert!(
        matches!(found.as_slice(), [y] if (y - 103.52).abs() <= 1.0),
        "4쪽 쪽번호: {found:?} ≠ 103.52"
    );
}
