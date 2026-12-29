//! 검사 유형: 관계형. HWPX 문서에 표를 넣고 HWP로 저장했을 때와 HWPX로 저장했을 때, 다시 연 배치가 같은지 본다.
//! 주석 갱신 2026-12-29T22:21:00+09:00. #11139 본문 위치와 #11107 큰 표의 소속 쪽을 보강했다.

use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;

const CACTUS: &str = "hwpx/korean-public-institutions/nihhs-grafted-cactus-2025.hwpx";

fn with_two_tables(name: &str) -> HwpDocument {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    doc.create_table_native(0, 6, 2, 2, 2).unwrap();
    doc.create_table_native(0, 6, 1, 2, 2).unwrap();
    doc
}

/// 본문 문단마다 첫 줄의 저장 위치.
fn first_line_positions(doc: &HwpDocument) -> Vec<Option<i32>> {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .map(|para| para.line_segs.first().map(|line| line.vertical_pos))
        .collect()
}

/// 앱의 HWP 저장(`exportHwp`)이 쓰는 경로다. 표에 HWP 원본 데이터가 생겨도 표 높이를 빼지 않는다.
#[test]
fn paragraphs_below_an_inserted_table_reopen_at_the_same_place_from_hwp_and_hwpx() {
    let doc = with_two_tables(CACTUS);
    let from_hwp =
        HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let from_hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    assert_eq!(from_hwp.page_count(), from_hwpx.page_count(), "쪽수");
    assert_eq!(
        first_line_positions(&from_hwp),
        first_line_positions(&from_hwpx),
        "문단 위치"
    );
}

/// 한글 2024 인쇄는 넣은 표 두 개와 제조업소 현황 표를 모두 1쪽에 둔다.
/// 넣은 표의 높이가 빠지면 표 위아래 여백이 어긋나 제조업소 현황 표가 2쪽으로 밀린다.
#[test]
fn following_table_stays_on_the_first_page_after_reopening_from_hwp() {
    let path = format!(
        "{}/samples/issue6035/2804253_cosmetics_gmp_checklist.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let created: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 2, 2, 2).unwrap()).unwrap();
    let index = |key: &str| created[key].as_u64().unwrap() as usize;
    doc.copy_control_native(0, index("paraIdx"), &[], index("controlIdx"))
        .unwrap();
    doc.paste_control_native(0, 0, 1).unwrap();
    let reopened =
        HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let first_page = reopened.dump_page_items(Some(0));
    assert!(
        first_page.contains("Table          pi=13"),
        "제조업소 현황 표가 1쪽에 없음:\n{first_page}"
    );
}

/// 저장 줄이 없는 문서의 새 빈 표는 만들 때 어림한 높이보다 크게 그려진다. 한글 2024도 36px로 그린다.
#[test]
fn new_empty_table_is_saved_with_its_drawn_height() {
    let path = format!(
        "{}/samples/issue10147/peer-command-case.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    doc.create_table_native(0, 0, 1, 2, 2).unwrap();
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        let height = reopened.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|para| &para.controls)
            .find_map(|control| match control {
                Control::Table(table) => Some(table.common.height),
                _ => None,
            })
            .unwrap();
        assert!((2690..=2705).contains(&height), "{kind}: {height}");
    }
}

/// 표만 다음 쪽으로 가고 뒤 글은 앞 쪽에 남는 배치다. 한글 2024 인쇄도 뒤 글 여섯 줄을 1쪽에 둔다.
#[test]
fn text_stays_on_the_page_when_only_the_table_moves_to_the_next_page() {
    let path = format!(
        "{}/samples/issue9387/repro33.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let edited_first_page = |doc: &HwpDocument| {
        doc.dump_page_items(Some(0))
            .lines()
            .filter(|line| line.contains("FullParagraph"))
            .count()
    };
    doc.insert_equation_native(0, 0, 1, "a+b", 1000, 0).unwrap();
    let expected = edited_first_page(&doc);
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(edited_first_page(&reopened), expected, "{kind}");
    }
}

/// 붙인 표의 임시 줄(높이 400)은 원본 저장 위치가 아니다. 한글 2024 인쇄도 93쪽이다.
#[test]
fn pasted_table_keeps_the_page_count_after_reopening() {
    let path = format!(
        "{}/samples/issue10204/special_education_statistics_guide_2026.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let created: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 1, 2, 2, 2).unwrap()).unwrap();
    let index = |key: &str| created[key].as_u64().unwrap() as usize;
    doc.copy_control_native(0, index("paraIdx"), &[], index("controlIdx"))
        .unwrap();
    doc.paste_control_native(0, 1, 1).unwrap();
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.page_count(), 93, "{kind}");
    }
}

/// 쪽에 걸쳐 나뉜 표 뒤의 연락처 표다. 한글 2024 인쇄는 연락처 표를 7쪽에 그린다.
#[test]
fn table_after_a_split_table_stays_on_its_page() {
    let path = format!(
        "{}/samples/issue9272/trade-remedy-decree-table-tail-empty-lines.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    doc.insert_equation_native(0, 0, 1, "a+b", 1000, 0).unwrap();
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        assert!(
            reopened.dump_page_items(Some(6)).contains("pi=43 "),
            "{kind}: 연락처 표가 7쪽에 없음"
        );
    }
}

