//! 관계형·고정형: 수식 캡션의 저장 필드, 문단 내용, CTRL_HEADER와 첫 자식의 관계.
//! 주석 갱신: 2026-12-07T22:26:03+09:00.
//! 기준: 시장구조조사 원본 ViewText/Section0의 HHI 수식 LIST_HEADER와 빈 캡션 문단.
//! samples/equation-lim.hwp는 캡션 없는 수식의 기준 바이트와 손상 비트 재현에 사용한다.
//! BodyText에도 같은 위치에 캡션이 있다. 화면 좌표나 시각 일치율을 검사하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::parser::{cfb_reader::CfbReader, record::Record, tags};
use rhwp::wasm_api::HwpDocument;

const SAMPLE: &str =
    "samples/task2070/1130000-201900011_D0150004-1-002_2017년기준 시장구조조사.hwp";

fn open() -> HwpDocument {
    let bytes =
        std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).unwrap();
    HwpDocument::from_bytes(&bytes).unwrap()
}

fn assert_model(doc: &HwpDocument) {
    let equations: Vec<_> = doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .filter_map(|c| match c {
            Control::Equation(eq) => Some(eq),
            _ => None,
        })
        .collect();
    assert_eq!(equations.len(), 6);
    for (i, eq) in equations.iter().enumerate() {
        let ir = serde_json::to_value(eq).unwrap();
        let caption = &ir["caption"];
        if i == 1 {
            assert!(eq.script.starts_with("HHI="));
            assert!(caption.is_object(), "missing HHI equation caption");
            assert_eq!(caption["direction"], "Right");
            assert_eq!(caption["vert_align"], "Center");
            assert_eq!(caption["width"], 8504);
            assert_eq!(caption["spacing"], 0);
            assert_eq!(caption["max_width"], 8504);
            assert_eq!(caption["include_margin"], false);
            let paragraphs = caption["paragraphs"].as_array().unwrap();
            assert_eq!(paragraphs.len(), 1);
            assert_eq!(paragraphs[0]["text"], "");
        } else {
            assert!(caption.is_null());
        }
    }
}

fn assert_hwp_records(bytes: &[u8]) {
    let mut cfb = CfbReader::open(bytes).unwrap();
    let compressed = cfb.read_file_header().unwrap()[36] & 1 != 0;
    let section = cfb.read_body_text_section(0, compressed, false).unwrap();
    let records = Record::read_all(&section).unwrap();
    let mut flags = Vec::new();
    for (index, header) in records.iter().enumerate() {
        if header.tag_id != tags::HWPTAG_CTRL_HEADER || !header.data.starts_with(b"deqe") {
            continue;
        }
        let attr = u32::from_le_bytes(header.data[4..8].try_into().unwrap());
        let captioned = attr & (1 << 29) != 0;
        flags.push(captioned);
        let first = &records[index + 1];
        assert_eq!(first.level, header.level + 1);
        assert_eq!(
            first.tag_id,
            if captioned {
                tags::HWPTAG_LIST_HEADER
            } else {
                tags::HWPTAG_EQEDIT
            }
        );
    }
    assert_eq!(flags, [false, true, false, false, false, false]);
}

#[test]
fn original_equation_caption() {
    assert_model(&open());
}

#[test]
fn edited_hwp_record_order() {
    let mut doc = open();
    doc.insert_text_native(0, 0, 0, "X").unwrap();
    assert_hwp_records(&doc.export_hwp_native().unwrap());
}

#[test]
fn equation_captions_survive_two_edited_saves_per_format() {
    for format in ["export_hwp", "export_hwp_native", "export_hwpx"] {
        let mut doc = open();
        for _ in 0..2 {
            doc.insert_text_native(0, 0, 0, "X").unwrap();
            let bytes = match format {
                "export_hwp" => doc.export_hwp().unwrap(),
                "export_hwp_native" => doc.export_hwp_native().unwrap(),
                "export_hwpx" => doc.export_hwpx().unwrap(),
                _ => unreachable!(),
            };
            if format != "export_hwpx" {
                assert_hwp_records(&bytes);
            }
            doc = HwpDocument::from_bytes(&bytes).unwrap();
            assert_model(&doc);
        }
    }
}

const CAPTIONLESS: &[u8] = include_bytes!("../../samples/equation-lim.hwp");

fn body(bytes: &[u8]) -> Vec<u8> {
    let mut cfb = CfbReader::open(bytes).unwrap();
    cfb.read_body_text_section(0, true, false).unwrap()
}

