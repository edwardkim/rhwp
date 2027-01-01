//! Typed interaction queries over the existing layout and cursor implementation.
//!
//! Positions use Unicode scalar offsets. A cell path also addresses editable
//! shape text boxes, including those inside tables. At a scalar boundary
//! with inline objects, `inline_affinity` identifies how many adjacent inline
//! slots precede the caret. This also addresses the gap between two objects.
//!
//! Headers, footers, footnotes and endnotes are addressed the same way: the path
//! enters their control as cell 0. A header is drawn on several pages, so its
//! geometry takes the page the caret belongs to.

use super::{DocumentCore, TABLE_CAPTION_CELL_SENTINEL};
use crate::error::HwpError;
use crate::model::{control::Control, paragraph::Paragraph};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Maximum nested table address depth accepted by the native facade.
pub const NATIVE_CELL_PATH_MAX_DEPTH: usize = 32;

/// One container descent. A shape control uses the text-box index in `cell`; a table uses its physical cell index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeCellPathEntry {
    pub control: u32,
    pub cell: u32,
    pub paragraph: u32,
}

/// `paragraph` always identifies a top-level body paragraph. For a nonempty
/// `cell_path`, its last entry identifies the leaf paragraph being addressed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeTextPosition {
    pub section: u32,
    pub paragraph: u32,
    pub scalar_offset: u32,
    pub cell_path: Vec<NativeCellPathEntry>,
    /// Number of inline slots passed at this same scalar boundary. Zero is the
    /// leading side and preserves the meaning of legacy scalar-only requests.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub inline_affinity: u32,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

impl NativeTextPosition {
    pub(crate) fn leaf_paragraph(&self) -> u32 {
        self.cell_path
            .last()
            .map_or(self.paragraph, |entry| entry.paragraph)
    }

    pub(crate) fn set_leaf_paragraph(&mut self, paragraph: u32) {
        self.inline_affinity = 0;
        if let Some(entry) = self.cell_path.last_mut() {
            entry.paragraph = paragraph;
        } else {
            self.paragraph = paragraph;
        }
    }
}

/// Anchor/focus order is preserved; geometry normalizes their document order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeTextSelection {
    pub anchor: NativeTextPosition,
    pub focus: NativeTextPosition,
}

