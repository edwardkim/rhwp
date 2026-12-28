//! Bounded custom/bundled font catalogs, separate from system font priority.

use std::collections::HashMap;
use std::path::PathBuf;

use skia_safe::{Data, FontMgr, FontStyle, Typeface};

use super::font_lookup::supplied_family_names;

use crate::renderer::font_paths::{
    scan_native_custom_font_files, MAX_NATIVE_CUSTOM_FONT_BYTES as MAX_FONT_TOTAL_BYTES,
    MAX_NATIVE_CUSTOM_FONT_FILES as MAX_FONT_FILES,
    MAX_NATIVE_CUSTOM_FONT_FILE_BYTES as MAX_FONT_FILE_BYTES,
};
const MAX_COLLECTION_FACES: u32 = 64;

/// CoreText-backed Skia may reject a valid nonzero TTC index. Repack only that
/// face's SFNT container; table bytes (including outlines, cmap and metrics) stay
/// unchanged except head.checkSumAdjustment, which belongs to the container.
/// The copy cannot exceed the original bounded input, so catalog retained-byte
/// accounting remains an upper bound even for overlapping malicious tables.
fn standalone_collection_face(bytes: &[u8], face_index: u32) -> Option<Vec<u8>> {
    ttf_parser::fonts_in_collection(bytes)?;
    let face = ttf_parser::Face::parse(bytes, face_index).ok()?;
    let records = face.raw_face().table_records;
    let count = records.len();
    let directory_len = 12usize.checked_add(usize::from(count).checked_mul(16)?)?;
    if directory_len > bytes.len() {
        return None;
    }
    let offset_index = 12usize.checked_add(usize::try_from(face_index).ok()?.checked_mul(4)?)?;
    let source_offset = usize::try_from(u32::from_be_bytes(
        bytes
            .get(offset_index..offset_index.checked_add(4)?)?
            .try_into()
            .ok()?,
    ))
    .ok()?;
    let mut output = bytes
        .get(source_offset..source_offset.checked_add(12)?)?
        .to_vec();
    output.resize(directory_len, 0);
    let mut head_offset = None;
    for (index, record) in records.into_iter().enumerate() {
        let start = usize::try_from(record.offset).ok()?;
        let length = usize::try_from(record.length).ok()?;
        let source = bytes.get(start..start.checked_add(length)?)?;
        let offset = output.len();
        let padded_end = offset.checked_add(length)?.checked_add(3)? & !3;
        if padded_end > bytes.len() {
            return None;
        }
        output.extend_from_slice(source);
        output.resize(padded_end, 0);
        if record.tag == ttf_parser::Tag::from_bytes(b"head") {
            if length < 12 {
                return None;
            }
            output[offset + 8..offset + 12].fill(0);
            head_offset = Some(offset);
        }
        let checksum = output[offset..padded_end]
            .chunks_exact(4)
            .fold(0u32, |sum, chunk| {
                sum.wrapping_add(u32::from_be_bytes(chunk.try_into().unwrap()))
            });
        let entry = 12 + index * 16;
        output[entry..entry + 4].copy_from_slice(&record.tag.to_bytes());
        output[entry + 4..entry + 8].copy_from_slice(&checksum.to_be_bytes());
        output[entry + 8..entry + 12].copy_from_slice(&u32::try_from(offset).ok()?.to_be_bytes());
        output[entry + 12..entry + 16].copy_from_slice(&record.length.to_be_bytes());
    }
    let sum = output.chunks_exact(4).fold(0u32, |sum, chunk| {
        sum.wrapping_add(u32::from_be_bytes(chunk.try_into().unwrap()))
    });
    let offset = head_offset?.checked_add(8)?;
    output[offset..offset + 4].copy_from_slice(&0xB1B0_AFBAu32.wrapping_sub(sum).to_be_bytes());
    Some(output)
}

fn copy_font_source(bytes: &[u8]) -> Data {
    crate::diagnostics::perf_counters::record_skia_font_source_copy();
    Data::new_copy(bytes)
}

pub(super) fn typeface_from_data(
    font_mgr: &FontMgr,
    bytes: &[u8],
    face_index: u32,
) -> Option<Typeface> {
    typeface_from_snapshot(font_mgr, &copy_font_source(bytes), face_index)
}

