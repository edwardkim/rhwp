//! 글이 있는 문단이 가진 자리차지 그림·도형·수식의 띠.
//!
//! 한/글은 개체의 세로 오프셋을 개체 표식이 든 줄의 자리에서 잰다. 첫 줄이면 문단 위 간격
//! 앞의 문단 상단이고, 둘째 줄부터는 앞 줄이 끝난 자리다. 앞 줄이 다른 개체에 밀렸으면 밀린
//! 뒤의 끝을 쓴다. 띠와 겹치는 줄은 띠 아래로 내려간다. 서로 겹침을 허용하지 않는 개체가 같은
//! 자리를 가리키면 뒤 개체가 앞 개체 아래로 내려간다.

use super::{resolve_equation_exclusion, resolve_shape_exclusion, signed_hwpunit, PaperOrigin};
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{CommonObjAttr, HorzAlign, HorzRelTo};
use crate::renderer::layout_frame::FrameExclusion;
use std::ops::Range;

/// 개체의 가로 자리를 재는 단(HWPUNIT). `left`는 용지 왼쪽 끝에서 잰 단의 왼쪽이다.
#[derive(Clone, Copy)]
pub(crate) struct ObjectColumn {
    pub(crate) left: i32,
    pub(crate) width: i32,
}

impl ObjectColumn {
    pub(crate) fn from_px(left: f64, width: f64, dpi: f64) -> Self {
        Self {
            left: crate::renderer::px_to_hwpunit(left, dpi),
            width: crate::renderer::px_to_hwpunit(width, dpi),
        }
    }

    /// 좌우 바깥 여백까지 넣은 개체의 가로 구간. 문단 여백은 넣지 않는다.
    fn lane(self, control: &Control) -> Option<Range<i32>> {
        let common = object_common(control)?;
        let width = match control {
            Control::Picture(picture) => {
                crate::renderer::layout::picture_flow_frame_size_hu(picture).0
            }
            _ => i32::try_from(common.width).unwrap_or(i32::MAX),
        }
        .saturating_add(i32::from(common.margin.left))
        .saturating_add(i32::from(common.margin.right));
        let start = match common.horz_rel_to {
            HorzRelTo::Paper => self.left.saturating_neg(),
            _ => 0,
        };
        let offset = signed_hwpunit(common.horizontal_offset);
        let end = self.width.saturating_sub(start);
        let left = match common.horz_align {
            HorzAlign::Left | HorzAlign::Inside => start.saturating_add(offset),
            HorzAlign::Center => start
                .saturating_add(end.saturating_sub(start).saturating_sub(width) / 2)
                .saturating_add(offset),
            HorzAlign::Right | HorzAlign::Outside => {
                end.saturating_sub(width).saturating_sub(offset)
            }
        };
        Some(left..left.saturating_add(width))
    }
}

/// 한 문단의 자리차지 개체를 글 순서대로 놓은 띠.
pub(crate) struct ObjectStack {
    column: ObjectColumn,
    /// 겹침을 허용하지 않는 개체의 가로 구간과 띠.
    placed: Vec<(Range<i32>, FrameExclusion)>,
}

impl ObjectStack {
    pub(crate) fn new(column: ObjectColumn) -> Self {
        Self {
            column,
            placed: Vec::new(),
        }
    }

    /// 개체의 띠를 앞 개체와 겹치지 않는 가장 위 자리로 내린다. 한쪽이라도 겹침을 허용하거나 가로로
    /// 비켜 있으면 그대로 둔다.
    pub(crate) fn place(&mut self, control: &Control, mut band: FrameExclusion) -> FrameExclusion {
        if object_common(control).is_none_or(|common| common.allow_overlap) {
            return band;
        }
        let Some(lane) = self.column.lane(control) else {
            return band;
        };
        let height = band.vertical.end.saturating_sub(band.vertical.start);
        let top = below_bands(
            band.vertical.start,
            height,
            self.placed
                .iter()
                .filter(|(other, _)| other.start < lane.end && lane.start < other.end)
                .map(|(_, band)| &band.vertical),
        );
        band.vertical = top..top.saturating_add(height);
        self.placed.push((lane, band.clone()));
        band
    }
}

