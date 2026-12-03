//! 고정형·관계형: 표 구조·속성 `…ByPath` API가 중첩 표(깊이 1~3)와 글상자 안 표를 정확히
//! 가리켜 고치고, 바깥 표·이웃 칸과 반복 저장(HWP·HWPX) 결과를 보존하는지 검사한다.
//! 주석 갱신: 2026-12-03 KST (+09:00). 직전 파일 변경 커밋 970635f79b.
//! 시각 측정: 비해당 — 조판·렌더러 코드를 바꾸지 않으며 `…ByPath` 표 편집 API와 저장 줄
//! 동기화, 구조 편집 뒤 경로 위 표 높이(sz) 계약만 추가한다.
//! 입력: 문서 파일 없이 `create_blank_document_native`와 표·글상자 생성 API로 만든 중첩 표와
//! 글상자 안 표를 사용한다.
//!
//! #9146: 평면 표 호출(`insertTableRow`, `mergeTableCells`, `setCellProperties`,
//! `setTableProperties` 등)은 본문 표만 가리켜 표 안의 표나 글상자 안의 표를 고칠 수 없었다.
//! 경로판 호출은 지정한 안쪽 표만 고치고, 잘못된 경로·개체 테두리 표·캡션 변경은 문서를
//! 바꾸지 않고 거절하며, 글자처럼 취급 안쪽 표의 높이 변화에 맞춰 저장 줄과 뒤 문단 vpos를
//! 옮긴다.

use rhwp::document_core::DocumentCore;
use rhwp::error::HwpError;
use rhwp::model::border_paint::{CellBorderPaint, CellSide};
use rhwp::model::control::Control;
use rhwp::model::paragraph::{LineSeg, Paragraph};
use rhwp::model::shape::{RectangleShape, ShapeObject, TextBox};
use rhwp::model::table::{Table, VerticalAlign};
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;

fn json(s: &str) -> Value {
    serde_json::from_str(s).expect("json answer")
}

fn path_of(answer: &Value) -> Path {
    answer["cellPath"]
        .as_array()
        .expect("cellPath")
        .iter()
        .map(|e| {
            let n = |k: &str| e[k].as_u64().expect("path number") as usize;
            (n("controlIndex"), n("cellIndex"), n("cellParaIndex"))
        })
        .collect()
}

/// `table`이 가리키는 표의 `(cell, para)` 셀 경로.
fn in_cell(table: &Path, cell: usize, para: usize) -> Path {
    let mut path = table.clone();
    let last = path.last_mut().expect("path");
    *last = (last.0, cell, para);
    path
}

fn textbox_at(shape: &ShapeObject, index: usize) -> &TextBox {
    shape
        .textbox_shape_at(index)
        .and_then(|s| s.drawing())
        .and_then(|d| d.text_box.as_ref())
        .expect("text box")
}

fn host_paragraph<'a>(outer: &'a Paragraph, steps: &[(usize, usize, usize)]) -> &'a Paragraph {
    let mut para = outer;
    for (i, &(control_idx, cell_idx, cell_para_idx)) in steps.iter().enumerate() {
        let paragraphs = match &para.controls[control_idx] {
            Control::Table(table) => &table.cells[cell_idx].paragraphs,
            Control::Shape(shape) if i == 0 => &textbox_at(shape, cell_idx).paragraphs,
            _ => panic!("step {i} is not a table or root text box"),
        };
        para = &paragraphs[cell_para_idx];
    }
    para
}

fn host_paragraph_mut<'a>(
    outer: &'a mut Paragraph,
    steps: &[(usize, usize, usize)],
) -> &'a mut Paragraph {
    let mut para = outer;
    for (i, &(control_idx, cell_idx, cell_para_idx)) in steps.iter().enumerate() {
        let paragraphs = match &mut para.controls[control_idx] {
            Control::Table(table) => &mut table.cells[cell_idx].paragraphs,
            Control::Shape(shape) if i == 0 => {
                &mut shape
                    .textbox_shape_at_mut(cell_idx)
                    .and_then(|s| s.drawing_mut())
                    .and_then(|d| d.text_box.as_mut())
                    .expect("text box")
                    .paragraphs
            }
            _ => panic!("step {i} is not a table or root text box"),
        };
        para = &mut paragraphs[cell_para_idx];
    }
    para
}

/// 본문에 "before", 2×2 글자처럼 취급 표, "after"를 두고 각 표 첫 칸에 `depth`겹 2×2 표를
/// 중첩한다. 각 표 마지막 칸에는 깊이 번호를 넣는다.
fn nested(depth: usize) -> (DocumentCore, usize, Vec<Path>) {
    nested_in(depth, true)
}

