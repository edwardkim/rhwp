//! 관계형·고정형: 실제 편집 후 걸침 셀 전용 행의 100HU 최소 높이를 유지한다.
use rhwp::model::control::Control;
use std::path::Path;

fn open(name: &str) -> rhwp::DocumentCore {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10425")
        .join(name);
    rhwp::DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap()
}

fn stored_height(document: &rhwp::DocumentCore) -> u32 {
    let reopened = rhwp::DocumentCore::from_bytes(&document.export_hwpx_native().unwrap()).unwrap();
    let Control::Table(table) = &reopened.document().sections[0].paragraphs[1].controls[0] else {
        panic!("expected table")
    };
    assert_eq!(reopened.page_count(), 1);
    table.common.height
}

#[test]
fn editing_last_row_preserves_the_span_only_row_floor() {
    for (enters, height) in [(1, 5546), (5, 11946)] {
        let mut document = open("s29-merged-big.hwpx");
        for paragraph in 0..enters {
            let length = document
                .get_cell_paragraph_length_native(0, 1, 0, 6, paragraph)
                .unwrap();
            document
                .split_paragraph_in_cell_native(0, 1, 0, 6, paragraph, length, None)
                .unwrap();
        }
        assert_eq!(stored_height(&document), height);
    }
}

#[test]
fn unedited_original_table_heights_are_preserved() {
    assert_eq!(stored_height(&open("s29-merged-big.hwpx")), 3946);
    // The unchanged fixture deliberately declares 9999 HU; its reflowed
    // display height is 4046 HU, but saving must preserve the source frame.
    assert_eq!(stored_height(&open("s29-emptyrow-two.hwpx")), 9999);
}
