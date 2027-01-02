//! 고정형. 문서 #691에서 크기를 고정한 셀 나눔 표의 마지막 행이 한글 인쇄본과 같은 쪽에 놓이는지 검사한다. 전체 쪽수와 글줄의 기준선은 인쇄본 PDF에서 읽은 고정형(±2px)이다.
//! 주석 갱신 2027-01-02 09:19 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #691 `hazardous-chemical-response-guide.hwp` 435쪽: 전쪽 최저 Native 98.27%(434쪽)·fresh WASM 98.28%(434쪽); 194쪽 100.00·100.00, 232쪽 100.00·100.00, 233쪽 100.00·100.00, 234쪽 100.00·100.00, 301쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_685_group_line_spacing/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const CHEMICALS: &str = "samples/docs691/hazardous-chemical-response-guide.hwp";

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

/// 크기를 고정한 표는 조각 아래에 100HU를 비우지 않아, 남은 자리에 꼭 드는 행까지 그 쪽에 놓인다.
#[test]
fn docs_691_fixed_size_table_keeps_the_row_that_just_fits() {
    let core = open(CHEMICALS, 435);
    assert_printed(
        &core,
        &[
            (232, "de)hydrochloride;PHMB", 923.2),
            (233, "토-O,O')바나듐", 929.0),
            (234, "3,5-dinitrotoluene", 920.0),
            // 아래 괘선이 본문 아래에 꼭 닿는 행은 넘긴다.
            (194, "253301-08-6", 238.4),
            (301, "Triphenyltinfluoride;", 239.2),
        ],
    );
    assert!(baselines(&core, 234, "토-O,O')바나듐").is_empty());
}
