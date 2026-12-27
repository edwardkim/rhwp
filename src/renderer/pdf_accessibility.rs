//! Skia가 쓰지 못하는 접근성 정보를 완성된 PDF 뒤에 증분 갱신으로 붙인다.
//!
//! 이미 내보낸 바이트는 고치지 않는다. 문서 목록과 링크 주석만 새 판으로 다시 쓰고, XMP 메타데이터를
//! 더한다.
use std::io::{self, Write};

mod glyphs;

use super::pdf::DirectPdfExportOptions;
use super::pdf_outline::structure::PdfStructure;
use super::pdf_outline::PdfHeadingTags;
use crate::paint::{LayerNode, LayerNodeKind, PageLayerTree};

const OBJECT: &[u8] = b" 0 obj\n<</Type /";
const OBJECT_END: &[u8] = b">>\nendobj\n";
const XREF: &[u8] = b"endobj\nxref\n0 ";
/// 객체 번호와 ` 0 obj…`, `endobj\nxref…`가 쓰기 경계에 걸려도 놓치지 않을 길이.
const OVERLAP: usize = 32;

struct Object {
    number: usize,
    offset: usize,
    bytes: Vec<u8>,
}

/// 지나가는 PDF에서 다시 쓸 객체만 기억한다.
pub(crate) struct AccessiblePdf<W> {
    output: W,
    active: bool,
    failed: bool,
    written: usize,
    /// 아직 다 살피지 않은 끝부분. `written`에서 끝난다.
    pending: Vec<u8>,
    catalog: Option<Object>,
    links: Vec<Object>,
    /// `xref`부터 파일 끝까지.
    table: Option<Vec<u8>>,
    /// PDF/UA라고 적기 전에 확인할 전체 내용.
    copy: Option<Vec<u8>>,
}

fn find(bytes: &[u8], pattern: &[u8]) -> Option<usize> {
    let first = pattern[0];
    let mut from = 0;
    while let Some(at) = bytes[from..].iter().position(|byte| *byte == first) {
        from += at;
        if bytes[from..].starts_with(pattern) {
            return Some(from);
        }
        from += 1;
    }
    None
}

fn number_after<'a>(bytes: &'a [u8], key: &[u8]) -> Option<(usize, &'a [u8])> {
    let rest = &bytes[find(bytes, key)? + key.len()..];
    let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
    let number = std::str::from_utf8(&rest[..digits]).ok()?.parse().ok()?;
    Some((number, &rest[digits..]))
}

impl<W: Write> AccessiblePdf<W> {
    /// `active`가 아니면 받은 것을 그대로 넘기기만 한다.
    pub(crate) fn new(output: W, active: bool, pdf_ua: bool) -> Self {
        Self {
            output,
            active,
            failed: false,
            written: 0,
            pending: Vec::new(),
            catalog: None,
            links: Vec::new(),
            table: None,
            copy: (active && pdf_ua).then(Vec::new),
        }
    }

    fn scan(&mut self, data: &[u8]) {
        if let Some(table) = &mut self.table {
            table.extend_from_slice(data);
            return;
        }
        self.pending.extend_from_slice(data);
        let base = self.written - self.pending.len();
        let mut from = 0;
        loop {
            let rest = &self.pending[from..];
            let table = find(rest, XREF);
            let object = find(rest, OBJECT).filter(|at| table.is_none_or(|table| *at < table));
            let Some(at) = object else {
                if let Some(at) = table {
                    self.table = Some(rest[at + b"endobj\n".len()..].to_vec());
                    self.pending = Vec::new();
                    return;
                }
                from = from.max(self.pending.len().saturating_sub(OVERLAP));
                break;
            };
            let digits = rest[..at]
                .iter()
                .rev()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            let kind = &rest[at + OBJECT.len()..];
            if kind.len() < b"Catalog\n".len() {
                from += at - digits;
                break;
            }
            let catalog = kind.starts_with(b"Catalog\n");
            if digits == 0 || !(catalog || kind.starts_with(b"Annot\n")) {
                from += at + OBJECT.len();
                continue;
            }
            let start = at - digits;
            let Some(length) = find(kind, OBJECT_END) else {
                from += start;
                break;
            };
            let end = at + OBJECT.len() + length + OBJECT_END.len();
            let number = std::str::from_utf8(&rest[start..at])
                .ok()
                .and_then(|number| number.parse().ok());
            if let Some(number) = number {
                let object = Object {
                    number,
                    offset: base + from + start,
                    bytes: rest[start..end].to_vec(),
                };
                if catalog {
                    self.catalog = Some(object);
                } else {
                    self.links.push(object);
                }
            }
            // 다음 표지가 이 객체의 `endobj`에서 시작할 수 있다.
            from += end - b"endobj\n".len();
        }
        self.pending.drain(..from);
    }

