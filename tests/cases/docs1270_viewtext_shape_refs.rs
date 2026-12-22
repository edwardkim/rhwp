//! 관계형·고정형 HWP 본문 선택 및 편집 후 재열기 회귀.
//! 주석 갱신 2026-12-23 04:35 KST. 한글 2024 인쇄 PDF와 2026-12-23 Visual Sweep 96 DPI로 비교했다.
//! 17560425.hwp 1~4쪽 각각 Native와 fresh WASM의 2px 실루엣 raw는 100.00%이고 두 경로 최저도 100.00%다.
//! mydocs/pr/assets/docs1270/{native,wasm}.tsv와 1·4쪽 PNG, pdf/docs1270/17560425-hwp-2024.pdf 참조.
//! 나머지 입력은 스트림 선택 대조군이다. 좌표는 고정하지 않는다.

use rhwp::DocumentCore;
use std::io::{Cursor, Read, Seek, SeekFrom, Write};

fn sample(id: u32) -> Vec<u8> {
    std::fs::read(format!("samples/docs1270/{id}.hwp")).unwrap()
}

fn uses_view(doc: &DocumentCore) -> bool {
    doc.document().sections[0]
        .raw_provenance
        .as_ref()
        .is_some_and(|seal| seal.from_viewtext)
}

fn body(doc: &DocumentCore) -> String {
    // 개정일과 조항이 표 안에 있으므로 셀 문단까지 포함한 저장 결과를 읽는다.
    let bytes = doc.export_hwpx_native().unwrap();
    let mut xml = String::new();
    zip::ZipArchive::new(Cursor::new(bytes))
        .unwrap()
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let section = roxmltree::Document::parse(&xml).unwrap();
    section
        .descendants()
        .filter(|node| node.has_tag_name("t"))
        .filter_map(|node| node.text())
        .collect()
}

#[test]
fn docs1270_current_revision_survives_edit_and_repeated_save() {
    let original = sample(17560425);
    for hwp in [false, true] {
        let mut doc = DocumentCore::from_bytes(&original).unwrap();
        assert!(!uses_view(&doc));
        let text = body(&doc);
        assert_eq!(text.chars().count(), 4173);
        assert!(text.contains("2023. 12. 26."));
        assert!(!text.contains("2022. 6. 7."));
        assert!(text.contains("제26조의2제2항제6호"));
        let unedited = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
        assert_eq!(body(&unedited), text);
        doc.insert_text_native(0, 0, 0, "확인").unwrap();
        for _ in 0..2 {
            let bytes = if hwp {
                doc.export_hwp_native().unwrap()
            } else {
                doc.export_hwpx_native().unwrap()
            };
            doc = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(body(&doc), format!("확인{text}"));
        }
    }
}

#[test]
fn docs1270_keep_view_for_tracking_and_valid_references() {
    assert!(uses_view(
        &DocumentCore::from_bytes(&sample(17560427)).unwrap()
    ));
    for id in [16828271, 17302463, 17443009] {
        let doc = DocumentCore::from_bytes(&sample(id)).unwrap();
        assert!(!uses_view(&doc));
        assert_eq!(
            body(&doc),
            body(&DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap())
        );
    }
    // 같은 입력에서 HWP 5.0 FileHeader의 변경 추적 비트만 켠다.
    let mut tracked = cfb::CompoundFile::open(Cursor::new(sample(17560425))).unwrap();
    {
        let mut header = tracked.open_stream("/FileHeader").unwrap();
        header.seek(SeekFrom::Start(37)).unwrap();
        let mut high = [0];
        header.read_exact(&mut high).unwrap();
        header.seek(SeekFrom::Start(37)).unwrap();
        header.write_all(&[high[0] | 0x40]).unwrap();
    }
    assert!(uses_view(
        &DocumentCore::from_bytes(&tracked.into_inner().into_inner()).unwrap()
    ));

    // 변경 추적이 없어도 유효한 ViewText가 있으면 원래 우선순위를 보존한다.
    let mut valid = cfb::CompoundFile::open(Cursor::new(sample(17560425))).unwrap();
    let mut stream = Vec::new();
    valid
        .open_stream("/BodyText/Section0")
        .unwrap()
        .read_to_end(&mut stream)
        .unwrap();
    valid
        .create_stream("/ViewText/Section0")
        .unwrap()
        .write_all(&stream)
        .unwrap();
    assert!(uses_view(
        &DocumentCore::from_bytes(&valid.into_inner().into_inner()).unwrap()
    ));
}
