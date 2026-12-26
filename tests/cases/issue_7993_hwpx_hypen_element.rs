//! 검사 유형 관계형·고정형. 기존 제어 하이픈과 달리 추가 문서의 리터럴 U+00AD는 인쇄본의 전진 폭과 대조한다.
//! 주석 갱신 2026-12-26T23:28:34+09:00.
//! 직전 파일 변경 2026-12-26T20:04:54+09:00 (`d69464ad48a250cc15dc6477e2d064b64d74568a`).
//! 2026-12-26 측정. 96 DPI, PDFium, 색상 경계 보정 전 2px 이웃 raw 실루엣 일치율.
//! 원본 `samples/hwpx/rural-administration/rda-administration-2026.hwpx`.
//! 독립 인쇄본 `pdf/hwpx/rural-administration/rda-administration-2026-hwpx-2020.pdf`.
//! 13쪽 Native 98.07% / fresh WASM 98.14%.
//! 전체 63쪽 최저 Native 98.07%(13쪽) / fresh WASM 98.14%(13쪽).
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/rda/native/silhouette.tsv`.
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/rda/wasm/silhouette.tsv`.
//! 이하 기존 제어 하이픈 검사와 두 원본의 측정 이력.
//!
//! 검사 유형: 관계형.
//! 주석 갱신: 2026-11-03T04:02:37+09:00; 직전 파일 커밋: 2026-11-03T02:38:34+09:00 (159a0df0465db71c25f653016286b3dc2da074d6).
//! 2026-11-03, 96 DPI, 2px raw 실루엣, 독립 한컴 2024 Print: HWP 1쪽 Native 99.99638%·fresh WASM 100.00000%, HWPX 1쪽 Native 99.40819%·fresh WASM 99.40478%. 두 입력 모두 전체 1쪽이며 최저값은 해당 1쪽 수치다.
//! 근거: pdf/issue7993/soft-hyphen-2024.pdf 및 mydocs/pr/assets/issue_8315/followup8438/의 native-control-7993-{hwp,hwpx}.tsv·wasm-control-7993-{hwp,hwpx}.tsv와 양 경로 review·overlay PNG.
//! [#7993] 소프트 하이픈 제어 표기 — 한/글의 HWPX 요소 이름은 `<hp:hypen/>` 이다.
//!
//! 한/글은 소프트 하이픈 제어 문자를 `<hp:hypen/>` 으로 적고 `<hp:hyphen/>` 은 모르는 요소로
//! 버린다. 수정 전 rhwp 는 `hyphen` 으로 쓰고 `hyphen` 만 읽어, 한/글 HWPX 의 하이픈을 버려
//! 저장 줄 위치와 글자 수가 어긋났다. 그리기도 제어 표기 하이픈을 줄 중간에서 보이는 글자로
//! 그렸다 — 한/글은 줄 끝에서만 `-` 로 그리고 줄 중간에서는 폭 없이 감춘다. 리터럴 U+00AD 는
//! 한/글도 보통 글자로 그린다.
//!
//! 입력 `samples/issue7993/soft-hyphen.hwpx` 는 생성기 `gen_soft_hyphen.py` 의 출력이고,
//! `soft-hyphen-2024.hwp` 는 한/글 2024(13.0.0.564)가 이를 HWP 로 저장한 것(저장 줄 = 한/글 줄
//! 나눔), 정본 `pdf/issue7993/soft-hyphen-2024.pdf` 는 같은 한/글의 Print 출력이다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};

use rhwp::document_core::DocumentCore;
use rhwp::renderer::composer::{effective_text_for_metrics, ComposedTextRun};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const HWPX: &str = "samples/issue7993/soft-hyphen.hwpx";
const HWP: &str = "samples/issue7993/soft-hyphen-2024.hwp";
const SOFT_HYPHEN_CONTROL_BIT: u32 = 1 << 0x18;

#[test]
fn literal_soft_hyphen_keeps_source_advance_while_control_uses_its_display() {
    let source = "K\u{00AD}MOOC";
    let display = "K-MOOC";
    let literal = ComposedTextRun {
        text: source.into(),
        display_text: Some(display.into()),
        literal_soft_hyphen: true,
        ..Default::default()
    };
    assert_eq!(effective_text_for_metrics(&literal), source);

    let control = ComposedTextRun {
        literal_soft_hyphen: false,
        ..literal
    };
    assert_eq!(effective_text_for_metrics(&control), display);
}

fn read(path: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("read")
}

fn section_xml(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip");
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .expect("section0")
        .read_to_string(&mut xml)
        .expect("utf8");
    xml
}

