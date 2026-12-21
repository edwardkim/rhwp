//! HWP5 source wire records must retain their meaning when re-encoded.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::{Control, HiddenComment};
use rhwp::model::paragraph::Paragraph;
use rhwp::model::style::CharShape;
use rhwp::parser::{control::parse_control, parse_hwp, record::Record, tags};
use rhwp::serializer::{
    control::serialize_control, doc_info::serialize_char_shape, serialize_document,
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
        let bytes = serialize_document(&document).unwrap();
        document = parse_hwp(&bytes).unwrap();
        assert_eq!(
            (
                document.doc_info.track_change_count,
                document.doc_info.track_change_author_count
            ),
            (229, 4)
        );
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

#[test]
fn original_court_report_hidden_comment_survives_two_rebuilt_hwp_files() {
    let mut document = parse_hwp(include_bytes!(
        "../../samples/issue6034/2912735_court_report_form.hwp"
    ))
    .unwrap();
    for generation in 0..=2 {
        let mut count = 0;
        for section in &document.sections {
            let records = Record::read_all(section.raw_stream.as_ref().unwrap()).unwrap();
            for window in records.windows(3) {
                let [ctrl, list, para] = window else {
                    unreachable!()
                };
                if ctrl.tag_id != tags::HWPTAG_CTRL_HEADER
                    || ctrl.data.get(..4) != Some(&tags::CTRL_HIDDEN_COMMENT.to_le_bytes())
                {
                    continue;
                }
                count += 1;
                assert_eq!(list.tag_id, tags::HWPTAG_LIST_HEADER);
                assert_eq!(list.data, [1, 0, 0, 0, 0, 0, 0, 0]);
                assert_eq!(list.level, ctrl.level + 1);
                assert_eq!(para.tag_id, tags::HWPTAG_PARA_HEADER);
                assert_eq!(para.level, list.level);
            }
        }
        assert_eq!(count, 1);
        if generation < 2 {
            for section in &mut document.sections {
                section.raw_stream = None;
            }
            document = parse_hwp(&serialize_document(&document).unwrap()).unwrap();
        }
    }
}
