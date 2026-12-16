//! 고정형: 행 단위로 나누는 표(CellBreak)의 첫 조각이 한/글 2020 Print 와 같은 행에서 끊긴다.
//! 주석 갱신: 2026-12-16T20:46:17+09:00.
//! 2026-12-16 측정 raw(96dpi, pypdfium2 한/글 2020 Print, 2px 실루엣, 경계 보정 전).
//! 전 16쪽 Native·fresh WASM 각 100.00%(최저 100.00% / 100.00%). 수정 전 devel 은 13쪽, 최저 31.42% / 31.41%.
//! 근거: mydocs/pr/assets/issue_10413/{native,wasm}/firstfrag_reserve_boundary_silhouette.tsv.
//!
//! 한/글은 셀 간격 없는 CellBreak 표의 첫 조각에서도 쪽 바닥에 약 1pt(100 HU)를 남긴다.
//! 행을 받은 뒤 남는 높이가 그보다 작으면 그 행을 다음 쪽으로 넘긴다. rhwp 는 이 여유를
//! 이어지는 조각에만 두어(#2063) 첫 쪽에서 남는 높이 1~99 HU 인 행을 한 줄 더 받았다.
//!
//! 재현 문서 `samples/issue10413/firstfrag_reserve_boundary.hwpx` 는
//! `mydocs/pr/assets/issue_10413/make_firstfrag.py` 가 처음부터 만든 합성 문서다. 표 6개가
//! 각자 새 쪽에서 시작하며(2열·6행, 셀 간격 0, 바깥 아래 여백 300 HU), 2행 높이만 바꿔
//! 2행을 받은 뒤 첫 쪽에 남는 높이를 1, 50, 93, 103, 150, −10 HU 로 맞췄다.
//!
//! 정답: 같은 파일을 한/글 2020(11.0.0.9172)에서 `Hancom PDF` 프린터로 인쇄한
//! `pdf/issue10413/firstfrag_reserve_boundary-2020.pdf`(16쪽)의 쪽별 글자(`pdftotext`).
//! 표 3·4(남는 높이 103·150 HU)만 2행을 첫 쪽에 두고, 표 0·1·2·5 는 다음 쪽으로 넘긴다.
//! 수정 전 devel 은 표 0·1·2 의 2행도 첫 쪽에 두어 13쪽이었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::PathBuf};

fn collect_cell_labels(node: &Value, out: &mut BTreeSet<String>) {
    if node["type"] == "TextRun" {
        if let Some(text) = node["text"].as_str() {
            if text.starts_with('T') {
                out.insert(text.to_owned());
            }
        }
    }
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        collect_cell_labels(child, out);
    }
}

#[test]
fn first_fragment_reserve_boundary_matches_hancom() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10413/firstfrag_reserve_boundary.hwpx");
    let core = DocumentCore::from_bytes(&fs::read(&path).unwrap()).unwrap();

    let pages: Vec<Vec<String>> = (0..core.page_count())
        .map(|page| {
            let tree: Value =
                serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json())
                    .unwrap();
            let mut labels = BTreeSet::new();
            collect_cell_labels(&tree, &mut labels);
            labels.into_iter().collect()
        })
        .collect();

    // 한/글 2020 Print 의 쪽별 셀 글자 `T<표>R<행>`.
    let hancom: Vec<Vec<String>> = [
        "T0R0 T0R1",
        "T0R2 T0R3",
        "T0R4 T0R5",
        "T1R0 T1R1",
        "T1R2 T1R3",
        "T1R4 T1R5",
        "T2R0 T2R1",
        "T2R2 T2R3",
        "T2R4 T2R5",
        "T3R0 T3R1 T3R2",
        "T3R3 T3R4 T3R5",
        "T4R0 T4R1 T4R2",
        "T4R3 T4R4 T4R5",
        "T5R0 T5R1",
        "T5R2 T5R3",
        "T5R4 T5R5",
    ]
    .iter()
    .map(|page| page.split(' ').map(str::to_owned).collect())
    .collect();

    assert_eq!(
        pages, hancom,
        "첫 조각이 받는 행이 한/글 2020 Print 와 다르다"
    );
}
