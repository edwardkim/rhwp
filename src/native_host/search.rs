//! Revision-stamped search over the selectable body and table-cell text, and
//! on request over headers, footers, notes and text boxes too.

use std::mem::size_of;

use serde::{Deserialize, Serialize};

use super::accessibility::{
    NativeAccessibilityLimitation, NativeAccessibilityRange, NativeAccessibilityRequest,
};
use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};
use crate::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection, NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::document_core::queries::search_query::SearchPattern;
use crate::DocumentCore;

pub const MAX_SEARCH_QUERY_BYTES: usize = 256;
pub const MAX_SEARCH_MATCHES: usize = 128;
/// Replace-all returns a count, not the matching ranges. Larger requests
/// still reserve both endpoints and must fit a single batched edit.
pub const MAX_REPLACE_ALL_MATCHES: usize = 1024;
pub const MAX_SEARCH_TEXT_BYTES: usize = 256 * 1024;
pub const MAX_REPLACE_ALL_INSERTED_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeSearchRequest {
    pub query: String,
    #[serde(default)]
    pub case_sensitive: bool,
    /// Also search headers, footers, footnotes, endnotes and text boxes.
    #[serde(default)]
    pub include_stories: bool,
    pub max_matches: usize,
    pub range: Option<NativeAccessibilityRange>,
}

impl NativeSearchRequest {
    pub(super) fn validate(&self) -> Result<(), NativeHostError> {
        self.validate_limit(MAX_SEARCH_MATCHES)
    }

    pub(super) fn validate_for_replace(&self) -> Result<(), NativeHostError> {
        self.validate_limit(MAX_REPLACE_ALL_MATCHES)
    }

    fn validate_limit(&self, limit: usize) -> Result<(), NativeHostError> {
        if self.query.is_empty() || self.query.len() > MAX_SEARCH_QUERY_BYTES {
            return Err(NativeHostError::InvalidArgument(
                "search query must contain 1..=256 UTF-8 bytes".into(),
            ));
        }
        if !(1..=limit).contains(&self.max_matches) {
            return Err(NativeHostError::InvalidArgument(format!(
                "search match limit must be in 1..={limit}"
            )));
        }
        Ok(())
    }

