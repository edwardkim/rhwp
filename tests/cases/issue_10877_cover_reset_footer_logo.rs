//! 관계형·고정형. 앞 간격만큼 되감긴 제목의 쪽 경계(#10877)와 글 뒤로 꼬리말 그림(#10878).
//! 주석 갱신: 2026-12-26 22:40 KST (새 파일)
//! 측정: 2026-12-26, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 5쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: 99.00 / 99.94 (수정 전 Native 1.09)
//! - 1쪽 100.00 / 99.94, 2쪽 99.96 / 100.00, 3쪽 99.00 / 100.00
//! - 4쪽 100.00 / 100.00, 5쪽 99.71 / 100.00
//!
//! 증거: `mydocs/pr/assets/issue_10877/{native,wasm,base}/`.
//!
//! 견본은 공공 연구용역 보고서(1170000-201700002)의 앞부분만 남기고 글을 같은 길이의 중립
//! 문자로, 그림을 단색으로 바꾼 것이다. 저장 줄과 문단 속성은 그대로이고, 구역 1 의 표는
//! 앞 5행만 남겼다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::paragraph::ColumnBreakType;
use rhwp::model::shape::TextWrap;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const SAMPLE: &str = "samples/issue10877/cover-reset-footer-logo.hwp";
/// 구역 0 에서 둘째 쪽을 여는 제목. 저장 줄 위치와 앞 간격이 모두 10000HU 다.
const TITLE_PARA: usize = 5;
const TITLE: &str = "가 가 가";

fn load() -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱")
}

fn edited(change: impl FnOnce(&mut Document)) -> HwpDocument {
    let mut doc = load();
    let mut document = doc.document().clone();
    change(&mut document);
    doc.set_document(document);
    doc
}

/// 쪽(1부터)의 `area` 아래에 있는 `(종류, 글, 위, 아래)`.
fn nodes(doc: &HwpDocument, page: u32, area: &str) -> Vec<(String, String, f64, f64)> {
    fn walk(node: &Value, area: &str, inside: bool, out: &mut Vec<(String, String, f64, f64)>) {
        let kind = node["type"].as_str().unwrap_or_default();
        let children = || node["children"].as_array().into_iter().flatten();
        if inside {
            let text = children().filter_map(|c| c["text"].as_str()).collect();
            let top = node["bbox"]["y"].as_f64().unwrap_or_default();
            let height = node["bbox"]["h"].as_f64().unwrap_or_default();
            out.push((kind.to_string(), text, top, top + height));
        }
        for child in children() {
            walk(child, area, inside || kind == area, out);
        }
    }
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    let mut out = Vec::new();
    walk(
        &serde_json::from_str(&tree).expect("JSON"),
        area,
        false,
        &mut out,
    );
    out
}

fn body_lines(doc: &HwpDocument, page: u32) -> Vec<String> {
    let lines = nodes(doc, page, "Body").into_iter();
    lines
        .filter(|n| n.0 == "TextLine" && !n.1.trim().is_empty())
        .map(|n| n.1.trim().to_string())
        .collect()
}

fn logo_top(doc: &HwpDocument) -> f64 {
    let footer = nodes(doc, 4, "Footer").into_iter();
    let mut logos = footer.filter(|n| n.0 == "Image");
    logos.next().expect("꼬리말 로고").2
}

/// 저장 좌표가 자기 앞 간격으로 되감긴 제목은 한/글 Print 처럼 둘째 쪽의 첫 줄이다.
#[test]
fn title_rewound_to_its_own_spacing_opens_the_second_page() {
    let doc = load();
    assert_eq!(doc.page_count(), 5, "한/글 2020 Print 전체 쪽수");
    assert!(!body_lines(&doc, 1).iter().any(|line| line == TITLE));
    assert_eq!(body_lines(&doc, 2)[0], TITLE);
}

/// 반례: 되감긴 좌표가 앞 간격과 다르면 쪽의 첫 줄이라는 증거가 아니다.
#[test]
fn rewind_that_differs_from_the_spacing_keeps_the_page() {
    let doc = edited(|document| {
        document.sections[0].paragraphs[TITLE_PARA].line_segs[0].vertical_pos -= 2_000;
    });
    assert!(body_lines(&doc, 1).iter().any(|line| line == TITLE));
}

/// 반례: 앞 줄의 저장 끝이 지금 흐름 자리와 다르면 그 사다리의 쪽은 이 쪽이 아니다.
#[test]
fn rewind_from_another_flow_position_keeps_the_page() {
    let doc = edited(|document| {
        document.sections[0].paragraphs[TITLE_PARA - 1].line_segs[0].vertical_pos -= 20_000;
    });
    assert!(body_lines(&doc, 1).iter().any(|line| line == TITLE));
}

/// 반례: 줄 전진이 0 인 문단 뒤에서는 같은 쪽 둘째 문단도 자기 앞 간격에 놓인다. 앞 줄보다
/// 위로 되감기지 않았으므로 쪽 경계가 아니다.
#[test]
fn spacing_position_without_a_rewind_keeps_the_page() {
    let doc = edited(|document| {
        let blank_shape = document.sections[0].paragraphs[6].para_shape_id;
        let paragraphs = &mut document.sections[2].paragraphs;
        let mut heading = paragraphs[0].clone();
        heading.controls.clear();
        heading.column_type = ColumnBreakType::None;
        heading.raw_break_type = 0;
        assert_eq!(heading.line_segs[0].vertical_pos, 850);
        let host = &mut paragraphs[0];
        host.text.clear();
        host.char_offsets.clear();
        host.para_shape_id = blank_shape;
        let line = &mut host.line_segs[0];
        line.vertical_pos = 0;
        line.line_spacing = -line.line_height;
        paragraphs.insert(1, heading);
    });
    assert_eq!(doc.page_count(), 5);
}

/// 글 뒤로 그림은 꼬리말의 다음 글줄을 밀지 않는다. 로고 위끝은 한/글 2020 Print 와 같다.
#[test]
fn behind_text_logo_does_not_push_the_footer_line() {
    let top = logo_top(&load());
    assert!((top - 694.0).abs() <= 2.0, "로고 위끝 {top:.1}");
}

/// 반례: 자리차지 그림은 다음 글줄을 자기 높이만큼 민다. 아래 정렬이라 그만큼 올라간다.
#[test]
fn top_and_bottom_logo_still_pushes_the_footer_line() {
    let behind = logo_top(&load());
    let doc = edited(|document| {
        let paragraph = &mut document.sections[1].paragraphs[1];
        let Control::Table(table) = &mut paragraph.controls[0] else {
            panic!("구역 1 의 표");
        };
        let mut changed = 0;
        for control in table
            .cells
            .iter_mut()
            .flat_map(|cell| &mut cell.paragraphs)
            .flat_map(|para| &mut para.controls)
        {
            let Control::Footer(footer) = control else {
                continue;
            };
            for control in footer.paragraphs.iter_mut().flat_map(|p| &mut p.controls) {
                if let Control::Picture(picture) = control {
                    assert_eq!(picture.common.text_wrap, TextWrap::BehindText);
                    picture.common.text_wrap = TextWrap::TopAndBottom;
                    changed += 1;
                }
            }
        }
        assert_eq!(changed, 1);
    });
    let top = logo_top(&doc);
    assert!(top < behind - 10.0, "{top:.1} / {behind:.1}");
}
