//! HWP saves logical margins alongside the Hancom-compatible physical fields.
//! The sidecar is tied to the decoded section and identifies controls by record index.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::model::Padding;

pub(crate) const STREAM: &str = "/RhwpShapeShadowMargins";
pub(crate) const MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Entry {
    pub record: usize,
    pub margin: [i16; 4],
}

impl Entry {
    pub fn new(record: usize, margin: Padding) -> Self {
        Self {
            record,
            margin: [margin.left, margin.right, margin.top, margin.bottom],
        }
    }

    pub fn padding(&self) -> Padding {
        let [left, right, top, bottom] = self.margin;
        Padding {
            left,
            right,
            top,
            bottom,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) enum SectionMargins {
    Hancom,
    Explicit(Vec<Entry>),
}

pub(crate) type SectionKey = (usize, [u8; 32]);
pub(crate) type Sections = BTreeMap<SectionKey, SectionMargins>;

#[derive(Deserialize, Serialize)]
struct Envelope {
    version: u8,
    sections: Vec<(SectionKey, SectionMargins)>,
}

pub(crate) fn decode(bytes: &[u8]) -> Sections {
    if bytes.len() > MAX_BYTES {
        return Sections::new();
    }
    match serde_json::from_slice::<Envelope>(bytes) {
        Ok(Envelope {
            version: 1,
            sections,
        }) => sections.into_iter().collect(),
        _ => Sections::new(),
    }
}

pub(crate) fn encode(sections: Sections) -> Result<Option<Vec<u8>>, String> {
    if sections.is_empty() {
        return Ok(None);
    }
    let envelope = Envelope {
        version: 1,
        sections: sections.into_iter().collect(),
    };
    let bytes = serde_json::to_vec(&envelope).map_err(|error| error.to_string())?;
    if bytes.len() > MAX_BYTES {
        return Err("HWP 도형 그림자 여백의 저장 표지가 너무 큽니다.".to_owned());
    }
    Ok(Some(bytes))
}
