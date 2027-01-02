//! 표 재개 커서·shadow flow의 소유 타입. 재개 전이는 이 모듈에서 관리한다.

mod fragment;
mod job;
mod step;

use crate::renderer::typeset::{
    paragraph, table, ComposedParagraph, FootnoteFragment, MeasuredTable, Paragraph,
    ResolvedStyleSet, TableCellFootnote, TypesetState,
};

/// [#2424] block-table continuation loop의 재개 지점.
///
/// 행과 셀별 절대 unit cut, rowspan block cut 여부, continuation 여부를 owned state로
/// 묶어 fragment budget 경계에서 그대로 보존한다.
#[derive(Debug, Clone, Default, PartialEq)]
pub(in crate::renderer::typeset) struct TableContinuationCursor {
    pub(in crate::renderer::typeset) row: usize,
    pub(in crate::renderer::typeset) start_cut: Vec<usize>,
    pub(in crate::renderer::typeset) start_cut_is_block: bool,
    /// 분할된 행의 이어받기 물리 높이. 빈 시작 조각은 유닛을 전혀 소비하지
    /// 않을 수 있고, 빈 꼬리 조각은 내용을 전부 소비한 뒤에도 공간을 남긴다.
    /// 내용 소유는 `start_cut`, 행 상자의 점유는 이 값으로 각각 보존한다.
    pub(in crate::renderer::typeset) start_row_height_override: Option<f64>,
    pub(in crate::renderer::typeset) remaining_child_row: Option<(usize, f64)>,
    pub(in crate::renderer::typeset) is_continuation: bool,
    pub(in crate::renderer::typeset) fragments_emitted: usize,
    /// fragment queue에서 이미 page에 등록한 표 각주 수.
    pub(in crate::renderer::typeset) next_table_footnote: usize,
    /// 앞 표 fragment에 번호가 찍힌 table-cell 각주의 번호 없는 tail. 다음 physical
    /// fragment의 FootnoteArea 첫 항목으로 먼저 등록해야 source 순서가 보존된다.
    pub(in crate::renderer::typeset) pending_table_footnote_fragment:
        Option<PendingTableFootnoteFragment>,
    /// [#7095] 쪽을 넘는 1×1 표의 앞 조각들이 칠한 상자 높이의 합(px).
    ///
    /// 한/글은 분할된 칸의 저장 높이를 조각 상자 높이의 합으로 적는다(7062: 700976HU =
    /// 9346.35px ↔ 정본 상자 합 9345.78px, 1382000 `pi=93/95/99` 도 0.6px 안). 저장 높이는
    /// 칸의 **최소** 높이라, 끝 조각 상자는 `max(내용, 저장 높이 − 이 합)` 이다.
    pub(in crate::renderer::typeset) single_cell_box_sum_px: f64,
    /// Actual physical space accepted for a source-owned full-width row.
    /// Content cuts do not encode the blank band used by vertical alignment.
    pub(in crate::renderer::typeset) stored_row_box_sum: Option<(usize, f64)>,
    /// 저장 블록의 원본 행 상자와 앞 조각이 실제 수용한 물리 높이.
    pub(in crate::renderer::typeset) stored_block_frame: Option<StoredBlockPhysicalFrame>,
    /// 앞 쪽이 다음 블록의 첫 행만 받고 닫았을 때 그 행 상자의 높이 `(행, px)`.
    pub(in crate::renderer::typeset) opened_block_row_box: Option<(usize, f64)>,
    /// [#7531] 행 경계를 넘는 걸침 칸(칸 색인)마다 앞 조각들이 남긴 쪽 끝 빈 띠의 합(px).
    /// 다음 조각의 scan 과 paint 가 같은 행 높이 덜기(`straddle_page_band_relief`)를 쓴다.
    pub(in crate::renderer::typeset) straddle_page_bands:
        Vec<crate::renderer::pagination::StraddleCellCarry>,
    /// 앞 조각이 쪽 프레임에서 줄인 중첩 표 끝 행. 다음 조각의 병합 칸이 이어받는다.
    pub(in crate::renderer::typeset) nested_row_trims:
        Vec<crate::renderer::pagination::NestedRowTrim>,
    /// Complete row boxes actually accepted in preceding stored fragments.
    /// Repeated headers and content cuts are separate owners.
    pub(in crate::renderer::typeset) accepted_row_boxes: Vec<Option<f64>>,
    /// 아직 끝내지 않은 일반 행의 앞 조각들이 실제로 차지한 물리 높이의 합.
    /// 다음 행으로 전진한 뒤에만 완전 행 원장에 합산한다.
    pub(in crate::renderer::typeset) pending_row_box: Option<(usize, f64)>,
    /// 나뉜 행의 선언 높이에서 앞 조각들이 그린 상자를 모두 뺀 몫. 넘긴 시작 상자는 남은 내용으로
    /// 자랄 수 있어 이 몫을 대신하지 않는다.
    pub(in crate::renderer::typeset) declared_row_rest: Option<(usize, f64)>,
    /// 원본 쪽 재시작 컷이 실제 수용한 미완료 행 상자. 내용 컷과 별도로
    /// 보존하고 같은 행의 뒤 상자가 수용되면 완료 행 장부에 합산한다.
    pub(in crate::renderer::typeset) stored_restart_row_box: Option<(usize, f64)>,
    /// 원본 쪽 프레임을 닫은 조각만으로 이어 온 미완료 일반 행의 상자 합 `(행, px)`.
    /// 한/글은 쪽을 넘는 행의 칸 높이를 조각 상자의 합으로 저장하므로, 이 합을 선언
    /// 높이에서 뺀 값이 마지막 조각의 상자다. 인증이 끊긴 행은 None 이다.
    pub(in crate::renderer::typeset) stored_body_frame_row_box: Option<(usize, f64)>,
    /// 저장 쪽 재시작 컷에서 걸침 칸의 몫으로 쪽 끝 띠까지 수용한 끝 행 상자 `(행, px)`.
    /// 다음 조각의 행 계획이 이 상자와 남은 내용을 그 행의 물리 상자로 쓴다.
    pub(in crate::renderer::typeset) stored_reset_band_row_box: Option<(usize, f64)>,
    /// 인증된 첫 물리 조각을 실제 수용한 사실. 뒤 조각의 바깥 프레임을
    /// 예산과 배치가 같은 원점에서 한 번만 다시 열도록 전달한다.
    pub(in crate::renderer::typeset) stored_fragment_outer_frame: bool,
    /// 본문 아래를 닫은 원본 첫 상자의 실제 아래 inset. 미인증은 None이다.
    /// 뒤 조각의 예산과 배치가 같은 수용 프레임을 소비한다.
    pub(in crate::renderer::typeset) stored_fragment_body_bottom_inset: Option<f64>,
}

