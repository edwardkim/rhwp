//! [Issue #10012] 주석 번호(자동 번호 컨트롤) 자리에 덧말을 넣어도 번호와 새 덧말이 제자리에 있다.
//!
//! 각주를 넣은 직후 각주 문단은 번호 자리표와 공백만 가진다. 번호 자리(0)에 덧말을 넣으면
//! 덧말이 문단 끝으로 가고, 저장해 다시 열면 글에 공백이 하나 늘었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::{ComposeHost, DocumentCore};
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use serde_json::Value;

const RUBY: &str = r#"{"mainText":"漢","rubyText":"한"}"#;

fn number(json: &str, key: &str) -> usize {
    serde_json::from_str::<Value>(json).unwrap()[key]
        .as_u64()
        .unwrap() as usize
}

/// (글, [(종류, 글자 위치)]) — 번호와 덧말만.
fn content(p: &Paragraph) -> (String, Vec<(&'static str, usize)>) {
    let controls = p
        .controls
        .iter()
        .zip(p.control_text_positions())
        .filter_map(|(c, at)| match c {
            Control::AutoNumber(_) => Some(("번호", at)),
            Control::Ruby(_) => Some(("덧말", at)),
            _ => None,
        })
        .collect();
    (p.text.clone(), controls)
}

fn note(core: &DocumentCore, para: usize, ctrl: usize) -> &Paragraph {
    match &core.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Footnote(f) => &f.paragraphs[0],
        other => panic!("각주가 아님: {other:?}"),
    }
}

#[test]
fn ruby_at_the_note_number_stays_where_it_was_put() {
    let mut broken = Vec::new();
    let offset = 0;
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "가나다라").unwrap();
    let made = core.insert_footnote_native(0, 0, 2).unwrap();
    let (fp, fc) = (number(&made, "paraIdx"), number(&made, "controlIdx"));
    let (text, before) = content(note(&core, fp, fc));
    let number_at = before.iter().find(|(k, _)| *k == "번호").unwrap().1;
    core.insert_ruby_at(
        ComposeHost::Note {
            sec: 0,
            para: fp,
            control: fc,
            note_para: 0,
        },
        offset,
        RUBY,
    )
    .unwrap();
    let mut want = vec![("번호", number_at), ("덧말", offset)];
    want.sort_by_key(|&(k, at)| (at, k != "덧말"));
    let want = (text.clone(), want);
    let mut got = content(note(&core, fp, fc));
    got.1.sort_by_key(|&(k, at)| (at, k != "덧말"));
    if got != want {
        broken.push(format!(
            "offset {offset} 편집 직후: {got:?} (기대 {want:?})"
        ));
    }
    for (label, bytes) in [
        ("export_hwp_native", core.export_hwp_native().unwrap()),
        ("export_hwpx_native", core.export_hwpx_native().unwrap()),
    ] {
        let saved = DocumentCore::from_bytes(&bytes).unwrap();
        let mut got = content(note(&saved, fp, fc));
        got.1.sort_by_key(|&(k, at)| (at, k != "덧말"));
        if got != want {
            broken.push(format!("offset {offset} {label}: {got:?}"));
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn ruby_at_section_start_goes_after_the_definitions() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "가나").unwrap();
    core.insert_ruby_native(0, 0, 0, RUBY).unwrap();
    let p = &core.document().sections[0].paragraphs[0];
    let kinds: Vec<&str> = p
        .controls
        .iter()
        .map(|c| match c {
            Control::SectionDef(_) => "구역",
            Control::ColumnDef(_) => "단",
            Control::Ruby(_) => "덧말",
            _ => "기타",
        })
        .collect();
    assert_eq!(kinds, ["구역", "단", "덧말"]);
    assert_eq!(p.control_text_positions()[2], 0);
}
