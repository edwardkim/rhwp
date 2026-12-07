//! 관계형·고정형 — [#10045] 표 캡션의 번호 문단도 본문 번호 문단과 한 계수기로 센다. 캡션·본문
//! 번호 문단의 그린 번호 순서(관계형)와 독립 Print 의 번호 값·쪽 소속·쪽수(고정형)를 검사한다.
//! 주석 갱신: 2026-12-08 02:45 KST(+0900) (새 파일)
//!
//! 입력: `samples/issue10045/caption_numbering.hwp` — 공개 문서 「(다자기구) 감염병 중간보고서」
//! (질병관리청, HWP 5.1.0.1) 18~23쪽 발췌본. `rhwp extract-pages --from 18 --to 23` 뒤 두 캡션
//! 표와 「인플루엔자 감시 …」 본문 번호 문단 사이의 문단, 쪽 장식 묶음 개체 2개, 마지막 표를
//! 지우고 한/글 2020(11.0.0.9172)으로 다시 저장했다(저장 줄은 한/글이 다시 만든 값).
//! 구역 0 은 캡션 번호 문단이 든 표 2개(문단 6·8, 캡션 문단 모양 69 = 번호 `〈표 2-^1〉`) 뒤에 같은
//! 문단 모양의 본문 번호 문단(문단 11)이 온다.
//!
//! 기준: `pdf/issue10045/caption_numbering-2020.pdf` — 위 입력의 한/글 2020 Hancom PDF Print, 3쪽.
//! 1쪽에 〈표 2-1〉·〈표 2-2〉(캡션), 2쪽에 〈표 2-3〉(본문 문단)을 그린다. 원본 전체에서도 한/글
//! 2020 Print 는 캡션과 본문 번호 문단을 〈표 2-1〉~〈표 2-8〉로 이어 센다.
//!
//! 측정: 2026-12-08, `scripts/visual_sweep.py --silhouette-only --dpi 96`(색상 경계 보정 전 2px 이웃 raw
//! 실루엣), 글꼴 `RHWP_FONT_PATH` = KoPub 공개 TTF 6종(rhwp `native_webfonts` 의 고정 출처·SHA-256 과 같음)
//! + `~/Library/Fonts`. 전체 3쪽(한/글 2020 Print 3쪽과 같음).
//! - Native(head `1b5c1d5454`): 1·2·3쪽 100.00% — 전쪽 최저 100.00%
//! - fresh WASM(같은 head): 1·2·3쪽 100.00% — 전쪽 최저 100.00%
//! - 수정 전 Native(base `13aec302fc`): 2쪽 99.91%(〈표 2-1〉을 그림, 한/글은 〈표 2-3〉)
//!
//! 증거: `mydocs/pr/assets/issue_10045/{native,wasm}/caption_numbering_silhouette.tsv` 와 같은 폴더의
//! 1·2쪽 review·overlay PNG, `mydocs/pr/assets/issue_10045/base-native/` 의 수정 전 2쪽 review PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10045/caption_numbering.hwp";
/// 한/글 2020 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 3;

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

/// 쪽마다 그린 「〈표 2-N〉」 번호의 N (그린 순서).
fn painted_table_numbers(core: &DocumentCore) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
        let mut runs = Vec::new();
        collect_runs(&tree.root, &mut runs);
        let text = runs.concat();
        for (start, _) in text.match_indices("〈표 2-") {
            let digits: String = text[start + "〈표 2-".len()..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            let number = digits
                .parse()
                .unwrap_or_else(|_| panic!("{page}쪽 번호를 읽지 못했다: {text}"));
            out.push((page, number));
        }
    }
    out
}

#[test]
fn page_count_matches_independent_print() {
    assert_eq!(core().page_count(), PRINT_PAGE_COUNT);
}

#[test]
fn caption_and_body_numbered_paragraphs_share_one_counter() {
    let numbers = painted_table_numbers(&core());
    let values: Vec<u32> = numbers.iter().map(|(_, number)| *number).collect();
    // 관계: 문서 순서로 그린 번호는 1 부터 하나씩 늘어난다(캡션 번호도 계수기를 진행한다).
    let expected: Vec<u32> = (1..=values.len() as u32).collect();
    assert_eq!(values, expected, "그린 번호 {numbers:?}");
    // 고정: 한/글 2020 Print — 1쪽 캡션 〈표 2-1〉·〈표 2-2〉, 2쪽 본문 문단 〈표 2-3〉.
    assert_eq!(numbers, vec![(0, 1), (0, 2), (1, 3)]);
}
