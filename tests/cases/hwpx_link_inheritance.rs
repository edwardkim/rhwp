//! 고정형·관계형 회귀. 문서 #1299의 HWPX 문서 연결 두 속성과 HWP의 _LinkDoc을 대조한다.
//! 주석 갱신 2026-12-22T01:55:46+09:00 (새 파일).
//! 2026-12-22 국세청 1343047과 두 속성만 바꾼 세 사본을 한글 2024로 HWP 저장했다.
//! 경로가 빈 524바이트 스트림에서 마지막 DWORD는 (쪽, 각주) 00, 10, 01, 11 순서로 0, 1, 2, 3이다.
//! 저장 필드와 반복 변환을 검사하며 화면 배치나 인쇄 번호를 판정하지 않는다.

use rhwp::DocumentCore;
use std::io::Read;

const LINK: &str = "/DocOptions/_LinkDoc";

fn header(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("Contents/header.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

fn link(page: u8, note: u8) -> String {
    format!(r#"<hh:linkinfo path="" pageInherit="{page}" footnoteInherit="{note}"/>"#)
}

#[test]
fn link_options_survive_hwp_and_repeated_hwpx_exports() {
    for (page, note, flags) in [(0, 0, 0u32), (1, 0, 1), (0, 1, 2), (1, 1, 3)] {
        let mut blank = DocumentCore::new_empty();
        blank.create_blank_document_native().unwrap();
        let input = link(page, note);
        blank.document_mut().doc_info.hwpx_head_tail =
            Some(format!("<hh:docOption>{input}</hh:docOption>"));
        let hwpx = blank.export_hwpx_native().unwrap();
        assert!(header(&hwpx).contains(&input));
        let source = DocumentCore::from_bytes(&hwpx).unwrap();
        let hwp = source.export_hwp_native().unwrap();
        let mut via = DocumentCore::from_bytes(&hwp).unwrap();
        let data = &via
            .document()
            .extra_streams
            .iter()
            .find(|(name, _)| name == LINK)
            .unwrap()
            .1;
        assert_eq!(data.len(), 524);
        assert_eq!(data[520..], flags.to_le_bytes());
        assert_eq!(via.document().doc_info.print_method, Some(0));
        via.insert_text_native(0, 0, 0, "수정").unwrap();
        let edited = via.export_hwp_native().unwrap();
        let reopened = DocumentCore::from_bytes(&edited).unwrap();
        let first = reopened.export_hwpx_native().unwrap();
        assert!(header(&first).contains(&input));
        let second = DocumentCore::from_bytes(&first)
            .unwrap()
            .export_hwpx_native()
            .unwrap();
        assert!(header(&second).contains(&input));
    }
}

#[test]
fn print_method_does_not_enable_link_inheritance() {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../fixtures/issue_10423/print_info.hwp")).unwrap();
    assert_eq!(doc.document().doc_info.print_method, Some(4));
    doc.document_mut()
        .extra_streams
        .retain(|(name, _)| name != LINK);
    for data in [vec![0; 524], vec![1; 521]] {
        doc.document_mut()
            .extra_streams
            .push((LINK.to_string(), data));
        assert!(header(&doc.export_hwpx_native().unwrap()).contains(&link(0, 0)));
        doc.document_mut().extra_streams.pop();
    }
}

#[test]
fn only_legacy_conversions_recover_the_misplaced_values() {
    use rhwp::model::document::HWPX_ORIGIN_STREAM_PATH;
    use rhwp::parser::tags::HWPTAG_DOC_DATA;
    use rhwp::serializer::serialize_document;
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let hwpx = blank.export_hwpx_native().unwrap();
    let source = DocumentCore::from_bytes(&hwpx).unwrap();
    let hwp = source.export_hwp_native().unwrap();
    let original = DocumentCore::from_bytes(&hwp).unwrap();
    for (marked, changed, expected) in [(true, false, 1), (false, false, 0), (true, true, 0)] {
        let mut doc = original.document().clone();
        doc.extra_streams
            .retain(|(p, _)| p != LINK && p != HWPX_ORIGIN_STREAM_PATH);
        if marked {
            doc.extra_streams
                .push((HWPX_ORIGIN_STREAM_PATH.into(), b"2".to_vec()));
        }
        doc.extra_streams.push((
            LINK.into(),
            include_bytes!("../../src/parser/hwpx/blank2010_assets/doc_options_link_doc.bin")
                .to_vec(),
        ));
        doc.doc_info.raw_stream = None;
        let print = doc
            .doc_info
            .extra_records
            .iter_mut()
            .find(|r| r.tag_id == HWPTAG_DOC_DATA)
            .unwrap();
        // v0.9.3의 80바이트 DOC_DATA에서 세 번째와 네 번째 값은 36, 44에 있다.
        assert_eq!(print.data.len(), 80);
        print.data[36] = 1;
        print.data[44] = 1;
        if changed {
            print.data[20] = 1;
        }
        let bytes = serialize_document(&doc).unwrap();
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(reopened.document().doc_info.print_method, Some(1));
        assert!(header(&reopened.export_hwpx_native().unwrap()).contains(&link(expected, expected)));
    }
}
