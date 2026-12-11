//! 고정형·관계형: 칸 경계 옮기기(`moveTableCellEdge[ByPath]`)가 한/글 2022 의 셀 블록 +
//! Shift+방향키(고른 칸만 크기 바꾸기, 표 크기 그대로)와 같은 표 격자·칸 크기를 만들고, 거절·무변화,
//! 되돌리기(스냅숏), 반복 저장(HWP·HWPX) 뒤에도 그 결과를 보존하는지 검사한다.
//! 주석 갱신: 2026-12-11 19:41 KST (+09:00). 직전 파일 변경은 `18928f2b8a`의 2026-12-11 15:08:25 KST다.
//! 2026-12-11 시각 측정: 한컴 2020 Print 대비 96dpi, 색상 경계 보정 전 2px raw 실루엣.
//! `edge_merged.hwpx` 원본과 경계 이동 후 HWP·HWPX 두 번째 저장본은 각각 1쪽이다.
//! 세 표본 모두 Native·fresh WASM 1쪽 100.00%이고 다른 검증 표본까지 포함한 최저값도
//! Native 8쪽 100.00%, fresh WASM 10쪽 100.00%다. 화면 좌표는 고정하지 않는다.
//! 독립 기준 PDF는 `pdf/issue9146/mcp-11.0.0.9172/`, 측정 근거는
//! `mydocs/pr/assets/pr10205/merged-page-metrics.tsv`에 있다.
//! 고정형 기대값은 아래 한/글 2022 저장본의 표 격자(행·열 수, 칸마다 행·열·합침·너비·높이·글)와
//! 표 크기다.
//! 입력: `tests/fixtures/issue_9146/edge_{t3x3,merged,nested,long,tac}.hwpx` — 한/글 2022 를
//! pyhwpx 자동화로 조작해 만든 합성 견본(가짜 글). `edge_form.hwpx` 는 제목·본문 칸이 있는 서식
//! 모양 합성 견본에서 칸 안 글자를 모두 지운(빈 문단만 남긴) 판을 한/글 2022 로 다시 저장한 것이다.
//! `edge_hancom2022_<견본>_<칸>_<동작>.hwpx` 는
//! 같은 견본의 그 칸에서 한/글 자체 키 동작을 실행해 저장한 독립 기대값이다. 동작 이름:
//! `f5_s_l`·`f5_s_r`·`f5_s_u` = F5(셀 블록) 뒤 Shift+←·→·↑, `f5x2r_s_r` = F5 두 번, →, Shift+→
//! (블록을 옆 칸까지 넓힌 뒤 현재 칸 경계 옮기기). 한 번에 283HU(1mm) 움직인다. 작성자
//! 정보(creator·lastsaveby)는 지웠다.
//!
//! 한/글과 같은 점: 블록 밖 행(열)의 경계는 제자리에 두고 격자를 나눈다. 경계에 닿은 합친
//! 칸은 함께 움직인다. 높이는 화면에 그린 행 높이로 칸 좌표를 잡고, 줄어드는 칸이 내용
//! 높이에 닿으면 그 높이까지만 옮긴다. 마지막 열·행, 내용 높이에 이미 닿은 칸은 아무것도
//! 바꾸지 않는다.
//!
//! 합친 칸 표의 B2 아래 경계를 올리면 경계 아래 두 칸이 함께 늘어나고, 선택 바깥의 괘선도
//! 같은 높이에서 이어진다. 저장 격자와 셀 크기를 한/글 2022 저장본과 비교한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::{CellSizeAxis, Table};
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;

const STEP: i32 = 283;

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

fn base(sample: &str) -> DocumentCore {
    open(&format!("edge_{sample}.hwpx"))
}

fn hancom(sample: &str, start: &str, op: &str) -> DocumentCore {
    open(&format!("edge_hancom2022_{sample}_{start}_{op}.hwpx"))
}

fn reopened(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("reopen")
}

type Export = fn(&DocumentCore) -> Vec<u8>;

/// 저장 형식: (이름, 저장 함수).
const FORMATS: [(&str, Export); 2] = [
    ("hwp", |d| d.export_hwp_native().expect("export hwp")),
    ("hwpx", |d| d.export_hwpx_native().expect("export hwpx")),
];

fn json(s: &str) -> Value {
    serde_json::from_str(s).expect("json answer")
}