/// 내용 컷은 빈 공간의 소비량을 나타내지 않으므로 실제 상자를 별도로 보존한다.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::renderer::typeset) struct StoredBlockPhysicalFrame {
    pub(in crate::renderer::typeset) start: usize,
    pub(in crate::renderer::typeset) end: usize,
    pub(in crate::renderer::typeset) rows: Vec<f64>,
    pub(in crate::renderer::typeset) accepted: f64,
}

/// RowBreak 표 셀 각주가 HWP 저장 vpos reset에서 물리 page를 넘을 때의 tail 정보.
///
/// 본문 각주와 달리 표 fragment가 먼저 확정된 뒤 footnote queue가 처리되므로, 첫
/// fragment를 등록한 시점에는 아직 다음 page가 없다. source index와 fragment만
/// cursor에 보존해 다음 table fragment가 끝난 뒤 같은 순서로 등록한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::renderer::typeset) struct PendingTableFootnoteFragment {
    pub(in crate::renderer::typeset) note_index: usize,
    pub(in crate::renderer::typeset) fragment: FootnoteFragment,
}

impl TableContinuationCursor {
    pub(in crate::renderer::typeset) fn skip_consumed_row(&mut self) {
        self.row = self.row.saturating_add(1);
        self.start_cut.clear();
        self.start_cut_is_block = false;
        self.start_row_height_override = None;
        self.pending_row_box = None;
        self.declared_row_rest = None;
        self.is_continuation = true;
    }

    pub(in crate::renderer::typeset) fn advance(
        &mut self,
        end_row: usize,
        split_block_start: Option<usize>,
        cut: Vec<usize>,
        has_intra_row_split: bool,
    ) {
        self.start_row_height_override = None;
        if has_intra_row_split {
            self.row = split_block_start.unwrap_or(end_row.saturating_sub(1));
            self.start_cut = cut;
            self.start_cut_is_block = split_block_start.is_some();
        } else {
            self.row = end_row;
            self.start_cut.clear();
            self.start_cut_is_block = false;
        }
        if self
            .declared_row_rest
            .is_some_and(|(row, _)| row < self.row)
        {
            self.declared_row_rest = None;
        }
        if self.pending_row_box.is_some_and(|(row, _)| row < self.row) {
            self.pending_row_box = None;
        }
        self.is_continuation = true;
        self.fragments_emitted = self.fragments_emitted.saturating_add(1);
    }

