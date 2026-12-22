//! 고정형: 행 단위로 넘기는 표(CellBreak)의 이어지는 조각이 한/글 2020 Print 와 같은 행에서 끊긴다.
//! 주석 갱신: 2026-12-23 00:38 KST(+09:00). 이번 회귀 추가 전 파일 변경 `2b1c0978b116`(2026-12-10 09:53:17 +09:00).
//! 2026-12-23 Native/fresh WASM: #7639 전 162쪽 최저 99.59%, 기존 PNG 픽셀 차이 0쪽.
//! 증적: mydocs/pr/assets/issues-oldest-batch20-20261222/.
//! 2026-12-10 측정 raw(96dpi, pypdfium2 한컴 2020 Print, 2px 실루엣, 경계 보정 전).
//! 각 쪽의 값은 Native / fresh WASM 순서다.
//! 회귀 표본 전 12쪽 최저 99.85% / 99.96%.
//! 2쪽 99.92% / 100.00% · 3쪽 99.96% / 100.00%.
//! 5쪽 99.92% / 100.00% · 6쪽 99.96% / 100.00%.
//! 8쪽 99.93% / 100.00% · 9쪽 99.96% / 100.00%.
//! 11쪽 99.92% / 100.00% · 12쪽 99.96% / 100.00%.
//! 103·93 HU 경계 표본 전 6쪽 최저 99.88% / 99.95%.
//! 2쪽 99.90% / 99.95% · 3쪽 99.95% / 100.00%.
//! 5쪽 99.92% / 100.00% · 6쪽 99.95% / 100.00%.
//! 근거: mydocs/pr/assets/issue_2063_continuation_reserve/review-100hu/README.md.
//!
//! 한/글은 이어지는 쪽의 표 조각 끝에 바깥 아래 여백과 별개로 약 1pt(99~102 HU)를 더 남긴다.
//! rhwp 는 그 몫 없이 남은 높이가 1pt 미만인 행까지 받아 쪽마다 한 행씩 더 담았고,
//! `samples/issue2063_huge_cellbreak_table.hwp` 가 40쪽에서 한 행을 더 받아 161쪽(한/글 162쪽)이 됐다.
//!
//! 재현 문서 `samples/issue2063_continuation_bottom_reserve.hwpx` 는 위 공개 샘플의 머리행 3개와
//! 데이터 행 70개를 복제한 합성 문서다. 표 4개가 각자 새 쪽에서 시작하며 (바깥 아래 여백 HU, 행 높이 HU) =
//! (141, 1583), (141, 1700), (0, 1533), (566, 1567) 이다. 모두 수정 전 devel 이 이어지는 쪽마다
//! 한 행을 더 받던 경우다.
//!
//! 정답: 같은 파일을 한/글 2020 으로 인쇄(`hancom2020_pdf_driver_one_up`, print method 0)한 PDF 의
//! 가로 괘선에서 센 쪽별 데이터 행 수 — 26, 28, 17 / 26, 26, 18 / 29, 29, 12 / 28, 28, 14 (12쪽).
//! 수정 전 devel f6054aea67 은 이어지는 쪽이 29, 16 / 27, 17 / 30, 11 / 29, 13 이었다.
//! 첫 조각(각 표의 1쪽)은 이 수정의 범위가 아니므로 검사하지 않는다(첫 표 1쪽은 수정 전후 모두 25행).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::PathBuf};

const HEADER_ROWS: u64 = 3;

fn collect_rows(node: &Value, out: &mut BTreeSet<u64>) {
    if node["type"] == "Cell" {
        if let Some(row) = node["row"].as_u64() {
            if row >= HEADER_ROWS {
                out.insert(row);
            }
        }
    }
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        collect_rows(child, out);
    }
}

fn continuation_data_rows(sample: &str, pages: u32, tables: usize) -> (Vec<usize>, Vec<usize>) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(sample);
    let core = DocumentCore::from_bytes(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        core.page_count(),
        pages,
        "{sample}: 한/글 2020 Print 는 {pages}쪽이다"
    );

    let data_rows: Vec<usize> = (0..core.page_count())
        .map(|page| {
            let tree: Value =
                serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json())
                    .unwrap();
            let mut rows = BTreeSet::new();
            collect_rows(&tree, &mut rows);
            rows.len()
        })
        .collect();
    // 각 표의 2·3쪽(이어지는 조각)만 고정한다.
    let continuation = (0..tables)
        .flat_map(|table| [data_rows[table * 3 + 1], data_rows[table * 3 + 2]])
        .collect();
    (continuation, data_rows)
}

#[test]
fn continuation_fragments_break_at_hancom_rows() {
    let (continuation, data_rows) =
        continuation_data_rows("samples/issue2063_continuation_bottom_reserve.hwpx", 12, 4);
    assert_eq!(
        continuation,
        [28, 17, 26, 18, 29, 12, 28, 14],
        "이어지는 조각의 데이터 행 수가 한/글 2020 Print 와 다르다 (쪽별 전체: {data_rows:?})"
    );
}

/// 여유 몫의 경계. 같은 공개 샘플에서 만든 표 2개(셀 간격 0, 바깥 아래 여백 0, 행 높이 1696 HU)의
/// 머리행 높이만 175·185 HU 늘려, 이어지는 첫 쪽에서 마지막 행을 받은 뒤 남는 높이를 103·93 HU 로 맞췄다.
/// 한/글 2020 Print 는 103 HU 에서 그 행을 받고(27행) 93 HU 에서 넘긴다(26행).
/// 여유 몫이 130 HU 면 앞 표에서 한 행을 덜 받고, 없으면 뒤 표에서 한 행을 더 받는다.
#[test]
fn continuation_reserve_boundary_matches_hancom() {
    let (continuation, data_rows) =
        continuation_data_rows("samples/issue2063_continuation_reserve_boundary.hwpx", 6, 2);
    assert_eq!(
        continuation,
        [27, 10, 26, 8],
        "남은 높이 103·93 HU 경계가 한/글 2020 Print 와 다르다 (쪽별 전체: {data_rows:?})"
    );
}

/// #7639: 행 색인 재사용 후 원본 5,277행 대형 표의 쪽수와 실제 셀 편집을 유지한다.
/// Native/fresh WASM의 162쪽 한컴 2020 Print 대조 및 시간 계측은 별도 증적에 저장한다.
#[test]
fn issue_7639_huge_table_edit_keeps_page_count_and_cell_text() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue2063_huge_cellbreak_table.hwp");
    let mut core = DocumentCore::from_bytes(&fs::read(path).unwrap()).unwrap();
    assert_eq!(core.page_count(), 162);
    let length = core
        .get_cell_paragraph_length_native(0, 3, 0, 0, 0)
        .unwrap();
    core.insert_text_in_cell_native(0, 3, 0, 0, 0, length.min(1), "가")
        .unwrap();
    assert_eq!(
        core.get_cell_paragraph_length_native(0, 3, 0, 0, 0)
            .unwrap(),
        length + 1
    );
    assert_eq!(core.page_count(), 162);
}