/// 본문 첫 표: (문단, 컨트롤, 표).
fn body_table(doc: &DocumentCore) -> (usize, usize, &Table) {
    for (para, p) in doc.document().sections[0].paragraphs.iter().enumerate() {
        for (control, c) in p.controls.iter().enumerate() {
            if let Control::Table(t) = c {
                return (para, control, t);
            }
        }
    }
    panic!("본문 표가 없습니다")
}

/// 본문 표 첫 칸 안의 표: (경로, 표).
fn inner_table(doc: &DocumentCore) -> (Path, &Table) {
    let (_, control, outer) = body_table(doc);
    for (para, p) in outer.cells[0].paragraphs.iter().enumerate() {
        for (inner, c) in p.controls.iter().enumerate() {
            if let Control::Table(t) = c {
                return (vec![(control, 0, para), (inner, 0, 0)], t);
            }
        }
    }
    panic!("안쪽 표가 없습니다")
}

/// 표 격자와 칸: (행 수, 열 수, 표 너비, 표 높이, [(행, 열, 행 합침, 열 합침, 너비, 높이, 글)]).
type Grid = (
    u16,
    u16,
    u32,
    u32,
    Vec<(u16, u16, u16, u16, u32, u32, String)>,
);

fn grid(t: &Table) -> Grid {
    let mut cells: Vec<_> = t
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
                text.join("|"),
            )
        })
        .collect();
    cells.sort();
    (
        t.row_count,
        t.col_count,
        t.common.width,
        t.common.height,
        cells,
    )
}

/// 한 칸 주소로 칸 번호를 찾는다.
fn cell_at(t: &Table, row: u16, col: u16) -> usize {
    t.cells
        .iter()
        .position(|c| c.row == row && c.col == col)
        .unwrap_or_else(|| panic!("칸 ({row},{col})이 없습니다"))
}

/// 한/글 동작 하나: 견본·시작 칸·동작 이름, 표 깊이(안쪽 표면 참), 현재 칸, 블록 범위, 방향, 양.
struct Case {
    sample: &'static str,
    start: &'static str,
    op: &'static str,
    inner: bool,
    cell: (u16, u16),
    block: (u16, u16),
    axis: CellSizeAxis,
    delta: i32,
}

const fn case(
    sample: &'static str,
    start: &'static str,
    op: &'static str,
    cell: (u16, u16),
    block: (u16, u16),
    axis: CellSizeAxis,
    delta: i32,
) -> Case {
    Case {
        sample,
        start,
        op,
        inner: false,
        cell,
        block,
        axis,
        delta,
    }
}

const W: CellSizeAxis = CellSizeAxis::Width;
const H: CellSizeAxis = CellSizeAxis::Height;

/// 한/글 2022 가 표 격자를 바꾼 동작들. F5 두 번 뒤 → 는 블록을 옆 칸으로 넓히고(행 끝이면 다음
/// 행 첫 칸) 현재 칸이 그 칸이 된다.
fn changed_cases() -> Vec<Case> {
    let mut cases = vec![
        case("t3x3", "first", "f5_s_l", (0, 0), (0, 0), W, -STEP),
        case("t3x3", "first", "f5_s_r", (0, 0), (0, 0), W, STEP),
        case("t3x3", "first", "f5x2r_s_r", (0, 1), (0, 0), W, STEP),
        case("t3x3", "mid", "f5_s_l", (1, 1), (1, 1), W, -STEP),
        case("t3x3", "mid", "f5_s_r", (1, 1), (1, 1), W, STEP),
        // 합친 칸 표: A1 은 두 열을 합친 칸.
        case("merged", "merged_h", "f5_s_l", (0, 0), (0, 0), W, -STEP),
        case("merged", "merged_h", "f5_s_r", (0, 0), (0, 0), W, STEP),
        // B2(두 행·두 열 합침)에서 F5 두 번 → = A3(두 행 합침)까지, 블록 행 1~3.
        case("merged", "merged_big", "f5x2r_s_r", (2, 0), (1, 3), W, STEP),
        // 바깥 표 B1(안쪽 표가 든 행) 아래 경계를 위로.
        case("nested", "outer", "f5_s_u", (0, 1), (1, 1), H, -STEP),
        // 바깥 표 B1 에서 F5 두 번 → = A2, 블록 행 0~1.
        case("nested", "outer", "f5x2r_s_r", (1, 0), (0, 1), W, STEP),
        // 여러 쪽에 걸친 70행 표.
        case("long", "first", "f5_s_l", (0, 0), (0, 0), W, -STEP),
        case("long", "first", "f5_s_r", (0, 0), (0, 0), W, STEP),
        case("long", "first", "f5x2r_s_r", (0, 1), (0, 0), W, STEP),
        case("long", "mid", "f5_s_l", (40, 1), (40, 40), W, -STEP),
        case("long", "mid", "f5_s_r", (40, 1), (40, 40), W, STEP),
        // 글자처럼 취급 표.
        case("tac", "first", "f5_s_l", (0, 0), (0, 0), W, -STEP),
        case("tac", "first", "f5_s_r", (0, 0), (0, 0), W, STEP),
        case("tac", "first", "f5x2r_s_r", (0, 1), (0, 0), W, STEP),
        // 서식 모양 표: A3 는 두 열을 합친 본문 칸. A3 에서 F5 두 번 → = A4, 블록 행 2~3.
        // A3 는 A4·B4 사이 경계에 닿지 않아 그대로이고 아래 행만 열이 나뉜다.
        case("form", "body", "f5x2r_s_r", (3, 0), (2, 3), W, STEP),
    ];
    for (op, delta) in [("f5_s_l", -STEP), ("f5_s_r", STEP)] {
        cases.push(Case {
            inner: true,
            ..case("nested", "inner_mid", op, (1, 1), (1, 1), W, delta)
        });
    }
    cases
}

