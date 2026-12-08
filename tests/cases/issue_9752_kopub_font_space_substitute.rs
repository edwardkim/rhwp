//! 관계형 — [#9752] `useFontSpace` 영문 슬롯의 KoPub 계열 원 글꼴이 없어 다른 프로그램으로
//! 그리면 한/글은 공백을 반각(0.5em)으로 두고, KoPub 이 아닌 결측 글꼴과 설치된 글꼴은 그
//! 프로그램 자체의 공백(한컴바탕 341/1024em)을 쓴다. 제목 줄의 공백 전진과 글자 크기의 비율을
//! 검사한다.
//! 주석 갱신: 2026-12-07 16:28 KST(+0900) (새 파일)
//!
//! 입력은 공개 문서 「제21대 대통령선거 경선후보자 및 그 후원회의 정치자금 회계실무
//! [별지서식]」(HWP 5.1.0.1, 한/글 2018 저장)에서 만들었다.
//! - `samples/issue9752/kopub_title_font_space.hwp` — `rhwp extract-pages --from 43 --to 43`
//!   발췌본. 제목 「영수증 그 밖의 증빙서류 사본」(21pt, char shape 203)은 일곱 슬롯 모두
//!   KoPub바탕체 Bold(대체 글꼴 한컴바탕)이고 `useFontSpace=1` 이다.
//! - `samples/issue9752/missing_non_kopub_title_font_space.hwp` — 위 발췌본의 제목만
//!   `rhwp edit apply-char-format` 으로 「페이퍼로지 7 Bold」(문서의 기존 결측 글꼴, 대체 한컴바탕).
//! - `samples/issue9752/installed_title_font_space.hwp` — 같은 방법으로 제목만 「한컴바탕」.
//!
//! 기준: 각 입력과 같은 이름의 `pdf/issue9752/*-2020.pdf` — 한/글 2020(11.0.0.9172) Hancom PDF
//! Print, 각 1쪽. 출력 환경에는 KoPub·페이퍼로지가 없고 글자는 모두 Haansoft Batang 으로 그려진다.
//! 제목 첫 낱말과 둘째 낱말 사이 공백 전진: KoPub 10.55pt(0.50em), 페이퍼로지 7.08pt,
//! 한컴바탕 7.08pt(0.337em).
//!
//! 측정: 2026-12-07, `scripts/visual_sweep.py --silhouette-only`(색상 경계 보정 전 2px 이웃 raw 실루엣,
//! 96 DPI), 글꼴 `~/Library/Fonts`. 각 전체 1쪽(한/글 2020 Print 1쪽과 같음).
//! 시각 측정은 세 입력 모두 기준 PDF 출력 환경(문서의 KoPub 계열 → Haansoft Batang, 원본 폭 보존 안 함)
//! 글꼴 환경을 `--font-environment` 로 지정했다.
//! - `kopub_title_font_space`: Native(head `30f3a81b85`) 100.00% / fresh WASM 100.00%, 수정 전 Native(base `eada9623a7`) 99.99%
//!   (머리 「【작성예시 1-4】」의 KoPub돋움 공백이 대체 글꼴 공백 0.332em → 반각 0.5em)
//! - `missing_non_kopub_title_font_space`: Native 100.00% / fresh WASM 100.00%, 수정 전 99.99%
//! - `installed_title_font_space`: Native 100.00% / fresh WASM 100.00%, 수정 전 99.99%
//!
//! 세 입력 모두 전쪽 최저값은 두 경로에서 100.00%다.
//!
//! 증거: `mydocs/pr/assets/issue_9752/{native,wasm,base-native}/*_silhouette.tsv` 와 같은 폴더의
//! review·overlay PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType, TextRunNode};

const TITLE: &str = "영수증 그 밖의 증빙서류 사본";
/// HBATANG.TTF 의 U+0020 전진(341/1024em).
const HAANSOFT_BATANG_SPACE_EM: f64 = 341.0 / 1024.0;

fn open(path: &str, substitution: Option<&str>) -> DocumentCore {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let mut core = DocumentCore::from_bytes(&bytes).expect("fixture 를 연다");
    if let Some(source) = substitution {
        // 기준 PDF 출력 환경: 원 글꼴이 없어 한컴바탕으로 그린다.
        let environment = FontEnvironment::from_json(&format!(
            r#"{{"id":"hancom2020-missing-title-font","preserveSourceMetrics":false,"substitutions":{{"{source}":"Haansoft Batang"}}}}"#
        ))
        .expect("글꼴 환경");
        core.set_font_environment(Some(environment))
            .expect("글꼴 환경 적용");
    }
    core
}

