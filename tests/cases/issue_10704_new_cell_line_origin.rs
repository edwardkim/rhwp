//! 검사 유형: 관계형. 앞 간격이 있는 새 표의 칸을 저장하고 다시 열어도 글의 세로 위치가 같은지 본다.
//! 주석 갱신 2026-12-23T21:53:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 기대값은 저장 전 화면의 글 순서와 세로 위치,
//! 그리고 문단 서식에 적힌 「문단 위 간격」이다.
//!
//! #10704. 채운 칸의 줄을 HWPX에 저장할 때(#10348) 첫 줄의 `vertpos` 가 0 으로 나갔다. 다시 열면 앞
//! 간격을 그 값에서 읽으므로 간격이 사라지고, 긴 표에서는 첫 쪽의 글이 용지 밖으로 나갔다.
//!
//! 한컴 대조(2026-12-23, 2px raw 실루엣, 96 DPI, 60행 2열 표 3쪽, 한글 2024 `Hancom PDF` 인쇄):
//! 수정 후 Native 와 fresh WASM 모두 1·2·3쪽 100.00%. 수정 전 저장본은 2쪽으로 열려 쪽 수가 다르고
//! Native 78.69·37.93%, WASM 77.69·37.40% 다.
//! 입력 `samples/issue-10704/spaced-cell-table.hwpx`, 인쇄본 `pdf/issue10704/spaced-cell-table-2024.pdf`,
//! TSV `mydocs/pr/assets/issue_10704/`.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::serializer::hwpx::roundtrip::diff_exported_hwpx_documents;
use rhwp::wasm_api::HwpDocument;

/// 편집 API가 받는 「문단 위 간격」. 저장된 줄에서는 절반(HWPUNIT)이다.
const BEFORE: i32 = 2000;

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

fn new_table(rows: u32, cols: u32) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text(0, 0, 0, "표").unwrap();
    doc.create_table(0, 0, 1, rows, cols).unwrap();
    let (p, c, _) = first_table(&doc);
    // 2 = 셀 단위로 나눔
    doc.set_table_properties(0, p, c, r#"{"pageBreak":2}"#)
        .unwrap();
    doc
}

fn format_cell(doc: &mut HwpDocument, cell: u32, para: u32, props: &str) {
    let (p, c, _) = first_table(doc);
    doc.apply_para_format_in_cell_native(
        0,
        p as usize,
        c as usize,
        cell as usize,
        para as usize,
        props,
    )
    .unwrap();
}

