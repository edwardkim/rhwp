//! 같은 문단에 매달린 표의 지연 배치 후보를 조회하는 경계.
//! 판별·후보 순서만 소유하며 큐·페이지·각주 상태를 변경하지 않는다.

use super::super::paragraph::metrics::FormattedParagraph;
use super::super::{para_has_visible_text, signed_hwpunit};
use super::tac_flow::TacFlowQuery;
use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::pagination::PageItem;

#[derive(Debug, Clone)]
pub(in crate::renderer::typeset) struct DeferredTableControl {
    pub(in crate::renderer::typeset) para_index: usize,
    /// 원본의 앞 쪽 글줄을 모두 배치하고 부동 표가 새 쪽을 여는 경계.
    pub(in crate::renderer::typeset) before_break: Option<usize>,
    /// 빈 앵커 줄은 앞 쪽이 이미 차지했으므로 표 뒤에 다시 놓지 않는다.
    pub(in crate::renderer::typeset) host_line_placed: bool,
    pub(in crate::renderer::typeset) control_index: usize,
    pub(in crate::renderer::typeset) is_first_placed: bool,
    pub(in crate::renderer::typeset) is_last_placed: bool,
    /// [Task #1860] 이 float 이 속한 문단의 **참 시작 흐름 높이**(선행 형제 control 이
    /// current_height 를 전진시키기 전). 지연 배치 시점의 current_height 는 이미 선행
    /// inline(캡션)을 반영해 out-of-flow float 예산을 과소평가하므로, 분할 예산 기준용
    /// para_start 를 원 배치 시점 값으로 보존한다.
    pub(in crate::renderer::typeset) para_start_height: f64,
}

#[derive(Clone, Copy)]
pub(in crate::renderer::typeset) enum DeferredTableFlushPoint {
    BeforeTableParagraph(usize),
    AfterTableParagraph(usize),
    /// 표가 없는 뒤 문단의 첫 줄이 현재 쪽에 들어가지 않는 자리. 이월된 형제 표는
    /// 다음 쪽 위를 그 글줄보다 먼저 차지한다(docs#774 성북구 pi=261 → 262).
    BeforeOverflowingParagraph(usize),
    SectionEnd,
}

impl DeferredTableFlushPoint {
    pub(in crate::renderer::typeset) fn successor_start(self, paragraph_count: usize) -> usize {
        match self {
            Self::BeforeTableParagraph(index) | Self::BeforeOverflowingParagraph(index) => index,
            Self::AfterTableParagraph(index) => index.saturating_add(1),
            Self::SectionEnd => paragraph_count,
        }
    }

    /// 문단 사이 가시 본문과 원래 문단 순서로 큐 유지 여부만 조회한다.
    pub(in crate::renderer::typeset) fn keeps_pending(
        self,
        deferred: &DeferredTableControl,
        paragraphs: &[Paragraph],
    ) -> bool {
        if let Some(boundary) = deferred.before_break {
            return self.successor_start(paragraphs.len()) < boundary
                || matches!(self, Self::AfterTableParagraph(_));
        }
        match self {
            Self::BeforeTableParagraph(idx) => {
                idx <= deferred.para_index
                    || paragraphs[deferred.para_index + 1..idx]
                        .iter()
                        .any(para_has_visible_text)
            }
            Self::AfterTableParagraph(idx) | Self::BeforeOverflowingParagraph(idx) => {
                idx <= deferred.para_index
            }
            Self::SectionEnd => false,
        }
    }
}

pub(in crate::renderer::typeset) struct CoanchoredTableQuery<'a> {
    para: &'a Paragraph,
    fmt: &'a FormattedParagraph,
    flow: TacFlowQuery<'a>,
}

impl<'a> CoanchoredTableQuery<'a> {
    pub(in crate::renderer::typeset) fn new(
        para: &'a Paragraph,
        fmt: &'a FormattedParagraph,
        flow: TacFlowQuery<'a>,
    ) -> Self {
        Self { para, fmt, flow }
    }

