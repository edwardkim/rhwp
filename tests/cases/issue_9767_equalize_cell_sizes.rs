//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: eb28dfb61f 2026-12-18T17:32:06+09:00.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9767, Native 1쪽 최저 99.17%, fresh WASM 1쪽 최저 99.17%.
//! Native 쪽별 점수: 99.17%.
//! WASM 쪽별 점수: 99.17%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9767/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9767/wasm/silhouette.tsv.
//!
//! 고정형·관계형: 셀 높이·너비를 같게(`equalizeTableCellSizes[ByPath]`)가 한/글 2022 저장본과 같은
//! 표 격자·칸 크기를 만들고, 블록의 칸이 이미 거의 같은 크기면(50HU 이내) 문서를 그대로 두는지,
//! 경로판이 평면 호출과 같고 표 안의 표에서도 동작하는지, 거절·되돌리기(스냅숏)·반복 저장(HWP·HWPX)
//! 뒤에도 결과를 보존하는지 검사한다.
//! 주석 갱신: 2026-12-18 15:59 KST (+09:00). 공개 Rust 반환형과 표 전체 너비 보존 검사 보완.
//!
//! 입력: `tests/fixtures/issue_9767/equalize_*.hwpx` — 한/글 2022 를 pyhwpx 자동화로 조작해 만든 합성
//! 견본(칸 이름뿐인 가짜 글, 작성자 정보 지움). 고정형 기대값은 같은 견본·같은 블록에서 한/글 2022 가
//! `TableDistributeCellHeight`·`TableDistributeCellWidth` 를 실행한 뒤 저장한 표를
//! `줄x칸 표너비x표높이 | 칸 주소 합침 너비x높이` 로 적은 것이다. 블록은 (시작 행, 시작 열, 끝 행, 끝 열)이다.
//!
//! 한/글 2022 와 아직 다른 8경우(이 파일에서 단언하지 않음, PR 본문 「남은 범위」):
//! merged A1:C4 높이, s1·s2·s3 B2:B4 높이, s5·s6 B1:C3 높이, s7 B1:C2 높이, s12 A1:A3 높이.
//! 블록 길이 재기·나누기 올림·블록 밖 칸 자리·밀린 칸 크기 계산이 원본 계산(한컴 12.30 Mac 실측 근거)과
//! 한/글 2022 사이에서 갈린다.
//!
//! 표 안의 표: `equalize_nested_pre.hwpx`의 B2 너비만 1500HU 넓은 표에서 B2:C3을 맞추면 한컴
//! 저장본 `samples/issue9767/n_pre_B2C3_W.hwpx`와 같이 3×4 격자와 선택 칸 7213HU를 얻는다.
//! #9146 견본 `issue_9146/edge_nested.hwpx`의 안쪽 표를 칸 경계 옮기기로 고르지 않게 만든 경우도 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::{CellSizeAxis, Table};
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;
type Block = (u16, u16, u16, u16);

const H: CellSizeAxis = CellSizeAxis::Height;
const W: CellSizeAxis = CellSizeAxis::Width;

fn open(name: &str) -> DocumentCore {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("open fixture")
}