fn object_common(control: &Control) -> Option<&CommonObjAttr> {
    match control {
        Control::Picture(picture) => Some(&picture.common),
        Control::Shape(shape) => Some(shape.common()),
        Control::Equation(equation) => Some(&equation.common),
        Control::Table(table) => Some(&table.common),
        _ => None,
    }
}

/// 자리차지 개체 하나의 띠. 위치는 `anchor_top`과 같은 축의 HWPUNIT이다.
fn object_band(control: &Control, anchor_top: i32) -> Option<FrameExclusion> {
    match control {
        Control::Picture(picture) => super::resolve_picture_exclusion(
            picture,
            0..1,
            0..1,
            anchor_top,
            PaperOrigin::default(),
        ),
        Control::Shape(shape) => {
            resolve_shape_exclusion(shape, 0..1, 0..1, anchor_top, PaperOrigin::default())
        }
        Control::Equation(equation) => resolve_equation_exclusion(equation, 0..1, anchor_top),
        _ => None,
    }
}

/// 띠 배치기가 줄을 낸 자리차지 개체 문단인가.
pub(crate) fn owns_object_band_rows(para: &Paragraph) -> bool {
    para.layout_float_band && !para.line_segs.is_empty() && has_only_object_bands(para)
}

/// 글이 있고 떠 있는 개체가 모두 자리차지 그림·도형·수식인가. 빈 문단의 개체는 개체 흐름이 따로 놓는다.
/// 「어울림」 개체가 섞이면 줄 폭도 함께 바뀌므로 줄 높이만으로 자리를 되짚을 수 없다.
fn has_only_object_bands(para: &Paragraph) -> bool {
    use crate::renderer::composer::control_owns_topbottom_band;
    !para.text.trim().is_empty()
        && para.controls.iter().any(control_owns_topbottom_band)
        && para.controls.iter().all(|control| {
            object_common(control).is_none_or(|common| common.treat_as_char)
                || control_owns_topbottom_band(control)
        })
}

/// 문단 상단에서 잰 개체의 자리(HWPUNIT).
#[derive(Clone)]
struct PlacedObject {
    /// 세로 오프셋을 재는 자리.
    anchor: i32,
    band: Range<i32>,
}

/// 문단 상단에서 잰 줄과 개체의 자리(HWPUNIT).
pub(crate) struct ObjectBandRows {
    row_tops: Vec<i32>,
    /// 줄이 새 쪽 맨 위로 넘어가도 그 줄에 든 개체 때문에 남는 앞 공간.
    row_leads: Vec<i32>,
    /// 개체가 든 줄.
    object_rows: Vec<Option<usize>>,
    /// 자리차지 개체가 아니면 `None`이다.
    objects: Vec<Option<PlacedObject>>,
    /// 마지막 줄 간격까지 넣은 문단의 끝.
    end: i32,
}

impl ObjectBandRows {
    /// 문단의 줄 높이와 개체로 자리를 정한다. 저장된 세로 위치는 읽지 않는다.
    fn resolve(para: &Paragraph, spacing_before_hu: i32, column: ObjectColumn) -> Option<Self> {
        if para.line_segs.is_empty() || !has_only_object_bands(para) {
            return None;
        }
        let rows: Vec<_> = (0..para.controls.len())
            .map(|index| {
                crate::renderer::composer::control_owns_topbottom_band(&para.controls[index])
                    .then(|| crate::renderer::layout::control_line_seg_index(para, index))
                    .flatten()
            })
            .collect();
        let mut objects = vec![None; rows.len()];
        let mut bands: Vec<FrameExclusion> = Vec::new();
        let mut stack = ObjectStack::new(column);
        let mut row_tops = Vec::with_capacity(para.line_segs.len());
        let mut row_leads = Vec::with_capacity(para.line_segs.len());
        let mut previous_end = 0i32;
        for (index, line) in para.line_segs.iter().enumerate() {
            let mut own_count = 0;
            for (control, _) in rows
                .iter()
                .enumerate()
                .filter(|(_, row)| **row == Some(index))
            {
                let band = object_band(&para.controls[control], previous_end)?;
                let origin = band.vertical.start;
                let band = stack.place(&para.controls[control], band);
                // 앞 개체 아래로 내려간 거리는 세로 오프셋을 재는 자리에 넣는다.
                let anchor =
                    previous_end.saturating_add(band.vertical.start.saturating_sub(origin));
                objects[control] = Some(PlacedObject {
                    anchor,
                    band: band.vertical.clone(),
                });
                bands.push(band);
                own_count += 1;
            }
            let start = if index == 0 {
                spacing_before_hu
            } else {
                previous_end
            };
            let top = below_bands(
                start,
                line.line_height,
                bands.iter().map(|band| &band.vertical),
            );
            let own = &bands[bands.len() - own_count..];
            row_leads.push(
                below_bands(
                    start,
                    line.line_height,
                    own.iter().map(|band| &band.vertical),
                )
                .saturating_sub(start),
            );
            row_tops.push(top);
            previous_end = top
                .saturating_add(line.line_height)
                .saturating_add(line.line_spacing);
        }
        Some(Self {
            row_tops,
            row_leads,
            object_rows: rows,
            objects,
            end: previous_end,
        })
    }