    pub(super) fn reservation_bytes(&self) -> Option<usize> {
        // An unread result retains both endpoints of every matching range.
        const LIMIT_PER_MATCH: usize = size_of::<NativeSearchMatch>()
            + 2 * NATIVE_CELL_PATH_MAX_DEPTH * size_of::<NativeCellPathEntry>();
        self.max_matches
            .checked_mul(LIMIT_PER_MATCH)?
            .checked_add(self.query.capacity())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSearchMatch {
    pub selection: NativeTextSelection,
    pub editable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSearchResult {
    pub matches: Vec<NativeSearchMatch>,
    pub truncated: bool,
    pub omitted_content: bool,
}

impl NativeSearchResult {
    pub(super) fn retained_bytes(&self) -> usize {
        let mut bytes = self
            .matches
            .capacity()
            .saturating_mul(size_of::<NativeSearchMatch>());
        for matched in &self.matches {
            for position in [&matched.selection.anchor, &matched.selection.focus] {
                bytes = bytes.saturating_add(
                    position
                        .cell_path
                        .capacity()
                        .saturating_mul(size_of::<NativeCellPathEntry>()),
                );
            }
        }
        bytes
    }
}

/// One structural range per session, bounded by the accessibility node/depth
/// limits and MAX_SEARCH_TEXT_BYTES. Never retain geometry, keys or match lists.
pub(super) struct SearchIndex {
    revision: u64,
    range: Option<NativeAccessibilityRange>,
    include_stories: bool,
    paragraphs: Box<[(NativeTextPosition, String)]>,
    truncated: bool,
    omitted_content: bool,
}

impl SearchIndex {
    fn build(
        session: &NativeDocumentSession,
        range: Option<NativeAccessibilityRange>,
        include_stories: bool,
    ) -> Result<Self, NativeHostError> {
        let snapshot = session.accessibility_snapshot(
            &NativeAccessibilityRequest {
                range,
                include_stories,
                max_text_bytes: MAX_SEARCH_TEXT_BYTES,
                ..Default::default()
            },
            None,
        )?;
        Ok(Self {
            revision: snapshot.revision,
            range,
            include_stories,
            // A byte-limited prefix cannot establish matches for a paragraph.
            paragraphs: snapshot
                .nodes
                .into_iter()
                .filter(|node| node.text_complete && !node.text.is_empty())
                .map(|node| (node.start, node.text))
                .collect(),
            truncated: snapshot.truncated,
            omitted_content: snapshot.limitations.iter().any(|limit| {
                use NativeAccessibilityLimitation::*;
                match limit {
                    NodeLimit | TextLimit | DepthLimit | TraversalLimit | GeometryLimit => false,
                    // Inline objects are visited, or hold no text, in a full search.
                    InlineObjects => !include_stories,
                    _ => true,
                }
            }),
        })
    }
}

impl NativeDocumentSession {
    /// Carry a complete index across a plain, non-structural replacement.
    /// There is nothing else to reuse for a single indexed paragraph.
    pub(super) fn take_search_for_replacement(
        &mut self,
        start: &NativeTextPosition,
        end: &NativeTextPosition,
    ) -> Option<SearchIndex> {
        let index = self.search_index.get_mut().as_ref()?;
        if index.truncated
            || index.paragraphs.len() < 2
            || start.section != end.section
            || start.paragraph != end.paragraph
            || start.cell_path != end.cell_path
        {
            return None;
        }
        let paragraph = self.core.native_editable_text_paragraph(start).ok()?;
        if !paragraph.controls.is_empty() {
            return None;
        }
        self.search_index.get_mut().take()
    }

    pub(super) fn refresh_search_paragraph(
        &mut self,
        mut index: SearchIndex,
        start: &NativeTextPosition,
    ) {
        if index.revision.checked_add(1) != Some(self.revision()) {
            return;
        }
        let Ok(paragraph) = self.core.native_editable_text_paragraph(start) else {
            return;
        };
        if !paragraph.controls.is_empty() {
            return;
        }
        let mut key = start.clone();
        key.scalar_offset = 0;
        let bytes: usize = index.paragraphs.iter().map(|(_, text)| text.len()).sum();
        let Some((_, cached)) = index.paragraphs.iter_mut().find(|(pos, _)| *pos == key) else {
            // The range may exclude this leaf or it may have been empty.
            return;
        };
        if paragraph.text.len() > MAX_SEARCH_TEXT_BYTES - (bytes - cached.len()) {
            return;
        }
        *cached = paragraph.text.clone();
        index.revision = self.revision();
        *self.search_index.get_mut() = Some(index);
    }

    /// Successful structural search walks since this session was opened.
    pub fn search_index_builds(&self) -> u64 {
        self.search_index_builds.get()
    }

    /// Query committed text with the same structural scope and traversal limits
    /// as accessibility. The worker checks the document identity and revision.
    pub fn search_text(
        &self,
        request: &NativeSearchRequest,
    ) -> Result<NativeSearchResult, NativeHostError> {
        self.search_text_page(request, 0)
    }

    /// Skip `offset` selectable matches (including read-only matches) in the
    /// current revision. Stop on an empty page even if traversal was truncated.
    pub fn search_text_page(
        &self,
        request: &NativeSearchRequest,
        offset: usize,
    ) -> Result<NativeSearchResult, NativeHostError> {
        request.validate()?;
        self.collect_matches(request, offset)
    }

    // Validate the operation-specific bound before reserving ranges. Replace
    // all collects once, so matches never span different revisions.
    fn collect_matches(
        &self,
        request: &NativeSearchRequest,
        offset: usize,
    ) -> Result<NativeSearchResult, NativeHostError> {
        let mut cache = self.search_index.borrow_mut();
        if cache.as_ref().is_none_or(|index| {
            index.revision != self.revision()
                || index.range != request.range
                || index.include_stories != request.include_stories
        }) {
            *cache = Some(SearchIndex::build(
                self,
                request.range,
                request.include_stories,
            )?);
            self.search_index_builds
                .set(self.search_index_builds().saturating_add(1));
        }
        let index = cache.as_ref().expect("search index prepared");
        let mut result = NativeSearchResult {
            matches: Vec::with_capacity(request.max_matches),
            truncated: index.truncated,
            omitted_content: index.omitted_content,
        };
        let pattern = SearchPattern::new(&request.query, request.case_sensitive);
        let mut skip = offset;
        let core = self.document();
        for (position, text) in &index.paragraphs {
            let remaining = request.max_matches - result.matches.len();
            let limit = skip.saturating_add(remaining + 1).min(text.len());
            let mut spans = pattern.find_matches_limited(text, limit);
            if spans.is_empty() {
                continue;
            }
            // The index keeps text only. Control boundaries come from the paragraph.
            if let Ok(paragraph) = core.native_text_paragraph(position) {
                spans = pattern.find_matches_in_limited(paragraph, limit);
                if spans.is_empty() {
                    continue;
                }
            }
            let start = NativeTextSelection {
                anchor: position.clone(),
                focus: position.clone(),
            };
            if NativeEditor::validate_selection(core, &start).is_err() {
                result.omitted_content = true;
                continue;
            }
            if skip >= spans.len() {
                skip -= spans.len();
                continue;
            }
            let spans = &spans[skip..];
            skip = 0;
            // A note starts with its number, which is not editable text.
            let paragraph_editable = core
                .native_story(position)
                .is_none()
                .then(|| NativeEditor::check_editable_text_span(core, &start).is_ok());
            for &(offset, length) in spans.iter().take(remaining) {
                let mut selection = start.clone();
                // Snapshot paragraph text is bounded well below u32::MAX.
                selection.anchor.scalar_offset = offset as u32;
                selection.focus.scalar_offset = (offset + length) as u32;
                let editable = paragraph_editable.unwrap_or_else(|| {
                    NativeEditor::check_editable_text_span(core, &selection).is_ok()
                });
                result.matches.push(NativeSearchMatch {
                    selection,
                    editable,
                });
            }
            if spans.len() > remaining {
                result.truncated = true;
                break;
            }
        }
        Ok(result)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeReplaceAllResult {
    pub outcome: NativeEditOutcome,
    /// Matches whose exact text changed. Identical matches add no history.
    pub replaced_count: usize,
    /// Visible matches explicitly marked read-only by the Native search.
    pub skipped_read_only: usize,
    /// Content outside the Native search scope could not be checked.
    pub omitted_content: bool,
}

// Cell replacements reflow their own leaf and mark the containing section
// dirty. Local body replacements may need a second reflow when the column
// changes. Defer pagination only within one single-column body paragraph,
// or for cell-only runs. Longer body edits use the delete/insert path.
fn can_batch_replacements(
    core: &DocumentCore,
    selections: &[NativeTextSelection],
    text: &str,
) -> bool {
    if selections.len() < 2 {
        return false;
    }
    let first = &selections[0].anchor;
    if !first.cell_path.is_empty() {
        return selections.iter().all(|s| {
            !s.anchor.cell_path.is_empty()
                && core.native_story(&s.anchor).is_none()
                && !core.native_is_shape_text(&s.anchor)
        });
    }
    let section = &core.document().sections[first.section as usize];
    text.chars().count() <= 8
        && selections.iter().all(|s| {
            s.anchor.cell_path.is_empty()
                && s.anchor.section == first.section
                && s.anchor.paragraph == first.paragraph
                && s.focus.scalar_offset - s.anchor.scalar_offset <= 8
        })
        && section.section_def.cell_grid().is_none()
        && DocumentCore::find_column_def_for_paragraph(
            &section.paragraphs,
            first.paragraph as usize,
        )
        .column_count
            <= 1
}

impl NativeEditor {
    /// Replace all editable matches in the complete Native search scope, using
    /// one reversible mutation. Protected and semantic-control matches retain
    /// their original text. Omitted content is never edited.
    pub fn replace_all_matches(
        &mut self,
        revision: u64,
        request: &NativeSearchRequest,
        text: &str,
    ) -> Result<NativeReplaceAllResult, NativeHostError> {
        self.check_edit_ready(revision)?;
        Self::validate_text(text)?;
        request.validate_for_replace()?;
        let found = self.session().collect_matches(request, 0)?;
        if found.truncated {
            return Err(NativeHostError::LimitExceeded(
                "replace all requires complete search results".into(),
            ));
        }

        let mut replacements = Vec::with_capacity(found.matches.len());
        let mut skipped_read_only = 0;
        let core = self.session().document();
        for matched in found.matches {
            if !matched.editable {
                skipped_read_only += 1;
                continue;
            }
            let selection = matched.selection;
            Self::validate_selection(core, &selection)?;
            Self::check_editable_text_span(core, &selection)?;
            if self.selected_text(&selection) != text {
                replacements.push(selection);
            }
        }

        let replaced_count = replacements.len();
        if text.len().saturating_mul(replaced_count) > MAX_REPLACE_ALL_INSERTED_BYTES {
            return Err(NativeHostError::LimitExceeded(
                "replace all exceeds the combined replacement text limit".into(),
            ));
        }

        let outcome = if let Some(first) = replacements.first() {
            let caret = Self::replacement_end(first, text)?;
            let batch = can_batch_replacements(core, &replacements, text);
            if replaced_count > MAX_SEARCH_MATCHES && !batch {
                return Err(NativeHostError::LimitExceeded(
                    "more than 128 replacements require a batchable edit".into(),
                ));
            }
            self.edit_explicit_ranges_transaction(revision, move |core| {
                // The matcher provides nonoverlapping scalar spans in document
                // order. Later replacements cannot shift any earlier span.
                let replace = |core: &mut DocumentCore| {
                    for selection in replacements.iter().rev() {
                        Self::apply_replacement(core, selection, text)?;
                    }
                    Ok(())
                };
                if batch {
                    super::commands::with_batch(core, replace)?;
                } else {
                    replace(core)?;
                }
                Ok(caret)
            })?
        } else {
            self.outcome(false, false)
        };

        Ok(NativeReplaceAllResult {
            outcome,
            replaced_count,
            skipped_read_only,
            omitted_content: found.omitted_content,
        })
    }
}
