//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: b30feff5b3 2026-12-19T19:08:59+09:00.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9803-split, Native 1쪽 최저 100.00%, fresh WASM 1쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00%.
//! WASM 쪽별 점수: 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9803/native/split/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9803/wasm/split/silhouette.tsv.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9803-merge, Native 1쪽 최저 100.00%, fresh WASM 1쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00%.
//! WASM 쪽별 점수: 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9803/native/merge/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9803/wasm/merge/silhouette.tsv.
//!
//! 고정형·관계형: 본문 표(경로 길이 1)의 줄 넣기·지우기(`insert_table_row_native`·`delete_table_row_native`)
//! 뒤 표 높이(sz)와 표 뒤 문단의 저장 세로 위치가 한/글 2022 저장본과 같은지(고정형), HWP·HWPX 로 두 번
//! 저장했다 다시 열어도 같고 넣었다 지우면 처음 값으로 돌아오는지(관계형) 검사한다(#9803 1~4행).
//! 표 안의 표 경로판(`…_by_path_native`, 경로 길이 2 이상)이 이미 쓰는 측정(`with_path_heights`)과 같다.
//! 주석 갱신: 2026-12-19 09:35 KST (+09:00). 새 파일이다.
//!
//! 입력: `tests/fixtures/issue_9803/nested.hwpx` — 한/글 2022 로 만든 가짜 표(글은 칸 이름뿐, 작성자 정보
//! 지움). 바깥 2×2 표(높이 9176, 글자처럼 취급 아님)의 A1 둘째 문단에 안쪽 3×3 표가 있고, 바깥 표 뒤 문단의
//! 첫 줄은 세로 위치 11342 다. 대상은 바깥 표, 시작 칸은 B1(줄 0).
//!
//! 고정형 기대값: 2026-11-23 같은 견본을 한/글 2022(12.0.0.3747)에서 열어 B1 에서 같은 조작(줄 위·아래
//! 넣기, 아래 두 번 넣기, 줄 지우기)을 하고 저장한 hwpx 의 바깥 표 `줄x칸`·`hp:sz height` 와 표 뒤 문단
//! 첫 `hp:lineseg vertpos`(12624·12624·13906·3448, 표 높이가 바뀐 만큼 옮김).
//! 수정 전 devel 은 표 높이를 줄 수로 나눈 값(4588)씩 늘리고 줄였다(13764·18352·4588).
//!
//! 추가 #9803 5~6행: 실제 공유 행의 분할(1282/6612HU)과 전체 병합 1×1, 후속 문단 14860HU.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;

fn open() -> DocumentCore {
    let path = format!(
        "{}/tests/fixtures/issue_9803/nested.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// 첫 구역에서 처음 나오는 표의 (문단, 컨트롤) 번호.
fn first_table(core: &DocumentCore) -> (usize, usize) {
    for (para_idx, para) in core.document().sections[0].paragraphs.iter().enumerate() {
        for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
            if matches!(ctrl, Control::Table(_)) {
                return (para_idx, ctrl_idx);
            }
        }
    }
    panic!("표가 없다");
}

fn table_at(core: &DocumentCore, para: usize, ctrl: usize) -> &Table {
    match &core.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Table(table) => table,
        _ => panic!("표가 아니다"),
    }
}

/// (줄 수, 칸 수, 표 높이, 표 뒤 문단 첫 줄의 저장 세로 위치)
fn outer(core: &DocumentCore) -> (u16, u16, u32, i32) {
    let (para, ctrl) = first_table(core);
    let t = table_at(core, para, ctrl);
    let next = &core.document().sections[0].paragraphs[para + 1];
    let next_vpos = next
        .line_segs
        .first()
        .expect("표 뒤 문단의 저장 줄")
        .vertical_pos;
    (t.row_count, t.col_count, t.common.height, next_vpos)
}

/// HWP·HWPX 로 저장했다 다시 열고, 한 번 더 저장했다 연 바깥 표가 저장 전과 같은지.
fn survives_save(core: &DocumentCore, case: &str) {
    let want = outer(core);
    for (fmt, hwpx) in [("hwp", false), ("hwpx", true)] {
        let save = |d: &DocumentCore| {
            if hwpx {
                d.export_hwpx_native().expect("hwpx 저장")
            } else {
                d.export_hwp_native().expect("hwp 저장")
            }
        };
        let once = DocumentCore::from_bytes(&save(core)).expect("다시 열기");
        assert_eq!(outer(&once), want, "{case}: {fmt} 저장 뒤");
        let twice = DocumentCore::from_bytes(&save(&once)).expect("두 번째 다시 열기");
        assert_eq!(outer(&twice), want, "{case}: {fmt} 두 번 저장 뒤");
    }
}

