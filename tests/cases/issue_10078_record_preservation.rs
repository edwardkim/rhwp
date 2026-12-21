//! HWP5 source wire records must retain their meaning when re-encoded.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::{Control, HiddenComment};
use rhwp::model::paragraph::Paragraph;
use rhwp::model::style::CharShape;
use rhwp::parser::{control::parse_control, doc_info::parse_doc_info, parse_hwp, tags};
use rhwp::serializer::{
    control::serialize_control,
    doc_info::{serialize_char_shape, serialize_doc_info},
};

#[test]
fn hidden_comment_list_header_matches_hancom_record_and_parent_level() {
    let mut control = Control::HiddenComment(Box::new(HiddenComment {
        paragraphs: vec![Paragraph::default()],
    }));
    for _ in 0..2 {
        let mut records = Vec::new();
        serialize_control(&control, 3, None, &mut records);
        assert_eq!(records[0].tag_id, tags::HWPTAG_CTRL_HEADER);
        assert_eq!(records[1].tag_id, tags::HWPTAG_LIST_HEADER);
        assert_eq!(records[1].level, 4);
        assert_eq!(records[1].data, [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(records[2].tag_id, tags::HWPTAG_PARA_HEADER);
        assert_eq!(records[2].level, records[1].level);
        control = parse_control(tags::CTRL_HIDDEN_COMMENT, &[], &records[1..]);
        assert!(matches!(&control, Control::HiddenComment(c) if c.paragraphs.len() == 1));
    }
}

#[test]
fn source_track_change_id_counts_survive_rebuilt_doc_info_twice() {
    let mut document = parse_hwp(include_bytes!(
        "../../samples/issue5169_viewtext_changetracking.hwp"
    ))
    .unwrap();
    for _ in 0..2 {
        assert_eq!(
            (
                document.doc_info.track_change_count,
                document.doc_info.track_change_author_count
            ),
            (229, 4)
        );
        document.doc_info.raw_stream_dirty = true;
        let bytes = serialize_doc_info(&document.doc_info, &document.doc_properties);
        let (info, props) = parse_doc_info(&bytes).unwrap();
        document.doc_info = info;
        document.doc_properties = props;
    }
}

#[test]
fn valid_source_strike_bit_one_survives_modern_char_shape_writer() {
    let shape = CharShape {
        attr: 1 << 18,
        strikethrough: true,
        strike_shape: 0,
        ..Default::default()
    };
    let data = serialize_char_shape(&shape);
    let attr = u32::from_le_bytes(data[46..50].try_into().unwrap());
    assert_eq!((attr >> 18) & 7, 1);
}