/// 원본은 글줄이 자기 표 아래에 있다. 한글 2024 인쇄도 "T4"를 넷째 표와 다섯째 표 사이에 둔다.
/// 줄을 다시 쌓으면서 표 앞으로 옮기면 "T4"가 다섯째 표 안에 겹쳐 그려진다.
#[test]
fn text_line_below_its_table_stays_below_it_after_reopening() {
    let path = format!(
        "{}/samples/table_merged_grid_column_boundaries.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let text_top = |doc: &HwpDocument| {
        let layout: serde_json::Value =
            serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
        layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|run| run["text"].as_str().unwrap().trim() == "T4")
            .and_then(|run| run["y"].as_f64())
            .unwrap()
    };
    doc.insert_equation_native(0, 0, 1, "a+b", 1000, 0).unwrap();
    let expected = text_top(&doc);
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let top = text_top(&HwpDocument::from_bytes(&bytes).unwrap());
        assert!((top - expected).abs() < 0.5, "{kind}: {top} != {expected}");
    }
}

/// 문서 맨 앞에 표를 두 개 넣는다.
fn with_two_leading_tables(name: &str) -> HwpDocument {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    doc.create_table_native(0, 0, 0, 2, 2).unwrap();
    doc.create_table_native(0, 2, 0, 2, 2).unwrap();
    doc
}

/// 한글 2024 인쇄는 2쪽이다. 글이 없는 표 문단의 줄까지 표 아래로 옮기면 1쪽으로 줄어든다.
#[test]
fn table_without_host_text_keeps_the_page_count_after_reopening() {
    let doc = with_two_leading_tables("issue8855/36388005-host-below-header-table.hwpx");
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.page_count(), 2, "{kind}");
    }
}

/// 원본의 다음 문단은 아래로 떨어진 표 위의 빈 공간에 있다. 그 표의 높이를 더하면 마지막 "붙임" 줄이
/// 1쪽 용지 밖에 그려진다. 한글 2024 인쇄는 2쪽이다.
#[test]
fn text_above_an_offset_table_does_not_move_below_it_after_reopening() {
    let doc = with_two_leading_tables("issue4599/36374873_night_guard_log.hwpx");
    let reopened =
        HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    assert_eq!(reopened.page_count(), 2);
}

/// 아래로 떨어진 첫 표 위의 틈에 둘째 표의 문단이 있고, 그 뒤 글은 첫 표 아래에 있다. 한글 2024 인쇄는
/// 두 표를 겹쳐 둔다(둘째 표 310px, 뒤 글 627px). 첫 표의 높이가 빠지면 둘째 표가 첫 표 아래로 밀린다.
#[test]
fn text_below_an_offset_table_keeps_the_table_height_after_reopening() {
    for name in [
        "float-table-crosses-band-first-allows-overlap",
        "float-table-crosses-band-next-page",
        "float-table-crosses-band-not-restricted",
        "float-tables-side-by-side",
    ] {
        let path = format!(
            "{}/samples/issue10691/{name}.hwpx",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        doc.insert_equation_native(0, 0, 1, "a+b", 1000, 0).unwrap();
        let reopened =
            HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
        assert_eq!(
            first_line_positions(&reopened),
            first_line_positions(&doc),
            "{name}"
        );
        for page in 0..doc.page_count() {
            assert_eq!(
                reopened.get_page_control_layout_native(page).unwrap(),
                doc.get_page_control_layout_native(page).unwrap(),
                "{name} {page}쪽"
            );
        }
    }
}

/// #11107 새 표의 높이를 빼면 원래 본문에 있던 큰 표가 첫 쪽에 붙는다.
/// 한글 2024 인쇄본에서 표는 둘째 쪽의 본문 시작에 있다.
#[test]
fn inserted_tables_reserve_space_before_a_saved_inline_table() {
    let doc = with_two_leading_tables("docs1269/2620875.hwpx");
    for (kind, bytes) in [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.page_count(), 2, "{kind}");
        let page: serde_json::Value =
            serde_json::from_str(&reopened.get_page_control_layout_native(1).unwrap()).unwrap();
        assert!(
            page["controls"]
                .as_array()
                .unwrap()
                .iter()
                .any(|control| control["type"] == "table" && control["paraIdx"] == 4),
            "{kind}"
        );
    }
}

/// 표 안 글을 제외하고 첫 쪽의 본문 문단 위끝을 구한다.
fn first_page_text_y(doc: &HwpDocument, para: usize) -> f64 {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|run| run.get("parentParaIdx").is_none() && run["paraIdx"] == para)
        .unwrap_or_else(|| panic!("첫 쪽의 본문 문단 {para} 없음"))["y"]
        .as_f64()
        .unwrap()
}

/// #11139 두 표를 넣은 뒤 저장 형식에 관계없이 편집 화면의 본문 위치를 유지한다.
/// #10425는 선언 높이가 실제 행보다 큰 표, #10691은 뒤 표만 다음 쪽으로 넘어간다.
/// 나머지 두 문서는 새 표 뒤의 10pt 문단에 옛 12pt 줄 기록이 남아 있다.
#[test]
fn following_text_keeps_its_position_after_reopening_in_both_formats() {
    for (name, para) in [
        ("issue10425/s29-emptyrow-two.hwpx", 5),
        ("issue10691/float-table-crosses-band-zero-offset.hwpx", 12),
        ("task2093/saved_single_line_spacing_after.hwpx", 5),
        ("issue3751/vpos_reset_midparagraph_fit.hwpx", 5),
    ] {
        let doc = with_two_leading_tables(name);
        let expected = first_page_text_y(&doc, para);
        for (kind, bytes) in [
            ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
            ("HWPX", doc.export_hwpx_native().unwrap()),
        ] {
            let reopened = HwpDocument::from_bytes(&bytes).unwrap();
            assert_eq!(reopened.page_count(), doc.page_count(), "{name} {kind}");
            let actual = first_page_text_y(&reopened, para);
            assert!(
                (actual - expected).abs() <= 1.0,
                "{name} {kind} {actual} / {expected}"
            );
        }
    }
}
