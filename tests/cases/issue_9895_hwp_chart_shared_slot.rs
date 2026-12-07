//! 관계형: 붙여넣어 BinData 칸을 같이 쓰는 HWP5 차트를 편집한 뒤 두 차트의 값, 칸 수, HWP 저장본을 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9895] 같은 문서 안에 붙여넣은 차트 OLE 는 원본의 `bin_data_id` 를 그대로 써서
//! 두 차트가 BinData 칸 하나를 같이 쓴다. 차트 데이터 편집은 그 칸을 제자리에서 바꿔
//! 다른 차트도 함께 바뀌었다. 칸을 같이 쓰면 편집한 차트만 새 칸으로 옮긴다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::queries::chart_extract::collect_charts;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

/// 본문 문단 0 컨트롤 2가 OLE 차트, BinData 1개 (#7406 표본)
const OLE_CHART: &str = "samples/issue7406/7406_OLE__CHART.hwp";
/// 첫 계열 첫 값 (원본)
const ORIGINAL: &str = "0.58630000000000004";
const PNG: &str = "samples/issue2020/issue2020_actual_fsc_font_region.png";

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
        .unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn open(rel: &str) -> DocumentCore {
    DocumentCore::from_bytes(&read(rel)).expect("표본 열기")
}

/// 차트를 복사해 문단 0 맨 앞에 붙여넣는다. 차트 둘이 BinData 칸 하나를 같이 쓴다.
fn paste_copy(core: &mut DocumentCore) {
    let control = collect_charts(core.document())[0].control;
    core.copy_control_native(0, 0, &[], control)
        .expect("차트 복사");
    core.paste_internal_native(0, 0, 0).expect("차트 붙여넣기");
}

fn pasted() -> DocumentCore {
    let mut core = open(OLE_CHART);
    paste_copy(&mut core);
    assert_eq!(first_values(&core), [ORIGINAL, ORIGINAL]);
    assert_eq!(bin_count(&core), 1, "붙여넣은 차트는 칸을 같이 쓴다");
    core
}

/// 차트마다 첫 계열의 첫 값
fn first_values(core: &DocumentCore) -> Vec<String> {
    (0..collect_charts(core.document()).len())
        .map(|index| {
            let raw = core
                .get_chart_data_by_index_native(index)
                .expect("차트 읽기");
            let data: serde_json::Value = serde_json::from_str(&raw).expect("차트 JSON");
            data["series"][0]["values"][0]
                .as_str()
                .expect("값 문자열")
                .to_string()
        })
        .collect()
}

fn bin_count(core: &DocumentCore) -> usize {
    core.document().bin_data_content.len()
}

/// 차트 `index` 의 첫 계열 첫 값을 `value` 로 바꾼다.
fn set_first_value(
    core: &mut DocumentCore,
    index: usize,
    value: &str,
    dry_run: bool,
) -> serde_json::Value {
    let raw = core
        .get_chart_data_by_index_native(index)
        .expect("차트 읽기");
    let data: serde_json::Value = serde_json::from_str(&raw).expect("차트 JSON");
    let mut series: Vec<serde_json::Value> = data["series"]
        .as_array()
        .expect("계열")
        .iter()
        .map(|s| serde_json::json!({ "values": s["values"] }))
        .collect();
    series[0]["values"][0] = serde_json::json!(value);
    let edits = serde_json::json!({ "series": series, "dryRun": dry_run }).to_string();
    let response = core
        .set_chart_data_by_index_native(index, &edits)
        .expect("차트 편집");
    let response: serde_json::Value = serde_json::from_str(&response).expect("응답 JSON");
    assert_eq!(response["ok"], true, "{response}");
    response
}

fn reopen_hwp(core: &DocumentCore) -> DocumentCore {
    DocumentCore::from_bytes(&core.export_hwp_native().expect("HWP 저장")).expect("다시 열기")
}

#[test]
fn editing_the_pasted_chart_keeps_the_original() {
    let mut core = pasted();
    set_first_value(&mut core, 1, "17", false);
    assert_eq!(first_values(&core), [ORIGINAL, "17"]);
    assert_eq!(bin_count(&core), 2, "편집한 차트만 새 칸으로 옮긴다");

    let reopened = reopen_hwp(&core);
    assert_eq!(first_values(&reopened), [ORIGINAL, "17"]);
    let again = reopen_hwp(&reopened);
    assert_eq!(first_values(&again), [ORIGINAL, "17"]);
    assert_eq!(bin_count(&again), 2);
}