/// 고친 표(안쪽 표 동작이면 안쪽 표)를 경로로 옮긴다.
fn apply(doc: &mut DocumentCore, c: &Case) -> Value {
    let (para, control, outer) = body_table(doc);
    let (path, table): (Path, &Table) = if c.inner {
        inner_table(doc)
    } else {
        (vec![(control, 0, 0)], outer)
    };
    let cell = cell_at(table, c.cell.0, c.cell.1);
    json(
        &doc.move_table_cell_edge_by_path_native(0, para, &path, cell, c.block, c.axis, c.delta)
            .unwrap_or_else(|e| panic!("{} {} {}: {e:?}", c.sample, c.start, c.op)),
    )
}

/// 저장본의 본문 표와 (있으면) 안쪽 표 격자.
fn grids(doc: &DocumentCore) -> Vec<Grid> {
    let mut out = vec![grid(body_table(doc).2)];
    let (_, _, outer) = body_table(doc);
    let has_inner = outer.cells[0]
        .paragraphs
        .iter()
        .any(|p| p.controls.iter().any(|c| matches!(c, Control::Table(_))));
    if has_inner {
        out.push(grid(inner_table(doc).1));
    }
    out
}

/// 여러 쪽에 걸친 70행 표는 표 높이(sz)를 빼고 대조한다. 한/글은 62818HU 를 그대로 두지만,
/// rhwp 는 칸 글을 다시 배치한 표를 저장할 때 표 높이를 잰 행 높이 합(70 × 1282HU)으로 적는다
/// (`grown_table_heights`, 이 명령 밖의 기존 저장 규칙 — `resizeTableCells` 로 같은 칸 너비를
/// 바꿔도 같다). 칸 격자·크기는 모두 대조한다.
fn comparable(c: &Case, mut grids: Vec<Grid>) -> Vec<Grid> {
    if c.sample == "long" {
        for g in &mut grids {
            g.3 = 0;
        }
    }
    grids
}

fn assert_matches_hancom(doc: &DocumentCore, c: &Case, why: &str) {
    let expected = hancom(c.sample, c.start, c.op);
    assert_eq!(
        comparable(c, grids(doc)),
        comparable(c, grids(&expected)),
        "{why}: {} {} {}",
        c.sample,
        c.start,
        c.op
    );
}

#[test]
fn moved_edges_match_hancom_2022() {
    for c in changed_cases() {
        let mut doc = base(c.sample);
        let r = apply(&mut doc, &c);
        assert_eq!(r["changed"], true, "{} {} {}: {r}", c.sample, c.start, c.op);
        let saved = reopened(&doc.export_hwpx_native().expect("export hwpx"));
        assert_matches_hancom(&saved, &c, "hwpx");
    }
}

#[test]
fn the_cell_map_follows_reordered_cells() {
    // 바깥 표 B1 아래 경계를 올리면 A2 가 셋째 행으로 내려가 칸 순서가 바뀐다.
    let c = case("nested", "outer", "f5_s_u", (0, 1), (1, 1), H, -STEP);
    let mut doc = base(c.sample);
    let before: Vec<String> = body_table(&doc)
        .2
        .cells
        .iter()
        .map(|cell| cell.paragraphs[0].text.clone())
        .collect();
    let r = apply(&mut doc, &c);
    assert_eq!(
        (r["rowCount"].as_u64(), r["colCount"].as_u64()),
        (Some(3), Some(2)),
        "{r}"
    );
    let map: Vec<usize> = r["cellMap"]
        .as_array()
        .expect("cellMap")
        .iter()
        .map(|v| v.as_u64().expect("index") as usize)
        .collect();
    assert_ne!(map, (0..map.len()).collect::<Vec<_>>(), "칸 순서가 바뀐다");
    let after = &body_table(&doc).2.cells;
    for (old, &new) in map.iter().enumerate() {
        assert_eq!(after[new].paragraphs[0].text, before[old], "cellMap[{old}]");
    }
}

