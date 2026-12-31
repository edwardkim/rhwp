//! 고정형. 자리차지 표 뒤 첫 쪽의 「우편사업의 환경」 줄 위를 편집 직후와 HWP·HWPX 재열기 후에 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:27:34+09:00 (1d825532a06a74d46aabb4b342c51248921cd9dd).
//! 원본 samples/issue2808_report_physical_ladder.hwp에서 표의 행 수, 본문 유무와 문단 아래 간격을 바꾼다.
//! 기준 좌표는 기여자의 한글 2024 인쇄에서 왔다. 별도 편집본 14개는 한글 2020으로 인쇄했다.
//! spacing-after-table-host는 이 편집본과 별개인 한글 2024 대조군이다.
//! 2027-01-01 측정. 코드 b12004b3cbbeb83d65af6c0225e48e3c6b4c4131.
//! 보정 전 진단용. WASM에 구형 차트 라이브러리가 혼입됐다. 두 수식 회귀 파일의 일곱 대조 입력에는 해당 OOXML 차트가 없다. 실측을 갱신하기 전에는 최종 증거로 사용하지 않는다.
//! 한컴 Print, PDFium 96 dpi, 2px 이웃 raw 실루엣. Native / WASM 순이다.
//! spacing-after-table-host 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-empty-0-hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-empty-0-hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-empty-10000-hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-empty-10000-hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-empty-30000-hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-empty-30000-hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-1-empty-5000-hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-1-empty-5000-hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-1-empty-10000-hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-1-empty-10000-hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-text-0-hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-text-0-hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-text-10000-hwp 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! spacing-4-text-10000-hwpx 전 2쪽 최저 100.00%(1쪽) / 100.00%(1쪽). 1쪽 100.00% / 100.00%, 2쪽 100.00% / 100.00%.
//! 원본과 인쇄본, 측정 근거는 mydocs/pr/assets/open_20261231/measurements21.md에 기록했다.

use rhwp::wasm_api::HwpDocument;

/// 셋째 문단 앞에 2열 표를 넣고 표가 든 문단의 글과 아래 간격(HWPUNIT의 2배)을 정한다.
fn with_table(rows: u16, text: &str, spacing_after: u32) -> HwpDocument {
    let mut doc = HwpDocument::from_bytes(include_bytes!(
        "../../samples/issue2808_report_physical_ladder.hwp"
    ))
    .unwrap();
    let result: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 2, 0, rows, 2).unwrap()).unwrap();
    let host = result["paraIdx"].as_u64().unwrap() as usize;
    doc.apply_para_format_native(0, host, &format!(r#"{{"spacingAfter":{spacing_after}}}"#))
        .unwrap();
    if !text.is_empty() {
        doc.insert_text_native(0, host, 0, text).unwrap();
    }
    doc
}

fn next_line_top(doc: &HwpDocument) -> f64 {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run["text"].as_str().unwrap().contains("우편사업의 환경"))
        .expect("첫 쪽의 「우편사업의 환경」 줄")["y"]
        .as_f64()
        .unwrap()
}

fn assert_next_line(rows: u16, text: &str, spacing_after: u32, hancom: f64) {
    let doc = with_table(rows, text, spacing_after);
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (screen, doc) in [
        ("편집 화면", &doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        let top = next_line_top(doc);
        assert!(
            (top - hancom).abs() < 1.0,
            "{screen}, {rows}행 표, 글 「{text}」, 아래 간격 {spacing_after}: rhwp {top:.1}, 한글 {hancom:.1}"
        );
    }
}

/// 글이 없는 문단의 아래 간격은 문단 줄 아래에 붙는다. 표가 그보다 아래까지 내려오면 뒤 글은 움직이지 않는다.
#[test]
fn spacing_hidden_behind_the_table_does_not_push_the_next_paragraph() {
    assert_next_line(4, "", 0, 379.9);
    assert_next_line(4, "", 10000, 379.9);
}

/// 문단 줄 아래 간격이 표보다 아래에서 끝나면 뒤 글은 그 간격 아래에서 시작한다.
#[test]
fn spacing_reaching_below_the_table_places_the_next_paragraph() {
    assert_next_line(4, "", 30000, 501.2);
    assert_next_line(1, "", 5000, 334.6);
    assert_next_line(1, "", 10000, 367.9);
}

/// 글이 있는 문단은 표 아래에 글줄이 놓이고 그 아래에 간격이 붙는다. 다시 열어도 같다.
#[test]
fn spacing_below_the_host_text_survives_reopening() {
    assert_next_line(4, "표가 든 문단의 글", 0, 398.4);
    assert_next_line(4, "표가 든 문단의 글", 10000, 465.1);
}
