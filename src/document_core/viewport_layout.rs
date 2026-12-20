//! Incremental layout of a complete editable document for the Studio worker.

use std::num::NonZeroUsize;

use crate::diagnostics::open_timings::NativeOpenTimings;
use crate::renderer::composer::compose_paragraph_with_horizontal_shaping;
use crate::renderer::pagination::PageContent;
use crate::renderer::typeset::{SectionLayoutCheckpoint, SectionLayoutCursor, TypesetEngine};

use super::DocumentCore;

#[derive(Default)]
pub(crate) struct ViewportLayout {
    pub(crate) section: usize,
    pub(crate) active: Option<(TypesetEngine, SectionLayoutCursor)>,
    pub(crate) demand: u32,
    pub(crate) requested_page_count: usize,
    pub(crate) started: bool,
    pub(crate) complete: bool,
    pub(crate) checkpoints: Vec<ViewportSectionCheckpoints>,
    pub(crate) pending_restart: Option<SectionLayoutCheckpoint>,
    pub(crate) text_edit: Option<(usize, usize)>,
    pub(crate) resumed_at: usize,
}

#[derive(Default)]
pub(crate) struct ViewportSectionCheckpoints {
    pub(crate) raw_prefix: Vec<PageContent>,
    pub(crate) points: Vec<SectionLayoutCheckpoint>,
}

impl ViewportLayout {
    pub(crate) fn next_paragraph(&self) -> usize {
        self.active.as_ref().map_or_else(
            || {
                self.pending_restart
                    .as_ref()
                    .map_or(0, |p| p.next_paragraph())
            },
            |(_, cursor)| cursor.next_paragraph(),
        )
    }
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewportLayoutProgress {
    pub ready_pages: usize,
    pub complete: bool,
    pub section_index: usize,
    pub next_paragraph: usize,
    pub composed_paragraphs: usize,
    pub resumed_at: usize,
}

impl DocumentCore {
    fn ready_page_count(&self) -> usize {
        self.pagination
            .iter()
            .map(|section| section.pages.len())
            .sum()
    }

    pub(crate) fn final_page_count_for_fields(&self) -> Option<u32> {
        self.viewport_layout
            .as_ref()
            .is_none_or(|layout| layout.complete)
            .then(|| self.page_count())
    }

    /// Process at most one batch in one section. The caller can dispatch incoming
    /// edits between batches. The current, unclosed page is never published.
    pub fn advance_viewport_layout(
        &mut self,
        through_page_index: u32,
        paragraph_budget: u32,
    ) -> ViewportLayoutProgress {
        let budget = NonZeroUsize::new(paragraph_budget as usize).unwrap_or(NonZeroUsize::MIN);
        if let Some(mut layout) = self.viewport_layout.take() {
            layout.requested_page_count = (through_page_index as usize).saturating_add(1);
            if !layout.complete && self.ready_page_count() <= through_page_index as usize {
                let sec_count = self.document.sections.len();
                if sec_count == 0 {
                    self.paginate();
                    layout.complete = true;
                } else {
                    if !layout.started {
                        let _ = self.mark_pending_body_page_totals();
                    }
                    layout.checkpoints.resize_with(sec_count, Default::default);
                    let empty_breaks = vec![std::collections::HashSet::new(); sec_count];
                    let section = &self.document.sections[layout.section];
                    let through = SectionLayoutCursor::measurement_end_for(
                        layout.next_paragraph(),
                        budget,
                        &section.paragraphs,
                    );
                    NativeOpenTimings::measure(
                        |t| &mut t.recompose,
                        || {
                            let _tabs = self.styles.section_tab_scope(
                                section.section_def.default_tab_spacing,
                                self.dpi,
                            );
                            let composed = &mut self.composed[layout.section];
                            for paragraph in
                                &section.paragraphs[composed.len().min(through)..through]
                            {
                                composed.push(compose_paragraph_with_horizontal_shaping(
                                    paragraph,
                                    &self.styles,
                                ));
                            }
                        },
                    );
                    NativeOpenTimings::measure(
                        |t| &mut t.pagination,
                        || {
                            let Ok(()) = self.paginate_viewport_pass_with_storage(
                                &empty_breaks,
                                Some((&mut layout, budget)),
                                0,
                                &crate::storage::Unbounded,
                            );
                            if layout.section == sec_count {
                                layout.complete = true;
                                self.settle_viewport_fields(&empty_breaks);
                            }
                        },
                    );
                }
            }
            self.viewport_layout = Some(layout);
        }
        self.viewport_progress()
    }