    /// 링크마다 설명을 더하고 메타데이터를 잇는다. `links`는 기록한 순서다.
    pub(crate) fn finish(
        mut self,
        links: &[Option<&str>],
        source_pages: &[u32],
        metadata: impl FnOnce() -> String,
    ) -> Result<(), String> {
        const BROKEN: &str = "PDF에 접근성 정보를 더하지 못했습니다";
        if !self.active {
            return Ok(());
        }
        if self.failed {
            return Err(BROKEN.into());
        }
        let table = self.table.take().ok_or(BROKEN)?;
        let (_, entries) = number_after(&table, b"xref\n0 ").ok_or(BROKEN)?;
        let entries = entries.strip_prefix(b"\n").ok_or(BROKEN)?;
        // 압축하지 않은 내용에 객체처럼 보이는 글이 있어도 실제 위치와 다르면 버린다.
        let real = |object: &Object| {
            entries
                .get(object.number * 20..object.number * 20 + 10)
                .and_then(|offset| std::str::from_utf8(offset).ok()?.parse::<usize>().ok())
                == Some(object.offset)
        };
        let catalog = self.catalog.take().filter(&real).ok_or(BROKEN)?;
        self.links.retain(&real);
        if self.links.len() != links.len() {
            return Err(BROKEN.into());
        }
        if let Some(copy) = self.copy.take() {
            // Skia는 그린 내용이 없으면 구조 트리를 쓰지 않는다.
            if find(&catalog.bytes, b"/StructTreeRoot ").is_none() {
                return Err(refused(&["읽을 내용이 없습니다".into()]));
            }
            let pages = glyphs::unreadable_pages(&copy, entries);
            if !pages.is_empty() {
                let mut known: Vec<_> = pages.into_iter().flatten().collect();
                known.sort_unstable();
                let known: Vec<_> = known
                    .into_iter()
                    .map(|index| page_number(source_pages, index))
                    .collect();
                let place = if known.is_empty() {
                    String::new()
                } else {
                    format!("({})", page_list(&known))
                };
                return Err(refused(&[format!(
                    "글꼴에 없거나 글자로 읽을 수 없는 글리프가 있습니다{place}"
                )]));
            }
        }
        let trailer = &table[find(&table, b"\ntrailer\n").ok_or(BROKEN)?..];
        let (size, _) = number_after(trailer, b"/Size ").ok_or(BROKEN)?;
        let (previous, _) = number_after(trailer, b"\nstartxref\n").ok_or(BROKEN)?;
        let dictionary = &trailer
            [find(trailer, b"<<").ok_or(BROKEN)?..find(trailer, b">>\nstartxref").ok_or(BROKEN)?];

        let mut update = Vec::new();
        let mut changed = Vec::new();
        let start = self.written;
        let mut rewrite = |object: &Object, entry: &[u8]| {
            changed.push((object.number, start + update.len()));
            let body = object.bytes.len() - OBJECT_END.len();
            update.extend_from_slice(&object.bytes[..body]);
            update.extend_from_slice(entry);
            update.extend_from_slice(OBJECT_END);
        };
        for (object, text) in self.links.iter().zip(links) {
            if let Some(text) = text {
                rewrite(
                    object,
                    format!("\n/Contents {}", text_string(text)).as_bytes(),
                );
            }
        }
        let mut new_size = size;
        if find(&catalog.bytes, b"/Metadata ").is_none() {
            rewrite(&catalog, format!("\n/Metadata {size} 0 R").as_bytes());
            let xmp = metadata();
            changed.push((size, start + update.len()));
            // 메타데이터를 읽는 도구가 찾을 수 있게 압축하지 않는다.
            update.extend_from_slice(
                format!(
                    "{size} 0 obj\n<</Type /Metadata\n/Subtype /XML\n/Length {}>> stream\n{xmp}\nendstream\nendobj\n",
                    xmp.len()
                )
                .as_bytes(),
            );
            new_size += 1;
        }
        if changed.is_empty() {
            return Ok(());
        }
        changed.sort_unstable();
        let xref = start + update.len();
        update.extend_from_slice(b"xref\n");
        for (number, offset) in changed {
            update.extend_from_slice(format!("{number} 1\n{offset:010} 00000 n \n").as_bytes());
        }
        // `/Size`는 Skia가 항상 첫 항목으로 쓴다.
        let old = format!("/Size {size}");
        let rest = &dictionary[find(dictionary, old.as_bytes()).ok_or(BROKEN)? + old.len()..];
        update
            .extend_from_slice(format!("trailer\n<</Size {new_size}\n/Prev {previous}").as_bytes());
        update.extend_from_slice(rest);
        update.extend_from_slice(format!(">>\nstartxref\n{xref}\n%%EOF\n").as_bytes());
        self.output
            .write_all(&update)
            .map_err(|error| format!("{BROKEN}: {error}"))
    }
}

