//! [#4126/#4128/#4129 회귀 가드] 결정적(비-시계) 성능 회귀 판별용 프로세스 누적 카운터.
//!
//! 통합 테스트가 "콜드 캐럿 질의 1회가 page render tree 를 몇 번 짓는가"(#4126/#4128),
//! "분할 표 컷 높이 평가가 셀 유닛을 총 몇 개 스캔하는가"(#4129)를 상한으로 고정한다.
//! 시계 기반 판별은 CI 러너 편차로 플레이크가 나므로 작업량 카운터로 판별한다.
//! 프로세스 전역 누적 카운터를 쓰는 테스트는 파일당 1개(전용 프로세스)로 두고, 측정 구간
//! 직전에 [`reset`]을 호출한다. generated integration suite처럼 여러 테스트가 한 프로세스에서
//! 병렬 실행될 때 page tree 측정은 current-thread 카운터를 사용한다.
//! 벤치와 편집·렌더 검사는 [`WorkCounters::current`]로 구간 양 끝을 읽고
//! [`WorkCounters::since`]로 차이를 구한다. 이 카운터는 [`reset`]과 독립적이다.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

thread_local! {
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_REPLAY_INDEXES: Cell<u64> = const { Cell::new(0) };
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_CONTENT_DIGESTS: Cell<u64> = const { Cell::new(0) };
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_KEY_TEXT_BYTES: Cell<u64> = const { Cell::new(0) };
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_TYPEFACE_CHAIN_BUILDS: Cell<u64> = const { Cell::new(0) };
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_CHARACTER_FALLBACK_QUERIES: Cell<u64> = const { Cell::new(0) };
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_FAMILY_ENUMERATIONS: Cell<u64> = const { Cell::new(0) };
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_FONT_SOURCE_COPIES: Cell<u64> = const { Cell::new(0) };
    #[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
    static THREAD_SKIA_POSTSCRIPT_NAME_READS: Cell<u64> = const { Cell::new(0) };
    static THREAD_PAGE_TREE_COPIES: Cell<u64> = const { Cell::new(0) };
    static THREAD_LAYER_TREE_COPIES: Cell<u64> = const { Cell::new(0) };
    static THREAD_LAYER_TREE_BUILDS: Cell<u64> = const { Cell::new(0) };
    static THREAD_TYPESET_PARAGRAPHS: Cell<u64> = const { Cell::new(0) };
    static THREAD_DOCUMENT_SNAPSHOTS: Cell<u64> = const { Cell::new(0) };
    static THREAD_CELL_UNIT_PARAGRAPHS: Cell<u64> = const { Cell::new(0) };
    static THREAD_TABLE_ROW_HEIGHT_SOLVES: Cell<u64> = const { Cell::new(0) };
    static THREAD_CELL_PARAGRAPH_COMPOSITIONS: Cell<u64> = const { Cell::new(0) };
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

/// 호출 스레드의 작업량. worker나 병렬 테스트의 작업은 포함하지 않는다.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkCounters {
    /// PageRenderTree 전체 복사 횟수. Arc 복제나 빌림은 제외한다.
    pub page_tree_copies: u64,
    /// 렌더 트리로부터 새로 만든 쪽 레이어 트리 수.
    pub layer_tree_builds: u64,
    /// 각 조판 패스에서 배치를 마친 구역 본문 문단 수. 셀 내부 문단은 제외한다.
    pub typeset_paragraphs: u64,
    /// save_snapshot_native로 새로 저장한 스냅샷 수. 복원은 제외한다.
    pub document_snapshots: u64,
    /// 셀 유닛 캐시 미스 때마다 처리한 셀의 직속 문단 수 합계.
    pub cell_unit_paragraphs: u64,
}

impl WorkCounters {
    pub fn current() -> Self {
        Self {
            page_tree_copies: THREAD_PAGE_TREE_COPIES.with(Cell::get),
            layer_tree_builds: THREAD_LAYER_TREE_BUILDS.with(Cell::get),
            typeset_paragraphs: THREAD_TYPESET_PARAGRAPHS.with(Cell::get),
            document_snapshots: THREAD_DOCUMENT_SNAPSHOTS.with(Cell::get),
            cell_unit_paragraphs: THREAD_CELL_UNIT_PARAGRAPHS.with(Cell::get),
        }
    }

    /// 같은 스레드에서 읽은 이전 값 이후의 증가량을 구한다.
    #[must_use]
    pub fn since(self, before: Self) -> Self {
        self.combine(before, u64::saturating_sub)
    }

    fn combine(self, other: Self, op: fn(u64, u64) -> u64) -> Self {
        Self {
            page_tree_copies: op(self.page_tree_copies, other.page_tree_copies),
            layer_tree_builds: op(self.layer_tree_builds, other.layer_tree_builds),
            typeset_paragraphs: op(self.typeset_paragraphs, other.typeset_paragraphs),
            document_snapshots: op(self.document_snapshots, other.document_snapshots),
            cell_unit_paragraphs: op(self.cell_unit_paragraphs, other.cell_unit_paragraphs),
        }
    }
}

impl std::ops::AddAssign for WorkCounters {
    fn add_assign(&mut self, rhs: Self) {
        *self = self.combine(rhs, u64::saturating_add);
    }
}

/// 현재 스레드에서 Skia 글꼴 원본 전체를 메모리 Data로 복사한 횟수다.
/// 파일 매핑과 공유 참조 복제, 호환성을 위한 개별 face 재포장은 제외한다.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_font_source_copies() -> u64 {
    THREAD_SKIA_FONT_SOURCE_COPIES.with(Cell::get)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_font_source_copy() {
    THREAD_SKIA_FONT_SOURCE_COPIES.with(|count| count.set(count.get().saturating_add(1)));
}