    pub fn viewport_progress(&self) -> ViewportLayoutProgress {
        let count = self.document.sections.len();
        ViewportLayoutProgress {
            ready_pages: self.ready_page_count(),
            complete: self.viewport_layout.as_ref().is_none_or(|l| l.complete),
            section_index: self.viewport_layout.as_ref().map_or(count, |l| l.section),
            next_paragraph: self
                .viewport_layout
                .as_ref()
                .map_or(0, ViewportLayout::next_paragraph),
            composed_paragraphs: self.composed.iter().map(Vec::len).sum(),
            resumed_at: self.viewport_layout.as_ref().map_or(0, |l| l.resumed_at),
        }
    }

    /// Background work must never enlarge the synchronous edit window.
    pub fn set_viewport_editing_page(&mut self, page: u32) {
        if let Some(layout) = self.viewport_layout.as_mut() {
            layout.demand = page.saturating_add(1);
        }
    }

    /// Materialize the exact revision for consumers such as printing.
    pub fn finish_viewport_layout(&mut self) {
        while self
            .viewport_layout
            .as_ref()
            .is_some_and(|layout| !layout.complete)
        {
            self.advance_viewport_layout(u32::MAX, u32::MAX);
        }
    }

    pub(crate) fn invalidate_viewport_after_edit(&mut self) {
        let Some(first) = self.dirty_sections.iter().position(|dirty| *dirty) else {
            return;
        };
        // A change in a later section also invalidates an earlier resolved
        // total. Re-measure its provisional display at its original source
        // address before publishing that section again.
        let field_owner = if self.viewport_layout.as_ref().is_some_and(|s| s.complete) {
            self.mark_pending_body_page_totals()
        } else {
            None
        };
        let Some(layout) = &mut self.viewport_layout else {
            return;
        };
        let section = field_owner
            .map_or(first, |(s, _)| s.min(first))
            .min(layout.section);
        let dirty_text = match (layout.text_edit.take(), field_owner) {
            (Some(edit), Some(field)) => Some(edit.min(field)),
            (None, Some(field)) if field.0 < first => Some(field),
            (edit, _) => edit,
        };
        layout.resumed_at = 0;
        layout.pending_restart = None;
        if let Some((edited_section, paragraph)) = dirty_text {
            if section == edited_section {
                // Source-owned text only. A section-wide normalization projection
                // can change an earlier owner and therefore cannot use this shortcut.
                if let Some(saved) = layout.checkpoints.get_mut(section) {
                    while let Some(point) = saved.points.pop() {
                        let read_end = SectionLayoutCursor::measurement_end_from(
                            point.next_paragraph(),
                            NonZeroUsize::MIN,
                            usize::MAX,
                        );
                        if read_end <= paragraph {
                            saved.raw_prefix.truncate(point.closed_page_count());
                            layout.pending_restart = Some(point);
                            break;
                        }
                    }
                }
            }
        }
        let saved_sections = section + usize::from(layout.pending_restart.is_some());
        layout.checkpoints.truncate(saved_sections);
        layout.section = section;
        layout.active = None;
        layout.started = false;
        layout.complete = false;
        for result in self.pagination.iter_mut().skip(section) {
            result.pages.clear();
        }
        // Source-only composition uses the original paragraph and its section
        // tab scope. Paragraphs preceding a verified scalar edit are unchanged;
        // normalized/projected composition is rebuilt separately for the revision.
        let keep_composed = layout
            .pending_restart
            .as_ref()
            .map_or(0, |p| p.next_paragraph());
        if keep_composed > 0 {
            self.measured_sections.truncate(section + 1);
            if let Some(measured) = self.measured_sections.get_mut(section) {
                measured.fallback_paragraphs.truncate(keep_composed);
                measured
                    .tables
                    .retain(|table| table.para_index < keep_composed);
            }
        } else {
            self.measured_sections.truncate(section);
        }
        self.measured_tables.truncate(section);
        self.composed
            .resize_with(self.document.sections.len(), Vec::new);
        if let Some(composed) = self.composed.get_mut(section) {
            composed.truncate(keep_composed);
        }
        for composed in self.composed.iter_mut().skip(section + 1) {
            composed.clear();
        }
        self.dirty_sections[section..].fill(true);
        self.invalidate_page_tree_cache();
    }
}
