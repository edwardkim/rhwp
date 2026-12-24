//! #9663·#10385. 미주와 수식이 있는 첫 줄의 편집과 전체 조판을 대조한다.
//! 공개 교육 문서 두 종의 편집 후 페이지 경계·SVG·저장 결과를 같은 엔진에서 비교한다.
//! 입력 전후가 다른 편집 문서이므로 원본 인쇄본을 편집 결과의 기준으로 쓰지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::DocumentCore;

fn verify_opening_edit(bytes: &[u8], first_edit_changes_profile: bool) {
    let mut edited = DocumentCore::from_bytes(bytes).unwrap();
    let mut full = DocumentCore::from_bytes(bytes).unwrap();
    for (step, text) in [
        "가",
        "나",
        "다",
        "길어진 문단을 다시 조판하는 검증 입력입니다",
    ]
    .into_iter()
    .enumerate()
    {
        let before = WorkCounters::current();
        edited.insert_text_native(0, 0, 1 + step, text).unwrap();
        let work = WorkCounters::current().since(before).typeset_paragraphs;
        if (step == 0 && first_edit_changes_profile) || step == 3 {
            assert!(work > 0, "편집 정책이나 줄 경계가 바뀌면 재조판해야 한다");
        } else {
            assert_eq!(work, 0, "줄과 미주 소유가 같은 경우 쪽을 재사용한다");
        }
        full.begin_batch_native().unwrap();
        full.insert_text_native(0, 0, 1 + step, text).unwrap();
        full.end_batch_native().unwrap();
        assert_eq!(edited.page_count(), full.page_count());
        assert_eq!(
            edited.dump_page_items_json(None),
            full.dump_page_items_json(None)
        );
        for page in 0..edited.page_count() {
            assert_eq!(
                edited.render_page_svg_native(page).unwrap(),
                full.render_page_svg_native(page).unwrap(),
                "편집 {step}, {}쪽",
                page + 1
            );
        }
        let saved = edited.export_hwpx_native().unwrap();
        assert_eq!(saved, full.export_hwpx_native().unwrap());
        let reopened = DocumentCore::from_bytes(&saved).unwrap();
        assert_eq!(
            reopened.document().sections[0].paragraphs[0].text,
            edited.document().sections[0].paragraphs[0].text
        );
    }
}

#[test]
fn first_hwp_edit_changes_stored_layout_policy() {
    verify_opening_edit(
        include_bytes!("../../samples/3-09월_교육_통합_2024-격자기준쪽.hwp"),
        true,
    );
}

#[test]
fn hwpx_opening_line_reuses_page_ownership_until_wrap() {
    verify_opening_edit(
        include_bytes!("../../samples/3-09월_교육_통합_2024-구분선아래20구분선위20.hwpx"),
        false,
    );
}
