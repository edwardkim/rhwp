//! 검사 유형: 관계형. `createTableEx` 에 넘긴 열 너비와 행 높이가 표 종류와 상관없이 같게 적용되는지 본다.
//! 주석 갱신 2026-12-17T13:30:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 기대값은 호출자가 넘긴 크기와 글자처럼 취급한 표의 결과다.
//!
//! 글자처럼 취급하지 않는 표는 두 값을 읽지 않고 모든 열을 같은 너비로 만든 뒤 성공을 돌려주었다.

use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

const WIDTHS: [u32; 3] = [6000, 12000, 24000];

fn table(doc: &HwpDocument) -> &Table {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .find_map(|control| match control {
            Control::Table(table) => Some(&**table),
            _ => None,
        })
        .expect("표")
}

fn create(inline: bool, sizes: &str) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.create_table_ex(&format!(
        r#"{{"sectionIdx":0,"paraIdx":0,"charOffset":0,"rowCount":2,"colCount":3,"treatAsChar":{inline}{sizes}}}"#
    ))
    .unwrap();
    doc
}

fn sizes(table: &Table) -> (Vec<u32>, Vec<u32>) {
    let widths = table.cells[..3].iter().map(|cell| cell.width).collect();
    let heights = table
        .cells
        .iter()
        .step_by(3)
        .map(|cell| cell.height)
        .collect();
    (widths, heights)
}

#[test]
fn both_table_kinds_use_the_requested_sizes_and_keep_them_after_saving() {
    for inline in [true, false] {
        let mut doc = create(
            inline,
            r#","colWidths":[6000,12000,24000],"rowHeights":[3000,5000]"#,
        );
        let expected = (WIDTHS.to_vec(), vec![3000, 5000]);
        let made = table(&doc);
        assert_eq!(sizes(made), expected, "inline={inline}");
        assert_eq!(made.common.width, 42000, "inline={inline}");
        assert_eq!(made.common.height, 8000, "inline={inline}");
        assert_eq!(made.common.treat_as_char, inline);

        let (p, c) = doc.document().sections[0]
            .paragraphs
            .iter()
            .enumerate()
            .find_map(|(p, para)| {
                let c = para
                    .controls
                    .iter()
                    .position(|control| matches!(control, Control::Table(_)))?;
                Some((p as u32, c as u32))
            })
            .unwrap();
        doc.insert_text_in_cell(0, p, c, 1, 0, 0, "가운데 열")
            .unwrap();

        let hwpx = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
        let hwp = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
        let hwpx_to_hwp = HwpDocument::new(&hwpx.export_hwp().unwrap()).unwrap();
        let hwp_to_hwpx = HwpDocument::new(&hwp.export_hwpx().unwrap()).unwrap();
        for reopened in [&hwpx, &hwp, &hwpx_to_hwp, &hwp_to_hwpx] {
            let saved = table(reopened);
            assert_eq!(sizes(saved), expected, "inline={inline}");
            assert_eq!(saved.common.width, 42000);
            assert_eq!(saved.cells[1].paragraphs[0].text, "가운데 열");
        }
    }
}

#[test]
fn rows_never_become_shorter_than_one_line() {
    let inline = create(true, r#","rowHeights":[1,5000]"#);
    let block = create(false, r#","rowHeights":[1,5000]"#);
    assert_eq!(sizes(table(&block)).1, sizes(table(&inline)).1);
    assert!(table(&block).cells[0].height > 1);
}

#[test]
fn missing_or_mismatched_sizes_keep_the_default_table() {
    let mut plain = HwpDocument::create_empty();
    plain.create_blank_document().unwrap();
    plain.create_table(0, 0, 0, 2, 3).unwrap();
    for options in ["", r#","colWidths":[6000,12000],"rowHeights":[3000]"#] {
        let doc = create(false, options);
        assert_eq!(sizes(table(&doc)), sizes(table(&plain)), "{options}");
        assert_eq!(table(&doc).common.height, table(&plain).common.height);
    }
}

#[test]
fn unusable_sizes_are_rejected_without_changing_the_document() {
    let too_big = i32::MAX as u32;
    let cases: [(Option<&[u32]>, Option<&[u32]>); 3] = [
        (Some(&[0, 12000, 24000]), None),
        (Some(&[too_big, 1, 1]), None),
        (None, Some(&[too_big, 1])),
    ];
    for (widths, heights) in cases {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document().unwrap();
        let before = doc.document().sections[0].paragraphs.len();
        let result = doc.create_table_ex_native(0, 0, 0, 2, 3, false, widths, heights);
        assert!(result.is_err(), "{widths:?} {heights:?}");
        assert_eq!(doc.document().sections[0].paragraphs.len(), before);
    }
}
