//! 아래 바깥 여백이 음수인 글자처럼 취급한 도형이 혼자 채운 줄.
//!
//! 저장 줄 높이는 도형 높이에 음수 여백을 더한 값이라 도형보다 낮다. 한글은 이 줄을 인쇄할 때
//! 도형 높이로 다시 재고 도형을 줄 위끝에 놓으며, 같은 저장 프레임의 뒤 줄도 그만큼 내린다.
//!
//! 근거: 문서 #1141 4쪽 문단 11(도형 2240HU, 아래 여백 -459HU, 저장 줄 1781HU). 한글 2020 인쇄본의
//! 도형 위끝은 줄 위끝과 같고, 뒤 표의 위 괘선은 저장 자리보다 459HU 아래에 있다.

use crate::model::{
    control::Control,
    paragraph::{LineSeg, Paragraph},
};

pub(crate) fn projected_host_with_storage<S: crate::storage::Storage>(
    host: &Paragraph,
    storage: &S,
) -> Result<Option<Paragraph>, S::Error> {
    let [line] = host.line_segs.as_slice() else {
        return Ok(None);
    };
    let [Control::Shape(shape)] = host.controls.as_slice() else {
        return Ok(None);
    };
    let common = shape.common();
    let (Ok(height), margin) = (i32::try_from(common.height), common.margin) else {
        return Ok(None);
    };
    if !host.text.is_empty()
        || host.stored_text_partition_is_dirty()
        || host.cell_format_vpos_dirty
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || !common.treat_as_char
        || shape
            .drawing()
            .is_some_and(|drawing| drawing.caption.is_some())
        || margin.top != 0
        || margin.bottom >= 0
        || line.line_height <= 0
        || line.line_height != height + i32::from(margin.bottom)
    {
        return Ok(None);
    }
    let mut projected = storage.clone_paragraph(host)?;
    if let Some(Control::Shape(shape)) = projected.controls.first_mut() {
        shape.common_mut().margin.bottom = 0;
    }
    let line = &mut projected.line_segs[0];
    line.line_height = height;
    line.text_height = height;
    line.baseline_distance = (f64::from(height) * 0.85).round() as i32;
    projected.source_line_seg_vertical_pos = None;
    Ok(Some(projected))
}