#[test]
fn hwpx_hypen_element_is_read_and_written_back_with_hancom_spelling() {
    let source = read(HWPX);
    let element_count = section_xml(&source).matches("<hp:hypen/>").count();
    assert!(
        element_count >= 30,
        "표본의 <hp:hypen/> 수: {element_count}"
    );

    let core = DocumentCore::from_bytes(&source).expect("parse");
    let paragraphs = &core.document().sections[0].paragraphs;
    let read_count: usize = paragraphs
        .iter()
        .filter(|para| para.control_mask & SOFT_HYPHEN_CONTROL_BIT != 0)
        .map(|para| para.text.matches('\u{00AD}').count())
        .sum();
    assert_eq!(
        read_count, element_count,
        "<hp:hypen/> 마다 제어 표기 소프트 하이픈 한 글자"
    );
    let literal = paragraphs.last().expect("대조군 문단");
    assert!(
        literal.text.contains('\u{00AD}') && literal.control_mask & SOFT_HYPHEN_CONTROL_BIT == 0,
        "리터럴 U+00AD 문단은 제어 표기로 바뀌지 않는다"
    );

    let saved = section_xml(&core.export_hwpx_native().expect("export"));
    assert_eq!(
        saved.matches("<hp:hypen/>").count(),
        element_count,
        "한/글 표기 <hp:hypen/> 으로 같은 수를 되쓴다"
    );
    assert!(
        !saved.contains("<hp:hyphen/>"),
        "한/글이 버리는 <hp:hyphen/> 을 쓰지 않는다"
    );
    assert!(
        saved.contains("K\u{00AD}MOOC"),
        "리터럴 U+00AD 는 리터럴로 남는다"
    );
}

#[test]
fn soft_hyphen_control_is_drawn_only_at_line_end() {
    let doc = HwpDocument::from_bytes(&read(HWP)).expect("parse");
    assert_eq!(doc.page_count(), 1, "정본 PDF 와 같은 1쪽");
    let tree: Value = serde_json::from_str(&doc.get_page_render_tree(0).unwrap()).unwrap();

    // 본문 글줄마다 (모델 문자열, 그리는 문자열).
    let mut lines: Vec<(String, String)> = Vec::new();
    fn walk(node: &Value, out: &mut Vec<(String, String)>) {
        if node["type"] == "TextLine" {
            let runs: Vec<&Value> = node["children"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|child| child["type"] == "TextRun")
                .collect();
            let model: String = runs.iter().filter_map(|r| r["text"].as_str()).collect();
            let drawn: String = runs
                .iter()
                .filter_map(|r| r["displayText"].as_str().or(r["text"].as_str()))
                .collect();
            out.push((model, drawn));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, out);
        }
    }
    walk(&tree, &mut lines);

    let mut line_end_breaks = 0;
    for (model, drawn) in &lines {
        if model.contains("대조군") {
            assert!(model.contains('\u{00AD}'), "원문 리터럴 보존: {model:?}");
            assert!(
                drawn.contains("K-MOOC") && drawn.contains("Bundes-verfassungs-gericht"),
                "리터럴 U+00AD 는 인쇄처럼 하이픈으로 표시한다: {drawn:?}"
            );
            continue;
        }
        assert!(
            !drawn.contains('\u{00AD}'),
            "제어 표기 소프트 하이픈을 글자로 그리지 않는다: {drawn:?}"
        );
        let model_trimmed = model.trim_end();
        let breaks_at_hyphen = model_trimmed.ends_with('\u{00AD}');
        let mid_line = model_trimmed.matches('\u{00AD}').count() - usize::from(breaks_at_hyphen);
        if breaks_at_hyphen {
            line_end_breaks += 1;
            assert!(
                drawn.trim_end().ends_with('-'),
                "소프트 하이픈에서 끊긴 줄은 끝에 `-` 를 그린다: {drawn:?}"
            );
        }
        assert_eq!(
            drawn.trim_end().matches('-').count(),
            model_trimmed.matches('-').count() + usize::from(breaks_at_hyphen),
            "줄 중간 소프트 하이픈 {mid_line}개는 보이지 않는다: {drawn:?}"
        );
    }
    assert!(
        (5..=24).contains(&line_end_breaks),
        "한/글이 소프트 하이픈에서 끊은 줄 수가 범위를 벗어났다: {line_end_breaks}"
    );
}

#[test]
fn literal_soft_hyphen_in_hft_uses_the_print_supplier_advance() {
    fn find_run(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "본청\u{00AD}소속")
        {
            return Some(node);
        }
        node.children.iter().find_map(find_run)
    }
    let bytes = read("samples/hwpx/rural-administration/rda-administration-2026.hwpx");
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let tree = core.build_page_render_tree(12).unwrap();
    let text = find_run(&tree.root).unwrap();
    let RenderNodeType::TextRun(run) = &text.node_type else {
        unreachable!()
    };
    use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
    let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
    let width = positions[3] - positions[2];
    assert!((width - 7.2).abs() < 0.2, "U+00AD 전진 폭: {width}");
}
