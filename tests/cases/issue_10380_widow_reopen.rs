//! 고정형: 독립 합성 문서의 외톨이줄 방지, 쪽수 및 시작 위치, 저장 및 재열기 계약. 한컴 2024 Print 기준 Native 9쪽 전부 100.00% 확인. fresh WASM은 최종 검증 기록 참조.
//! 주석 갱신: 2026-12-21T21:30:00+09:00.
//! 근거: mydocs/pr/assets/issues-oldest-batch14-20261221/10380/analysis.md.
#[test]
fn issue10380_widow_edit_retains_saved_page_boundary_after_reopen() {
    use rhwp::DocumentCore;
    let state = |core: &DocumentCore| {
        let starts: serde_json::Value =
            serde_json::from_str(&core.page_caret_starts().unwrap()).unwrap();
        (core.page_count(), starts[1]["pos"].as_u64().unwrap())
    };
    for (data, expected) in [
        (
            include_bytes!("../../samples/issue10380/widow-reopen.hwpx").as_slice(),
            (3, 559),
        ),
        (
            include_bytes!("../../samples/issue10380/widow-edit.hwpx").as_slice(),
            (2, 559),
        ),
        (
            include_bytes!("../../samples/issue10380/widow-off.hwpx").as_slice(),
            (2, 602),
        ),
    ] {
        let mut core = DocumentCore::from_bytes(data).unwrap();
        assert_eq!(state(&core), expected);
        core.replace_text_native(0, 1, 602, 1, "달").unwrap();
        assert_eq!(state(&core), expected);
        let reopened = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
        assert_eq!(state(&reopened), expected);
    }
}
