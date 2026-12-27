//! 관계형·고정형. HWP 5 문단 헤더의 u16 상한과 실제 저장 레코드의 항목 수를 확인한다.
//! 주석 갱신 2026-12-27T15:28:36+09:00. 직전 파일 변경 2026-12-27T13:10:16+09:00 65e751e9ee95e58769b58d2b8b0f4f1bbe9b2ddf.
//! 2026-12-27에 본문과 메모의 태그 65,535개와 65,536개, 두 글자 본문과 저장 줄 65,536개를 대조했다.
//! 문단 헤더와 레코드 길이, 저장 오류 계약을 검사하므로 쪽별 시각 측정은 적용하지 않는다.
//! 근거는 mydocs/pr/assets/dragonnite1221-20261227/correction/README.md에 있다.

use rhwp::model::control::{Control, Field, FieldType};
use rhwp::model::document::{Document, Section};
use rhwp::model::paragraph::{FieldRange, LineSeg, Paragraph, RangeTag};
use rhwp::model::table::{Cell, Table};
use rhwp::parser::{cfb_reader::CfbReader, record::Record, tags};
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

fn stored_records(doc: &Document) -> Vec<Record> {
    let data = serialize_hwp(doc).expect("metadata within the HWP limit must be writable");
    let mut cfb = CfbReader::open(&data).unwrap();
    let section = cfb
        .read_body_text_section(0, doc.header.compressed, false)
        .unwrap();
    Record::read_all(&section).unwrap()
}

// HWP 5 PARA_HEADER stores the range and line counts at offsets 14 and 16.
// Read the bytes independently of the paragraph parser and its recovery paths.
fn check_count(records: &[Record], tag: u16, offset: usize, item_size: usize, expected: usize) {
    let header = records
        .iter()
        .rfind(|r| r.tag_id == tags::HWPTAG_PARA_HEADER)
        .unwrap();
    let count = u16::from_le_bytes(header.data[offset..offset + 2].try_into().unwrap());
    let payload = records.iter().rfind(|r| r.tag_id == tag).unwrap();
    assert_eq!(count as usize, expected);
    assert_eq!(payload.data.len(), expected * item_size);
}

fn memo_doc(body: Paragraph) -> Document {
    single_para_doc(Paragraph {
        text: "가나".into(),
        controls: vec![Control::Field(Field {
            field_type: FieldType::Memo,
            command: r"MEMO/65535/1/0/0/Tester/\;;".into(),
            memo_index: 1,
            memo_paragraphs: vec![body],
            ..Default::default()
        })],
        field_ranges: vec![FieldRange {
            end_char_idx: 2,
            ..Default::default()
        }],
        ..Default::default()
    })
}

#[test]
fn serialize_hwp_accepts_metadata_at_the_u16_limit() {
    let limit = usize::from(u16::MAX);
    for wrap in [single_para_doc, memo_doc] {
        let doc = wrap(Paragraph {
            text: "가나".into(),
            range_tags: range_tags(limit),
            ..Default::default()
        });
        check_count(
            &stored_records(&doc),
            tags::HWPTAG_PARA_RANGE_TAG,
            14,
            12,
            limit,
        );
    }
}

#[test]
fn serialize_hwp_rejects_range_tag_overflow_in_memo_tail() {
    let doc = memo_doc(Paragraph {
        text: "가나".into(),
        range_tags: range_tags(usize::from(u16::MAX) + 1),
        ..Default::default()
    });
    assert!(matches!(serialize_hwp(&doc),
        Err(SerializeError::UnsupportedInput(message)) if message.contains("range_tags")
    ));
}

#[test]
fn serialize_hwp_counts_only_lines_written_to_the_file() {
    let para = Paragraph {
        text: "가나".into(),
        line_segs: (0..=u32::from(u16::MAX))
            .map(|text_start| LineSeg {
                text_start,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    // Two UTF-16 units plus the terminator allow start offsets 0 through 3.
    let records = stored_records(&single_para_doc(para.clone()));
    check_count(&records, tags::HWPTAG_PARA_LINE_SEG, 16, 36, 4);
    // Memo paragraphs are emitted without cached lines.
    let memo = stored_records(&memo_doc(para));
    assert!(!memo.iter().any(|r| r.tag_id == tags::HWPTAG_PARA_LINE_SEG));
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