impl NativeTextSelection {
    pub(crate) fn ordered(&self) -> (&NativeTextPosition, &NativeTextPosition) {
        let key = |position: &NativeTextPosition| {
            (
                position.leaf_paragraph(),
                position.scalar_offset,
                position.inline_affinity,
            )
        };
        if key(&self.anchor) <= key(&self.focus) {
            (&self.anchor, &self.focus)
        } else {
            (&self.focus, &self.anchor)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeInteractionBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Text runs provide their original geometry directly. Preserve the distinct
/// wire formats for transformed text, fields, text boxes and other objects.
pub(super) enum PageHit {
    Text {
        section: usize,
        paragraph: usize,
        offset: usize,
        context: Option<crate::renderer::layout::CellContext>,
        is_textbox: bool,
        x: f64,
        y: f64,
        height: f64,
    },
    Legacy(String),
}

/// Text drawn apart from the body flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeStoryKind {
    Header,
    Footer,
    Footnote,
    Endnote,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeStory {
    pub kind: NativeStoryKind,
    pub section: u32,
    /// Header and footer page range: 0 both, 1 even, 2 odd.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apply_to: Option<u8>,
    /// Cell path entries up to the story. A longer path is a table or text box inside it.
    pub path_length: u32,
}

/// Page-local layout coordinates, in the same units as the core page tree.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeCaretRect {
    pub page: u32,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub cell_bounds: Option<NativeInteractionBounds>,
    pub cell_overflowed: bool,
    /// Set when the caret is in a header, footer or note instead of the body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story: Option<NativeStory>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSelectionRect {
    pub page: u32,
    pub bounds: NativeInteractionBounds,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeHitTest {
    pub position: NativeTextPosition,
    /// None when the existing hit-test returned a position without geometry.
    pub caret: Option<NativeCaretRect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeVerticalDirection {
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeVerticalMove {
    pub position: NativeTextPosition,
    /// None represents the core's explicit `rectValid:false`, not a fake rect.
    pub caret: Option<NativeCaretRect>,
    pub preferred_x: f64,
}

#[derive(Debug)]
pub enum NativeInteractionError {
    InvalidInput(&'static str),
    InvalidPosition(String),
    Unsupported(&'static str),
    InvalidCoreResult(String),
    Core(HwpError),
}

impl fmt::Display for NativeInteractionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(message) | Self::Unsupported(message) => f.write_str(message),
            Self::InvalidPosition(message) | Self::InvalidCoreResult(message) => {
                f.write_str(message)
            }
            Self::Core(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for NativeInteractionError {}

impl From<HwpError> for NativeInteractionError {
    fn from(error: HwpError) -> Self {
        Self::Core(error)
    }
}

impl DocumentCore {
    /// Validate a body/table address and its Unicode scalar boundary. This does
    /// not imply that its paragraph is supported for geometry or editing.
    pub fn validate_native_text_position(
        &self,
        position: &NativeTextPosition,
    ) -> Result<(), NativeInteractionError> {
        self.native_text_paragraph(position).map(|_| ())
    }

    /// Check the text address and its inline affinity for native interaction.
    pub fn check_native_interaction_support(
        &self,
        position: &NativeTextPosition,
    ) -> Result<(), NativeInteractionError> {
        self.native_text_paragraph(position).map(|_| ())
    }

    pub(crate) fn native_is_shape_text(&self, position: &NativeTextPosition) -> bool {
        let Some((last, container)) = position.cell_path.split_last() else {
            return false;
        };
        let s = position.section as usize;
        let p = position.paragraph as usize;
        let host = if container.is_empty() {
            self.document
                .sections
                .get(s)
                .and_then(|section| section.paragraphs.get(p))
        } else {
            self.resolve_paragraph_by_path(s, p, &legacy_cell_path(container))
                .ok()
        };
        matches!(
            host.and_then(|host| host.controls.get(last.control as usize)),
            Some(Control::Shape(_))
        )
    }

    pub(crate) fn native_layout_offset(
        &self,
        position: &NativeTextPosition,
    ) -> Result<usize, NativeInteractionError> {
        let paragraph = self.native_text_paragraph(position)?;
        Ok(
            super::helpers::text_to_logical_offset(paragraph, position.scalar_offset as usize)
                + position.inline_affinity as usize,
        )
    }

    pub(crate) fn native_inline_slots(
        &self,
        position: &NativeTextPosition,
    ) -> Result<u32, NativeInteractionError> {
        Ok(inline_slots(
            self.native_text_paragraph(position)?,
            position.scalar_offset as usize,
        ) as u32)
    }

    pub(crate) fn native_position_at_logical(
        &self,
        template: &NativeTextPosition,
        logical: usize,
    ) -> Result<NativeTextPosition, NativeInteractionError> {
        let paragraph = self.native_text_paragraph(template)?;
        if logical > super::helpers::logical_paragraph_length(paragraph) {
            return Err(invalid_position());
        }
        let scalar = super::helpers::logical_to_text_offset(paragraph, logical).0;
        let mut position = template.clone();
        position.scalar_offset = scalar.try_into().map_err(|_| invalid_position())?;
        position.inline_affinity = logical
            .saturating_sub(super::helpers::text_to_logical_offset(paragraph, scalar))
            .try_into()
            .map_err(|_| invalid_position())?;
        self.validate_native_text_position(&position)?;
        Ok(position)
    }

    pub fn native_caret_rect(
        &self,
        position: &NativeTextPosition,
    ) -> Result<NativeCaretRect, NativeInteractionError> {
        self.native_caret_rect_on(position, None)
    }

    /// `page` picks one of the pages that repeat a header or footer. Other text
    /// has one place and ignores it.
    pub fn native_caret_rect_on(
        &self,
        position: &NativeTextPosition,
        page: Option<u32>,
    ) -> Result<NativeCaretRect, NativeInteractionError> {
        self.check_native_interaction_support(position)?;
        if let Some(page) = page {
            self.native_validate_page(page)?;
        }
        let story = self.native_story(position);
        if let Some(target) = self.story_target(position) {
            let caret = self
                .story_caret(&target, position, page)?
                .ok_or(STORY_NOT_SHOWN)?;
            return Ok(NativeCaretRect {
                story,
                ..self.native_decode_caret(LegacyCaret {
                    page_index: caret.page,
                    x: geometry_tenth(caret.x),
                    y: geometry_tenth(caret.y),
                    height: geometry_tenth(caret.height),
                    cell_bounds: None,
                    cell_overflowed: false,
                })?
            });
        }
        let json = if position.cell_path.is_empty() {
            self.get_cursor_rect_native(
                position.section as usize,
                position.paragraph as usize,
                self.native_layout_offset(position)?,
            )?
        } else {
            self.get_cursor_rect_by_path_with_hint(
                position.section as usize,
                position.paragraph as usize,
                &legacy_path_json(&position.cell_path),
                self.native_layout_offset(position)?,
                page.filter(|_| story.is_some()),
            )?
        };
        Ok(NativeCaretRect {
            story,
            ..self.native_decode_caret(decode(&json)?)?
        })
    }

    pub fn native_hit_test(
        &self,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<NativeHitTest, NativeInteractionError> {
        self.native_validate_page(page)?;
        if !x.is_finite() || !y.is_finite() {
            return Err(NativeInteractionError::InvalidInput(
                "hit coordinates must be finite",
            ));
        }
        if let Some(position) = self.footnote_hit(page, x, y)? {
            return self.native_story_hit(position, page);
        }
        let hit = self.resolve_page_hit(page, x, y)?;
        if let Some((template, logical, caret)) = hit.text_geometry(page) {
            if template.cell_path.is_empty() {
                if let Some(position) = self.endnote_hit(
                    template.section as usize,
                    template.paragraph as usize,
                    logical,
                ) {
                    return self.native_story_hit(position, page);
                }
            }
            // PageHit offsets include the inline slots at each scalar boundary.
            let position = self.native_position_at_logical(&template, logical)?;
            return Ok(NativeHitTest {
                position,
                caret: Some(self.native_decode_caret(caret)?),
            });
        }
        let hit: LegacyHit = decode(&hit.into_json(page))?;
        Ok(NativeHitTest {
            position: self.native_decode_position(hit.position)?,
            caret: hit
                .caret
                .map(|rect| self.native_decode_caret(rect))
                .transpose()?,
        })
    }

    /// Hit test the header or footer drawn at this point. `None` means that the
    /// point is outside both areas, or that no definition exists there yet.
    pub fn native_header_footer_hit_test(
        &self,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<Option<NativeHitTest>, NativeInteractionError> {
        self.native_validate_page(page)?;
        if !x.is_finite() || !y.is_finite() {
            return Err(NativeInteractionError::InvalidInput(
                "hit coordinates must be finite",
            ));
        }
        self.header_footer_hit(page, x, y)?
            .map(|(position, logical)| self.native_nested_story_hit(position, logical, page))
            .transpose()
    }

    /// Keep a drag inside the header, footer or note where it started. `None`
    /// means that this page does not draw that text.
    pub fn native_story_hit_test(
        &self,
        within: &NativeTextPosition,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<Option<NativeHitTest>, NativeInteractionError> {
        self.native_validate_page(page)?;
        self.check_native_interaction_support(within)?;
        if !x.is_finite() || !y.is_finite() {
            return Err(NativeInteractionError::InvalidInput(
                "hit coordinates must be finite",
            ));
        }
        let Some(story) = self.story_target(within) else {
            return Ok(None);
        };
        self.story_hit_within(&story, within, page, x, y)?
            .map(|position| self.native_story_hit(position, page))
            .transpose()
    }

    fn native_nested_story_hit(
        &self,
        mut position: NativeTextPosition,
        logical: Option<usize>,
        page: u32,
    ) -> Result<NativeHitTest, NativeInteractionError> {
        if let Some(logical) = logical {
            position = self.native_position_at_logical(&position, logical)?;
        }
        self.native_story_hit(position, page)
    }

    fn native_story_hit(
        &self,
        position: NativeTextPosition,
        page: u32,
    ) -> Result<NativeHitTest, NativeInteractionError> {
        self.validate_native_text_position(&position)?;
        let caret = self.native_caret_rect_on(&position, Some(page)).ok();
        Ok(NativeHitTest { position, caret })
    }

    /// Selections must remain within one body section, table cell, header,
    /// footer or note. Different paragraphs in that container are supported.
    pub fn native_selection_rects(
        &self,
        selection: &NativeTextSelection,
    ) -> Result<Vec<NativeSelectionRect>, NativeInteractionError> {
        self.native_selection_rects_on(selection, None)
    }

    pub fn native_selection_rects_on(
        &self,
        selection: &NativeTextSelection,
        page: Option<u32>,
    ) -> Result<Vec<NativeSelectionRect>, NativeInteractionError> {
        self.check_native_selection_support(selection)?;
        let (start, end) = selection.ordered();
        if start == end {
            return Ok(Vec::new());
        }
        let mut rects = match self.story_target(start) {
            Some(story) => self.story_selection_rects(&story, start, end, page)?,
            None => self.selection_rects_for_positions(start, end)?,
        };
        for rect in &mut rects {
            self.native_validate_page(rect.page)?;
            let b = &mut rect.bounds;
            b.x = geometry_tenth(b.x);
            b.y = geometry_tenth(b.y);
            b.width = geometry_tenth(b.width);
            b.height = geometry_tenth(b.height);
            validate_bounds(*b)?;
        }
        Ok(rects)
    }

    pub(crate) fn check_native_selection_support(
        &self,
        selection: &NativeTextSelection,
    ) -> Result<(), NativeInteractionError> {
        let (start, end) = selection.ordered();
        self.check_native_interaction_support(start)?;
        if start == end {
            return Ok(());
        }
        self.check_native_interaction_support(end)?;
        if !same_container(start, end) {
            return Err(NativeInteractionError::Unsupported(
                "selection across sections or cell containers is not supported",
            ));
        }
        Ok(())
    }

    /// Move one visual line through the existing navigation implementation.
    /// Nested cells preserve the complete path. At a table's first or last line,
    /// navigation continues in the enclosing cell or table, and leaving the
    /// outermost table follows the flat (body) navigation.
    pub fn native_move_vertical(
        &self,
        position: &NativeTextPosition,
        direction: NativeVerticalDirection,
        preferred_x: Option<f64>,
    ) -> Result<NativeVerticalMove, NativeInteractionError> {
        self.check_native_interaction_support(position)?;
        if preferred_x.is_some_and(|x| !x.is_finite() || x < 0.0) {
            return Err(NativeInteractionError::InvalidInput(
                "preferred x must be finite and nonnegative",
            ));
        }
        let delta = match direction {
            NativeVerticalDirection::Up => -1,
            NativeVerticalDirection::Down => 1,
        };
        if let Some(story) = self.story_target(position) {
            let (position, preferred_x) =
                self.story_vertical_target(&story, position, delta > 0, preferred_x, None)?;
            return Ok(NativeVerticalMove {
                position,
                caret: None,
                preferred_x,
            });
        }
        let preferred_x = preferred_x.unwrap_or(-1.0);
        let json = if position.cell_path.is_empty() {
            self.move_vertical_native(
                position.section as usize,
                position.paragraph as usize,
                self.native_layout_offset(position)?,
                delta,
                preferred_x,
                None,
            )?
        } else {
            self.move_vertical_by_path_native(
                position.section as usize,
                position.paragraph as usize,
                &legacy_path_json(&position.cell_path),
                self.native_layout_offset(position)?,
                delta,
                preferred_x,
            )?
        };
        let movement: LegacyMove = decode(&json)?;
        if !movement.preferred_x.is_finite() || movement.preferred_x < 0.0 {
            return Err(invalid_result("navigation returned an invalid preferred x"));
        }
        Ok(NativeVerticalMove {
            position: self.native_decode_position(movement.position)?,
            caret: if movement.rect_valid {
                Some(self.native_decode_caret(movement.caret)?)
            } else {
                None
            },
            preferred_x: movement.preferred_x,
        })
    }

    pub(crate) fn native_text_paragraph<'a>(
        &'a self,
        position: &NativeTextPosition,
    ) -> Result<&'a Paragraph, NativeInteractionError> {
        self.resolve_native_text_paragraph(position, false)
    }

    pub(crate) fn native_text_container(
        &self,
        position: &NativeTextPosition,
    ) -> Result<&[Paragraph], NativeInteractionError> {
        self.resolve_native_text_container(position, false)
    }

    /// Selection and geometry can still read protected cells.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn native_editable_text_paragraph<'a>(
        &'a self,
        position: &NativeTextPosition,
    ) -> Result<&'a Paragraph, NativeInteractionError> {
        self.resolve_native_text_paragraph(position, true)
    }

    fn resolve_native_text_paragraph<'a>(
        &'a self,
        position: &NativeTextPosition,
        for_edit: bool,
    ) -> Result<&'a Paragraph, NativeInteractionError> {
        let paragraph = self
            .resolve_native_text_container(position, for_edit)?
            .get(position.leaf_paragraph() as usize)
            .ok_or_else(invalid_position)?;
        if position.scalar_offset as usize > paragraph.text.chars().count()
            || position.inline_affinity as usize
                > inline_slots(paragraph, position.scalar_offset as usize)
        {
            return Err(invalid_position());
        }
        Ok(paragraph)
    }

    fn resolve_native_text_container(
        &self,
        position: &NativeTextPosition,
        for_edit: bool,
    ) -> Result<&[Paragraph], NativeInteractionError> {
        if position.cell_path.len() > NATIVE_CELL_PATH_MAX_DEPTH {
            return Err(NativeInteractionError::InvalidInput(
                "cell path exceeds depth limit",
            ));
        }
        let mut paragraphs = &self
            .document
            .sections
            .get(position.section as usize)
            .ok_or_else(invalid_position)?
            .paragraphs;
        let mut paragraph_index = position.paragraph;
        for entry in &position.cell_path {
            let control = paragraphs
                .get(paragraph_index as usize)
                .and_then(|paragraph| paragraph.controls.get(entry.control as usize))
                .ok_or_else(invalid_position)?;
            paragraphs = match control {
                Control::Table(table) => {
                    let cell_index = entry.cell as usize;
                    // Legacy caret and edit paths interpret this index as a caption,
                    // even when the cells array is large enough to contain that index.
                    if cell_index == TABLE_CAPTION_CELL_SENTINEL {
                        if for_edit && table.common.locked {
                            return Err(NativeInteractionError::Unsupported(
                                "a locked table's caption cannot be edited",
                            ));
                        }
                        paragraphs = caption_paragraphs(table.caption.as_ref())?;
                        paragraph_index = entry.paragraph;
                        continue;
                    }
                    let cell = table.cells.get(cell_index).ok_or_else(invalid_position)?;
                    if for_edit && (table.common.locked || cell.cell_protect()) {
                        return Err(NativeInteractionError::Unsupported(
                            "protected table cells cannot be edited",
                        ));
                    }
                    &cell.paragraphs
                }
                Control::Picture(picture) if entry.cell == 0 => {
                    if for_edit && picture.common.locked {
                        return Err(NativeInteractionError::Unsupported(
                            "a locked picture's caption cannot be edited",
                        ));
                    }
                    caption_paragraphs(picture.caption.as_ref())?
                }
                Control::Shape(shape) if entry.cell as usize == TABLE_CAPTION_CELL_SENTINEL => {
                    if for_edit && shape.common().locked {
                        return Err(NativeInteractionError::Unsupported(
                            "a locked shape's caption cannot be edited",
                        ));
                    }
                    caption_paragraphs(DocumentCore::shape_caption_ref(shape))?
                }
                Control::Shape(shape) => {
                    let child = shape
                        .textbox_shape_at(entry.cell as usize)
                        .ok_or_else(invalid_position)?;
                    if for_edit && (shape.common().locked || child.common().locked) {
                        return Err(NativeInteractionError::Unsupported(
                            "locked shape text cannot be edited",
                        ));
                    }
                    &child
                        .drawing()
                        .and_then(|d| d.text_box.as_ref())
                        .ok_or_else(invalid_position)?
                        .paragraphs
                }
                Control::Header(_) | Control::Footer(_) if entry.cell == 0 => control
                    .header_footer_paragraphs()
                    .ok_or_else(invalid_position)?,
                Control::Footnote(note) if entry.cell == 0 => &note.paragraphs,
                Control::Endnote(note) if entry.cell == 0 => &note.paragraphs,
                _ => {
                    return Err(NativeInteractionError::Unsupported(
                        "the text container is not a table cell, text box, caption, header, footer or note",
                    ))
                }
            };
            paragraph_index = entry.paragraph;
        }
        Ok(paragraphs)
    }

    fn native_validate_page(&self, page: u32) -> Result<(), NativeInteractionError> {
        if page >= self.page_count() {
            return Err(NativeInteractionError::InvalidInput(
                "page index is outside the document",
            ));
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn native_picture_drop_position(
        &self,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<(NativeTextPosition, usize), NativeInteractionError> {
        let hit: LegacyHit = decode(&self.hit_test_native(page, x, y)?)?;
        if !hit.caret.is_some_and(|caret| caret.page_index == page) {
            return Err(NativeInteractionError::Unsupported(
                "no text caret on the drop page",
            ));
        }
        if hit.position.is_text_box {
            return Err(NativeInteractionError::Unsupported(
                "cannot move a picture into a text box",
            ));
        }
        let logical = hit.position.char_offset as usize;
        let position = self.native_decode_position(hit.position)?;
        Ok((position, logical))
    }

    fn native_decode_position(
        &self,
        legacy: LegacyPosition,
    ) -> Result<NativeTextPosition, NativeInteractionError> {
        if legacy.inner_control_idx.is_some() {
            return Err(NativeInteractionError::Unsupported(
                "this hit identifies an object rather than a text position",
            ));
        }
        let cell_path = match (
            legacy.parent_para_index,
            legacy.control_index,
            legacy.cell_index,
            legacy.cell_para_index,
        ) {
            (None, None, None, None) if legacy.cell_path.is_none() => Vec::new(),
            (Some(_), Some(control), Some(cell), Some(paragraph)) => {
                let path = legacy.cell_path.unwrap_or_else(|| {
                    vec![LegacyPathEntry {
                        control_index: control,
                        cell_index: cell,
                        cell_para_index: paragraph,
                    }]
                });
                let Some(first) = path.first() else {
                    return Err(invalid_result("empty cell path in core position"));
                };
                if first.control_index != control
                    || first.cell_index != cell
                    || first.cell_para_index != paragraph
                {
                    return Err(invalid_result("inconsistent cell path in core position"));
                }
                path.into_iter()
                    .map(|entry| NativeCellPathEntry {
                        control: entry.control_index,
                        cell: entry.cell_index,
                        paragraph: entry.cell_para_index,
                    })
                    .collect()
            }
            _ => return Err(invalid_result("incomplete cell context in core position")),
        };
        if legacy.is_text_box && cell_path.is_empty() {
            return Err(invalid_result("missing shape text address"));
        }
        let position = NativeTextPosition {
            section: legacy.section_index,
            paragraph: legacy.parent_para_index.unwrap_or(legacy.paragraph_index),
            scalar_offset: 0,
            cell_path,
            inline_affinity: 0,
        };
        self.native_position_at_logical(&position, legacy.char_offset as usize)
    }

    fn native_decode_caret(
        &self,
        legacy: LegacyCaret,
    ) -> Result<NativeCaretRect, NativeInteractionError> {
        self.native_validate_page(legacy.page_index)?;
        if !legacy.x.is_finite()
            || !legacy.y.is_finite()
            || !legacy.height.is_finite()
            || legacy.height <= 0.0
        {
            return Err(invalid_result("core returned invalid caret geometry"));
        }
        let cell_bounds = legacy
            .cell_bounds
            .map(|bounds| -> Result<_, NativeInteractionError> {
                let bounds = NativeInteractionBounds {
                    x: bounds.x,
                    y: bounds.y,
                    width: bounds.w,
                    height: bounds.h,
                };
                validate_bounds(bounds)?;
                Ok(bounds)
            })
            .transpose()?;
        Ok(NativeCaretRect {
            page: legacy.page_index,
            x: legacy.x,
            y: legacy.y,
            height: legacy.height,
            cell_bounds,
            cell_overflowed: legacy.cell_overflowed,
            story: None,
        })
    }
}

impl PageHit {
    fn text_geometry(&self, page_index: u32) -> Option<(NativeTextPosition, usize, LegacyCaret)> {
        let Self::Text {
            section,
            paragraph,
            offset,
            context,
            is_textbox,
            x,
            y,
            height,
        } = self
        else {
            return None;
        };
        // Text boxes keep their own address decoder. Preserve legacy diagnostics
        // for out-of-range indices and invalid JSON numbers.
        if (*is_textbox && context.is_some())
            || u32::try_from(*offset).is_err()
            || ![x, y, height].iter().all(|v| v.is_finite())
        {
            return None;
        }
        let mut position = NativeTextPosition {
            section: u32::try_from(*section).ok()?,
            paragraph: u32::try_from(*paragraph).ok()?,
            scalar_offset: 0,
            inline_affinity: 0,
            cell_path: Vec::new(),
        };
        if let Some(ctx) = context.as_ref().filter(|ctx| !ctx.path.is_empty()) {
            position.paragraph = u32::try_from(ctx.parent_para_index).ok()?;
            position.cell_path.reserve(ctx.path.len());
            for entry in &ctx.path {
                position.cell_path.push(NativeCellPathEntry {
                    control: u32::try_from(entry.control_index).ok()?,
                    cell: u32::try_from(entry.cell_index).ok()?,
                    paragraph: u32::try_from(entry.cell_para_index).ok()?,
                });
            }
        }
        let caret = LegacyCaret {
            page_index,
            x: geometry_tenth(*x),
            y: geometry_tenth(*y),
            height: geometry_tenth(*height),
            cell_bounds: None,
            cell_overflowed: false,
        };
        Some((position, *offset, caret))
    }
}

// Match the legacy {:.1} coordinates, including ties to even. Multiplication
// can itself round to an apparent tie (e.g. 0.15). Recover which side of the
// midpoint the original float was on without formatting or parsing a number.
fn geometry_tenth(value: f64) -> f64 {
    let scaled = value * 10.0;
    if scaled.fract().abs() == 0.5 {
        let remainder = value.mul_add(10.0, -scaled);
        if remainder > 0.0 {
            return scaled.ceil() / 10.0;
        }
        if remainder < 0.0 {
            return scaled.floor() / 10.0;
        }
    }
    scaled.round_ties_even() / 10.0
}

const STORY_NOT_SHOWN: NativeInteractionError = NativeInteractionError::Unsupported(
    "no page of this document shows this header, footer or note",
);

fn invalid_position() -> NativeInteractionError {
    NativeInteractionError::InvalidPosition("text position is outside the document".into())
}

fn caption_paragraphs(
    caption: Option<&crate::model::shape::Caption>,
) -> Result<&Vec<Paragraph>, NativeInteractionError> {
    caption
        .map(|caption| &caption.paragraphs)
        .ok_or(NativeInteractionError::Unsupported(
            "the object has no caption",
        ))
}

fn inline_slots(paragraph: &Paragraph, scalar: usize) -> usize {
    paragraph
        .controls
        .iter()
        .zip(paragraph.control_scalar_positions())
        .filter(|(control, offset)| control.is_logical_inline() && *offset == scalar)
        .count()
}

pub(crate) fn same_container(a: &NativeTextPosition, b: &NativeTextPosition) -> bool {
    a.section == b.section
        && match (a.cell_path.split_last(), b.cell_path.split_last()) {
            (None, None) => true,
            (Some((a_leaf, a_prefix)), Some((b_leaf, b_prefix))) => {
                a.paragraph == b.paragraph
                    && a_prefix == b_prefix
                    && a_leaf.control == b_leaf.control
                    && a_leaf.cell == b_leaf.cell
            }
            _ => false,
        }
}

pub(crate) fn legacy_cell_path(path: &[NativeCellPathEntry]) -> Vec<(usize, usize, usize)> {
    path.iter()
        .map(|entry| {
            (
                entry.control as usize,
                entry.cell as usize,
                entry.paragraph as usize,
            )
        })
        .collect()
}

fn legacy_path_json(path: &[NativeCellPathEntry]) -> String {
    DocumentCore::format_path_json(&legacy_cell_path(path))
}

fn validate_bounds(bounds: NativeInteractionBounds) -> Result<(), NativeInteractionError> {
    if ![bounds.x, bounds.y, bounds.width, bounds.height]
        .into_iter()
        .all(f64::is_finite)
        || bounds.width < 0.0
        || bounds.height < 0.0
    {
        return Err(invalid_result("core returned invalid rectangle geometry"));
    }
    Ok(())
}

fn invalid_result(message: &str) -> NativeInteractionError {
    NativeInteractionError::InvalidCoreResult(message.into())
}

fn decode<T: serde::de::DeserializeOwned>(json: &str) -> Result<T, NativeInteractionError> {
    serde_json::from_str(json)
        .map_err(|error| invalid_result(&format!("invalid core interaction result: {error}")))
}

// Required position/geometry fields have no defaults. Optional legacy metadata
// is deliberately tolerated; it is not used to invent missing coordinates.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyPosition {
    section_index: u32,
    paragraph_index: u32,
    char_offset: u32,
    parent_para_index: Option<u32>,
    control_index: Option<u32>,
    cell_index: Option<u32>,
    cell_para_index: Option<u32>,
    cell_path: Option<Vec<LegacyPathEntry>>,
    #[serde(default)]
    is_text_box: bool,
    inner_control_idx: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyPathEntry {
    control_index: u32,
    cell_index: u32,
    cell_para_index: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyHit {
    #[serde(flatten)]
    position: LegacyPosition,
    #[serde(rename = "cursorRect")]
    caret: Option<LegacyCaret>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyCaret {
    page_index: u32,
    x: f64,
    y: f64,
    height: f64,
    cell_bounds: Option<LegacyBounds>,
    #[serde(default)]
    cell_overflowed: bool,
}

#[derive(Deserialize)]
struct LegacyBounds {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyMove {
    #[serde(flatten)]
    position: LegacyPosition,
    #[serde(flatten)]
    caret: LegacyCaret,
    preferred_x: f64,
    #[serde(default = "true_value")]
    rect_valid: bool,
}

fn true_value() -> bool {
    true
}
