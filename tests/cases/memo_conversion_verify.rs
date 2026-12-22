//! 관계형 회귀. 문서 #1286·#1268의 메모 변환 후 검증에서 의도된 표현 차이와 손실을 구별한다.
//! 주석 갱신 2026-12-22T01:26:28+09:00 (새 파일).
//! 합성 문서의 매개변수와 메모 본문 비교 계약을 검사한다. 시각 출력이나 쪽 좌표는 검사하지 않는다.
//! 근거는 #5866·#9404의 MEMO 명령 변환과 body_text::try_serialize_memo_tail의 줄 생략이다.

use rhwp::model::{
    control::{Control, Field, FieldType},
    document::{Document, Section, HWPX_ORIGIN_SOURCE_LINES, HWPX_ORIGIN_STREAM_PATH},
    paragraph::{FieldRange, LineSeg, Paragraph},
};
use rhwp::serializer::hwpx::{
    roundtrip::{
        diff_documents, diff_exported_hwp_documents, diff_exported_hwpx_documents,
        strip_hwp_to_hwpx_noise,
    },
    serialize_hwpx,
};

fn memo(kind: FieldType, time: &str) -> Document {
    let mut doc = Document::default();
    doc.doc_info.char_shapes = vec![Default::default()];
    doc.sections.push(Section {
        paragraphs: vec![Paragraph {
            text: "대상".into(),
            controls: vec![Control::Field(Field {
                field_type: kind,
                command: format!(r"MEMO/65535/1/{time}/Tester/\;;"),
                ..Default::default()
            })],
            field_ranges: vec![FieldRange {
                end_char_idx: 2,
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    });
    doc
}

fn field(doc: &mut Document) -> &mut Field {
    doc.sections[0].paragraphs[0]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Field(f) => Some(f),
            _ => None,
        })
        .expect("memo")
}

#[test]
fn memo_parameters_are_checked_against_the_original_command() {
    for kind in [FieldType::Unknown, FieldType::Memo] {
        for time in ["2595016720/31237680", "0/0"] {
            let expected = memo(kind, time);
            let mut reopened = rhwp::parse_document(&serialize_hwpx(&expected).unwrap()).unwrap();
            let xml = field(&mut reopened).raw_parameters_xml.clone().unwrap();
            let dated = time != "0/0";
            assert_eq!(xml.contains("CreateDateTime"), dated);
            let mut actual = expected.clone();
            let verify = |actual: &Document| {
                strip_hwp_to_hwpx_noise(diff_exported_hwpx_documents(&expected, actual))
            };
            field(&mut actual).raw_parameters_xml = Some(xml.clone());
            assert!(!diff_documents(&expected, &actual).is_empty());
            assert!(verify(&actual).is_empty(), "{kind:?} {time}");
            for invalid in [
                None,
                Some(xml.replace("Author", "Missing")),
                Some(xml.replace("Tester", "Other")),
            ] {
                field(&mut actual).raw_parameters_xml = invalid;
                assert!(!verify(&actual).is_empty());
            }
            if dated {
                let mut damaged = xml.clone();
                let start = damaged
                    .find(r#"<hp:stringParam name="CreateDateTime">"#)
                    .unwrap();
                let end = damaged[start..].find("</hp:stringParam>").unwrap()
                    + start
                    + "</hp:stringParam>".len();
                let mut wrong_date = xml.clone();
                let year = start + r#"<hp:stringParam name="CreateDateTime">"#.len();
                wrong_date.replace_range(year..year + 4, "2001");
                field(&mut actual).raw_parameters_xml = Some(wrong_date);
                assert!(!verify(&actual).is_empty());
                damaged.replace_range(start..end, "");
                field(&mut actual).raw_parameters_xml =
                    Some(damaged.replace(r#"cnt="7""#, r#"cnt="6""#));
                assert!(!verify(&actual).is_empty());
            }
        }
    }
}

#[test]
fn hwp_memo_tail_only_omits_the_direct_paragraph_lines() {
    let mut expected = memo(FieldType::Memo, "0/0");
    let line = LineSeg {
        line_height: 1000,
        tag: 0x60000,
        ..Default::default()
    };
    expected.sections[0].paragraphs[0]
        .line_segs
        .push(line.clone());
    field(&mut expected).memo_paragraphs = ["첫째", "둘째"]
        .map(|text| Paragraph {
            text: text.into(),
            line_segs: vec![line.clone()],
            ..Default::default()
        })
        .to_vec();
    let mut actual = expected.clone();
    for p in &mut field(&mut actual).memo_paragraphs {
        p.line_segs.clear();
    }
    assert!(!diff_exported_hwp_documents(&expected, &actual).is_empty());
    actual.extra_streams.push((
        HWPX_ORIGIN_STREAM_PATH.into(),
        HWPX_ORIGIN_SOURCE_LINES.to_vec(),
    ));
    assert!(!diff_documents(&expected, &actual).is_empty());
    assert!(!diff_exported_hwpx_documents(&expected, &actual).is_empty());
    assert!(diff_exported_hwp_documents(&expected, &actual).is_empty());
    let mut damaged = actual.clone();
    field(&mut damaged).memo_paragraphs[0].text.clear();
    assert!(!diff_exported_hwp_documents(&expected, &damaged).is_empty());
    let mut damaged = actual.clone();
    field(&mut damaged).memo_paragraphs.pop();
    assert!(!diff_exported_hwp_documents(&expected, &damaged).is_empty());
    actual.sections[0].paragraphs[0].line_segs.clear();
    assert!(!diff_exported_hwp_documents(&expected, &actual).is_empty());
}
