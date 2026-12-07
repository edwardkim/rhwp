//! 관계형: 행과 열을 바꾼 표의 칸 영역을 편집 직후와 저장 뒤에 바꾸기 전과 비교한다.
//! 주석 갱신: 2026-12-06 (KST). 렌더러·조판 코드는 바꾸지 않아 시각 측정은 없다.
//!
//! #9954: 행과 열을 바꾸면 칸 영역도 행과 열을 바꿔 남는다.
//!
//! `transpose_unmerged_table_in_place`는 칸 영역(`zones`)을 모두 지웠다. 표 나누기와 붙이기는
//! 영역을 행 범위에 맞춰 옮겨 서식을 지키는데, 행열 바꾸기는 영역 테두리·채우기를 잃었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::{Table, TableZone};
use rhwp::wasm_api::HwpDocument;

/// 영역마다 (시작 행, 시작 열, 끝 행, 끝 열, 테두리/배경 ID).
type Zones = Vec<(u16, u16, u16, u16, u16)>;

fn table_index(doc: &HwpDocument) -> usize {
    doc.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|control| matches!(control, Control::Table(_)))
        .expect("첫 문단에 표가 있다")
}

fn table(doc: &HwpDocument) -> &Table {
    let Control::Table(table) =
        &doc.document().sections[0].paragraphs[0].controls[table_index(doc)]
    else {
        unreachable!("표 위치 확인됨")
    };
    table
}

fn zones(doc: &HwpDocument) -> Zones {
    table(doc)
        .zones
        .iter()
        .map(|z| {
            (
                z.start_row,
                z.start_col,
                z.end_row,
                z.end_col,
                z.border_fill_id,
            )
        })
        .collect()
}

/// 세 저장 경로(`export_hwp`, `export_hwp_native`, `export_hwpx_native`)로 두 번씩 저장해
/// 다시 연 문서.
fn saved_twice(doc: &HwpDocument) -> Vec<(String, HwpDocument)> {
    type Save = fn(&HwpDocument) -> Vec<u8>;
    let paths: [(&str, Save); 3] = [
        ("export_hwp", |d| d.export_hwp().unwrap()),
        ("export_hwp_native", |d| d.export_hwp_native().unwrap()),
        ("export_hwpx_native", |d| d.export_hwpx_native().unwrap()),
    ];
    let mut out = Vec::new();
    for (name, save) in paths {
        let once = HwpDocument::from_bytes(&save(doc)).unwrap();
        let twice = HwpDocument::from_bytes(&save(&once)).unwrap();
        out.push((format!("{name} 1회"), once));
        out.push((format!("{name} 2회"), twice));
    }
    out
}

/// 2행 3열 표에 영역 둘을 둔다: 0행 전체(0..0 × 0..2)와 2열의 두 행(0..1 × 2..2).
/// 영역의 테두리/배경은 칸이 쓰는 것과 같은 항목이다.
fn table_with_zones() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.create_table_ex_native(0, 0, 0, 2, 3, true, None, None)
        .unwrap();
    let fill = table(&doc).cells[0].border_fill_id;
    let index = table_index(&doc);
    let mut model = doc.document().clone();
    let Control::Table(table) = &mut model.sections[0].paragraphs[0].controls[index] else {
        unreachable!("표 위치 확인됨")
    };
    for (start_row, start_col, end_row, end_col) in [(0, 0, 0, 2), (0, 2, 1, 2)] {
        table.zones.push(TableZone {
            start_row,
            start_col,
            end_row,
            end_col,
            border_fill_id: fill,
        });
    }
    doc.set_document(model);
    doc
}

#[test]
fn transposing_a_table_swaps_its_zones() {
    let mut doc = table_with_zones();
    let fill = zones(&doc)[0].4;
    let index = table_index(&doc);
    doc.transpose_table_cells_in_place_native(0, 0, index)
        .unwrap();
    let expected: Zones = vec![(0, 0, 2, 0, fill), (2, 0, 2, 1, fill)];
    assert_eq!(zones(&doc), expected, "편집 직후 영역");
    assert_eq!(
        (table(&doc).row_count, table(&doc).col_count),
        (3, 2),
        "편집 직후 표 크기"
    );
    for (name, reopened) in saved_twice(&doc) {
        assert_eq!(zones(&reopened), expected, "{name} 저장 뒤 영역");
    }
}

#[test]
fn transposing_twice_restores_the_zones() {
    let mut doc = table_with_zones();
    let before = zones(&doc);
    let index = table_index(&doc);
    doc.transpose_table_cells_in_place_native(0, 0, index)
        .unwrap();
    doc.transpose_table_cells_in_place_native(0, 0, index)
        .unwrap();
    assert_eq!(zones(&doc), before, "두 번 바꾸면 처음 영역");
}
