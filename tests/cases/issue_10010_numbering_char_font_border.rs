//! [Issue #10010] 번호 수준과 글머리표의 글자 모양도 본문 글자 서식처럼 글꼴 이름과 테두리를 받는다.
//!
//! `set_numbering_char_shape_native`, `set_numbering_native`(수준 `charShape`), `create_bullet_native`(`charShape`)는
//! 글자 속성을
//! `parse_char_shape_mods`로만 읽어, `fontName`과 `borderLeft`… 테두리를 버렸다.
//! 본문의 `apply_char_format_native`는 같은 JSON에서 글꼴을 등록하고 테두리/배경을 만든다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::wasm_api::HwpDocument;

const FACE: &str = "ArcSolve Test Face";

fn style() -> String {
    let side = r##"{"type":1,"width":2,"color":"#ff0000"}"##;
    format!(
        r#"{{"fontName":"{FACE}","bold":true,"borderLeft":{side},"borderRight":{side},"borderTop":{side},"borderBottom":{side}}}"#
    )
}

/// `set_numbering_native` 수준 10개. 첫 수준에만 `char_shape`를 단다.
fn define(char_shape: &str, second: Option<&str>) -> String {
    let level = |n: usize, shape: Option<&str>| {
        let shape = shape.map_or(String::new(), |s| format!(r#","charShape":{s}"#));
        format!(
            r#"{{"format":"^{n}.","numberFormat":0,"start":1,"align":0,"useInstWidth":true,"autoIndent":true,"widthAdjust":0,"textOffset":50{shape}}}"#
        )
    };
    let levels: Vec<String> = (1..=10)
        .map(|n| match n {
            1 => level(n, Some(char_shape)),
            2 => level(n, second),
            _ => level(n, None),
        })
        .collect();
    format!(r#"{{"levels":[{}]}}"#, levels.join(","))
}

fn document() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가 문단").unwrap();
    doc
}

/// (첫 언어 글꼴 이름, 굵게, 네 테두리 선).
fn look(core: &DocumentCore, id: u32) -> (String, bool, String) {
    let info = &core.document().doc_info;
    let shape = &info.char_shapes[id as usize];
    let face = info.font_faces[0][shape.font_ids[0] as usize].name.clone();
    let borders = match shape.border_fill_id {
        0 => "없음".to_owned(),
        bf => format!("{:?}", info.border_fills[bf as usize - 1].borders),
    };
    (face, shape.bold, borders)
}

/// 같은 서식을 본문 첫 글자에 준 결과. 기대값이다.
fn body_look() -> (String, bool, String) {
    let mut doc = document();
    doc.apply_char_format_native(0, 0, 0, 1, &style()).unwrap();
    let id = doc.document().sections[0].paragraphs[0]
        .char_shape_id_at(0)
        .unwrap();
    look(&doc, id)
}

fn reopened(core: &DocumentCore) -> [(&'static str, DocumentCore); 2] {
    [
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
fn numbering_and_bullet_char_shapes_take_font_name_and_borders() {
    let want = body_look();
    assert_eq!(want.0, FACE);
    let mut broken = Vec::new();

    let mut doc = document();
    let id =
        doc.create_numbering(r#"{"levelFormats":["^1."],"numberFormats":[0],"startNumber":1}"#);
    let shape = doc
        .set_numbering_char_shape_native(id, 0, Some(&style()))
        .unwrap();
    let head = |core: &DocumentCore| {
        core.document().doc_info.numberings[id as usize - 1].heads[0].char_shape_id
    };
    if look(&doc, shape) != want {
        broken.push(format!("번호 수준: {:?}", look(&doc, shape)));
    }
    for (label, saved) in reopened(&doc) {
        let got = look(&saved, head(&saved));
        if got != want {
            broken.push(format!("번호 수준 {label}: {got:?}"));
        }
    }

    let mut doc = document();
    let id = doc
        .set_numbering_native(0, &define(&style(), None))
        .unwrap();
    let head = |core: &DocumentCore| {
        core.document().doc_info.numberings[id as usize - 1].heads[0].char_shape_id
    };
    if look(&doc, head(&doc)) != want {
        broken.push(format!("번호 정의 수준: {:?}", look(&doc, head(&doc))));
    }
    for (label, saved) in reopened(&doc) {
        let got = look(&saved, head(&saved));
        if got != want {
            broken.push(format!("번호 정의 수준 {label}: {got:?}"));
        }
    }

    let mut doc = document();
    let bullet = doc
        .create_bullet_native(&format!(r#"{{"char":"●","charShape":{}}}"#, style()), None)
        .unwrap();
    let shape =
        |core: &DocumentCore| core.document().doc_info.bullets[bullet as usize - 1].char_shape_id;
    if look(&doc, shape(&doc)) != want {
        broken.push(format!("글머리표: {:?}", look(&doc, shape(&doc))));
    }
    for (label, saved) in reopened(&doc) {
        let got = look(&saved, shape(&saved));
        if got != want {
            broken.push(format!("글머리표 {label}: {got:?}"));
        }
    }
    assert!(broken.is_empty(), "기대 {want:?}\n{}", broken.join("\n"));
}

/// 거절 전후로 같아야 하는 문서 상태: 번호·글머리표 정의, 글자 모양·테두리/배경 수, 언어별 글꼴 수.
fn state(doc: &HwpDocument) -> String {
    let info = &doc.document().doc_info;
    format!(
        "{:?} {:?} {} {} {:?}",
        info.numberings,
        info.bullets,
        info.char_shapes.len(),
        info.border_fills.len(),
        info.font_faces.iter().map(Vec::len).collect::<Vec<_>>()
    )
}

#[test]
fn refused_numbering_char_shape_leaves_the_document_unchanged() {
    let mut doc = document();
    let id =
        doc.create_numbering(r#"{"levelFormats":["^1."],"numberFormats":[0],"startNumber":1}"#);
    let before = state(&doc);
    let bad = r##"{"fontName":"ArcSolve Test Face","fontId":0,"borderLeft":{"type":1,"width":2,"color":"#ff0000"}}"##;
    let mut refused = Vec::new();
    if doc
        .set_numbering_char_shape_native(id, 0, Some(bad))
        .is_ok()
    {
        refused.push("set_numbering_char_shape_native 받아들임");
    }
    if doc
        .create_bullet_native(&format!(r#"{{"char":"●","charShape":{bad}}}"#), None)
        .is_ok()
    {
        refused.push("create_bullet_native 받아들임");
    }
    // 첫 수준은 새 글꼴과 테두리를 받고 둘째 수준에서 거절한다. 첫 수준이 만든 것도 남지 않아야 한다.
    let json = define(&style(), Some(bad));
    if doc.set_numbering_native(0, &json).is_ok() {
        refused.push("set_numbering_native 새 정의 받아들임");
    }
    if doc.set_numbering_native(id, &json).is_ok() {
        refused.push("set_numbering_native 제자리 고침 받아들임");
    }
    assert!(refused.is_empty(), "{refused:?}");
    assert_eq!(state(&doc), before);
}
