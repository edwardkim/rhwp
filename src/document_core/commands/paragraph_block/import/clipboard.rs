//! Project a clipped paragraph tree onto an independent resource table. Both copy
//! and paste use the same resource closure as foreign paragraph-block import.
use super::super::{
    budget, invalid, validation, ParagraphBlockLimits, RepeatParagraphBlockRequest,
};
use super::{remap, resources::Resources, ImportParagraphBlockLimits};
use crate::document_core::commands::clipboard::strip_structural_controls_for_text_clipboard;
use crate::model::{
    control::Control,
    document::{Document, Section},
    identity::walk::{walk_ref, RefNode},
    paragraph::{ColumnBreakType, Paragraph},
    shape::ShapeObject,
};
use crate::{DocumentCore, HwpError};

const MAX_FRAGMENT_PARAGRAPHS: usize = 256;
const MAX_FRAGMENT_STRUCTURE: usize = 16 * 1024 * 1024;

impl DocumentCore {
    pub(crate) fn check_fragment_clone_size(paragraphs: &[Paragraph]) -> Result<(), HwpError> {
        if paragraphs.is_empty() || paragraphs.len() > MAX_FRAGMENT_PARAGRAPHS {
            return Err(invalid("clipboard paragraph limit exceeded"));
        }
        let skipped =
            crate::model::owned_work::paragraph_runtime_bytes(paragraphs, MAX_FRAGMENT_STRUCTURE)
                .map_err(|error| invalid(error.to_string()))?;
        budget::measure(paragraphs, 1, MAX_FRAGMENT_STRUCTURE, skipped)?;
        Ok(())
    }

    fn clipboard_resources(
        source: &Document,
        section: usize,
        paragraphs: &mut [Paragraph],
        target: &Document,
    ) -> Result<Resources, HwpError> {
        Self::check_fragment_clone_size(paragraphs)?;
        for paragraph in paragraphs.iter_mut() {
            strip_structural_controls_for_text_clipboard(paragraph);
            // A standalone HWPX puts secPr/colPr in the first paragraph. Its
            // reader also records those controls in the section-break flags.
            // The destination owns its section, while page/column breaks travel.
            paragraph.raw_break_type &= !0x03;
            if matches!(
                paragraph.column_type,
                ColumnBreakType::Section | ColumnBreakType::MultiColumn
            ) {
                paragraph.column_type = if paragraph.raw_break_type & 0x04 != 0 {
                    ColumnBreakType::Page
                } else if paragraph.raw_break_type & 0x08 != 0 {
                    ColumnBreakType::Column
                } else {
                    ColumnBreakType::None
                };
            }
        }
        // Fields and connectors can refer outside a clipped range. Publishing them
        // would require checking ownership against the original, unclipped tree.
        let mut supported = true;
        let Ok(()) = walk_ref(paragraphs, &crate::storage::Unbounded, |node| {
            match node {
                RefNode::Control(Control::Table(_) | Control::Picture(_))
                | RefNode::Shape(ShapeObject::Picture(_)) => {}
                RefNode::Control(Control::Shape(shape))
                    if matches!(shape.as_ref(), ShapeObject::Picture(_)) => {}
                RefNode::Paragraph(p)
                    if !p.field_ranges.is_empty() || !p.orphan_field_ends.is_empty() =>
                {
                    supported = false
                }
                RefNode::Control(_) | RefNode::Shape(_) => supported = false,
                _ => {}
            }
            Ok(())
        });
        if !supported {
            return Err(invalid(
                "unsupported control or field boundary in clipboard fragment",
            ));
        }
        let block = ParagraphBlockLimits {
            max_paragraphs: MAX_FRAGMENT_PARAGRAPHS,
            max_structure_bytes: MAX_FRAGMENT_STRUCTURE,
            ..Default::default()
        };
        let request = RepeatParagraphBlockRequest {
            section_index: section,
            source_start: 0,
            source_end: paragraphs.len(),
            insert_before: 0,
            count: 1,
            limits: block,
        };
        let refs = validation::fragment_resources(source, paragraphs, &request)
            .map_err(|e| invalid(e.to_string()))?;
        let limits = ImportParagraphBlockLimits {
            block,
            max_binary_bytes: 32 * 1024 * 1024,
            max_resource_metadata_bytes: MAX_FRAGMENT_STRUCTURE,
        };
        let resources = Resources::prepare(
            source,
            target,
            &refs,
            source.sections[section].section_def.outline_numbering_id,
            limits,
        )?;
        remap::paragraphs(paragraphs, &resources)?;
        Ok(resources)
    }

    /// A newly constructed package can contain only the selected paragraph tree,
    /// its modeled dependencies, and writer-generated default package entries.
    pub(crate) fn export_clipboard_fragment(
        &self,
        section: usize,
        mut paragraphs: Vec<Paragraph>,
    ) -> Result<Vec<u8>, HwpError> {
        let mut projection = Document::default();
        let resources =
            Self::clipboard_resources(&self.document, section, &mut paragraphs, &projection)?;
        resources.commit(&mut projection);
        projection.sections.push(Section {
            paragraphs,
            ..Default::default()
        });
        let output = crate::serializer::serialize_hwpx_with_report(&projection)
            .map_err(|e| invalid(e.to_string()))?;
        if !output.content_loss().is_empty() {
            return Err(invalid(
                "clipboard selection cannot be serialized losslessly",
            ));
        }
        Ok(output.into_bytes())
    }

    pub(crate) fn import_clipboard_fragment(
        &mut self,
        source: &Document,
        mut paragraphs: Vec<Paragraph>,
    ) -> Result<Vec<Paragraph>, HwpError> {
        let resources = Self::clipboard_resources(source, 0, &mut paragraphs, &self.document)?;
        crate::document_core::commands::clone_identity::reidentify_clipboard(
            &self.document,
            &mut paragraphs,
        )?;
        let binary_changed = !resources.binaries.is_empty();
        resources.reserve(&mut self.document)?;
        resources.commit(&mut self.document);
        if binary_changed {
            self.bump_bin_data_epoch();
        }
        self.rebuild_resolved_styles();
        Ok(paragraphs)
    }
}
