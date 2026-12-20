//! #10348: 편집으로 채운 칸의 줄 정보가 HWPX 저장 후에도 남아야 한다.
use rhwp::model::control::Control;
use rhwp::model::paragraph::LineSeg;
use rhwp::serializer::hwpx::roundtrip::diff_exported_hwpx_documents;
use rhwp::wasm_api::HwpDocument;

fn first_table(doc: &HwpDocument) -> (u32, u32, &rhwp::model::table::Table) {
    for (p, para) in doc.document().sections[0].paragraphs.iter().enumerate() {
        for (c, ctrl) in para.controls.iter().enumerate() {
            if let Control::Table(table) = ctrl {
                return (p as u32, c as u32, table);
            }
        }
    }
    panic!("표가 없음");
}

#[test]
fn inline_table_cells_keep_lines_after_explicit_reflow_and_hwpx_reload() {
    check_cells(true);
}

#[test]
fn floating_table_cells_keep_lines_after_hwpx_reload_without_explicit_reflow() {
    check_cells(false);
}

#[test]
fn a_numbered_cell_does_not_suppress_its_plain_neighbour() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    let number = doc.ensure_default_numbering();
    doc.create_table(0, 0, 0, 1, 2).unwrap();
    let (p, c, _) = first_table(&doc);
    for i in 0..2 {
        doc.insert_text_in_cell(0, p, c, i, 0, 0, "내용").unwrap();
    }
    let style = format!(r#"{{"headType":"Number","paraLevel":0,"numberingId":{number}}}"#);
    doc.apply_para_format_in_cell_native(0, p as usize, c as usize, 0, 0, &style)
        .unwrap();
    assert!(first_table(&doc).2.cells[0].paragraphs[0].line_segs[0].has_paragraph_head());
    let reopened = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let cells = &first_table(&reopened).2.cells;
    assert!(cells[0].paragraphs[0].line_segs.is_empty());
    assert_eq!(cells[1].paragraphs[0].line_segs.len(), 1);
    assert!(cells.iter().all(|cell| cell.paragraphs[0].text == "내용"));
}

#[test]
fn edit_verification_distinguishes_published_lines_from_loss() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.create_table(0, 0, 0, 1, 1).unwrap();
    let (p, c, _) = first_table(&doc);
    doc.insert_text_in_cell(0, p, c, 0, 0, 0, "내용").unwrap();
    let reopened = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let expected = doc.hwpx_export_expected_document();
    let mut actual = reopened.document().clone();
    let diff = diff_exported_hwpx_documents(&expected, &actual);
    assert!(diff.is_empty(), "{diff:?}");
    let Control::Table(table) = &mut actual.sections[0].paragraphs[p as usize].controls[c as usize]
    else {
        panic!("표가 없음");
    };
    table.cells[0].paragraphs[0].line_segs.clear();
    assert!(!diff_exported_hwpx_documents(&expected, &actual).is_empty());
}

#[test]
fn edited_cells_from_insert_and_split_keep_lines() {
    for operation in ["row", "column", "split"] {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document().unwrap();
        doc.create_table(0, 0, 0, 1, 1).unwrap();
        let (p, c, _) = first_table(&doc);
        match operation {
            "row" => doc.insert_table_row(0, p, c, 0, true),
            "column" => doc.insert_table_column(0, p, c, 0, true),
            _ => doc.split_table_cell_into(0, p, c, 0, 0, 1, 2, false, false),
        }
        .unwrap();
        for i in 0..2 {
            doc.insert_text_in_cell(0, p, c, i, 0, 0, &format!("칸 {i}"))
                .unwrap();
        }
        let reopened = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
        let cells = &first_table(&reopened).2.cells;
        assert_eq!(cells.len(), 2);
        for (i, cell) in cells.iter().enumerate() {
            let para = &cell.paragraphs[0];
            assert_eq!(para.text, format!("칸 {i}"));
            assert_eq!(para.line_segs.len(), 1, "{operation}: {i}");
            assert_eq!(
                para.line_segs[0].tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY,
                0
            );
        }
    }
}

fn check_cells(inline: bool) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text(0, 0, 0, "본문 문단").unwrap();
    doc.insert_paragraph(0, 1).unwrap();
    doc.insert_paragraph(0, 2).unwrap();
    if inline {
        doc.create_table_ex(
            r#"{"sectionIdx":0,"paraIdx":2,"charOffset":0,"rowCount":2,"colCount":2,"treatAsChar":true}"#,
        )
        .unwrap();
    } else {
        doc.create_table(0, 2, 0, 2, 2).unwrap();
    }
    let (para, ctrl, _) = first_table(&doc);
    for i in 0..4 {
        doc.insert_text_in_cell(0, para, ctrl, i, 0, 0, &format!("칸 {i}"))
            .unwrap();
    }
    if inline {
        doc.reflow_linesegs();
    }
    // 화면과 HWP가 쓰는 줄은 HWPX의 저장 사본과 독립적이다.
    let before = first_table(&doc).2.cells[0].paragraphs[0].line_segs.clone();
    assert!(!before.is_empty());
    assert_ne!(before[0].tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY, 0);
    let bytes = doc.export_hwpx().unwrap();
    assert_eq!(first_table(&doc).2.cells[0].paragraphs[0].line_segs, before);
    let reopened = HwpDocument::new(&bytes).unwrap();
    check_saved_table(&reopened, doc.page_count());

    let saved_again = reopened.export_hwpx().unwrap();
    let twice = HwpDocument::new(&saved_again).unwrap();
    check_saved_table(&twice, doc.page_count());
}

fn check_saved_table(doc: &HwpDocument, page_count: u32) {
    let report: serde_json::Value = serde_json::from_str(&doc.get_validation_warnings()).unwrap();
    assert_eq!(report["count"], 0, "{report}");
    assert_eq!(doc.document().sections[0].paragraphs[0].text, "본문 문단");
    let (_, _, table) = first_table(doc);
    assert_eq!(table.cells.len(), 4);
    for (i, cell) in table.cells.iter().enumerate() {
        let p = &cell.paragraphs[0];
        assert_eq!(p.text, format!("칸 {i}"));
        assert_eq!(p.line_segs.len(), 1);
        let line = &p.line_segs[0];
        assert!(line.line_height > 0 && line.segment_width > 0);
        assert_eq!(line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY, 0);
    }
    assert_eq!(doc.page_count(), page_count);
}
