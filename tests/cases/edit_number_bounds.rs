//! 검사 유형: 관계형. 편집 API에 준 숫자가 다른 숫자로 바뀌어 저장되지 않는지 본다.
//! 주석 갱신 2026-12-17T00:20:00+09:00. 직전 커밋 79c2e49df19b6aa97150f6fc165b8a1e91026f0d.
//! 입력은 테스트가 만드는 합성 문서다. 화면 좌표와 글자 모양은 검사하지 않는다.
//!
//! 담을 수 없는 값은 하위 비트만 남기지 않고 읽지 못한 값으로 다뤄 원래 값을 지킨다.
//! 지수 표기는 표준 JSON 숫자이므로 그 값대로 읽는다.

use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn parse(json: &str) -> Value {
    serde_json::from_str(json).expect("JSON")
}

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core
}

fn with_table() -> (DocumentCore, usize, usize) {
    let mut core = blank();
    let table = parse(&core.create_table_native(0, 0, 0, 2, 2).expect("표"));
    let host = table["paraIdx"].as_u64().unwrap() as usize;
    let control = table["controlIdx"].as_u64().unwrap() as usize;
    (core, host, control)
}

#[test]
fn cell_padding_outside_i16_keeps_the_previous_value() {
    let (mut core, host, control) = with_table();
    let padding = |core: &DocumentCore| {
        parse(
            &core
                .get_cell_properties_by_cell_path_native(0, host, &[(control, 0, 0)], 0)
                .unwrap(),
        )["paddingLeft"]
            .clone()
    };
    core.set_cell_properties_native(0, host, control, 0, r#"{"paddingLeft":700}"#)
        .unwrap();
    assert_eq!(padding(&core), 700);
    for value in [70_000, 65_536, 32_768, -32_769] {
        core.set_cell_properties_native(
            0,
            host,
            control,
            0,
            &format!(r#"{{"paddingLeft":{value}}}"#),
        )
        .unwrap();
        assert_eq!(padding(&core), 700, "{value}");
    }
    core.set_cell_properties_native(0, host, control, 0, r#"{"paddingLeft":32767}"#)
        .unwrap();
    assert_eq!(padding(&core), 32_767, "끝값은 그대로 받는다");
}

#[test]
fn shape_rotation_and_corner_rate_do_not_wrap() {
    let mut core = blank();
    let shape = parse(
        &core
            .create_shape_control_native(
                0,
                0,
                0,
                6000,
                3000,
                1000,
                1000,
                false,
                "InFrontOfText",
                "rectangle",
                false,
                false,
                &[],
            )
            .unwrap(),
    );
    let host = shape["paraIdx"].as_u64().unwrap() as usize;
    let control = shape["controlIdx"].as_u64().unwrap() as usize;
    let get = |core: &DocumentCore, key: &str| {
        parse(&core.get_shape_properties_native(0, host, control).unwrap())[key].clone()
    };
    let rounded = get(&core, "roundRate");
    core.set_shape_properties_native(0, host, control, r#"{"rotationAngle":30}"#)
        .unwrap();
    // 종전에는 65536 이 0도, 276 이 20 이 되었다.
    core.set_shape_properties_native(
        0,
        host,
        control,
        r#"{"rotationAngle":65536,"roundRate":276}"#,
    )
    .unwrap();
    assert_eq!(get(&core, "rotationAngle"), 30);
    assert_eq!(get(&core, "roundRate"), rounded);
}

#[test]
fn exponent_numbers_keep_their_value() {
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "가나다").unwrap();
    let size = |core: &DocumentCore| {
        parse(&core.get_char_properties_at_native(0, 0, 0).unwrap())["fontSize"].clone()
    };
    for (written, expected) in [("1200", 1200), ("1.5e3", 1500), ("2E+3", 2000)] {
        core.apply_char_format_native(0, 0, 0, 3, &format!(r#"{{"fontSize":{written}}}"#))
            .unwrap();
        assert_eq!(size(&core), expected, "{written}");
    }
    // 소수부를 버리는 종전 계약은 그대로다.
    core.apply_char_format_native(0, 0, 0, 3, r#"{"fontSize":1300.7}"#)
        .unwrap();
    assert_eq!(size(&core), 1300);
    // i32 를 넘는 지수 값은 읽지 못한 값이다.
    core.apply_char_format_native(0, 0, 0, 3, r#"{"fontSize":1e12}"#)
        .unwrap();
    assert_eq!(size(&core), 1300);
}

#[test]
fn near_zero_exponent_is_zero() {
    let (mut core, host, control) = with_table();
    let padding = |core: &DocumentCore| {
        parse(&core.get_table_properties_native(0, host, control).unwrap())["paddingLeft"].clone()
    };
    core.set_table_properties_native(0, host, control, r#"{"paddingLeft":700}"#)
        .unwrap();
    assert_eq!(padding(&core), 700);
    // 계산 찌꺼기를 JavaScript 가 `1e-7` 로 적은 값이다. 종전에는 1 로 읽었다.
    core.set_table_properties_native(0, host, control, r#"{"paddingLeft":1e-7}"#)
        .unwrap();
    assert_eq!(padding(&core), 0);
}

#[test]
fn section_grid_values_keep_their_sign_and_do_not_wrap() {
    let mut core = blank();
    let get = |core: &DocumentCore| parse(&core.get_section_def_native(0).unwrap());
    core.set_section_def_native(0, r#"{"columnSpacing":-20,"pageNum":7}"#)
        .unwrap();
    assert_eq!(get(&core)["columnSpacing"], -20, "조회한 음수를 되먹인다");
    core.set_section_def_native(0, r#"{"columnSpacing":40000,"pageNum":65543}"#)
        .unwrap();
    assert_eq!(get(&core)["columnSpacing"], -20);
    assert_eq!(get(&core)["pageNum"], 7);
}

#[test]
fn column_count_over_the_stored_width_is_rejected() {
    let mut core = blank();
    core.set_column_def_native(0, 2, 0, true, 1134).unwrap();
    let before = core.export_hwp_native().unwrap();
    for count in [256, 999, u16::MAX] {
        assert!(core.set_column_def_native(0, count, 0, true, 1134).is_err());
    }
    assert_eq!(
        core.export_hwp_native().unwrap(),
        before,
        "실패는 문서를 바꾸지 않는다"
    );
    core.set_column_def_native(0, 255, 0, true, 0).unwrap();
}

#[test]
fn kept_and_exponent_values_survive_saving_twice() {
    let (mut core, host, control) = with_table();
    core.insert_text_in_cell_native(0, host, control, 0, 0, 0, "칸 글")
        .unwrap();
    core.insert_text_native(0, 0, 0, "가나다").unwrap();
    core.apply_char_format_native(0, 0, 0, 3, r#"{"fontSize":1.5e3}"#)
        .unwrap();
    for value in [700, 70_000] {
        core.set_cell_properties_native(
            0,
            host,
            control,
            0,
            &format!(r#"{{"paddingLeft":{value}}}"#),
        )
        .unwrap();
    }
    let state = |core: &DocumentCore| {
        let cell = parse(
            &core
                .get_cell_properties_by_cell_path_native(0, host, &[(control, 0, 0)], 0)
                .unwrap(),
        );
        let text = parse(&core.get_char_properties_at_native(0, 0, 0).unwrap());
        (
            cell["paddingLeft"].clone(),
            text["fontSize"].clone(),
            core.get_text_in_cell_native(0, host, control, 0, 0, 0, 3)
                .unwrap(),
            core.page_count(),
        )
    };
    let edited = state(&core);
    assert_eq!(
        (&edited.0, &edited.1),
        (&Value::from(700), &Value::from(1500))
    );
    // 저장 → 다시 열기 → 재저장 → 다시 열기.
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let first = DocumentCore::from_bytes(&save(&core).unwrap()).unwrap();
        let second = DocumentCore::from_bytes(&save(&first).unwrap()).unwrap();
        assert_eq!(state(&first), edited);
        assert_eq!(state(&second), edited);
    }
}