fn equation_header(records: &[Record]) -> usize {
    records
        .iter()
        .position(|r| r.tag_id == tags::HWPTAG_CTRL_HEADER && r.data.starts_with(b"deqe"))
        .unwrap()
}

fn damaged_input() -> Vec<u8> {
    use std::io::{Cursor, Write};

    let mut section = Record::read_all(&body(CAPTIONLESS)).unwrap();
    let i = equation_header(&section);
    assert_eq!(section[i].data[7] & 0x20, 0);
    assert_eq!(section[i + 1].tag_id, tags::HWPTAG_EQEDIT);
    section[i].data[7] |= 0x20; // CTRL_HEADER attr bit 29
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder
        .write_all(&rhwp::serializer::record_writer::write_records(&section))
        .unwrap();
    let mut cfb = cfb::CompoundFile::open(Cursor::new(CAPTIONLESS.to_vec())).unwrap();
    cfb.create_stream("/BodyText/Section0")
        .unwrap()
        .write_all(&encoder.finish().unwrap())
        .unwrap();
    cfb.into_inner().into_inner()
}

fn assert_repaired(bytes: &[u8]) {
    let records = Record::read_all(&body(bytes)).unwrap();
    let i = equation_header(&records);
    assert_eq!(records[i].data[7] & 0x20, 0);
    assert_eq!(records[i + 1].tag_id, tags::HWPTAG_EQEDIT);
    assert_eq!(records[i + 1].level, records[i].level + 1);
}

#[test]
fn edited_hwp_saves_clear_a_caption_bit_without_a_list_header() {
    let mut doc = HwpDocument::from_bytes(&damaged_input()).unwrap();
    doc.insert_text_native(0, 0, 0, "X").unwrap();
    assert_repaired(&doc.export_hwp().unwrap());
    assert_repaired(&doc.export_hwp_native().unwrap());
}

#[test]
fn unedited_hwp_saves_preserve_valid_section_bytes() {
    let captionless = HwpDocument::from_bytes(CAPTIONLESS).unwrap();
    let captioned = open();
    for (doc, original) in [
        (&captionless, body(CAPTIONLESS)),
        (
            &captioned,
            captioned.document().sections[0].raw_stream.clone().unwrap(),
        ),
    ] {
        assert!(doc.document().sections[0].raw_provenance_permits_reuse());
        assert_eq!(body(&doc.export_hwp().unwrap()), original);
        assert_eq!(body(&doc.export_hwp_native().unwrap()), original);
    }
}

#[test]
fn equation_record_bytes_and_direct_ctrl_data_order() {
    use rhwp::serializer::{control::serialize_control, record_writer::write_records};

    let doc = HwpDocument::from_bytes(CAPTIONLESS).unwrap();
    let eq = doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .find(|c| matches!(c, Control::Equation(_)))
        .unwrap();
    let source = Record::read_all(&body(CAPTIONLESS)).unwrap();
    let i = equation_header(&source);
    let level = source[i].level;
    let data: &[u8] = &[0x11, 0x22, 0x33, 0x44];
    for extra in [None, Some(data)] {
        let mut expected = vec![source[i].clone()];
        if let Some(bytes) = extra {
            expected.push(Record {
                tag_id: tags::HWPTAG_CTRL_DATA,
                level: level + 1,
                size: bytes.len() as u32,
                data: bytes.to_vec(),
            });
        }
        expected.push(source[i + 1].clone());
        let mut saved = Vec::new();
        serialize_control(eq, level, extra, &mut saved);
        assert_eq!(write_records(&saved), write_records(&expected));
    }

    let doc = open();
    let eq = doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .find(|c| matches!(c, Control::Equation(eq) if eq.script.starts_with("HHI=")))
        .unwrap();
    let mut saved = Vec::new();
    serialize_control(eq, level, Some(data), &mut saved);
    assert_eq!(saved[1].tag_id, tags::HWPTAG_LIST_HEADER);
    assert_eq!(saved[1].level, level + 1);
    assert!(saved[2..saved.len() - 2]
        .iter()
        .any(|r| r.tag_id == tags::HWPTAG_PARA_HEADER));
    let ctrl_data = &saved[saved.len() - 2];
    assert_eq!(
        (ctrl_data.tag_id, ctrl_data.level, ctrl_data.data.as_slice()),
        (tags::HWPTAG_CTRL_DATA, level + 1, data)
    );
    let edit = saved.last().unwrap();
    assert_eq!((edit.tag_id, edit.level), (tags::HWPTAG_EQEDIT, level + 1));
}
