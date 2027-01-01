//! 관계형·고정형. 문서 #519에서 글자로 저장된 붙은 빈칸(U+00A0)이 영문 글꼴의 글리프 폭으로 나아가는지를 같은 줄의 일반 공백과 견주어 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2027-01-01T04:06:18+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #519 handover-forms.hwp: 전체 43쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 100.00 / 99.94, 20쪽 100.00 / 100.00.
//!   전쪽 최저: Native 100.00(1쪽), fresh WASM 99.94(1쪽).
//! 증거: mydocs/pr/assets/issue_510_page_end_rows/forms/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::TextStyle;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const FORMS: &str = "samples/docs519/handover-forms.hwp";

fn open() -> HwpDocument {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FORMS);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let doc = HwpDocument::from_bytes(&bytes).expect("open");
    assert_eq!(doc.page_count(), 43);
    doc
}

/// 그 쪽에서 `marker` 를 담은 줄의 글자와 전진폭을 왼쪽부터 준다.
fn advances(doc: &HwpDocument, number: u32, marker: &str) -> Vec<(char, f64)> {
    let layout: Value =
        serde_json::from_str(&doc.get_page_text_layout_native(number - 1).unwrap()).unwrap();
    let runs = layout["runs"].as_array().unwrap();
    let top = |run: &Value| run["y"].as_f64().unwrap();
    let found = runs
        .iter()
        .find(|run| run["text"].as_str().unwrap().contains(marker))
        .unwrap_or_else(|| panic!("{marker}"));
    let mut line: Vec<_> = runs
        .iter()
        .filter(|run| (top(run) - top(found)).abs() < 1.0)
        .collect();
    line.sort_by(|a, b| {
        a["x"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["x"].as_f64().unwrap())
    });
    line.iter()
        .flat_map(|run| {
            let edges = run["charX"].as_array().unwrap();
            let edge = |at: usize| edges[at].as_f64().unwrap();
            run["text"]
                .as_str()
                .unwrap()
                .chars()
                .enumerate()
                .map(|(at, ch)| (ch, edge(at + 1) - edge(at)))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// 함초롬바탕의 U+00A0 은 0.3em 이고 일반 공백은 0.5em 이다. 인쇄본 20쪽의 안내 줄은
/// 붙은 빈칸 셋이 4.00px 씩, 다음 공백이 6.56px 를 차지한다.
#[test]
fn docs_519_literal_no_break_space_uses_the_latin_glyph_advance() {
    let doc = open();
    let line = advances(&doc, 20, "별도");
    let lead: Vec<_> = line.iter().take(4).collect();
    let space = lead[3].1;
    assert_eq!(lead[3].0, ' ');
    for (ch, advance) in &lead[..3] {
        assert_eq!(*ch, '\u{00A0}');
        assert!((advance / space - 0.6).abs() < 0.03, "{advance} {space}");
    }
}

/// 굵은 함초롬바탕의 U+00A0 도 0.3em 이다. 인쇄본 1쪽 "합 천 군" 줄은 13.5pt 굵은 글자에서
/// 붙은 빈칸이 5.38px, 일반 공백이 8.96px 를 차지한다.
#[test]
fn docs_519_bold_literal_no_break_space_keeps_the_same_advance() {
    let doc = open();
    let line = advances(&doc, 1, "합");
    let space = line.iter().find(|(ch, _)| *ch == ' ').unwrap().1;
    let joined: Vec<_> = line.iter().filter(|(ch, _)| *ch == '\u{00A0}').collect();
    assert!(joined.len() >= 39);
    for (_, advance) in joined {
        assert!((advance / space - 0.6).abs() < 0.03, "{advance} {space}");
    }
}

/// 제어문자로 저장된 묶음 빈칸은 영문 글리프 폭을 받지 않고 일반 공백처럼 반각으로 나아간다.
#[test]
fn docs_519_control_no_break_space_keeps_the_half_width() {
    let control = TextStyle {
        font_family: "함초롬바탕".into(),
        font_size: 20.0,
        ..Default::default()
    };
    let advance = |text: &str, style: &TextStyle| {
        let positions = EmbeddedTextMeasurer.compute_char_positions(text, style);
        positions[1] - positions[0]
    };
    let half = advance(" ", &control);
    assert!((advance("\u{00A0}", &control) - half).abs() < 0.1);
}
