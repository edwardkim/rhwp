//! 고정형 회귀. OLE·차트에서 저장한 첫 글자 장식 속성값을 검사한다.
//! 주석 갱신 2026-12-08 01:54 KST. 기준판 13aec302fc.
//! OWPML Core의 DropCapStyleType과 ParaList의 기본값 None이 근거다.
//! 기준판은 두 개체에 DoubleLine을 쓰고도 HWPX를 다시 열면 None을 반환했다.
//! 문서 속성과 저장 XML을 검사하며 쪽 좌표나 인쇄 일치율은 고정하지 않는다.
#![cfg(all(feature = "wasm-api", not(target_arch = "wasm32")))]

use std::io::{Cursor, Read, Write};

use rhwp::model::{control::Control, shape::ShapeObject};
use rhwp::wasm_api::HwpDocument;

const OLE: &[u8] = include_bytes!("../../samples/hwpx/143E433F503322BD33-ole.hwpx");
const CHART: &[u8] = include_bytes!("../fixtures/inline-control-move/chart-before.hwpx");
const SECTION: &str = "Contents/section0.xml";

fn section_xml(bytes: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive
        .by_name(SECTION)
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

fn with_section(bytes: &[u8], xml: &str) -> Vec<u8> {
    let mut input = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let file = input.by_index(i).unwrap();
        if file.name().unwrap() == SECTION {
            output
                .start_file(SECTION, zip::write::SimpleFileOptions::default())
                .unwrap();
            output.write_all(xml.as_bytes()).unwrap();
        } else {
            output.raw_copy_file(file).unwrap();
        }
    }
    output.finish().unwrap().into_inner()
}

fn object(doc: &HwpDocument) -> (u32, u32) {
    doc.document().sections[0].paragraphs.iter().enumerate().find_map(|(para, p)| {
        let ctrl = p.controls.iter().position(|c| matches!(c, Control::Shape(shape) if matches!(shape.as_ref(), ShapeObject::Ole(_))))?;
        Some((para as u32, ctrl as u32))
    }).expect("본문의 OLE 또는 차트")
}

fn style(doc: &HwpDocument) -> String {
    let (p, c) = object(doc);
    let props: serde_json::Value =
        serde_json::from_str(&doc.get_shape_properties(0, p, c).unwrap()).unwrap();
    props["dropCapStyle"].as_str().unwrap().to_owned()
}

fn edit(bytes: &[u8], value: &str) -> HwpDocument {
    let mut doc = HwpDocument::new(bytes).unwrap();
    let (p, c) = object(&doc);
    doc.set_shape_properties(0, p, c, &format!(r#"{{"dropCapStyle":"{value}"}}"#))
        .unwrap();
    assert_eq!(style(&doc), value);
    doc
}

#[test]
fn hwpx_keeps_each_objects_style_on_both_saves() {
    for (bytes, tag) in [(OLE, "ole"), (CHART, "chart")] {
        for value in ["DoubleLine", "TripleLine", "Margin", "None"] {
            let mut doc = edit(bytes, value);
            for round in 1..=2 {
                let saved = doc.export_hwpx().unwrap();
                let xml = section_xml(&saved);
                let tree = roxmltree::Document::parse(&xml).unwrap();
                let node = tree.descendants().find(|n| n.has_tag_name(tag)).unwrap();
                assert_eq!(
                    node.attribute("dropcapstyle"),
                    Some(value),
                    "{tag} XML {round}"
                );
                doc = HwpDocument::new(&saved).unwrap();
                assert_eq!(style(&doc), value, "{tag} HWPX {round}");
            }
        }
    }
}

#[test]
fn both_hwp_exports_keep_the_selected_objects_style_twice() {
    // #4099: 대체 OLE가 있으면 변환기는 그 개체를 선택한다. 기준 표본의 대체 OLE는 None이다.
    let xml = section_xml(CHART);
    let tree = roxmltree::Document::parse(&xml).unwrap();
    let switch = tree
        .descendants()
        .find(|n| n.has_tag_name("switch"))
        .unwrap();
    let chart = switch
        .descendants()
        .find(|n| n.has_tag_name("chart"))
        .unwrap();
    let mut only_chart = xml.clone();
    only_chart.replace_range(switch.range(), &xml[chart.range()]);
    let only_chart = with_section(CHART, &only_chart);
    for value in ["DoubleLine", "TripleLine", "Margin", "None"] {
        for (label, bytes, converted_style) in [
            ("OLE", OLE, value),
            ("차트만", only_chart.as_slice(), value),
            ("대체 OLE 포함", CHART, "None"),
        ] {
            for native in [false, true] {
                let mut doc = edit(bytes, value);
                for round in 1..=2 {
                    let saved = if native {
                        doc.export_hwp_native().unwrap()
                    } else {
                        doc.export_hwp().unwrap()
                    };
                    doc = HwpDocument::new(&saved).unwrap();
                    assert_eq!(
                        style(&doc),
                        if native { value } else { converted_style },
                        "{label} native={native} {round}"
                    );
                }
            }
        }
    }
}

#[test]
fn chart_and_fallback_read_their_own_attributes() {
    let xml = section_xml(CHART);
    let tree = roxmltree::Document::parse(&xml).unwrap();
    let mut edited = xml.clone();
    for (tag, value) in [("ole", "Margin"), ("chart", "TripleLine")] {
        let node = tree.descendants().find(|n| n.has_tag_name(tag)).unwrap();
        let attr = node.attribute_node("dropcapstyle").unwrap();
        // 대체 OLE가 차트 뒤에 있으므로 뒤에서부터 바꾸면 원본 범위를 그대로 쓸 수 있다.
        edited.replace_range(attr.range_value(), value);
    }
    let bytes = with_section(CHART, &edited);
    let mut doc = HwpDocument::new(&bytes).unwrap();
    for _ in 0..2 {
        assert_eq!(style(&doc), "TripleLine");
        let hwp = doc.export_hwp().unwrap();
        assert_eq!(style(&HwpDocument::new(&hwp).unwrap()), "Margin");
        doc = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    }
}

#[test]
fn missing_or_unrecognized_attributes_default_to_none() {
    for bytes in [OLE, CHART] {
        let xml = section_xml(bytes);
        for replacement in [
            "",
            r#" dropcapstyle="Unknown""#,
            r#" dropcapstyle="doubleLine""#,
        ] {
            let changed = xml.replace(r#" dropcapstyle="None""#, replacement);
            assert_ne!(changed, xml);
            let doc = HwpDocument::new(&with_section(bytes, &changed)).unwrap();
            assert_eq!(style(&doc), "None");
        }
    }
}
