//! 검사 유형: 관계형과 고정형. 글자처럼 취급한 표 옆에 이어지는 글이 표 옆 남은 폭만 채우는지 본다.
//! 주석 갱신 2026-12-24T06:10:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 관계형 기대값은 쪽의 본문 오른쪽 끝이고,
//! 고정형 기대값(표 줄에 담긴 글자 수)은 같은 문서를 한글 2024로 인쇄한 PDF에서 셌다.
//!
//! 편집한 문단의 줄 채움은 표 폭을 빼지 않아(#3211) 표 줄에 본문 폭만큼 글을 담았고,
//! 배치는 그 글을 표 오른쪽에 그려 쪽 밖으로 내보냈다. 저장 줄이 없는 문단은 #7160부터 표 폭을 센다.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;

const BODY_WIDTH: u32 = 42520;

fn long_text() -> String {
    "긴글입니다 ".repeat(20).trim_end().to_string()
}

/// `위글 / 본문 / 다음글` 세 문단. 본문의 `at` 글자 앞에 3행 2열 표를 글자처럼 넣는다.
fn with_table(text: &str, at: usize, column_width: u32) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    for (index, line) in ["위글", text, "다음글"].iter().enumerate() {
        if index > 0 {
            let end = doc.get_paragraph_length(0, index as u32 - 1).unwrap();
            doc.split_paragraph(0, index as u32 - 1, end, None).unwrap();
        }
        doc.insert_text(0, index as u32, 0, line).unwrap();
    }
    doc.create_table_ex(&format!(
        r#"{{"sectionIdx":0,"paraIdx":1,"charOffset":{at},"rowCount":3,"colCount":2,"treatAsChar":true,"colWidths":[{column_width},{column_width}],"rowHeights":[1500,1500,1500]}}"#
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
                .any(|control| matches!(control, Control::Table(_)))
        })
        .expect("표 문단")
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

/// 첫 쪽에 배치한 글의 오른쪽 끝(px). 줄 끝 공백은 여백에 걸쳐도 보이지 않으므로 빼고 잰다.
fn right_edge(doc: &HwpDocument) -> f64 {
    let layout = doc.get_page_text_layout_native(0).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            let visible = run["text"].as_str().unwrap().trim_end().chars().count();
            let ends = run["charX"].as_array().unwrap();
            run["x"].as_f64().unwrap() + ends[visible].as_f64().unwrap()
        })
        .fold(0.0, f64::max)
}

fn body_right() -> f64 {
    // 빈 문서의 왼쪽 여백 30mm와 본문 폭
    30.0 / 25.4 * 96.0 + f64::from(BODY_WIDTH) / 75.0
}

fn assert_inside_body(doc: &HwpDocument, label: &str) {
    let edge = right_edge(doc);
    assert!(edge <= body_right() + 1.0, "{label}: 글 끝 {edge:.1}px");
}

#[test]
fn text_after_a_leading_table_fills_only_the_remaining_width() {
    // (열 너비, 한글 2024가 표 줄에 담은 공백 아닌 글자 수)
    for (column, beside) in [(19800, 2), (17000, 7), (10600, 19)] {
        let doc = with_table(&long_text(), 0, column);
        let rows = row_lengths(&doc);
        assert_eq!(rows.len(), 4, "{column}: {rows:?}");
        let shown = host(&doc)
            .text
            .chars()
            .take(rows[0])
            .filter(|ch| *ch != ' ')
            .count();
        assert_eq!(shown, beside, "{column}: {rows:?}");
        assert_inside_body(&doc, &format!("열 {column}"));
    }
}

#[test]
fn a_latin_or_numeric_word_beside_the_table_is_not_split() {
    // 표 옆에 낱말이 다 들지 않으면 한글 2024는 낱말을 통째로 다음 줄로 넘긴다.
    for word in ["inline table text ", "1234567 89012345 "] {
        let text = word.repeat(12).trim_end().to_string();
        let doc = with_table(&text, 0, 19800);
        let rows = row_lengths(&doc);
        assert_eq!(rows[0], 0, "{word}: {rows:?}");
        let chars: Vec<char> = text.chars().collect();
        let mut end = 0;
        for row in &rows[..rows.len() - 1] {
            end += row;
            assert!(end == 0 || chars[end - 1] == ' ', "{word}: {rows:?}");
        }
        assert_inside_body(&doc, word);
    }
}

#[test]
fn text_around_a_table_in_the_middle_stays_inside_the_body() {
    for (column, at) in [(10600, 4), (17000, 8)] {
        let doc = with_table(&long_text(), at, column);
        assert_eq!(row_lengths(&doc).len(), 4, "{column}@{at}");
        assert_inside_body(&doc, &format!("열 {column}, 위치 {at}"));
    }
}

#[test]
fn only_the_table_row_takes_the_table_height() {
    let doc = with_table(&long_text(), 0, 17000);
    let lines = &host(&doc).line_segs;
    assert!(lines[0].line_height >= 4500, "{}", lines[0].line_height);
    for pair in lines.windows(2) {
        assert_eq!(
            pair[1].vertical_pos,
            pair[0].vertical_pos + pair[0].line_height + pair[0].line_spacing
        );
        assert_eq!(pair[1].line_height, 1000);
    }
}

#[test]
fn rows_survive_later_edits_and_saving() {
    let mut doc = with_table(&long_text(), 0, 17000);
    let made = row_lengths(&doc);
    assert_eq!(made.len(), 4);
    let hwpx = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let hwp = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
    for (label, reopened) in [("HWPX", &hwpx), ("HWP", &hwp)] {
        assert_eq!(row_lengths(reopened), made, "{label}");
        assert_eq!(
            reopened
                .render_page_svg(0)
                .unwrap()
                .matches("<text ")
                .count(),
            doc.render_page_svg(0).unwrap().matches("<text ").count(),
            "{label}"
        );
        assert_inside_body(reopened, label);
    }

    let end = doc.get_paragraph_length(0, 1).unwrap();
    doc.insert_text(0, 1, end, "끝").unwrap();
    let edited = row_lengths(&doc);
    assert_eq!(edited[..3], made[..3]);
    assert_eq!(edited[3], made[3] + 1);
    assert_inside_body(&doc, "뒤 글 추가");
}

#[test]
fn rows_that_already_fit_are_unchanged() {
    // 표 옆에 모두 들어가는 글은 한 줄이다.
    assert_eq!(row_lengths(&with_table("본문글자", 0, 17000)), [4]);
    // 표가 본문 폭을 채우면 글은 표 아래 줄에서 시작한다.
    let full = with_table(&long_text(), 0, BODY_WIDTH / 2);
    assert_inside_body(&full, "전폭 표");
}
