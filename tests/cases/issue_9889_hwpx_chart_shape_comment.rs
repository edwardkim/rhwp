//! 관계형: HWPX 차트의 개체 설명을 고친 뒤 저장본 `<hp:chart>` 의 `<hp:shapeComment>` 와 다시 연 설명을 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9889] HWPX 파서는 `<hp:chart>` 의 `<hp:shapeComment>` 를 개체 설명으로 읽는다.
//! 쓰기는 `<hp:ole>` 에만 설명을 쓰고 `<hp:chart>` 재방출(#3546)에서는 빠뜨려,
//! HWPX 원본 차트의 설명이 HWPX 저장에서 사라졌다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::ShapeObject;

/// 본문 문단 0에 차트 하나 (#3546 표본)
const ONE_CHART: &str = "tests/fixtures/inline-control-move/chart-before.hwpx";
/// 표 셀·중첩 표·글상자에 차트 넷
const CONTAINER_CHARTS: &str = "tests/fixtures/container_charts/container-charts.hwpx";

const DESCRIPTION: &str = "분기별 매출 차트";

fn open(rel: &str) -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
        .unwrap_or_else(|e| panic!("read {rel}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("표본 열기")
}

fn section_xml(hwpx: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(hwpx)).expect("zip");
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .expect("section0.xml")
        .read_to_string(&mut xml)
        .expect("utf-8");
    xml
}

/// 저장본의 `<hp:chart ...>...</hp:chart>` 요소들
fn chart_elements(xml: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<hp:chart ") {
        let end = start + rest[start..].find("</hp:chart>").expect("차트 끝") + "</hp:chart>".len();
        out.push(&rest[start..end]);
        rest = &rest[end..];
    }
    out
}

/// 본문 문단 0의 차트 컨트롤 번호
fn body_chart_index(core: &DocumentCore) -> usize {
    core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|c| matches!(c, Control::Shape(s) if matches!(&**s, ShapeObject::Ole(o) if o.chart_id_ref.is_some())))
        .expect("본문 차트")
}

/// 표 셀 0의 첫 차트: (표 컨트롤, 셀 문단, 셀 안 컨트롤)
fn first_cell_chart(core: &DocumentCore) -> (usize, usize, usize) {
    let para = &core.document().sections[0].paragraphs[0];
    for (table_index, control) in para.controls.iter().enumerate() {
        let Control::Table(table) = control else {
            continue;
        };
        for (cell_para, paragraph) in table.cells[0].paragraphs.iter().enumerate() {
            for (inner, control) in paragraph.controls.iter().enumerate() {
                if matches!(control, Control::Shape(s) if matches!(&**s, ShapeObject::Ole(o) if o.chart_id_ref.is_some()))
                {
                    return (table_index, cell_para, inner);
                }
            }
        }
    }
    panic!("셀 0 차트 없음")
}

fn description_of(control: &Control) -> String {
    match control {
        Control::Shape(shape) => shape.common().description.clone(),
        other => panic!("도형이 아님: {other:?}"),
    }
}

#[test]
fn body_chart_description_survives_hwpx_save() {
    let mut core = open(ONE_CHART);
    let index = body_chart_index(&core);
    core.set_shape_properties_native(
        0,
        0,
        index,
        &format!(r#"{{"description":"{DESCRIPTION}"}}"#),
    )
    .expect("설명 쓰기");

    let saved = core.export_hwpx_native().expect("HWPX 저장");
    let xml = section_xml(&saved);
    let charts = chart_elements(&xml);
    assert_eq!(charts.len(), 1, "{xml}");
    assert!(
        charts[0].ends_with(&format!(
            "<hp:outMargin left=\"0\" right=\"0\" top=\"0\" bottom=\"0\"/><hp:shapeComment>{DESCRIPTION}</hp:shapeComment></hp:chart>"
        )),
        "설명은 outMargin 뒤 차트 끝에: {}",
        charts[0]
    );

    let reopened = DocumentCore::from_bytes(&saved).expect("다시 열기");
    let control = &reopened.document().sections[0].paragraphs[0].controls[index];
    assert_eq!(description_of(control), DESCRIPTION);
}

#[test]
fn cell_chart_description_survives_hwpx_save() {
    let mut core = open(CONTAINER_CHARTS);
    let (table, cell_para, inner) = first_cell_chart(&core);
    let path = format!(r#"[{{"controlIndex":{table},"cellIndex":0,"cellParaIndex":{cell_para}}}]"#);
    core.set_cell_shape_properties_by_path_native(
        0,
        0,
        &path,
        inner,
        &format!(r#"{{"description":"{DESCRIPTION}"}}"#),
    )
    .expect("셀 차트 설명 쓰기");

    let saved = core.export_hwpx_native().expect("HWPX 저장");
    let reopened = DocumentCore::from_bytes(&saved).expect("다시 열기");
    let Control::Table(table) = &reopened.document().sections[0].paragraphs[0].controls[table]
    else {
        panic!("표가 아님")
    };
    assert_eq!(
        description_of(&table.cells[0].paragraphs[cell_para].controls[inner]),
        DESCRIPTION
    );
}

#[test]
fn chart_without_description_writes_no_shape_comment() {
    let core = open(CONTAINER_CHARTS);
    let saved = core.export_hwpx_native().expect("HWPX 저장");
    let xml = section_xml(&saved);
    let charts = chart_elements(&xml);
    assert!(!charts.is_empty());
    for chart in charts {
        assert!(!chart.contains("shapeComment"), "{chart}");
    }
}
