//! 재조판한 프레임의 좌표를 측정과 배치에 함께 전달한다.

use super::ComposedParagraph;
use crate::model::paragraph::{LineSeg, Paragraph, SpaceMetric};
use std::borrow::Cow;

#[derive(Debug, Clone)]
pub(crate) struct FrameGeometry {
    pub(super) line_segs: Vec<LineSeg>,
    pub(super) space_metrics: Vec<(u32, SpaceMetric)>,
    pub(super) inline_table_heights: Vec<(usize, u32)>,
    /// 높이만 갱신한 저장 줄은 원본의 줄 소속과 HWPX 문자 주소 축을 유지한다.
    pub(super) stored_partition: bool,
}

impl ComposedParagraph {
    pub(crate) fn uses_reflowed_control_lines(&self, para: &Paragraph) -> bool {
        self.frame_geometry
            .as_ref()
            .is_some_and(|frame| !frame.stored_partition)
            || crate::renderer::para_has_no_stored_line_segs(para)
    }

    /// 다른 종류의 개체가 섞여 있어도 현재 줄의 인라인 개체 소속을 조회한다.
    pub(crate) fn reflowed_inline_control_line(
        &self,
        para: &Paragraph,
        index: usize,
    ) -> Option<usize> {
        if let Some(frame) = self
            .frame_geometry
            .as_ref()
            .filter(|frame| !frame.stored_partition)
        {
            return super::control_slot_line_index_with_starts(
                para,
                index,
                frame.line_segs.iter().map(|segment| segment.text_start),
            );
        }
        let position = *para.control_text_positions().get(index)?;
        if self
            .lines
            .first()
            .is_none_or(|line| line.char_start > position)
        {
            return None;
        }
        self.inline_control_line_at(index, position)
    }

    /// 재조판한 줄이 문단의 모든 인라인 표를 바깥 여백까지 담는가.
    ///
    /// 담았으면 줄 높이가 곧 표의 점유 높이다. 표를 줄 뒤에 다시 세지 않는다.
    pub(crate) fn reflowed_lines_hold_inline_tables(&self, para: &Paragraph) -> bool {
        if !self.uses_reflowed_control_lines(para) {
            return false;
        }
        let mut found = false;
        para.controls.iter().enumerate().all(|(index, control)| {
            let crate::model::control::Control::Table(table) = control else {
                return true;
            };
            found = true;
            table.common.treat_as_char
                && self
                    .reflowed_inline_control_line(para, index)
                    .and_then(|line| self.lines.get(line))
                    .is_some_and(|line| {
                        i64::from(line.line_height)
                            >= i64::from(table.common.height)
                                + i64::from(table.outer_margin_top)
                                + i64::from(table.outer_margin_bottom)
                    })
        }) && found
    }

    fn inline_control_line_at(&self, index: usize, position: usize) -> Option<usize> {
        self.inline_controls
            .iter()
            .find(|owner| owner.control_index == index)?;
        Some(
            self.lines
                .iter()
                .rposition(|line| line.char_start <= position)
                .unwrap_or(0),
        )
    }

    /// 현재 줄 소속을 셀의 정렬·저장 extent·실제 문단 배치까지 함께 전달한다.
    pub(crate) fn cell_with_frame_geometry(
        composed: &[Self],
        source: &crate::model::table::Cell,
    ) -> Option<crate::model::table::Cell> {
        let mut projected = None;
        for (index, (common, paragraph)) in composed.iter().zip(&source.paragraphs).enumerate() {
            if let Cow::Owned(paragraph) = common.paragraph_with_frame_geometry(paragraph) {
                let cell = projected.get_or_insert_with(|| source.clone());
                cell.paragraphs[index] = paragraph;
            }
        }
        projected
    }
    /// 여러 인라인 표의 같은 줄/다른 줄 소속을 현재 프레임이 발행했는지 본다.
    pub(crate) fn frame_owns_multiple_inline_tables(&self) -> bool {
        self.frame_geometry
            .as_ref()
            .is_some_and(|frame| !frame.stored_partition && frame.inline_table_heights.len() > 1)
    }

    /// 저장 줄과 현재 프레임은 같은 원시 제어문 슬롯 축을 소비한다.
    pub(crate) fn control_line_indices(&self, para: &Paragraph) -> Option<Vec<usize>> {
        if let Some(frame) = self
            .frame_geometry
            .as_ref()
            .filter(|frame| !frame.stored_partition)
        {
            (0..para.controls.len())
                .map(|index| {
                    super::control_slot_line_index_with_starts(
                        para,
                        index,
                        frame.line_segs.iter().map(|segment| segment.text_start),
                    )
                })
                .collect()
        } else if crate::renderer::para_has_composed_object_rows(para)
            && self.lines.len() == para.line_segs.len()
        {
            // 저장 줄 없이 재조판한 개체 전용 문단은 모든 개체의 문자 위치가 0이다.
            // 생성한 줄의 원시 제어 슬롯을 사용해 서로 다른 줄을 구별한다.
            (0..para.controls.len())
                .map(|index| crate::renderer::layout::control_line_seg_index(para, index))
                .collect()
        } else if crate::renderer::para_has_no_stored_line_segs(para) {
            // 합성 줄은 저장 캐시로 수용하지 않는다. 대신 조합기가 이미 발행한
            // 줄의 글자 범위로 개체의 실제 줄 소속을 정해 측정과 전체·부분 배치가 공유한다.
            // [#8995] 조합기의 인라인 개체 목록은 줄 소속을 0 으로만 싣는다
            // (`try_identify_inline_controls`). 그 값을 그대로 쓰면 둘째 줄의 표도 첫 줄
            // 글자 뒤 펜을 받아 쪽 밖으로 밀린다. 개체의 글자 위치가 시작한 마지막 줄이 소유자다.
            let positions = para.control_text_positions();
            (0..para.controls.len())
                .map(|index| {
                    let position = *positions.get(index)?;
                    self.inline_control_line_at(index, position)
                })
                .collect()
        } else {
            crate::renderer::float_placement::stored_control_line_indices(para)
        }
    }

