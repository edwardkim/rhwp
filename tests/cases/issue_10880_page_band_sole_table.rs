//! 관계형·고정형 — 쪽 기준 자리차지 표가 같은 문단 TAC 표 아래 host 줄을 표 앞에서 소비하지 않는다(#10880). 표 위치 관계는 관계형, 전체 쪽수와 1쪽 TAC 표 위끝(±1px)은 고정형.
//! 주석 갱신: 2026-12-26 18:19 KST
//!
//! 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본 `samples/issue10880/work_status_register.hwpx`
//! (서울시 정보소통광장 공개 결재문서 「수상 공무직 근무상황부」, 한컴 2020 저장, 2쪽), 기준
//! `pdf/issue10880/work_status_register-2020.pdf`(한컴 2020 Print, 2쪽).
//!
//! - 수정 전 Native(stream/devel 87049403ba): 1쪽 41.57, 2쪽 100.00, 2/2쪽.
//! - 수정 후 Native: 1쪽 100.00, 2쪽 100.00, 2/2쪽(전쪽 최저 100.00).
//! - 수정 후 fresh WASM: 1쪽 100.00, 2쪽 100.00, 2/2쪽(전쪽 최저 100.00).
//! - 증거: `mydocs/pr/assets/issue_10880/` 의 Native·fresh WASM TSV 와 PNG.
//!
//! 문단 7 은 TAC 표(ci=0, 저장 줄 0: vpos 17463, lh 54744)와 쪽 아래 정렬 1×1 자리차지 표(ci=1)를
//! 가진다. 쪽 기준 표의 host 줄은 TAC 표 아래 줄 1 이다. 한/글은 TAC 표를 저장 줄 0 위치
//! (17463HU = 232.8px)에 바깥 위 여백 138HU 를 더해 그린다. 1쪽은 양쪽 100.00 이라 이 위끝을
//! ±1px 로 고정한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10880/work_status_register.hwpx";

fn tables(node: &RenderNode, out: &mut Vec<(usize, f64, f64)>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        if let Some(pi) = table.para_index {
            out.push((pi, node.bbox.y, node.bbox.height));
        }
    }
    for child in &node.children {
        tables(child, out);
    }
}

#[test]
fn tac_table_keeps_its_stored_line_above_the_page_band_host_line() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).expect("원본 읽기");
    let doc = DocumentCore::from_bytes(&bytes).expect("문서 열기");
    assert_eq!(doc.page_count(), 2, "한컴 2020 Print 는 2쪽이다");
    let tree = doc.build_page_render_tree(0).expect("1쪽 render tree");
    let mut found = Vec::new();
    tables(&tree.root, &mut found);
    let para7: Vec<_> = found.iter().filter(|(pi, ..)| *pi == 7).collect();
    let tac = para7
        .iter()
        .find(|(_, _, h)| (*h - 726.2).abs() < 1.0)
        .expect("문단 7 의 29행 TAC 표");
    let band = para7
        .iter()
        .find(|(_, _, h)| (*h - 126.8).abs() < 1.0)
        .expect("문단 7 의 쪽 기준 1×1 표");
    let px = |hu: f64| hu * 96.0 / 7200.0;
    let expected_top = px(17463.0 + 138.0);
    assert!(
        (tac.1 - expected_top).abs() <= 1.0,
        "TAC 표 위끝 {:.1} 은 저장 줄 0 + 바깥 위 여백 {:.1} 이다",
        tac.1,
        expected_top
    );
    assert!(
        tac.1 + tac.2 <= band.1,
        "TAC 표({:.1}..{:.1})는 쪽 아래 정렬 표({:.1}) 위에서 끝난다",
        tac.1,
        tac.1 + tac.2,
        band.1
    );
}
