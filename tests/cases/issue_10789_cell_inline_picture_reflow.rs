//! 검사 유형: 관계형과 고정형. 칸 안 그림을 글자처럼 취급으로 바꾸거나 크기를 바꾸면
//! 그 문단의 줄이 그림 자리를 비우고 다시 나뉘는지 본다.
//! 주석 갱신 2026-12-24T23:10:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 관계형 기대값은 칸 안쪽의 오른쪽 끝과 표의 높이이고,
//! 고정형 기대값(줄에 담긴 글자 수)은 같은 문서를 한글 2024로 인쇄한 PDF에서 셌다.
//!
//! 본문 그림의 속성을 바꾸면 문단의 줄을 다시 나누지만, 칸 안 그림은 속성만 바꾸고 줄을 그대로 두었다.
//! 글이 칸 밖으로 나가고, 그림은 높이가 그대로인 줄 위로 튀어나왔다.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const CELL_WIDTH: f64 = 20000.0 / 75.0;
const INLINE: &str = r#"{"treatAsChar":true}"#;
/// 2×1 회색 PNG
const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 1, 8, 0, 0,
    0, 0, 209, 73, 32, 86, 0, 0, 0, 11, 73, 68, 65, 84, 120, 156, 99, 152, 54, 13, 0, 1, 197, 1,
    45, 110, 229, 42, 250, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

fn json(text: String) -> Value {
    serde_json::from_str(&text).unwrap()
}

fn long_text() -> String {
    "긴글입니다 ".repeat(14).trim_end().to_string()
}

/// 1행 2열 표의 첫 칸에 글을 쓰고 `at` 글자 앞에 떠 있는 그림을 넣은 뒤 그림 속성을 차례로 바꾼다.
fn with_picture(text: &str, at: u32, (width, height): (u32, u32), changes: &[&str]) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    let table = json(
        doc.create_table_ex(
            r#"{"sectionIdx":0,"paraIdx":0,"charOffset":0,"rowCount":1,"colCount":2,"treatAsChar":true,"colWidths":[20000,20000],"rowHeights":[1500]}"#,
        )
        .unwrap(),
    );
    let para = table["paraIdx"].as_u64().unwrap() as u32;
    let control = table["controlIdx"].as_u64().unwrap() as u32;
    if !text.is_empty() {
        doc.insert_text_in_cell(0, para, control, 0, 0, 0, text)
            .unwrap();
    }
    let path = format!(r#"[{{"controlIndex":{control},"cellIndex":0,"cellParaIndex":0}}]"#);
    let picture = json(
        doc.insert_picture_in_cell(
            0, para, at, &path, PNG, width, height, 2, 1, "png", "", None, None,
        )
        .unwrap(),
    );
    let picture = picture["controlIdx"].as_u64().unwrap() as u32;
    for change in changes {
        doc.set_cell_picture_properties_by_path(0, para, &path, picture, change)
            .unwrap();
    }
    doc
}

fn cell_paragraph(doc: &HwpDocument) -> &Paragraph {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .find_map(|control| match control {
            Control::Table(table) => Some(&table.cells[0].paragraphs[0]),
            _ => None,
        })
        .expect("칸 문단")
}

/// 줄마다 담긴 글자 수.
fn row_lengths(doc: &HwpDocument) -> Vec<usize> {
    let para = cell_paragraph(doc);
    let starts: Vec<usize> = para
        .line_segs
        .iter()
        .map(|line| {
            para.char_offsets
                .partition_point(|offset| *offset < line.text_start)
        })
        .chain([para.text.chars().count()])
        .collect();
    starts.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

fn control_box(doc: &HwpDocument, kind: &str) -> (f64, f64, f64, f64) {
    let layout = json(doc.get_page_control_layout_native(0).unwrap());
    let found = layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|control| control["type"] == kind)
        .unwrap_or_else(|| panic!("{kind} 배치"))
        .clone();
    let value = |key: &str| found[key].as_f64().unwrap();
    (value("x"), value("y"), value("w"), value("h"))
}

