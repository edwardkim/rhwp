//! #10704: HWPX 저장 사본에 싣는 새 칸의 줄에 첫 문단의 앞 간격을 원점으로 적는다.
//!
//! 편집이 만든 줄은 칸 맨 위를 0 으로 센다. 그 줄에는 임시 표식이 있어 화면은 앞 간격을
//! 문단 서식에서 따로 더한다. 저장 사본은 표식을 걷어 저장 줄로 내보내므로(#10348), 다시 열면
//! 앞 간격을 첫 줄의 `vertpos` 에서 읽는다(`cell_first_para_stored_lead`). 한컴이 저장한 칸도
//! 첫 줄의 `vertpos` 가 문단 위 간격과 같다.
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::identity::walk::{walk, walk_ref, Node, RefNode};
use crate::model::paragraph::Paragraph;
use crate::renderer::px_to_hwpunit;
use crate::serializer::hwpx::section::{line_segs_are_all_synthetic, publish_edited_cell_lines};

impl DocumentCore {
    /// 이 칸에서 저장할 줄을 옮길 거리(HWPUNIT). 저장할 줄이 없으면 0 이다.
    fn published_cell_origin_shift(&self, paragraphs: &[Paragraph]) -> i32 {
        if !paragraphs.iter().any(publish_edited_cell_lines) {
            return 0;
        }
        let Some((first, line)) = paragraphs
            .first()
            .and_then(|first| Some((first, first.line_segs.first()?)))
        else {
            return 0;
        };
        // 첫 문단이 이미 저장 줄이면 그 줄이 칸의 원점이다. 뒤 문단만 옮기지 않는다.
        if !line_segs_are_all_synthetic(&first.line_segs) {
            return 0;
        }
        let before = self
            .styles
            .para_styles
            .get(first.para_shape_id as usize)
            .map_or(0.0, |style| style.spacing_before.max(0.0));
        px_to_hwpunit(before, self.dpi) - line.vertical_pos
    }

    pub(super) fn needs_published_cell_origins(&self, document: &Document) -> bool {
        let mut needed = false;
        for section in &document.sections {
            let Ok(()) = walk_ref(&section.paragraphs, &crate::storage::Unbounded, |node| {
                if let RefNode::Control(Control::Table(table)) = node {
                    needed |= table
                        .cells
                        .iter()
                        .any(|cell| self.published_cell_origin_shift(&cell.paragraphs) != 0);
                }
                Ok(())
            });
        }
        needed
    }

    /// 칸 안의 문단은 같은 원점에서 이어지므로 저장할 줄을 모두 같은 거리만큼 옮긴다.
    pub(super) fn write_published_cell_origins(&self, document: &mut Document) {
        for section in &mut document.sections {
            walk(&mut section.paragraphs, |node| {
                let Node::Control(Control::Table(table)) = node else {
                    return Ok(());
                };
                for cell in &mut table.cells {
                    let shift = self.published_cell_origin_shift(&cell.paragraphs);
                    for para in cell
                        .paragraphs
                        .iter_mut()
                        .filter(|para| publish_edited_cell_lines(para))
                    {
                        for line in &mut para.line_segs {
                            line.vertical_pos += shift;
                        }
                    }
                }
                Ok(())
            })
            .expect("cell origin traversal is infallible");
        }
    }
}
