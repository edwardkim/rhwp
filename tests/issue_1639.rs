//! 관계형: 빈 host 의 자리차지 형제 표 배치 순서·겹침 없음.
//! 주석 갱신: 2026-12-08 KST (직전 파일 변경 5306776318, 2026-06-29 10:52:29 +0900).
//! 측정(#10071, 2026-12-08, `scripts/visual_sweep.py --silhouette-only --dpi 96`,
//! `silhouette_raw_match_percent`): 양수 전용 fixture 를 한/글 2020 Print
//! `pdf/issue1639_empty_host_positive_only_float-hwpx-2020.pdf`(2쪽)와 대조 — devel
//! `65f4039b15` 1쪽 86.18·2쪽 52.86, 수정 후 Native·fresh WASM 각각 1·2쪽
//! 100.00·100.00(전쪽 최저 100.00). 음수 fixture 는 devel 98.16·52.86 → Native·WASM 100.00·100.00.
//! 증거: `mydocs/pr/assets/issue_10071/{native,wasm,base-native}/i1639*_silhouette.tsv`.
//! 한/글은 겹치는 표를 선언 순서 A(ci=2, 0.7mm) → B(ci=3, 0.2mm) → C(ci=4) 로 놓는다.
//!
//! Issue #1639: 빈 host 문단(비공백 텍스트 없음)에 co-anchored para-relative
//! TopAndBottom float 표가 여러 개 있고, 그 중 후행 표의 vertical_offset 이
//! 음수일 때, vertical_offset 오름차순 정렬이 음수 표를 양수 형제 앞으로 끌어와
//! 문서/배열 순서를 역전시키던 회귀를 막는다.
//!
//! 한컴은 빈 host 라도 음수 offset 이 섞이면 표를 문서/앵커 순서대로 배치한다
//! (#1510: "한글은 앵커/문서 순서대로 배치"). 빈 host 에서 양수 offset 만 있을 때의
//! vertical_offset 재정렬(#986/#1088)은 유지한다.
//!
//! fixture: samples/issue1639_empty_host_negative_offset_float.hwpx
//!   = issue1549_multipositive 구조에서 host 제목 텍스트를 제거(빈 host)하고
//!     후행 표(ci=3) offset 을 음수(-4411 HU = u32 4294962885)로 바꿔, 빈-host
//!     정렬이 배열 순서 [2,3,4] 를 배치 [3,2,4] 로 역전시키는 케이스.

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use std::fs;
use std::path::Path;

const SAMPLE: &str = "samples/issue1639_empty_host_negative_offset_float.hwpx";
const POSITIVE_SAMPLE: &str = "samples/issue1639_empty_host_positive_only_float.hwpx";
const TARGET_PI: usize = 0;
const TARGET_TABLES: [usize; 3] = [2, 3, 4];

fn load_doc(sample: &str) -> rhwp::wasm_api::HwpDocument {
    let repo_root = env!("CARGO_MANIFEST_DIR");
    let hwp_path = Path::new(repo_root).join(sample);
    let bytes = fs::read(&hwp_path).unwrap_or_else(|e| panic!("read {}: {}", sample, e));
    rhwp::wasm_api::HwpDocument::from_bytes(&bytes)
        .unwrap_or_else(|e| panic!("parse {}: {}", sample, e))
}

fn collect_table_order(root: &RenderNode, out: &mut Vec<usize>) {
    if let RenderNodeType::Table(table) = &root.node_type {
        if table.para_index == Some(TARGET_PI) {
            if let Some(ci) = table.control_index {
                if TARGET_TABLES.contains(&ci) {
                    out.push(ci);
                }
            }
        }
    }
    for child in &root.children {
        collect_table_order(child, out);
    }
}

fn find_table_bbox(root: &RenderNode, target_ci: usize) -> Option<(f64, f64)> {
    if let RenderNodeType::Table(table) = &root.node_type {
        if table.para_index == Some(TARGET_PI) && table.control_index == Some(target_ci) {
            return Some((root.bbox.y, root.bbox.y + root.bbox.height));
        }
    }
    for child in &root.children {
        if let Some(found) = find_table_bbox(child, target_ci) {
            return Some(found);
        }
    }
    None
}

#[test]
fn issue_1639_empty_host_negative_offset_float_preserves_document_order() {
    let doc = load_doc(SAMPLE);
    let tree = doc
        .build_page_render_tree(0)
        .expect("build_page_render_tree(0)");
    let mut order = Vec::new();
    collect_table_order(&tree.root, &mut order);

    assert_eq!(
        order, TARGET_TABLES,
        "co-anchored empty-host float tables with a negative vertical_offset must \
         retain document/control order, not be reordered by the offset sort",
    );
}

#[test]
fn issue_1639_negative_offset_table_does_not_jump_above_preceding_siblings() {
    let doc = load_doc(SAMPLE);
    let tree = doc
        .build_page_render_tree(0)
        .expect("build_page_render_tree(0)");

    let (a_top, _) = find_table_bbox(&tree.root, 2).expect("ci=2 (+offset) bbox");
    let (b_top, _) = find_table_bbox(&tree.root, 3).expect("ci=3 (-offset) bbox");
    let (c_top, _) = find_table_bbox(&tree.root, 4).expect("ci=4 (+offset) bbox");

    // 문서 순서(ci=2 → ci=3 → ci=4)대로 위에서 아래로 배치되어야 한다. 음수 offset 인
    // ci=3 이 선행 형제(ci=2) 위로 점프하면 페이지/배치 순서가 역전된다(#1639).
    assert!(
        a_top < b_top,
        "document-first ci=2 must render above the negative-offset ci=3: \
         a_top={a_top:.1}, b_top={b_top:.1}",
    );
    assert!(
        b_top < c_top,
        "ci=3 must render above ci=4 in document order: b_top={b_top:.1}, c_top={c_top:.1}",
    );
}

#[test]
fn issue_1639_positive_only_empty_host_follows_overlap_avoidance() {
    // 양수 전용 빈 host 도 자리차지 개체는 서로 겹치지 않는다. 먼저 선언된 표가 제 오프셋
    // 자리를 차지하고 뒤 표는 겹치면 그 아래로 밀린다. fixture: ci=2(+200, 74.7px) /
    // ci=3(+50, 80px) / ci=4(+800). ci=3 은 ci=2 위에 들어가지 못하므로(50 + 6000 > 200)
    // 앞으로 오지 않는다 — 한/글 2020 Print 순서 A(ci=2) → B(ci=3) → C(ci=4).
    // (이전 기대값 [3, 2, 4] 는 오프셋만 본 정렬을 고정했고 한/글 Print 와 달랐다, #10071.)
    let doc = load_doc(POSITIVE_SAMPLE);
    let tree = doc
        .build_page_render_tree(0)
        .expect("build_page_render_tree(0)");
    let mut order = Vec::new();
    collect_table_order(&tree.root, &mut order);

    assert_eq!(
        order,
        vec![2, 3, 4],
        "overlapping positive-offset empty-host floats keep declaration order (Hancom 2020 Print)",
    );
    // 관계: 선언 순서대로 위아래에 놓이고 겹치지 않는다.
    let boxes: Vec<_> = [2, 3, 4]
        .iter()
        .map(|&ci| find_table_bbox(&tree.root, ci).expect("table bbox"))
        .collect();
    for pair in boxes.windows(2) {
        assert!(
            pair[0].1 <= pair[1].0 + 0.5,
            "float tables overlap: {boxes:?}"
        );
    }
}