/// 칸마다 한 문단. 앞 간격만 다르다.
fn spaced_table(rows: u32, cols: u32, before: i32) -> HwpDocument {
    let mut doc = new_table(rows, cols);
    let (p, c, _) = first_table(&doc);
    for i in 0..rows * cols {
        doc.insert_text_in_cell(0, p, c, i, 0, 0, "항목").unwrap();
        format_cell(&mut doc, i, 0, &format!(r#"{{"spacingBefore":{before}}}"#));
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

fn hwpx(doc: &HwpDocument) -> HwpDocument {
    HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap()
}

fn hwp(doc: &HwpDocument) -> HwpDocument {
    HwpDocument::new(&doc.export_hwp().unwrap()).unwrap()
}

/// 한 번, 두 번, 형식을 바꿔 저장한 문서가 모두 저장 전과 같은 자리에 글을 둔다.
fn assert_every_save_keeps_rows(doc: &HwpDocument, label: &str) {
    let expected = text_rows(doc);
    let saved = hwpx(doc);
    assert_same_rows(&saved, &expected, &format!("{label}: hwpx"));
    assert_same_rows(&hwpx(&saved), &expected, &format!("{label}: hwpx 두 번"));
    assert_same_rows(&hwp(&saved), &expected, &format!("{label}: hwpx 다음 hwp"));
    let saved = hwp(doc);
    assert_same_rows(&saved, &expected, &format!("{label}: hwp"));
    assert_same_rows(&hwpx(&saved), &expected, &format!("{label}: hwp 다음 hwpx"));
}

fn line_tops(para: &Paragraph) -> Vec<i32> {
    para.line_segs
        .iter()
        .map(|line| line.vertical_pos)
        .collect()
}

#[test]
fn a_long_table_keeps_its_rows_on_the_page_after_saving() {
    let doc = spaced_table(80, 2, BEFORE);
    assert!(doc.page_count() > 1, "표가 쪽을 넘어야 한다");
    assert_every_save_keeps_rows(&doc, "80행");
}

#[test]
fn vertical_alignment_keeps_the_space_above_the_text() {
    for align in 0..3 {
        let mut doc = spaced_table(3, 2, BEFORE);
        let (p, c, _) = first_table(&doc);
        for i in 0..6 {
            let props = format!(r#"{{"height":6000,"verticalAlign":{align}}}"#);
            doc.set_cell_properties(0, p, c, i, &props).unwrap();
        }
        assert_every_save_keeps_rows(&doc, &format!("세로 정렬 {align}"));
    }
}

#[test]
fn the_saved_first_line_starts_below_the_paragraph_space() {
    let doc = spaced_table(1, 1, BEFORE);
    let live = line_tops(&first_table(&doc).2.cells[0].paragraphs[0]);
    let saved = hwpx(&doc);
    let tops = line_tops(&first_table(&saved).2.cells[0].paragraphs[0]);
    assert_eq!(tops.len(), 1);
    assert!(tops[0].abs_diff(BEFORE / 2) <= 1, "{tops:?}");
    // 열려 있는 문서의 줄은 저장이 바꾸지 않는다.
    assert_eq!(line_tops(&first_table(&doc).2.cells[0].paragraphs[0]), live);
    // 저장 검증이 쓰는 기대 문서도 실제로 저장한 줄과 같다.
    let diff = diff_exported_hwpx_documents(&doc.hwpx_export_expected_document(), saved.document());
    assert!(diff.is_empty(), "{diff:?}");
}

#[test]
fn every_paragraph_of_the_cell_moves_with_the_first_one() {
    let mut doc = new_table(2, 1);
    let (p, c, _) = first_table(&doc);
    for i in 0..2 {
        doc.insert_text_in_cell(0, p, c, i, 0, 0, "가나다라")
            .unwrap();
        doc.split_paragraph_in_cell(0, p, c, i, 0, 2, None).unwrap();
        format_cell(
            &mut doc,
            i,
            0,
            &format!(r#"{{"spacingBefore":{BEFORE},"spacingAfter":600}}"#),
        );
        format_cell(&mut doc, i, 1, r#"{"spacingBefore":1000}"#);
    }
    assert_every_save_keeps_rows(&doc, "두 문단");

    let live = &first_table(&doc).2.cells[0].paragraphs;
    let step = line_tops(&live[1])[0] - line_tops(&live[0])[0];
    let saved = hwpx(&doc);
    let saved = &first_table(&saved).2.cells[0].paragraphs;
    assert_eq!(line_tops(&saved[1])[0] - line_tops(&saved[0])[0], step);
}

/// 첫 문단이 비었거나 번호 문단이면 그 문단의 줄은 저장하지 않는다. 뒤 문단만 저장해도 자리가 같다.
#[test]
fn a_first_paragraph_saved_without_lines_keeps_the_next_one_in_place() {
    for numbered in [false, true] {
        let mut doc = new_table(2, 1);
        let (p, c, _) = first_table(&doc);
        let first = if numbered {
            let id = doc.ensure_default_numbering();
            format!(
                r#"{{"spacingBefore":{BEFORE},"headType":"Number","paraLevel":0,"numberingId":{id}}}"#
            )
        } else {
            format!(r#"{{"spacingBefore":{BEFORE}}}"#)
        };
        for i in 0..2 {
            doc.insert_text_in_cell(0, p, c, i, 0, 0, "가나다라")
                .unwrap();
            let split = if numbered { 2 } else { 0 };
            doc.split_paragraph_in_cell(0, p, c, i, 0, split, None)
                .unwrap();
            format_cell(&mut doc, i, 0, &first);
            format_cell(&mut doc, i, 1, r#"{"spacingBefore":1000}"#);
        }
        assert_every_save_keeps_rows(&doc, &format!("번호 {numbered}"));
    }
}

#[test]
fn a_table_inside_a_cell_keeps_the_space_too() {
    let mut doc = new_table(1, 1);
    let (p, c, _) = first_table(&doc);
    let (host, ctrl) = (p as usize, c as usize);
    let made = doc
        .create_table_in_cell_by_path_native(0, host, &[(ctrl, 0, 0)], 0, 3, 1, None, None, false)
        .unwrap();
    let made: serde_json::Value = serde_json::from_str(&made).unwrap();
    let inner_para = made["cellParaIdx"].as_u64().unwrap() as usize;
    let inner_ctrl = made["controlIdx"].as_u64().unwrap() as usize;
    for cell in 0..3 {
        let path = [(ctrl, 0, inner_para), (inner_ctrl, cell, 0)];
        doc.insert_text_in_cell_by_path(0, host, &path, 0, "항목")
            .unwrap();
        doc.apply_para_format_in_cell_by_path(
            0,
            host,
            &path,
            &format!(r#"{{"spacingBefore":{BEFORE}}}"#),
        )
        .unwrap();
    }
    assert_every_save_keeps_rows(&doc, "표 안의 표");
}

#[test]
fn cells_without_the_space_are_saved_as_before() {
    let doc = spaced_table(3, 2, 0);
    assert_every_save_keeps_rows(&doc, "간격 없음");
    let saved = hwpx(&doc);
    for cell in &first_table(&saved).2.cells {
        assert_eq!(line_tops(&cell.paragraphs[0]), [0]);
    }
}
