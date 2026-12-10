//! 고정형·관계형: 경로판 표 나누기·붙이기(`splitTableByPath`·`mergeTableWithNextByPath`)가
//! 표 안의 표를 한/글 2022 와 같은 표 구조·칸 크기·표 높이(sz)·저장 줄로 나누고 붙이며,
//! 바깥 표·이웃 칸·본문과 반복 저장(HWP·HWPX) 결과를 보존하는지 검사한다.
//! 주석 갱신: 2026-12-10 KST (+09:00). 새 파일.
//! 시각 측정: 비해당 — 조판·렌더러 코드를 바꾸지 않으며 경로판 표 편집 API 와 저장 줄 동기화만
//! 추가한다. 화면 좌표는 고정하지 않는다. 고정형 기대값은 아래 한/글 2022 저장본의 표 구조·
//! 칸 크기·표 높이(sz)·안쪽 표 문단의 저장 줄(lineseg) 값이다.
//! 입력: `tests/fixtures/issue_9146/nested_split_merge.hwpx` — 한/글 2022 를 pyhwpx 자동화로
//! 조작해 만든 합성 견본(본문 BODYA / 바깥 2×2 글자처럼 취급 표 / BODYZ, 바깥 칸마다 안쪽
//! 글자처럼 취급 표). `hancom2022_split_nested.hwpx`·`hancom2022_merge_nested.hwpx`는 같은
//! 견본에서 한/글 2022 자체 동작(TableSplitTable 을 칸 n5 에서, TableMergeTable 을 칸 p0 에서)을
//! 자동화로 실행해 저장한 독립 기대값이다. 작성자 정보(creator·lastsaveby)는 지웠다.
//! 깊이 2·3 중첩 표와 글상자 안 표는 문서 파일 없이 표·글상자 생성 API로 만든다.
//!
//! #9146: 평면 `splitTable`·`mergeTableWithNext`는 본문 표만 가리켜 표 안의 표를 나누거나
//! 붙일 수 없었다. 경로판은 평면 호출의 규칙(첫 행·세로 합친 칸이 가로지르는 행 거절, 사이
//! 빈 문단만 허용, 나눌 때 두 표 사이 빈 문단, 붙일 때 사이 문단 삭제)을 그대로 따른다.
//! 한/글 2022 는 안쪽 표를 나눌 때 두 표 사이에 빈 문단을 두지 않고, 붙일 때 사이·뒤 표
//! 문단을 빈 문단으로 남긴다. 본문 표에서도 같은 차이가 있어 이 검사는 평면 호출과 같은
//! 문단 규칙을 고정하고, 한/글과는 표·칸·표 높이·안쪽 표 문단 저장 줄을 대조한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::border_paint::{CellBorderPaint, CellSide};
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::{RectangleShape, ShapeObject, TextBox};
use rhwp::model::table::Table;
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;

/// 견본 본문에서 바깥 표가 든 문단.
const OUTER_PARA: usize = 1;
/// 바깥 칸 0(CA)의 안쪽 4×2 표 n0..n7 — 나누기 대상.
const SPLIT_CELL: usize = 0;
/// 바깥 칸 1(CB)의 안쪽 2×2 표 p, 빈 문단, 안쪽 2×2 표 q — 붙이기 대상.
const MERGE_CELL: usize = 1;
/// 바깥 칸 2(CC)의 표 r, 글 문단 MID, 표 s — 사이에 내용이 있어 붙이기 거절.
const TEXT_BETWEEN_CELL: usize = 2;
/// 바깥 칸 3(CD)의 3×2 표, 0번 칸이 1번 줄까지 세로로 합쳐짐 — 1번 줄 나누기 거절.
const MERGED_CELL: usize = 3;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/fixtures/issue_9146/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(name: &str) -> DocumentCore {
    DocumentCore::from_bytes(&fixture(name)).expect("open fixture")
}

fn base() -> DocumentCore {
    open("nested_split_merge.hwpx")
}

fn json(s: &str) -> Value {
    serde_json::from_str(s).expect("json answer")
}

