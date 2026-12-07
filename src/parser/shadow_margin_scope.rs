//! The BodyText parser recursively borrows controls from one record buffer.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::model::shape::shadow;
use crate::model::shape::shadow_margin_provenance::{Entry, SectionMargins};
use crate::model::shape::ShapeObject;
use crate::model::Padding;

use super::{record::Record, tags};

#[derive(Default)]
struct State {
    hancom: bool,
    rhwp_writer: bool,
    converted_hancom: bool,
    entries: Vec<Entry>,
    logical_margins: BTreeMap<usize, Padding>,
}

thread_local! {
    static SOURCE: RefCell<State> = RefCell::new(State::default());
}

pub(super) struct Scope(State);

impl Scope {
    pub(super) fn enter(source: Option<SectionMargins>, rhwp_writer: bool) -> Self {
        let mut next = match source {
            Some(SectionMargins::Hancom) => State {
                hancom: true,
                ..State::default()
            },
            Some(SectionMargins::Explicit(entries)) => State {
                entries,
                ..State::default()
            },
            None => State::default(),
        };
        next.rhwp_writer = rhwp_writer;
        Self(SOURCE.with(|source| source.replace(next)))
    }

    pub(super) fn converted_hancom(&self) -> bool {
        SOURCE.with(|source| source.borrow().converted_hancom)
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        SOURCE.with(|source| source.replace(std::mem::take(&mut self.0)));
    }
}

pub(super) fn bind_records(records: &[Record]) {
    SOURCE.with_borrow_mut(|source| {
        for entry in std::mem::take(&mut source.entries) {
            if let Some(record) = records.get(entry.record).filter(|record| {
                record.tag_id == tags::HWPTAG_CTRL_HEADER
                    && record.data.starts_with(&tags::CTRL_GEN_SHAPE.to_le_bytes())
            }) {
                let control = &record.data[4..];
                source
                    .logical_margins
                    .insert(control.as_ptr() as usize, entry.padding());
            }
        }
    });
}

pub(super) fn logical_margin(control: &[u8], shape: &ShapeObject) -> Padding {
    let physical = shape.common().margin;
    SOURCE.with_borrow_mut(|source| {
        if let Some(margin) = source.logical_margins.get(&(control.as_ptr() as usize)) {
            return *margin;
        }
        if source.hancom {
            let logical = shadow::hancom_logical_margin(shape);
            source.converted_hancom |= logical != physical;
            return logical;
        }
        physical
    })
}

pub(super) fn rhwp_writer() -> bool {
    SOURCE.with_borrow(|source| source.rhwp_writer)
}

/// 이전 rhwp는 도형이 차지한 줄을 틀 높이와 일반 여백만으로 저장했다.
/// 저장 줄이 도형만 소유하고 한 칸 안에서 연속할 때 이전 계산과 대조한다.
/// 실제 저장 쪽 경계와 글·다른 개체가 공유하는 줄은 보존한다.
pub(super) fn invalidate_legacy_cell_shape_lines(cell: &mut crate::model::table::Cell) {
    use crate::model::control::Control;
    use crate::renderer::composer::{inline_shape_outsets_hu, shape_caption_for_layout};

    let mut expected_position = 0;
    let mut height_omits_shadow = false;
    for paragraph in &cell.paragraphs {
        let [line] = paragraph.line_segs.as_slice() else {
            return;
        };
        let [Control::Shape(shape)] = paragraph.controls.as_slice() else {
            return;
        };
        let common = shape.common();
        if !common.treat_as_char
            || paragraph.text.chars().any(|c| c != '\u{fffc}')
            || line.text_start != 0
            || line.tag & crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || line.vertical_pos != expected_position
            || shape_caption_for_layout(shape).is_some()
        {
            return;
        }

        let shape_height = shape.flow_height_hu();
        let previous_height = shape_height
            .saturating_add(i32::from(common.margin.top) + i32::from(common.margin.bottom));
        let [_, _, top, bottom] = inline_shape_outsets_hu(shape);
        let occupied_height = shape_height.saturating_add(top + bottom);
        if line.line_height != line.text_height
            || (line.line_height != previous_height && line.line_height != occupied_height)
        {
            return;
        }
        height_omits_shadow |=
            line.line_height == previous_height && occupied_height > previous_height;
        let Some(next_position) = expected_position
            .checked_add(line.line_height)
            .and_then(|end| end.checked_add(line.line_spacing))
        else {
            return;
        };
        expected_position = next_position;
    }
    if height_omits_shadow {
        if let [paragraph] = cell.paragraphs.as_mut_slice() {
            paragraph.line_segs.clear();
        } else {
            // Reflow the whole cell ladder with the resolved paragraph styles.
            // Leaving every source position empty would lose the row's extent.
            for paragraph in &mut cell.paragraphs {
                paragraph.cell_format_vpos_dirty = true;
            }
        }
    }
}
