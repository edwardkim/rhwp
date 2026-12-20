//! 검사 유형: 관계형. 재사용 여부에 따른 배치 작업량과 출력의 동등성을 검사한다.
//! 주석 갱신 2026-12-13T01:55:21+09:00. 직전 파일 커밋 2026-12-12T19:54:27+09:00 (412a67f41d62dec6e64286dfcfff81990599e3cb).
//! 2026-12-12 96 DPI, PDFium 한컴 Print 대비 색상 경계 보정 전 2px 실루엣 raw 비교.
//! 10월 교육 HWPX 전 18쪽 최저인 11쪽에서 Native 98.11262%, fresh WASM 98.20550%.
//! 11월 실전 HWP 전 21쪽 최저인 18쪽에서 Native 98.91229%, fresh WASM 98.95215%.
//! 근거는 `mydocs/pr/assets/pr10219/README.md`의 두 원본과 쪽별 TSV에 기록한다.
//!
//! [#10177] 미주 단 맞춤 판정은 같은 단을 항목 하나씩 늘려 가며 재생하고, 재생마다 단의 첫
//! 항목부터 다시 놓는다. 앞 재생이 남긴 조판 상태에서 이어 가면 뒤의 몇 항목만 놓는다.
//! 재생은 단 바닥 재생과 잉크 범위 재생 두 가지이고 둘 다 이어 간다.
//! 남겨 둔 상태에는 그때까지 만든 단의 렌더 노드 트리가 들어 있어 복제가 비싸다. 이어 간 재생이
//! 새 상태를 남기면 앞의 상태는 더 쓰이지 않으므로, 복제하지 않고 받아서 쓴다.
//! 여기서는 네 가지를 고정한다.
//! - 이어 가면 놓는 항목이 줄고, 줄어든 만큼이 두 재생의 「건너뛴 항목」 계수의 합과 정확히 같다.
//! - 이어 간 재생의 대부분은 남겨 둔 상태를 복제하지 않고 받아서 쓴다. 후보만 바뀐 단 바닥
//!   재생은 상태를 새로 남기지 않는다.
//! - 이어 가도 조판 결과(쪽 수와 모든 쪽의 SVG)가 같다.
//! - 검증 모드에서 이어 간 재생마다 처음부터 놓은 재생과 결과가 비트 단위로 같고, 상태를 받아 쓴
//!   재생은 새 상태를 남긴다.
//!
//! 2026-12-13 계수(`samples/3-10월_교육_통합_2022.hwpx` 를 한 번 조판):
//! 끄면 단 조판이 항목 22,440개를 놓는다. 켜면 단 바닥 재생 619회가 이어 가서 9,691개를,
//! 잉크 범위 재생 503회가 이어 가서 7,799개를 건너뛰고 4,950개를 놓는다.
//! 단 바닥 재생은 이어 간 619회 가운데 513회가 상태를 받아 썼고 539회가 상태를 새로 남겼다.
//! 잉크 범위 재생은 이어 간 503회 가운데 499회가 받아 썼고 518회가 새로 남겼다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters;
use rhwp::diagnostics::replay_resume::{set_thread_mode, Mode};
use rhwp::document_core::DocumentCore;

fn read_fixture(path: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("read {path}: {error}"))
}

struct Typeset {
    core: DocumentCore,
    items_laid_out: u64,
    /// 단 바닥 재생이 이어 간 횟수와 건너뛴 항목.
    replays_resumed: u64,
    items_skipped: u64,
    /// 잉크 범위 재생이 이어 간 횟수와 건너뛴 항목.
    extent_replays_resumed: u64,
    extent_items_skipped: u64,
    /// 단 바닥 재생이 남겨 둔 상태를 복제하지 않고 받아 쓴 횟수와 상태를 새로 남긴 횟수.
    states_taken: u64,
    states_kept: u64,
    /// 잉크 범위 재생이 받아 쓴 횟수와 새로 남긴 횟수.
    extent_states_taken: u64,
    extent_states_kept: u64,
}

fn typeset(path: &str, mode: Mode) -> Typeset {
    let bytes = read_fixture(path);
    set_thread_mode(Some(mode));
    let items_before = perf_counters::thread_column_items_laid_out();
    let resumed_before = perf_counters::thread_endnote_replays_resumed();
    let skipped_before = perf_counters::thread_endnote_replay_items_skipped();
    let extent_resumed_before = perf_counters::thread_endnote_extent_replays_resumed();
    let extent_skipped_before = perf_counters::thread_endnote_extent_replay_items_skipped();
    let taken_before = perf_counters::thread_endnote_replay_states_taken();
    let kept_before = perf_counters::thread_endnote_replay_states_kept();
    let extent_taken_before = perf_counters::thread_endnote_extent_replay_states_taken();
    let extent_kept_before = perf_counters::thread_endnote_extent_replay_states_kept();
    let core = DocumentCore::from_bytes(&bytes).expect("parse fixture");
    assert!(core.page_count() > 0);
    let result = Typeset {
        items_laid_out: perf_counters::thread_column_items_laid_out() - items_before,
        replays_resumed: perf_counters::thread_endnote_replays_resumed() - resumed_before,
        items_skipped: perf_counters::thread_endnote_replay_items_skipped() - skipped_before,
        extent_replays_resumed: perf_counters::thread_endnote_extent_replays_resumed()
            - extent_resumed_before,
        extent_items_skipped: perf_counters::thread_endnote_extent_replay_items_skipped()
            - extent_skipped_before,
        states_taken: perf_counters::thread_endnote_replay_states_taken() - taken_before,
        states_kept: perf_counters::thread_endnote_replay_states_kept() - kept_before,
        extent_states_taken: perf_counters::thread_endnote_extent_replay_states_taken()
            - extent_taken_before,
        extent_states_kept: perf_counters::thread_endnote_extent_replay_states_kept()
            - extent_kept_before,
        core,
    };
    set_thread_mode(None);
    result
}