/// `nested`와 같되 바깥 표를 글자처럼 취급할지(`outer_tac`) 고른다.
fn nested_in(depth: usize, outer_tac: bool) -> (DocumentCore, usize, Vec<Path>) {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().expect("blank");
    doc.insert_text_native(0, 0, 0, "before").expect("type");
    doc.split_paragraph_native(0, 0, 6, None).expect("split");
    doc.split_paragraph_native(0, 1, 0, None).expect("split");
    doc.insert_text_native(0, 2, 0, "after").expect("type");
    let made = json(
        &doc.create_table_ex_native(0, 1, 0, 2, 2, outer_tac, None, None)
            .expect("outer table"),
    );
    let para = made["paraIdx"].as_u64().expect("para") as usize;
    let control = made["controlIdx"].as_u64().expect("control") as usize;
    let mut tables = vec![vec![(control, 0, 0)]];
    for _ in 0..depth {
        let above = tables.last().expect("table").clone();
        let answer = json(
            &doc.create_table_in_cell_by_path_native(
                0,
                para,
                &in_cell(&above, 0, 0),
                0,
                2,
                2,
                None,
                None,
                true,
            )
            .expect("nested table"),
        );
        tables.push(path_of(&answer));
    }
    for (level, table) in tables.iter().enumerate() {
        doc.insert_text_in_cell_by_path(0, para, &in_cell(table, 3, 0), 0, &level.to_string())
            .expect("cell text");
    }
    (doc, para, tables)
}

/// 본문 글상자 안에 2×2 표를 붙여 넣고(편집기와 같은 경로), 뒤 문단에 본문 표도 둔다.
fn text_box_table() -> (DocumentCore, usize, Path) {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().expect("blank");
    doc.insert_text_native(0, 0, 0, "body").expect("type");
    doc.split_paragraph_native(0, 0, 4, None).expect("split");
    let body = json(
        &doc.create_table_ex_native(0, 1, 0, 2, 2, true, None, None)
            .expect("body table"),
    );
    let (body_para, body_control) = (
        body["paraIdx"].as_u64().unwrap() as usize,
        body["controlIdx"].as_u64().unwrap() as usize,
    );
    doc.insert_text_in_cell_by_path(0, body_para, &[(body_control, 3, 0)], 0, "body cell")
        .expect("type");
    let shape = json(
        &doc.create_shape_control_native(
            0,
            0,
            4,
            30000,
            12000,
            0,
            0,
            false,
            "Square",
            "textbox",
            false,
            false,
            &[],
        )
        .expect("text box"),
    );
    let (para, shape_control) = (
        shape["paraIdx"].as_u64().unwrap() as usize,
        shape["controlIdx"].as_u64().unwrap() as usize,
    );
    doc.copy_control_native(0, body_para, &[], body_control)
        .expect("copy");
    let pasted = json(
        &doc.paste_internal_in_cell_by_path_native(0, para, &[(shape_control, 0, 0)], 0)
            .expect("paste into the text box"),
    );
    let box_para = pasted["cellParaIdx"].as_u64().unwrap() as usize;
    let paragraph = &doc.document().sections[0].paragraphs[para];
    let Control::Shape(shape) = &paragraph.controls[shape_control] else {
        panic!("text box");
    };
    let text_box = textbox_at(shape, 0);
    let table_control = text_box.paragraphs[box_para]
        .controls
        .iter()
        .position(|c| matches!(c, Control::Table(_)))
        .expect("the table in the text box");
    (
        doc,
        para,
        vec![(shape_control, 0, box_para), (table_control, 0, 0)],
    )
}

fn host<'a>(doc: &'a DocumentCore, para: usize, path: &Path) -> &'a Paragraph {
    let outer = &doc.document().sections[0].paragraphs[para];
    host_paragraph(outer, &path[..path.len() - 1])
}

fn table<'a>(doc: &'a DocumentCore, para: usize, path: &Path) -> &'a Table {
    match &host(doc, para, path).controls[path.last().unwrap().0] {
        Control::Table(table) => table,
        _ => panic!("not a table"),
    }
}

fn dims(doc: &DocumentCore, para: usize, path: &Path) -> (u16, u16, usize) {
    let t = table(doc, para, path);
    (t.row_count, t.col_count, t.cells.len())
}

fn snapshot(doc: &DocumentCore) -> String {
    format!("{:?}", doc.document().sections)
}

fn cells_but(doc: &DocumentCore, para: usize, path: &Path, except: usize) -> Vec<String> {
    table(doc, para, path)
        .cells
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != except)
        .map(|(_, c)| format!("{:?}", c))
        .collect()
}

fn cases() -> Vec<(&'static str, DocumentCore, usize, Path, Vec<Path>)> {
    let mut out = Vec::new();
    for depth in 1..=3 {
        let (doc, para, tables) = nested(depth);
        let target = tables[depth].clone();
        let above = tables[..depth].to_vec();
        out.push((
            ["depth 1", "depth 2", "depth 3"][depth - 1],
            doc,
            para,
            target,
            above,
        ));
    }
    let (doc, para, path) = text_box_table();
    out.push(("text box", doc, para, path, Vec::new()));
    out
}

fn reopened(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("reopen")
}

