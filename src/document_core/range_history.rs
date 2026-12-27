//! 단일 문단의 본문·셀 편집 이력. 구조 편집의 스냅샷을 복원하면 표 주소가
//! 바뀌므로 문단과 표의 소유권은 모두 문서 안의 논리 경로로 보관한다.

use super::{
    native_interaction::{legacy_cell_path, NativeTextPosition, NativeTextSelection},
    table_reflow_owners::TableReflowSnapshot,
    DocumentCore,
};
use crate::{
    error::HwpError,
    model::{
        control::Control,
        document::DocProperties,
        owned_work,
        paragraph::{LineSeg, Paragraph},
        raw_provenance::SectionSeal,
        shape::common_obj_offsets::HEIGHT,
    },
    serializer::doc_info::raw_caret_range,
};
use std::mem::{size_of, size_of_val};

pub(crate) struct TextCheckpoint {
    position: NativeTextPosition,
    section_count: usize,
    body_count: usize,
    paragraph: Paragraph,
    paragraph_bytes: usize,
    following: FollowingLines,
    inline: Option<InlineFrame>,
    raw_stream: Option<Vec<u8>>,
    raw_provenance: Option<SectionSeal>,
    properties: DocProperties,
    raw_caret: Option<[u8; 12]>,
    reflowed_tables: TableReflowSnapshot,
}

fn same_paragraph(a: &NativeTextPosition, b: &NativeTextPosition) -> bool {
    a.section == b.section && a.paragraph == b.paragraph && a.cell_path == b.cell_path
}

fn changed_structure() -> HwpError {
    HwpError::RenderError("텍스트 이력의 문단 구조가 바뀌었습니다".into())
}

impl TextCheckpoint {
    pub(crate) fn capture(core: &DocumentCore, selection: &NativeTextSelection) -> Option<Self> {
        let pos = &selection.anchor;
        if !same_paragraph(pos, &selection.focus)
            || core.batch_mode
            || core.pending_cell_format_vpos
            || core.pending_pagination_job.is_some()
            || core.deferred_pagination_descriptor.is_some()
            || core.viewport_layout.is_some()
        {
            return None;
        }
        let paragraph = core.native_editable_text_paragraph(pos).ok()?;
        if pos.cell_path.is_empty() {
            // 그림 밴드 편집은 인접 문단의 줄 전체를 다시 만든다.
            if !paragraph
                .controls
                .iter()
                .all(|c| matches!(c, Control::SectionDef(_) | Control::ColumnDef(_)))
                || core
                    .picture_band_owning_body_paragraph(
                        pos.section as usize,
                        pos.paragraph as usize,
                    )
                    .is_some()
            {
                return None;
            }
        } else if !paragraph.controls.is_empty() {
            return None;
        }
        Self::capture_at(core, pos)
    }

    pub(crate) fn covers(&self, selection: &NativeTextSelection) -> bool {
        same_paragraph(&self.position, &selection.anchor)
            && same_paragraph(&self.position, &selection.focus)
    }

    pub(crate) fn body_section(&self) -> Option<usize> {
        self.position
            .cell_path
            .is_empty()
            .then_some(self.position.section as usize)
    }

    pub(crate) fn recapture(&self, core: &DocumentCore) -> Result<Self, HwpError> {
        // 삭제 후에는 편집 전 오프셋이 새 문단의 끝을 넘을 수 있다.
        self.check_structure(core)?;
        Self::capture_at(core, &self.position).ok_or_else(changed_structure)
    }

    fn capture_at(core: &DocumentCore, pos: &NativeTextPosition) -> Option<Self> {
        let section = core.document.sections.get(pos.section as usize)?;
        let container = core.native_text_container(pos).ok()?;
        let leaf = pos.leaf_paragraph() as usize;
        let paragraph = container.get(leaf)?;
        let inline = if pos.cell_path.is_empty() {
            None
        } else {
            InlineFrame::capture(&section.paragraphs[pos.paragraph as usize..])
        };
        let reflowed_tables = if core.render_normalization.text_reflowed_tables.is_empty() {
            TableReflowSnapshot::new()
        } else {
            core.text_reflowed_table_paths_for_snapshot()
        };
        // stamp_document_caret는 DocInfo 원본의 이 세 필드도 직접 바꾼다.
        let raw_caret = core
            .document
            .doc_info
            .raw_stream
            .as_deref()
            .and_then(|raw| raw.get(raw_caret_range(raw).ok()?)?.try_into().ok());
        Some(Self {
            position: pos.clone(),
            section_count: core.document.sections.len(),
            body_count: section.paragraphs.len(),
            paragraph_bytes: owned_work::paragraph_retained_bytes(paragraph).ok()?,
            paragraph: paragraph.clone(),
            following: FollowingLines::capture(&container[leaf + 1..]),
            inline,
            raw_stream: section.raw_stream.clone(),
            raw_provenance: section.raw_provenance.clone(),
            properties: core.document.doc_properties.clone(),
            raw_caret,
            reflowed_tables,
        })
    }

