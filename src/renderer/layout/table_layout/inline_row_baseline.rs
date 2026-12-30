//! 칸 안 한 줄에 글자처럼 취급 표와 그림이 나란히 놓일 때 표의 기준선 자리.

use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::table::Table;
use crate::renderer::hwpunit_to_px;

/// 줄에서 가장 큰 그림보다 낮은 표가 기준선에 맞추려고 줄 위끝에서 내려가는 거리(px). `outer_height`는 바깥 여백까지 든 표 높이다.
///
/// 글자처럼 취급 개체는 높이의 같은 비율을 기준선 위에 둔다. 저장 줄의 높이가 그 줄 그림의
/// 높이와 같으면 줄 기준선도 그 그림의 기준선이다(문서 #616 77쪽: 줄 18516 옆의 7192 표는
/// 0.85 × (18516 - 7192) 만큼 내려간다). 줄이 여럿이거나 폭을 넘으면 소속을 정하지 않는다.
pub(super) fn table_drop_beside_picture(
    para: &Paragraph,
    table: &Table,
    outer_height: f64,
    dpi: f64,
) -> f64 {
    let [line] = para.line_segs.as_slice() else {
        return 0.0;
    };
    if !table.common.treat_as_char
        || table.caption.is_some()
        || !para.text.is_empty()
        || para.stored_text_partition_is_dirty()
        || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || line.text_height <= 0
        || line.baseline_distance <= 0
        || line.baseline_distance > line.text_height
    {
        return 0.0;
    }
    let mut tables = 0;
    let mut width = 0i64;
    let mut tallest = 0i64;
    for control in &para.controls {
        match control {
            Control::Table(inline) if inline.common.treat_as_char => {
                tables += 1;
                width += i64::from(inline.common.width)
                    + i64::from(inline.outer_margin_left)
                    + i64::from(inline.outer_margin_right);
            }
            Control::Picture(picture)
                if picture.common.treat_as_char && picture.caption.is_none() =>
            {
                let common = &picture.common;
                width += i64::from(common.width)
                    + i64::from(common.margin.left)
                    + i64::from(common.margin.right);
                tallest = tallest.max(
                    i64::from(common.height)
                        + i64::from(common.margin.top)
                        + i64::from(common.margin.bottom),
                );
            }
            _ => return 0.0,
        }
    }
    if tables != 1
        || width > i64::from(line.segment_width)
        || tallest != i64::from(line.text_height)
    {
        return 0.0;
    }
    let line_height = hwpunit_to_px(line.text_height, dpi);
    hwpunit_to_px(line.baseline_distance, dpi) * (1.0 - outer_height / line_height).max(0.0)
}