/// HWP·HWPX 각각에서 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기를 확인한다.
fn survives_double_roundtrip(doc: &DocumentCore, para: usize, path: &Path, name: &str) {
    let want = dims(doc, para, path);
    let verify = doc.serialize_hwp_with_verify().expect("hwp verify");
    assert_eq!(
        verify.page_count_before, verify.page_count_after,
        "{name}: .hwp reopens with the edited page count"
    );
    // HWP -> reopen -> re-save HWP -> reopen
    let hwp1 = reopened(&doc.export_hwp_native().expect("hwp1"));
    assert_eq!(dims(&hwp1, para, path), want, "{name}: hwp1 grid");
    assert_eq!(hwp1.page_count(), doc.page_count(), "{name}: hwp1 pages");
    let hwp2 = reopened(&hwp1.export_hwp_native().expect("hwp2"));
    assert_eq!(dims(&hwp2, para, path), want, "{name}: hwp2 grid");
    assert_eq!(hwp2.page_count(), doc.page_count(), "{name}: hwp2 pages");

    // HWPX -> reopen -> re-save HWPX -> reopen
    let hwpx1 = reopened(&doc.export_hwpx_native().expect("hwpx1"));
    assert_eq!(dims(&hwpx1, para, path), want, "{name}: hwpx1 grid");
    assert_eq!(hwpx1.page_count(), doc.page_count(), "{name}: hwpx1 pages");
    let hwpx2 = reopened(&hwpx1.export_hwpx_native().expect("hwpx2"));
    assert_eq!(dims(&hwpx2, para, path), want, "{name}: hwpx2 grid");
    assert_eq!(hwpx2.page_count(), doc.page_count(), "{name}: hwpx2 pages");
}

#[test]
fn row_and_column_edits_change_only_the_named_table() {
    for (name, mut doc, para, path, above) in cases() {
        let parents: Vec<_> = above.iter().map(|p| dims(&doc, para, p)).collect();
        let neighbours: Vec<_> = above
            .iter()
            .zip(above.iter().skip(1).chain(std::iter::once(&path)))
            .map(|(p, below)| {
                let through = below[p.len() - 1].1;
                cells_but(&doc, para, p, through)
            })
            .collect();

        let answer = json(
            &doc.insert_table_row_by_path_native(0, para, &path, 0, true)
                .expect("row"),
        );
        assert_eq!(
            (answer["rowCount"].as_u64(), answer["colCount"].as_u64()),
            (Some(3), Some(2)),
            "{name}"
        );
        assert_eq!(
            dims(&doc, para, &path),
            (3, 2, 6),
            "{name}: a row below the first"
        );
        let answer = json(
            &doc.insert_table_column_by_path_native(0, para, &path, 1, true)
                .expect("column"),
        );
        assert_eq!(
            (answer["rowCount"].as_u64(), answer["colCount"].as_u64()),
            (Some(3), Some(3)),
            "{name}"
        );
        survives_double_roundtrip(&doc, para, &path, name);
        doc.delete_table_column_by_path_native(0, para, &path, 0)
            .expect("delete column");
        doc.delete_table_row_by_path_native(0, para, &path, 2)
            .expect("delete row");
        assert_eq!(dims(&doc, para, &path), (2, 2, 4), "{name}: back to 2×2");

        for (p, before) in above.iter().zip(parents) {
            assert_eq!(
                dims(&doc, para, p),
                before,
                "{name}: a table above keeps its grid"
            );
        }
        for ((p, below), before) in above
            .iter()
            .zip(above.iter().skip(1).chain(std::iter::once(&path)))
            .zip(neighbours)
        {
            let through = below[p.len() - 1].1;
            assert_eq!(
                cells_but(&doc, para, p, through),
                before,
                "{name}: neighbour cells"
            );
        }
        survives_double_roundtrip(&doc, para, &path, name);
    }
}

#[test]
fn merge_and_split_change_only_the_named_table() {
    for (name, mut doc, para, path, above) in cases() {
        let parents: Vec<_> = above.iter().map(|p| dims(&doc, para, p)).collect();
        let answer = json(
            &doc.merge_table_cells_by_path_native(0, para, &path, 0, 0, 0, 1)
                .expect("merge"),
        );
        assert_eq!(answer["cellCount"].as_u64(), Some(3), "{name}");
        survives_double_roundtrip(&doc, para, &path, name);
        let answer = json(
            &doc.split_table_cell_by_path_native(0, para, &path, 0, 0)
                .expect("split"),
        );
        assert_eq!(answer["cellCount"].as_u64(), Some(4), "{name}");
        let answer = json(
            &doc.split_table_cell_into_by_path_native(0, para, &path, 1, 1, 2, 1, true, false)
                .expect("split into"),
        );
        assert_eq!(answer["cellCount"].as_u64(), Some(5), "{name}");
        let answer = json(
            &doc.split_table_cells_in_range_by_path_native(0, para, &path, 0, 0, 0, 1, 1, 2, false)
                .expect("split range"),
        );
        assert!(answer["cellCount"].as_u64().unwrap() > 5, "{name}");
        for (p, before) in above.iter().zip(parents) {
            assert_eq!(
                dims(&doc, para, p),
                before,
                "{name}: a table above keeps its grid"
            );
        }
        survives_double_roundtrip(&doc, para, &path, name);
    }
}