    fn check_structure(&self, core: &DocumentCore) -> Result<(), HwpError> {
        let pos = &self.position;
        let container = core
            .native_text_container(pos)
            .map_err(|_| changed_structure())?;
        let body = &core.document.sections[pos.section as usize].paragraphs;
        if core.document.sections.len() != self.section_count
            || body.len() != self.body_count
            || !container
                .get(pos.leaf_paragraph() as usize + 1..)
                .is_some_and(|tail| self.following.matches(tail))
            || self
                .inline
                .as_ref()
                .is_some_and(|frame| !frame.matches(&body[pos.paragraph as usize..]))
        {
            return Err(changed_structure());
        }
        Ok(())
    }

    pub(crate) fn restore(
        &self,
        core: &mut DocumentCore,
        text_section: Option<usize>,
    ) -> Result<(), HwpError> {
        self.check_structure(core)?;
        let caret_range = core
            .document
            .doc_info
            .raw_stream
            .as_deref()
            .and_then(|raw| raw_caret_range(raw).ok());
        if caret_range.is_some() != self.raw_caret.is_some() {
            return Err(changed_structure());
        }
        let profile = core.effective_layout_profile();
        let section_idx = self.position.section as usize;
        let host = self.position.paragraph as usize;
        let leaf = self.position.leaf_paragraph() as usize;
        let container = if self.position.cell_path.is_empty() {
            &mut core.document.sections[section_idx].paragraphs
        } else {
            core.get_cell_paragraphs_mut_by_path(
                section_idx,
                host,
                &legacy_cell_path(&self.position.cell_path),
            )?
        };
        container[leaf].clone_from(&self.paragraph);
        self.following.restore(&mut container[leaf + 1..]);
        let section = &mut core.document.sections[section_idx];
        if let Some(frame) = &self.inline {
            frame.restore(&mut section.paragraphs[host..]);
        }
        section.raw_stream.clone_from(&self.raw_stream);
        section.raw_provenance.clone_from(&self.raw_provenance);
        core.document.doc_properties.clone_from(&self.properties);
        if let (Some(bytes), Some(range), Some(raw)) = (
            &self.raw_caret,
            caret_range,
            &mut core.document.doc_info.raw_stream,
        ) {
            raw[range].copy_from_slice(bytes);
        }
        core.restore_text_reflowed_tables_from_snapshot(&self.reflowed_tables);
        // Body undo/redo and IME cancellation use the section-only restore contract of
        // restore_snapshot_sections_native. Rebuilding unrelated sections
        // can move existing runs when the first HWP5 edit is undone.
        if (text_section == Some(section_idx) || profile == core.effective_layout_profile())
            && core.can_restore_text_sections(&[section_idx])
        {
            core.rebuild_restored_text_sections(&[section_idx]);
        } else {
            core.rebuild_derived_state();
        }
        Ok(())
    }

    pub(crate) fn bytes(&self) -> usize {
        size_of::<Self>()
            .saturating_add(size_of_val(self.position.cell_path.as_slice()))
            .saturating_add(self.paragraph_bytes)
            .saturating_add(size_of_val(self.following.lengths.as_slice()))
            .saturating_add(size_of_val(self.following.positions.as_slice()))
            .saturating_add(self.inline.as_ref().map_or(0, InlineFrame::bytes))
            .saturating_add(self.raw_stream.as_ref().map_or(0, Vec::len))
            .saturating_add(self.properties.raw_data.as_ref().map_or(0, Vec::len))
            .saturating_add(reflow_bytes(&self.reflowed_tables))
    }
}

// 뒤 문단의 저장 줄은 vpos만 옮겨진다. 문단마다 별도 버퍼를 할당하지 않는다.
struct FollowingLines {
    lengths: Vec<usize>,
    positions: Vec<i32>,
}

impl FollowingLines {
    fn capture(tail: &[Paragraph]) -> Self {
        Self {
            lengths: tail.iter().map(|p| p.line_segs.len()).collect(),
            positions: tail
                .iter()
                .flat_map(|p| &p.line_segs)
                .map(|s| s.vertical_pos)
                .collect(),
        }
    }