#[test]
fn merged_rows_stop_at_the_content_height() {
    // B2의 아래 경계가 내용 높이에 도달하면 위·아래 칸들이 같은 행 경계를 공유한다.
    let c = case("merged", "merged_big", "f5_s_u", (1, 1), (1, 2), H, -STEP);
    for (format, export) in FORMATS {
        let mut doc = base(c.sample);
        let r = apply(&mut doc, &c);
        assert_eq!(r["changed"], true, "{r}");
        let first = reopened(&export(&doc));
        assert_matches_hancom(&first, &c, &format!("{format} 1st"));
        let second = reopened(&export(&first));
        assert_matches_hancom(&second, &c, &format!("{format} 2nd"));
    }
}

/// 한/글 2022 가 아무것도 바꾸지 않은 동작: 마지막 열·행, 내용 높이에 이미 닿은 행. 이 동작들의
/// 한/글 저장본은 견본과 표 격자·칸 크기가 같아 따로 넣지 않았다(같은 자동화로 확인).
#[test]
fn unchanged_cases_leave_the_document_alone() {
    let cases = [
        // 마지막 열 — 옮길 경계가 없다.
        case("t3x3", "last", "f5_s_r", (2, 2), (2, 2), W, STEP),
        case("t3x3", "mid", "f5x2r_s_r", (1, 2), (1, 1), W, STEP),
        case("merged", "merged_big", "f5_s_r", (1, 1), (1, 2), W, STEP),
        // 마지막 행.
        case("t3x3", "last", "f5_s_d", (2, 2), (2, 2), H, STEP),
        // 내용 높이뿐인 행 — 위로 줄이거나, 아래 행을 줄일 수 없다.
        case("t3x3", "first", "f5_s_u", (0, 0), (0, 0), H, -STEP),
        case("t3x3", "first", "f5_s_d", (0, 0), (0, 0), H, STEP),
        case("t3x3", "mid", "f5_s_u", (1, 1), (1, 1), H, -STEP),
        case("nested", "outer", "f5_s_d", (0, 1), (1, 1), H, STEP),
        case("tac", "first", "f5_s_d", (0, 0), (0, 0), H, STEP),
        // 서식 모양 표: 제목 칸 B2 는 마지막 열이고, 행은 모두 내용 높이뿐이라 B2·본문 칸 A3(두
        // 열 합침)의 아래 경계는 위로도 아래로도 옮길 수 없다. B4 는 마지막 행이다. B2 에서 F5 두
        // 번 → = A3 는 행 전체를 합친 칸이라 옮길 열 경계가 없다.
        case("form", "title", "f5_s_l", (1, 1), (1, 1), W, -STEP),
        case("form", "title", "f5_s_r", (1, 1), (1, 1), W, STEP),
        case("form", "title", "f5_s_u", (1, 1), (1, 1), H, -STEP),
        case("form", "title", "f5_s_d", (1, 1), (1, 1), H, STEP),
        case("form", "body", "f5_s_u", (2, 0), (0, 1), H, -STEP),
        case("form", "body", "f5_s_d", (2, 0), (0, 1), H, STEP),
        case("form", "last", "f5_s_u", (3, 1), (1, 1), H, -STEP),
        case("form", "title", "f5x2r_s_r", (2, 0), (1, 2), W, STEP),
    ];
    for c in cases {
        let mut doc = base(c.sample);
        let before = format!("{:?}", doc.document().sections);
        let r = apply(&mut doc, &c);
        assert_eq!(
            r["changed"], false,
            "{} {} {}: {r}",
            c.sample, c.start, c.op
        );
        assert_eq!(
            format!("{:?}", doc.document().sections),
            before,
            "{} {} {}",
            c.sample,
            c.start,
            c.op
        );
    }
}

