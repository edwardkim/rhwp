//! 관계형 — [#10284] 저장 줄이 없는 문단의 글자처럼 표는 앞 자리차지 표의 띠 아래에서 시작한다.
//! 주석 갱신 2026-12-17 14:41 KST(새 파일).
//!
//! 측정: 2026-12-17, `scripts/visual_sweep.py --silhouette-only` 96 DPI 전쪽,
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 실루엣). 인쇄본이 쓴 한컴·Windows
//! 글꼴(굴림 등)을 Native·fresh WASM, 수정 전·후에 똑같이 공급했다.
//! 기준 `pdf/issue10284/87062-regulatory-analysis-p15-16-2020.pdf`(한컴 2020 Print, 2쪽).
//! 전체 2쪽 = 한컴 2쪽 — 전쪽 최저 Native 99.66, fresh WASM 99.68. 수정 전 2쪽 Native 62.16.
//! 증거: `mydocs/pr/assets/issue_10284/{native,wasm,base-native}/`.
//!
//! 입력: 모자보건법 시행규칙 규제영향분석서(17쪽)의 15~16쪽을 `rhwp extract-pages` 로 남긴
//! HWP. 2쪽의 문단 22 는 자리차지 표(높이 6612HU, 바깥여백 141HU), 문단 23 은 그 바로 뒤의
//! 글자처럼 표다. 수정 전에는 두 표가 64px 겹쳤다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10284/87062-regulatory-analysis-p15-16.hwp";

fn tables(node: &RenderNode, out: &mut Vec<(usize, BoundingBox)>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        if let Some(para) = table.para_index {
            out.push((para, node.bbox));
        }
        return;
    }
    for child in &node.children {
        tables(child, out);
    }
}

#[test]
fn inline_table_line_starts_below_the_preceding_float_band() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("read")).expect("open");
    assert_eq!(core.page_count(), 2, "한컴 2020 Print 와 같은 쪽수");

    let mut found = Vec::new();
    tables(
        &core.build_page_render_tree(1).expect("tree").root,
        &mut found,
    );
    let owners: Vec<usize> = found.iter().map(|(para, _)| *para).collect();
    assert_eq!(owners, [19, 22, 23], "2쪽 표의 소속과 순서");
    let (float, inline) = (found[1].1, found[2].1);
    // 저장 간격 6894HU = 바깥여백 141 + 표 6612 + 바깥여백 141. 표 아래끝에서 두 바깥여백
    // (아래 141 + 다음 표 위 141 = 3.8px) 뒤에 다음 표가 시작한다.
    let gap = inline.y - (float.y + float.height);
    assert!((gap - 3.76).abs() <= 1.0, "두 표 사이 {gap}");
}