pub(super) fn typeface_from_snapshot(
    font_mgr: &FontMgr,
    source: &Data,
    face_index: u32,
) -> Option<Typeface> {
    font_mgr
        .new_from_data(source.clone(), Some(face_index))
        .or_else(|| {
            let standalone = standalone_collection_face(source.as_bytes(), face_index)?;
            font_mgr.new_from_data(Data::new_copy(&standalone), Some(0))
        })
}

#[derive(Clone, Default)]
pub(super) struct TypefaceCatalog {
    families: HashMap<String, Vec<Typeface>>,
    coverage_companions: HashMap<String, Vec<Typeface>>,
    // name ID 6은 특정 face의 식별자이며 family 별칭으로 등록하지 않는다.
    postscript_faces: HashMap<String, Typeface>,
    // DWrite exposes table copies, and CoreText may repack a TTC as standalone
    // SFNT. Preserve the source kind while the original bytes are available.
    program_orders: HashMap<u32, u8>,
    // CoreText는 같은 메모리 face를 재적재할 때 OS/2와 다른 굵기를 보고할 수 있다.
    // 정적 TrueType 공급 프로그램의 CSS 매칭은 원본 스타일을 보존한다.
    program_styles: HashMap<u32, FontStyle>,
}

impl TypefaceCatalog {
    /// Load only the supplied byte snapshots. Unlike the path-based fallback
    /// loader, every face must parse and construct successfully or the whole
    /// replacement catalog is discarded. No environment paths are consulted.
    pub fn try_from_data(
        font_mgr: &FontMgr,
        sources: &[Vec<u8>],
    ) -> Result<Self, crate::error::HwpError> {
        use crate::error::HwpError;
        let invalid = |message: &str| HwpError::RenderError(message.into());
        if sources.len() > MAX_FONT_FILES {
            return Err(invalid("native font file count exceeds 256"));
        }
        let mut catalog = Self::default();
        let mut total_bytes = 0u64;
        let mut retained_bytes = 0u64;
        for bytes in sources {
            let length = bytes.len() as u64;
            if length == 0 || length > MAX_FONT_FILE_BYTES {
                return Err(invalid("native font size must be in 1..=32 MiB"));
            }
            total_bytes = total_bytes
                .checked_add(length)
                .ok_or_else(|| invalid("native font input byte count overflow"))?;
            if total_bytes > MAX_FONT_TOTAL_BYTES {
                return Err(invalid("native font input bytes exceed 64 MiB"));
            }
            let faces = ttf_parser::fonts_in_collection(bytes).unwrap_or(1);
            if faces == 0 || faces > MAX_COLLECTION_FACES {
                return Err(invalid(
                    "native font collection face count must be in 1..=64",
                ));
            }
            // Keep the existing per-face limit. A host may still require each
            // face to be repacked, even when the source Data is shared.
            let retained = length
                .checked_mul(u64::from(faces))
                .and_then(|bytes| retained_bytes.checked_add(bytes))
                .ok_or_else(|| invalid("native font retained byte count overflow"))?;
            if retained > MAX_FONT_TOTAL_BYTES {
                return Err(invalid("native font retained copies exceed 64 MiB"));
            }
            retained_bytes = retained;
            let mut snapshot = None;
            for face_index in 0..faces {
                ttf_parser::Face::parse(bytes, face_index)
                    .map_err(|_| invalid("native font face could not be parsed"))?;
                let source = snapshot.get_or_insert_with(|| copy_font_source(bytes));
                let face = typeface_from_snapshot(font_mgr, source, face_index)
                    .ok_or_else(|| invalid("native font face could not be constructed by Skia"))?;
                let family = face.family_name().trim().to_lowercase();
                if family.is_empty() {
                    return Err(invalid("native font face has no family name"));
                }
                catalog.insert_face(bytes, face_index, face);
            }
        }
        Ok(catalog)
    }

