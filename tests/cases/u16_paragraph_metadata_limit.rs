//! HWP5 PARA_HEADER u16 개수 상한 검증 회귀 테스트.

use rhwp::model::control::Control;
use rhwp::model::document::{Document, Section};
use rhwp::model::paragraph::{Paragraph, RangeTag};
use rhwp::model::table::{Cell, Table};
use rhwp::serializer::{serialize_hwp, SerializeError};

fn range_tags(count: usize) -> Vec<RangeTag> {
    vec![
        RangeTag {
            start: 0,
            end: 1,
            tag: 0,
        };
        count
    ]
}

fn single_para_doc(para: Paragraph) -> Document {
    Document {
        sections: vec![Section {
            paragraphs: vec![para],
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn serialize_hwp_accepts_metadata_at_the_u16_limit() {
    let doc = single_para_doc(Paragraph {
        range_tags: range_tags(u16::MAX as usize),
        ..Default::default()
    });
    assert!(!matches!(
        serialize_hwp(&doc),
        Err(SerializeError::UnsupportedInput(ref message)) if message.contains("range_tags")
    ));
}

#[test]
fn serialize_hwp_rejects_range_tags_one_past_the_u16_limit() {
    let doc = single_para_doc(Paragraph {
        range_tags: range_tags(u16::MAX as usize + 1),
        ..Default::default()
    });
    let error = serialize_hwp(&doc).unwrap_err();
    assert!(matches!(
        error,
        SerializeError::UnsupportedInput(message) if message.contains("range_tags")
    ));
}

#[test]
fn serialize_hwp_rejects_oversized_char_shapes() {
    let doc = single_para_doc(Paragraph {
        char_shapes: vec![Default::default(); u16::MAX as usize + 1],
        ..Default::default()
    });
    let error = serialize_hwp(&doc).unwrap_err();
    assert!(matches!(
        error,
        SerializeError::UnsupportedInput(message) if message.contains("char_shapes")
    ));
}

#[test]
fn serialize_hwp_rejects_oversized_line_segs() {
    let doc = single_para_doc(Paragraph {
        line_segs: vec![Default::default(); u16::MAX as usize + 1],
        ..Default::default()
    });
    let error = serialize_hwp(&doc).unwrap_err();
    assert!(matches!(
        error,
        SerializeError::UnsupportedInput(message) if message.contains("line_segs")
    ));
}

#[test]
fn serialize_hwp_rejects_oversized_nested_paragraph_metadata() {
    let oversized = Paragraph {
        range_tags: range_tags(u16::MAX as usize + 1),
        ..Default::default()
    };
    let doc = single_para_doc(Paragraph {
        controls: vec![Control::Table(Box::new(Table {
            cells: vec![Cell {
                paragraphs: vec![oversized],
                ..Default::default()
            }],
            ..Default::default()
        }))],
        ..Default::default()
    });

    assert!(matches!(
        serialize_hwp(&doc),
        Err(SerializeError::UnsupportedInput(message)) if message.contains("range_tags")
    ));
}
