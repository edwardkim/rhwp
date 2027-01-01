//! Shared logical work for copies of audited model records, without JSON/IR output.
//! Inline values are deliberately overcounted. Capacity, allocator nodes and RSS
//! are separate limits. Callers account serde-skipped owned data and audit custom
//! serializers that could allocate before invoking this visitor.
use serde::{ser, Serialize};
use std::fmt;

#[derive(Debug)]
pub(crate) struct BudgetError(&'static str);
impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for BudgetError {}
impl ser::Error for BudgetError {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self("unsupported serialization in budget")
    }
}

struct Meter {
    bytes: usize,
    limit: usize,
    depth: usize,
}
impl Meter {
    fn add(&mut self, n: usize) -> Result<(), BudgetError> {
        self.bytes = self
            .bytes
            .checked_add(n)
            .ok_or(BudgetError("structure size overflow"))?;
        if self.bytes > self.limit {
            return Err(BudgetError("structure byte budget exceeded"));
        }
        Ok(())
    }
    fn value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), BudgetError> {
        // Also covers recursive extension payloads outside the paragraph tree.
        if self.depth >= 512 {
            return Err(BudgetError("budget traversal depth exceeded"));
        }
        self.add(std::mem::size_of_val(value))?;
        self.depth += 1;
        let result = value.serialize(&mut *self);
        self.depth -= 1;
        result
    }
}

pub(crate) fn measure<T: Serialize + ?Sized>(
    value: &T,
    limit: usize,
    skipped: usize,
) -> Result<usize, BudgetError> {
    let mut meter = Meter {
        bytes: 0,
        limit,
        depth: 0,
    };
    meter.add(skipped)?;
    meter.value(value)?;
    Ok(meter.bytes)
}

struct Compound<'a> {
    meter: &'a mut Meter,
}

macro_rules! scalar {
    ($($name:ident($ty:ty)),* $(,)?) => {$(
        fn $name(self, _: $ty) -> Result<(), BudgetError> { Ok(()) }
    )*};
}
impl<'a> ser::Serializer for &'a mut Meter {
    type Ok = ();
    type Error = BudgetError;
    type SerializeSeq = Compound<'a>;
    type SerializeTuple = Compound<'a>;
    type SerializeTupleStruct = Compound<'a>;
    type SerializeTupleVariant = Compound<'a>;
    type SerializeMap = Compound<'a>;
    type SerializeStruct = Compound<'a>;
    type SerializeStructVariant = Compound<'a>;
    scalar!(
        serialize_bool(bool),
        serialize_i8(i8),
        serialize_i16(i16),
        serialize_i32(i32),
        serialize_i64(i64),
        serialize_i128(i128),
        serialize_u8(u8),
        serialize_u16(u16),
        serialize_u32(u32),
        serialize_u64(u64),
        serialize_u128(u128),
        serialize_f32(f32),
        serialize_f64(f64),
        serialize_char(char)
    );
    fn serialize_str(self, v: &str) -> Result<(), BudgetError> {
        self.add(v.len())
    }
    fn serialize_bytes(self, v: &[u8]) -> Result<(), BudgetError> {
        self.add(v.len())
    }
    fn serialize_none(self) -> Result<(), BudgetError> {
        Ok(())
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), BudgetError> {
        self.value(v)
    }
    fn serialize_unit(self) -> Result<(), BudgetError> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), BudgetError> {
        Ok(())
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
    ) -> Result<(), BudgetError> {
        Ok(())
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<(), BudgetError> {
        self.value(v)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        v: &T,
    ) -> Result<(), BudgetError> {
        self.value(v)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Compound<'a>, BudgetError> {
        Ok(Compound { meter: self })
    }
    fn serialize_tuple(self, _: usize) -> Result<Compound<'a>, BudgetError> {
        Ok(Compound { meter: self })
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Compound<'a>, BudgetError> {
        Ok(Compound { meter: self })
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Compound<'a>, BudgetError> {
        Ok(Compound { meter: self })
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Compound<'a>, BudgetError> {
        self.add(
            len.unwrap_or(0)
                .checked_mul(64)
                .ok_or(BudgetError("map size overflow"))?,
        )?;
        Ok(Compound { meter: self })
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Compound<'a>, BudgetError> {
        Ok(Compound { meter: self })
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Compound<'a>, BudgetError> {
        Ok(Compound { meter: self })
    }

    fn collect_str<T: fmt::Display + ?Sized>(self, value: &T) -> Result<(), BudgetError> {
        // serde's default formats a complete String first. Count streaming
        // writes instead so the preflight cannot create that unbounded copy.
        struct Counter<'a> {
            meter: &'a mut Meter,
            failure: Option<BudgetError>,
        }
        impl fmt::Write for Counter<'_> {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                if self.failure.is_some() {
                    return Err(fmt::Error);
                }
                self.meter.add(text.len()).map_err(|error| {
                    self.failure = Some(error);
                    fmt::Error
                })
            }
        }
        let mut counter = Counter {
            meter: self,
            failure: None,
        };
        let result = fmt::write(&mut counter, format_args!("{value}"));
        match counter.failure {
            Some(error) => Err(error),
            None => result.map_err(|_| BudgetError("unsupported serialization in budget")),
        }
    }
}

