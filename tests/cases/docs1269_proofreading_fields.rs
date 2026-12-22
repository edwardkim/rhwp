//! 고정형·관계형 저장 회귀. 한글 2024가 기록한 필드 헤더와 본문 표식을 분리해 검사한다.
//! 주석 갱신 2026-12-22 20:46 KST. samples/docs1269의 2620875, 3203509, 103674를
//! 한글 13.0.0.564로 HWP 저장하고 HWPX로 재저장해 종류와 순번을 확인했다.
//! 화면 위치가 아닌 저장 바이트와 편집 후 재열기 결과가 판정 대상이다.
use rhwp::parser::{cfb_reader::decompress_stream, record::Record, tags};
use rhwp::DocumentCore;
use std::io::{Cursor, Read};

fn section(hwp: &[u8]) -> Vec<Record> {
    let mut cfb = cfb::CompoundFile::open(Cursor::new(hwp)).unwrap();
    let mut raw = Vec::new();
    cfb.open_stream("/BodyText/Section0")
        .unwrap()
        .read_to_end(&mut raw)
        .unwrap();
    Record::read_all(&decompress_stream(&raw).unwrap_or(raw)).unwrap()
}

fn check_markers(hwp: &[u8], id: [u8; 4], orders: &[u8]) {
    let records = section(hwp);
    let headers: Vec<_> = records
        .iter()
        .filter(|r| r.tag_id == tags::HWPTAG_CTRL_HEADER)
        .collect();
    assert!(headers.iter().all(|r| !r.data.starts_with(&[0; 4])));
    let indices: Vec<_> = headers
        .iter()
        .filter(|r| r.data.starts_with(b"knu%"))
        .map(|r| u32::from_le_bytes(r.data[r.data.len() - 4..].try_into().unwrap()))
        .collect();
    assert_eq!(
        indices,
        orders.iter().copied().map(u32::from).collect::<Vec<_>>()
    );
    let count = |marker: &[u8]| {
        records
            .iter()
            .filter(|r| r.tag_id == tags::HWPTAG_PARA_TEXT)
            .map(|r| {
                r.data
                    .windows(marker.len())
                    .filter(|w| *w == marker)
                    .count()
            })
            .sum::<usize>()
    };
    let [a, b, c, d] = id;
    assert_eq!(count(&[3, 0, d, c, b, a]), orders.len());
    for &order in orders {
        let end = [4, 0, d, c, b, 0, 0, 0, 0, 0, order, 0, 0, 0, 4, 0];
        assert_eq!(count(&end), orders.iter().filter(|&&i| i == order).count());
    }
}

#[test]
fn docs1269_proofreading_fields_survive_hwp_and_repeated_edit_exports() {
    for (sample, kind, id, orders) in [
        ("2620875", "ATTACH", *b"%%*a", &[1u8][..]),
        ("3203509", "SIGN", *b"%sig", &[0, 0, 0, 0][..]),
        ("103674", "LINE", *b"%%*L", &[1, 2][..]),
    ] {
        let path = format!("samples/docs1269/{sample}");
        check_markers(
            &std::fs::read(format!("{path}-han.hwp")).unwrap(),
            id,
            orders,
        );
        let mut hwpx = std::fs::read(format!("{path}.hwpx")).unwrap();
        for _ in 0..2 {
            let mut doc = DocumentCore::from_bytes(&hwpx).unwrap();
            doc.insert_text_native(0, 0, 0, "확인").unwrap();
            let hwp = doc.export_hwp_native().unwrap();
            check_markers(&hwp, id, orders);
            let reopened = DocumentCore::from_bytes(&hwp).unwrap();
            assert!(reopened.document().sections[0].paragraphs[0]
                .text
                .contains("확인"));
            hwpx = reopened.export_hwpx_native().unwrap();
            let mut xml = String::new();
            zip::ZipArchive::new(Cursor::new(&hwpx))
                .unwrap()
                .by_name("Contents/section0.xml")
                .unwrap()
                .read_to_string(&mut xml)
                .unwrap();
            let attr = format!(r#"type="PROOFREADING_MARKS_{kind}""#);
            assert_eq!(xml.matches(&attr).count(), orders.len());
        }
    }
    assert_eq!(
        tags::owpml_field_type_by_command("$RevisionLineExtra;"),
        None
    );
}
