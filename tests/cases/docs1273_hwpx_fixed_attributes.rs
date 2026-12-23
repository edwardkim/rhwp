//! 고정형 저장 회귀. 수식 번호 범주, OLE 종류와 기준선, 캡션 줄 맞춤이 저장에서 고정값으로
//! 바뀌지 않는지 원본 HWPX의 XML 속성과 한컴이 저장한 HWP의 레코드 바이트로 검사한다.
//! 주석 갱신 2026-12-24 02:00 KST. `samples/docs1273/*-han.hwp`는 같은 이름의 원본 HWPX를
//! 한글 13.0.0.564로 저장한 파일이다. 화면 위치·쪽수는 판정 대상이 아니어서 시각 수치가 없다.
//! `picture-caption-squeeze.hwpx`는 `issue9981/picture-caption-128.hwpx`에서 캡션의 `lineWrap`만
//! BREAK에서 SQUEEZE로 바꾼 합성 입력이고, 나머지 넷은 공개 서식 원본이다.
use rhwp::parser::{cfb_reader::decompress_stream, record::Record, tags};
use rhwp::serializer::hwpx::roundtrip::diff_documents;
use rhwp::DocumentCore;
use std::io::{Cursor, Read, Write};

const SAMPLES: [&str; 5] = [
    "2721717",
    "21209039",
    "156717043",
    "3121597",
    "picture-caption-squeeze",
];

#[derive(Debug, Default, PartialEq)]
struct HwpxAttributes {
    /// `hp:equation@numberingType`
    equations: Vec<String>,
    /// `hp:ole`의 objectType, eqBaseLine, hasMoniker, drawAspect
    oles: Vec<[String; 4]>,
    /// `hp:caption/hp:subList@lineWrap`
    captions: Vec<String>,
}

fn hwpx_attributes(bytes: &[u8]) -> HwpxAttributes {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let mut reader = quick_xml::Reader::from_str(&xml);
    let mut found = HwpxAttributes::default();
    let mut caption_opened = false;
    loop {
        match reader.read_event().unwrap() {
            quick_xml::events::Event::Start(tag) => {
                let value = |name: &str| {
                    let attr = tag.try_get_attribute(name).unwrap().unwrap();
                    attr.value.to_string()
                };
                match tag.local_name().as_ref() {
                    "equation" => found.equations.push(value("numberingType")),
                    "ole" => found.oles.push([
                        value("objectType"),
                        value("eqBaseLine"),
                        value("hasMoniker"),
                        value("drawAspect"),
                    ]),
                    "subList" if caption_opened => found.captions.push(value("lineWrap")),
                    _ => {}
                }
                caption_opened = tag.local_name().as_ref() == "caption";
            }
            quick_xml::events::Event::Eof => return found,
            _ => {}
        }
    }
}

#[derive(Debug, Default, PartialEq)]
struct HwpAttributes {
    /// 수식 개체 공통 속성 bit 26~27(번호 범주)
    equations: Vec<u32>,
    /// OLE 속성(표 119) bit 0~21
    oles: Vec<u32>,
    /// 캡션 LIST_HEADER bit 19~20(줄바꿈 방식)
    captions: Vec<u32>,
}

fn hwp_attributes(bytes: &[u8]) -> HwpAttributes {
    let mut cfb = cfb::CompoundFile::open(Cursor::new(bytes)).unwrap();
    let mut raw = Vec::new();
    cfb.open_stream("/BodyText/Section0")
        .unwrap()
        .read_to_end(&mut raw)
        .unwrap();
    let records = Record::read_all(&decompress_stream(&raw).unwrap_or(raw)).unwrap();
    let u32_at = |record: &Record, at: usize| {
        u32::from_le_bytes(record.data[at..at + 4].try_into().unwrap())
    };
    let mut found = HwpAttributes::default();
    for (index, record) in records.iter().enumerate() {
        if record.tag_id == tags::HWPTAG_CTRL_HEADER && record.data.starts_with(b"deqe") {
            found.equations.push(u32_at(record, 4) >> 26 & 3);
        } else if record.tag_id == tags::HWPTAG_SHAPE_COMPONENT_OLE {
            found.oles.push(u32_at(record, 0) & 0x3F_FFFF);
        } else if record.tag_id == tags::HWPTAG_LIST_HEADER
            && record.data.len() == 30
            // 개체 바로 아래의 30바이트 목록이 캡션이다. 셀·각주 목록은 길이나 소유자가 다르다.
            && records[index - 1].tag_id == tags::HWPTAG_CTRL_HEADER
            && records[index - 1].data.starts_with(b" osg")
        {
            found.captions.push(u32_at(record, 2) >> 19 & 3);
        }
    }
    found
}

fn sample(name: &str) -> Vec<u8> {
    std::fs::read(format!("samples/docs1273/{name}")).unwrap()
}

#[test]
fn docs1273_inputs_contain_the_values_that_used_to_be_replaced() {
    let of = |name: &str| hwpx_attributes(&sample(&format!("{name}.hwpx")));
    let ole = |kind: &str, base: &str| [kind, base, "0", "CONTENT"].map(String::from);
    assert_eq!(
        of("2721717").oles,
        [
            ole("EQUATION", "60"),
            ole("EQUATION", "59"),
            ole("EQUATION", "60")
        ]
    );
    assert_eq!(of("21209039").oles, [ole("EMBEDDED", "0")]);
    assert_eq!(of("156717043").oles, [ole("STATIC", "0")]);
    let equations = of("3121597").equations;
    assert_eq!(equations.iter().filter(|v| *v == "NONE").count(), 5);
    assert_eq!(equations.iter().filter(|v| *v == "EQUATION").count(), 12);
    assert_eq!(of("picture-caption-squeeze").captions, ["SQUEEZE"]);
}

