//! 고정형. 문서 #618에서 칸 안 번호 문단의 다시 채운 줄과, 다음 쪽으로 넘어간 칸 안 그림 뒤의 줄이 한글 인쇄본과 같은 쪽, 같은 기준선에 놓이는지 검사한다. 전체 쪽수와 글줄의 기준선은 인쇄본 PDF에서 읽은 고정형(±2px)이다.
//! 주석 갱신 2027-01-02 09:19 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #618 `moral-curriculum-draft-report.hwp` 204쪽: 전쪽 최저 Native 98.01%(154쪽)·fresh WASM 98.01%(154쪽); 52쪽 100.00·100.00, 138쪽 100.00·100.00, 153쪽 100.00·100.00, 154쪽 98.01·98.01, 155쪽 99.03·99.05, 156쪽 100.00·100.00, 157쪽 100.00·100.00.
//! `1342000_edu_curriculum_map.hwp`(교육과정 지도, 415쪽)는 294·295쪽 Native·fresh WASM 모두 100.00%(바뀐 14쪽만 쟀고 모두 100.00%).
//! 증거: mydocs/pr/assets/issue_685_group_line_spacing/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const MORAL: &str = "samples/docs618/moral-curriculum-draft-report.hwp";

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

/// 번호 문단은 첫 줄이 저장한 그대로여도 끝까지 다시 채운다. 저장 줄은 열다섯, 인쇄 줄은 열여섯이다.
#[test]
fn docs_618_numbered_cell_paragraph_is_filled_again() {
    let core = open(MORAL, 204);
    assert_printed(
        &core,
        &[
            (153, "실적의의파악하기", 195.5),
            (153, "습니다.", 472.6),
            (153, "경험과학적논의를", 984.0),
            (154, "기술은현대의", 153.0),
            (154, "부록4-②", 313.3),
        ],
    );
}

/// 칸 안 자리차지 그림이 남은 자리에 들지 않으면 그림만 다음 쪽으로 가고, 뒤 빈 줄은 앞 쪽에 남는다.
#[test]
fn docs_618_lines_after_a_moved_cell_picture_stay_on_the_page() {
    let core = open(MORAL, 204);
    assert_printed(
        &core,
        &[
            (155, "부록4-③", 803.6),
            (155, "견이라저의", 991.2),
            (156, "려고등장하였다는", 984.0),
            (157, "대적지향을", 153.0),
        ],
    );
}

/// 다시 채운 번호 문단이 저장 줄과 같은 경계를 내면 저장한 쪽 되감김을 지킨다. 세 줄 가운데 두 줄이
/// 앞쪽에 남고 셋째 줄이 다음 쪽을 연다.
#[test]
fn docs_618_refilled_cell_paragraph_keeps_its_stored_page_break() {
    let core = open(
        "mydocs/pr/assets/issue7445/education-curriculum-map/1342000_edu_curriculum_map.hwp",
        415,
    );
    assert_printed(
        &core,
        &[
            (294, "불가능하다", 692.5),
            (294, "선택하여표", 709.8),
            (295, "현해보고그증거를", 160.0),
        ],
    );
}