/// 글과 그림이 첫 칸 안에 있고 서로 겹치지 않는지 본다.
fn assert_inside_cell(doc: &HwpDocument, label: &str) {
    let (table_x, table_y, _, table_h) = control_box(doc, "table");
    let (x, y, w, h) = control_box(doc, "image");
    let right = table_x + CELL_WIDTH;
    assert!(x + w <= right, "{label}: 그림 오른쪽 {:.1}", x + w);
    assert!(
        y >= table_y && y + h <= table_y + table_h,
        "{label}: 그림 {y:.1}~{:.1}, 표 {table_y:.1}~{:.1}",
        y + h,
        table_y + table_h
    );
    let layout = json(doc.get_page_text_layout_native(0).unwrap());
    for run in layout["runs"].as_array().unwrap() {
        let shown = run["text"].as_str().unwrap().trim_end().chars().count();
        if shown == 0 {
            continue;
        }
        let left = run["x"].as_f64().unwrap();
        let end = left + run["charX"][shown].as_f64().unwrap();
        assert!(end <= right, "{label}: 글 끝 {end:.1}, 칸 끝 {right:.1}");
        let (top, bottom) = (
            run["y"].as_f64().unwrap(),
            run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap(),
        );
        let overlaps = left < x + w - 0.5 && end > x + 0.5 && top < y + h - 0.5 && bottom > y + 0.5;
        assert!(!overlaps, "{label}: 글이 그림과 겹친다");
    }
}

#[test]
fn turning_a_cell_picture_inline_refills_the_cell_rows() {
    // (그림 앞 글자 수, 한글 2024가 줄마다 담은 공백 아닌 글자 수)
    for (at, shown) in [
        (0, vec![10, 17, 17, 17, 9]),
        (30, vec![17, 10, 17, 17, 9]),
        (83, vec![17, 17, 17, 17, 2]),
    ] {
        let doc = with_picture(&long_text(), at, (8000, 3000), &[INLINE]);
        let text: Vec<char> = cell_paragraph(&doc).text.chars().collect();
        let mut start = 0;
        let rows: Vec<usize> = row_lengths(&doc)
            .into_iter()
            .map(|length| {
                let row = &text[start..start + length];
                start += length;
                row.iter().filter(|ch| **ch != ' ').count()
            })
            .collect();
        assert_eq!(rows, shown, "그림 위치 {at}");
        assert_inside_cell(&doc, &format!("그림 위치 {at}"));
    }
}

#[test]
fn resizing_an_inline_cell_picture_refills_the_cell_rows() {
    let resize = r#"{"width":14000,"height":5000}"#;
    let resized = with_picture(&long_text(), 0, (4000, 1500), &[INLINE, resize]);
    assert_inside_cell(&resized, "크기 변경");
    // 처음부터 그 크기로 넣은 문서와 같다.
    let direct = with_picture(&long_text(), 0, (14000, 5000), &[INLINE]);
    assert_eq!(row_lengths(&resized), row_lengths(&direct));
    assert_eq!(
        control_box(&resized, "table"),
        control_box(&direct, "table")
    );
}

#[test]
fn turning_the_picture_back_to_floating_releases_the_room() {
    let floating = with_picture(&long_text(), 0, (8000, 3000), &[]);
    let back = with_picture(
        &long_text(),
        0,
        (8000, 3000),
        &[INLINE, r#"{"treatAsChar":false}"#],
    );
    assert_eq!(row_lengths(&back), row_lengths(&floating));
}

#[test]
fn changes_that_do_not_take_inline_room_keep_the_rows() {
    let floating = with_picture(&long_text(), 0, (8000, 3000), &[]);
    let resized = with_picture(
        &long_text(),
        0,
        (8000, 3000),
        &[r#"{"width":9000,"height":3500}"#],
    );
    assert_eq!(
        cell_paragraph(&resized).line_segs,
        cell_paragraph(&floating).line_segs
    );
}

#[test]
fn an_empty_cell_grows_to_hold_the_inline_picture() {
    assert_inside_cell(&with_picture("", 0, (8000, 3000), &[INLINE]), "빈 칸");
}

#[test]
fn the_saved_document_reopens_with_the_same_layout() {
    let doc = with_picture(&long_text(), 0, (8000, 3000), &[INLINE]);
    // HWPX는 이 칸의 줄을 저장하지 않고 열 때 다시 나누므로 배치로 비교한다.
    let layout = doc.get_page_text_layout_native(0).unwrap();
    for (label, bytes) in [
        ("HWPX", doc.export_hwpx().unwrap()),
        ("HWP", doc.export_hwp().unwrap()),
    ] {
        let reopened = HwpDocument::new(&bytes).unwrap();
        assert_eq!(
            reopened.get_page_text_layout_native(0).unwrap(),
            layout,
            "{label}"
        );
        assert_inside_cell(&reopened, label);
    }
}