/// 호출 스레드에서 PostScript 이름을 찾으려고 연 시스템 face 수.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_postscript_name_reads() -> u64 {
    THREAD_SKIA_POSTSCRIPT_NAME_READS.with(Cell::get)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_postscript_name_read() {
    THREAD_SKIA_POSTSCRIPT_NAME_READS.with(|count| count.set(count.get().saturating_add(1)));
}

/// 호출 스레드에서 기본 서체 관리자의 시스템 family 목록을 열거한 횟수.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_family_enumerations() -> u64 {
    THREAD_SKIA_FAMILY_ENUMERATIONS.with(Cell::get)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_family_enumeration() {
    THREAD_SKIA_FAMILY_ENUMERATIONS.with(|count| count.set(count.get().saturating_add(1)));
}

/// 호출 스레드에서 family 순서대로 글꼴 후보 목록을 새로 만든 횟수.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_typeface_chain_builds() -> u64 {
    THREAD_SKIA_TYPEFACE_CHAIN_BUILDS.with(Cell::get)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_typeface_chain_build() {
    THREAD_SKIA_TYPEFACE_CHAIN_BUILDS.with(|count| count.set(count.get().saturating_add(1)));
}

/// 호출 스레드에서 후보 목록에 없는 글자의 대체 face를 플랫폼과 공급 글꼴에서 찾은 횟수.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_character_fallback_queries() -> u64 {
    THREAD_SKIA_CHARACTER_FALLBACK_QUERIES.with(Cell::get)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_character_fallback_query() {
    THREAD_SKIA_CHARACTER_FALLBACK_QUERIES.with(|count| count.set(count.get().saturating_add(1)));
}

/// 같은 불변 쪽과 재생 모드에서 재사용할 수 있는 색인의 실제 생성 횟수.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_replay_indexes() -> u64 {
    THREAD_SKIA_REPLAY_INDEXES.with(Cell::get)
}

/// 정적 그림과 글리프 키를 위해 원본을 읽어 digest를 계산한 횟수.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_content_digests() -> u64 {
    THREAD_SKIA_CONTENT_DIGESTS.with(Cell::get)
}

/// Skia 캐시의 키와 항목 크기를 구하려고 Debug 글로 적은 바이트 수.
/// 키에 원본 그대로 섞은 그림 바이트는 제외한다.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub fn thread_skia_key_text_bytes() -> u64 {
    THREAD_SKIA_KEY_TEXT_BYTES.with(Cell::get)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_replay_index() {
    THREAD_SKIA_REPLAY_INDEXES.with(|count| count.set(count.get().saturating_add(1)));
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_content_digest() {
    THREAD_SKIA_CONTENT_DIGESTS.with(|count| count.set(count.get().saturating_add(1)));
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) fn record_skia_key_text(bytes: usize) {
    THREAD_SKIA_KEY_TEXT_BYTES.with(|count| count.set(count.get().saturating_add(bytes as u64)));
}

pub(crate) fn record_page_tree_copy() {
    THREAD_PAGE_TREE_COPIES.with(|count| count.set(count.get().saturating_add(1)));
}

/// 현재 스레드가 소유한 레이어 트리 전체를 복제한 횟수다. Arc 복제는 제외한다.
/// 기존 벤치 JSON의 작업량 스키마와 독립적으로 구간 양 끝의 차이를 읽는다.
pub fn thread_layer_tree_copies() -> u64 {
    THREAD_LAYER_TREE_COPIES.with(Cell::get)
}

pub(crate) fn record_layer_tree_copy() {
    THREAD_LAYER_TREE_COPIES.with(|count| count.set(count.get().saturating_add(1)));
}

pub(crate) fn record_layer_tree_build() {
    THREAD_LAYER_TREE_BUILDS.with(|count| count.set(count.get().saturating_add(1)));
}

pub(crate) fn record_typeset_paragraphs(paragraphs: usize) {
    THREAD_TYPESET_PARAGRAPHS
        .with(|count| count.set(count.get().saturating_add(paragraphs as u64)));
}

pub(crate) fn record_document_snapshot() {
    THREAD_DOCUMENT_SNAPSHOTS.with(|count| count.set(count.get().saturating_add(1)));
}

pub(crate) fn record_cell_unit_paragraphs(paragraphs: usize) {
    THREAD_CELL_UNIT_PARAGRAPHS
        .with(|count| count.set(count.get().saturating_add(paragraphs as u64)));
}

/// 호출 스레드에서 측정 원장 없이 표의 행 높이를 실제로 푼 횟수다.
/// 표를 빌린 범위 안에서 이미 푼 값을 돌려준 질의는 제외한다.
pub fn thread_table_row_height_solves() -> u64 {
    THREAD_TABLE_ROW_HEIGHT_SOLVES.with(Cell::get)
}

pub(crate) fn record_table_row_height_solve() {
    THREAD_TABLE_ROW_HEIGHT_SOLVES.with(|count| count.set(count.get().saturating_add(1)));
}

/// 호출 스레드에서 표 측정과 분할이 칸 문단의 줄을 실제로 구성한 횟수다.
/// 표를 빌린 범위 안에서 이미 구성한 줄을 돌려준 질의는 제외한다.
pub fn thread_cell_paragraph_compositions() -> u64 {
    THREAD_CELL_PARAGRAPH_COMPOSITIONS.with(Cell::get)
}

pub(crate) fn record_cell_paragraph_composition() {
    THREAD_CELL_PARAGRAPH_COMPOSITIONS.with(|count| count.set(count.get().saturating_add(1)));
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
