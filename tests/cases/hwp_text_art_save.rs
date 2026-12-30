//! 고정형: 글맵시가 든 HWP 를 고쳐 저장해도 글맵시 레코드가 그대로 남는지 검사한다.
//! 주석 갱신: 2026-12-29T21:10:00+09:00.
//! 입력: `tests/fixtures/hwp_text_art/text_art.hwp`. 한/글 2022 에서 글맵시 다섯 개(본문의 떠 있는 것
//! 셋, 글자처럼 취급 하나, 표 칸 안 하나)를 저장한 문서다. 기대값은 한/글이 저장한 레코드 원문이다.
//! 묶음 시험은 이 문서의 글맵시를 사각형과 함께 묶음 안에 넣은 합성 입력이다.
//! 글맵시를 그리는 것은 다루지 않으며 화면 시각 일치율은 측정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{GroupShape, RectangleShape, ShapeObject};
use rhwp::parser::{cfb_reader::decompress_stream, record::Record, tags};
use std::io::{Cursor, Read};

const TEXT_ART_COUNT: usize = 5;

fn fixture() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/hwp_text_art/text_art.hwp");
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn body_records(hwp: &[u8]) -> Vec<Record> {
    let mut cfb = cfb::CompoundFile::open(Cursor::new(hwp)).unwrap();
    let mut raw = Vec::new();
    cfb.open_stream("/BodyText/Section0")
        .unwrap()
        .read_to_end(&mut raw)
        .unwrap();
    Record::read_all(&decompress_stream(&raw).unwrap_or(raw)).unwrap()
}

/// 글맵시마다 바로 앞의 도형 이름표와 전용 레코드 원문.
fn text_arts(hwp: &[u8]) -> Vec<([u8; 4], Vec<u8>)> {
    let records = body_records(hwp);
    let mut found = Vec::new();
    for (i, record) in records.iter().enumerate() {
        if record.tag_id != tags::HWPTAG_SHAPE_COMPONENT_TEXTART {
            continue;
        }
        let component = records[..i]
            .iter()
            .rfind(|record| record.tag_id == tags::HWPTAG_SHAPE_COMPONENT)
            .expect("도형 공통 레코드");
        found.push((component.data[..4].try_into().unwrap(), record.data.clone()));
    }
    found
}

fn rectangles(hwp: &[u8]) -> usize {
    body_records(hwp)
        .iter()
        .filter(|record| record.tag_id == tags::HWPTAG_SHAPE_COMPONENT_RECTANGLE)
        .count()
}

/// 본문 문단과 표 칸 문단의 글.
fn texts(core: &DocumentCore) -> Vec<String> {
    let mut found = Vec::new();
    for para in &core.document().sections[0].paragraphs {
        found.push(para.text.clone());
        for control in &para.controls {
            if let Control::Table(table) = control {
                let cells = table.cells.iter().flat_map(|cell| &cell.paragraphs);
                found.extend(cells.map(|para| para.text.clone()));
            }
        }
    }
    found
}

#[test]
fn edited_document_keeps_text_art_records() {
    let original = fixture();
    let expected = text_arts(&original);
    assert_eq!(expected.len(), TEXT_ART_COUNT, "전제: 한/글이 쓴 글맵시");
    // 도형 이름표 `$tat` 는 파일에 거꾸로 적힌다.
    assert!(expected.iter().all(|(component, _)| component == b"tat$"));
    assert_eq!(rectangles(&original), 0, "전제: 사각형은 없다");

    // 고침 → 저장 → 다시 열기 → 고침 → 저장 → 다시 열기.
    let mut expected_texts = texts(&DocumentCore::from_bytes(&original).unwrap());
    let mut bytes = original;
    for round in 1..=2 {
        let mut core = DocumentCore::from_bytes(&bytes).unwrap();
        core.insert_text_native(0, 0, 0, "고침").unwrap();
        expected_texts[0].insert_str(0, "고침");
        bytes = core.export_hwp_native().unwrap();
        assert_eq!(text_arts(&bytes), expected, "{round}번째 저장");
        assert_eq!(rectangles(&bytes), 0, "{round}번째 저장: 사각형");
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(texts(&reopened), expected_texts, "{round}번째 저장: 글");
    }
}

/// 묶음 안에서도 글맵시와 사각형을 각각 제 레코드로 쓴다.
#[test]
fn grouped_text_art_keeps_its_record() {
    let original = fixture();
    let expected = text_arts(&original);
    let mut core = DocumentCore::from_bytes(&original).unwrap();
    let mut document = core.document().clone();
    let shape = document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|para| &mut para.controls)
        .find_map(|control| match control {
            Control::Shape(shape) => Some(shape.as_mut()),
            _ => None,
        })
        .expect("본문의 글맵시");
    let art = shape.clone();
    *shape = ShapeObject::Group(GroupShape {
        common: art.common().clone(),
        shape_attr: art.shape_attr().clone(),
        children: vec![art, ShapeObject::Rectangle(RectangleShape::default())],
        caption: None,
        preserved_children: Vec::new(),
    });
    document.sections[0].raw_stream = None;
    core.set_document(document);

    let mut bytes = core.export_hwp_native().unwrap();
    for round in 1..=2 {
        assert_eq!(text_arts(&bytes), expected, "{round}번째 저장");
        assert_eq!(rectangles(&bytes), 1, "{round}번째 저장: 사각형");
        let mut core = DocumentCore::from_bytes(&bytes).unwrap();
        core.insert_text_native(0, 0, 0, "고침").unwrap();
        bytes = core.export_hwp_native().unwrap();
    }
}
