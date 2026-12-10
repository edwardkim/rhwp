//! Yield inside the regular block-table fragment loop, including when the
//! table is surrounded by other paragraphs. All rows retain their real IDs.
use super::{SectionLayoutCursor, SectionLayoutInput};
use crate::renderer::typeset::{
    BlockTableContinuationContext, BlockTableContinuationSource, Control, MeasuredTable, Paragraph,
    TypesetEngine, TypesetState,
};

pub(in crate::renderer::typeset) enum TableCall {
    Capture(usize, usize),
    Suspended(Box<BlockTableContinuationContext>),
    Rejoin(usize, usize, Box<TypesetState>),
}

/// The regular host's epilogue consumes the completed block state. Save the
/// host entry only, so its ordinary placement and following controls can rejoin
/// at the original call without redoing any table fragment or prior paragraph.
pub(super) struct TableSlice {
    pub(super) control: usize,
    pub(super) host_entry: TypesetState,
    pub(super) prefix_pages: usize,
    pub(super) block: Box<BlockTableContinuationContext>,
}

pub(super) fn oversized_block(
    para: &Paragraph,
    host: usize,
    measured: &[MeasuredTable],
    page_height: f64,
) -> Option<usize> {
    let mut blocks = para
        .controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            if let Control::Table(table) = control {
                (!table.common.treat_as_char).then_some(index)
            } else {
                None
            }
        });
    let control = blocks.next()?;
    if blocks.next().is_some() {
        return None;
    }
    measured
        .iter()
        .any(|table| {
            table.para_index == host
                && table.control_index == control
                && table.total_height > page_height
        })
        .then_some(control)
}

impl TypesetEngine {
    pub(in crate::renderer::typeset) fn table_call_suspended(&self) -> bool {
        matches!(&*self.table_call.borrow(), Some(TableCall::Suspended(_)))
    }

    pub(super) fn advance_table_slice(
        &self,
        cursor: &mut SectionLayoutCursor,
        input: &SectionLayoutInput<'_>,
        budget: usize,
        wanted_closed: usize,
    ) -> bool {
        let Some(slice) = &mut cursor.table_slice else {
            return true;
        };
        let host = cursor.next_paragraph;
        let paragraph = &input.paragraphs[host];
        let Control::Table(table) = &paragraph.controls[slice.control] else {
            unreachable!("in-flight table sources belong to a single document revision")
        };
        let measured = input
            .measured_tables
            .iter()
            .find(|m| m.para_index == host && m.control_index == slice.control)
            .expect("in-flight table retains its measured source");
        let source = BlockTableContinuationSource {
            para_index: host,
            control_index: slice.control,
            paragraph,
            paragraphs_all: input.paragraphs,
            composed_all: input.composed,
            table,
            row_geometry_table: measured.row_geometry_table(table),
            measured_table: measured,
            styles: input.styles,
        };
        slice.block.fragment_budget = 1;
        for _ in 0..budget {
            if slice.block.is_complete()
                || (slice.block.flow_state.pages.len() > wanted_closed
                    && SectionLayoutCursor::closed_pages_in(&slice.block.flow_state)
                        >= wanted_closed)
            {
                break;
            }
            self.step_block_table_continuation(&mut slice.block, source);
        }
        if !slice.block.is_complete() {
            return false;
        }
        let slice = cursor.table_slice.take().unwrap();
        let done = slice.block.into_flow_state();
        cursor.state = slice
            .host_entry
            .restore_checkpoint(&done.pages[..slice.prefix_pages]);
        *self.table_call.borrow_mut() =
            Some(TableCall::Rejoin(host, slice.control, Box::new(done)));
        true
    }
}
