//! Editable pictures in body and table cell paragraphs.

mod picture_move;

use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeInteractionBounds, NativeTextPosition,
    NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::document_core::queries::object_description::DescribedObjectAddress;
use crate::document_core::queries::page_text::author_description;
use crate::model::{
    control::Control,
    image::Picture,
    shape::{
        CommonObjAttr, HorzAlign, HorzRelTo, ShapeObject, SizeCriterion, TextWrap, VertAlign,
        VertRelTo,
    },
};
use crate::renderer::{
    page_layout::PageLayoutInfo,
    px_to_hwpunit,
    render_tree::{BoundingBox, RenderNode, RenderNodeType},
};
use crate::{DocumentCore, HwpError};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::object_deletion::{can_delete_picture, object_start, selection_after_delete};
use super::{NativeDocumentSession, NativeHostError};

pub const MAX_PICTURE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_PICTURE_SIZE: u32 = 200_000;
const MAX_IMAGE_AXIS: u32 = 16_384;
const MAX_IMAGE_PIXELS: u64 = 32 * 1024 * 1024;
const HWPUNIT_PER_PIXEL: u32 = 75;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativePictureObjectAddress {
    pub section: u32,
    /// Body paragraph containing the picture or its outermost table.
    pub paragraph: u32,
    /// Picture index in the addressed paragraph.
    pub control: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cell_path: Vec<NativeCellPathEntry>,
}

impl NativePictureObjectAddress {
    pub(super) fn retained_bytes(&self) -> usize {
        self.cell_path
            .capacity()
            .saturating_mul(std::mem::size_of::<NativeCellPathEntry>())
    }

