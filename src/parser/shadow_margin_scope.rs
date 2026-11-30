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

/// 이전 rhwp 저장본의 단일 도형 셀은 일반 여백까지만 저장 줄 높이에 포함했다.
/// 개체가 줄 전체를 소유하고 저장 높이가 그 이전 계산과 일치할 때만 줄을 다시 구성한다.
pub(super) fn discard_legacy_cell_shape_line(cell: &mut crate::model::table::Cell) {
    let [paragraph] = cell.paragraphs.as_mut_slice() else {
        return;
    };
    let [line] = paragraph.line_segs.as_slice() else {
        return;
    };
    let [crate::model::control::Control::Shape(shape)] = paragraph.controls.as_slice() else {
        return;
    };
    let common = shape.common();
    if !common.treat_as_char
        || paragraph.text.chars().any(|c| c != '\u{fffc}')
        || line.text_start != 0
        || line.vertical_pos != 0
        || crate::renderer::composer::shape_caption_for_layout(shape).is_some()
    {
        return;
    }
    let previous_height = shape
        .flow_height_hu()
        .saturating_add(i32::from(common.margin.top) + i32::from(common.margin.bottom));
    let [_, _, top, bottom] = crate::renderer::composer::inline_shape_outsets_hu(shape);
    if line.line_height == previous_height
        && line.text_height == previous_height
        && top + bottom > i32::from(common.margin.top) + i32::from(common.margin.bottom)
    {
        paragraph.line_segs.clear();
    }
}
