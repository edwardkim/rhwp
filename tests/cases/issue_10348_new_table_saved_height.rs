//! 검사 유형: 관계형. 새로 만든 표를 저장하고 다시 열어도 글이 용지 안에 남고 행 배치가 같은지 본다.
//! 주석 갱신 2026-12-17T13:00:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 기대값은 저장 전 화면의 글 순서와 세로 위치다.
//!
//! 표 높이(`hp:sz`)는 표를 만들 때의 글자 크기로 어림한 값이었다. 글자를 줄인 뒤에도 그대로
//! 저장돼, 다시 열면 남는 높이를 행에 나눠 주면서 첫 쪽의 글이 용지 밖으로 나갔다.
//!
//! 한글 2024(13.0.0.4225) 인쇄 대조: 어림 높이 102560과 행 합 86559로 저장한 두 파일의 인쇄본은
//! 2쪽 모두 픽셀이 같고 첫 쪽에 58행이 놓인다. 입력은 samples/issue-10348/small-text-table.hwpx,
//! 인쇄본은 pdf/issue10348/small-text-table-2024.pdf다.

use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

const COLS: u32 = 2;

fn first_table(doc: &HwpDocument) -> (u32, u32, &Table) {
    for (p, para) in doc.document().sections[0].paragraphs.iter().enumerate() {
        for (c, ctrl) in para.controls.iter().enumerate() {
            if let Control::Table(table) = ctrl {
                return (p as u32, c as u32, table);
            }
        }
    }
    panic!("표가 없음");
}

fn filled_table(rows: u32, font_size: u32) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text(0, 0, 0, "표").unwrap();
    doc.create_table(0, 0, 1, rows, COLS).unwrap();
    let (p, c, _) = first_table(&doc);
    // 2 = 셀 단위로 나눔
    doc.set_table_properties(0, p, c, r#"{"pageBreak":2}"#)
        .unwrap();
    for i in 0..rows * COLS {
        doc.insert_text_in_cell(0, p, c, i, 0, 0, "항목").unwrap();
        doc.apply_char_format_in_cell(
            0,
            p as usize,
            c as usize,
            i as usize,
            0,
            0,
            2,
            &format!(r#"{{"fontSize":{font_size}}}"#),
        )
        .unwrap();
    }
    doc
}

/// 쪽마다 글자가 놓인 세로 위치.
fn text_rows(doc: &HwpDocument) -> Vec<Vec<f64>> {
    (0..doc.page_count())
        .map(|page| {
            let svg = doc.render_page_svg(page).unwrap();
            let mut rows: Vec<f64> = svg
                .split("<text")
                .skip(1)
                .filter_map(|tag| {
                    let tag = tag.split('>').next()?;
                    let y = tag.split(" y=\"").nth(1)?.split('"').next()?;
                    y.parse().ok()
                })
                .collect();
            rows.sort_by(f64::total_cmp);
            rows.dedup();
            rows
        })
        .collect()
}

fn assert_same_rows(actual: &HwpDocument, expected: &[Vec<f64>], label: &str) {
    let actual = text_rows(actual);
    assert_eq!(actual.len(), expected.len(), "{label}: 쪽 수");
    for (page, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert_eq!(actual.len(), expected.len(), "{label}: {page}쪽의 글줄 수");
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1.0, "{label}: {page}쪽 {a} != {e}");
        }
    }
}

#[test]
fn smaller_text_keeps_the_rows_in_place_after_saving_twice() {
    for font_size in [800, 950] {
        let doc = filled_table(80, font_size);
        let expected = text_rows(&doc);
        assert!(expected.len() > 1, "표가 쪽을 넘어야 한다");

        let hwpx = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
        assert_same_rows(&hwpx, &expected, &format!("hwpx {font_size}"));
        let hwpx_again = HwpDocument::new(&hwpx.export_hwpx().unwrap()).unwrap();
        assert_same_rows(&hwpx_again, &expected, &format!("hwpx 두 번째 {font_size}"));

        let hwp = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
        assert_same_rows(&hwp, &expected, &format!("hwp {font_size}"));
        let hwp_to_hwpx = HwpDocument::new(&hwp.export_hwpx().unwrap()).unwrap();
        assert_same_rows(
            &hwp_to_hwpx,
            &expected,
            &format!("hwp 다음 hwpx {font_size}"),
        );
        let hwpx_to_hwp = HwpDocument::new(&hwpx.export_hwp().unwrap()).unwrap();
        assert_same_rows(
            &hwpx_to_hwp,
            &expected,
            &format!("hwpx 다음 hwp {font_size}"),
        );
    }
}

#[test]
fn saving_writes_the_drawn_height_without_touching_the_open_document() {
    let doc = filled_table(10, 800);
    let before = first_table(&doc).2.common.height;
    let reopened = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let saved = first_table(&reopened).2;
    // 칸 안 여백 141 + 글줄 800 + 여백 141
    assert!(
        saved.common.height.abs_diff(10 * 1082) <= 10,
        "{}",
        saved.common.height
    );
    assert!(saved.common.height < before);
    assert_eq!(first_table(&doc).2.common.height, before);
    assert!(saved
        .cells
        .iter()
        .all(|cell| cell.paragraphs[0].text == "항목"));
}

#[test]
fn default_and_larger_text_keep_their_height_rule() {
    for font_size in [1000, 1200] {
        let doc = filled_table(10, font_size);
        let reopened = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
        let height = first_table(&reopened).2.common.height;
        assert!(height.abs_diff(10 * (font_size + 282)) <= 10, "{height}");
    }
}

#[test]
fn row_heights_the_user_chose_are_kept() {
    let mut doc = filled_table(10, 800);
    let (p, c, _) = first_table(&doc);
    for i in 0..10 * COLS {
        doc.set_cell_properties(0, p, c, i, r#"{"height":4000}"#)
            .unwrap();
    }
    let expected = text_rows(&doc);
    let reopened = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let saved = first_table(&reopened).2.common.height;
    assert!(saved.abs_diff(10 * 4000) <= 10, "{saved}");
    assert_same_rows(&reopened, &expected, "직접 정한 행 높이");
}
