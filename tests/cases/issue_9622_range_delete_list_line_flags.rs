//! #9622: both deletion paths preserve the following page reset and list-row indentation.
use rhwp::{model::paragraph::LineSeg, DocumentCore};

#[test]
fn deleting_across_numbered_paragraphs_preserves_hanging_indent_after_save() {
    let mut doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue5701/1270000-202200012_slice_p76_rewound_host.hwp"
    ))
    .unwrap();
    let original = &doc.document().sections[0].paragraphs[5];
    assert!(original.line_segs[1..]
        .iter()
        .all(|line| line.tag & LineSeg::TAG_INDENTATION != 0));
    doc.delete_range_native(0, 5, 0, 6, 2, None).unwrap();
    let reopened = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    // 한글 2024는 넷째 줄까지 표 아래에 놓고 다섯째 줄을 다음 쪽 맨 위에 놓는다. 편집 중에는 앞줄에 이어 세고,
    // 저장할 때 새 쪽의 첫 줄을 0으로 적는다.
    for (candidate, page_start) in [(&doc, 10330), (&reopened, 0)] {
        assert_eq!(candidate.page_count(), 2);
        let paragraphs = &candidate.document().sections[0].paragraphs;
        let lines = &paragraphs[5].line_segs;
        assert_eq!(lines.len(), 3);
        assert_eq!(
            lines[0].tag & LineSeg::TAG_PARAGRAPH_HEAD,
            LineSeg::TAG_PARAGRAPH_HEAD
        );
        assert!(lines[1..]
            .iter()
            .all(|line| line.tag & LineSeg::TAG_INDENTATION != 0));
        let split = &paragraphs[7].line_segs;
        assert!(split.len() >= 5);
        assert_eq!(
            split[1..5]
                .iter()
                .map(|line| line.vertical_pos)
                .collect::<Vec<_>>(),
            [3130, 5530, 7930, page_start]
        );
    }
}
