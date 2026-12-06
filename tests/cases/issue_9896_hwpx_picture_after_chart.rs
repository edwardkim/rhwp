//! 관계형: 차트가 있는 HWPX 문서에 넣은 그림을 HWPX로 저장해 본문 `<hp:pic>`, 다시 연 그림 바이트, 차트를 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9896] HWPX 파서는 차트 파트(60000+N)를 `bin_data_content` 끝에 `bin_data_list` 항목
//! 없이 붙인다. 그 뒤에 넣은 그림의 `bin_data_id`(내용 위치)는 HWPX 저장기의 순번 축
//! (`bin_data_list` 차례)과 어긋나, 참조를 찾지 못한 `<hp:pic>` 이 저장에서 빠졌다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;
use std::path::Path;

use rhwp::document_core::queries::chart_extract::collect_charts;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

/// OLE 차트 하나(본문 문단 0 컨트롤 2), `Chart/chart1.xml` (#7406 표본)
const CHART_HWPX: &str = "samples/issue7406/7406_OLE__CHART.hwpx";
/// 차트 없는 HWPX
const PLAIN_HWPX: &str = "samples/issue5874/italic-repro.hwpx";
const PNG_A: &str = "samples/issue2020/issue2020_actual_fsc_font_region.png";
const PNG_B: &str = "samples/issue2020/issue2020_actual_bokhak_circle_position_region.png";

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
        .unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn open_bytes(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("문서 열기")
}

/// 본문 그림마다(문서 차례) 그 그림이 가리키는 바이트
fn picture_bytes(core: &DocumentCore) -> Vec<Vec<u8>> {
    core.document()
        .sections
        .iter()
        .flat_map(|section| section.paragraphs.iter())
        .flat_map(|paragraph| paragraph.controls.iter())
        .filter_map(|control| match control {
            Control::Picture(picture) => Some(picture.image_attr.bin_data_id),
            _ => None,
        })
        .map(|id| {
            core.get_bin_data_image_data_native(id)
                .expect("그림 바이트")
        })
        .collect()
}

fn insert(core: &mut DocumentCore, png: &[u8]) {
    core.insert_picture_native(
        0,
        0,
        0,
        &[],
        png,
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
}

fn section_xml(hwpx: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(hwpx)).expect("zip");
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .expect("section0.xml")
        .read_to_string(&mut xml)
        .expect("section0.xml 읽기");
    xml
}

fn first_chart_values(core: &DocumentCore) -> Vec<serde_json::Value> {
    (0..collect_charts(core.document()).len())
        .map(|index| {
            let raw = core
                .get_chart_data_by_index_native(index)
                .expect("차트 읽기");
            let data: serde_json::Value = serde_json::from_str(&raw).expect("차트 JSON");
            data["series"][0]["values"].clone()
        })
        .collect()
}

#[test]
fn a_picture_inserted_after_a_chart_survives_hwpx_save() {
    let png = read(PNG_A);
    let mut core = open_bytes(&read(CHART_HWPX));
    let charts = first_chart_values(&core);
    assert_eq!(charts.len(), 1);
    insert(&mut core, &png);
    assert_eq!(picture_bytes(&core), std::slice::from_ref(&png));

    let saved = core.export_hwpx_native().expect("HWPX 저장");
    assert_eq!(section_xml(&saved).matches("<hp:pic").count(), 1);
    let reopened = open_bytes(&saved);
    assert_eq!(picture_bytes(&reopened), std::slice::from_ref(&png));
    assert_eq!(first_chart_values(&reopened), charts, "차트는 그대로다");

    let again = open_bytes(&reopened.export_hwpx_native().expect("두 번째 저장"));
    assert_eq!(picture_bytes(&again), [png]);
    assert_eq!(first_chart_values(&again), charts);
}

#[test]
fn two_pictures_after_a_chart_keep_their_own_images() {
    let (a, b) = (read(PNG_A), read(PNG_B));
    assert_ne!(a, b);
    let mut core = open_bytes(&read(CHART_HWPX));
    insert(&mut core, &a);
    insert(&mut core, &b);
    let live = picture_bytes(&core);
    assert_eq!(live.len(), 2);

    let saved = core.export_hwpx_native().expect("HWPX 저장");
    assert_eq!(section_xml(&saved).matches("<hp:pic").count(), 2);
    assert_eq!(
        picture_bytes(&open_bytes(&saved)),
        live,
        "그림마다 제 이미지를 가리킨다"
    );
}

#[test]
fn pictures_in_a_document_without_charts_are_unchanged() {
    let (a, b) = (read(PNG_A), read(PNG_B));
    let mut core = open_bytes(&read(PLAIN_HWPX));
    insert(&mut core, &a);
    insert(&mut core, &b);
    let live = picture_bytes(&core);
    let saved = core.export_hwpx_native().expect("HWPX 저장");
    assert_eq!(section_xml(&saved).matches("<hp:pic").count(), 2);
    assert_eq!(picture_bytes(&open_bytes(&saved)), live);
}
