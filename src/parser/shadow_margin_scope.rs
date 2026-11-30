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
    converted_hancom: bool,
    entries: Vec<Entry>,
    logical_margins: BTreeMap<usize, Padding>,
}

thread_local! {
    static SOURCE: RefCell<State> = RefCell::new(State::default());
}

pub(super) struct Scope(State);

impl Scope {
    pub(super) fn enter(source: Option<SectionMargins>) -> Self {
        let next = match source {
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
