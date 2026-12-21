//! 관계형: 공개 쪽 항목과 문단 내용 조회 API의 관계 검증. 화면 픽셀 측정 대상 아님.
//! 주석 갱신: 2026-12-21T21:30:00+09:00.
//! 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10161/analysis.md.
use rhwp::DocumentCore;

#[test]
fn content_page_lookup_matches_nonempty_items_and_does_not_change_document() {
    let core =
        DocumentCore::from_bytes(include_bytes!("../../samples/issue10380/widow-reopen.hwpx"))
            .unwrap();
    let before = core.export_hwpx_native().unwrap();
    assert_eq!(core.find_pages_for_paragraph(0, 1).unwrap(), vec![0, 1]);
    assert_eq!(
        core.find_content_pages_for_paragraph(0, 1).unwrap(),
        vec![0, 1]
    );
    assert_eq!(
        core.find_content_pages_for_paragraph(0, 2).unwrap(),
        vec![1]
    );
    assert!(core.find_content_pages_for_paragraph(1, 0).is_err());
    assert!(core.find_content_pages_for_paragraph(0, 999).is_err());
    assert_eq!(core.export_hwpx_native().unwrap(), before);
}

#[test]
fn content_pages_use_document_global_indices_across_sections() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/semanticist21-20261124-rework/two-sections-2020.hwpx"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 4);
    for (section, paragraph, expected) in [(0, 0, 0), (0, 1, 1), (1, 0, 2), (1, 1, 3)] {
        assert_eq!(
            core.find_pages_for_paragraph(section, paragraph).unwrap(),
            vec![expected]
        );
        assert_eq!(
            core.find_content_pages_for_paragraph(section, paragraph)
                .unwrap(),
            vec![expected]
        );
    }
}