macro_rules! sequence {
    ($trait:ident, $element:ident) => {
        impl ser::$trait for Compound<'_> {
            type Ok = ();
            type Error = BudgetError;
            fn $element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), BudgetError> {
                self.meter.value(v)
            }
            fn end(self) -> Result<(), BudgetError> {
                Ok(())
            }
        }
    };
}
sequence!(SerializeSeq, serialize_element);
sequence!(SerializeTuple, serialize_element);
sequence!(SerializeTupleStruct, serialize_field);
sequence!(SerializeTupleVariant, serialize_field);
impl ser::SerializeMap for Compound<'_> {
    type Ok = ();
    type Error = BudgetError;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), BudgetError> {
        self.meter.value(v)
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), BudgetError> {
        self.meter.value(v)
    }
    fn end(self) -> Result<(), BudgetError> {
        Ok(())
    }
}
macro_rules! structure {
    ($trait:ident) => {
        impl ser::$trait for Compound<'_> {
            type Ok = ();
            type Error = BudgetError;
            fn serialize_field<T: Serialize + ?Sized>(
                &mut self,
                _: &'static str,
                v: &T,
            ) -> Result<(), BudgetError> {
                self.meter.value(v)
            }
            fn end(self) -> Result<(), BudgetError> {
                Ok(())
            }
        }
    };
}
structure!(SerializeStruct);
structure!(SerializeStructVariant);

// Native history charges the payload copied by the editor. Shared resolvers and
// their source archives stay outside the charge. Never materialize a lazy image
// or serialize a complete document to count its bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn document_retained_bytes(
    document: &crate::model::document::Document,
) -> Result<usize, BudgetError> {
    use crate::model::bin_data::BinDataBytes;
    use crate::model::document::{DocInfo, Document, Section};
    let Document {
        header,
        doc_properties,
        doc_info,
        sections,
        preview,
        bin_data_content,
        extra_streams,
        hwpx_aux_entries,
        is_hwp3_variant: _,
        is_hwpx_variant: _,
        provenance: _,
        memo_parents,
    } = document;
    let mut meter = Meter {
        bytes: std::mem::size_of_val(document),
        limit: usize::MAX,
        depth: 0,
    };
    meter.value(&(doc_properties, memo_parents))?;
    meter.add(header.raw_data.as_ref().map_or(0, Vec::len))?;
    for entry in extra_streams.iter().chain(hwpx_aux_entries) {
        meter.add(std::mem::size_of_val(entry))?;
        meter.add(entry.0.len())?;
        meter.add(entry.1.len())?;
    }
    let DocInfo {
        bin_data_list,
        font_faces,
        border_fills,
        char_shapes,
        tab_defs,
        numberings,
        bullets,
        para_shapes,
        styles,
        extra_records,
        print_method: _,
        raw_stream,
        bullet_count: _,
        memo_shape_count: _,
        track_change_count: _,
        track_change_author_count: _,
        source_viewtext_sections,
        memo_properties_xml,
        distribute_doc_data_removed: _,
        raw_stream_dirty: _,
        hwpx_head_tail,
        hwpml_version,
        raw_provenance,
    } = doc_info;
    meter.value(&(
        bin_data_list,
        font_faces,
        border_fills,
        char_shapes,
        tab_defs,
        numberings,
        bullets,
        para_shapes,
        styles,
        extra_records,
        source_viewtext_sections,
        memo_properties_xml,
        hwpx_head_tail,
        hwpml_version,
    ))?;
    meter.add(raw_stream.as_ref().map_or(0, Vec::len))?;
    if let Some(seal) = raw_provenance {
        let crate::model::raw_provenance::DocInfoRecordSeals {
            props: _,
            bin_data,
            fonts,
            border_fills,
            char_shapes,
            tab_defs,
            numberings,
            bullets,
            para_shapes,
            styles,
        } = &seal.record_seals;
        meter.value(&(
            bin_data,
            fonts,
            border_fills,
            char_shapes,
            tab_defs,
            numberings,
            bullets,
            para_shapes,
            styles,
        ))?;
    }
    for Section {
        section_def,
        paragraphs,
        trailing_lists,
        raw_stream,
        raw_provenance: _,
    } in sections
    {
        meter.add(std::mem::size_of::<Section>())?;
        meter.add(raw_stream.as_ref().map_or(0, Vec::len))?;
        meter.value(&(section_def, paragraphs, trailing_lists))?;
        meter.runtime_payloads(paragraphs)?;
        for master in &section_def.master_pages {
            meter.runtime_payloads(&master.paragraphs)?;
        }
    }
    if let Some(preview) = preview {
        meter.add(preview.text.as_ref().map_or(0, String::len))?;
        if let Some(image) = &preview.image {
            meter.add(image.data.len())?;
        }
    }
    for content in bin_data_content {
        meter.add(std::mem::size_of_val(content))?;
        meter.add(content.extension.len())?;
        match &content.data {
            BinDataBytes::Loaded(bytes) => meter.add(bytes.len())?,
            BinDataBytes::Lazy { key, .. } => meter.add(key.len())?,
        }
    }
    Ok(meter.bytes)
}

