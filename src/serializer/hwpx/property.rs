//! HWPX 선택 속성도 본문과 같은 XML 인코더와 저장 공간 한도를 사용한다.

use super::utils::{
    empty_tag_with_storage, end_tag_with_storage, start_tag_attrs_with_storage, text_with_storage,
    xml_error,
};
use super::SerializeError;
use crate::model::hwpx_property::HwpxProperty;
use quick_xml::Writer;
use std::io::Write;

pub(super) fn write<W: Write, S: crate::storage::Storage>(
    w: &mut Writer<W>,
    prop: &HwpxProperty,
    storage: &S,
) -> Result<(), SerializeError>
where
    S::Error: std::fmt::Display,
{
    let attrs: Vec<_> = storage
        .collect(
            prop.attributes
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str())),
        )
        .map_err(xml_error)?;
    if prop.children.is_empty() && prop.value.is_empty() {
        return empty_tag_with_storage(w, prop.tag, &attrs, storage);
    }
    start_tag_attrs_with_storage(w, prop.tag, &attrs, storage)?;
    if !prop.value.is_empty() {
        text_with_storage(w, &prop.value, storage)?;
    }
    for child in &prop.children {
        write(w, child, storage)?;
    }
    end_tag_with_storage(w, prop.tag, storage)
}