impl<W: Write> Write for AccessiblePdf<W> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let count = self
            .output
            .write(data)
            .inspect_err(|_| self.failed = true)?;
        self.written += count;
        if let Some(copy) = &mut self.copy {
            copy.extend_from_slice(&data[..count]);
        }
        if self.active {
            self.scan(&data[..count]);
        }
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.output.flush()
    }
}

/// PDF 글자열. 어느 글자든 담도록 UTF-16으로 쓴다.
fn text_string(text: &str) -> String {
    use std::fmt::Write;
    let mut out = String::from("<FEFF");
    for unit in text.encode_utf16() {
        let _ = write!(out, "{unit:04X}");
    }
    out.push('>');
    out
}

fn xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\t' | '\n' | '\r' => out.push(' '),
            c if c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}') => {}
            c => out.push(c),
        }
    }
    out
}

fn filled(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}

pub(crate) fn title<'a>(
    options: &'a DirectPdfExportOptions,
    structure: Option<&'a PdfStructure>,
) -> Option<&'a str> {
    filled(options.title.as_deref())
        .or_else(|| filled(structure.and_then(|structure| structure.title.as_deref())))
}

pub(crate) fn language<'a>(
    options: &'a DirectPdfExportOptions,
    structure: Option<&'a PdfStructure>,
) -> Option<&'a str> {
    filled(options.language.as_deref()).or_else(|| structure?.language)
}

/// 문서 정보 사전과 같은 값을 담은 XMP.
pub(crate) fn metadata(
    options: &DirectPdfExportOptions,
    title: Option<&str>,
    creator: &str,
    producer: &str,
) -> String {
    let mut fields = String::new();
    let mut add = |field: String| {
        fields.push_str(&field);
        fields.push('\n');
    };
    let alternative = |name: &str, text: &str| {
        let text = xml(text);
        format!("<dc:{name}><rdf:Alt><rdf:li xml:lang=\"x-default\">{text}</rdf:li></rdf:Alt></dc:{name}>")
    };
    if let Some(title) = title {
        add(alternative("title", title));
    }
    if let Some(author) = filled(options.author.as_deref()) {
        let author = xml(author);
        add(format!(
            "<dc:creator><rdf:Seq><rdf:li>{author}</rdf:li></rdf:Seq></dc:creator>"
        ));
    }
    if let Some(subject) = filled(options.subject.as_deref()) {
        add(alternative("description", subject));
    }
    if let Some(keywords) = filled(options.keywords.as_deref()) {
        add(format!("<pdf:Keywords>{}</pdf:Keywords>", xml(keywords)));
    }
    add(format!("<pdf:Producer>{}</pdf:Producer>", xml(producer)));
    add(format!(
        "<xmp:CreatorTool>{}</xmp:CreatorTool>",
        xml(creator)
    ));
    for (name, date) in [
        ("CreateDate", options.created_at),
        ("ModifyDate", options.modified_at),
    ] {
        if let Some(date) = date {
            let date = date.format("%Y-%m-%dT%H:%M:%S+00:00");
            add(format!("<xmp:{name}>{date}</xmp:{name}>"));
        }
    }
    if options.pdf_ua {
        add("<pdfuaid:part>1</pdfuaid:part>".into());
    }
    format!(
        "<?xpacket begin=\"\u{FEFF}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n\
         <x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n\
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n\
         <rdf:Description rdf:about=\"\"\n\
         \x20xmlns:dc=\"http://purl.org/dc/elements/1.1/\"\n\
         \x20xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\"\n\
         \x20xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\"\n\
         \x20xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\">\n\
         {fields}</rdf:Description>\n</rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>"
    )
}