#[test]
fn docs1273_hwpx_attributes_survive_edit_and_repeated_save() {
    for name in SAMPLES {
        let source = sample(&format!("{name}.hwpx"));
        let expected = hwpx_attributes(&source);
        let mut doc = DocumentCore::from_bytes(&source).unwrap();
        doc.insert_text_native(0, 0, 0, "확인").unwrap();
        for _ in 0..2 {
            let saved = doc.export_hwpx_native().unwrap();
            assert_eq!(hwpx_attributes(&saved), expected, "{name}");
            doc = DocumentCore::from_bytes(&saved).unwrap();
            assert!(doc.document().sections[0].paragraphs[0]
                .text
                .contains("확인"));
        }
    }
}

#[test]
fn docs1273_hwp_export_writes_the_same_bits_as_hancom() {
    for name in SAMPLES {
        let expected = hwp_attributes(&sample(&format!("{name}-han.hwp")));
        let mut doc = DocumentCore::from_bytes(&sample(&format!("{name}.hwpx"))).unwrap();
        let saved = doc.export_hwp_with_adapter().unwrap();
        assert_eq!(hwp_attributes(&saved), expected, "{name}");
        // 저장한 HWP를 다시 열어 재저장해도 같다.
        let mut reopened = DocumentCore::from_bytes(&saved).unwrap();
        let again = reopened.export_hwp_with_adapter().unwrap();
        assert_eq!(hwp_attributes(&again), expected, "{name} 재저장");
    }
}

#[test]
fn docs1273_hancom_hwp_converts_back_to_the_original_attributes() {
    for name in SAMPLES {
        let expected = hwpx_attributes(&sample(&format!("{name}.hwpx")));
        let doc = DocumentCore::from_bytes(&sample(&format!("{name}-han.hwp"))).unwrap();
        let saved = doc.export_hwpx_native().unwrap();
        assert_eq!(hwpx_attributes(&saved), expected, "{name}");
    }
}

#[test]
fn docs1273_verifier_reports_a_replaced_attribute() {
    use rhwp::model::{control::Control, paragraph::Paragraph, shape::*};

    fn visit(paragraphs: &mut [Paragraph], change: &mut dyn FnMut(&mut Control)) {
        for control in paragraphs.iter_mut().flat_map(|p| p.controls.iter_mut()) {
            change(control);
            if let Control::Table(table) = control {
                for cell in &mut table.cells {
                    visit(&mut cell.paragraphs, change);
                }
            }
        }
    }
    for (name, field) in [
        ("3121597", "numberingType"),
        ("2721717", "objectType"),
        ("picture-caption-squeeze", "lineWrap"),
    ] {
        let doc = DocumentCore::from_bytes(&sample(&format!("{name}.hwpx"))).unwrap();
        let original = doc.document();
        assert!(diff_documents(original, original).differences.is_empty());
        let mut changed = original.clone();
        for section in &mut changed.sections {
            visit(&mut section.paragraphs, &mut |control| match control {
                Control::Equation(eq) if field == "numberingType" => {
                    eq.common.numbering_type = ObjectNumberingType::Equation;
                }
                Control::Shape(shape) if field == "objectType" => {
                    if let ShapeObject::Ole(ole) = shape.as_mut() {
                        ole.object_type = OleObjectType::Unknown;
                        ole.eq_baseline = 0;
                    }
                }
                Control::Picture(picture) if field == "lineWrap" => {
                    if let Some(caption) = &mut picture.caption {
                        caption.line_wrap = 0;
                    }
                }
                _ => {}
            });
        }
        let report: Vec<String> = diff_documents(original, &changed)
            .differences
            .iter()
            .map(ToString::to_string)
            .collect();
        assert!(!report.is_empty(), "{name}: {field} 손실을 보고하지 않음");
        assert!(
            report.iter().all(|line| line.contains(field)),
            "{name}: {report:?}"
        );
    }
}

#[test]
fn docs1273_ole_moniker_accepts_xml_boolean_true() {
    let source = sample("21209039.hwpx");
    let mut input = zip::ZipArchive::new(Cursor::new(&source)).unwrap();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..input.len() {
        let mut entry = input.by_index(index).unwrap();
        let name = entry.name().expect("HWPX entry name").to_string();
        let options =
            zip::write::SimpleFileOptions::default().compression_method(entry.compression());
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        if name == "Contents/section0.xml" {
            let xml = String::from_utf8(data).unwrap();
            assert!(xml.contains(r#"hasMoniker="0""#));
            data = xml
                .replace(r#"hasMoniker="0""#, r#"hasMoniker="true""#)
                .into_bytes();
        }
        writer.start_file(name, options).unwrap();
        writer.write_all(&data).unwrap();
    }
    let input = writer.finish().unwrap().into_inner();
    let mut doc = DocumentCore::from_bytes(&input).unwrap();
    doc.insert_text_native(0, 0, 0, "확인").unwrap();
    let saved = doc.export_hwpx_native().unwrap();
    assert_eq!(hwpx_attributes(&saved).oles[0][2], "1");
    let saved_hwp = doc.export_hwp_with_adapter().unwrap();
    assert_eq!(hwp_attributes(&saved_hwp).oles[0] & (1 << 8), 1 << 8);
}
