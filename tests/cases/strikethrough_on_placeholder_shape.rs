//! 관계형 검사 — 취소선 편집 후 저장·재열기에서 선택 범위와 나머지 서식을 보존한다.
//! 주석 갱신 2026-12-16 17:16:20 KST. 직전 변경 afab6dfa88649542d319ce717bfea417be69dc56 (2026-12-16 02:11:52 KST).
//! 공개 표본 samples/task1749/saved_bounds_cumulative_vpos.hwp 첫 문단의 모양 15를
//! 빈 문서에 재현한다. 근거는 mydocs/pr/archives/pr_2258_review.md와 HWP 5 표 27이다.
//! 합성 문서의 편집 API·직렬화 계약을 검사하므로 인쇄 좌표와 실루엣은 측정하지 않는다.
//!
//! 취소선이 없는 글자 모양에 취소선을 켜면 저장본을 다시 열어도 취소선이 남는다.
//!
//! 한/글은 취소선이 없는 글자 모양에도 취소선 비트(bit 18-20)에 1을 넣고, 모양 id
//! (bit 26-29)에는 선 종류가 아닌 15를 넣는다. 파서는 모양 id가 0..=12 일 때만 취소선으로
//! 읽는다(`is_real_strike_shape_id`, HWPX는 `is_real_strike_shape`). 글자 모양 편집이
//! 취소선만 켜고 모양 id 15를 그대로 두면, 저장한 파일을 다시 열 때 취소선이 사라진다.
//! 모양을 따로 주지 않고 켠 취소선은 한/글처럼 실선(0)이다.
//!
//! 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기를 HWP·HWPX 각각 거친 뒤, 편집한 글자의
//! 취소선과 나머지 글자 모양 값, 편집하지 않은 글자의 글자 모양, 본문 글자를 확인한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::style::CharShape;

const TEXT: &str = "가나다라마";
/// 취소선을 켜는 범위 [0, 3). 3 이후 글자는 편집하지 않는다.
const STRUCK_END: usize = 3;

fn shape_at(core: &DocumentCore, offset: usize) -> CharShape {
    let para = &core.document().sections[0].paragraphs[0];
    let id = para.char_shape_id_at(offset).expect("글자 모양") as usize;
    core.document().doc_info.char_shapes[id].clone()
}

fn strike_at(core: &DocumentCore, offset: usize) -> (bool, u8) {
    let shape = shape_at(core, offset);
    (shape.strikethrough, shape.strike_shape)
}

/// 취소선과 원본 바이트·속성 비트(취소선 비트가 들어 있음)를 뺀 나머지 글자 모양 값.
fn other_fields(shape: &CharShape) -> String {
    let mut rest = shape.clone();
    rest.raw_data = None;
    rest.attr = 0;
    rest.strikethrough = false;
    rest.strike_shape = 0;
    format!("{rest:?}")
}

fn placeholder_core() -> (DocumentCore, CharShape) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core.insert_text_native(0, 0, 0, TEXT).expect("글자 넣기");
    let id = core.document().sections[0].paragraphs[0]
        .char_shape_id_at(0)
        .expect("글자 모양") as usize;
    // 한/글 저장본의 취소선 없는 글자 모양: 모양 id 15
    let shape = &mut core.document_mut().doc_info.char_shapes[id];
    shape.strikethrough = false;
    shape.strike_shape = 15;
    let before = shape.clone();
    (core, before)
}

fn struck_core() -> (DocumentCore, CharShape) {
    let (mut core, before) = placeholder_core();
    core.apply_char_format_native(0, 0, 0, STRUCK_END, r#"{"strikethrough":true}"#)
        .expect("취소선 켜기");
    (core, before)
}

fn assert_saved_state(core: &DocumentCore, before: &CharShape, step: &str) {
    assert_eq!(
        core.document().sections[0].paragraphs[0].text,
        TEXT,
        "{step}: 본문 글자"
    );
    for offset in 0..STRUCK_END {
        let shape = shape_at(core, offset);
        assert_eq!(
            (shape.strikethrough, shape.strike_shape),
            (true, 0),
            "{step}: {offset}번째 글자는 실선 취소선"
        );
        assert_eq!(
            other_fields(&shape),
            other_fields(before),
            "{step}: {offset}번째 글자의 취소선 밖 글자 모양"
        );
    }
    for offset in STRUCK_END..TEXT.chars().count() {
        let shape = shape_at(core, offset);
        assert!(
            !shape.strikethrough,
            "{step}: {offset}번째 글자는 취소선 없음"
        );
        assert_eq!(
            other_fields(&shape),
            other_fields(before),
            "{step}: {offset}번째 글자의 글자 모양"
        );
    }
}

#[test]
fn strikethrough_put_on_a_placeholder_shape_survives_hwp_save() {
    let (core, before) = struck_core();
    assert!(strike_at(&core, 0).0, "편집 직후 취소선");

    let first = core.export_hwp_native().expect("HWP 저장");
    let reopened = DocumentCore::from_bytes(&first).expect("HWP 다시 열기");
    assert_saved_state(&reopened, &before, "HWP 저장 1회");

    let second = reopened.export_hwp_native().expect("HWP 재저장");
    let reopened_again = DocumentCore::from_bytes(&second).expect("HWP 재저장본 다시 열기");
    assert_saved_state(&reopened_again, &before, "HWP 저장 2회");
}

#[test]
fn strikethrough_put_on_a_placeholder_shape_survives_hwpx_save() {
    let (core, before) = struck_core();

    let first = core.export_hwpx_native().expect("HWPX 저장");
    let reopened = DocumentCore::from_bytes(&first).expect("HWPX 다시 열기");
    assert_saved_state(&reopened, &before, "HWPX 저장 1회");

    let second = reopened.export_hwpx_native().expect("HWPX 재저장");
    let reopened_again = DocumentCore::from_bytes(&second).expect("HWPX 재저장본 다시 열기");
    assert_saved_state(&reopened_again, &before, "HWPX 저장 2회");
}

#[test]
fn explicit_strike_shape_is_resolved_before_saving_hwp() {
    for (requested, expected) in [
        (0, 0),
        (7, 7),
        (11, 11),
        (12, 12),
        (13, 0),
        (14, 0),
        (15, 0),
    ] {
        let (mut core, _) = placeholder_core();
        let props = format!(r#"{{"strikethrough":true,"strikeShape":{requested}}}"#);
        core.apply_char_format_native(0, 0, 0, STRUCK_END, &props)
            .unwrap();
        assert_eq!(strike_at(&core, 0), (true, expected));
        let saved = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
        assert_eq!(strike_at(&saved, 0), (true, expected));
        assert!(!strike_at(&saved, STRUCK_END).0);
    }
}

#[test]
fn unrelated_changes_and_disabling_strike_preserve_the_line_shape() {
    let (mut core, _) = placeholder_core();
    for props in [r#"{"bold":true}"#, r#"{"strikethrough":false}"#] {
        core.apply_char_format_native(0, 0, 0, STRUCK_END, props)
            .unwrap();
        assert_eq!(strike_at(&core, 0), (false, 15));
    }
    for (props, enabled) in [
        (r#"{"strikethrough":true,"strikeShape":7}"#, true),
        (r#"{"strikethrough":false}"#, false),
        (r#"{"strikethrough":true}"#, true),
    ] {
        core.apply_char_format_native(0, 0, 0, STRUCK_END, props)
            .unwrap();
        assert_eq!(strike_at(&core, 0), (enabled, 7));
    }
}