    /// Load supplied font paths. Files are mapped, not copied: every face of a
    /// collection shares one file-backed `Data`, so the heap copy budget only
    /// covers standalone repacks for hosts that reject a TTC index (#8597).
    /// Files beyond the file count or per-file size bound are reported once.
    pub fn load(font_mgr: &FontMgr, sources: &[PathBuf]) -> Self {
        let scan = scan_native_custom_font_files(sources);
        for skipped in &scan.skipped {
            eprintln!(
                "WARN: Native 글꼴 '{}' 을(를) 싣지 않습니다: {}",
                skipped.path.display(),
                skipped.reason
            );
        }
        let mut catalog = Self::default();
        let mut copied_bytes = 0u64;
        for files in &scan.files {
            let mut source_catalog = Self::default();
            for path in files {
                let Some(data) = Data::from_filename(path) else {
                    continue;
                };
                // The file may have changed after the scan's metadata check.
                if data.is_empty() || data.as_bytes().len() as u64 > MAX_FONT_FILE_BYTES {
                    continue;
                }
                let bytes = data.as_bytes();
                let faces = ttf_parser::fonts_in_collection(bytes)
                    .unwrap_or(1)
                    .min(MAX_COLLECTION_FACES);
                for face_index in 0..faces {
                    if ttf_parser::Face::parse(bytes, face_index).is_err() {
                        continue;
                    }
                    let face = font_mgr
                        .new_from_data(data.clone(), Some(face_index))
                        .or_else(|| {
                            let standalone = standalone_collection_face(bytes, face_index)?;
                            let length = standalone.len() as u64;
                            if copied_bytes.saturating_add(length) > MAX_FONT_TOTAL_BYTES {
                                return None;
                            }
                            let face =
                                font_mgr.new_from_data(Data::new_copy(&standalone), Some(0))?;
                            copied_bytes += length;
                            Some(face)
                        });
                    if let Some(face) = face {
                        source_catalog.insert_face(bytes, face_index, face);
                    }
                }
            }
            // The first path owns style selection. A later path can complement
            // the same style with glyphs absent from the owning family.
            for (family, faces) in source_catalog.families {
                match catalog.families.entry(family) {
                    std::collections::hash_map::Entry::Vacant(entry) => {
                        entry.insert(faces);
                    }
                    std::collections::hash_map::Entry::Occupied(entry) => {
                        catalog
                            .coverage_companions
                            .entry(entry.key().clone())
                            .or_default()
                            .extend(faces);
                    }
                }
            }
            for (name, face) in source_catalog.postscript_faces {
                catalog.postscript_faces.entry(name).or_insert(face);
            }
            for (id, order) in source_catalog.program_orders {
                catalog
                    .program_orders
                    .entry(id)
                    .and_modify(|existing| *existing = (*existing).min(order))
                    .or_insert(order);
            }
            for (id, style) in source_catalog.program_styles {
                catalog.program_styles.entry(id).or_insert(style);
            }
        }
        catalog
    }

    fn insert_face(&mut self, data: &[u8], face_index: u32, face: Typeface) {
        let order = super::font_program::program_order(data, face_index);
        if let Ok(source) = ttf_parser::Face::parse(data, face_index) {
            // CFF·가변 글꼴은 기존 OS 스타일·축 해석을 유지한다. OS/2가 없는
            // 프로그램에도 임의의 Regular 스타일을 만들어 주지 않는다.
            if source.tables().glyf.is_some()
                && !source.is_variable()
                && source.tables().os2.is_some()
            {
                use skia_safe::font_style::Slant;
                let slant = if source.is_oblique() {
                    Slant::Oblique
                } else if source.is_italic() {
                    Slant::Italic
                } else {
                    Slant::Upright
                };
                self.program_styles.insert(
                    face.unique_id(),
                    FontStyle::new(
                        i32::from(source.weight().to_number()).into(),
                        i32::from(source.width().to_number()).into(),
                        slant,
                    ),
                );
            }
        }
        self.program_orders
            .entry(face.unique_id())
            .and_modify(|existing| *existing = (*existing).min(order))
            .or_insert(order);
        if let Some(name) = face.post_script_name() {
            self.postscript_faces.entry(name).or_insert(face.clone());
        }
        for family in supplied_family_names(data, face_index, &face.family_name()) {
            let family = family.trim().to_lowercase();
            if family.is_empty() {
                continue;
            }
            let faces = self.families.entry(family).or_default();
            if !faces
                .iter()
                .any(|existing| existing.unique_id() == face.unique_id())
            {
                faces.push(face.clone());
            }
        }
    }

