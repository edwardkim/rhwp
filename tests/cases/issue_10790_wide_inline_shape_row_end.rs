//! 검사 유형: 관계형과 고정형. 본문 폭에 가까운 글자처럼 취급한 도형 옆에 다음 글자가 들지 않으면
//! 그 글자가 다음 줄에서 시작하는지 본다.
//! 주석 갱신 2026-12-24T23:10:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 관계형 기대값은 쪽의 본문 오른쪽 끝이고,
//! 고정형 기대값(도형 줄에 담긴 글자 수)은 같은 문서를 한글 2024로 인쇄한 PDF에서 셌다.
//!
//! 줄 채움은 도형 폭을 바로 뒤 글자의 폭에 더해 한 덩어리로 쟀다. 줄 첫머리에서는 덩어리가 줄보다
//! 넓어도 나눌 곳이 없어, 도형 옆 한 글자가 본문 밖에 그려졌다.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;

const BODY_WIDTH: u32 = 42520;

fn long_text() -> String {
    "긴글입니다 ".repeat(14).trim_end().to_string()
}

/// `text`의 `at` 글자 앞에 글자처럼 취급한 사각형을 넣는다.
fn with_shape(text: &str, at: usize, width: u32) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text(0, 0, 0, text).unwrap();
    doc.create_shape_control(&format!(
        r#"{{"sectionIdx":0,"paraIdx":0,"charOffset":{at},"width":{width},"height":2000,"shapeType":"rectangle","treatAsChar":true}}"#
    ))
    .unwrap();
    doc
}

fn host(doc: &HwpDocument) -> &Paragraph {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .find(|para| {
            para.controls
                .iter()
                .any(|control| matches!(control, Control::Shape(_)))
        })
        .expect("도형 문단")
}

/// 줄마다 담긴 글자 수.
fn row_lengths(doc: &HwpDocument) -> Vec<usize> {
    let para = host(doc);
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

fn assert_inside_body(doc: &HwpDocument, label: &str) {
    let layout = doc.get_page_text_layout_native(0).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    // 빈 문서의 왼쪽 여백 30mm와 본문 폭
    let right = 30.0 / 25.4 * 96.0 + f64::from(BODY_WIDTH) / 75.0;
    for run in layout["runs"].as_array().unwrap() {
        let shown = run["text"].as_str().unwrap().trim_end().chars().count();
        let end = run["x"].as_f64().unwrap() + run["charX"][shown].as_f64().unwrap();
        assert!(end <= right + 1.0, "{label}: 글 끝 {end:.1}px");
    }
}

#[test]
fn a_character_that_does_not_fit_beside_the_shape_starts_the_next_row() {
    // 한글 2024는 두 폭 모두 도형 줄에 글자를 담지 않는다.
    for width in [41800, 42300] {
        let doc = with_shape(&long_text(), 0, width);
        let rows = row_lengths(&doc);
        assert_eq!(rows[0], 0, "{width}: {rows:?}");
        assert_eq!(rows.len(), 3, "{width}: {rows:?}");
        assert_inside_body(&doc, &format!("폭 {width}"));
    }
}

#[test]
fn a_shape_that_moves_to_a_later_row_follows_the_same_rule() {
    let doc = with_shape(&long_text(), 60, 42300);
    let rows = row_lengths(&doc);
    assert_eq!(rows.iter().sum::<usize>(), long_text().chars().count());
    // 글 두 줄, 도형만 있는 줄, 나머지 글
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert_eq!(rows[2], 0, "{rows:?}");
    assert_inside_body(&doc, "글 가운데");
}

#[test]
fn a_character_that_fits_stays_beside_the_shape() {
    // 한글 2024는 41000 옆에 한 글자, 20000 옆에 공백 아닌 글자 21개를 담는다.
    for (width, beside) in [(41000, 1), (20000, 21)] {
        let doc = with_shape(&long_text(), 0, width);
        let rows = row_lengths(&doc);
        let shown = host(&doc)
            .text
            .chars()
            .take(rows[0])
            .filter(|ch| *ch != ' ')
            .count();
        assert_eq!(shown, beside, "{width}: {rows:?}");
        assert_inside_body(&doc, &format!("폭 {width}"));
    }
}

#[test]
fn only_the_shape_row_takes_the_shape_height() {
    let doc = with_shape(&long_text(), 0, 41800);
    let lines = &host(&doc).line_segs;
    assert!(lines[0].line_height >= 2000, "{}", lines[0].line_height);
    for pair in lines.windows(2) {
        assert_eq!(pair[1].line_height, 1000);
        assert_eq!(
            pair[1].vertical_pos,
            pair[0].vertical_pos + pair[0].line_height + pair[0].line_spacing
        );
    }
}

#[test]
fn rows_survive_later_edits_and_saving() {
    let mut doc = with_shape(&long_text(), 0, 41800);
    let made = row_lengths(&doc);
    let layout = doc.get_page_text_layout_native(0).unwrap();
    for (label, bytes) in [
        ("HWPX", doc.export_hwpx().unwrap()),
        ("HWP", doc.export_hwp().unwrap()),
    ] {
        let reopened = HwpDocument::new(&bytes).unwrap();
        assert_eq!(row_lengths(&reopened), made, "{label}");
        assert_eq!(
            reopened.get_page_text_layout_native(0).unwrap(),
            layout,
            "{label}"
        );
    }
    let end = doc.get_paragraph_length(0, 0).unwrap();
    doc.insert_text(0, 0, end, "끝").unwrap();
    let edited = row_lengths(&doc);
    assert_eq!(edited[..2], made[..2]);
    assert_eq!(edited[2], made[2] + 1);
    assert_inside_body(&doc, "뒤 글 추가");
}
