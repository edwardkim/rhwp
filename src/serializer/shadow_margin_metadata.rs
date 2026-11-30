use std::cell::RefCell;

use crate::model::shape::shadow_margin_provenance::Entry;
use crate::model::Padding;
use crate::parser::record::Record;
use crate::storage::Storage;

struct CapturedMargin {
    address: usize,
    logical: Padding,
    record: Option<usize>,
}

type Margins = Vec<CapturedMargin>;

thread_local! {
    static MARGINS: RefCell<Option<Margins>> = const { RefCell::new(None) };
}

/// Capture logical margins only for controls written by the model writer.
/// Raw section pass-through keeps the source section metadata instead.
pub(super) struct Capture(Option<Margins>);

impl Capture {
    pub(super) fn start() -> Self {
        Self(MARGINS.with(|margins| margins.replace(Some(Vec::new()))))
    }

    pub(super) fn entries(&self) -> Vec<Entry> {
        MARGINS.with_borrow_mut(|margins| {
            let Some(values) = margins.take() else {
                return Vec::new();
            };
            values
                .into_iter()
                .filter_map(|value| Some(Entry::new(value.record?, value.logical)))
                .collect()
        })
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        MARGINS.with(|margins| margins.replace(self.0.take()));
    }
}

pub(super) fn record<S: Storage>(
    record: &Record,
    margin: Padding,
    storage: &S,
) -> Result<(), S::Error> {
    MARGINS.with_borrow_mut(|margins| {
        if let Some(margins) = margins {
            // CTRL_DATA can be inserted ahead of a nested control. Resolve the
            // final ordinal once all records have been assembled.
            storage.push(
                margins,
                CapturedMargin {
                    address: record.data.as_ptr() as usize,
                    logical: margin,
                    record: None,
                },
            )?;
        }
        Ok(())
    })
}

pub(super) fn finish_section(records: &[Record]) {
    MARGINS.with_borrow_mut(|margins| {
        let Some(margins) = margins else { return };
        if margins.is_empty() {
            return;
        }
        margins.sort_unstable_by_key(|margin| margin.address);
        for (index, record) in records.iter().enumerate() {
            if let Ok(slot) = margins
                .binary_search_by_key(&(record.data.as_ptr() as usize), |margin| margin.address)
            {
                margins[slot].record = Some(index);
            }
        }
        margins.sort_unstable_by_key(|margin| margin.record);
    });
}
