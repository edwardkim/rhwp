//! 고정형·관계형 — #8992 한글 2020 제보의 누름틀 글자 이동 순서와 필드 소속을 검사한다.
//! 주석 갱신 2026-12-30T06:54:04+09:00. 스트림 위치 검사로 페이지·픽셀 측정은 해당하지 않는다.
//! 본문·표 칸의 기준판 재현 근거는 mydocs/tech/investigations/oldest3_20261230/8992.md에 있다.
use rhwp::document_core::queries::field_query::ROOT_LIST_ID;
use rhwp::document_core::DocumentCore;

#[test]
fn filled_click_here_stops_before_its_end_code_but_an_empty_guide_does_not() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_paragraph_native(0, 1).unwrap();
    core.insert_text_native(0, 1, 0, "1234567").unwrap();
    core.insert_click_here_field_at_cursor(ROOT_LIST_ID, 1, 7, "안내문", "", "B1", true)
        .unwrap();
    let stops = |doc: &DocumentCore| {
        serde_json::from_str::<Vec<usize>>(&doc.caret_stops_json(ROOT_LIST_ID, 1)).unwrap()
    };
    let empty = stops(&core);
    assert_eq!(empty, [0, 1, 2, 3, 4, 5, 6, 7, 15, 26]);

    for (value, tail) in [
        ("홍길동", &[15, 16, 17, 18, 26][..]),
        ("😀\t", &[15, 17, 25, 33][..]),
    ] {
        core.set_field_value_by_name("B1", value).unwrap();
        let positions = stops(&core);
        assert_eq!(&positions[8..], tail, "{value:?}");
        let outside = positions.len() - 1;
        assert_eq!(
            core.cur_field_state(ROOT_LIST_ID, 1, positions[outside - 1]),
            0x12
        );
        assert_eq!(core.cur_field_state(ROOT_LIST_ID, 1, positions[outside]), 0);
    }

    core.set_field_value_by_name("B1", "").unwrap();
    assert_eq!(stops(&core), empty);
}
