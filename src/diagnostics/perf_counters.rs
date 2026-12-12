//! [#4126/#4128/#4129 회귀 가드] 결정적(비-시계) 성능 회귀 판별용 프로세스 누적 카운터.
//!
//! 통합 테스트가 "콜드 캐럿 질의 1회가 page render tree 를 몇 번 짓는가"(#4126/#4128),
//! "분할 표 컷 높이 평가가 셀 유닛을 총 몇 개 스캔하는가"(#4129)를 상한으로 고정한다.
//! 시계 기반 판별은 CI 러너 편차로 플레이크가 나므로 작업량 카운터로 판별한다.
//! 프로세스 전역 누적 카운터를 쓰는 테스트는 파일당 1개(전용 프로세스)로 두고, 측정 구간
//! 직전에 [`reset`]을 호출한다. generated integration suite처럼 여러 테스트가 한 프로세스에서
//! 병렬 실행될 때 page tree 측정은 current-thread 카운터를 사용한다.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

thread_local! {
    static THREAD_PAGE_TREE_BUILDS: Cell<u64> = const { Cell::new(0) };
    static THREAD_EQUATION_FRAME_LAYOUTS: Cell<u64> = const { Cell::new(0) };
    static THREAD_EQUATION_KEY_COPIES: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_REPLAY_SLOTS_PREPARED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_REPLAY_PARAGRAPHS_PLACED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_EXTENT_REPLAY_PARAGRAPHS_PREPARED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_EXTENT_REPLAY_PARAGRAPHS_PLACED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_REPLAY_PARAGRAPHS_REFRESHED: Cell<u64> = const { Cell::new(0) };
    static THREAD_COLUMN_ITEMS_LAID_OUT: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_REPLAYS_RESUMED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_REPLAY_ITEMS_SKIPPED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_EXTENT_REPLAYS_RESUMED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_EXTENT_REPLAY_ITEMS_SKIPPED: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_REPLAY_STATES_TAKEN: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_REPLAY_STATES_KEPT: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_EXTENT_REPLAY_STATES_TAKEN: Cell<u64> = const { Cell::new(0) };
    static THREAD_ENDNOTE_EXTENT_REPLAY_STATES_KEPT: Cell<u64> = const { Cell::new(0) };
}

/// `DocumentCore::build_page_tree` (비캐시 빌드) 호출 누적.
pub static PAGE_TREE_BUILDS: AtomicU64 = AtomicU64::new(0);

/// `mixed_nested_flow_extra_from_cut` 이 스캔한 셀 유닛 누적 (호출당 방문 유닛 수 합산).
pub static MIXED_NESTED_UNITS_SCANNED: AtomicU64 = AtomicU64::new(0);

pub fn page_tree_builds() -> u64 {
    PAGE_TREE_BUILDS.load(Ordering::Relaxed)
}

/// 현재 테스트/호출 스레드에서 발생한 `DocumentCore::build_page_tree` 호출 누적.
///
/// 다른 테스트 스레드의 빌드를 포함하지 않으므로 generated integration suite의
/// 병렬 실행에서도 측정 구간을 격리할 수 있다.
pub fn thread_page_tree_builds() -> u64 {
    THREAD_PAGE_TREE_BUILDS.with(Cell::get)
}

pub fn mixed_nested_units_scanned() -> u64 {
    MIXED_NESTED_UNITS_SCANNED.load(Ordering::Relaxed)
}

pub fn reset() {
    PAGE_TREE_BUILDS.store(0, Ordering::Relaxed);
    MIXED_NESTED_UNITS_SCANNED.store(0, Ordering::Relaxed);
    reset_thread_page_tree_builds();
}

/// 현재 스레드의 page tree build 누적만 초기화한다.
pub fn reset_thread_page_tree_builds() {
    THREAD_PAGE_TREE_BUILDS.with(|builds| builds.set(0));
}

/// 전역 및 current-thread page tree build 누적을 함께 기록한다.
pub(crate) fn record_page_tree_build() {
    PAGE_TREE_BUILDS.fetch_add(1, Ordering::Relaxed);
    THREAD_PAGE_TREE_BUILDS.with(|builds| builds.set(builds.get().saturating_add(1)));
}

