use super::strip_structural_controls_for_text_clipboard;
use crate::document_core::{
    helpers::logical_paragraph_length,
    native_interaction::{
        legacy_cell_path, NativeInteractionError, NativeTextPosition, NativeTextSelection,
    },
};
use crate::model::{control::Control, event::DocumentEvent, paragraph::Paragraph};
use crate::DocumentCore;

impl DocumentCore {
    /// Half-open logical boundaries count each adjacent inline object once.
    /// Section and column descriptors belong to their original section.
    pub(crate) fn selected_fragment_paragraphs(
        &self,
        selection: &NativeTextSelection,
    ) -> Result<Vec<Paragraph>, NativeInteractionError> {
        self.check_native_selection_support(selection)?;
        let (start, end) = selection.ordered();
        if start == end {
            return Err(NativeInteractionError::InvalidInput(
                "copy requires a selection",
            ));
        }
        let first = start.leaf_paragraph() as usize;
        let last = end.leaf_paragraph() as usize;
        let originals = &self.native_text_container(start)?[first..=last];
        Self::check_fragment_clone_size(originals)?;
        let mut fragments = originals.to_vec();
        let to = self.native_layout_offset(end)?;
        if to < logical_paragraph_length(&fragments[last - first]) {
            fragments[last - first].split_at(to);
        }
        let from = self.native_layout_offset(start)?;
        if from != 0 {
            fragments[0] = fragments[0].split_at(from);
        }
        for p in &mut fragments {
            strip_structural_controls_for_text_clipboard(p);
        }
        Ok(fragments)
    }

    /// Replace a range by already remapped paragraph trees. Callers hold the
    /// editor transaction and have validated protection before importing resources.
    pub(crate) fn splice_clipboard_fragment(
        &mut self,
        selection: &NativeTextSelection,
        mut inserted: Vec<Paragraph>,
    ) -> Result<NativeTextSelection, NativeInteractionError> {
        let (start, end) = selection.ordered();
        let first = start.leaf_paragraph() as usize;
        let last = end.leaf_paragraph() as usize;
        let from = self.native_layout_offset(start)?;
        let to = self.native_layout_offset(end)?;
        let section = start.section as usize;
        let parent = start.paragraph as usize;
        let path = legacy_cell_path(&start.cell_path);
        if inserted.is_empty() {
            inserted.push(Paragraph::new_empty());
        }
        let count = inserted.len();
        let final_leaf = first + count - 1;
        let final_logical =
            logical_paragraph_length(&inserted[count - 1]) + if count == 1 { from } else { 0 };
        let paragraphs = if path.is_empty() {
            &mut self.document.sections[section].paragraphs
        } else {
            self.get_cell_paragraphs_mut_by_path(section, parent, &path)?
        };
        let right = if selection.anchor != selection.focus
            && to == logical_paragraph_length(&paragraphs[last])
        {
            // Copy includes floating objects at the selected paragraph's trailing edge.
            Paragraph::new_empty_like(&paragraphs[last])
        } else {
            paragraphs[last].split_at(to)
        };
        // For an empty range the first split already produced the left side.
        if start != end {
            paragraphs[first].split_at(from);
        }
        if first != last {
            paragraphs.drain(first + 1..=last);
        }
        let first_fragment = &inserted[0];
        if paragraphs[first].text.is_empty()
            && paragraphs[first]
                .controls
                .iter()
                .all(|c| matches!(c, Control::SectionDef(_) | Control::ColumnDef(_)))
            && !first_fragment.text.is_empty()
        {
            paragraphs[first].para_shape_id = first_fragment.para_shape_id;
            paragraphs[first].style_id = first_fragment.style_id;
        }
        paragraphs[first].merge_from(first_fragment);
        paragraphs.splice(first + 1..first + 1, inserted.drain(1..));
        paragraphs[final_leaf].merge_from(&right);
        self.document.sections[section].raw_stream = None;
        self.document.sections[section].raw_provenance = None;
        self.document.doc_info.raw_stream_dirty = true;
        if path.is_empty() {
            for idx in first..=final_leaf {
                self.reflow_paragraph(section, idx);
            }
            let hwp3 = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos(
                &mut self.document.sections[section].paragraphs,
                first,
                Some(first + 1..final_leaf + 1),
                None,
                &self.styles,
                self.dpi,
                hwp3,
            );
            self.recompose_section(section);
        } else {
            for idx in first..=final_leaf {
                self.reflow_cell_paragraph_by_path(section, parent, &path, idx);
            }
            self.mark_cell_control_dirty(section, parent, path[0].0);
        }
        self.mark_section_dirty(section);
        self.paginate_if_needed();
        self.event_log.push(DocumentEvent::ContentPasted {
            section,
            para: parent,
        });
        let mut position: NativeTextPosition = start.clone();
        position.set_leaf_paragraph(final_leaf as u32);
        position.scalar_offset = 0;
        let focus = self.native_position_at_logical(&position, final_logical)?;
        Ok(NativeTextSelection {
            anchor: focus.clone(),
            focus,
        })
    }
}
