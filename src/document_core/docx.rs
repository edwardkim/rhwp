//! Export the current editable body as an OPC WordprocessingML package.
mod body;

use super::DocumentCore;
use crate::error::HwpError;
use crate::model::bin_data::content_index;
use crate::serializer::budget_cursor::BudgetCursor;
use crate::storage::Unbounded;
use std::collections::BTreeSet;
use std::io::{self, Seek, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const MAX_BYTES: usize = 32 * 1024 * 1024;
const DECL: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE_RELS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn limit() -> io::Error {
    io::Error::new(
        io::ErrorKind::FileTooLarge,
        "Word 내보내기의 크기 한도를 초과했습니다.",
    )
}

fn unsupported(item: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        format!("Word 내보내기에서 아직 지원하지 않는 항목입니다. {item}"),
    )
}

fn check_cancelled(cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    if cancelled() {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Word 내보내기를 취소했습니다.",
        ));
    }
    Ok(())
}

/// Bound the logical XML before compression, including expansion due to escaping.
#[derive(Default)]
struct Xml(Vec<u8>);

impl Write for Xml {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.len() > MAX_BYTES - self.0.len() {
            return Err(limit());
        }
        let needed = self.0.len() + data.len();
        if needed > self.0.capacity() {
            let capacity = needed
                .max(self.0.capacity().saturating_mul(2))
                .min(MAX_BYTES);
            self.0
                .try_reserve_exact(capacity - self.0.len())
                .map_err(|_| limit())?;
        }
        self.0.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Xml {
    fn markup(&mut self, text: &str) -> io::Result<()> {
        self.write_all(text.as_bytes())
    }

    fn escaped(&mut self, value: &str) -> io::Result<()> {
        let mut start = 0;
        for (at, ch) in value.char_indices() {
            let escaped = match ch {
                '&' => "&amp;",
                '<' => "&lt;",
                '>' => "&gt;",
                '"' => "&quot;",
                '\'' => "&apos;",
                '\u{0}'..='\u{8}'
                | '\u{b}'
                | '\u{c}'
                | '\u{e}'..='\u{1f}'
                | '\u{fffe}'
                | '\u{ffff}' => "\u{fffd}",
                _ => continue,
            };
            self.markup(&value[start..at])?;
            self.markup(escaped)?;
            start = at + ch.len_utf8();
        }
        self.markup(&value[start..])
    }
}

fn zip_part(
    zip: &mut ZipWriter<impl Write + Seek>,
    name: &str,
    bytes: &[u8],
    method: CompressionMethod,
    cancelled: &mut impl FnMut() -> bool,
) -> io::Result<()> {
    check_cancelled(cancelled)?;
    zip.start_file(
        name,
        SimpleFileOptions::default()
            .compression_method(method)
            .last_modified_time(zip::DateTime::default())
            .system(zip::System::Unix),
    )?;
    for chunk in bytes.chunks(64 * 1024) {
        check_cancelled(cancelled)?;
        zip.write_all(chunk)?;
    }
    Ok(())
}

impl DocumentCore {
    /// Produce editable WordprocessingML. A cancelled operation has no result.
    /// The requested package limit and the XML/decompression limits are independent.
    pub fn export_docx(
        &self,
        max_bytes: usize,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Option<Vec<u8>>, HwpError> {
        match self.write_docx(max_bytes.min(MAX_BYTES), &mut cancelled) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(None),
            Err(e)
                if e.kind() == io::ErrorKind::FileTooLarge
                    || e.to_string().contains("SERIALIZE_RESOURCE_LIMIT:") =>
            {
                Err(HwpError::ResourceLimit(
                    "Word 내보내기의 크기 또는 구성 한도를 초과했습니다.".into(),
                ))
            }
            Err(e) => Err(HwpError::RenderError(e.to_string())),
        }
    }

    fn write_docx(
        &self,
        max_bytes: usize,
        cancelled: &mut impl FnMut() -> bool,
    ) -> io::Result<Vec<u8>> {
        check_cancelled(cancelled)?;
        let mut zip = ZipWriter::new(BudgetCursor::new(&Unbounded, max_bytes));
        let mut pictures = BTreeSet::new();
        let document = body::document_xml(self, &mut pictures, cancelled)?;
        zip_part(
            &mut zip,
            "word/document.xml",
            &document.0,
            CompressionMethod::Deflated,
            cancelled,
        )?;
        drop(document);

        let mut types = Xml::default();
        write!(
            types,
            r#"{DECL}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#
        )?;
        let mut relations = Xml::default();
        write!(relations, r#"{DECL}<Relationships xmlns="{RELS}">"#)?;
        let mut media_types = BTreeSet::new();
        let mut remaining_media = max_bytes;
        for id in pictures {
            check_cancelled(cancelled)?;
            let contents = &self.document.bin_data_content;
            let item = content_index(contents, id)
                .and_then(|i| contents.get(i))
                .ok_or_else(|| unsupported("연결 또는 누락된 그림"))?;
            let bytes = item
                .data
                .load_limited_shared(remaining_media)
                .ok_or_else(limit)?;
            remaining_media = remaining_media.checked_sub(bytes.len()).ok_or_else(limit)?;
            let (ext, mime) = match crate::renderer::image_resolver::detect_image_mime_type(&bytes)
            {
                "image/png" => ("png", "image/png"),
                "image/jpeg" => ("jpeg", "image/jpeg"),
                "image/gif" => ("gif", "image/gif"),
                "image/bmp" => ("bmp", "image/bmp"),
                "image/x-emf" => ("emf", "image/x-emf"),
                "image/x-wmf" => ("wmf", "image/x-wmf"),
                _ if bytes.starts_with(b"II\x2a\x00") || bytes.starts_with(b"MM\x00\x2a") => {
                    ("tiff", "image/tiff")
                }
                _ => return Err(unsupported("연결 또는 지원하지 않는 그림 형식")),
            };
            if media_types.insert(ext) {
                write!(
                    types,
                    r#"<Default Extension="{ext}" ContentType="{mime}"/>"#
                )?;
            }
            let target = format!("media/image{id}.{ext}");
            zip_part(
                &mut zip,
                &format!("word/{target}"),
                &bytes,
                CompressionMethod::Stored,
                cancelled,
            )?;
            write!(
                relations,
                r#"<Relationship Id="image{id}" Type="{OFFICE_RELS}/image" Target="{target}"/>"#
            )?;
        }
        types.markup("</Types>")?;
        relations.markup("</Relationships>")?;
        zip_part(
            &mut zip,
            "[Content_Types].xml",
            &types.0,
            CompressionMethod::Deflated,
            cancelled,
        )?;
        if !media_types.is_empty() {
            zip_part(
                &mut zip,
                "word/_rels/document.xml.rels",
                &relations.0,
                CompressionMethod::Deflated,
                cancelled,
            )?;
        }
        let root_rels = format!(
            r#"{DECL}<Relationships xmlns="{RELS}"><Relationship Id="document" Type="{OFFICE_RELS}/officeDocument" Target="word/document.xml"/></Relationships>"#
        );
        zip_part(
            &mut zip,
            "_rels/.rels",
            root_rels.as_bytes(),
            CompressionMethod::Deflated,
            cancelled,
        )?;
        let result = zip.finish()?.into_inner();
        check_cancelled(cancelled)?;
        Ok(result)
    }
}
