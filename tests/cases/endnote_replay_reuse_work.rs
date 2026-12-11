//! 검사 유형: 관계형(작업량 계수). 시계·절대 좌표·golden 핀 없음.
//! 주석 갱신: 2026-12-11 KST (새 파일)
//!
//! [#10177] 미주 단 맞춤 판정은 같은 단을 여러 번 재생하고, 이어지는 재생은 거의 같은
//! 문단을 다시 놓는다. 앞 재생이 준비한 문단(복제본과 구성)을 판이 같은 동안 다시 쓰는지,
//! 그리고 고쳐진 문단은 다시 쓰지 않는지를 현재 스레드의 작업량 계수기로 고정한다.
//!
//! 2026-12-11 계수(`samples/3-10월_교육_통합_2022.hwpx` 를 한 번 조판, #10184 의 HEAD df5976c2c3 과 비교):
//! 단 바닥 재생 686회는 문단 12,177개를 놓고, 잉크 범위 재생은 9,760개를 놓는다. 수정 전에는
//! 놓을 때마다 문단을 복제하고 구성했다(단 바닥은 자리 준비까지 13,158회, 잉크 범위는 9,760회
//! 이상). 수정 후에는 단 바닥 1,590회(이 가운데 981회는 빈 자리를 처음 만드는 것), 잉크 범위
//! 605회만 준비한다. 조판 중에 고쳐진 미주 문단은 판이 바뀌어 다시 준비한다(이 표본은
//! 미주의 마지막 줄 간격을 45번 고치므로 45회). 문단을 고쳐도 판을 바꾸지 않으면 이 값이
//! 0이 되고, 재생이 고치기 전 문단을 다시 쓴다.
//! 이 변경은 조판 결과를 바꾸지 않는다. 이 테스트는 작업량만 본다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters;
use rhwp::document_core::DocumentCore;

fn read_fixture(path: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("read {path}: {error}"))
}

#[test]
fn endnote_column_replays_reuse_what_earlier_replays_prepared() {
    let bytes = read_fixture("samples/3-10월_교육_통합_2022.hwpx");
    let bottom_prepared_before = perf_counters::thread_endnote_replay_slots_prepared();
    let bottom_placed_before = perf_counters::thread_endnote_replay_paragraphs_placed();
    let extent_prepared_before = perf_counters::thread_endnote_extent_replay_paragraphs_prepared();
    let extent_placed_before = perf_counters::thread_endnote_extent_replay_paragraphs_placed();
    let refreshed_before = perf_counters::thread_endnote_replay_paragraphs_refreshed();
    let core = DocumentCore::from_bytes(&bytes).expect("parse fixture");
    assert!(core.page_count() > 0);
    let bottom_prepared =
        perf_counters::thread_endnote_replay_slots_prepared() - bottom_prepared_before;
    let bottom_placed =
        perf_counters::thread_endnote_replay_paragraphs_placed() - bottom_placed_before;
    let extent_prepared =
        perf_counters::thread_endnote_extent_replay_paragraphs_prepared() - extent_prepared_before;
    let extent_placed =
        perf_counters::thread_endnote_extent_replay_paragraphs_placed() - extent_placed_before;

    let refreshed = perf_counters::thread_endnote_replay_paragraphs_refreshed() - refreshed_before;
    assert!(
        bottom_placed > 1_000 && extent_placed > 1_000,
        "표본은 미주 단을 여러 번 재생해야 한다: 단 바닥 {bottom_placed}, 잉크 범위 {extent_placed}"
    );
    // 재생마다 놓는 문단을 모두 준비하면 준비 횟수가 놓은 문단 수 이상이다.
    // 다시 쓰면 문단이 새로 생기거나 바뀔 때만 준비하므로 그 몇 분의 일이다.
    assert!(
        bottom_prepared * 3 < bottom_placed,
        "단 바닥 재생은 판이 같은 문단을 다시 준비하지 않아야 한다: 준비 {bottom_prepared}, 놓은 문단 {bottom_placed}"
    );
    assert!(
        extent_prepared * 3 < extent_placed,
        "잉크 범위 재생은 판이 같은 문단을 다시 준비하지 않아야 한다: 준비 {extent_prepared}, 놓은 문단 {extent_placed}"
    );
    // 다시 쓰는 것은 내용이 같은 문단뿐이어야 한다. 이 표본은 조판 중에 미주의 마지막 줄
    // 간격을 미주 사이 간격으로 고친다(`apply_endnote_tail_spacing`, 45회). 고친 문단은
    // 판이 바뀌므로 보관한 것을 버리고 다시 준비한다.
    assert!(
        refreshed > 0,
        "고친 미주 문단은 보관한 것을 다시 쓰지 않아야 한다: 판이 바뀌어 다시 준비한 횟수 {refreshed}"
    );
}