    pub(in crate::renderer::typeset) fn finish(
        &mut self,
        row_count: usize,
        emitted_fragment: bool,
    ) {
        self.row = row_count;
        self.start_cut.clear();
        self.start_cut_is_block = false;
        self.start_row_height_override = None;
        self.straddle_page_bands.clear();
        self.nested_row_trims.clear();
        self.stored_block_frame = None;
        self.opened_block_row_box = None;
        self.pending_row_box = None;
        self.declared_row_rest = None;
        if emitted_fragment {
            self.fragments_emitted = self.fragments_emitted.saturating_add(1);
        }
    }
}

/// [#2424] continuation loop 진입 전에 한번 계산하는 owned 준비 상태.
pub(in crate::renderer::typeset) struct BlockTableContinuationPreparedState {
    /// 첫 조각 전에 소비하지 않은 현재 줄 범위는 마지막 조각이 소유한다.
    pub(in crate::renderer::typeset) computed_host_tail:
        Option<crate::renderer::typeset::paragraph::metrics::FormattedHostTail>,
    /// 첫 행을 전혀 소비하지 못해 저장 호스트 쪽을 떠난 실제 전이 사실.
    /// 예산과 출력은 새 쪽에서 문단 앵커 거리를 다시 적용하지 않는다.
    pub(in crate::renderer::typeset) first_anchor_offset_consumed: bool,
    /// 이월 게이트가 확정한 사실: 0행에서 시작하는 보호 rowspan 묶음이 첫 쪽 잔여에 안 들고
    /// 0행만 든다. 행 스캔은 이 값으로 묶음을 0행 뒤에서 자른다(다시 판정하지 않는다).
    pub(in crate::renderer::typeset) opening_rowspan_block_cuts_after_first_row: bool,
    /// 현재 host frame에서 확정한 좌표. 다른 단으로 진행하면 앵커 거리는 소진된다.
    pub(in crate::renderer::typeset) host_placement:
        Option<crate::renderer::float_placement::ParagraphFloatPlacement>,
    pub(in crate::renderer::typeset) host_frame: (usize, u16, u64),
    /// 저장 첫 조각이 비가시 공간만 소비할 때의 공통 행 프레임.
    pub(in crate::renderer::typeset) empty_opening_row_frame:
        Option<crate::renderer::float_placement::StoredEmptyOpeningRowFrame>,
    /// 새 쪽에서 온전히 수용할 그림·캡션의 원본 물리 행.
    pub(in crate::renderer::typeset) relocated_picture_caption_rows: Option<[f64; 2]>,
    /// 실제 이월한 그림 뒤 문단의 (저장 줄 상단, 문단 위 간격 전 흐름 원점).
    pub(in crate::renderer::typeset) relocated_picture_successor: Option<(f64, f64)>,
    pub(in crate::renderer::typeset) row_count: usize,
    pub(in crate::renderer::typeset) cell_spacing: f64,
    pub(in crate::renderer::typeset) can_intra_split: bool,
    pub(in crate::renderer::typeset) base_available: f64,
    pub(in crate::renderer::typeset) table_available: f64,
    pub(in crate::renderer::typeset) layout_engine: crate::renderer::layout::LayoutEngine,
    /// 바깥 표의 저장 글줄이 기록한 쪽 경계. 내부 표를 스캔할 때는 그 표의 글줄을 쓴다.
    pub(in crate::renderer::typeset) stored_declares_table_split: bool,
    pub(in crate::renderer::typeset) rowspan_touched: Vec<bool>,
    pub(in crate::renderer::typeset) splittable_rows: Vec<bool>,
    pub(in crate::renderer::typeset) cut_row_heights: Vec<f64>,
    /// 행 전체가 fragment에 남는지 판정할 때의 paint footprint. RowBreak의 실제
    /// intra-row cut 계산은 `cut_row_heights`를 계속 사용한다.
    pub(in crate::renderer::typeset) whole_row_fit_heights: Vec<f64>,
    pub(in crate::renderer::typeset) stored_rewinding_rowbreak_uses_painted_row_footprint: bool,
    /// native HWP5 rewind 표의 첫 whole-row fragment가 footer 경계에 남겨야 하는
    /// paint-local slack. continuation과 intra-row cut에는 적용하지 않는다.
    pub(in crate::renderer::typeset) first_fragment_painted_row_footer_guard: f64,
    pub(in crate::renderer::typeset) caption_is_top: bool,
    pub(in crate::renderer::typeset) caption_overhead: f64,
    pub(in crate::renderer::typeset) total_rows_height: f64,
    pub(in crate::renderer::typeset) total_footnote_height: f64,
    pub(in crate::renderer::typeset) queue_table_footnotes: bool,
    pub(in crate::renderer::typeset) table_footnotes: Vec<TableCellFootnote>,
    pub(in crate::renderer::typeset) host_spacing_total: f64,
    pub(in crate::renderer::typeset) host_spacing_before: f64,
    pub(in crate::renderer::typeset) host_spacing_after_only: f64,
    /// 끝 조각 상자가 이미 예약한 몫을 제외하고 흐름에서 닫는 개체 아래여백.
    pub(in crate::renderer::typeset) terminal_outer_bottom_flow: f64,
    /// 마지막 RowBreak child 뒤의 저장 empty-host line spacing. 첫 anchor
    /// fragment가 아니라 terminal continuation 뒤에서 한 번만 소비한다.
    pub(in crate::renderer::typeset) terminal_host_spacing: f64,
    pub(in crate::renderer::typeset) strict_following_plain_text_fit: bool,
    pub(in crate::renderer::typeset) budget_para_start_height: f64,
    /// 원본 RowBreak 표가 기존 FootnoteArea 직전까지의 물리 경계를
    /// 사용할 수 있음을 조판 전에 확인한 첫 조각의 절대 경계.
    /// 일반 표에는 `None`으로 기존 보수 budget을 유지한다.
    pub(in crate::renderer::typeset) first_fragment_actual_footnote_boundary: Option<f64>,
    /// 다음 host의 양수 vpos rewind가 현재 RowBreak 표의 continuation source
    /// page를 가리키는지 여부. page-top reset은 표 종료이므로 포함하지 않는다.
    pub(in crate::renderer::typeset) source_next_positive_rewind: bool,
    pub(in crate::renderer::typeset) source_terminal_suffix_start: Option<usize>,
    /// Paint와 공유하는 저장 첫 조각 원점(단 위쪽 기준).
    pub(in crate::renderer::typeset) first_fragment_saved_offset: Option<f64>,
    pub(in crate::renderer::typeset) source_text_first_frame_height: Option<f64>,
    /// 닫힌 앞 표 뒤에서 원본에 선언된 첫 조각의 물리 높이.
    pub(in crate::renderer::typeset) source_closed_predecessor_opening_height: Option<f64>,
    pub(in crate::renderer::typeset) source_row_frames:
        Option<crate::renderer::float_placement::StoredRowFrames>,
    /// Both stored fragment heights independently prove this whole-row boundary.
    pub(in crate::renderer::typeset) source_cellbreak_row_end: Option<usize>,
    /// [#7095] 표 host 다음 문단 첫 줄의 저장 vpos(HU)와 그 문단의 문단 위 간격(px).
    /// 한/글이 끝 조각 뒤에 그 문단을 놓은 자리이며, 끝 조각 상자를 늘리는 상한이다.
    pub(in crate::renderer::typeset) next_para_stored_top: Option<(i32, f64)>,
    /// 고정 선언 높이보다 실측 내용이 크게 넘치는 native HWP5 RowBreak 표가 마지막
    /// continuation fragment에서 URL 각주를 붙일 때의 실제 경계 완화 여부.
    pub(in crate::renderer::typeset) relax_terminal_table_footnote_fit: bool,
    /// 같은 빈 문단의 앞 자리차지 표 뒤에 글줄 한 줄 자리가 없어 이 표가 다음 단/쪽으로
    /// 이월됐다는 이월 시점의 사실. 그 글줄도 함께 밀려 이 표 끝 뒤에 놓이므로, 끝 조각이
    /// 단/쪽을 꽉 채우면 글줄 몫의 다음 단/쪽이 생긴다.
    pub(in crate::renderer::typeset) host_line_trails_table: bool,
}

