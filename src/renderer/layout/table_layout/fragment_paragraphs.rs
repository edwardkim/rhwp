//! A synchronous cut scan measures row heights and cell units from the same
//! immutable paragraphs. Never register projected paragraphs or resumable jobs.
use crate::model::paragraph::Paragraph;
use crate::renderer::composer::{ComposedLine, ComposedParagraph, ComposedTextRun};
use crate::renderer::style_resolver::ResolvedStyleSet;
use std::collections::HashMap;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct ParagraphGeometry {
    styles: usize,
    width: u64,
    direction: u8,
    squeeze: bool,
}

impl ParagraphGeometry {
    pub(super) fn new(styles: &ResolvedStyleSet, direction: u8, squeeze: bool, width: f64) -> Self {
        Self {
            styles: styles as *const _ as usize,
            width: width.to_bits(),
            direction,
            squeeze,
        }
    }
}

#[derive(Default)]
pub(in crate::renderer::layout) struct FragmentParagraphCache {
    entries: HashMap<usize, Option<Box<(ParagraphGeometry, ComposedParagraph)>>>,
    retained_bytes: usize,
}

impl FragmentParagraphCache {
    const MAX_SOURCES: usize = 1024;
    const MAX_BYTES: usize = 1024 * 1024;

    pub(super) fn register(&mut self, p: &Paragraph) {
        if self.entries.len() < Self::MAX_SOURCES && !p.text.is_empty() && p.controls.is_empty() {
            self.entries.entry(p as *const _ as usize).or_default();
        }
    }

    pub(super) fn get(
        &self,
        p: &Paragraph,
        geometry: ParagraphGeometry,
    ) -> Option<ComposedParagraph> {
        let saved = self.entries.get(&(p as *const _ as usize))?.as_deref()?;
        (saved.0 == geometry).then(|| saved.1.clone())
    }

    pub(super) fn remember(
        &mut self,
        p: &Paragraph,
        geometry: ParagraphGeometry,
        comp: &ComposedParagraph,
    ) {
        let Some(entry) = self.entries.get_mut(&(p as *const _ as usize)) else {
            return;
        };
        if entry.is_some()
            || comp.horizontal_shaping.is_some()
            || comp.frame_geometry.is_some()
            || comp.numbering_text.is_some()
            || !comp.inline_controls.is_empty()
            || !comp.tac_controls.is_empty()
            || !comp.footnote_positions.is_empty()
        {
            return;
        }
        // Clone only plain rows. The cloned vectors and strings allocate their
        // lengths, so spare capacity in the transient composition stays transient.
        let mut bytes = size_of::<(ParagraphGeometry, ComposedParagraph)>()
            + comp.lines.len() * size_of::<ComposedLine>()
            + comp.tab_extended.len() * size_of::<[u16; 7]>();
        for line in &comp.lines {
            bytes += line.runs.len() * size_of::<ComposedTextRun>();
            for run in &line.runs {
                if run.char_overlap.is_some() {
                    return;
                }
                bytes += run.text.len() + run.display_text.as_ref().map_or(0, String::len);
            }
        }
        if bytes <= Self::MAX_BYTES - self.retained_bytes {
            *entry = Some(Box::new((geometry, comp.clone())));
            self.retained_bytes += bytes;
        }
    }
}