/// 바깥 칸 `cell`의 1번 문단에 든 안쪽 표.
fn inner(cell: usize) -> Path {
    vec![(0, cell, 1), (0, 0, 0)]
}

fn outer_table(doc: &DocumentCore) -> &Table {
    match &doc.document().sections[0].paragraphs[OUTER_PARA].controls[0] {
        Control::Table(t) => t,
        _ => panic!("outer table"),
    }
}

fn cell_paragraphs(doc: &DocumentCore, cell: usize) -> &[Paragraph] {
    &outer_table(doc).cells[cell].paragraphs
}

/// 바깥 칸 `cell`의 `para`번 문단에 든 첫 표.
fn table_at(doc: &DocumentCore, cell: usize, para: usize) -> &Table {
    cell_paragraphs(doc, cell)[para]
        .controls
        .iter()
        .find_map(|c| match c {
            Control::Table(t) => Some(t.as_ref()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a table in cell {cell} paragraph {para}"))
}

/// 칸마다 (행, 열, 행 병합, 열 병합, 폭, 높이, 글) — 한/글 저장본과 대조하는 표 구조.
type Grid = Vec<(u16, u16, u16, u16, u32, u32, String)>;

fn grid(t: &Table) -> (u16, u16, u32, u32, Grid) {
    let cells = t
        .cells
        .iter()
        .map(|c| {
            let text: Vec<&str> = c.paragraphs.iter().map(|p| p.text.as_str()).collect();
            (
                c.row,
                c.col,
                c.row_span,
                c.col_span,
                c.width,
                c.height,
                text.join("/"),
            )
        })
        .collect();
    (
        t.row_count,
        t.col_count,
        t.common.width,
        t.common.height,
        cells,
    )
}

/// 표가 든 칸 문단의 첫 저장 줄 (vpos, 줄 높이, 글 높이).
fn first_line(p: &Paragraph) -> (i32, i32, i32) {
    let line = p.line_segs.first().expect("stored line");
    (line.vertical_pos, line.line_height, line.text_height)
}

/// 표 높이 + 바깥 여백 — 글자처럼 취급 표가 차지하는 줄 높이.
fn band(t: &Table) -> i32 {
    t.common.height as i32 + i32::from(t.outer_margin_top) + i32::from(t.outer_margin_bottom)
}

/// 칸 문단들의 vpos가 앞 문단의 마지막 줄(vpos + 줄 높이 + 줄 간격)에서 이어지는지.
fn assert_vpos_chain(paragraphs: &[Paragraph], why: &str) {
    for pair in paragraphs.windows(2) {
        let last = pair[0].line_segs.last().expect("stored line");
        let next = pair[1].line_segs.first().expect("stored line");
        assert_eq!(
            next.vertical_pos,
            last.vertical_pos + last.line_height + last.line_spacing,
            "{why}: '{}' follows '{}'",
            pair[1].text,
            pair[0].text
        );
    }
}

fn snapshot(doc: &DocumentCore) -> String {
    format!("{:?}", doc.document().sections)
}

fn outer_cells_but(doc: &DocumentCore, except: usize) -> Vec<String> {
    outer_table(doc)
        .cells
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != except)
        .map(|(_, c)| format!("{c:?}"))
        .collect()
}

fn body_text(doc: &DocumentCore) -> Vec<String> {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .map(|p| p.text.clone())
        .collect()
}

fn body_vpos(doc: &DocumentCore, para: usize) -> i32 {
    doc.document().sections[0].paragraphs[para].line_segs[0].vertical_pos
}

#[test]
fn split_matches_hancom_2022() {
    let before = base();
    let mut doc = base();
    let answer = json(
        &doc.split_table_by_path_native(0, OUTER_PARA, &inner(SPLIT_CELL), 2)
            .expect("split"),
    );
    assert_eq!(answer["frontRows"], 2);
    assert_eq!(answer["backCellParaIdx"], 3);
    let hancom = open("hancom2022_split_nested.hwpx");

    // 앞 표 = 한/글 1번 문단 표, 뒤 표 = 한/글 2번 문단 표(한/글은 사이 빈 문단이 없다).
    let front = table_at(&doc, SPLIT_CELL, 1);
    let back = table_at(&doc, SPLIT_CELL, 3);
    assert_eq!(grid(front), grid(table_at(&hancom, SPLIT_CELL, 1)), "front");
    assert_eq!(grid(back), grid(table_at(&hancom, SPLIT_CELL, 2)), "back");
    assert_eq!(front.common.height, 2564, "front sz (한/글 2022)");
    assert_eq!(back.common.height, 2564, "back sz (한/글 2022)");

    // 안쪽 표 문단의 저장 줄: 줄 높이·글 높이는 한/글과 같고 표 높이를 담는다.
    let ours = cell_paragraphs(&doc, SPLIT_CELL);
    let theirs = cell_paragraphs(&hancom, SPLIT_CELL);
    assert_eq!(first_line(&ours[1]), first_line(&theirs[1]), "front line");
    assert_eq!(first_line(&ours[1]), (1600, 3130, 3130));
    assert_eq!(
        first_line(&ours[3]).1,
        first_line(&theirs[2]).1,
        "back line"
    );
    assert_eq!(first_line(&ours[1]).1, band(front));
    assert_eq!(first_line(&ours[3]).1, band(back));

    // 평면 호출 규칙: 두 표 사이에 빈 문단 하나, 칸의 나머지 문단은 그대로 뒤에.
    let texts: Vec<&str> = ours.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, ["CA", "", "", "", ""], "cell paragraphs");
    assert!(
        ours[2].controls.is_empty(),
        "the paragraph between is empty"
    );
    assert_vpos_chain(ours, "split cell");

    // 바깥 표 높이는 한/글과 같고, 다른 바깥 칸과 본문은 그대로다.
    assert_eq!(
        outer_table(&doc).common.height,
        outer_table(&hancom).common.height,
        "outer sz (한/글 2022)"
    );
    assert_eq!(
        outer_cells_but(&doc, SPLIT_CELL),
        outer_cells_but(&before, SPLIT_CELL),
        "other outer cells"
    );
    assert_eq!(body_text(&doc), body_text(&before), "body paragraphs");
    assert_eq!(body_vpos(&doc, 2), body_vpos(&before, 2), "BODYZ stays");
    assert_eq!(
        body_vpos(&doc, 2),
        body_vpos(&hancom, 2),
        "BODYZ (한/글 2022)"
    );
}

#[test]
fn merge_matches_hancom_2022() {
    let before = base();
    let mut doc = base();
    let answer = json(
        &doc.merge_table_with_next_by_path_native(0, OUTER_PARA, &inner(MERGE_CELL))
            .expect("merge"),
    );
    assert_eq!(answer["rowCount"], 4);
    let hancom = open("hancom2022_merge_nested.hwpx");

    let merged = table_at(&doc, MERGE_CELL, 1);
    assert_eq!(
        grid(merged),
        grid(table_at(&hancom, MERGE_CELL, 1)),
        "merged"
    );
    assert_eq!(merged.common.height, 5128, "merged sz (한/글 2022)");
    let ours = cell_paragraphs(&doc, MERGE_CELL);
    let theirs = cell_paragraphs(&hancom, MERGE_CELL);
    assert_eq!(first_line(&ours[1]), first_line(&theirs[1]), "merged line");
    assert_eq!(first_line(&ours[1]), (1600, 5694, 5694));
    assert_eq!(first_line(&ours[1]).1, band(merged));

    // 평면 호출 규칙: 사이 빈 문단과 뒤 표 문단은 지운다(한/글은 빈 문단 셋을 남긴다).
    let texts: Vec<&str> = ours.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, ["CB", "", ""], "cell paragraphs");
    assert_eq!(
        cell_paragraphs(&hancom, MERGE_CELL).len(),
        5,
        "한/글 2022 keeps the paragraphs"
    );
    assert_vpos_chain(ours, "merge cell");

    // 다른 바깥 칸은 그대로, 바깥 표는 줄어든 칸 내용만큼 낮아지고 BODYZ가 따라 올라온다.
    assert_eq!(
        outer_cells_but(&doc, MERGE_CELL),
        outer_cells_but(&before, MERGE_CELL),
        "other outer cells"
    );
    assert_eq!(body_text(&doc), body_text(&before), "body paragraphs");
    let shrink = outer_table(&before).common.height as i32 - outer_table(&doc).common.height as i32;
    assert!(shrink > 0, "the outer table shrinks with its cell");
    assert_eq!(
        body_vpos(&doc, 2),
        body_vpos(&before, 2) - shrink,
        "BODYZ follows the outer table"
    );
    let outer_line = &doc.document().sections[0].paragraphs[OUTER_PARA].line_segs[0];
    assert_eq!(
        outer_line.line_height,
        band(outer_table(&doc)),
        "outer line"
    );
}

