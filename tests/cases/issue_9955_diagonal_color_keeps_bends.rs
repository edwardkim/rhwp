//! 관계형: 칸 대각선의 색만 바꾼 뒤 테두리/배경 속성 비트를 바꾸기 전과 비교한다. 편집 직후와 저장 뒤를 함께 본다.
//! 주석 갱신: 2026-12-06 (KST). 렌더러·조판 코드는 바꾸지 않아 시각 측정은 없다.
//!
//! #9955: 모양이 그대로인 대각선은 꺾임·뒤집힘 비트를 지킨다.
//!
//! `create_border_fill_from_json`은 대각선 키가 하나라도 오면 속성 비트 8~13을 지우고 빗금·
//! 중심선 비트만 다시 썼다. 그래서 색만 바꿔도, Studio 대화상자처럼 같은 모양을 다시 보내도
//! 한글 문서의 뒤집힌 대각선(비트 11·12)이 사라졌다. 모양을 바꾼 대각선과 중심선의 정규화는
//! 그대로다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

/// 한글 문서의 대각선 뒤집힘 비트(11: 빗금, 12: 반대 빗금).
const TURNED: u16 = (1 << 11) | (1 << 12);
/// 빗금과 반대 빗금 모양 비트(2~4, 5~7)에 값 2를 둔 것.
const SLASHES: u16 = (2 << 2) | (2 << 5);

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

/// 첫 칸 테두리/배경의 (속성 비트, 대각선 색).
fn first_cell_diagonal(doc: &HwpDocument) -> (u16, u32) {
    let id = table(doc).cells[0].border_fill_id;
    let fill = &doc.document().doc_info.border_fills[usize::from(id) - 1];
    (fill.attr, fill.diagonal.color)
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

/// 1행 2열 표의 첫 칸에 검은 빗금과 반대 빗금을 긋고, 한글 문서처럼 두 대각선의 뒤집힘
/// 비트를 켠다.
fn turned_diagonals() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.create_table_ex_native(0, 0, 0, 1, 2, true, None, None)
        .unwrap();
    let index = table_index(&doc);
    doc.set_cell_properties_native(
        0,
        0,
        index,
        0,
        r##"{"diagonalLine":1,"diagonalWidth":1,"diagonalColor":"#000000","diagonalSlash":2,"diagonalBackSlash":2}"##,
    )
    .unwrap();
    let id = table(&doc).cells[0].border_fill_id;
    let mut model = doc.document().clone();
    model.doc_info.border_fills[usize::from(id) - 1].attr |= TURNED;
    model.doc_info.raw_stream_dirty = true;
    doc.set_document(model);
    assert_eq!(
        first_cell_diagonal(&doc),
        (SLASHES | TURNED, 0x000000),
        "준비: 뒤집힌 검은 대각선"
    );
    doc
}

#[test]
fn changing_only_the_diagonal_colour_keeps_the_turned_lines() {
    let mut doc = turned_diagonals();
    let index = table_index(&doc);
    doc.set_cell_properties_native(0, 0, index, 0, r##"{"diagonalColor":"#ff0000"}"##)
        .unwrap();
    // 색은 BGR 순서로 담긴다.
    let expected = (SLASHES | TURNED, 0x0000ff);
    assert_eq!(first_cell_diagonal(&doc), expected, "편집 직후");
    for (name, reopened) in saved_twice(&doc) {
        assert_eq!(first_cell_diagonal(&reopened), expected, "{name} 저장 뒤");
    }
}

#[test]
fn a_dialog_write_with_the_same_shapes_keeps_the_turned_lines() {
    let mut doc = turned_diagonals();
    let index = table_index(&doc);
    // Studio 칸 테두리 대화상자는 확인할 때마다 대각선 키를 모두 보낸다.
    doc.set_cell_properties_native(
        0,
        0,
        index,
        0,
        r##"{"diagonalLine":1,"diagonalSlash":2,"diagonalBackSlash":2,"diagonalWidth":1,"diagonalColor":"#ff0000","centerLine":"NONE"}"##,
    )
    .unwrap();
    assert_eq!(
        first_cell_diagonal(&doc),
        (SLASHES | TURNED, 0x0000ff),
        "편집 직후"
    );
}

#[test]
fn removing_the_slash_drops_only_its_turned_bit() {
    let mut doc = turned_diagonals();
    let index = table_index(&doc);
    doc.set_cell_properties_native(0, 0, index, 0, r##"{"diagonalSlash":0}"##)
        .unwrap();
    assert_eq!(
        first_cell_diagonal(&doc).0,
        (2 << 5) | (1 << 12),
        "반대 빗금과 그 뒤집힘만 남는다"
    );
}

#[test]
fn writing_a_centre_line_still_replaces_the_diagonal_bits() {
    let mut doc = turned_diagonals();
    let index = table_index(&doc);
    doc.set_cell_properties_native(0, 0, index, 0, r##"{"centerLine":"VERTICAL"}"##)
        .unwrap();
    // 한글 문서의 세로 중심선 비트(`CenterLine::hwp_attr_bits`). 빗금과 뒤집힘은 지운다.
    assert_eq!(first_cell_diagonal(&doc).0, 0x2300, "편집 직후");
}