    fn matches(&self, tail: &[Paragraph]) -> bool {
        tail.iter()
            .map(|p| p.line_segs.len())
            .eq(self.lengths.iter().copied())
    }

    fn restore(&self, tail: &mut [Paragraph]) {
        for (line, pos) in tail
            .iter_mut()
            .flat_map(|p| &mut p.line_segs)
            .zip(&self.positions)
        {
            line.vertical_pos = *pos;
        }
    }
}

// 글자처럼 취급 표는 셀 편집 후 sync_tac_host_rows가 호스트 줄의 높이와
// 뒤 문단의 원본 좌표도 함께 바꾼다. 표 전체나 다른 셀 내용은 보관하지 않는다.
// 글자처럼 취급 그림·도형의 캡션을 고치면 sync_inline_object가 같은 일을 한다.
struct InlineFrame {
    heights: Vec<(usize, u32, Option<[u8; 4]>)>,
    rows: Vec<StoredRow>,
}

struct StoredRow {
    lines: Vec<LineSeg>,
    source: Option<Vec<i32>>,
    shifted: bool,
}

impl InlineFrame {
    fn capture(body: &[Paragraph]) -> Option<Self> {
        let heights: Vec<_> = body
            .first()?
            .controls
            .iter()
            .enumerate()
            .filter_map(|(index, c)| match c {
                Control::Table(t) if t.common.treat_as_char => Some((
                    index,
                    t.common.height,
                    t.raw_ctrl_data.get(HEIGHT).and_then(|b| b.try_into().ok()),
                )),
                _ => None,
            })
            .collect();
        let captioned = body[0].controls.iter().any(|control| match control {
            Control::Picture(picture) => picture.common.treat_as_char && picture.caption.is_some(),
            Control::Shape(shape) => {
                shape.common().treat_as_char && DocumentCore::shape_caption_ref(shape).is_some()
            }
            _ => false,
        });
        if heights.is_empty() && !captioned {
            return None;
        }
        let rows = body
            .iter()
            .map(|p| StoredRow {
                lines: p.line_segs.clone(),
                source: p.source_line_seg_vertical_pos.clone(),
                shifted: p.stored_flow_shifted,
            })
            .collect();
        Some(Self { heights, rows })
    }

    fn matches(&self, body: &[Paragraph]) -> bool {
        self.rows.len() == body.len()
            && self.heights.iter().all(|(index, _, bytes)| {
                matches!(body[0].controls.get(*index), Some(Control::Table(t))
                    if t.common.treat_as_char && t.raw_ctrl_data.get(HEIGHT).is_some() == bytes.is_some())
            })
    }

    fn restore(&self, body: &mut [Paragraph]) {
        for (index, height, bytes) in &self.heights {
            if let Control::Table(t) = &mut body[0].controls[*index] {
                t.common.height = *height;
                if let Some(raw) = bytes {
                    t.raw_ctrl_data[HEIGHT].copy_from_slice(raw);
                }
            }
        }
        for (p, row) in body.iter_mut().zip(&self.rows) {
            p.line_segs.clone_from(&row.lines);
            p.source_line_seg_vertical_pos.clone_from(&row.source);
            p.stored_flow_shifted = row.shifted;
        }
    }

    fn bytes(&self) -> usize {
        let base =
            size_of_val(self.heights.as_slice()).saturating_add(size_of_val(self.rows.as_slice()));
        self.rows.iter().fold(base, |size, row| {
            size.saturating_add(size_of_val(row.lines.as_slice()))
                .saturating_add(row.source.as_deref().map_or(0, size_of_val))
        })
    }
}

fn reflow_bytes(paths: &TableReflowSnapshot) -> usize {
    paths.iter().fold(0usize, |sum, (path, flag)| {
        sum.saturating_add(size_of_val(path))
            .saturating_add(size_of_val(path.entries.as_slice()))
            .saturating_add(size_of_val(flag))
    })
}

impl DocumentCore {
    pub(crate) fn snapshot_retained_bytes(&self, id: u32) -> usize {
        self.snapshot_store
            .iter()
            .find(|s| s.id == id)
            .map_or(usize::MAX, |s| {
                owned_work::document_retained_bytes(&s.document)
                    .unwrap_or(usize::MAX)
                    .saturating_add(reflow_bytes(&s.text_reflowed_tables))
            })
    }
}