#[test]
fn a_one_step_path_is_the_flat_call() {
    // 본문 바깥 표(2×2)를 1번 줄에서 나누고 다시 붙인다: 경로판과 평면 호출의 결과가 같다.
    let mut by_path = base();
    let mut flat = base();
    let a = by_path
        .split_table_by_path_native(0, OUTER_PARA, &vec![(0, 0, 0)], 1)
        .expect("split by path");
    let b = flat
        .split_table_native(0, OUTER_PARA, 0, 1)
        .expect("flat split");
    assert_eq!(a, b, "split answer");
    assert_eq!(snapshot(&by_path), snapshot(&flat), "split document");

    let a = by_path
        .merge_table_with_next_by_path_native(0, OUTER_PARA, &vec![(0, 0, 0)])
        .expect("merge by path");
    let b = flat
        .merge_table_with_next_native(0, OUTER_PARA, 0)
        .expect("flat merge");
    assert_eq!(a, b, "merge answer");
    assert_eq!(snapshot(&by_path), snapshot(&flat), "merge document");
}

fn put_drawn_border(doc: &mut DocumentCore, cell: usize, para: usize) {
    let mut piece = RectangleShape::default();
    piece.common.cell_border_paint = Some(CellBorderPaint {
        side: CellSide::Left,
        source_id: 1,
        sides: 0,
        cell_pen: None,
    });
    let Control::Table(outer) =
        &mut doc.document_mut().sections[0].paragraphs[OUTER_PARA].controls[0]
    else {
        panic!("outer table");
    };
    let Control::Table(t) = &mut outer.cells[cell].paragraphs[para].controls[0] else {
        panic!("inner table");
    };
    t.cells[0].paragraphs[0]
        .controls
        .push(Control::Shape(Box::new(ShapeObject::Rectangle(piece))));
}