    /// 개체마다의 줄 소속. [`Self::control_line_indices`]가 모든 개체의 소속을 정하면
    /// 그 값을 쓴다. 합성 줄 문단에서 글줄 폭을 차지하지 않는 자리차지 개체 앵커는
    /// 조합기의 인라인 목록에 없으므로, 같은 규칙(글자 위치가 시작한 마지막 줄)으로
    /// 소속을 정한다. 그 앵커 하나 때문에 같은 문단의 인라인 개체가 소속을 잃지 않는다(#10183).
    pub(crate) fn control_line_owners(&self, para: &Paragraph) -> Vec<Option<usize>> {
        if let Some(owners) = self.control_line_indices(para) {
            return owners.into_iter().map(Some).collect();
        }
        let computed = self
            .frame_geometry
            .as_ref()
            .is_none_or(|frame| frame.stored_partition)
            && crate::renderer::para_has_no_stored_line_segs(para);
        let positions = para.control_text_positions();
        para.controls
            .iter()
            .enumerate()
            .map(|(index, control)| {
                if !computed {
                    return None;
                }
                let position = *positions.get(index)?;
                let floating_anchor = match control {
                    crate::model::control::Control::Table(table) => !table.common.treat_as_char,
                    crate::model::control::Control::Picture(picture) => {
                        !picture.common.treat_as_char
                    }
                    crate::model::control::Control::Shape(shape) => !shape.common().treat_as_char,
                    _ => false,
                };
                if floating_anchor {
                    self.lines
                        .iter()
                        .rposition(|line| line.char_start <= position)
                } else {
                    self.inline_control_line_at(index, position)
                }
            })
            .collect()
    }

    /// 원본 표의 식별자는 유지하고 앵커 계산에는 현재 프레임의 본체 높이를 쓴다.
    pub(crate) fn inline_table_height_hu(&self, index: usize) -> Option<u32> {
        self.frame_geometry
            .as_ref()?
            .inline_table_heights
            .iter()
            .find_map(|&(owner, height)| (owner == index).then_some(height))
    }

    /// 실제 프레임 줄의 점유 높이에 포함해 발행한 인라인 표인지 조회한다.
    pub(crate) fn frame_owns_inline_table(&self, index: usize) -> bool {
        self.frame_geometry.as_ref().is_some_and(|frame| {
            !frame.stored_partition
                && frame
                    .inline_table_heights
                    .iter()
                    .any(|&(owner, _)| owner == index)
        })
    }

    /// 원본의 내용·속성을 유지하고 줄 좌표만 실제 재조판 결과로 읽는다.
    /// 좌표가 바뀌지 않은 문단은 복사 없이 원본을 빌린다.
    pub(crate) fn paragraph_with_frame_geometry<'a>(
        &self,
        source: &'a Paragraph,
    ) -> Cow<'a, Paragraph> {
        match self.paragraph_with_frame_geometry_with_storage(source, &crate::storage::Unbounded) {
            Ok(value) => value,
            Err(never) => match never {},
        }
    }
    pub(crate) fn paragraph_with_frame_geometry_with_storage<'a, S: crate::storage::Storage>(
        &self,
        source: &'a Paragraph,
        storage: &S,
    ) -> Result<Cow<'a, Paragraph>, S::Error> {
        Ok({
            match &self.frame_geometry {
                Some(frame) => {
                    let mut paragraph = storage.clone_paragraph(source)?;
                    let lines = crate::storage::try_clone(&frame.line_segs, storage)?;
                    let spaces = crate::storage::try_clone(&frame.space_metrics, storage)?;
                    if frame.stored_partition {
                        paragraph.line_segs = lines;
                        paragraph.layout_space_metrics = spaces;
                        paragraph.source_line_seg_vertical_pos = None;
                    } else {
                        paragraph.replace_line_segs_with_space_metrics(lines, spaces);
                    }
                    for &(index, height) in &frame.inline_table_heights {
                        if let Some(crate::model::control::Control::Table(table)) =
                            paragraph.controls.get_mut(index)
                        {
                            table.common.height = height;
                        }
                    }
                    Cow::Owned(paragraph)
                }
                None => Cow::Borrowed(source),
            }
        })
    }
}