/// PDF/UA-1이라고 표시할 수 없는 이유. 사람이 판단할 읽기 순서와 설명의 질은 다루지 않는다.
pub(crate) fn obstacles(
    options: &DirectPdfExportOptions,
    structure: Option<&PdfStructure>,
    tags: &[PdfHeadingTags],
    trees: &[impl std::borrow::Borrow<PageLayerTree>],
    source_pages: &[u32],
) -> Vec<String> {
    let mut found = Vec::new();
    if options.pdf_a_metadata {
        found.push("PDF/A 메타데이터와 함께 쓸 수 없습니다".into());
    }
    let Some(structure) = structure else {
        found.push("문서 구조 없이 쪽만 받은 출력에는 쓸 수 없습니다".into());
        return found;
    };
    if title(options, Some(structure)).is_none() {
        found.push("문서 제목이 없습니다".into());
    }
    if language(options, Some(structure)).is_none() {
        found.push("문서 언어를 알 수 없습니다".into());
    }
    let omissions = &structure.omissions;
    if omissions.undescribed > 0 {
        found.push(format!(
            "설명이 없는 그림·수식 등이 {}개 있습니다({})",
            omissions.undescribed,
            page_list(&omissions.undescribed_pages)
        ));
    }
    let unmarked: Vec<u32> = trees
        .iter()
        .zip(tags)
        .enumerate()
        .filter(|(_, (tree, tags))| has_unmarked(&(*tree).borrow().root, tags))
        .map(|(index, _)| page_number(source_pages, index))
        .filter(|page| !omissions.undescribed_pages.contains(page))
        .collect();
    if !unmarked.is_empty() {
        found.push(format!(
            "읽기 순서를 정하지 못한 내용이 있습니다({})",
            page_list(&unmarked)
        ));
    } else if omissions.limited_pages > 0 {
        found.push(format!(
            "내용이 너무 많아 끝까지 읽지 못한 쪽이 {}개 있습니다",
            omissions.limited_pages
        ));
    }
    found
}

pub(crate) fn refused(reasons: &[String]) -> String {
    format!("PDF/UA로 내보낼 수 없습니다: {}", reasons.join("; "))
}

/// 사람이 읽는 원본 쪽 번호.
fn page_number(source_pages: &[u32], index: usize) -> u32 {
    let page = source_pages.get(index).copied().unwrap_or(index as u32);
    page.saturating_add(1)
}

fn page_list(pages: &[u32]) -> String {
    const SHOWN: usize = 10;
    let list: Vec<_> = pages.iter().take(SHOWN).map(u32::to_string).collect();
    let more = if pages.len() > SHOWN { " 등" } else { "" };
    format!("{}쪽{more}", list.join(", "))
}

fn has_unmarked(node: &LayerNode, tags: &PdfHeadingTags) -> bool {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            children.iter().any(|child| has_unmarked(child, tags))
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            has_unmarked(child, tags)
        }
        LayerNodeKind::Leaf { ops } => ops.iter().any(|op| tags.node_id(node, op) == 0),
    }
}
