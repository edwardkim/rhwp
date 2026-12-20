//! 관계형 — [#10345] 같은 행의 칸이 함께 저장 되감길 때 한 문단 안에서 되감긴 칸도 그 자리에서 조각을 닫는다.
//! 주석 갱신 2026-12-16 04:19 KST(Asia/Seoul).
//! 측정 2026-12-16, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent(색상 경계 보정 전 2px
//! 내용 실루엣), 96dpi. Native 는 release-test `rhwp`, fresh WASM 은 `scripts/wasm-pack-locked.sh` 의 web 패키지
//! (통합 스택 head `4a2a4d99f5` 소스, 이 시험 파일만 다른 최종 head 와 바이너리 SHA-256 동일).
//! 대상 255·256쪽: Native 99.99·100.00, fresh WASM 100.00·100.00.
//! 1191000 전쪽 391쪽(PDF 391쪽): Native 최저 96.67(293쪽)·fresh WASM 최저 96.68(293쪽), 98% 미만은 293·344쪽(글꼴 예외).
//! 증거: `mydocs/pr/assets/issue_10345/`(전쪽 TSV).
//!
//! 원본 `samples/issue10345/1191000_science_policy_capacity.hwp` 는 공개 보고서 1191000
//! 「과학기술정책 역량 강화방안」(HWP 5.0, 391쪽, 한/글 2010 저장) 전체다. 기준 PDF
//! `pdf/issue10345/1191000_science_policy_capacity-hancom2020.pdf`(한/글 2020 엔진
//! Hwp 11.0.0.9172 Print, 391쪽). `rhwp extract-pages` 발췌본(255~256·254~256쪽)은 한/글이
//! 앞 표를 다르게 다시 조판해 쪽수가 어긋나므로(9·10쪽 대 rhwp 8·9쪽) 원본 전체를 쓴다.
//!
//! 255쪽 〈표 7-2〉(6×6, RowBreak) 행 2 「민간 경영 마인드 향상 과정」: 모든 칸이 둘째 줄 뒤에서
//! vpos 0 으로 되감긴다. 「교육개요」 칸만 되감김이 한 문단(9줄) 안(ls[2])에 있다. 한/글은 행을
//! 그 자리에서 나눠 255쪽에 「경영학의 / 기초이론을」만 두고 「바탕으로 하는 …」을 256쪽으로
//! 넘긴다. 수정 전 rhwp 는 그 칸만 9줄을 다 255쪽에 담아 행이 본문 아래로 넘쳤다.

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

#[test]
fn inline_reset_cell_closes_the_row_fragment_with_its_peers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let document = DocumentCore::from_bytes(&std::fs::read(root.join(SAMPLE)).unwrap()).unwrap();
    assert_eq!(document.page_count(), 391, "독립 한컴 2020 Print 쪽수");

    let first_runs = page_runs(&document, 254);
    let first = joined(&first_runs);
    let second = joined(&page_runs(&document, 255));
    // 되감김 앞 두 줄은 255쪽에만 — 같은 행의 다른 칸과 함께.
    for needle in ["경영학의", "의사결정및문제해결", "-전략경영프로세스"] {
        assert!(first.contains(needle), "255쪽에 {needle} 없음: {first}");
        assert!(!second.contains(needle), "256쪽에 {needle} 중복");
    }
    // 되감김 뒤는 256쪽에만 — 문단 안 되감김 칸(교육개요)과 문단 경계 되감김 칸(교육내용).
    for needle in ["바탕으로", "-환경분석"] {
        assert!(second.contains(needle), "256쪽에 {needle} 없음: {second}");
        assert!(
            !first.contains(needle),
            "255쪽에 {needle} 남음(행이 본문 아래로 넘침)"
        );
    }
}