fn sample(name: &str) -> DocumentCore {
    open(&format!("issue_9767/equalize_{name}.hwpx"))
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

fn sections(doc: &DocumentCore) -> String {
    format!("{:?}", doc.document().sections)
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

/// `줄x칸 표너비x표높이 | 칸 주소 합침 너비x높이` (칸은 행·열 순).
fn summary(t: &Table) -> String {
    let mut cells: Vec<_> = t.cells.iter().collect();
    cells.sort_by_key(|c| (c.row, c.col));
    let cells: Vec<String> = cells
        .iter()
        .map(|c| {
            format!(
                "r{}c{} {}x{} {}x{}",
                c.row, c.col, c.row_span, c.col_span, c.width, c.height
            )
        })
        .collect();
    format!(
        "{}x{} {}x{} | {}",
        t.row_count,
        t.col_count,
        t.common.width,
        t.common.height,
        cells.join(";")
    )
}

/// 표 전체 높이만 뺀 요약: 줄·칸 수, 표 전체 너비와 칸 격자·크기.
fn without_table_height(summary: &str) -> String {
    let (head, cells) = summary.split_once(" | ").expect("summary");
    let (counts, size) = head.split_once(' ').expect("counts and size");
    let (width, _) = size.split_once('x').expect("width and height");
    format!("{counts} {width} | {cells}")
}

/// 한/글 2022 의 결과.
#[derive(Clone, Copy)]
enum Hancom {
    /// 저장한 표가 이 요약과 같다.
    Grid(&'static str),
    /// 칸 격자·크기는 이 요약과 같고 표 높이(sz)만 다르다. 블록이 아주 얇은 행(100HU 미만)을
    /// 만들면 한/글은 표 높이를 더 키운다(규칙 미확정, 이 명령은 원래 표 높이를 둔다).
    Cells(&'static str),
    /// 블록의 칸이 이미 거의 같은 크기라 아무것도 바꾸지 않았다.
    Unchanged,
}

struct Case {
    name: &'static str,
    sample: &'static str,
    block: Block,
    axis: CellSizeAxis,
    hancom: Hancom,
}

const fn case(
    name: &'static str,
    sample: &'static str,
    block: Block,
    axis: CellSizeAxis,
    hancom: Hancom,
) -> Case {
    Case {
        name,
        sample,
        block,
        axis,
        hancom,
    }
}

#[rustfmt::skip]
const CASES: &[Case] = &[
    case("merged B2:C4 높이", "merged", (1, 1, 3, 2), H, Hancom::Unchanged),
    case("merged A2:C4 높이", "merged", (1, 0, 3, 2), H, Hancom::Unchanged),
    case("merged A2:A4 높이", "merged", (1, 0, 3, 0), H, Hancom::Unchanged),
    case("s4 B1:B3 높이", "s4", (0, 1, 2, 1), H, Hancom::Grid("4x3 41952x9000 | r0c0 1x1 13984x2000;r0c1 2x1 13984x4500;r0c2 1x1 13984x2000;r1c0 2x1 13984x3000;r1c2 2x1 13984x3000;r2c1 2x1 13984x4500;r3c0 1x1 13984x4000;r3c2 1x1 13984x4000")),
    case("s4 B1:C3 높이", "s4", (0, 1, 2, 2), H, Hancom::Grid("6x3 41952x9000 | r0c0 1x1 13984x2000;r0c1 3x1 13984x4500;r0c2 2x1 13984x3000;r1c0 3x1 13984x3000;r2c2 3x1 13984x3000;r3c1 3x1 13984x4500;r4c0 2x1 13984x4000;r5c2 1x1 13984x3000")),
    case("s8 B2:D3 너비", "s8", (1, 1, 2, 3), W, Hancom::Grid("3x4 41951x9082 | r0c0 1x1 4195x3000;r0c1 1x1 8390x3000;r0c2 1x2 29366x3000;r1c0 1x1 4195x3000;r1c1 2x2 18878x6000;r1c3 1x1 18878x3000;r2c0 1x1 4195x3000;r2c3 1x1 18878x3000")),
    case("s9 B2:D3 너비", "s9", (1, 1, 2, 3), W, Hancom::Grid("3x5 41951x9082 | r0c0 1x1 4195x3000;r0c1 1x1 8390x3000;r0c2 1x2 12585x3000;r0c4 1x1 16781x3000;r1c0 1x1 4195x3000;r1c1 2x2 18878x6000;r1c3 1x2 18878x3000;r2c0 1x1 4195x3000;r2c3 1x2 18878x3000")),
    case("s9 A2:D3 너비", "s9", (1, 0, 2, 3), W, Hancom::Grid("3x6 41952x9082 | r0c0 1x1 4195x3000;r0c1 1x1 8390x3000;r0c2 1x2 12585x3000;r0c4 1x2 16782x3000;r1c0 1x3 13984x3000;r1c3 2x2 13984x6000;r1c5 1x1 13984x3000;r2c0 1x3 13984x3000;r2c5 1x1 13984x3000")),
    case("s10 B2:C4 높이", "s10", (1, 1, 3, 2), H, Hancom::Grid("4x3 41952x14000 | r0c0 1x2 27968x2000;r0c2 1x1 13984x2000;r1c0 1x1 13984x3000;r1c1 2x2 27968x6000;r2c0 2x1 13984x9000;r3c1 1x1 13984x6000;r3c2 1x1 13984x6000")),
    case("s10 A2:C4 높이", "s10", (1, 0, 3, 2), H, Hancom::Grid("3x3 41952x14000 | r0c0 1x2 27968x2000;r0c2 1x1 13984x2000;r1c0 1x1 13984x6000;r1c1 1x2 27968x6000;r2c0 1x1 13984x6000;r2c1 1x1 13984x6000;r2c2 1x1 13984x6000")),
    case("s12 A1:B3 높이", "s12", (0, 0, 2, 1), H, Hancom::Grid("3x2 41954x5565 | r0c0 1x1 20977x1855;r0c1 1x1 20977x1855;r1c0 1x1 20977x1855;r1c1 1x1 20977x1855;r2c0 1x1 20977x1855;r2c1 1x1 20977x1855")),
    case("s13 1350 A1:A3 높이", "s13_1350", (0, 0, 2, 0), H, Hancom::Unchanged),
    case("s13 1366 A1:A3 높이", "s13_1366", (0, 0, 2, 0), H, Hancom::Cells("5x2 41954x4002 | r0c0 1x1 20977x1310;r0c1 2x1 20977x1366;r1c0 2x1 20977x1310;r2c1 2x1 20977x1000;r3c0 2x1 20977x1310;r4c1 1x1 20977x1000")),
    case("s14 1382 A1:A2 높이", "s14_1382", (0, 0, 1, 0), H, Hancom::Unchanged),
    case("s14 1400 A1:A2 높이", "s14_1400", (0, 0, 1, 0), H, Hancom::Cells("3x2 41954x2723 | r0c0 1x1 20977x1341;r0c1 2x1 20977x1400;r1c0 2x1 20977x1341;r2c1 1x1 20977x1000")),
    case("s15 1 A1:B1 너비", "s15_1", (0, 0, 0, 1), W, Hancom::Unchanged),
    case("s15 2 A1:B1 너비", "s15_2", (0, 0, 0, 1), W, Hancom::Grid("1x3 39791x3000 | r0c0 1x1 11392x3000;r0c1 1x1 11392x3000;r0c2 1x1 17007x3000")),
];

/// 본문 표에 경로판(깊이 1)을 실행한다.
fn apply(doc: &mut DocumentCore, c: &Case) -> Value {
    let (para, control, _) = body_table(doc);
    json(
        &doc.equalize_table_cell_sizes_by_path_native(0, para, &[(control, 0, 0)], c.block, c.axis)
            .unwrap_or_else(|e| panic!("{}: {e:?}", c.name)),
    )
}

/// 맞춘 표가 한/글 결과와 같은지. `original`은 맞추기 전 본문 표 요약이다.
fn assert_matches_hancom(doc: &DocumentCore, c: &Case, original: &str, why: &str) {
    let got = summary(body_table(doc).2);
    match c.hancom {
        Hancom::Grid(want) => assert_eq!(got, want, "{why}: {}", c.name),
        Hancom::Cells(want) => assert_eq!(
            without_table_height(&got),
            without_table_height(want),
            "{why}: {}",
            c.name
        ),
        Hancom::Unchanged => assert_eq!(got, original, "{why}: {}", c.name),
    }
}

#[test]
fn equalized_blocks_match_hancom_2022() {
    for c in CASES {
        let mut doc = sample(c.sample);
        let original = summary(body_table(&doc).2);
        let r = apply(&mut doc, c);
        let changed = !matches!(c.hancom, Hancom::Unchanged);
        assert_eq!(r["changed"], changed, "{}: {r}", c.name);
        assert_matches_hancom(&doc, c, &original, "편집 직후");
        let saved = reopened(&doc.export_hwpx_native().expect("export hwpx"));
        assert_matches_hancom(&saved, c, &original, "HWPX 저장 뒤");
    }
}

#[test]
fn near_equal_blocks_leave_the_document_alone() {
    // 블록에서 가장 크게 차이 나는 칸: merged 50HU, s13 1350 45HU, s14 1382 50HU, s15 1 50HU.
    // 한/글 2022 는 이 블록들을 그대로 두고, 54HU(s15 2)·56HU(s13 1366)·59HU(s14 1400)는 나눈다.
    for c in CASES
        .iter()
        .filter(|c| matches!(c.hancom, Hancom::Unchanged))
    {
        let mut doc = sample(c.sample);
        let before = sections(&doc);
        let (para, control, table) = body_table(&doc);
        let (rows, cols, count) = (table.row_count, table.col_count, table.cells.len());
        let r = json(
            &doc.equalize_table_cell_sizes_native(0, para, control, c.block, c.axis)
                .expect("flat equalize"),
        );
        assert_eq!(r["changed"], false, "{}: {r}", c.name);
        assert_eq!(r["rowCount"], rows, "{}: {r}", c.name);
        assert_eq!(r["colCount"], cols, "{}: {r}", c.name);
        let same: Vec<usize> = (0..count).collect();
        assert_eq!(r["cellMap"], serde_json::json!(same), "{}: {r}", c.name);
        assert_eq!(sections(&doc), before, "{}", c.name);
    }
}

#[test]
fn public_equalize_cell_block_keeps_tuple_return_type() {
    // 외부 Rust 호출자와 같은 공개 API를 사용한다. 무변경이면 기존 반환형으로
    // 항등 셀 번호와 너비 변경 없음이 전달되어야 한다.
    let doc = sample("s15_1");
    let mut table = body_table(&doc).2.clone();
    let before = summary(&table);
    let bounds = table.column_bounds().expect("칸 경계");
    let (cell_map, widened): (Vec<usize>, Vec<usize>) = table
        .equalize_cell_block(W, (0, 0, 0, 1), &bounds)
        .expect("공개 셀 크기 맞춤 API");
    assert_eq!(cell_map, (0..table.cells.len()).collect::<Vec<_>>());
    assert!(widened.is_empty());
    assert_eq!(summary(&table), before);
}

#[test]
fn a_one_step_path_is_the_flat_call() {
    for c in CASES {
        let mut by_path = sample(c.sample);
        let r = apply(&mut by_path, c);
        let mut flat = sample(c.sample);
        let (para, control, _) = body_table(&flat);
        let f = flat
            .equalize_table_cell_sizes_native(0, para, control, c.block, c.axis)
            .expect("flat equalize");
        assert_eq!(r, json(&f), "{}", c.name);
        assert_eq!(sections(&by_path), sections(&flat), "{}", c.name);
    }
}

/// `edge_nested.hwpx` 의 안쪽 3×3 표(칸 6463HU, 행은 내용 높이 1282HU)를 고르지 않게 만든다:
/// 너비는 칸 경계 옮기기로 A열 오른쪽 경계를 모든 행에서 `delta`만큼, 높이는 칸 크기 조절로
/// 1행 칸 높이를 그린 높이보다 `delta`만큼 크게(282HU 선언 → 1282 + `delta`).
fn uneven_nested(axis: CellSizeAxis, delta: i32) -> (DocumentCore, usize, Path) {
    let mut doc = open("issue_9146/edge_nested.hwpx");
    let (para, _, _) = body_table(&doc);
    let (path, inner) = inner_table(&doc);
    match axis {
        CellSizeAxis::Width => {
            let r = doc
                .move_table_cell_edge_by_path_native(0, para, &path, 0, (0, 2), axis, delta)
                .expect("move edge");
            assert_eq!(json(&r)["changed"], true, "{r}");
        }
        CellSizeAxis::Height => {
            let grow = 1282 + delta - 282;
            let updates: Vec<String> = inner
                .cells
                .iter()
                .enumerate()
                .filter(|(_, c)| c.row == 0)
                .map(|(i, _)| format!("{{\"cellIdx\":{i},\"heightDelta\":{grow}}}"))
                .collect();
            doc.resize_table_cells_by_cell_path_native(
                0,
                para,
                &path,
                &format!("[{}]", updates.join(",")),
            )
            .expect("resize");
        }
    }
    (doc, para, path)
}

#[test]
fn nested_table_width_is_equalized_by_path() {
    let (mut doc, para, path) = uneven_nested(W, 1500);
    let before = inner_table(&doc).1.clone();
    assert_eq!(before.cells[0].width, 7963);
    let bounds = before.column_bounds().expect("one column grid");
    // 같은 계산을 표 사본에 바로 적용한 결과가 기대값이다.
    let mut want = before.clone();
    let (_, widened) = want
        .equalize_cell_block(W, (0, 0, 2, 1), &bounds)
        .expect("model");
    assert!(!widened.is_empty(), "changed");
    let r = json(
        &doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (0, 0, 2, 1), W)
            .expect("equalize by path"),
    );
    assert_eq!(r["changed"], true, "{r}");
    assert_eq!(r["rowCount"], 3, "{r}");
    assert_eq!(r["colCount"], 3, "{r}");
    let got = inner_table(&doc).1;
    assert_eq!(summary(got), summary(&want));
    // A·B열이 다시 6463HU씩이 되어 처음 견본의 안쪽 표와 같다.
    let original = open("issue_9146/edge_nested.hwpx");
    assert_eq!(summary(got), summary(inner_table(&original).1));
}

#[test]
fn nested_table_height_is_equalized_by_path() {
    let (mut doc, para, path) = uneven_nested(H, 1000);
    let before = inner_table(&doc).1.clone();
    let r = json(
        &doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (0, 0, 1, 2), H)
            .expect("equalize by path"),
    );
    assert_eq!(r["changed"], true, "{r}");
    let after = inner_table(&doc).1;
    let height = |t: &Table, row: u16| {
        let heights: Vec<u32> = t
            .cells
            .iter()
            .filter(|c| c.row == row)
            .map(|c| c.height)
            .collect();
        assert!(heights.windows(2).all(|w| w[0] == w[1]), "{heights:?}");
        heights[0]
    };
    // 1·2행이 같은 높이가 되고, 키운 1행과 내용 높이뿐인 2행 사이 값이다.
    assert_eq!(height(after, 0), height(after, 1));
    assert!(height(&before, 0) > height(after, 0), "{}", summary(after));
    assert!(height(after, 0) > height(&before, 1), "{}", summary(after));
    assert_eq!(height(after, 2), height(&before, 2));
}

#[test]
fn near_equal_nested_table_is_left_alone() {
    // 40HU 만 옮긴 안쪽 표는 이미 거의 같은 크기라 그대로 둔다.
    for axis in [W, H] {
        let (mut doc, para, path) = uneven_nested(axis, 40);
        let before = sections(&doc);
        let r = json(
            &doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (0, 0, 2, 2), axis)
                .expect("equalize by path"),
        );
        assert_eq!(r["changed"], false, "{axis:?} {r}");
        assert_eq!(r["cellMap"], serde_json::json!([0, 1, 2, 3, 4, 5, 6, 7, 8]));
        assert_eq!(sections(&doc), before, "{axis:?}");
    }
}

#[test]
fn refused_edits_change_nothing() {
    // 블록 경계에 걸친 합친 칸(본문 표, 한/글도 그대로 둠).
    let mut doc = sample("s3");
    let (para, control, _) = body_table(&doc);
    let before = sections(&doc);
    for r in [
        doc.equalize_table_cell_sizes_native(0, para, control, (0, 1, 3, 1), H),
        doc.equalize_table_cell_sizes_by_path_native(0, para, &[(control, 0, 0)], (0, 1, 3, 1), H),
    ] {
        assert!(r.is_err(), "{r:?}");
        assert_eq!(sections(&doc), before);
    }

    // 잘못된 경로·블록.
    let mut doc = open("issue_9146/edge_nested.hwpx");
    let (para, control, _) = body_table(&doc);
    let (inner, _) = inner_table(&doc);
    let before = sections(&doc);
    let refused: Vec<(Path, Block)> = vec![
        // 표 밖 블록.
        (vec![(control, 0, 0)], (0, 0, 5, 0)),
        (inner.clone(), (0, 0, 0, 3)),
        // 없는 컨트롤, 없는 칸, 없는 문단, 표가 아닌 컨트롤, 빈 경로.
        (vec![(9, 0, 0)], (0, 0, 0, 0)),
        (vec![(control, 9, 0), (0, 0, 0)], (0, 0, 0, 0)),
        (vec![(control, 0, 9), (0, 0, 0)], (0, 0, 0, 0)),
        (vec![inner[0], (5, 0, 0)], (0, 0, 0, 0)),
        (vec![], (0, 0, 0, 0)),
    ];
    for (path, block) in refused {
        for axis in [W, H] {
            let r = doc.equalize_table_cell_sizes_by_path_native(0, para, &path, block, axis);
            assert!(r.is_err(), "{path:?} {block:?} {axis:?}: {r:?}");
            assert_eq!(sections(&doc), before, "{path:?} {block:?} {axis:?}");
        }
    }
}

#[test]
fn a_snapshot_undo_restores_the_nested_table() {
    // 편집기는 표 크기 조절을 문서 스냅숏으로 되돌린다(`resizeTableCells`·`moveTableCellEdge` 와 같음).
    let (mut doc, para, path) = uneven_nested(W, 1500);
    let original = summary(inner_table(&doc).1);
    let snapshot = doc.save_snapshot_native();
    doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (0, 0, 2, 1), W)
        .expect("equalize by path");
    let equalized = summary(inner_table(&doc).1);
    assert_ne!(equalized, original);
    doc.restore_snapshot_native(snapshot).expect("restore");
    assert_eq!(summary(inner_table(&doc).1), original);
    let saved = reopened(&doc.export_hwpx_native().expect("export"));
    assert_eq!(summary(inner_table(&saved).1), original);
    doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (0, 0, 2, 1), W)
        .expect("redo");
    assert_eq!(summary(inner_table(&doc).1), equalized);
}