/// [#2424] 한 continuation iteration이 caller-controlled step에 돌려주는 진행 상태.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::renderer::typeset) enum TableContinuationIteration {
    Skipped,
    Emitted,
    Complete,
}

/// [#2424] 각 step이 document/measurement cache에서 다시 빌릴 불변 입력.
/// context에는 borrow를 저장하지 않아 이후 WASM 호출 사이 소유를 막지 않는다.
#[derive(Clone, Copy)]
pub(in crate::renderer::typeset) struct BlockTableContinuationSource<'a> {
    pub(in crate::renderer::typeset) para_index: usize,
    pub(in crate::renderer::typeset) control_index: usize,
    pub(in crate::renderer::typeset) paragraph: &'a Paragraph,
    pub(in crate::renderer::typeset) paragraphs_all: &'a [Paragraph],
    /// [#7677] 마지막 조각 뒤 host 글줄을 예약할 때 쓰는 조합 문단. 재개 작업(host 글 없음)은 빈 슬라이스.
    pub(in crate::renderer::typeset) composed_all: &'a [ComposedParagraph],
    /// 페이지 항목과 부동 배치 속성은 바깥 표의 것으로 보존한다. 다만 빈 1×1
    /// 래퍼는 측정기와 렌더러가 내부 표를 직접 쓰므로, 행 컷 계산도 같은 유효
    /// 표를 사용해야 `MeasuredTable`의 행 수와 컷 대상 행 수가 일치한다.
    pub(in crate::renderer::typeset) table: &'a crate::model::table::Table,
    pub(in crate::renderer::typeset) row_geometry_table: &'a crate::model::table::Table,
    pub(in crate::renderer::typeset) measured_table: &'a MeasuredTable,
    pub(in crate::renderer::typeset) styles: &'a ResolvedStyleSet,
}