#[test]
fn cell_and_table_properties_reach_the_named_table() {
    for (name, mut doc, para, path, above) in cases() {
        let parents: Vec<_> = above
            .iter()
            .map(|p| {
                format!(
                    "{:?}",
                    table(&doc, para, p)
                        .cells
                        .iter()
                        .map(|c| (c.vertical_align, c.border_fill_id))
                        .collect::<Vec<_>>()
                )
            })
            .collect();
        doc.set_cell_properties_by_path_native(0, para, &path, 1, r#"{"verticalAlign":2}"#)
            .expect("cell properties");
        assert_eq!(
            table(&doc, para, &path).cells[1].vertical_align,
            VerticalAlign::Bottom,
            "{name}"
        );
        let own = json(
            &doc.get_cell_own_properties_by_path_native(0, para, &path, 1)
                .expect("own properties"),
        );
        assert_eq!(own["verticalAlign"].as_u64(), Some(2), "{name}");

        let zone = json(
            &doc.set_cell_zone_properties_by_path_native(
                0,
                para,
                &path,
                0,
                0,
                1,
                1,
                r##"{"fillType":"solid","fillColor":"#ff0000"}"##,
            )
            .expect("zone"),
        );
        assert_eq!(
            table(&doc, para, &path).zones.len(),
            1,
            "{name}: one cell zone"
        );
        let undo = r#"{"zones":[{"startRow":0,"startCol":0,"endRow":1,"endCol":1,"id":null}]}"#;
        assert!(zone["zoneBeforeId"].is_null());
        doc.apply_cell_border_fill_ids_by_path_native(0, para, &path, undo)
            .expect("undo the zone");
        assert!(
            table(&doc, para, &path).zones.is_empty(),
            "{name}: zone undone"
        );

        let props = json(
            &doc.get_table_properties_by_path_native(0, para, &path)
                .expect("get"),
        );
        assert_eq!(props["treatAsChar"].as_bool(), Some(true), "{name}");
        doc.set_table_properties_by_path_native(
            0,
            para,
            &path,
            r#"{"cellSpacing":30,"paddingLeft":200}"#,
        )
        .expect("table properties");
        let t = table(&doc, para, &path);
        assert_eq!((t.cell_spacing, t.padding.left), (30, 200), "{name}");
        let props = json(
            &doc.get_table_properties_by_path_native(0, para, &path)
                .expect("get"),
        );
        assert_eq!(props["cellSpacing"].as_i64(), Some(30), "{name}");

        for (p, before) in above.iter().zip(parents) {
            let now = format!(
                "{:?}",
                table(&doc, para, p)
                    .cells
                    .iter()
                    .map(|c| (c.vertical_align, c.border_fill_id))
                    .collect::<Vec<_>>()
            );
            assert_eq!(now, before, "{name}: a table above keeps its cells' look");
        }
        survives_double_roundtrip(&doc, para, &path, name);
    }
}

#[test]
fn a_one_step_path_is_the_flat_call() {
    let (mut flat, para, tables) = nested(1);
    let (mut by_path, _, _) = nested(1);
    let outer = &tables[0];
    let control = outer[0].0;
    flat.insert_table_row_native(0, para, control, 1, false)
        .unwrap();
    by_path
        .insert_table_row_by_path_native(0, para, outer, 1, false)
        .unwrap();
    flat.merge_table_cells_native(0, para, control, 1, 0, 1, 1)
        .unwrap();
    by_path
        .merge_table_cells_by_path_native(0, para, outer, 1, 0, 1, 1)
        .unwrap();
    flat.set_table_properties_native(0, para, control, r#"{"cellSpacing":10}"#)
        .unwrap();
    by_path
        .set_table_properties_by_path_native(0, para, outer, r#"{"cellSpacing":10}"#)
        .unwrap();
    assert_eq!(
        flat.get_table_properties_native(0, para, control).unwrap(),
        by_path
            .get_table_properties_by_path_native(0, para, outer)
            .unwrap()
    );
    assert_eq!(snapshot(&flat), snapshot(&by_path));
    assert_eq!(
        flat.export_hwp_native().unwrap(),
        by_path.export_hwp_native().unwrap()
    );
}

#[test]
fn table_path_json_last_step_allows_control_only() {
    let (mut doc_short, para, tables) = nested(1);
    let (mut doc_full, _, _) = nested(1);
    let outer = tables[0][0];
    let inner = tables[1][1];
    let short_json = format!(
        r#"[{{"controlIndex":{},"cellIndex":{},"cellParaIndex":{}}},{{"controlIndex":{}}}]"#,
        outer.0, outer.1, outer.2, inner.0
    );
    let full_json = format!(
        r#"[{{"controlIndex":{},"cellIndex":{},"cellParaIndex":{}}},{{"controlIndex":{},"cellIndex":3,"cellParaIndex":0}}]"#,
        outer.0, outer.1, outer.2, inner.0
    );
    let short_path = DocumentCore::parse_table_path(&short_json).expect("short table path");
    let full_path = DocumentCore::parse_table_path(&full_json).expect("full table path");

    doc_short
        .insert_table_row_by_path_native(0, para, &short_path, 0, true)
        .expect("insert via short path");
    doc_full
        .insert_table_row_by_path_native(0, para, &full_path, 0, true)
        .expect("insert via full path");
    assert_eq!(dims(&doc_short, para, &tables[1]), (3, 2, 6));
    assert_eq!(snapshot(&doc_short), snapshot(&doc_full));

    // 바깥 단계의 cellIndex/cellParaIndex 누락이나 빈 문자열은 거절한다.
    let missing_outer = format!(
        r#"[{{"controlIndex":{}}},{{"controlIndex":{}}}]"#,
        outer.0, inner.0
    );
    assert!(DocumentCore::parse_table_path(&missing_outer).is_err());
    assert!(DocumentCore::parse_table_path("").is_err());
    let empty = DocumentCore::parse_table_path("[]").expect("empty json array");
    assert!(doc_short
        .insert_table_row_by_path_native(0, para, &empty, 0, true)
        .is_err());
}

type Call = fn(&mut DocumentCore, usize, &Path) -> Result<String, HwpError>;

/// 2×2 표에서 성공해야 하는 모든 쓰기 호출.
fn writes() -> Vec<(&'static str, Call)> {
    vec![
        ("insert row", |d, p, path| {
            d.insert_table_row_by_path_native(0, p, path, 0, true)
        }),
        ("insert column", |d, p, path| {
            d.insert_table_column_by_path_native(0, p, path, 0, true)
        }),
        ("delete row", |d, p, path| {
            d.delete_table_row_by_path_native(0, p, path, 0)
        }),
        ("delete column", |d, p, path| {
            d.delete_table_column_by_path_native(0, p, path, 0)
        }),
        ("merge", |d, p, path| {
            d.merge_table_cells_by_path_native(0, p, path, 0, 0, 0, 1)
        }),
        ("split", |d, p, path| {
            d.split_table_cell_by_path_native(0, p, path, 0, 0)
        }),
        ("split into", |d, p, path| {
            d.split_table_cell_into_by_path_native(0, p, path, 0, 0, 2, 1, false, false)
        }),
        ("split range", |d, p, path| {
            d.split_table_cells_in_range_by_path_native(0, p, path, 0, 0, 1, 1, 2, 1, false)
        }),
        ("cell properties", |d, p, path| {
            d.set_cell_properties_by_path_native(0, p, path, 0, r#"{"verticalAlign":1}"#)
        }),
        ("zone", |d, p, path| {
            d.set_cell_zone_properties_by_path_native(
                0,
                p,
                path,
                0,
                0,
                1,
                1,
                r#"{"fillType":"none"}"#,
            )
        }),
        ("border fill ids", |d, p, path| {
            d.apply_cell_border_fill_ids_by_path_native(
                0,
                p,
                path,
                r#"{"cells":[{"cellIdx":0,"id":1}]}"#,
            )
        }),
        ("table properties", |d, p, path| {
            d.set_table_properties_by_path_native(0, p, path, r#"{"cellSpacing":5}"#)
        }),
    ]
}

fn refused(doc: &mut DocumentCore, para: usize, path: &Path, why: &str) {
    let before = snapshot(doc);
    for (name, call) in writes() {
        assert!(call(doc, para, path).is_err(), "{why}: {name} is refused");
        assert_eq!(snapshot(doc), before, "{why}: {name} changes nothing");
    }
    assert!(
        doc.get_table_properties_by_path_native(0, para, path)
            .is_err(),
        "{why}: read"
    );
    assert!(
        doc.get_cell_own_properties_by_path_native(0, para, path, 0)
            .is_err(),
        "{why}: read cell"
    );
}

fn refused_writes(doc: &mut DocumentCore, para: usize, path: &Path, why: &str) {
    let before = snapshot(doc);
    for (name, call) in writes() {
        assert!(call(doc, para, path).is_err(), "{why}: {name} is refused");
        assert_eq!(snapshot(doc), before, "{why}: {name} changes nothing");
    }
}

fn put_rectangle(paragraph: &mut Paragraph) -> usize {
    paragraph
        .controls
        .push(Control::Shape(Box::new(ShapeObject::Rectangle(
            RectangleShape::default(),
        ))));
    paragraph.controls.len() - 1
}

#[test]
fn a_wrong_path_changes_nothing() {
    let (mut doc, para, tables) = nested(2);
    let inner = tables[2].clone();
    refused(&mut doc, para, &Vec::new(), "empty path");
    let mut out_of_range = inner.clone();
    out_of_range[1].1 = 9;
    refused(&mut doc, para, &out_of_range, "cell out of range");
    let mut no_paragraph = inner.clone();
    no_paragraph[0].2 = 9;
    refused(&mut doc, para, &no_paragraph, "paragraph out of range");
    let mut no_control = inner.clone();
    no_control[2].0 = 7;
    refused(&mut doc, para, &no_control, "control out of range");
    refused(&mut doc, para + 5, &inner, "body paragraph out of range");

    let rectangle = {
        let outer = &mut doc.document_mut().sections[0].paragraphs[para];
        let host = host_paragraph_mut(outer, &inner[..2]);
        let Control::Table(t) = &mut host.controls[inner[2].0] else {
            panic!("table");
        };
        put_rectangle(&mut t.cells[1].paragraphs[0])
    };
    let mut not_a_table = inner.clone();
    not_a_table[2] = (inner[2].0, 1, 0);
    not_a_table.push((rectangle, 0, 0));
    refused(&mut doc, para, &not_a_table, "not a table");
    let mut through_shape = not_a_table.clone();
    through_shape.push((0, 0, 0));
    refused(
        &mut doc,
        para,
        &through_shape,
        "through a shape without a text box",
    );

    // 표 칸 안의 글상자에 든 표는 거절한다(첫 단계만 글상자 허용).
    let (mut boxed, box_para, box_path) = text_box_table();
    let shape = boxed.document().sections[0].paragraphs[box_para].controls[box_path[0].0].clone();
    let (body_para, body_control) = boxed.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(i, p)| {
            p.controls
                .iter()
                .position(|c| matches!(c, Control::Table(_)))
                .map(|c| (i, c))
        })
        .expect("the body table");
    let Control::Table(body) =
        &mut boxed.document_mut().sections[0].paragraphs[body_para].controls[body_control]
    else {
        unreachable!()
    };
    body.cells[0].paragraphs[0].controls.push(shape);
    let in_cell_box = body.cells[0].paragraphs[0].controls.len() - 1;
    let deeper = vec![
        (body_control, 0, 0),
        (in_cell_box, box_path[0].1, box_path[0].2),
        box_path[1],
    ];
    refused(&mut boxed, body_para, &deeper, "a text box inside a cell");
}

#[test]
fn last_row_column_and_straddling_merge_are_refused() {
    let (mut doc, para, tables) = nested(1);
    let inner = tables[1].clone();
    doc.delete_table_row_by_path_native(0, para, &inner, 0)
        .expect("one row left");
    let before = snapshot(&doc);
    assert!(
        doc.delete_table_row_by_path_native(0, para, &inner, 0)
            .is_err(),
        "last row"
    );
    assert_eq!(snapshot(&doc), before);
    doc.delete_table_column_by_path_native(0, para, &inner, 0)
        .expect("one column left");
    let before = snapshot(&doc);
    assert!(
        doc.delete_table_column_by_path_native(0, para, &inner, 0)
            .is_err(),
        "last column"
    );
    assert_eq!(snapshot(&doc), before);

    let (mut doc, para, tables) = nested(2);
    let inner = tables[2].clone();
    doc.insert_table_row_by_path_native(0, para, &inner, 1, true)
        .unwrap();
    doc.merge_table_cells_by_path_native(0, para, &inner, 0, 0, 1, 0)
        .expect("merge down");
    let before = snapshot(&doc);
    assert!(
        doc.merge_table_cells_by_path_native(0, para, &inner, 1, 0, 2, 0)
            .is_err(),
        "straddle"
    );
    assert_eq!(snapshot(&doc), before);
}

#[test]
fn a_caption_change_is_refused() {
    let (mut doc, para, tables) = nested(1);
    let inner = tables[1].clone();
    let before = snapshot(&doc);
    assert!(doc
        .set_table_properties_by_path_native(0, para, &inner, r#"{"hasCaption":true}"#)
        .is_err());
    assert_eq!(snapshot(&doc), before);
    doc.set_table_properties_by_path_native(
        0,
        para,
        &inner,
        r#"{"hasCaption":false,"cellSpacing":7}"#,
    )
    .expect("no caption change");
    assert_eq!(table(&doc, para, &inner).cell_spacing, 7);
}

#[test]
fn a_table_with_drawn_borders_is_refused() {
    let (mut doc, para, tables) = nested(1);
    let inner = tables[1].clone();
    let mut piece = RectangleShape::default();
    piece.common.cell_border_paint = Some(CellBorderPaint {
        side: CellSide::Left,
        source_id: 1,
        sides: 0,
        cell_pen: None,
    });
    let outer = &mut doc.document_mut().sections[0].paragraphs[para];
    let host = host_paragraph_mut(outer, &inner[..1]);
    let Control::Table(t) = &mut host.controls[inner[1].0] else {
        panic!("table");
    };
    t.cells[0].paragraphs[0]
        .controls
        .push(Control::Shape(Box::new(ShapeObject::Rectangle(piece))));
    refused_writes(&mut doc, para, &inner, "drawn borders");
    // 읽기는 여전히 허용된다.
    doc.get_table_properties_by_path_native(0, para, &inner)
        .expect("read");
}

/// 글자처럼 취급 안쪽 표가 놓인 셀 문단의 저장 줄과 뒤 문단 vpos를 읽는다.
fn host_line(doc: &DocumentCore, para: usize, path: &Path) -> (i64, i64, Option<i32>) {
    let (steps, control) = path.split_at(path.len() - 1);
    let host_idx = steps.last().unwrap().2;
    let paragraphs = {
        let outer = &doc.document().sections[0].paragraphs[para];
        let container = host_paragraph(outer, &steps[..steps.len() - 1]);
        let (c, cell, _) = *steps.last().unwrap();
        match &container.controls[c] {
            Control::Table(t) => &t.cells[cell].paragraphs,
            Control::Shape(s) => &textbox_at(s, cell).paragraphs,
            _ => unreachable!(),
        }
    };
    let p = &paragraphs[host_idx];
    let Control::Table(t) = &p.controls[control[0].0] else {
        panic!("table");
    };
    let band = i64::from(t.common.height)
        + i64::from(t.outer_margin_top)
        + i64::from(t.outer_margin_bottom);
    (
        i64::from(p.line_segs[0].text_height),
        band,
        paragraphs
            .get(host_idx + 1)
            .and_then(|n| n.line_segs.first())
            .map(|s| s.vertical_pos),
    )
}

#[test]
fn a_taller_tac_table_moves_its_cell_line_and_what_follows() {
    for depth in 1..=3 {
        let (doc, para, tables) = nested(depth);
        let mut doc = reopened(&doc.export_hwp_native().unwrap());
        let path = tables[depth].clone();
        {
            let outer = &mut doc.document_mut().sections[0].paragraphs[para];
            let host = host_paragraph_mut(outer, &path[..depth]);
            host.line_segs[0].tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        }
        let (line, band, next) = host_line(&doc, para, &path);
        assert_eq!(line, band, "depth {depth}: the stored line holds the table");
        let next = next.expect("a paragraph after the table in its cell");

        doc.insert_table_row_by_path_native(0, para, &path, 1, true)
            .unwrap();
        let (line, band_after, next_after) = host_line(&doc, para, &path);
        let grown = band_after - band;
        assert!(grown > 0, "depth {depth}: the table grows by the row");
        assert_eq!(
            line, band_after,
            "depth {depth}: the stored line grows with it"
        );
        assert_eq!(
            i64::from(next_after.unwrap()),
            i64::from(next) + grown,
            "depth {depth}: the next paragraph moves"
        );
        let verify = doc.serialize_hwp_with_verify().unwrap();
        assert_eq!(
            verify.page_count_before, verify.page_count_after,
            "depth {depth}"
        );

        doc.delete_table_row_by_path_native(0, para, &path, 2)
            .unwrap();
        let (line, band_back, next_back) = host_line(&doc, para, &path);
        assert_eq!(
            (line, band_back, next_back),
            (band, band, Some(next)),
            "depth {depth}: back"
        );
    }
}

/// 경로 위 표들(바깥 → `tables[last]`)의 높이(sz).
fn path_heights(doc: &DocumentCore, para: usize, tables: &[Path]) -> Vec<i64> {
    tables
        .iter()
        .map(|path| i64::from(table(doc, para, path).common.height))
        .collect()
}

/// 각 표가 놓인 칸 문단의 저장 줄을 한컴이 쓴 줄처럼(구현 표지 없이) 둔다.
fn as_stored_lines(doc: &mut DocumentCore, para: usize, tables: &[Path]) {
    for path in &tables[1..] {
        let outer = &mut doc.document_mut().sections[0].paragraphs[para];
        let host = host_paragraph_mut(outer, &path[..path.len() - 1]);
        for line in &mut host.line_segs {
            line.tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        }
    }
}

/// 문단 기준 위아래 배치 바깥 표 뒤 문단들을 한컴이 쓴 저장 줄처럼 표 아래 끝보다 아래에
/// 둔다(엔진이 새로 만든 문서의 저장 줄은 표 높이를 띄우지 않는다).
fn below_block_table(doc: &mut DocumentCore, para: usize) {
    let paragraphs = &mut doc.document_mut().sections[0].paragraphs;
    let Control::Table(table) = &paragraphs[para].controls[0] else {
        panic!("outer table");
    };
    let bottom = paragraphs[para].line_segs[0].vertical_pos
        + table.common.height as i32
        + i32::from(table.outer_margin_bottom);
    let shift = bottom - paragraphs[para + 1].line_segs[0].vertical_pos;
    for next in &mut paragraphs[para + 1..] {
        for line in &mut next.line_segs {
            line.vertical_pos += shift;
            line.tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
        }
    }
}

fn changes(after: &[i64], before: &[i64]) -> Vec<i64> {
    after.iter().zip(before).map(|(a, b)| a - b).collect()
}

/// #9754 리뷰: 한컴은 구조 편집 뒤 편집한 표와 그 표를 품은 표들의 높이(sz)를 행 내용이
/// 달라진 만큼 바꾼다(가짜 견본 한/글 2022 저장값: 안쪽 줄 지우기 3846→2564, 바깥
/// 9176→7894). 이 견본처럼 안쪽 표가 그 바깥 행의 가장 높은 칸이면 경로 위 모든 표가 같은
/// 양만큼 바뀐다. 한 줄짜리 행을 넣고 지우는 양은 표마다 같아야 하고(행 높이가 고르지
/// 않은 표에서도 비례 추정이 아님), 칸을 두 줄로 나누면 한 행만큼 자라며(표가 줄지 않음),
/// 되돌리면 처음 높이로 돌아온다. 본문 뒤 문단도 같은 양만큼 옮긴다: 바깥 표가 글자처럼
/// 취급이면 표가 놓인 저장 줄과 함께, 문단 기준 위아래 배치 표면 표 아래 저장 줄로.
#[test]
fn structure_edits_resize_every_table_on_the_path() {
    for outer_tac in [true, false] {
        for depth in 1..=3 {
            let name = format!("depth {depth}, outer tac {outer_tac}");
            let (doc, para, tables) = nested_in(depth, outer_tac);
            let mut doc = reopened(&doc.export_hwp_native().unwrap());
            as_stored_lines(&mut doc, para, &tables);
            if !outer_tac {
                below_block_table(&mut doc, para);
            }
            let base = path_heights(&doc, para, &tables);
            let after_para = || -> Box<dyn Fn(&DocumentCore) -> i32> {
                Box::new(move |doc: &DocumentCore| {
                    doc.document().sections[0].paragraphs[para + 1].line_segs[0].vertical_pos
                })
            };
            let after_vpos = after_para()(&doc);
            let inner = tables[depth].clone();

            // 한 줄짜리 행 하나의 높이: 가장 안쪽 표(행 높이가 고름)에 행을 넣어 잰다.
            doc.insert_table_row_by_path_native(0, para, &inner, 1, true)
                .unwrap();
            let grown = changes(&path_heights(&doc, para, &tables), &base);
            let row = grown[depth];
            assert!(row > 0, "{name}: the inner table grows by a row");
            assert_eq!(
                grown,
                vec![row; depth + 1],
                "{name}: every table grows by the row"
            );
            assert_eq!(
                after_para()(&doc),
                after_vpos + row as i32,
                "{name}: the body paragraph after the table moves down"
            );
            doc.delete_table_row_by_path_native(0, para, &inner, 2)
                .unwrap();
            assert_eq!(
                path_heights(&doc, para, &tables),
                base,
                "{name}: delete puts it back"
            );
            assert_eq!(
                after_para()(&doc),
                after_vpos,
                "{name}: and the paragraph after"
            );

            // 행 높이가 고르지 않은 표(첫 행에 안쪽 표): 새 행은 기준 행 높이다.
            for level in 1..depth {
                doc.insert_table_row_by_path_native(0, para, &tables[level], 1, true)
                    .unwrap();
                let grown = changes(&path_heights(&doc, para, &tables), &base);
                let mut want = vec![row; level + 1];
                want.resize(depth + 1, 0);
                assert_eq!(
                    grown, want,
                    "{name}: a row under the short row of table {level}"
                );
                doc.delete_table_row_by_path_native(0, para, &tables[level], 2)
                    .unwrap();
                assert_eq!(
                    path_heights(&doc, para, &tables),
                    base,
                    "{name}: level {level} back"
                );
            }

            // 칸을 두 줄로 나누면 한 행만큼 자란다.
            doc.split_table_cell_into_by_path_native(0, para, &inner, 1, 1, 2, 1, false, false)
                .unwrap();
            assert_eq!(
                changes(&path_heights(&doc, para, &tables), &base),
                vec![row; depth + 1],
                "{name}: split into two rows"
            );

            // 줄을 지우면 줄어든다: 한컴과 같이 바깥 표들도 같은 양만큼.
            let (doc, para, tables) = nested_in(depth, outer_tac);
            let mut doc = reopened(&doc.export_hwp_native().unwrap());
            as_stored_lines(&mut doc, para, &tables);
            if !outer_tac {
                below_block_table(&mut doc, para);
            }
            let after_vpos = after_para()(&doc);
            doc.delete_table_row_by_path_native(0, para, &tables[depth], 0)
                .unwrap();
            assert_eq!(
                changes(&path_heights(&doc, para, &tables), &base),
                vec![-row; depth + 1],
                "{name}: deleting a row shrinks every table on the path"
            );
            assert_eq!(
                after_para()(&doc),
                after_vpos - row as i32,
                "{name}: the body paragraph after the table moves up"
            );
            let verify = doc.serialize_hwp_with_verify().unwrap();
            assert_eq!(verify.page_count_before, verify.page_count_after, "{name}");
        }
    }
}