#[test]
fn equalized_tables_survive_repeated_saves() {
    // 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기 (HWP·HWPX 각각).
    for c in CASES {
        for (format, export) in FORMATS {
            let mut doc = sample(c.sample);
            let original = summary(body_table(&doc).2);
            apply(&mut doc, c);
            let first = reopened(&export(&doc));
            let second = reopened(&export(&first));
            assert_matches_hancom(&first, c, &original, &format!("{format} 1st"));
            assert_matches_hancom(&second, c, &original, &format!("{format} 2nd"));
        }
    }
    for (format, export) in FORMATS {
        let (mut doc, para, path) = uneven_nested(W, 1500);
        doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (0, 0, 2, 1), W)
            .expect("equalize by path");
        let want = summary(inner_table(&doc).1);
        let first = reopened(&export(&doc));
        let second = reopened(&export(&first));
        assert_eq!(summary(inner_table(&first).1), want, "{format} 1st nested");
        assert_eq!(summary(inner_table(&second).1), want, "{format} 2nd nested");
    }
}

#[test]
fn irregular_nested_rows_keep_unselected_widths_and_match_hancom_grid() {
    let mut doc = sample("nested_pre");
    let (para, _, outer) = body_table(&doc);
    let (path, inner) = inner_table(&doc);
    assert!(inner.column_bounds().is_none());
    let outer_before = summary(outer);
    // Read the independent Hancom cell declarations directly. Importing an external
    // HWPX may normalize a merged column width before the edit is even tested.
    let raw_grid = |bytes: &[u8]| {
        use std::io::{Cursor, Read};
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        archive
            .by_name("Contents/section0.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        let doc = roxmltree::Document::parse(&xml).unwrap();
        let table = doc
            .descendants()
            .filter(|n| n.has_tag_name("tbl"))
            .nth(1)
            .unwrap();
        fn child<'a, 'input: 'a>(
            node: roxmltree::Node<'a, 'input>,
            name: &str,
        ) -> roxmltree::Node<'a, 'input> {
            node.children().find(|n| n.has_tag_name(name)).unwrap()
        }
        let size = child(table, "sz");
        let cells: Vec<_> = table
            .children()
            .filter(|n| n.has_tag_name("tr"))
            .flat_map(|row| row.children().filter(|n| n.has_tag_name("tc")))
            .map(|cell| {
                let addr = child(cell, "cellAddr");
                let span = child(cell, "cellSpan");
                let size = child(cell, "cellSz");
                format!(
                    "r{}c{} {}x{} {}x{}",
                    addr.attribute("rowAddr").unwrap(),
                    addr.attribute("colAddr").unwrap(),
                    span.attribute("rowSpan").unwrap(),
                    span.attribute("colSpan").unwrap(),
                    size.attribute("width").unwrap(),
                    size.attribute("height").unwrap()
                )
            })
            .collect();
        format!(
            "{}x{} {}x{} | {}",
            table.attribute("rowCnt").unwrap(),
            table.attribute("colCnt").unwrap(),
            size.attribute("width").unwrap(),
            size.attribute("height").unwrap(),
            cells.join(";")
        )
    };
    let want = raw_grid(include_bytes!("../../samples/issue9767/n_pre_B2C3_W.hwpx"));
    assert_eq!(want, "3x4 20889x3846 | r0c0 1x1 6463x282;r0c1 1x1 6463x282;r0c2 1x2 6463x282;r1c0 1x1 6463x282;r1c1 1x2 7213x282;r1c3 1x1 7213x282;r2c0 1x1 6463x282;r2c1 1x2 7213x282;r2c3 1x1 7213x282");
    let result = json(
        &doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (1, 1, 2, 2), W)
            .unwrap(),
    );
    assert_eq!(result["changed"], true);
    assert_eq!(
        result["cellMap"],
        serde_json::json!([0, 1, 2, 3, 4, 5, 6, 7, 8])
    );
    assert_eq!(summary(inner_table(&doc).1), want);
    assert_eq!(raw_grid(&doc.export_hwpx_native().unwrap()), want);
    assert_eq!(summary(body_table(&doc).2), outer_before);
    let before = sections(&doc);
    let answer = json(
        &doc.equalize_table_cell_sizes_by_path_native(0, para, &path, (1, 1, 2, 3), W)
            .unwrap(),
    );
    assert_eq!(answer["changed"], false);
    assert_eq!(sections(&doc), before);
    for (format, save) in FORMATS {
        let first = reopened(&save(&doc));
        let second = reopened(&save(&first));
        assert_eq!(summary(inner_table(&first).1), want, "{format} first");
        assert_eq!(summary(inner_table(&second).1), want, "{format} second");
    }
}