    /// Link an explicit document family to the supplied family's existing faces.
    /// Cloning Typeface handles shares the retained bytes without reloading them.
    pub fn alias_family(&mut self, requested: &str, supplied: &str) -> bool {
        let requested = requested.trim().to_lowercase();
        if requested.is_empty() {
            return false;
        }
        let Some(faces) = self.families.get(&supplied.trim().to_lowercase()).cloned() else {
            return false;
        };
        if let Some(companions) = self
            .coverage_companions
            .get(&supplied.trim().to_lowercase())
            .cloned()
        {
            self.coverage_companions
                .insert(requested.clone(), companions);
        } else {
            self.coverage_companions.remove(&requested);
        }
        self.families.insert(requested, faces);
        true
    }

    /// Style selection remains with the first path. Faces of its chosen style
    /// from later paths only supply characters the owning family cannot draw.
    pub fn glyph_candidates(
        &self,
        family: &str,
        requested: FontStyle,
    ) -> impl Iterator<Item = (Typeface, bool)> {
        let primary = self.candidates(family, requested);
        let style = |face: &Typeface| {
            self.program_style(face)
                .unwrap_or_else(|| face.font_style())
        };
        let owner_style = primary.first().map(style);
        let companions: Vec<_> = self
            .coverage_companions
            .get(&family.trim().to_lowercase())
            .into_iter()
            .flatten()
            .filter(|face| Some(style(face)) == owner_style)
            .cloned()
            .collect();
        primary
            .into_iter()
            .map(|face| (face, false))
            .chain(companions.into_iter().map(|face| (face, true)))
    }

    pub fn candidates(&self, family: &str, style: FontStyle) -> Vec<Typeface> {
        let mut result = Vec::new();
        for family in family
            .split(',')
            .map(|family| family.trim().trim_matches(['\'', '"']))
        {
            if let Some(faces) = self.families.get(&family.to_lowercase()) {
                let mut faces = faces.clone();
                // Stable sorting keeps the first supplied program on a tie.
                faces.sort_by_key(|face| {
                    (
                        supplied_style_rank(
                            style,
                            self.program_style(face)
                                .unwrap_or_else(|| face.font_style()),
                        ),
                        self.program_order(face),
                    )
                });
                result.extend(faces);
            } else if let Some(face) = self.postscript_faces.get(family) {
                // 명시적 face 요청에는 다른 굵기의 같은 family를 대입하지 않는다.
                result.push(face.clone());
            }
        }
        result
    }

    /// A symbol may be in a different language slot from its surrounding
    /// text. Break ties by family, then supply order, never by hash order.
    pub(super) fn symbol_fallback(&self, suitable: impl Fn(&Typeface) -> bool) -> Option<Typeface> {
        self.families
            .iter()
            .filter_map(|(family, faces)| {
                faces
                    .iter()
                    .find(|face| suitable(face))
                    .map(|face| (family, face))
            })
            .min_by(|(a, _), (b, _)| a.cmp(b))
            .map(|(_, face)| face.clone())
    }

    pub fn program_order(&self, face: &Typeface) -> Option<u8> {
        self.program_orders.get(&face.unique_id()).copied()
    }

    pub fn program_style(&self, face: &Typeface) -> Option<FontStyle> {
        self.program_styles.get(&face.unique_id()).copied()
    }
}

/// CSS/Skia matches width, then slant, then weight (including 400..=500).
/// This is the same ordering as SkFontStyleSet::matchStyleCSS3.
pub(super) fn supplied_style_rank(
    requested: FontStyle,
    actual: FontStyle,
) -> ((i32, i32), usize, (i32, i32)) {
    let rw = *requested.width();
    let cw = *actual.width();
    let width = if rw <= 5 {
        if cw <= rw {
            (0, rw - cw)
        } else {
            (1, cw - rw)
        }
    } else if cw >= rw {
        (0, cw - rw)
    } else {
        (1, rw - cw)
    };
    let slant_order = [[0, 2, 1], [2, 0, 1], [2, 1, 0]];
    let slant = slant_order[requested.slant() as usize][actual.slant() as usize];
    let rw = *requested.weight();
    let cw = *actual.weight();
    let weight = if rw < 400 {
        if cw <= rw {
            (0, rw - cw)
        } else {
            (1, cw - rw)
        }
    } else if rw <= 500 {
        if (rw..=500).contains(&cw) {
            (0, cw - rw)
        } else if cw < rw {
            (1, rw - cw)
        } else {
            (2, cw - 500)
        }
    } else if cw >= rw {
        (0, cw - rw)
    } else {
        (1, rw - cw)
    };
    (width, slant, weight)
}