#[test]
fn a_one_step_path_is_the_flat_call() {
    for c in changed_cases().into_iter().filter(|c| !c.inner) {
        let mut by_path = base(c.sample);
        let r = apply(&mut by_path, &c);
        let mut flat = base(c.sample);
        let (para, control, table) = body_table(&flat);
        let cell = cell_at(table, c.cell.0, c.cell.1);
        let f = flat
            .move_table_cell_edge_native(0, para, control, cell, c.block, c.axis, c.delta)
            .expect("flat move");
        assert_eq!(r, json(&f), "{} {} {}", c.sample, c.start, c.op);
        assert_eq!(
            format!("{:?}", by_path.document().sections),
            format!("{:?}", flat.document().sections),
            "{} {} {}",
            c.sample,
            c.start,
            c.op
        );
    }
}

#[test]
fn refused_edits_change_nothing() {
    let mut doc = base("nested");
    let (para, control, _) = body_table(&doc);
    let (inner, _) = inner_table(&doc);
    let before = format!("{:?}", doc.document().sections);
    let refused: Vec<(Path, usize, (u16, u16))> = vec![
        // 없는 칸.
        (vec![(control, 0, 0)], 99, (0, 0)),
        (inner.clone(), 99, (0, 0)),
        // 표 밖 블록.
        (vec![(control, 0, 0)], 0, (0, 5)),
        (inner.clone(), 4, (2, 1)),
        // 잘못된 경로: 없는 컨트롤, 없는 칸, 없는 문단, 표가 아닌 컨트롤, 빈 경로.
        (vec![(9, 0, 0)], 0, (0, 0)),
        (vec![(control, 9, 0), (0, 0, 0)], 0, (0, 0)),
        (vec![(control, 0, 9), (0, 0, 0)], 0, (0, 0)),
        (vec![inner[0], (5, 0, 0)], 0, (0, 0)),
        (vec![], 0, (0, 0)),
    ];
    for (path, cell, block) in refused {
        for axis in [W, H] {
            let r =
                doc.move_table_cell_edge_by_path_native(0, para, &path, cell, block, axis, STEP);
            assert!(r.is_err(), "{path:?} {cell} {block:?} {axis:?}: {r:?}");
            assert_eq!(
                format!("{:?}", doc.document().sections),
                before,
                "{path:?} {cell} {block:?}"
            );
        }
    }
}

#[test]
fn a_snapshot_undo_restores_the_table() {
    // 편집기는 표 크기 조절을 문서 스냅숏으로 되돌린다(`resizeTableCells` 와 같음).
    for c in [
        case("t3x3", "mid", "f5_s_r", (1, 1), (1, 1), W, STEP),
        case("nested", "outer", "f5_s_u", (0, 1), (1, 1), H, -STEP),
        Case {
            inner: true,
            ..case("nested", "inner_mid", "f5_s_l", (1, 1), (1, 1), W, -STEP)
        },
    ] {
        let mut doc = base(c.sample);
        let original = grids(&doc);
        let saved_before = grids(&reopened(&doc.export_hwpx_native().expect("export")));
        let snapshot = doc.save_snapshot_native();
        apply(&mut doc, &c);
        assert_ne!(grids(&doc), original, "{} {}", c.sample, c.op);
        doc.restore_snapshot_native(snapshot).expect("restore");
        assert_eq!(grids(&doc), original, "{} {} undo", c.sample, c.op);
        let saved = reopened(&doc.export_hwpx_native().expect("export"));
        assert_eq!(
            grids(&saved),
            saved_before,
            "{} {} undo saved",
            c.sample,
            c.op
        );
        // 다시 실행하면 한/글과 같다.
        apply(&mut doc, &c);
        let saved = reopened(&doc.export_hwpx_native().expect("export"));
        assert_matches_hancom(&saved, &c, "redo");
    }
}

#[test]
fn moved_edges_survive_repeated_saves() {
    let cases = [
        case("t3x3", "mid", "f5_s_r", (1, 1), (1, 1), W, STEP),
        case("nested", "outer", "f5_s_u", (0, 1), (1, 1), H, -STEP),
        case("tac", "first", "f5x2r_s_r", (0, 1), (0, 0), W, STEP),
        Case {
            inner: true,
            ..case("nested", "inner_mid", "f5_s_r", (1, 1), (1, 1), W, STEP)
        },
    ];
    for c in cases {
        for (format, export) in FORMATS {
            let mut doc = base(c.sample);
            apply(&mut doc, &c);
            let first = reopened(&export(&doc));
            let second = reopened(&export(&first));
            assert_matches_hancom(&first, &c, &format!("{format} 1st"));
            assert_matches_hancom(&second, &c, &format!("{format} 2nd"));
        }
    }
}