fn split_refused(doc: &mut DocumentCore, path: &Path, row: u16, why: &str) {
    let before = snapshot(doc);
    assert!(
        doc.split_table_by_path_native(0, OUTER_PARA, path, row)
            .is_err(),
        "{why}: split is refused"
    );
    assert_eq!(snapshot(doc), before, "{why}: split changes nothing");
}

fn merge_refused(doc: &mut DocumentCore, path: &Path, why: &str) {
    let before = snapshot(doc);
    assert!(
        doc.merge_table_with_next_by_path_native(0, OUTER_PARA, path)
            .is_err(),
        "{why}: merge is refused"
    );
    assert_eq!(snapshot(doc), before, "{why}: merge changes nothing");
}

#[test]
fn refused_edits_change_nothing() {
    let mut doc = base();
    // 한/글 2022 도 거절하는 경우(첫 줄, 세로 합친 칸이 가로지르는 줄, 사이에 글, 다음 표 없음).
    split_refused(&mut doc, &inner(SPLIT_CELL), 0, "first row");
    split_refused(&mut doc, &inner(SPLIT_CELL), 4, "past the last row");
    split_refused(&mut doc, &inner(MERGED_CELL), 1, "straddling merge");
    merge_refused(&mut doc, &inner(TEXT_BETWEEN_CELL), "text between");
    merge_refused(&mut doc, &inner(SPLIT_CELL), "no next table");
    merge_refused(&mut doc, &inner(MERGED_CELL), "no next table");

    // 잘못된 경로.
    let wrong: [(&str, Path); 6] = [
        ("empty path", vec![]),
        ("no such control", vec![(0, SPLIT_CELL, 1), (3, 0, 0)]),
        ("no such cell", vec![(0, 9, 1), (0, 0, 0)]),
        (
            "no such cell paragraph",
            vec![(0, SPLIT_CELL, 9), (0, 0, 0)],
        ),
        (
            "a paragraph without a table",
            vec![(0, SPLIT_CELL, 0), (0, 0, 0)],
        ),
        ("no such outer control", vec![(5, SPLIT_CELL, 1), (0, 0, 0)]),
    ];
    for (why, path) in &wrong {
        split_refused(&mut doc, path, 1, why);
        merge_refused(&mut doc, path, why);
    }
}