    fn resolve<'a>(&self, core: &'a DocumentCore) -> Option<(&'a Picture, bool)> {
        if self.cell_path.len() > NATIVE_CELL_PATH_MAX_DEPTH {
            return None;
        }
        let position = NativeTextPosition {
            section: self.section,
            paragraph: self.paragraph,
            inline_affinity: 0,
            scalar_offset: 0,
            cell_path: self.cell_path.clone(),
        };
        let paragraph = core.native_text_paragraph(&position).ok()?;
        let picture = match paragraph.controls.get(self.control as usize)? {
            Control::Picture(picture) => picture,
            Control::Shape(shape) => match shape.as_ref() {
                ShapeObject::Picture(picture) => picture,
                _ => return None,
            },
            _ => return None,
        };
        let owner_editable =
            self.cell_path.is_empty() || core.native_editable_text_paragraph(&position).is_ok();
        Some((picture, owner_editable))
    }

    fn set_properties(
        &self,
        core: &mut DocumentCore,
        properties: &str,
    ) -> Result<(), NativeHostError> {
        let section = self.section as usize;
        let paragraph = self.paragraph as usize;
        let control = self.control as usize;
        if self.cell_path.is_empty() {
            core.set_picture_properties_native(section, paragraph, control, properties)?;
        } else {
            let path = DocumentCore::format_path_json(&legacy_cell_path(&self.cell_path));
            core.set_cell_picture_properties_by_path_native(
                section, paragraph, &path, control, properties,
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePictureObjectProperties {
    pub width: u32,
    pub height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub treat_as_char: bool,
    pub size_protect: bool,
    pub locked: bool,
    /// Author-written alternative text. Generated type names and file details are left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub placement: NativeObjectPlacement,
}

/// A placement snapshot in HWPUNIT. The signed offsets share the original
/// HWP bit pattern with CommonObjAttr's unsigned storage.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeObjectPlacement {
    pub treat_as_char: bool,
    pub horz_rel_to: HorzRelTo,
    pub horz_align: HorzAlign,
    pub horz_offset: i32,
    pub vert_rel_to: VertRelTo,
    pub vert_align: VertAlign,
    pub vert_offset: i32,
    pub text_wrap: TextWrap,
    pub allow_overlap: bool,
}

impl From<&CommonObjAttr> for NativeObjectPlacement {
    fn from(common: &CommonObjAttr) -> Self {
        Self {
            treat_as_char: common.treat_as_char,
            horz_rel_to: common.horz_rel_to,
            horz_align: common.horz_align,
            horz_offset: common.horizontal_offset as i32,
            vert_rel_to: common.vert_rel_to,
            vert_align: common.vert_align,
            vert_offset: common.vertical_offset as i32,
            text_wrap: common.text_wrap,
            allow_overlap: common.allow_overlap,
        }
    }
}

impl NativeObjectPlacement {
    pub(super) fn changes(
        self,
        common: &CommonObjAttr,
    ) -> Result<serde_json::Map<String, serde_json::Value>, NativeHostError> {
        let current = Self::from(common);
        // The core setters support horizontal inside/outside but only three
        // vertical alignments. Leave other imported values untouched.
        if (self.vert_align != current.vert_align
            && matches!(self.vert_align, VertAlign::Inside | VertAlign::Outside))
            || (self.horz_offset != current.horz_offset
                && self.horz_offset.unsigned_abs() > MAX_PICTURE_SIZE)
            || (self.vert_offset != current.vert_offset
                && self.vert_offset.unsigned_abs() > MAX_PICTURE_SIZE)
        {
            return Err(NativeHostError::InvalidArgument(
                "invalid object placement".into(),
            ));
        }
        let before = json!(current);
        let serde_json::Value::Object(mut fields) = json!(self) else {
            unreachable!()
        };
        fields.retain(|key, value| before.get(key) != Some(value));
        Ok(fields)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePictureObject {
    pub address: NativePictureObjectAddress,
    pub bounds: NativeInteractionBounds,
    pub properties: NativePictureObjectProperties,
    pub can_delete: bool,
    pub can_resize: bool,
    pub can_describe: bool,
}

/// Original embedded file bytes, with no scaling, preview transcoding or recompression.
pub struct NativePictureOriginal {
    pub bytes: Box<[u8]>,
    pub mime_type: &'static str,
    pub extension: &'static str,
}

impl NativeDocumentSession {
    pub fn picture_original(
        &self,
        revision: u64,
        address: &NativePictureObjectAddress,
        limit: usize,
        reserve: impl FnOnce(usize) -> bool,
    ) -> Result<NativePictureOriginal, NativeHostError> {
        use crate::model::bin_data::{content_index, BinDataBytes};

        self.check_revision(revision)?;
        let core = self.document();
        let (picture, _) = address.resolve(core).ok_or_else(|| {
            NativeHostError::InvalidArgument("picture address is outside the document".into())
        })?;
        let contents = &core.document().bin_data_content;
        let resource = content_index(contents, picture.image_attr.bin_data_id)
            .and_then(|index| contents.get(index))
            .ok_or_else(|| {
                NativeHostError::Unsupported("this picture has no embedded original".into())
            })?;
        let size = match &resource.data {
            BinDataBytes::Loaded(bytes) => Some(bytes.len()),
            BinDataBytes::Lazy { resolver, key } => resolver.stable_size_bound(key),
        };
        let budget = size.unwrap_or(limit).min(limit);
        if !reserve(budget) {
            return Err(NativeHostError::LimitExceeded(
                "original image exceeds the buffer budget".into(),
            ));
        }
        let bytes = resource.data.load_limited(budget).ok_or_else(|| {
            NativeHostError::LimitExceeded("original image exceeds the byte limit".into())
        })?;
        if bytes.is_empty() {
            return Err(NativeHostError::Unsupported(
                "this picture has no embedded original".into(),
            ));
        }
        let mime_type = crate::renderer::image_resolver::detect_image_mime_type(&bytes);
        let extension = match mime_type {
            "image/png" => "png",
            "image/jpeg" if resource.extension.eq_ignore_ascii_case("jpeg") => "jpeg",
            "image/jpeg" => "jpg",
            "image/gif" => "gif",
            "image/webp" => "webp",
            "image/bmp" => "bmp",
            "image/tiff" if resource.extension.eq_ignore_ascii_case("tif") => "tif",
            "image/tiff" => "tiff",
            "image/svg+xml" => "svg",
            "image/x-wmf" => "wmf",
            "image/x-emf" => "emf",
            "image/x-pcx" => "pcx",
            "application/postscript" if resource.extension.eq_ignore_ascii_case("ai") => "ai",
            "application/postscript" => "eps",
            _ => "bin",
        };
        Ok(NativePictureOriginal {
            bytes: bytes.into_boxed_slice(),
            mime_type,
            extension,
        })
    }

    pub fn picture_object_at(
        &self,
        revision: u64,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<Option<NativePictureObject>, NativeHostError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(NativeHostError::InvalidArgument(
                "picture hit coordinates must be finite".into(),
            ));
        }
        let point = BoundingBox::new(x, y, 0.0, 0.0);
        self.find_picture_object(revision, page, |_, bounds| bounds.contains(&point))
    }

    pub fn picture_object(
        &self,
        revision: u64,
        page: u32,
        requested: NativePictureObjectAddress,
    ) -> Result<Option<NativePictureObject>, NativeHostError> {
        if requested.cell_path.len() > NATIVE_CELL_PATH_MAX_DEPTH {
            return Err(NativeHostError::InvalidArgument(
                "cell path exceeds depth limit".into(),
            ));
        }
        self.find_picture_object(revision, page, |address, _| address == &requested)
    }

    fn find_picture_object(
        &self,
        revision: u64,
        page: u32,
        matches: impl Fn(&NativePictureObjectAddress, BoundingBox) -> bool,
    ) -> Result<Option<NativePictureObject>, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        if page >= core.page_count() {
            return Err(NativeHostError::InvalidArgument(
                "picture bounds page is outside the document".into(),
            ));
        }
        Ok(core.with_page_tree_cached(page, |tree| Ok(find_picture(core, &tree.root, &matches)))?)
    }
}

pub(super) fn picture_address(node: &RenderNode) -> Option<NativePictureObjectAddress> {
    let (section, paragraph, control, cell) = match &node.node_type {
        RenderNodeType::Image(image)
            if image.fill_mode.is_none()
                && image.header_footer_ref.is_none()
                && (image.cell_index.is_none() || image.cell_context.is_some()) =>
        {
            (
                image.section_index?,
                image.para_index?,
                image.control_index?,
                image.cell_context.as_ref(),
            )
        }
        RenderNodeType::Placeholder(placeholder) => {
            let reference = placeholder
                .control_ref
                .as_ref()
                .filter(|r| r.kind == "picture")?;
            (
                reference.section_index,
                reference.para_index,
                reference.control_index,
                placeholder.cell_context.as_ref(),
            )
        }
        _ => return None,
    };
    let (paragraph, cell_path) = match cell {
        Some(cell) => {
            if cell.in_textbox
                || cell.path.is_empty()
                || cell.path.len() > NATIVE_CELL_PATH_MAX_DEPTH
            {
                return None;
            }
            let path = cell
                .path
                .iter()
                .map(|entry| {
                    Some(NativeCellPathEntry {
                        control: u32::try_from(entry.control_index).ok()?,
                        cell: u32::try_from(entry.cell_index).ok()?,
                        paragraph: u32::try_from(entry.cell_para_index).ok()?,
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            (cell.parent_para_index, path)
        }
        None => (paragraph, Vec::new()),
    };
    Some(NativePictureObjectAddress {
        section: u32::try_from(section).ok()?,
        paragraph: u32::try_from(paragraph).ok()?,
        control: u32::try_from(control).ok()?,
        cell_path,
    })
}

fn find_picture(
    core: &DocumentCore,
    node: &RenderNode,
    matches: &impl Fn(&NativePictureObjectAddress, BoundingBox) -> bool,
) -> Option<NativePictureObject> {
    if node.node_type.is_page_area() || matches!(node.node_type, RenderNodeType::FootnoteArea) {
        return None;
    }
    if let Some(hit) = node
        .children
        .iter()
        .rev()
        .find_map(|child| find_picture(core, child, matches))
    {
        return Some(hit);
    }
    let address = picture_address(node)?;
    let bounds = node.bbox;
    if bounds.width <= 0.0 || bounds.height <= 0.0 || !matches(&address, bounds) {
        return None;
    }
    let (picture, owner_editable) = address.resolve(core)?;
    let can_delete = owner_editable && can_delete_picture(picture);
    Some(NativePictureObject {
        address,
        bounds: NativeInteractionBounds {
            x: bounds.x,
            y: bounds.y,
            width: bounds.width,
            height: bounds.height,
        },
        properties: NativePictureObjectProperties {
            width: picture.common.width,
            height: picture.common.height,
            original_width: picture.shape_attr.original_width,
            original_height: picture.shape_attr.original_height,
            treat_as_char: picture.common.treat_as_char,
            size_protect: picture.common.size_protect,
            locked: !owner_editable || is_locked(picture),
            description: author_description(&picture.common),
            placement: (&picture.common).into(),
        },
        can_delete,
        can_resize: owner_editable && can_resize(picture),
        can_describe: owner_editable && !is_locked(picture),
    })
}

fn is_locked(picture: &Picture) -> bool {
    picture.common.locked || picture.lock
}

fn can_resize(picture: &Picture) -> bool {
    !is_locked(picture)
        && !picture.common.size_protect
        && picture.common.width_criterion == SizeCriterion::Absolute
        && picture.common.height_criterion == SizeCriterion::Absolute
}

impl NativeEditor {
    /// Insert original encoded bytes at a collapsed body caret as one undoable operation.
    pub fn insert_picture(
        &mut self,
        revision: u64,
        bytes: &[u8],
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        let (extension, natural_width, natural_height) = validate_image(bytes)?;
        self.insert_display_object(revision, "insertPicture", |core, section, paragraph| {
            let model = &core.document().sections[section];
            let columns = DocumentCore::find_column_def_for_paragraph(&model.paragraphs, paragraph);
            let layout =
                PageLayoutInfo::from_page_def(&model.section_def.page_def, &columns, core.dpi);
            let content_width = core
                .get_column_area_for_paragraph(section, paragraph)
                .map_or(layout.body_area.width, |(_, _, width)| width);
            let natural_width_hu = f64::from(natural_width * HWPUNIT_PER_PIXEL);
            let natural_height_hu = f64::from(natural_height * HWPUNIT_PER_PIXEL);
            let max_width =
                px_to_hwpunit(content_width, core.dpi).clamp(1, MAX_PICTURE_SIZE as i32);
            let max_height =
                px_to_hwpunit(layout.body_area.height, core.dpi).clamp(1, MAX_PICTURE_SIZE as i32);
            let scale = (f64::from(max_width) / natural_width_hu)
                .min(f64::from(max_height) / natural_height_hu)
                .min(1.0);
            let width = (natural_width_hu * scale).round().max(1.0) as u32;
            let height = (natural_height_hu * scale).round().max(1.0) as u32;
            let inserted = core.insert_picture_native(
                section,
                paragraph,
                0,
                &[],
                bytes,
                width,
                height,
                natural_width,
                natural_height,
                extension,
                "",
                None,
                None,
            )?;
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct InsertedPicture {
                control_idx: usize,
            }
            let result: InsertedPicture = serde_json::from_str(&inserted)
                .map_err(|error| HwpError::RenderError(error.to_string()))?;
            // The core insertion defaults to floating on the paper. Inline ownership
            // places the picture at the selected paragraph in the text flow.
            core.set_picture_properties_native(
                section,
                paragraph,
                result.control_idx,
                r#"{"treatAsChar":true}"#,
            )?;
            Ok(())
        })
    }

    pub(super) fn delete_picture_object(
        &mut self,
        revision: u64,
        address: NativePictureObjectAddress,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let core = self.session().document();
        let (picture, owner_editable) = address.resolve(core).ok_or_else(|| {
            NativeHostError::InvalidArgument("picture address is outside the document".into())
        })?;
        if !owner_editable || !can_delete_picture(picture) {
            return Err(NativeHostError::Unsupported(
                "pictures with a protected owner or protected content cannot be deleted".into(),
            ));
        }

        let position = NativeTextPosition {
            section: address.section,
            paragraph: address.paragraph,
            scalar_offset: 0,
            inline_affinity: 0,
            cell_path: address.cell_path,
        };
        let owner = core.native_editable_text_paragraph(&position)?;
        let control = address.control as usize;
        let direct_picture = matches!(&owner.controls[control], Control::Picture(_));
        let caret = object_start(owner, position, control)?;
        let section = caret.section as usize;
        let paragraph = caret.paragraph as usize;
        let path = legacy_cell_path(&caret.cell_path);

        self.edit_explicit_ranges_transaction(revision, |core| {
            if !path.is_empty() {
                let path = DocumentCore::format_path_json(&path);
                core.delete_cell_picture_control_by_path_native(
                    section, paragraph, &path, control,
                )?;
            } else if direct_picture {
                core.delete_picture_control_native(section, paragraph, control)?;
            } else {
                core.delete_control_native(section, paragraph, control)?;
            }
            selection_after_delete(core, caret)
        })
    }

    pub(super) fn update_picture_object(
        &mut self,
        revision: u64,
        address: NativePictureObjectAddress,
        width: Option<u32>,
        height: Option<u32>,
        placement: Option<NativeObjectPlacement>,
        description: Option<&str>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let (picture, owner_editable) =
            address.resolve(self.session().document()).ok_or_else(|| {
                NativeHostError::InvalidArgument("picture address is outside the document".into())
            })?;
        if !owner_editable {
            return Err(NativeHostError::Unsupported(
                "picture owner is locked".into(),
            ));
        }
        if description.is_some() && is_locked(picture) {
            return Err(NativeHostError::Unsupported(
                "a locked picture cannot be described".into(),
            ));
        }
        let width = width.filter(|v| *v != picture.common.width);
        let height = height.filter(|v| *v != picture.common.height);
        let resizes = width.is_some() || height.is_some();
        if (resizes || (placement.is_none() && description.is_none())) && !can_resize(picture) {
            return Err(NativeHostError::Unsupported(
                "picture resizing requires an unprotected picture with absolute dimensions".into(),
            ));
        }
        if [width, height]
            .into_iter()
            .flatten()
            .any(|v| !(1..=MAX_PICTURE_SIZE).contains(&v))
        {
            return Err(NativeHostError::InvalidArgument(format!(
                "picture dimensions must be 1..={MAX_PICTURE_SIZE} HWPUNIT"
            )));
        }
        let described = description.filter(|text| {
            author_description(&picture.common)
                .as_deref()
                .unwrap_or_default()
                != text.trim()
        });
        if placement.is_some() && is_locked(picture) {
            return Err(NativeHostError::Unsupported("picture is locked".into()));
        }
        let mut fields = placement
            .map(|p| p.changes(&picture.common))
            .transpose()?
            .unwrap_or_default();
        if let Some(w) = width {
            fields.insert("width".into(), w.into());
        }
        if let Some(h) = height {
            fields.insert("height".into(), h.into());
        }
        if fields.is_empty() && described.is_none() {
            return Ok(self.outcome(false, false));
        }
        let selection = self.selection().clone();
        let properties =
            (!fields.is_empty()).then(|| serde_json::Value::Object(fields).to_string());
        self.edit_explicit_ranges_transaction(revision, |core| {
            if let Some(properties) = &properties {
                address.set_properties(core, properties)?;
            }
            if let Some(text) = described {
                let address = DescribedObjectAddress {
                    section: address.section as usize,
                    para: address.paragraph as usize,
                    control: address.control as usize,
                    cell_path: legacy_cell_path(&address.cell_path),
                };
                core.set_object_description_native(&address, text)?;
            }
            Ok(selection)
        })
    }
}

fn validate_image(bytes: &[u8]) -> Result<(&'static str, u32, u32), NativeHostError> {
    if bytes.len() > MAX_PICTURE_BYTES {
        return Err(NativeHostError::LimitExceeded(format!(
            "picture data exceeds {MAX_PICTURE_BYTES} bytes"
        )));
    }
    let invalid_format =
        || NativeHostError::InvalidArgument("picture must be a PNG or JPEG".into());
    let format = image::guess_format(bytes).map_err(|_| invalid_format())?;
    let extension = match format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpg",
        _ => return Err(invalid_format()),
    };
    let invalid_data =
        |_| NativeHostError::InvalidArgument("picture data cannot be decoded".into());
    let reader = ImageReader::with_format(Cursor::new(bytes), format);
    let decoder = reader.into_decoder().map_err(invalid_data)?;
    let (width, height) = decoder.dimensions();
    if width == 0
        || height == 0
        || width > MAX_IMAGE_AXIS
        || height > MAX_IMAGE_AXIS
        || u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS
    {
        return Err(NativeHostError::LimitExceeded(
            "picture pixel dimensions are outside the supported range".into(),
        ));
    }
    DynamicImage::from_decoder(decoder).map_err(invalid_data)?;
    Ok((extension, width, height))
}
