//! 실제 조판 구간의 문자 경계와 이미지 중심·재열기 계약 (#10120).
use rhwp::document_core::DocumentCore;
use rhwp::model::{control::Control, shape::TextWrap};
use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn fixture() -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "이름 {{로고}} (인) \u{F012B}")
        .unwrap();
    doc.apply_char_format_native(0, 0, 5, 7, r#"{"bold":true}"#)
        .unwrap();
    doc
}

#[test]
fn find_across_runs_and_expand_hancom_sign_mark() {
    let doc = fixture();
    let anchors = doc.find_text_anchors_native("{{로고}}").unwrap();
    assert_eq!(anchors.len(), 1);
    assert!(anchors[0].bbox.width > 0.0);
    let signs = doc.find_text_anchors_native("(인)").unwrap();
    assert_eq!(signs.len(), 2);
    assert!(signs[0].bbox.x < signs[1].bbox.x);
    assert!(doc.find_text_anchors_native("로고}} (인").unwrap().len() == 1);
    assert!(doc
        .find_text_anchors_native("다른 문자열")
        .unwrap()
        .is_empty());
}

#[test]
fn cli_places_and_preserves_text_across_hwp_and_hwpx_roundtrip() {
    let doc = fixture();
    let dir = std::env::temp_dir().join(format!("rhwp-10120-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let image = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/images/moogung.jpg");
    for (extension, bytes) in [
        ("hwp", doc.export_hwp_native().unwrap()),
        ("hwpx", doc.export_hwpx_native().unwrap()),
    ] {
        let input = dir.join(format!("input.{extension}"));
        let output = dir.join(format!("output.{extension}"));
        fs::write(&input, bytes).unwrap();
        let run = |extra: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_rhwp"))
                .args([
                    "edit",
                    "insert-image",
                    input.to_str().unwrap(),
                    "--image",
                    image.to_str().unwrap(),
                    "--width",
                    "600",
                    "--height",
                    "600",
                    "-o",
                    output.to_str().unwrap(),
                    "--json",
                ])
                .args(extra)
                .output()
                .unwrap()
        };
        assert_eq!(run(&["--at-text", "(인)"]).status.code(), Some(2));
        assert!(!output.exists());
        assert_eq!(
            run(&["--at-text", "(인)", "--page", "0"]).status.code(),
            Some(2)
        );
        let result = run(&["--at-text", "(인)", "--occurrence", "1"]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let envelope: Value = serde_json::from_slice(&result.stdout).unwrap();
        let original = DocumentCore::from_bytes(&fs::read(&input).unwrap()).unwrap();
        let reopened = DocumentCore::from_bytes(&fs::read(&output).unwrap()).unwrap();
        let expected = original.find_text_anchors_native("(인)").unwrap();
        let actual = reopened.find_text_anchors_native("(인)").unwrap();
        assert_eq!(expected.len(), actual.len());
        assert_eq!(original.page_count(), reopened.page_count());
        for (a, b) in expected.iter().zip(&actual) {
            assert!((a.bbox.x - b.bbox.x).abs() < 0.1 && (a.bbox.y - b.bbox.y).abs() < 0.1);
        }
        let anchor = &expected[1];
        let x = envelope["x"].as_u64().unwrap() as f64 / 75.0 + 4.0;
        let y = envelope["y"].as_u64().unwrap() as f64 / 75.0 + 4.0;
        assert!((x - (anchor.bbox.x + anchor.bbox.width / 2.0)).abs() < 0.02);
        assert!((y - (anchor.bbox.y + anchor.bbox.height / 2.0)).abs() < 0.02);
        let p = &reopened.document().sections[envelope["section"].as_u64().unwrap() as usize]
            .paragraphs[envelope["paragraph"].as_u64().unwrap() as usize];
        assert!(
            matches!(&p.controls[envelope["ctrl"].as_u64().unwrap() as usize],Control::Picture(p) if p.common.text_wrap == TextWrap::InFrontOfText)
        );
        fs::remove_file(&input).unwrap();
        fs::remove_file(&output).unwrap();
    }
    fs::remove_dir(&dir).unwrap();
}