    /// 이 띠가 다음 문단의 첫 줄을 미는가. `next_row`는 문단 끝에서 그 줄까지의 간격과 그 줄의
    /// 높이다. 그 줄이 다른 띠를 비켜 내려간 자리보다도 아래에 있는 띠는 다음 문단을 밀지 않는다.
    fn pushes_next(&self, band: &Range<i32>, next_row: Option<(i32, i32)>) -> bool {
        next_row.is_none_or(|(gap, height)| {
            let bands = self.objects.iter().flatten().map(|object| &object.band);
            let next_top = below_bands(self.end.saturating_add(gap), height, bands);
            band.start < next_top.saturating_add(height)
        })
    }

    /// 다음 문단의 첫 줄보다 아래에 있어 그 뒤에 닿는 줄을 밀 띠. 문단의 마지막 줄 끝에서
    /// 잰다(HWPUNIT).
    pub(crate) fn bands_below_next(
        &self,
        next_row: Option<(i32, i32)>,
    ) -> impl Iterator<Item = Range<i32>> + '_ {
        self.objects
            .iter()
            .flatten()
            .filter(move |object| !self.pushes_next(&object.band, next_row))
            .map(|object| {
                object.band.start.saturating_sub(self.end)..object.band.end.saturating_sub(self.end)
            })
    }

    /// 개체가 든 줄과, 그 줄 상단에서 잰 개체의 세로 원점·띠(HWPUNIT), 그 띠가 다음 문단의 첫 줄을
    /// 미는가. `starts_column`은 그 줄에서 쪽이나 단이 새로 시작했는가이다. 그때는 앞 줄이 만든 공간이
    /// 앞 쪽에 남는다. `next_row`는 [`Self::pushes_next`]와 같다.
    pub(crate) fn object_from_own_row(
        &self,
        control_index: usize,
        next_row: Option<(i32, i32)>,
        starts_column: impl FnOnce(usize) -> bool,
    ) -> Option<(usize, i32, Range<i32>, bool)> {
        let PlacedObject { anchor, band } = self.objects.get(control_index)?.clone()?;
        let row = (*self.object_rows.get(control_index)?)?;
        let origin = if row > 0 && starts_column(row) {
            anchor.saturating_add(*self.row_leads.get(row)?)
        } else {
            *self.row_tops.get(row)?
        };
        Some((
            row,
            anchor.saturating_sub(origin),
            band.start.saturating_sub(origin)..band.end.saturating_sub(origin),
            self.pushes_next(&band, next_row),
        ))
    }

    /// 줄마다 앞에 비운 거리(HWPUNIT). 첫 값은 앞 줄까지의 개체가, 둘째 값은 그 줄에 든 개체가 만든
    /// 몫이다. 쪽이 그 줄에서 나뉘면 첫 값은 앞 쪽에 남는다.
    pub(crate) fn gaps<'a>(
        &'a self,
        para: &'a Paragraph,
        spacing_before_hu: i32,
    ) -> impl Iterator<Item = (i32, i32)> + 'a {
        let mut previous_end = spacing_before_hu;
        self.row_tops
            .iter()
            .zip(&self.row_leads)
            .zip(&para.line_segs)
            .map(move |((top, lead), line)| {
                let gap = top.saturating_sub(previous_end);
                previous_end = top
                    .saturating_add(line.line_height)
                    .saturating_add(line.line_spacing);
                (gap.saturating_sub(*lead), *lead)
            })
    }
}

