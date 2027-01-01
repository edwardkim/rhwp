//! 쪽에 적용되는 머리말·꼬리말 정의와 영역.
//!
//! 글은 `story_edit`이 돌려주는 위치로 본문과 같은 명령을 써서 고친다.

use serde::Serialize;

use crate::document_core::native_interaction::NativeInteractionBounds;
use crate::document_core::{header_footer_apply_from_u8, header_footer_apply_to_u8};
use crate::model::control::Control;

use super::{NativeDocumentSession, NativeHostError};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeHeaderFooter {
    section: u32,
    apply_to: u8,
    /// Page ranges that this section already defines: both, even, odd.
    defined: [bool; 3],
    bounds: NativeInteractionBounds,
}

impl NativeHeaderFooter {
    /// 그 쪽에 적용되거나 새로 만들 때 쓸 구역과 적용 쪽.
    pub(super) fn target(&self) -> (usize, u8) {
        (self.section as usize, self.apply_to)
    }
}

impl NativeDocumentSession {
    /// Resolve the definition displayed on this page, including inherited definitions.
    pub fn header_footer(
        &self,
        revision: u64,
        page: u32,
        is_header: bool,
    ) -> Result<NativeHeaderFooter, NativeHostError> {
        self.check_revision(revision)?;
        self.check_page(page)?;
        let (page, _, _) = self.core.find_page(page)?;
        let active = if is_header {
            &page.active_header
        } else {
            &page.active_footer
        };
        let (section, apply_to) = if let Some(active) = active {
            let section = active.source_section_index;
            let control = self
                .core
                .document()
                .sections
                .get(section)
                .and_then(|section| section.paragraphs.get(active.para_index))
                .filter(|_| active.table_path.is_empty())
                .and_then(|paragraph| paragraph.controls.get(active.control_index));
            let apply = match control {
                Some(Control::Header(header)) if is_header => header.apply_to,
                Some(Control::Footer(footer)) if !is_header => footer.apply_to,
                _ => {
                    return Err(NativeHostError::Unsupported(
                        "editing a header or footer nested inside a table is unsupported".into(),
                    ));
                }
            };
            if self
                .core
                .find_header_footer_control(section, is_header, apply)
                != Some((active.para_index, active.control_index))
            {
                return Err(NativeHostError::Unsupported(
                    "editing a second header or footer for the same page range is unsupported"
                        .into(),
                ));
            }
            (section, header_footer_apply_to_u8(apply))
        } else {
            // A definition can exist while hidden on this particular page.
            let section = page.section_index;
            let parity = if page.page_number % 2 == 0 { 1 } else { 2 };
            let apply_to = if self
                .core
                .find_header_footer_control(section, is_header, header_footer_apply_from_u8(parity))
                .is_some()
            {
                parity
            } else {
                0
            };
            (section, apply_to)
        };
        let area = if is_header {
            page.layout.header_area
        } else {
            page.layout.footer_area
        };
        let bounds = NativeInteractionBounds {
            x: area.x,
            y: area.y,
            width: area.width,
            height: area.height,
        };
        Ok(NativeHeaderFooter {
            section: u32::try_from(section).map_err(|_| {
                NativeHostError::LimitExceeded(
                    "header or footer section exceeds address range".into(),
                )
            })?,
            apply_to,
            defined: [0, 1, 2].map(|range| {
                self.core
                    .find_header_footer_control(
                        section,
                        is_header,
                        header_footer_apply_from_u8(range),
                    )
                    .is_some()
            }),
            bounds,
        })
    }
}
