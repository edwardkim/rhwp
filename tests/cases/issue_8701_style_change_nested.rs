//! 관계형. 스타일을 고치면 본문·표 셀뿐 아니라 안쪽 표·머리말·주석에서 그 스타일을 쓰는 글도 같은
//! 모양을 쓰는지, 저장하고 다시 열어도 그런지 검사한다.
//! 주석 갱신 2026-12-24T04:59:54+09:00.
//! 합성 문서의 모양 참조만 본다. 절대 좌표·쪽수를 고정하지 않으므로 한컴 PDF 대비
//! Native·fresh WASM raw 시각 측정은 비해당이다.

use rhwp::document_core::DocumentCore;
use rhwp::model::{control::Control, paragraph::Paragraph};
use rhwp::wasm_api::HwpDocument;

const STYLE: u32 = 1;

fn sample() -> HwpDocument {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "본문").unwrap();
    core.insert_footnote_native(0, 0, 2).unwrap();
    core.create_header_footer_native(0, true, 0).unwrap();
    core.split_paragraph_native(0, 0, 0, None).unwrap();
    core.paste_html_native(
        0,
        0,
        0,
        "<table><tr><td>밖<table><tr><td>안</td></tr></table></td></tr></table>",
    )
    .unwrap();
    HwpDocument::from_bytes(&core.export_hwp_native().unwrap()).unwrap()
}

/// 본문부터 안쪽 표·머리말·주석까지의 모든 문단과 그 자리의 이름.
fn paragraphs(document: &DocumentCore) -> Vec<(&'static str, &Paragraph)> {
    fn visit<'a>(
        place: &'static str,
        list: &'a [Paragraph],
        found: &mut Vec<(&'static str, &'a Paragraph)>,
    ) {
        for para in list {
            found.push((place, para));
            for control in &para.controls {
                match control {
                    Control::Table(table) => {
                        let inner = if place == "body" { "cell" } else { "nested" };
                        for cell in &table.cells {
                            visit(inner, &cell.paragraphs, found);
                        }
                    }
                    Control::Header(header) => visit("header", &header.paragraphs, found),
                    Control::Footnote(note) => visit("footnote", &note.paragraphs, found),
                    _ => {}
                }
            }
        }
    }
    let mut found = Vec::new();
    visit(
        "body",
        &document.document().sections[0].paragraphs,
        &mut found,
    );
    found
}

/// 그 스타일을 쓰는 문단은 모두 스타일의 글자·문단 모양을 가리킨다.
fn assert_follows(document: &DocumentCore, places: &[&str]) {
    let style = &document.document().doc_info.styles[STYLE as usize];
    let shape = &document.document().doc_info.char_shapes[style.char_shape_id as usize];
    assert_eq!((shape.base_size, shape.bold), (2300, true));
    let followed: Vec<_> = paragraphs(document)
        .into_iter()
        .filter(|(_, para)| u32::from(para.style_id) == STYLE)
        .collect();
    for place in places {
        assert!(followed.iter().any(|(at, _)| at == place), "{place}");
    }
    for (place, para) in followed {
        assert_eq!(para.para_shape_id, style.para_shape_id, "{place}");
        if !para.text.is_empty() {
            let id = para.char_shape_id_at(0).unwrap();
            assert_eq!(id, u32::from(style.char_shape_id), "{place}");
        }
    }
}

#[test]
fn a_changed_style_reaches_nested_tables_headers_and_notes() {
    let places = ["body", "cell", "nested", "header", "footnote"];
    // 모든 문단이 같은 스타일을 쓰게 만든 문서에서 시작한다.
    let mut source = sample();
    let mut model = source.document().clone();
    let style = model.doc_info.styles[STYLE as usize].clone();
    fn mark(list: &mut [Paragraph], style: &rhwp::model::style::Style) {
        for para in list {
            para.style_id = STYLE as u8;
            para.para_shape_id = style.para_shape_id;
            for shape in &mut para.char_shapes {
                shape.char_shape_id = style.char_shape_id.into();
            }
            for control in &mut para.controls {
                match control {
                    Control::Table(table) => {
                        table
                            .cells
                            .iter_mut()
                            .for_each(|cell| mark(&mut cell.paragraphs, style));
                    }
                    Control::Header(header) => mark(&mut header.paragraphs, style),
                    Control::Footnote(note) => mark(&mut note.paragraphs, style),
                    _ => {}
                }
            }
        }
    }
    mark(&mut model.sections[0].paragraphs, &style);
    model.sections[0].raw_stream = None;
    source.set_document(model);

    assert!(source.update_style_shapes(
        STYLE,
        r#"{"fontSize":2300,"bold":true}"#,
        r#"{"alignment":"center"}"#,
    ));
    assert_follows(&source, &places);
    let hwp = source.export_hwp_native().unwrap();
    let hwpx = source.export_hwpx_native().unwrap();
    for bytes in [hwp, hwpx] {
        let mut saved = HwpDocument::from_bytes(&bytes).unwrap();
        assert_follows(&saved, &places);
        let again = saved.export_hwp_native().unwrap();
        assert_follows(&HwpDocument::from_bytes(&again).unwrap(), &places);
    }
}
