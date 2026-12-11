//! 표 칸 배경 그림 넣기·지우기 — 한/글 [표/셀 속성]→[테두리/배경]→[배경]→[그림].
//!
//! 칸 배경 그림은 칸 문단에 들어가는 그림 개체가 아니라 칸이 가리키는 `BorderFill`의
//! 그림 채우기다. 한/글 2022 `InsertBackgroundPicture("SelectedCell", 그림, 넣음, 크기에 맞추어)`는
//! 칸의 `BorderFill`을 복제해 테두리·대각선은 그대로 두고 채우기만 그림(크기에 맞추어, 밝기·대비 0,
//! 효과 원래 그림)으로 바꾼 새 `BorderFill`을 칸에 단다. 같은 그림을 다른 칸에 넣으면 그림 자원
//! (`BinData`)과 `BorderFill`을 함께 쓴다. `"SelectedCellDelete"`는 그림 채우기만 뺀 `BorderFill`로
//! 되돌린다.
//!
//! 편집은 `setCellProperties`의 테두리·배경 편집과 같은 계약을 따른다. 칸의 `border_fill_id`만
//! 바꾸고 `BorderFill`은 찾아 쓰거나 끝에 덧붙이며, 응답에 `changes`(칸 번호·전후 id),
//! `borderFillLenBefore`, `docInfoDirtyBefore`를 담는다. 되돌리기는 `applyCellBorderFillIds`로
//! 전 id를 대입하고 `removeBorderFillTails`로 덧붙인 꼬리를 자른다. 편집으로 참조가 끊긴
//! 그림 자원은 저장 사본에서 빠진다([#8941]).
use crate::document_core::helpers::border_fills_equal;
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::bin_data::{content_index, BinDataType};
use crate::model::style::{BorderFill, Fill, FillType, ImageFill, ImageFillMode};