/// 자리차지 개체를 비켜 놓은 문단의 흐름(HWPUNIT). 개체를 비켜 놓기 전의 첫 줄 상단에서 잰다.
pub(crate) struct ObjectHostFlow {
    pub(crate) row_tops: Vec<i32>,
    /// 개체에 밀린 자리까지 넣은 마지막 줄의 끝.
    pub(crate) end: i32,
    /// 그 끝보다 아래까지 이어져 뒤 문단의 줄을 밀 수 있는 띠.
    pub(crate) pending: Option<Range<i32>>,
}

/// 글과 자리차지 개체가 함께 든 문단의 흐름. 그런 문단이 아니면 `None`이다.
pub(crate) fn object_host_flow(
    para: &Paragraph,
    spacing_before_hu: i32,
    column: ObjectColumn,
) -> Option<ObjectHostFlow> {
    let rows = ObjectBandRows::resolve(para, spacing_before_hu, column)?;
    let pending = rows
        .objects
        .iter()
        .flatten()
        .map(|object| object.band.clone())
        .filter(|band| band.end > rows.end)
        .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end))
        .map(|band| {
            band.start.saturating_sub(spacing_before_hu)..band.end.saturating_sub(spacing_before_hu)
        });
    Some(ObjectHostFlow {
        end: rows.end.saturating_sub(spacing_before_hu),
        row_tops: rows
            .row_tops
            .iter()
            .map(|top| top.saturating_sub(spacing_before_hu))
            .collect(),
        pending,
    })
}

impl ObjectHostFlow {
    /// 저장된 줄 사이의 거리가 이 배치와 같은가. 문단 전체가 옮겨진 것은 보지 않는다.
    pub(crate) fn matches_stored_rows(&self, stored: &[LineSeg]) -> bool {
        let (Some(first_top), Some(first_line)) = (self.row_tops.first(), stored.first()) else {
            return false;
        };
        self.row_tops.len() == stored.len()
            && self.row_tops.iter().zip(stored).all(|(top, line)| {
                let own = top.saturating_sub(*first_top);
                let stored = line.vertical_pos.saturating_sub(first_line.vertical_pos);
                own.abs_diff(stored) <= STORED_ROUNDING_HU
            })
    }
}

/// `top`에 놓으려는 줄이 띠와 겹치지 않는 가장 위 자리.
fn below_bands<'a>(
    mut top: i32,
    height: i32,
    bands: impl Iterator<Item = &'a Range<i32>> + Clone,
) -> i32 {
    while let Some(band) = bands
        .clone()
        .find(|band| band.start < top.saturating_add(height) && top < band.end)
    {
        top = band.end;
    }
    top
}

/// 띠 배치기가 줄을 낸 문단에서 줄마다 앞에 비운 거리.
pub(crate) fn own_object_band_rows(
    para: &Paragraph,
    spacing_before_hu: i32,
    column: ObjectColumn,
) -> Option<ObjectBandRows> {
    owns_object_band_rows(para)
        .then(|| ObjectBandRows::resolve(para, spacing_before_hu, column))
        .flatten()
}

/// 띠 배치기가 줄을 낸 문단에서 자기 개체가 첫 줄 앞에 비운 거리(HWPUNIT). 단의 자리를 모르는
/// 편집 경로에서 쓰므로 단 폭은 줄 폭에서 얻는다.
pub(crate) fn own_object_lead(
    para: &Paragraph,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
) -> i32 {
    let Some(line) = para.line_segs.first() else {
        return 0;
    };
    let spacing_before = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .map_or(0.0, |style| style.spacing_before);
    let column = ObjectColumn {
        left: 0,
        width: line.column_start.saturating_add(line.segment_width),
    };
    own_object_band_rows(
        para,
        crate::renderer::px_to_hwpunit(spacing_before, dpi),
        column,
    )
    .and_then(|rows| rows.row_leads.first().copied())
    .unwrap_or(0)
}