#[test]
fn tables_with_drawn_borders_are_refused() {
    // 앞 표에 개체로 그린 테두리 → 나누기·붙이기 거절.
    let mut doc = base();
    put_drawn_border(&mut doc, SPLIT_CELL, 1);
    split_refused(&mut doc, &inner(SPLIT_CELL), 2, "drawn borders (split)");
    let mut doc = base();
    put_drawn_border(&mut doc, MERGE_CELL, 1);
    merge_refused(&mut doc, &inner(MERGE_CELL), "drawn borders (front)");
    // 뒤 표에만 있어도 붙이기 거절.
    let mut doc = base();
    put_drawn_border(&mut doc, MERGE_CELL, 3);
    merge_refused(&mut doc, &inner(MERGE_CELL), "drawn borders (back)");
}

fn reopened(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("reopen")
}

/// 편집한 칸의 안쪽 표 구조·저장 줄과 바깥 표·쪽 수.
fn edited_state(
    doc: &DocumentCore,
    cell: usize,
) -> (
    Vec<(usize, (u16, u16, u32, u32, Grid))>,
    Vec<(i32, i32, i32)>,
    u32,
    u32,
) {
    let paragraphs = cell_paragraphs(doc, cell);
    let tables = paragraphs
        .iter()
        .enumerate()
        .filter(|(_, p)| p.controls.iter().any(|c| matches!(c, Control::Table(_))))
        .map(|(i, _)| (i, grid(table_at(doc, cell, i))))
        .collect();
    let lines = paragraphs.iter().map(first_line).collect();
    (
        tables,
        lines,
        outer_table(doc).common.height,
        doc.page_count(),
    )
}

/// HWP·HWPX 각각에서 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기를 확인한다.
fn survives_double_roundtrip(doc: &DocumentCore, cell: usize, name: &str) {
    let want = edited_state(doc, cell);
    let verify = doc.serialize_hwp_with_verify().expect("hwp verify");
    assert_eq!(
        verify.page_count_before, verify.page_count_after,
        "{name}: .hwp reopens with the edited page count"
    );
    let hwp1 = reopened(&doc.export_hwp_native().expect("hwp1"));
    assert_eq!(edited_state(&hwp1, cell), want, "{name}: hwp1");
    let hwp2 = reopened(&hwp1.export_hwp_native().expect("hwp2"));
    assert_eq!(edited_state(&hwp2, cell), want, "{name}: hwp2");
    let hwpx1 = reopened(&doc.export_hwpx_native().expect("hwpx1"));
    assert_eq!(edited_state(&hwpx1, cell), want, "{name}: hwpx1");
    let hwpx2 = reopened(&hwpx1.export_hwpx_native().expect("hwpx2"));
    assert_eq!(edited_state(&hwpx2, cell), want, "{name}: hwpx2");
}

#[test]
fn split_and_merge_survive_repeated_saves() {
    let mut doc = base();
    doc.split_table_by_path_native(0, OUTER_PARA, &inner(SPLIT_CELL), 2)
        .expect("split");
    survives_double_roundtrip(&doc, SPLIT_CELL, "split");

    let mut doc = base();
    doc.merge_table_with_next_by_path_native(0, OUTER_PARA, &inner(MERGE_CELL))
        .expect("merge");
    survives_double_roundtrip(&doc, MERGE_CELL, "merge");
}