impl DocumentCore {
    /// 표 칸 배경을 그림으로 채운다 (네이티브).
    ///
    /// 반환: `{"ok":true,"changes":[{"cellIdx","beforeId","afterId"}],"zones":[],
    /// "borderFillLenBefore":N,"docInfoDirtyBefore":B,"binDataId":M}`
    pub fn set_cell_background_image_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        image_data: &[u8],
        extension: &str,
    ) -> Result<String, HwpError> {
        let response = self.set_cell_background_image_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            image_data,
            extension,
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_cell_background_edit(section_idx);
        Ok(response)
    }

    /// 표 칸 배경 그림을 지운다 (네이티브). 칸에 그림이 없으면 `changes`가 비고 문서는 그대로다.
    ///
    /// 반환: `{"ok":true,"changes":[...],"zones":[],"borderFillLenBefore":N,"docInfoDirtyBefore":B}`
    pub fn clear_cell_background_image_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        let response = self.clear_cell_background_image_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_cell_background_edit(section_idx);
        Ok(response)
    }

    /// `set_cell_background_image_native`의 모델 편집 부분. 호출자가 구역 갱신과 재조판을 맡는다.
    pub(super) fn set_cell_background_image_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        image_data: &[u8],
        extension: &str,
    ) -> Result<String, HwpError> {
        if image_data.is_empty() {
            return Err(HwpError::RenderError(
                "이미지 데이터가 비어 있습니다".to_string(),
            ));
        }
        // 대상 칸을 그림 자원 등록보다 먼저 확인한다 — 실패하면 문서는 그대로다.
        let before_id =
            self.cell_border_fill_id(section_idx, parent_para_idx, control_idx, cell_idx)?;
        let border_fill_len_before = self.document.doc_info.border_fills.len();
        let doc_info_dirty_before = self.document.doc_info.raw_stream_dirty;

        let bin_data_id = self.cell_background_bin_data(image_data, extension);
        let mut bf = self.cell_border_fill_or_default(before_id);
        bf.fill = Fill {
            fill_type: FillType::Image,
            image: Some(ImageFill {
                // 한/글 「크기에 맞추어」: HWP 5, HWPX `TOTAL`.
                fill_mode: ImageFillMode::FitToSize,
                brightness: 0,
                contrast: 0,
                effect: 0,
                bin_data_id,
            }),
            ..Fill::default()
        };
        let after_id = self.find_or_push_border_fill(bf);
        self.set_cell_border_fill_id(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            after_id,
        )?;

        Ok(Self::cell_background_response(
            cell_idx,
            before_id,
            after_id,
            border_fill_len_before,
            doc_info_dirty_before,
            Some(bin_data_id),
        ))
    }

    /// `clear_cell_background_image_native`의 모델 편집 부분. 호출자가 구역 갱신과 재조판을 맡는다.
    pub(super) fn clear_cell_background_image_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        let before_id =
            self.cell_border_fill_id(section_idx, parent_para_idx, control_idx, cell_idx)?;
        let border_fill_len_before = self.document.doc_info.border_fills.len();
        let doc_info_dirty_before = self.document.doc_info.raw_stream_dirty;

        let mut bf = self.cell_border_fill_or_default(before_id);
        let after_id = if bf.fill.image.is_some() {
            bf.fill = Fill::default();
            self.find_or_push_border_fill(bf)
        } else {
            before_id
        };
        if after_id != before_id {
            self.set_cell_border_fill_id(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                after_id,
            )?;
        }

        Ok(Self::cell_background_response(
            cell_idx,
            before_id,
            after_id,
            border_fill_len_before,
            doc_info_dirty_before,
            None,
        ))
    }

    fn finish_cell_background_edit(&mut self, section_idx: usize) {
        if self.batch_mode {
            self.mark_section_dirty(section_idx);
        } else {
            self.recompose_section(section_idx);
            self.paginate_if_needed();
        }
    }

    fn cell_border_fill_id(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<u16, HwpError> {
        self.get_table_mut(section_idx, parent_para_idx, control_idx)?
            .cells
            .get(cell_idx)
            .map(|cell| cell.border_fill_id)
            .ok_or_else(|| HwpError::RenderError(format!("셀 인덱스 {} 범위 초과", cell_idx)))
    }

    fn set_cell_border_fill_id(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        border_fill_id: u16,
    ) -> Result<(), HwpError> {
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        table.cells[cell_idx].border_fill_id = border_fill_id;
        Ok(())
    }

    /// 칸의 `BorderFill` 복제. 칸에 없으면 테두리·채우기 없는 정의다.
    fn cell_border_fill_or_default(&self, border_fill_id: u16) -> BorderFill {
        let mut bf = usize::from(border_fill_id)
            .checked_sub(1)
            .and_then(|index| self.document.doc_info.border_fills.get(index))
            .cloned()
            .unwrap_or(BorderFill {
                raw_data: None,
                attr: 0,
                borders: Default::default(),
                diagonal: Default::default(),
                center_line: Default::default(),
                fill: Fill::default(),
                three_d: false,
                break_cell_separate_line: false,
            });
        // 직렬화기는 raw_data가 있으면 필드 대신 그 바이트를 쓴다.
        bf.raw_data = None;
        bf
    }

    /// 같은 `BorderFill`이 있으면 그 id, 없으면 끝에 덧붙인 id(1부터).
    fn find_or_push_border_fill(&mut self, bf: BorderFill) -> u16 {
        let border_fills = &mut self.document.doc_info.border_fills;
        if let Some(index) = border_fills
            .iter()
            .position(|existing| border_fills_equal(existing, &bf))
        {
            return (index + 1) as u16;
        }
        border_fills.push(bf);
        let id = border_fills.len() as u16;
        self.document.doc_info.raw_stream_dirty = true;
        self.rebuild_resolved_styles();
        id
    }

    /// 칸 배경에 쓸 그림 자원 id. 다른 칸 배경 그림과 바이트·확장자가 같으면 그 자원을 함께 쓰고
    /// (한/글과 같음), 아니면 그림 넣기와 같은 규칙으로 새로 등록한다.
    fn cell_background_bin_data(&mut self, image_data: &[u8], extension: &str) -> u16 {
        let doc = &self.document;
        let shared = doc
            .doc_info
            .border_fills
            .iter()
            .filter_map(|bf| bf.fill.image.as_ref().map(|image| image.bin_data_id))
            .find(|&id| {
                let embedded = usize::from(id)
                    .checked_sub(1)
                    .and_then(|index| doc.doc_info.bin_data_list.get(index))
                    .is_some_and(|record| record.data_type == BinDataType::Embedding);
                embedded
                    && content_index(&doc.bin_data_content, id).is_some_and(|index| {
                        let content = &doc.bin_data_content[index];
                        content.extension.eq_ignore_ascii_case(extension)
                            && *content.data.load_shared() == *image_data
                    })
            });
        shared.unwrap_or_else(|| self.register_embedded_bin_data(image_data, extension))
    }

    fn cell_background_response(
        cell_idx: usize,
        before_id: u16,
        after_id: u16,
        border_fill_len_before: usize,
        doc_info_dirty_before: bool,
        bin_data_id: Option<u16>,
    ) -> String {
        let changes = if before_id == after_id {
            Vec::new()
        } else {
            vec![serde_json::json!({
                "cellIdx": cell_idx,
                "beforeId": before_id,
                "afterId": after_id,
            })]
        };
        let mut response = serde_json::json!({
            "ok": true,
            "changes": changes,
            "zones": [],
            "borderFillLenBefore": border_fill_len_before,
            "docInfoDirtyBefore": doc_info_dirty_before,
        });
        if let Some(id) = bin_data_id {
            response["binDataId"] = id.into();
        }
        response.to_string()
    }
}
