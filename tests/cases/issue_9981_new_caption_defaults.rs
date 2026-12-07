//! [고정형 회귀] 크기와 간격을 생략한 그림·도형 캡션에는 30mm와 3mm를 적용한다.
//! 주석 갱신 2026-12-07 11:36:30 KST. 직전 파일 변경 2026-12-07T10:03:32+09:00 `9746ca6782`.
//! 2026-12-07 한컴 2024 Print와 96 DPI·2px raw 실루엣을 대조했다.
//! 도형과 자연 해상도 128px 그림 각 1쪽은 Native와 fresh WASM 모두 100.00%였다.
//! 전쪽 TSV, 비교 PNG 및 기준 인쇄는 mydocs/pr/assets/arcsolver-20261207/README.md에 있다.
//!
//! 표 캡션은 이미 크기 8504, 간격 850으로 만든다. Studio 캡션 넣기도 같은 값을 보낸다.
//! 그림·도형은 `{"hasCaption":true}`만 받으면 크기와 간격이 0인 캡션을 만들어, 캡션이
//! 개체에 붙어 그려졌다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::PathBuf;

use rhwp::document_core::DocumentCore;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const WIDTH: i64 = 8504;
const SPACING: i64 = 850;

/// 빈 문서에 그림 하나를 넣고 (문서, 문단, 컨트롤)을 돌려준다.
fn picture() -> (HwpDocument, usize, usize) {
    let png =
        std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/logo/logo-16.png"))
            .expect("tiny png");
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    let result = doc
        .insert_picture_native(
            0,
            0,
            0,
            &[],
            &png,
            9600,
            9600,
            16,
            16,
            "png",
            "",
            None,
            None,
        )
        .expect("그림 넣기");
    let v: Value = serde_json::from_str(&result).unwrap();
    (
        doc,
        v["paraIdx"].as_u64().unwrap() as usize,
        v["controlIdx"].as_u64().unwrap() as usize,
    )
}

fn rectangle() -> (DocumentCore, usize, usize) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let result = core
        .create_shape_control_native(
            0,
            0,
            0,
            6000,
            3000,
            1000,
            1000,
            false,
            "InFrontOfText",
            "rectangle",
            false,
            false,
            &[],
        )
        .unwrap();
    let v: Value = serde_json::from_str(&result).unwrap();
    (
        core,
        v["paraIdx"].as_u64().unwrap() as usize,
        v["controlIdx"].as_u64().unwrap() as usize,
    )
}

/// 속성 JSON의 (캡션 크기, 캡션 간격).
fn caption(props: &str) -> (i64, i64) {
    let v: Value = serde_json::from_str(props).unwrap();
    assert_eq!(v["hasCaption"], true, "{props}");
    (
        v["captionWidth"].as_i64().unwrap(),
        v["captionSpacing"].as_i64().unwrap(),
    )
}

fn reopened(core: &DocumentCore) -> [(&'static str, DocumentCore); 3] {
    [
        (
            "export_hwp_with_adapter_snapshot",
            DocumentCore::from_bytes(&core.export_hwp_with_adapter_snapshot().unwrap()).unwrap(),
        ),
        (
            "export_hwp_native",
            DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap(),
        ),
        (
            "export_hwpx_native",
            DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap(),
        ),
    ]
}

#[test]
fn a_new_picture_caption_gets_the_default_size_and_gap() {
    let (mut doc, para, ctrl) = picture();
    doc.set_picture_properties_native(0, para, ctrl, r#"{"hasCaption":true}"#)
        .unwrap();
    let props = doc.get_picture_properties_native(0, para, ctrl).unwrap();
    assert_eq!(caption(&props), (WIDTH, SPACING));
    for (path, saved) in reopened(&doc) {
        let props = saved.get_picture_properties_native(0, para, ctrl).unwrap();
        assert_eq!(caption(&props), (WIDTH, SPACING), "{path}");
    }
}

#[test]
fn a_new_shape_caption_gets_the_default_size_and_gap() {
    let (mut core, para, ctrl) = rectangle();
    core.set_shape_properties_native(0, para, ctrl, r#"{"hasCaption":true}"#)
        .unwrap();
    let props = core.get_shape_properties_native(0, para, ctrl).unwrap();
    assert_eq!(caption(&props), (WIDTH, SPACING));
    for (path, saved) in reopened(&core) {
        let props = saved.get_shape_properties_native(0, para, ctrl).unwrap();
        assert_eq!(caption(&props), (WIDTH, SPACING), "{path}");
    }
}

#[test]
fn a_given_caption_size_and_gap_still_win() {
    let given = r#"{"hasCaption":true,"captionWidth":5000,"captionSpacing":300}"#;
    let (mut doc, para, ctrl) = picture();
    doc.set_picture_properties_native(0, para, ctrl, given)
        .unwrap();
    let props = doc.get_picture_properties_native(0, para, ctrl).unwrap();
    assert_eq!(caption(&props), (5000, 300));
    let (mut core, para, ctrl) = rectangle();
    core.set_shape_properties_native(0, para, ctrl, given)
        .unwrap();
    assert_eq!(
        caption(&core.get_shape_properties_native(0, para, ctrl).unwrap()),
        (5000, 300)
    );
}
