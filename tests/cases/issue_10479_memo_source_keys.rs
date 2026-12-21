//! 관계형·고정형 검사. 쪽을 그린 조판 엔진의 주소 키 메모·상태가 문서 원본과 정규화 사본 밖의 주소를 쥐지 않고, 쪽의 결과가 먼저 그린 쪽에 달라지지 않는다.
//! 주석 갱신 2026-12-19 10:05 KST, 새 파일.
//!
//! 입력(둘 다 원본 그대로):
//! - `samples/task2169/anchor_ladder.hwpx` — 1쪽 문서. 수정 전 devel 에서 그리는 동안 복제한 칸의
//!   주소 6개가 메모 키로 남는다.
//! - `samples/issue10187/pps_design_eval_guideline_comparison.hwp` — 39쪽 신·구조문 대비표. 수정 전
//!   devel 에서 18쪽부터 복제본의 주소가 메모 키로 남는다(최대 12개).
//!
//! 독립 기준: `pdf/task2169/anchor_ladder-hwpx-2020.pdf`(한/글 2020 11.0.0.9172 Print → Hancom PDF, 1쪽),
//! `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf`(한/글 2024 13.0.0.564 Print → Hancom
//! PDF, 39쪽).
//!
//! 측정: 2026-12-19, `scripts/visual_sweep.py --silhouette-only --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source = 이 파일을 추가한 커밋의
//! 작업트리(부모 b4dd686a08). Native / fresh WASM 순서.
//! - anchor_ladder.hwpx(`--compat 2022`) 전체 1쪽: 100.00 / 100.00.
//! - pps_design_eval_guideline_comparison.hwp(`--compat 2024`) 전체 39쪽 최저 98.21 / 98.23(39쪽),
//!   나머지 38쪽은 99.80 이상 / 99.80 이상.
//! - 증거: `mydocs/pr/assets/issue_10479/` 의 native·wasm TSV 와 review·overlay PNG.
//!
//! 검사: 쪽수 = 한/글 Print 쪽수(고정형). 쪽을 그릴 때마다 `layout_memo_keys_outside_source` = 0
//! (관계형 — 메모 키와 문서 소유 주소 범위의 포함 관계). 수정 전에는 복제 칸·중첩 표의 주소가 키로
//! 남아 1쪽 문서에서 6이다. 앞에서부터 그린 쪽 = 뒤에서부터 그린 쪽(관계형 — 마지막 쪽은 뒤쪽 순서에서
//! 처음 그린 쪽이다). 두 표본은 수정 전에도 이 순서 검사를 통과하므로 결함 검출 근거는 포함 검사다.
//! 주소 재사용으로 실제로 다른 값을 읽은 원 증상은 이슈 #10479 의 461쪽 문서에서 확인했고, 그 문서와
//! 발췌본은 시각 선행 조건을 채우지 못해 fixture 로 두지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;

/// (원본, 한/글 Print 쪽수)
const SAMPLES: [(&str, u32); 2] = [
    ("samples/task2169/anchor_ladder.hwpx", 1),
    (
        "samples/issue10187/pps_design_eval_guideline_comparison.hwp",
        39,
    ),
];

fn load(sample: &str, pages: u32) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {sample}: {e:?}"));
    assert_eq!(
        core.page_count(),
        pages,
        "{sample}: 한/글 Print 와 같은 쪽수"
    );
    core
}

fn svg(core: &DocumentCore, sample: &str, page: u32) -> String {
    core.render_page_svg_native(page)
        .unwrap_or_else(|e| panic!("{sample} {}쪽: {e:?}", page + 1))
}

#[test]
fn issue_10479_rendered_pages_keep_only_source_addresses_as_memo_keys() {
    for (sample, pages) in SAMPLES {
        let core = load(sample, pages);
        for page in 0..pages {
            svg(&core, sample, page);
            assert_eq!(
                core.layout_memo_keys_outside_source(),
                0,
                "{sample} {}쪽을 그린 뒤 복제본의 주소가 메모 키로 남았다",
                page + 1
            );
        }
    }
}

#[test]
fn issue_10479_page_does_not_depend_on_pages_drawn_before() {
    for (sample, pages) in SAMPLES {
        let forward = load(sample, pages);
        let front_to_back: Vec<String> =
            (0..pages).map(|page| svg(&forward, sample, page)).collect();
        let backward = load(sample, pages);
        for page in (0..pages).rev() {
            assert!(
                svg(&backward, sample, page) == front_to_back[page as usize],
                "{sample} {}쪽: 앞에서부터 그린 결과와 뒤에서부터 그린 결과가 다르다",
                page + 1
            );
        }
    }
}
