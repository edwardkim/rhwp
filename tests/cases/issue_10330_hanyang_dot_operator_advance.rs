//! 관계형 — [#10330] HFT 한양신명조 U+22C5(⋅)의 전진은 앞 한글 음절과 같은 1em 이다.
//! 주석 갱신 2026-12-14 22:20 +0900.
//! 측정 2026-12-14, `scripts/visual_sweep.py --silhouette-only` raw 실루엣(2px 이웃, 96 DPI),
//! 한/글 2020 Print 5쪽 대 rhwp 5쪽. 1쪽 Native 96.95 → 97.67, fresh WASM 97.64.
//! 2~5쪽 Native·WASM 99.27 이상. 전쪽 최저 Native 97.67·WASM 97.64(1쪽) — 1쪽 부제 글꼴
//! `푸른전남`(PureunJeonnam) 부재로 글자 모양만 다른 글꼴 예외, 나머지 쪽 98 이상.
//! 증거: `mydocs/pr/assets/issue_10330/{native,wasm}/policy_research_review_result_silhouette.tsv`,
//! `mydocs/pr/assets/issue_10330/{review,overlay}/`, `font_mismatch_evidence.json`.
//!
//! 원본 `samples/issue10330/policy_research_review_result.hwp`(HWP 5.0, 5쪽, 전라남도 공개
//! 정책연구용역심의위원회 결과 보고, 한/글 2018 저장). 기준 PDF
//! `pdf/issue10330/policy_research_review_result-hancom2020.pdf`(한/글 2020 엔진
//! Hwp 11.0.0.9172 Print, 5쪽). 1쪽 마지막 글머리 `'활용보고서' 작성⋅제출(…)` 의 `⋅` 는
//! `Haansoft Batang` CID 글꼴로 출력되고 원점 339.4px → 다음 `제` 354.6px 로 1em(15.2px)
//! 전진한다. `작`→`성` 전진도 15.2px 다. 수정 전 rhwp 는 HY신명조 표의 0(cmap 결측)을
//! 반각으로 추정해 7.6px 만 전진했고, 뒤 글자 전체가 7.6px 왼쪽에 놓였다.

use std::path::Path;

use rhwp::document_core::DocumentCore;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10330/policy_research_review_result.hwp";

/// 1쪽 글자들을 (문단, 글자 위치) 순서로 모은다.
fn page_chars(document: &DocumentCore, page: u32) -> Vec<(u64, usize, char, f64, f64)> {
    let layout: Value =
        serde_json::from_str(&document.get_page_text_layout_native(page).unwrap()).unwrap();
    let mut chars = Vec::new();
    for run in layout["runs"].as_array().unwrap() {
        if run.get("cellIdx").is_some() {
            continue;
        }
        let para = run["paraIdx"].as_u64().unwrap();
        let start = run["charStart"].as_u64().unwrap() as usize;
        let x = run["x"].as_f64().unwrap();
        let y = run["y"].as_f64().unwrap();
        for (i, ch) in run["text"].as_str().unwrap().chars().enumerate() {
            chars.push((
                para,
                start + i,
                ch,
                x + run["charX"][i].as_f64().unwrap(),
                y,
            ));
        }
    }
    chars.sort_by_key(|c| (c.0, c.1));
    chars
}

#[test]
fn dot_operator_advances_one_em_like_the_preceding_hangul() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let document = DocumentCore::from_bytes(&std::fs::read(root.join(SAMPLE)).unwrap()).unwrap();
    assert_eq!(document.page_count(), 5, "독립 한컴 2020 Print 쪽수");
    let chars = page_chars(&document, 0);
    let at = chars
        .windows(4)
        .position(|w| {
            w.iter().map(|c| c.2).collect::<String>() == "작성⋅제"
                && w.iter()
                    .all(|c| c.0 == w[0].0 && (c.4 - w[0].4).abs() < 0.5)
        })
        .expect("1쪽 `작성⋅제` 가 한 줄에 순서대로 있어야 한다");
    let w = &chars[at..at + 4];
    let hangul = w[1].3 - w[0].3;
    let dot = w[3].3 - w[2].3;
    assert!(hangul > 0.0, "{w:?}");
    assert!(
        (dot / hangul - 1.0).abs() <= 0.03,
        "⋅ 전진 {dot:.2}px 는 앞 한글 전진 {hangul:.2}px 와 같은 1em 이어야 한다 — {w:?}"
    );
}