fn all_pages(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| core.render_page_svg_native(page).expect("render page"))
        .collect()
}

#[test]
fn resumed_endnote_replays_lay_out_only_the_tail() {
    let sample = "samples/3-10월_교육_통합_2022.hwpx";
    let off = typeset(sample, Mode::Off);
    let on = typeset(sample, Mode::On);
    assert_eq!(
        (
            off.replays_resumed,
            off.items_skipped,
            off.extent_replays_resumed,
            off.extent_items_skipped
        ),
        (0, 0, 0, 0),
        "끄면 이어 가지 않아야 한다"
    );
    assert!(
        on.replays_resumed > 100,
        "표본의 단 바닥 재생은 대부분 이어 가야 한다: {}회",
        on.replays_resumed
    );
    assert!(
        on.extent_replays_resumed > 100,
        "표본의 잉크 범위 재생은 대부분 이어 가야 한다: {}회",
        on.extent_replays_resumed
    );
    // 이어 간 재생은 남겨 둔 자리 앞의 항목을 놓지 않는다. 그 수가 줄어든 배치량과 같아야 한다.
    assert_eq!(
        on.items_laid_out + on.items_skipped + on.extent_items_skipped,
        off.items_laid_out,
        "놓은 항목 {} + 건너뛴 항목 {} + {} 이 끈 조판의 {} 와 같아야 한다",
        on.items_laid_out,
        on.items_skipped,
        on.extent_items_skipped,
        off.items_laid_out
    );
    // 2026-12-13: 22,440개 가운데 단 바닥 재생이 9,691개, 잉크 범위 재생이 7,799개를 건너뛴다.
    assert!(
        on.items_skipped * 3 > off.items_laid_out,
        "단 바닥 재생이 건너뛴 항목이 전체의 3분의 1을 넘어야 한다: {} / {}",
        on.items_skipped,
        off.items_laid_out
    );
    assert!(
        on.extent_items_skipped * 4 > off.items_laid_out,
        "잉크 범위 재생이 건너뛴 항목이 전체의 4분의 1을 넘어야 한다: {} / {}",
        on.extent_items_skipped,
        off.items_laid_out
    );

    assert_eq!(
        (
            off.states_taken,
            off.states_kept,
            off.extent_states_taken,
            off.extent_states_kept
        ),
        (0, 0, 0, 0),
        "끄면 상태를 남기지도 받지도 않아야 한다"
    );
    // 이어 간 재생이 새 상태를 남기면 앞의 상태를 복제하지 않고 받아서 쓴다.
    // 2026-12-13: 단 바닥 재생 619회 가운데 513회, 잉크 범위 재생 503회 가운데 499회.
    assert!(
        on.states_taken * 2 > on.replays_resumed,
        "이어 간 단 바닥 재생의 절반 넘게는 상태를 받아 써야 한다: {} / {}",
        on.states_taken,
        on.replays_resumed
    );
    assert!(
        on.extent_states_taken * 4 > on.extent_replays_resumed * 3,
        "이어 간 잉크 범위 재생의 4분의 3 넘게는 상태를 받아 써야 한다: {} / {}",
        on.extent_states_taken,
        on.extent_replays_resumed
    );
    // 단 바닥 재생은 놓인 항목 뒤에 후보를 붙여 잰다. 후보만 바뀐 재생은 남겨 둔 상태를 그대로
    // 쓰고 새로 남기지 않으므로, 새로 남긴 횟수가 이어 간 횟수보다 적다.
    assert!(
        on.states_kept < on.replays_resumed,
        "단 바닥 재생이 상태를 새로 남긴 횟수가 이어 간 횟수보다 적어야 한다: {} / {}",
        on.states_kept,
        on.replays_resumed
    );

    assert_eq!(off.core.page_count(), on.core.page_count());
    let (off_pages, on_pages) = (all_pages(&off.core), all_pages(&on.core));
    for (page, (a, b)) in off_pages.iter().zip(&on_pages).enumerate() {
        assert!(a == b, "{}쪽의 SVG 가 다르다", page + 1);
    }
}

#[test]
fn resumed_endnote_replays_match_whole_replays() {
    // 검증 모드는 이어 간 재생마다 처음부터 놓는 재생을 한 번 더 돌리고, 결과가 다르면 멈춘다.
    // 받아 쓴 상태는 보관에서 빠지므로, 받아 쓴 재생이 새 상태를 남기지 않아도 멈춘다.
    for sample in [
        "samples/3-10월_교육_통합_2022.hwpx",
        "samples/3-11월_실전_통합_2022.hwp",
    ] {
        let checked = typeset(sample, Mode::Check);
        assert!(
            checked.replays_resumed > 100,
            "{sample}: 검증할 단 바닥 재생이 있어야 한다: {}회",
            checked.replays_resumed
        );
        assert!(
            checked.extent_replays_resumed > 100,
            "{sample}: 검증할 잉크 범위 재생이 있어야 한다: {}회",
            checked.extent_replays_resumed
        );
        assert!(
            checked.states_taken > 100 && checked.extent_states_taken > 100,
            "{sample}: 상태를 받아 쓴 재생이 있어야 한다: 단 바닥 {}회, 잉크 범위 {}회",
            checked.states_taken,
            checked.extent_states_taken
        );
    }
}