/// Serde deliberately omits these current-layout/provenance payloads. Keep
/// their accounting next to the shared record meter, not in each consumer.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn paragraph_runtime_bytes(
    paragraphs: &[crate::model::paragraph::Paragraph],
    limit: usize,
) -> Result<usize, BudgetError> {
    let mut meter = Meter {
        bytes: 0,
        limit,
        depth: 0,
    };
    meter.runtime_payloads(paragraphs)?;
    Ok(meter.bytes)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn paragraph_retained_bytes(
    paragraph: &crate::model::paragraph::Paragraph,
) -> Result<usize, BudgetError> {
    let mut meter = Meter {
        bytes: 0,
        limit: usize::MAX,
        depth: 0,
    };
    meter.value(paragraph)?;
    if paragraph.controls.is_empty() {
        meter.runtime_paragraph(paragraph)?;
    } else {
        meter.runtime_payloads(std::slice::from_ref(paragraph))?;
    }
    Ok(meter.bytes)
}

#[cfg(not(target_arch = "wasm32"))]
impl Meter {
    fn runtime_paragraph(
        &mut self,
        p: &crate::model::paragraph::Paragraph,
    ) -> Result<(), BudgetError> {
        self.add(std::mem::size_of_val(p.literal_figure_spaces.as_slice()))?;
        self.add(std::mem::size_of_val(p.unpaired_surrogates.as_slice()))?;
        if let Some(offsets) = &p.nb_space_control_indices {
            self.add(std::mem::size_of_val(offsets.as_slice()))?;
        }
        self.add(std::mem::size_of_val(
            p.hwp3_saved_space_corrections.as_slice(),
        ))?;
        self.add(std::mem::size_of_val(p.layout_space_metrics.as_slice()))?;
        if let Some(line) = p.source_terminal_inline_shape_line.as_deref() {
            self.add(std::mem::size_of_val(line))?;
        }
        self.value(&p.layout_field_values)?;
        if let Some(positions) = &p.source_line_seg_vertical_pos {
            self.add(std::mem::size_of_val(positions.as_slice()))?;
        }
        if let crate::model::paragraph::NumberingMarker::Text(text, _) = &p.numbering_marker {
            self.add(text.len())?;
        }
        Ok(())
    }

    /// The regular serde walk intentionally skips the following layout and
    /// source payloads. Use the identity traversal for nested tables and shapes.
    fn runtime_payloads(
        &mut self,
        paragraphs: &[crate::model::paragraph::Paragraph],
    ) -> Result<(), BudgetError> {
        use crate::model::control::Control;
        use crate::model::identity::walk::{walk_ref, RefNode};
        let mut result = Ok(());
        let Ok(()) = walk_ref(paragraphs, &crate::storage::Unbounded, |node| {
            if result.is_ok() {
                result = match node {
                    RefNode::Paragraph(para) => self.runtime_paragraph(para),
                    RefNode::Shape(shape) => {
                        self.runtime_object(shape.common(), shape.shape_attr().ctrl_data.as_deref())
                    }
                    RefNode::Control(Control::Picture(pic)) => {
                        self.runtime_object(&pic.common, pic.shape_attr.ctrl_data.as_deref())
                    }
                    RefNode::Control(Control::Table(table)) => {
                        self.runtime_object(&table.common, None)
                    }
                    RefNode::Control(Control::Equation(eq)) => {
                        self.runtime_object(&eq.common, None)
                    }
                    RefNode::Control(Control::Form(form)) => {
                        self.runtime_object(&form.common, None)
                    }
                    _ => Ok(()),
                };
            }
            Ok(())
        });
        result
    }

    fn runtime_object(
        &mut self,
        common: &crate::model::shape::CommonObjAttr,
        component: Option<&[u8]>,
    ) -> Result<(), BudgetError> {
        self.add(
            common
                .hwp5_header_ctrl_data
                .as_deref()
                .map_or(0, <[u8]>::len),
        )?;
        self.add(component.map_or(0, <[u8]>::len))
    }
}
