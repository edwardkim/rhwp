//! 관계형·고정형 회귀. HWP5 레코드를 다시 쓸 때 문자 모양과 목록 머리의 속성을 보존한다.
//! 주석 갱신 2026-12-30 03:15 KST. 직전 변경 2026-12-21 16:10:55 KST (e17f0045fe802de5aff0ba0d6cb147194da73088).
//! #10889 추가 검사는 숨은 설명의 6·8·16바이트 목록 머리를 직접 구성한다.
//! 문단 수만 다시 계산하고 8·16바이트 속성을 유지한다. 파일 레코드 검사로 화면 좌표를 고정하지 않는다.
//! 실물 저장본 확인은 issue_10889_container.rs와 mydocs/tech/investigations/oldest_20261230/10889.md에 기록한다.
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
        ..Default::default()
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

#[test]
fn hidden_comment_header_preserves_attributes_but_recounts_paragraphs() {
    let mut source = Vec::new();
    let comment = Control::HiddenComment(Box::new(HiddenComment {
        paragraphs: vec![Paragraph::default()],
        ..Default::default()
    }));
    serialize_control(&comment, 2, None, &mut source);
    for len in [6, 8, 16] {
        let header = [1, 0, 0, 0, 19, 0, 0, 0, 4, 5, 6, 7, 8, 9, 10, 11];
        source[1].data = header[..len].to_vec();
        let mut ctrl = parse_control(tags::CTRL_HIDDEN_COMMENT, &[], &source[1..]);
        let Control::HiddenComment(parsed) = &mut ctrl else {
            panic!("tcmt")
        };
        parsed.paragraphs.push(Paragraph::default());
        let mut expected = if len < 8 {
            vec![0; 8]
        } else {
            source[1].data.clone()
        };
        expected[..4].copy_from_slice(&2u32.to_le_bytes());
        for _ in 0..2 {
            let mut output = Vec::new();
            serialize_control(&ctrl, 2, None, &mut output);
            assert_eq!(output[1].data, expected);
            ctrl = parse_control(tags::CTRL_HIDDEN_COMMENT, &[], &output[1..]);
        }
    }
}