#[test]
fn a_chart_with_its_own_slot_is_edited_in_place() {
    // 붙여넣지 않은 차트는 지금처럼 제자리에서 바뀐다.
    let mut core = open(OLE_CHART);
    set_first_value(&mut core, 0, "17", false);
    assert_eq!(first_values(&core), ["17"]);
    assert_eq!(bin_count(&core), 1);

    // 옮긴 뒤에는 두 차트 모두 제 칸을 쓴다. 다시 바꿔도 칸이 늘지 않는다.
    let mut core = pasted();
    set_first_value(&mut core, 1, "17", false);
    set_first_value(&mut core, 1, "18", false);
    set_first_value(&mut core, 0, "5", false);
    assert_eq!(first_values(&core), ["5", "18"]);
    assert_eq!(bin_count(&core), 2);
    assert_eq!(first_values(&reopen_hwp(&core)), ["5", "18"]);
}

#[test]
fn dry_run_and_undo_leave_the_shared_slot() {
    let mut core = pasted();
    let response = set_first_value(&mut core, 1, "17", true);
    assert_eq!(response["wrote"], serde_json::json!([]));
    assert_eq!(first_values(&core), [ORIGINAL, ORIGINAL]);
    assert_eq!(bin_count(&core), 1, "dryRun 은 칸을 만들지 않는다");

    let before = core.save_snapshot_native();
    set_first_value(&mut core, 1, "17", false);
    let after = core.save_snapshot_native();
    core.restore_snapshot_native(before).expect("되돌리기");
    assert_eq!(first_values(&core), [ORIGINAL, ORIGINAL]);
    assert_eq!(bin_count(&core), 1);
    core.restore_snapshot_native(after).expect("다시 하기");
    assert_eq!(first_values(&core), [ORIGINAL, "17"]);
    assert_eq!(bin_count(&core), 2);
}

#[test]
fn the_new_slot_follows_other_bin_data() {
    // 그림이 먼저 칸을 차지한 문서: 새 칸은 그 뒤에 붙고 그림 바이트는 그대로다.
    let png = read(PNG);
    let mut core = open(OLE_CHART);
    core.insert_picture_native(
        0,
        0,
        0,
        &[],
        &png,
        4600,
        2680,
        460,
        268,
        "png",
        "",
        None,
        None,
    )
    .expect("그림 넣기");
    paste_copy(&mut core);
    assert_eq!(bin_count(&core), 2);

    set_first_value(&mut core, 1, "17", false);
    assert_eq!(first_values(&core), [ORIGINAL, "17"]);
    let reopened = reopen_hwp(&core);
    assert_eq!(first_values(&reopened), [ORIGINAL, "17"]);
    let slots: Vec<(String, usize)> = reopened
        .document()
        .bin_data_content
        .iter()
        .map(|bin| (bin.extension.clone(), bin.data.load().len()))
        .collect();
    assert_eq!(slots.len(), 3, "{slots:?}");
    assert_eq!(slots[1], ("png".to_string(), png.len()), "{slots:?}");
}

#[test]
fn deleting_the_original_after_the_edit_keeps_the_pasted_chart() {
    // #9878 정리와 함께: 원본 차트를 지우면 원본 칸만 저장에서 빠진다.
    let mut core = pasted();
    set_first_value(&mut core, 1, "17", false);
    let original = collect_charts(core.document())[0].clone();
    assert!(original.container.is_empty());
    assert!(matches!(
        core.document().sections[0].paragraphs[original.paragraph].controls[original.control],
        Control::Shape(_)
    ));
    core.delete_shape_control_native(0, original.paragraph, original.control)
        .expect("원본 차트 지우기");
    assert_eq!(first_values(&core), ["17"]);

    let reopened = reopen_hwp(&core);
    assert_eq!(first_values(&reopened), ["17"]);
    assert_eq!(bin_count(&reopened), 1);
}