/// 문서 파일 없이 만든 중첩 표: 본문 2×2 글자처럼 취급 표의 첫 칸에 `depth`겹 4×2 표.
/// 반환한 경로 목록의 마지막이 가장 안쪽 표다.
fn nested(depth: usize) -> (DocumentCore, usize, Vec<Path>) {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().expect("blank");
    doc.insert_text_native(0, 0, 0, "before").expect("type");
    doc.split_paragraph_native(0, 0, 6, None).expect("split");
    doc.split_paragraph_native(0, 1, 0, None).expect("split");
    doc.insert_text_native(0, 2, 0, "after").expect("type");
    let made = json(
        &doc.create_table_ex_native(0, 1, 0, 2, 2, true, None, None)
            .expect("outer table"),
    );
    let para = made["paraIdx"].as_u64().expect("para") as usize;
    let control = made["controlIdx"].as_u64().expect("control") as usize;
    let mut tables: Vec<Path> = vec![vec![(control, 0, 0)]];
    for _ in 0..depth {
        let mut cell = tables.last().expect("table").clone();
        let last = cell.last_mut().expect("step");
        *last = (last.0, 0, 0);
        let answer = json(
            &doc.create_table_in_cell_by_path_native(0, para, &cell, 0, 4, 2, None, None, true)
                .expect("nested table"),
        );
        let path = answer["cellPath"]
            .as_array()
            .expect("cellPath")
            .iter()
            .map(|e| {
                let n = |k: &str| e[k].as_u64().expect("path number") as usize;
                (n("controlIndex"), n("cellIndex"), n("cellParaIndex"))
            })
            .collect();
        tables.push(path);
    }
    (doc, para, tables)
}

fn path_table<'a>(doc: &'a DocumentCore, para: usize, path: &Path) -> &'a Table {
    let mut paragraph = &doc.document().sections[0].paragraphs[para];
    for &(control, cell, cell_para) in &path[..path.len() - 1] {
        let Control::Table(t) = &paragraph.controls[control] else {
            panic!("table step");
        };
        paragraph = &t.cells[cell].paragraphs[cell_para];
    }
    match &paragraph.controls[path.last().unwrap().0] {
        Control::Table(t) => t,
        _ => panic!("not a table"),
    }
}

fn heights(doc: &DocumentCore, para: usize, tables: &[Path]) -> Vec<u32> {
    tables
        .iter()
        .map(|p| path_table(doc, para, p).common.height)
        .collect()
}

#[test]
fn deeper_tables_split_and_merge_back() {
    for depth in 2..=3 {
        let (mut doc, para, tables) = nested(depth);
        let target = tables[depth].clone();
        let before = heights(&doc, para, &tables);
        let outer_before = format!(
            "{:?}",
            path_table(&doc, para, &tables[0]).cells[1..].to_vec()
        );

        let answer = json(
            &doc.split_table_by_path_native(0, para, &target, 2)
                .unwrap_or_else(|e| panic!("depth {depth}: split {e:?}")),
        );
        let back_para = answer["backCellParaIdx"].as_u64().unwrap() as usize;
        let mut back = target.clone();
        let host = back.len() - 2;
        back[host].2 = back_para;
        let front = path_table(&doc, para, &target);
        let back_table = path_table(&doc, para, &back);
        assert_eq!(
            (front.row_count, front.cells.len()),
            (2, 4),
            "depth {depth}: front"
        );
        assert_eq!(
            (back_table.row_count, back_table.cells.len()),
            (2, 4),
            "depth {depth}: back"
        );
        // 두 표를 품은 칸의 표는 높아지고, 그 바깥 표들은 낮아지지 않는다(본문 바깥 표는
        // 처음 만든 행 높이가 커서 안쪽 표가 늘어도 그 행 안에 들 수 있다).
        let split = heights(&doc, para, &tables[..depth]);
        assert!(
            split[depth - 1] > before[depth - 1],
            "depth {depth}: the table holding both grows {split:?} {before:?}"
        );
        for (level, (after, was)) in split.iter().zip(&before).enumerate() {
            assert!(
                after >= was,
                "depth {depth}: table {level} {split:?} {before:?}"
            );
        }
        assert_eq!(
            format!(
                "{:?}",
                path_table(&doc, para, &tables[0]).cells[1..].to_vec()
            ),
            outer_before,
            "depth {depth}: other outer cells"
        );
        survives_nested_roundtrip(&doc, para, &[target.clone(), back.clone()], depth);

        doc.merge_table_with_next_by_path_native(0, para, &target)
            .unwrap_or_else(|e| panic!("depth {depth}: merge {e:?}"));
        let merged = path_table(&doc, para, &target);
        assert_eq!(
            (merged.row_count, merged.cells.len()),
            (4, 8),
            "depth {depth}: merged"
        );
        assert_eq!(
            heights(&doc, para, &tables),
            before,
            "depth {depth}: heights return"
        );
    }
}