/// 문단의 줄이 자기 자리차지 개체를 비켜 놓였으면 그 줄과 개체의 자리.
///
/// 띠 배치기가 낸 줄은 그대로 믿는다. 저장된 줄은 줄마다 세로 위치가 이 규칙과 같고, 문단 상단이 앞 문단
/// 끝이나 쪽 맨 위(0)와 같을 때만 쓴다. `previous_gap_hu`는 앞 문단의 아래 간격이다.
pub(crate) fn object_band_rows(
    paragraphs: &[Paragraph],
    para_index: usize,
    spacing_before_hu: i32,
    previous_gap_hu: i32,
    column: ObjectColumn,
) -> Option<ObjectBandRows> {
    let para = paragraphs.get(para_index)?;
    let rows = ObjectBandRows::resolve(para, spacing_before_hu, column)?;
    if para.layout_float_band {
        return Some(rows);
    }
    let first = para.line_segs.first()?.vertical_pos;
    let origin = first.saturating_sub(*rows.row_tops.first()?);
    let close = |a: i32, b: i32| a.abs_diff(b) <= STORED_ROUNDING_HU;
    let previous_end = para_index
        .checked_sub(1)
        .and_then(|previous| paragraphs[previous].line_segs.last())
        .map(|last| row_end_hu(last).saturating_add(previous_gap_hu));
    let starts_there = close(origin, 0) || previous_end.is_some_and(|end| close(origin, end));
    (starts_there
        && para
            .line_segs
            .iter()
            .zip(&rows.row_tops)
            .all(|(line, top)| close(line.vertical_pos, origin.saturating_add(*top))))
    .then_some(rows)
}

/// 저장 위치의 반올림 차이.
const STORED_ROUNDING_HU: u32 = 4;

/// 앞 문단의 자리차지 개체가 이 문단의 줄 사이에 놓였을 때, 줄마다 그 앞에 비운 거리(HWPUNIT). 첫 줄
/// 앞의 거리는 앞 문단이 가지므로 0이다. 비운 거리가 없으면 `None`이다.
pub(crate) fn row_gaps_below_earlier_object(para: &Paragraph) -> Option<Vec<i32>> {
    let rows = &para.line_segs;
    let first = rows.first()?;
    // 「어울림」 개체 옆의 줄은 폭이 깎인다. 자리차지 개체는 폭을 그대로 두고 줄만 내린다.
    if !para.layout_float_band
        || para
            .controls
            .iter()
            .any(crate::renderer::composer::control_moves_body_rows)
        || rows.iter().any(|row| {
            (row.column_start, row.segment_width) != (first.column_start, first.segment_width)
        })
    {
        return None;
    }
    let gaps: Vec<i32> = std::iter::once(0)
        .chain(rows.windows(2).map(|pair| {
            pair[1]
                .vertical_pos
                .saturating_sub(row_end_hu(&pair[0]))
                .max(0)
        }))
        .collect();
    gaps.iter().any(|gap| *gap > 0).then_some(gaps)
}

/// 문단의 개체가 다음 문단까지 내려와 그 첫 줄을 민 거리(HWPUNIT). 문단 안의 줄을 민 거리는
/// [`ObjectBandRows::gaps`]가 준다.
pub(crate) fn object_band_beyond_paragraph_hu(
    para: &Paragraph,
    next: Option<&Paragraph>,
    next_gap_hu: i32,
) -> i32 {
    let Some(end) = para.line_segs.last().map(row_end_hu) else {
        return 0;
    };
    // 다음 문단도 같은 띠에서 줄을 냈으면 개체 아래로 내려간 거리가 그 첫 줄에 들어 있다.
    next.filter(|next| next.layout_float_band)
        .and_then(|next| next.line_segs.first())
        .map_or(0, |row| {
            row.vertical_pos
                .saturating_sub(end)
                .saturating_sub(next_gap_hu)
                .max(0)
        })
}

fn row_end_hu(row: &crate::model::paragraph::LineSeg) -> i32 {
    row.vertical_pos
        .saturating_add(row.line_height)
        .saturating_add(row.line_spacing)
}