/// 현재 스레드에서 단순 수식 프레임을 실제로 계산(파싱·수식 배치)한 누적 횟수.
pub fn thread_equation_frame_layouts() -> u64 {
    THREAD_EQUATION_FRAME_LAYOUTS.with(Cell::get)
}

pub(crate) fn record_equation_frame_layout() {
    THREAD_EQUATION_FRAME_LAYOUTS.with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드에서 수식 캐시가 새 결과를 보관하려고 수식 키의 문자열을 복제한 누적 횟수.
/// 이미 보관한 수식을 다시 묻는 조회는 이 값을 늘리지 않는다.
pub fn thread_equation_key_copies() -> u64 {
    THREAD_EQUATION_KEY_COPIES.with(Cell::get)
}

pub(crate) fn record_equation_key_copy() {
    THREAD_EQUATION_KEY_COPIES.with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드에서 미주 단 재생이 새로 만들거나 구성한 문단 자리의 누적 수.
pub fn thread_endnote_replay_slots_prepared() -> u64 {
    THREAD_ENDNOTE_REPLAY_SLOTS_PREPARED.with(Cell::get)
}

/// 현재 스레드에서 미주 단 재생이 단에 놓은 문단의 누적 수.
pub fn thread_endnote_replay_paragraphs_placed() -> u64 {
    THREAD_ENDNOTE_REPLAY_PARAGRAPHS_PLACED.with(Cell::get)
}

pub(crate) fn record_endnote_replay(prepared: usize, placed: usize) {
    THREAD_ENDNOTE_REPLAY_SLOTS_PREPARED
        .with(|count| count.set(count.get().saturating_add(prepared as u64)));
    THREAD_ENDNOTE_REPLAY_PARAGRAPHS_PLACED
        .with(|count| count.set(count.get().saturating_add(placed as u64)));
}

/// 현재 스레드에서 미주 단의 잉크 범위 재생이 새로 구성한 문단의 누적 수.
pub fn thread_endnote_extent_replay_paragraphs_prepared() -> u64 {
    THREAD_ENDNOTE_EXTENT_REPLAY_PARAGRAPHS_PREPARED.with(Cell::get)
}

/// 현재 스레드에서 미주 단의 잉크 범위 재생이 단에 놓은 문단의 누적 수.
pub fn thread_endnote_extent_replay_paragraphs_placed() -> u64 {
    THREAD_ENDNOTE_EXTENT_REPLAY_PARAGRAPHS_PLACED.with(Cell::get)
}

pub(crate) fn record_endnote_extent_replay(prepared: usize, placed: usize) {
    THREAD_ENDNOTE_EXTENT_REPLAY_PARAGRAPHS_PREPARED
        .with(|count| count.set(count.get().saturating_add(prepared as u64)));
    THREAD_ENDNOTE_EXTENT_REPLAY_PARAGRAPHS_PLACED
        .with(|count| count.set(count.get().saturating_add(placed as u64)));
}

/// 현재 스레드에서 미주 단 재생이 보관해 둔 문단을, 판이 바뀌어 버리고 다시 준비한 누적 수.
pub fn thread_endnote_replay_paragraphs_refreshed() -> u64 {
    THREAD_ENDNOTE_REPLAY_PARAGRAPHS_REFRESHED.with(Cell::get)
}

pub(crate) fn record_endnote_replay_refresh() {
    THREAD_ENDNOTE_REPLAY_PARAGRAPHS_REFRESHED
        .with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드에서 단 조판(`build_single_column`)이 놓은 항목의 누적 수. 그리기와 측정을 모두 센다.
pub fn thread_column_items_laid_out() -> u64 {
    THREAD_COLUMN_ITEMS_LAID_OUT.with(Cell::get)
}

pub(crate) fn record_column_item_layout() {
    THREAD_COLUMN_ITEMS_LAID_OUT.with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드에서 미주 단 바닥 재생이 앞 재생의 상태에서 이어 간 누적 횟수.
pub fn thread_endnote_replays_resumed() -> u64 {
    THREAD_ENDNOTE_REPLAYS_RESUMED.with(Cell::get)
}

/// 현재 스레드에서 이어 간 재생이 다시 놓지 않은 항목의 누적 수.
pub fn thread_endnote_replay_items_skipped() -> u64 {
    THREAD_ENDNOTE_REPLAY_ITEMS_SKIPPED.with(Cell::get)
}

pub(crate) fn record_endnote_replay_resume(skipped: usize) {
    THREAD_ENDNOTE_REPLAYS_RESUMED.with(|count| count.set(count.get().saturating_add(1)));
    THREAD_ENDNOTE_REPLAY_ITEMS_SKIPPED
        .with(|count| count.set(count.get().saturating_add(skipped as u64)));
}

/// 현재 스레드에서 미주 잉크 범위 재생이 앞 재생의 상태에서 이어 간 누적 횟수.
pub fn thread_endnote_extent_replays_resumed() -> u64 {
    THREAD_ENDNOTE_EXTENT_REPLAYS_RESUMED.with(Cell::get)
}

/// 현재 스레드에서 이어 간 잉크 범위 재생이 다시 놓지 않은 항목의 누적 수.
pub fn thread_endnote_extent_replay_items_skipped() -> u64 {
    THREAD_ENDNOTE_EXTENT_REPLAY_ITEMS_SKIPPED.with(Cell::get)
}

pub(crate) fn record_endnote_extent_replay_resume(skipped: usize) {
    THREAD_ENDNOTE_EXTENT_REPLAYS_RESUMED.with(|count| count.set(count.get().saturating_add(1)));
    THREAD_ENDNOTE_EXTENT_REPLAY_ITEMS_SKIPPED
        .with(|count| count.set(count.get().saturating_add(skipped as u64)));
}

/// 현재 스레드에서 이어 간 미주 단 바닥 재생 가운데 남겨 둔 조판 상태를 복제하지 않고 받아서
/// 쓴 누적 횟수. 이어 간 횟수에서 이 값을 뺀 만큼은 남겨 둔 상태를 복제해서 이어 갔다.
pub fn thread_endnote_replay_states_taken() -> u64 {
    THREAD_ENDNOTE_REPLAY_STATES_TAKEN.with(Cell::get)
}

pub(crate) fn record_endnote_replay_state_taken() {
    THREAD_ENDNOTE_REPLAY_STATES_TAKEN.with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드에서 미주 단 바닥 재생이 조판 상태를 새로 남긴 누적 횟수. 남길 때마다 그때까지
/// 만든 단의 렌더 노드 트리를 한 번 복제한다.
pub fn thread_endnote_replay_states_kept() -> u64 {
    THREAD_ENDNOTE_REPLAY_STATES_KEPT.with(Cell::get)
}

pub(crate) fn record_endnote_replay_state_kept() {
    THREAD_ENDNOTE_REPLAY_STATES_KEPT.with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드에서 이어 간 미주 잉크 범위 재생 가운데 남겨 둔 조판 상태를 복제하지 않고
/// 받아서 쓴 누적 횟수.
pub fn thread_endnote_extent_replay_states_taken() -> u64 {
    THREAD_ENDNOTE_EXTENT_REPLAY_STATES_TAKEN.with(Cell::get)
}

pub(crate) fn record_endnote_extent_replay_state_taken() {
    THREAD_ENDNOTE_EXTENT_REPLAY_STATES_TAKEN
        .with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드에서 미주 잉크 범위 재생이 조판 상태를 새로 남긴 누적 횟수.
pub fn thread_endnote_extent_replay_states_kept() -> u64 {
    THREAD_ENDNOTE_EXTENT_REPLAY_STATES_KEPT.with(Cell::get)
}

pub(crate) fn record_endnote_extent_replay_state_kept() {
    THREAD_ENDNOTE_EXTENT_REPLAY_STATES_KEPT.with(|count| count.set(count.get().saturating_add(1)));
}
