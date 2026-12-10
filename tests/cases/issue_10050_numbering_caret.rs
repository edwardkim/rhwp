//! 관계형·고정형: 번호 형식 `^□`·`^○` 의 `^` 를 그리지 않고, 문단 머리 기호와 쪽 소속이 한/글 2020 Print 와 같다.
//! 주석 갱신: 2026-12-08 04:30 KST(+0900) (새 파일)
//!
//! 입력: 공개 문서 「성북구 자원순환집행계획」(HWP) 15~16쪽을 `rhwp extract-pages` 로 발췌한 뒤 한/글 2020
//! (11.0.0.9172)으로 다시 저장했다(저장 줄은 한/글 값). 구역 개요 번호의 4수준 형식이 `^□`, 5수준이 `^○` 이다.
//! 2쪽 「내용적 범위」 는 그림 캡션 안의 4수준 개요 문단이라 #10045 의 캡션 계수기 수정도 함께 필요하다.
//! 기준: 그 저장본의 한/글 2020 Print `pdf/issue10050/numbering_caret-2020.pdf` — 2쪽, `^` 0개,
//! 1쪽 □ 3개, 2쪽 □ 2개(공간적 범위·내용적 범위), ○ 16개.
//!
//! 측정: 2026-12-08, `scripts/visual_sweep.py --silhouette-only --dpi 96`(색상 경계 보정 전 2px 이웃 raw
//! 실루엣), 글꼴 `RHWP_FONT_PATH` = `~/Library/Fonts`(macOS 설치 한/글 글꼴). 전체 2쪽(한/글 2020 Print 2쪽과 같음).
//! - Native(수정 코드 `a6734f0961`): 1·2쪽 100.00% — 전쪽 최저 100.00%
//! - fresh WASM(같은 코드): 1·2쪽 100.00% — 전쪽 최저 100.00%
//! - 수정 전 Native: devel `13aec302fc` 2쪽 97.07%, #10045 만 적용 `9d6f0d9ff0` 2쪽 97.18%(□·○ 앞 `^`)
//!
//! 증거: `mydocs/pr/assets/issue_10050/{native,wasm}/numbering_caret_silhouette.tsv` 와 같은 폴더의 1·2쪽
//! review·overlay PNG, `mydocs/pr/assets/issue_10050/base-native/` 의 #10045 만 적용한 review PNG.
//!
//! 형식 문자열 규칙(`^^` → `^`, `^0` → `0`, 끝의 `^` 생략)은 같은 저장본을 HWPX 로 바꿔 4수준 형식만 고쳐
//! 한/글 2020 으로 인쇄해 확인했다(`^^□`→`^□`, `^0□`→`0□`, `□^□`→`□□`, `□^`→`□`). 이 파일의
//! `caret_before_non_code_character_follows_hancom_print` 가 fixture 의 형식을 바꿔 HWP 로 저장·재열기해 보호한다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10050/numbering_caret.hwp";
/// 한/글 2020 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 2;

fn core() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("fixture 를 연다")
}

fn collect_runs(node: &RenderNode, out: &mut Vec<String>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push(run.text.clone());
    }
    for child in &node.children {
        collect_runs(child, out);
    }
}

/// 쪽마다 그린 글자열(공백 제거).
fn page_texts(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
            let mut runs = Vec::new();
            collect_runs(&tree.root, &mut runs);
            runs.concat()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect()
        })
        .collect()
}

#[test]
fn page_count_matches_independent_print() {
    assert_eq!(core().page_count(), PRINT_PAGE_COUNT);
}

#[test]
fn outline_heads_paint_symbol_without_caret() {
    let texts = page_texts(&core());
    // 관계: 제어코드 표지 `^` 는 어느 쪽에도 그리지 않는다.
    for (page, text) in texts.iter().enumerate() {
        assert!(!text.contains('^'), "{}쪽에 ^ 를 그렸다: {text}", page + 1);
    }
    // 관계: 4수준 제목은 □ 바로 뒤에, 쪽 소속은 한/글 2020 Print 와 같다.
    let headings = [
        (0, "자원순환집행계획의배경및목적"),
        (0, "과업명"),
        (0, "시간적범위"),
        (1, "공간적범위"),
        (1, "내용적범위"),
    ];
    for (page, title) in headings {
        let text = &texts[page];
        assert!(
            text.contains(&format!("□{title}")),
            "{}쪽 「□{title}」 이 없다: {text}",
            page + 1
        );
    }
    // 고정: 한/글 2020 Print 의 문단 머리 기호 수 — □ 1쪽 3·2쪽 2, ○ 모두 16.
    let count = |c: char| {
        texts
            .iter()
            .map(|t| t.matches(c).count())
            .collect::<Vec<_>>()
    };
    assert_eq!(count('□'), vec![3, 2]);
    assert_eq!(count('○').iter().sum::<usize>(), 16);
}

/// 4수준 형식이 `^□` 인 번호 정의의 그 형식을 `format` 으로 바꿔 HWP 로 저장·재열기한다.
fn with_level4_format(format: &str) -> DocumentCore {
    let mut core = core();
    let mut replaced = 0;
    for numbering in &mut core.document_mut().doc_info.numberings {
        if numbering.level_formats[3] == "^□" {
            numbering.level_formats[3] = format.to_string();
            replaced += 1;
        }
    }
    assert_eq!(replaced, 1, "fixture 의 4수준 `^□` 번호 정의는 하나다");
    let bytes = core.export_hwp_native().expect("HWP 저장");
    let reopened = DocumentCore::from_bytes(&bytes).expect("저장본을 다시 연다");
    assert!(
        reopened
            .document()
            .doc_info
            .numberings
            .iter()
            .any(|numbering| numbering.level_formats[3] == format),
        "저장본에 형식 {format:?} 이 남는다"
    );
    reopened
}

#[test]
fn caret_before_non_code_character_follows_hancom_print() {
    // 한/글 2020(11.0.0.9172) Print: 같은 저장본을 HWPX 로 바꿔 4수준 형식만 고쳐 인쇄한 1쪽 「시간적 범위」 머리.
    // `^` 는 뒤 한 글자와 묶인 표지이며, 수준 코드가 아니면 그 글자를 그대로 그린다.
    for (format, head) in [("^^□", "^□"), ("^0□", "0□"), ("□^□", "□□"), ("□^", "□")]
    {
        let texts = page_texts(&with_level4_format(format));
        assert!(
            texts[0].contains(&format!("{head}시간적범위")),
            "형식 {format:?}: 1쪽에 「{head}시간적 범위」 가 없다: {}",
            texts[0]
        );
        // 관계: 머리 앞에 표지 `^` 가 더 남지 않는다(`^^□` 를 `^^□` 로 그리면 실패).
        assert!(
            !texts[0].contains(&format!("^{head}시간적범위")),
            "형식 {format:?}: 머리 앞에 ^ 가 남았다: {}",
            texts[0]
        );
        // 관계: 바꾼 머리를 앞에 단 4수준 제목 수는 원본과 같다(1쪽 3개).
        assert_eq!(
            texts[0].matches(&format!("{head}시")).count()
                + texts[0].matches(&format!("{head}자원")).count()
                + texts[0].matches(&format!("{head}과업")).count(),
            3,
            "형식 {format:?}"
        );
    }
}