#[test]
fn fixture_starts_as_hancom_saved() {
    assert_eq!(outer(&open()), (2, 2, 9176, 11342));
}

#[test]
fn insert_row_above_grows_table_by_new_row_like_hancom_2022() {
    let mut core = open();
    let (para, ctrl) = first_table(&core);
    core.insert_table_row_native(0, para, ctrl, 0, false)
        .expect("줄 위에 넣기");
    assert_eq!(outer(&core), (3, 2, 10458, 12624));
    survives_save(&core, "줄 위에 넣기");
}

#[test]
fn insert_row_below_grows_table_by_new_row_like_hancom_2022() {
    let mut core = open();
    let (para, ctrl) = first_table(&core);
    core.insert_table_row_native(0, para, ctrl, 0, true)
        .expect("줄 아래에 넣기");
    assert_eq!(outer(&core), (3, 2, 10458, 12624));
    survives_save(&core, "줄 아래에 넣기");
}

#[test]
fn insert_row_twice_grows_table_by_two_new_rows_like_hancom_2022() {
    let mut core = open();
    let (para, ctrl) = first_table(&core);
    for _ in 0..2 {
        core.insert_table_row_native(0, para, ctrl, 0, true)
            .expect("줄 아래에 넣기");
    }
    assert_eq!(outer(&core), (4, 2, 11740, 13906));
    survives_save(&core, "줄 아래에 두 번 넣기");
}

#[test]
fn delete_row_shrinks_table_to_remaining_row_like_hancom_2022() {
    let mut core = open();
    let (para, ctrl) = first_table(&core);
    core.delete_table_row_native(0, para, ctrl, 0)
        .expect("줄 지우기");
    assert_eq!(outer(&core), (1, 2, 1282, 3448));
    survives_save(&core, "줄 지우기");
}

/// 반례: 줄 넣기 뒤 되돌리면(줄 지우기) 처음 높이로 돌아온다 — 측정 차이만 적으므로 왕복이 같다.
#[test]
fn insert_then_delete_row_restores_height() {
    let mut core = open();
    let (para, ctrl) = first_table(&core);
    core.insert_table_row_native(0, para, ctrl, 0, true)
        .expect("줄 아래에 넣기");
    core.delete_table_row_native(0, para, ctrl, 1)
        .expect("넣은 줄 지우기");
    assert_eq!(outer(&core), (2, 2, 9176, 11342));
}

/// 한컴에서 저장한 원본 셀 격자와 선언 높이를 두 형식의 반복 저장 뒤에도 비교한다.
fn cell_geometry(core: &DocumentCore) -> Vec<(u16, u16, u16, u16, u32)> {
    let (para, ctrl) = first_table(core);
    table_at(core, para, ctrl)
        .cells
        .iter()
        .map(|cell| {
            (
                cell.row,
                cell.col,
                cell.row_span,
                cell.col_span,
                cell.height,
            )
        })
        .collect()
}

fn survives_geometry(core: &DocumentCore) {
    let expected = cell_geometry(core);
    for hwpx in [false, true] {
        let save = |doc: &DocumentCore| {
            if hwpx {
                doc.export_hwpx_native()
            } else {
                doc.export_hwp_native()
            }
            .unwrap()
        };
        let once = DocumentCore::from_bytes(&save(core)).unwrap();
        assert_eq!(cell_geometry(&once), expected);
        let twice = DocumentCore::from_bytes(&save(&once)).unwrap();
        assert_eq!(cell_geometry(&twice), expected);
    }
}

#[test]
fn splitting_a_short_cell_preserves_the_actual_shared_row_height() {
    let mut core = open();
    let (para, ctrl) = first_table(&core);
    core.split_table_cell_into_native(0, para, ctrl, 0, 1, 2, 1, false, false)
        .unwrap();
    assert_eq!(outer(&core), (3, 2, 9176, 11342));
    assert_eq!(
        cell_geometry(&core),
        vec![
            (0, 0, 2, 1, 282),
            (0, 1, 1, 1, 1282),
            (1, 1, 1, 1, 6612),
            (2, 0, 1, 1, 282),
            (2, 1, 1, 1, 282),
        ]
    );
    survives_save(&core, "줄 둘로 나누기");
    survives_geometry(&core);
}

#[test]
fn merging_every_cell_removes_unused_grid_boundaries_and_moves_the_body_tail() {
    let mut core = open();
    let (para, ctrl) = first_table(&core);
    core.merge_table_cells_native(0, para, ctrl, 0, 0, 1, 1)
        .unwrap();
    assert_eq!(outer(&core), (1, 1, 12694, 14860));
    assert_eq!(cell_geometry(&core), vec![(0, 0, 1, 1, 564)]);
    assert_eq!(table_at(&core, para, ctrl).common.width, 41954);
    survives_save(&core, "전체 합치기");
    survives_geometry(&core);
}