    pub(in crate::renderer::typeset) fn is_deferred_coanchored_rowbreak_table(
        &self,
        table: &crate::model::table::Table,
    ) -> bool {
        let para = self.para;
        let fmt = self.fmt;
        use crate::model::shape::{TextWrap, VertRelTo};

        // host 글줄이 글자처럼 취급 표를 소유하면 그 줄은 자리차지 표들 뒤에 놓이고 다음 문단은
        // 그 줄 뒤에서 이어진다. 뒤 표를 다음 문단 뒤로 미루면 순서가 바뀌고 글줄 표가 사라진다
        // (07362 259~263쪽: 표 3개 문단, 한/글 2020 Print 순서 = 앞 표 → 뒤 표 → 글줄 표 → 다음 문단).
        let host_line_owns_tac_table = para.controls.iter().any(|control| {
            matches!(control, crate::model::control::Control::Table(other)
                if other.common.treat_as_char)
        });
        !para_has_visible_text(para)
            && !host_line_owns_tac_table
            && !self.flow.is_effective_tac_table(para, table, fmt)
            && !table.common.treat_as_char
            && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
            && matches!(table.common.vert_rel_to, VertRelTo::Para)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
            && signed_hwpunit(table.common.vertical_offset) > 0
    }

    fn is_coanchored_rowbreak_split_trigger_table(
        &self,
        table: &crate::model::table::Table,
    ) -> bool {
        let para = self.para;
        let fmt = self.fmt;
        use crate::model::shape::{TextWrap, VertRelTo};

        !para_has_visible_text(para)
            && !self.flow.is_effective_tac_table(para, table, fmt)
            && !table.common.treat_as_char
            && matches!(table.common.text_wrap, TextWrap::TopAndBottom)
            && matches!(table.common.vert_rel_to, VertRelTo::Para)
            && matches!(
                table.layout_page_break(),
                crate::model::table::TablePageBreak::RowBreak
            )
    }

    pub(in crate::renderer::typeset) fn should_defer_remaining_coanchored_rowbreak_tables(
        &self,
        table: &crate::model::table::Table,
        page_count: usize,
        current_items: &[PageItem],
        pages_before_block_table: usize,
    ) -> bool {
        if !self.is_coanchored_rowbreak_split_trigger_table(table) {
            return false;
        }
        if page_count <= pages_before_block_table {
            return false;
        }
        matches!(
            current_items.last(),
            Some(PageItem::PartialTable {
                is_continuation: true,
                ..
            })
        )
    }

    /// 글줄이 표들과 별개의 원본 전진량을 소유하는지는 다음 저장 줄로 확인한다.
    pub(super) fn stored_host_line_advance(
        &self,
        next: &Paragraph,
        next_spacing_before: f64,
    ) -> Option<f64> {
        use crate::model::paragraph::{ColumnBreakType, LineSeg};
        let [line] = self.para.line_segs.as_slice() else {
            return None;
        };
        let successor = next.line_segs.first()?;
        if next.column_type != ColumnBreakType::None
            || self.para.stored_text_partition_is_dirty()
            || next.stored_text_partition_is_dirty()
            || self.para.cell_format_vpos_dirty
            || next.cell_format_vpos_dirty
            || [line, successor].iter().any(|seg| {
                seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || seg.line_height <= 0
            })
        {
            return None;
        }
        let dpi = self.flow.dpi();
        let advance = line
            .line_height
            .checked_add(line.line_spacing)?
            .checked_add(crate::renderer::px_to_hwpunit(self.fmt.spacing_after, dpi))?;
        let successor_pos = line
            .vertical_pos
            .checked_add(advance)?
            .checked_add(crate::renderer::px_to_hwpunit(next_spacing_before, dpi))?;
        (advance > 0 && successor_pos == successor.vertical_pos)
            .then(|| crate::renderer::hwpunit_to_px(advance, dpi))
    }

    /// 원래 순서의 남은 표와 최초 문단 시작 높이를 보존한다. 큐에는 아직 넣지 않는다.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::renderer::typeset) fn remaining_controls(
        &self,
        para_idx: usize,
        ctrl_order: &[usize],
        order_pos: usize,
        first_placed_table: Option<usize>,
        last_placed_table: Option<usize>,
        para_start_height: f64,
    ) -> Vec<DeferredTableControl> {
        let para = self.para;
        ctrl_order
            .iter()
            .skip(order_pos + 1)
            .copied()
            .filter_map(|next_ctrl_idx| {
                let Control::Table(next_table) = para.controls.get(next_ctrl_idx)? else {
                    return None;
                };
                self.is_deferred_coanchored_rowbreak_table(next_table)
                    .then(|| {
                        DeferredTableControl {
                            para_index: para_idx,
                            before_break: None,
                            host_line_placed: false,
                            control_index: next_ctrl_idx,
                            is_first_placed: first_placed_table == Some(next_ctrl_idx),
                            is_last_placed: last_placed_table == Some(next_ctrl_idx),
                            // [Task #1860] 원 배치 시점의 참 para_start.
                            para_start_height,
                        }
                    })
            })
            .collect()
    }
}
