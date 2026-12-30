//! 관계형. 명시한 두 경로의 순서를 바꿔도 같은 스타일에서 각 문자를 지원하는 글꼴을 찾는다.
//! 주석 갱신 2026-12-30T11:55:04+09:00. 직전 파일 커밋 2026-12-30T11:40:06+09:00 (d180b2e0bc878c8e33f7f966ff6fd28a1a1106db).
//! 문자·자원 또는 선택 결과를 검사하며 쪽 일치율을 판정하지 않는다. 근거는 mydocs/tech/investigations/oldest4_20261230/9732.md에 있다.
//!
//! Native font identity contract, not a Hancom layout or pixel oracle.
//! The small renamed OFL font retains only A and declares independent SFNT
//! family, typographic, WWS and full-face naming records. The document below
//! is explicitly synthetic and has no stored line-segment expectations.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use rhwp::model::paragraph::{CharShapeRef, Paragraph};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::DocumentCore;

const PRIMARY: &str = "Rhwp Family Contract";

fn decision_for(
    requested: &str,
    character: char,
    paths: &[std::path::PathBuf],
) -> serde_json::Value {
    let mut core = DocumentCore::from_bytes(include_bytes!("../../samples/task-001.hwp"))
        .expect("public document supplies valid section and style defaults");
    let mut doc = core.document().clone();
    doc.sections.truncate(1);
    let mut paragraph = Paragraph::new_empty();
    paragraph.text = character.to_string();
    paragraph.char_count = character.len_utf16() as u32 + 1;
    paragraph.char_offsets = vec![0];
    paragraph.char_shapes = vec![CharShapeRef {
        start_pos: 0,
        char_shape_id: 0,
    }];
    paragraph.line_segs.clear();
    doc.sections[0].paragraphs = vec![paragraph];
    for font in doc.doc_info.font_faces.iter_mut().flatten() {
        font.name = requested.into();
        font.is_embedded = false;
        font.alt_name = None;
        font.default_name = None;
        font.subst_font = None;
    }
    core.set_document(doc);
    let renderer = SkiaLayerRenderer::new().with_font_paths(paths);
    let trace: serde_json::Value = serde_json::from_str(
        &renderer
            .get_font_decision_trace(&core, 0, r#"{"maxCharacters":64}"#)
            .expect("renderer-bound font observation"),
    )
    .expect("trace JSON");
    let text = character.to_string();
    let records: Vec<_> = trace["records"]
        .as_array()
        .expect("font records")
        .iter()
        .filter(|record| record["source"]["character"] == text.as_str())
        .collect();
    assert_eq!(records.len(), 1, "one synthetic source character");
    let native = records[0]["paint"]["native"].clone();
    assert_eq!(native["status"], "complete");
    assert_eq!(native["requested"], requested);
    native
}

fn decision(requested: &str) -> serde_json::Value {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/native_font_family_names");
    decision_for(requested, 'A', &[directory])
}

fn assert_supplied(requested: &str) {
    let native = decision(requested);
    assert_eq!(
        native["resolved"], PRIMARY,
        "declared family owns its program"
    );
    assert_eq!(native["source"], "custom");
    assert_eq!(native["failures"], serde_json::json!([]));
}

#[test]
fn primary_family_keeps_its_supplied_program() {
    assert_supplied(PRIMARY);
}

#[test]
fn localized_family_selects_the_same_supplied_program() {
    assert_supplied("검사용 가족 이름");
}

#[test]
fn typographic_family_selects_the_same_supplied_program() {
    assert_supplied("검사용 표기 가족");
}

#[test]
fn wws_family_selects_the_same_supplied_program() {
    assert_supplied("검사용 WWS 가족");
}

#[test]
fn full_face_record_does_not_become_a_family_alias() {
    assert_ne!(decision("검사용 전체 얼굴 이름")["resolved"], PRIMARY);
}

#[test]
fn explicit_postscript_identity_selects_its_supplied_program() {
    // name ID 6은 family 별칭이 아니라 이 Regular 프로그램의 고유 이름이다.
    assert_supplied("RhwpFamilyContract-Regular");
}

/// #9732. The two OFL Regular faces share a family but each tested glyph
/// belongs to exactly one file. A system fallback is never a valid match.
#[test]
fn separate_paths_supply_complementary_glyphs_for_the_same_style() {
    let fonts = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fonts");
    let latin = fonts.join("RHWPEquationLatinOnly.ttf");
    let cjk = fonts.join("RHWPEquationCJKRegular.ttf");
    for (path, present, absent) in [(&latin, '!', '가'), (&cjk, '가', '!')] {
        let bytes = std::fs::read(path).unwrap();
        let face = ttf_parser::Face::parse(&bytes, 0).unwrap();
        assert!(face.glyph_index(present).is_some());
        assert!(face.glyph_index(absent).is_none());
    }
    const FAMILY: &str = "RHWP Equation Contract";
    for paths in [[latin.clone(), cjk.clone()], [cjk, latin]] {
        for character in ['!', '가'] {
            let native = decision_for(FAMILY, character, &paths);
            assert_eq!(native["source"], "custom", "{character} in {paths:?}");
            assert_eq!(native["resolved"], FAMILY);
            assert_eq!(native["failures"], serde_json::json!([]));
        }
    }
}
