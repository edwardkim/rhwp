//! Translate a platform IME replacement containing paragraph separators into
//! native leaf addresses. Only inserted separators change document structure.
use super::*;
use crate::document_core::native_interaction::legacy_cell_path;
use crate::native_host::clipboard::MAX_CLIPBOARD_PARAGRAPHS;

pub(super) fn is_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

pub(super) struct ParagraphBreaks<'a> {
    lines: Vec<&'a str>,
    // Absolute scalar positions in the platform's still-flat result.
    boundaries: Vec<Range<u32>>,
}

impl<'a> ParagraphBreaks<'a> {
    pub(super) fn parse(text: &'a str, start: u32) -> Result<Option<Self>, NativeHostError> {
        if !text.contains(is_break) {
            return Ok(None);
        }
        let mut lines = Vec::new();
        let mut boundaries = Vec::new();
        let mut chars = text.char_indices().peekable();
        let mut first = 0;
        let mut offset = start;
        while let Some((byte, c)) = chars.next() {
            let before = offset;
            offset = offset
                .checked_add(1)
                .ok_or_else(|| limit("IME scalar position overflow"))?;
            if is_break(c) {
                if lines.len() + 1 >= MAX_CLIPBOARD_PARAGRAPHS {
                    return Err(limit("IME paragraph limit exceeded"));
                }
                lines.push(&text[first..byte]);
                first = byte + c.len_utf8();
                if c == '\r' && chars.next_if(|(_, c)| *c == '\n').is_some() {
                    offset = offset
                        .checked_add(1)
                        .ok_or_else(|| limit("IME scalar position overflow"))?;
                    first += 1;
                }
                boundaries.push(before..offset);
            }
        }
        lines.push(&text[first..]);
        Ok(Some(Self { lines, boundaries }))
    }

    fn project(&self, position: &mut NativeTextPosition) -> Result<(), NativeHostError> {
        let offset = position.scalar_offset;
        let count = self.boundaries.partition_point(|b| b.end <= offset);
        if self.boundaries.get(count).is_some_and(|b| offset > b.start) {
            return Err(invalid("IME position splits a CRLF paragraph break"));
        }
        if count > 0 {
            let leaf = position
                .leaf_paragraph()
                .checked_add(count as u32)
                .ok_or_else(|| limit("IME paragraph address overflow"))?;
            position.set_leaf_paragraph(leaf);
            position.scalar_offset = offset - self.boundaries[count - 1].end;
        }
        Ok(())
    }

    pub(super) fn project_selection(
        &self,
        selection: &mut NativeTextSelection,
    ) -> Result<(), NativeHostError> {
        self.project(&mut selection.anchor)?;
        self.project(&mut selection.focus)?;
        same_paragraph(selection)
    }

    pub(super) fn project_preedit(
        &self,
        preview: &mut PlannedPreedit,
    ) -> Result<(), NativeHostError> {
        // Preview selection is inside its replacement. Anchor it to the
        // projected start even if adding preview text shifts a later break.
        let start = preview.range.anchor.scalar_offset;
        self.project_selection(&mut preview.range)?;
        for point in [&mut preview.selection.anchor, &mut preview.selection.focus] {
            let relative = point
                .scalar_offset
                .checked_sub(start)
                .ok_or_else(|| invalid("preedit selection before its range"))?;
            *point = preview.range.anchor.clone();
            point.scalar_offset = point
                .scalar_offset
                .checked_add(relative)
                .ok_or_else(|| limit("IME scalar position overflow"))?;
        }
        Ok(())
    }

    pub(super) fn apply(
        &self,
        core: &mut DocumentCore,
        range: &NativeTextSelection,
    ) -> Result<(), NativeHostError> {
        let (start, end) = range.ordered();
        // Splitting moves fields/controls into another paragraph. Use the
        // structural command's cell protection and field-boundary checks.
        if !start.cell_path.is_empty() {
            crate::native_host::commands::check_structural_cell_paragraph(core, start)?;
        }
        if start != end || !self.lines[0].is_empty() {
            NativeEditor::apply_replacement(core, range, self.lines[0])?;
        }
        let mut at = NativeEditor::replacement_end(range, self.lines[0])?.focus;
        for line in &self.lines[1..] {
            if at.cell_path.is_empty() {
                core.split_paragraph_native(
                    at.section as usize,
                    at.paragraph as usize,
                    at.scalar_offset as usize,
                    None,
                )?;
            } else {
                core.split_paragraph_in_cell_by_path(
                    at.section as usize,
                    at.paragraph as usize,
                    &legacy_cell_path(&at.cell_path),
                    at.scalar_offset as usize,
                    None,
                )?;
            }
            at.set_leaf_paragraph(
                at.leaf_paragraph()
                    .checked_add(1)
                    .ok_or_else(|| limit("IME paragraph address overflow"))?,
            );
            at.scalar_offset = 0;
            if !line.is_empty() {
                let insertion = NativeTextSelection {
                    anchor: at.clone(),
                    focus: at.clone(),
                };
                NativeEditor::apply_replacement(core, &insertion, line)?;
                at.scalar_offset = line.chars().count() as u32;
            }
        }
        Ok(())
    }
}
