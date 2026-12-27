//! 그림·차트·묶음 개체의 설명(대체 텍스트)을 찾고 바꾼다.
//!
//! 화면 낭독기와 태그 PDF는 작성자가 쓴 설명만 읽는다. 여기서는 설명이 빠진 개체를 문서 전체에서
//! 찾고, 표·글상자·머리말·각주 안의 개체도 같은 주소로 고칠 수 있게 한다.

use serde::{Deserialize, Serialize};

use super::page_text::{author_description, author_text};
use crate::document_core::helpers::{get_textbox_at, get_textbox_at_mut};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::bin_data::{content_index, MAX_BIN_DATA_BYTES};
use crate::model::control::Control;
use crate::model::image::Picture;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{CommonObjAttr, ShapeObject};
use crate::renderer::image_resolver as resolver;

/// 설명의 상한(UTF-16 단위). 읽을 때의 바이트 상한 안에 어떤 글도 모두 들어간다.
pub const MAX_OBJECT_DESCRIPTION_CHARS: usize = 4_000;
const MAX_OBJECTS: usize = 4_096;
const MAX_PARAGRAPHS: usize = 100_000;
const MAX_DEPTH: usize = 32;

/// 본문 문단에서 안쪽으로 내려가는 개체 주소.
///
/// `cell_path`의 한 단계는 (컨트롤, 목록, 문단)이다. 목록은 표에서는 셀, 도형에서는 글상자
/// 번호이고 머리말·꼬리말·각주·미주에서는 0이다.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DescribedObjectAddress {
    pub section: usize,
    pub para: usize,
    pub control: usize,
    #[serde(default)]
    pub cell_path: Vec<(usize, usize, usize)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DescribedObjectKind {
    Picture,
    Chart,
    Ole,
    Group,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescribedObject {
    pub address: DescribedObjectAddress,
    pub kind: DescribedObjectKind,
    /// 개체가 딸린 본문 문단이 시작하는 쪽(0부터).
    pub page: u32,
    /// 작성자가 쓴 설명. 프로그램이 채운 종류 이름과 파일 정보는 설명으로 보지 않는다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

fn invalid(message: &str) -> HwpError {
    HwpError::InvalidField(format!("OBJECT_DESCRIPTION_INVALID: {message}"))
}

fn kind(control: &Control) -> Option<DescribedObjectKind> {
    fn has_image(shape: &ShapeObject) -> bool {
        match shape {
            ShapeObject::Picture(_) | ShapeObject::Chart(_) | ShapeObject::Ole(_) => true,
            ShapeObject::Group(group) => group.children.iter().any(has_image),
            _ => false,
        }
    }
    match control {
        Control::Picture(_) => Some(DescribedObjectKind::Picture),
        Control::Shape(shape) => match shape.as_ref() {
            ShapeObject::Picture(_) => Some(DescribedObjectKind::Picture),
            ShapeObject::Chart(_) => Some(DescribedObjectKind::Chart),
            ShapeObject::Ole(_) => Some(DescribedObjectKind::Ole),
            group @ ShapeObject::Group(_) if has_image(group) => Some(DescribedObjectKind::Group),
            _ => None,
        },
        _ => None,
    }
}

fn common(control: &Control) -> Option<&CommonObjAttr> {
    kind(control)?;
    match control {
        Control::Picture(picture) => Some(&picture.common),
        Control::Shape(shape) => Some(shape.common()),
        _ => None,
    }
}

fn paragraphs(control: &Control, list: usize) -> Option<&[Paragraph]> {
    match control {
        Control::Table(table) => Some(&table.cells.get(list)?.paragraphs),
        Control::Shape(shape) => Some(&get_textbox_at(shape, list)?.paragraphs),
        _ if list > 0 => None,
        Control::Header(header) => Some(&header.paragraphs),
        Control::Footer(footer) => Some(&footer.paragraphs),
        Control::Footnote(note) => Some(&note.paragraphs),
        Control::Endnote(note) => Some(&note.paragraphs),
        _ => None,
    }
}

fn paragraphs_mut(control: &mut Control, list: usize) -> Option<&mut Vec<Paragraph>> {
    match control {
        Control::Table(table) => Some(&mut table.cells.get_mut(list)?.paragraphs),
        Control::Shape(shape) => Some(&mut get_textbox_at_mut(shape, list)?.paragraphs),
        _ if list > 0 => None,
        Control::Header(header) => Some(&mut header.paragraphs),
        Control::Footer(footer) => Some(&mut footer.paragraphs),
        Control::Footnote(note) => Some(&mut note.paragraphs),
        Control::Endnote(note) => Some(&mut note.paragraphs),
        _ => None,
    }
}

struct Walk {
    page: u32,
    visited: usize,
    out: Vec<DescribedObject>,
}

impl Walk {
    fn paragraph(
        &mut self,
        paragraph: &Paragraph,
        address: &mut DescribedObjectAddress,
    ) -> Result<(), HwpError> {
        self.visited += 1;
        if self.visited > MAX_PARAGRAPHS || address.cell_path.len() > MAX_DEPTH {
            return Err(invalid("too many paragraphs"));
        }
        for (index, control) in paragraph.controls.iter().enumerate() {
            if let (Some(kind), Some(common)) = (kind(control), common(control)) {
                if self.out.len() == MAX_OBJECTS {
                    return Err(invalid("too many objects"));
                }
                self.out.push(DescribedObject {
                    address: DescribedObjectAddress {
                        control: index,
                        ..address.clone()
                    },
                    kind,
                    page: self.page,
                    description: author_description(common),
                });
            }
            let mut list = 0;
            while let Some(children) = paragraphs(control, list) {
                for (at, child) in children.iter().enumerate() {
                    address.cell_path.push((index, list, at));
                    self.paragraph(child, address)?;
                    address.cell_path.pop();
                }
                list += 1;
            }
        }
        Ok(())
    }
}

impl DocumentCore {
    /// 설명을 읽거나 쓸 수 있는 그림·차트·OLE·그림 묶음을 문서 순서로 나열한다.
    pub fn described_objects_native(&self) -> Result<Vec<DescribedObject>, HwpError> {
        let mut walk = Walk {
            page: 0,
            visited: 0,
            out: Vec::new(),
        };
        for (section, data) in self.document.sections.iter().enumerate() {
            for (para, paragraph) in data.paragraphs.iter().enumerate() {
                if paragraph.controls.is_empty() {
                    continue;
                }
                let first = walk.out.len();
                let mut address = DescribedObjectAddress {
                    section,
                    para,
                    control: 0,
                    cell_path: Vec::new(),
                };
                walk.paragraph(paragraph, &mut address)?;
                if walk.out.len() > first {
                    walk.page = self
                        .find_pages_for_paragraph(section, para)
                        .ok()
                        .and_then(|pages| pages.first().copied())
                        .unwrap_or(walk.page);
                    for object in &mut walk.out[first..] {
                        object.page = walk.page;
                    }
                }
            }
        }
        Ok(walk.out)
    }

    fn described_control(&self, address: &DescribedObjectAddress) -> Option<&Control> {
        let mut paragraph = self
            .document
            .sections
            .get(address.section)?
            .paragraphs
            .get(address.para)?;
        for &(control, list, at) in &address.cell_path {
            paragraph = paragraphs(paragraph.controls.get(control)?, list)?.get(at)?;
        }
        paragraph.controls.get(address.control)
    }

    /// 개체의 설명을 바꾼다. 빈 글은 설명을 지운다. 바뀐 것이 없으면 `false`다.
    ///
    /// 설명은 조판에 쓰이지 않으므로 문서를 다시 배치하지 않는다.
    pub fn set_object_description_native(
        &mut self,
        address: &DescribedObjectAddress,
        text: &str,
    ) -> Result<bool, HwpError> {
        if text.encode_utf16().count() > MAX_OBJECT_DESCRIPTION_CHARS {
            return Err(invalid("description is too long"));
        }
        if text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
        {
            return Err(invalid("description is not text"));
        }
        let text = text.trim();
        if !text.is_empty() && author_text(text).is_none() {
            // `그림입니다.` 같은 글은 읽을 때 자동으로 채운 글과 구별되지 않는다.
            return Err(invalid("description does not describe the object"));
        }
        let current = self
            .described_control(address)
            .and_then(common)
            .ok_or_else(|| invalid("object not found"))?;
        // 프로그램이 채운 설명만 있는 개체를 비워 둔 채 확인해도 원본을 그대로 둔다.
        if current.description == text
            || author_description(current).as_deref().unwrap_or_default() == text
        {
            return Ok(false);
        }
        let missing = || invalid("object not found");
        let section = &mut self.document.sections[address.section];
        let mut paragraph = &mut section.paragraphs[address.para];
        for &(control, list, at) in &address.cell_path {
            let control = paragraph.controls.get_mut(control).ok_or_else(missing)?;
            paragraph = paragraphs_mut(control, list)
                .and_then(|children| children.get_mut(at))
                .ok_or_else(missing)?;
        }
        let common = match paragraph.controls.get_mut(address.control) {
            Some(Control::Picture(picture)) => &mut picture.common,
            Some(Control::Shape(shape)) => shape.common_mut(),
            _ => return Err(missing()),
        };
        common.description = text.to_owned();
        // 원본 스트림을 남기면 저장할 때 바뀐 값이 사라진다.
        section.raw_stream = None;
        Ok(true)
    }

    /// 브라우저가 그릴 수 있는 형식으로 바꾼 그림. 그림이 아니거나 읽을 수 없으면 없다.
    pub fn described_object_preview_native(
        &self,
        address: &DescribedObjectAddress,
    ) -> Option<(&'static str, Vec<u8>)> {
        fn picture(shape: &ShapeObject) -> Option<&Picture> {
            match shape {
                ShapeObject::Picture(picture) => Some(picture),
                ShapeObject::Group(group) => group.children.iter().find_map(picture),
                _ => None,
            }
        }
        let picture = match self.described_control(address)? {
            Control::Picture(picture) => picture,
            Control::Shape(shape) => picture(shape)?,
            _ => return None,
        };
        let contents = &self.document.bin_data_content;
        let index = content_index(contents, picture.image_attr.bin_data_id)?;
        let bytes = contents[index].data.load_limited(MAX_BIN_DATA_BYTES)?;
        match resolver::detect_image_mime_type(&bytes) {
            mime @ ("image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/bmp") => {
                Some((mime, bytes))
            }
            "image/tiff" => Some(("image/png", resolver::tiff_bytes_to_png_bytes(&bytes)?)),
            "image/x-pcx" => Some(("image/png", resolver::pcx_bytes_to_png_bytes(&bytes)?)),
            "image/x-wmf" => Some(("image/svg+xml", resolver::convert_wmf_to_svg(&bytes)?)),
            "application/postscript" => resolver::eps_renderable_bytes(&bytes),
            _ => None,
        }
    }
}