fn survives_nested_roundtrip(doc: &DocumentCore, para: usize, paths: &[Path], depth: usize) {
    let state = |d: &DocumentCore| -> Vec<(u16, u16, u32, u32, Grid)> {
        paths.iter().map(|p| grid(path_table(d, para, p))).collect()
    };
    let want = state(doc);
    for (kind, bytes) in [
        ("hwp", doc.export_hwp_native().expect("hwp")),
        ("hwpx", doc.export_hwpx_native().expect("hwpx")),
    ] {
        let once = reopened(&bytes);
        assert_eq!(state(&once), want, "depth {depth}: {kind}1");
        let again = if kind == "hwp" {
            once.export_hwp_native()
        } else {
            once.export_hwpx_native()
        };
        let twice = reopened(&again.expect("re-save"));
        assert_eq!(state(&twice), want, "depth {depth}: {kind}2");
        assert_eq!(
            twice.page_count(),
            doc.page_count(),
            "depth {depth}: {kind} pages"
        );
    }
}

fn textbox_at(shape: &ShapeObject) -> &TextBox {
    shape
        .textbox_shape_at(0)
        .and_then(|s| s.drawing())
        .and_then(|d| d.text_box.as_ref())
        .expect("text box")
}

/// 본문 글상자 안에 2×2 표를 붙여 넣는다(편집기와 같은 경로). 반환: 글상자 문단, 표 경로.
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
    let Control::Shape(shape) =
        &doc.document().sections[0].paragraphs[para].controls[shape_control]
    else {
        panic!("text box");
    };
    let table_control = textbox_at(shape).paragraphs[box_para]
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

fn box_tables(doc: &DocumentCore, para: usize, shape_control: usize) -> Vec<(u16, usize)> {
    let Control::Shape(shape) =
        &doc.document().sections[0].paragraphs[para].controls[shape_control]
    else {
        panic!("text box");
    };
    textbox_at(shape)
        .paragraphs
        .iter()
        .flat_map(|p| p.controls.iter())
        .filter_map(|c| match c {
            Control::Table(t) => Some((t.row_count, t.cells.len())),
            _ => None,
        })
        .collect()
}

#[test]
fn a_table_in_a_text_box_splits_and_merges_back() {
    let (mut doc, para, path) = text_box_table();
    let shape_control = path[0].0;
    let body_before = format!("{:?}", doc.document().sections[0].paragraphs[1]);
    assert_eq!(box_tables(&doc, para, shape_control), [(2, 4)]);
    let answer = json(
        &doc.split_table_by_path_native(0, para, &path, 1)
            .expect("split in the text box"),
    );
    assert_eq!(
        answer["backCellParaIdx"].as_u64(),
        Some(path[0].2 as u64 + 2)
    );
    assert_eq!(box_tables(&doc, para, shape_control), [(1, 2), (1, 2)]);
    doc.merge_table_with_next_by_path_native(0, para, &path)
        .expect("merge in the text box");
    assert_eq!(box_tables(&doc, para, shape_control), [(2, 4)]);
    assert_eq!(
        format!("{:?}", doc.document().sections[0].paragraphs[1]),
        body_before,
        "the body table stays"
    );
}
