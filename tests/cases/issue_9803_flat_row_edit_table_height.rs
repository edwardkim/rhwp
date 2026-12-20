//! 고정형·관계형: 본문 표(경로 길이 1)의 줄 넣기·지우기(`insert_table_row_native`·`delete_table_row_native`)
//! 뒤 표 높이(sz)와 표 뒤 문단의 저장 세로 위치가 한/글 2022 저장본과 같은지(고정형), HWP·HWPX 로 두 번
//! 저장했다 다시 열어도 같고 넣었다 지우면 처음 값으로 돌아오는지(관계형) 검사한다(#9803 1~4행).
//! 표 안의 표 경로판(`…_by_path_native`, 경로 길이 2 이상)이 이미 쓰는 측정(`with_path_heights`)과 같다.
//! 주석 갱신: 2026-12-19 09:35 KST (+09:00). 새 파일이다.
//! 시각 측정: 비해당. 표 선언(줄·칸 수, sz)과 저장 줄의 세로 위치만 검사하며 화면 좌표는 고정하지 않는다.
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
//! 이 파일이 다루지 않는 #9803 의 나머지: B1 을 줄 2개로 나누기(5행), A1:B2 전체 합치기(6행).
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
