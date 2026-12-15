//! 관계형 — [#10349] 병합 칸 묶음의 아래 행 칸은 묶음 안 그 행 위치부터 쌓이므로, 내용이 쪽 띠에서 끝나는지도 그 위치를 더해 잰다.
//! 주석 갱신 2026-12-16 04:19 KST(Asia/Seoul).
//! 측정 2026-12-16, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent(색상 경계 보정 전 2px
//! 내용 실루엣), 96dpi. Native 는 release-test `rhwp`, fresh WASM 은 `scripts/wasm-pack-locked.sh` 의 web 패키지
//! (통합 스택 head `4a2a4d99f5` 소스, 이 시험 파일만 다른 최종 head 와 바이너리 SHA-256 동일).
//! 대상 121·122쪽: Native 100.00·100.00, fresh WASM 100.00·100.00.
//! 1191000 전쪽 391쪽(PDF 391쪽): Native 최저 96.67(293쪽)·fresh WASM 최저 96.68(293쪽), 98% 미만은 293·344쪽(글꼴 예외).
//! 증거: `mydocs/pr/assets/issue_10345/`(전쪽 TSV).
//!
//! 원본은 #10345 와 같은 `samples/issue10345/1191000_science_policy_capacity.hwp`(391쪽, 한/글
//! 2010 저장)와 기준 PDF `pdf/issue10345/1191000_science_policy_capacity-hancom2020.pdf`
//! (한/글 2020 Hwp 11.0.0.9172 Print, 391쪽)다.
//!
//! 121→122쪽 9×2 RowBreak 표(감사관 담당 업무): 행 2~4 는 왼쪽 칸이 세 행을 병합한 묶음이다.
//! 행 4 오른쪽 칸 네 문단은 둘째 문단에서 vpos 0 으로 되감긴다. 한/글은 「반부패 청렴 추진계획
//! 수립」만 121쪽에 두고 「청렴교육 …」「청렴도 평가」「기타 청렴관련 업무」를 122쪽 머리에
//! 싣는다. 수정 전 rhwp 는 칸별 내용 최댓값만으로 묶음이 띠 안에서 완결된다고 보고 행 4 를
//! 34px 로 줄여 네 줄을 모두 121쪽에 그렸다(줄이 본문 바닥 아래로 넘침).

use std::path::Path;

use rhwp::document_core::DocumentCore;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10345/1191000_science_policy_capacity.hwp";

/// 쪽 글자 묶음: (공백을 뺀 글, y).
fn page_runs(document: &DocumentCore, page: u32) -> Vec<(String, f64)> {
    let layout: Value =
        serde_json::from_str(&document.get_page_text_layout_native(page).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            (
                run["text"].as_str().unwrap().split_whitespace().collect(),
                run["y"].as_f64().unwrap(),
            )
        })
        .collect()
}

fn joined(runs: &[(String, f64)]) -> String {
    runs.iter().map(|(text, _)| text.as_str()).collect()
}

fn first_y(runs: &[(String, f64)], needle: &str) -> f64 {
    runs.iter()
        .find(|(text, _)| text.contains(needle))
        .unwrap_or_else(|| panic!("{needle} 없음"))
        .1
}

#[test]
fn lower_row_cell_of_rowspan_block_continues_at_its_saved_reset() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let document = DocumentCore::from_bytes(&std::fs::read(root.join(SAMPLE)).unwrap()).unwrap();
    assert_eq!(document.page_count(), 391, "독립 한컴 2020 Print 쪽수");

    let first = joined(&page_runs(&document, 120));
    let second_runs = page_runs(&document, 121);
    let second = joined(&second_runs);
    // 되감김 앞 문단은 121쪽에만.
    assert!(
        first.contains("반부패청렴추진계획수립"),
        "121쪽에 행 4 첫 줄 없음"
    );
    assert!(
        !second.contains("반부패청렴추진계획수립"),
        "122쪽에 행 4 첫 줄 중복"
    );
    // 되감김 뒤 세 문단은 122쪽에만, 원래 순서로 다음 행보다 앞에.
    let mut previous = f64::NEG_INFINITY;
    for needle in [
        "청렴교육등부패방지대책추진",
        "청렴도평가",
        "기타청렴관련업무",
    ] {
        assert!(
            !first.contains(needle),
            "121쪽에 {needle} 남음(줄인 행 띠 밖으로 넘침)"
        );
        let y = first_y(&second_runs, needle);
        assert!(y > previous, "122쪽 {needle} 순서 어긋남");
        previous = y;
    }
    assert!(
        previous < first_y(&second_runs, "법령및행정규칙의"),
        "122쪽 행 4 잔여가 다음 행 뒤에 놓임"
    );
}