/// [#2424] fragment-budget drain의 caller-owned 제어 상태.
/// cursor, budget/step 통계, 비가변 준비값과 shadow page-flow state를 소유한다.
pub(in crate::renderer::typeset) struct BlockTableContinuationContext {
    pub(in crate::renderer::typeset) cursor: TableContinuationCursor,
    pub(in crate::renderer::typeset) fragment_budget: usize,
    pub(in crate::renderer::typeset) steps_completed: usize,
    pub(in crate::renderer::typeset) prepared: BlockTableContinuationPreparedState,
    pub(in crate::renderer::typeset) flow_state: TypesetState,
}

/// [#2424] WASM 호출 사이에 보존되는 단일 대형 표 continuation 작업.
///
/// 문서/측정 캐시의 borrow는 저장하지 않고, 매 step마다 좌표로 다시 해석한다.
/// 공개 pagination은 작업 완료 전까지 이 shadow flow state와 분리되어 있다.
pub(crate) struct ResumableTablePaginationJob {
    pub(in crate::renderer::typeset) context: BlockTableContinuationContext,
    pub(in crate::renderer::typeset) paragraph_index: usize,
    pub(in crate::renderer::typeset) control_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResumablePaginationStep {
    pub(crate) fragments_processed: usize,
    pub(crate) complete: bool,
}

impl BlockTableContinuationContext {
    pub(in crate::renderer::typeset) fn new(
        fragment_budget: usize,
        prepared: BlockTableContinuationPreparedState,
        flow_state: TypesetState,
    ) -> Self {
        Self {
            cursor: TableContinuationCursor::default(),
            fragment_budget: fragment_budget.max(1),
            steps_completed: 0,
            prepared,
            flow_state,
        }
    }

    pub(in crate::renderer::typeset) fn step<F>(&mut self, mut next: F)
    where
        F: FnMut(
            &BlockTableContinuationPreparedState,
            &mut TypesetState,
            &mut TableContinuationCursor,
        ) -> TableContinuationIteration,
    {
        if self.is_complete() {
            return;
        }
        self.steps_completed = self.steps_completed.saturating_add(1);
        let step_start_fragments = self.cursor.fragments_emitted;
        loop {
            match next(&self.prepared, &mut self.flow_state, &mut self.cursor) {
                TableContinuationIteration::Skipped => {
                    if self.cursor.row >= self.prepared.row_count {
                        return;
                    }
                }
                TableContinuationIteration::Complete => return,
                TableContinuationIteration::Emitted => {
                    if self.cursor.row >= self.prepared.row_count
                        || self
                            .cursor
                            .fragments_emitted
                            .saturating_sub(step_start_fragments)
                            >= self.fragment_budget
                    {
                        return;
                    }
                }
            }
        }
    }

    pub(in crate::renderer::typeset) fn is_complete(&self) -> bool {
        self.cursor.row >= self.prepared.row_count
    }

    pub(in crate::renderer::typeset) fn into_flow_state(self) -> TypesetState {
        self.flow_state
    }
}