fn find_title(node: &RenderNode) -> Option<TextRunNode> {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.text.contains(TITLE) {
            return Some(run.clone());
        }
    }
    node.children.iter().find_map(find_title)
}

/// 제목 「영수증」 다음 공백의 전진 / 글자 크기(em).
fn title_space_em(core: &DocumentCore) -> f64 {
    let tree = core.build_page_render_tree(0).expect("1쪽");
    let run = find_title(&tree.root).expect("제목 글줄");
    let offset = run.text.find(TITLE).expect("제목 위치");
    let start = run.text[..offset].chars().count();
    let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
    // 「영 수 증 ␣ 그」: 공백은 제목의 네 번째 글자다.
    let space = positions[start + 4] - positions[start + 3];
    space / run.style.font_size
}

#[test]
fn kopub_latin_slot_drawn_by_substitute_uses_half_width_space() {
    let core = open(
        "samples/issue9752/kopub_title_font_space.hwp",
        Some("KoPub바탕체 Bold"),
    );
    let em = title_space_em(&core);
    assert!(
        (em - 0.5).abs() <= 0.01,
        "KoPub 원 글꼴이 없어 대체로 그린 useFontSpace 공백은 반각이다: {em:.3}em"
    );
}

#[test]
fn missing_non_kopub_latin_slot_keeps_substitute_space() {
    let core = open(
        "samples/issue9752/missing_non_kopub_title_font_space.hwp",
        Some("페이퍼로지 7 Bold"),
    );
    let em = title_space_em(&core);
    assert!(
        (em - HAANSOFT_BATANG_SPACE_EM).abs() <= 0.01,
        "KoPub 이 아닌 결측 글꼴은 대체 프로그램의 공백을 쓴다: {em:.3}em"
    );
}

#[test]
fn installed_latin_slot_keeps_its_own_space() {
    let core = open("samples/issue9752/installed_title_font_space.hwp", None);
    let em = title_space_em(&core);
    assert!(
        (em - HAANSOFT_BATANG_SPACE_EM).abs() <= 0.01,
        "설치된 글꼴은 자기 공백을 쓴다: {em:.3}em"
    );
}

/// 기준 PDF 출력 환경: 문서의 KoPub 계열 글꼴이 모두 없어 한컴바탕으로 그린다.
const HANCOM_PRINT_WITHOUT_KOPUB: &str = r#"{
  "id": "hancom2020-print-without-kopub",
  "preserveSourceMetrics": false,
  "substitutions": {
    "KoPub돋움체 Bold": "Haansoft Batang",
    "KoPub돋움체 Light": "Haansoft Batang",
    "KoPub돋움체 Medium": "Haansoft Batang",
    "KoPub바탕체 Light": "Haansoft Batang",
    "KoPub바탕체 Bold": "Haansoft Batang"
  }
}"#;

/// 머리 「【작성예시 1-4】」의 「시」 다음 공백 전진 / 글자 크기(em)와 글꼴 이름.
fn label_space_em(core: &DocumentCore) -> (f64, String) {
    fn find(node: &RenderNode) -> Option<TextRunNode> {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text.contains("작성예시") {
                return Some(run.clone());
            }
        }
        node.children.iter().find_map(find)
    }
    let tree = core.build_page_render_tree(0).expect("1쪽");
    let run = find(&tree.root).expect("머리 글줄");
    let chars: Vec<char> = run.text.chars().collect();
    let space = chars
        .windows(2)
        .position(|pair| pair == ['시', ' '])
        .expect("「시」 다음 공백")
        + 1;
    let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
    (
        (positions[space + 1] - positions[space]) / run.style.font_size,
        run.style.font_family.clone(),
    )
}

#[test]
fn kopub_dotum_label_drawn_by_substitute_uses_half_width_space() {
    let bytes = std::fs::read("samples/issue9752/kopub_title_font_space.hwp").expect("fixture");
    let mut core = DocumentCore::from_bytes(&bytes).expect("fixture 를 연다");
    core.set_font_environment(Some(
        FontEnvironment::from_json(HANCOM_PRINT_WITHOUT_KOPUB).expect("글꼴 환경"),
    ))
    .expect("글꼴 환경 적용");
    let (em, family) = label_space_em(&core);
    assert!(
        (em - 0.5).abs() <= 0.01,
        "KoPub 돋움 원 글꼴이 없어 대체로 그린 머리 공백도 반각이다: {em:.3}em ({family})"
    );
}
