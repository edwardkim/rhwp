//! A section watermark is a native behind-text drawing on its master page.

use unicode_width::UnicodeWidthChar;

use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::header_footer::{HeaderFooterApply, MasterPage};
use crate::model::identity::{subject_alias, used_instance_ids, Allocator};
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{
    CommonObjAttr, DrawingObjAttr, HorzAlign, RectangleShape, ShapeComponentAttr, ShapeObject,
    TextBox, TextWrap, VertAlign,
};
use crate::model::style::{Alignment, CharShape, ParaShape};
use crate::model::table::VerticalAlign;
use crate::model::Point;
use crate::parser::FileFormat;

// Shared with the HWPX watermark companion, so opening one of its documents
// exposes that existing watermark and clearing it does not touch other artwork.
const EXISTING_MASTER: &str = "rhwp:print-watermark:v1:existing";
const GENERATED_MASTER: &str = "rhwp:print-watermark:v1:generated";
const RECTANGLE: u32 = u32::from_be_bytes(*b"$rec");
const WATERMARK_COLOR: u32 = 0x00c4_c4_c4;

fn error(message: &str) -> HwpError {
    HwpError::RenderError(message.to_owned())
}

struct Watermark<'a> {
    paragraph: usize,
    generated_master: bool,
    text: &'a str,
    instance_id: u32,
    drawing_id: u32,
}

fn managed_watermark(master: &MasterPage) -> Result<Option<Watermark<'_>>, HwpError> {
    let mut found = None;
    for (index, paragraph) in master.paragraphs.iter().enumerate() {
        for control in &paragraph.controls {
            let Control::Shape(shape) = control else {
                continue;
            };
            let generated_master = match shape.common().description.as_str() {
                EXISTING_MASTER => false,
                GENERATED_MASTER => true,
                _ => continue,
            };
            let ShapeObject::Rectangle(rectangle) = shape.as_ref() else {
                return Err(error("워터마크의 도형이 변경되어 편집할 수 없습니다."));
            };
            let text = rectangle.drawing.text_box.as_ref().and_then(|text_box| {
                match text_box.paragraphs.as_slice() {
                    [text] if text.controls.is_empty() && text.range_tags.is_empty() => Some(text),
                    _ => None,
                }
            });
            if found.is_some()
                || paragraph.controls.len() != 1
                || !paragraph.text.is_empty()
                || !paragraph.range_tags.is_empty()
                || !paragraph.title_marks.is_empty()
                || !paragraph.markpen_marks.is_empty()
                || rectangle.drawing.caption.is_some()
            {
                return Err(error(
                    "워터마크에 다른 내용이 함께 있어 편집할 수 없습니다.",
                ));
            }
            let text =
                text.ok_or_else(|| error("워터마크의 글상자가 변경되어 편집할 수 없습니다."))?;
            found = Some(Watermark {
                paragraph: index,
                generated_master,
                text: &text.text,
                instance_id: rectangle.common.instance_id,
                drawing_id: rectangle.drawing.inst_id,
            });
        }
    }
    Ok(found)
}

struct SectionWatermarks<'a> {
    masters: &'a [MasterPage],
    marks: Vec<Option<Watermark<'a>>>,
    base: [bool; 2],
    inherited: [bool; 2],
}

impl SectionWatermarks<'_> {
    fn text(&self) -> Result<&str, HwpError> {
        let mut marks = self.marks.iter().flatten();
        let Some(first) = marks.next() else {
            return Ok("");
        };
        if marks.any(|mark| mark.text != first.text) {
            return Err(error("이 구역에는 서로 다른 워터마크 문구가 있습니다."));
        }
        Ok(first.text)
    }

    // Matching text alone does not guarantee coverage: odd/even pages or a
    // replacement extension can override the master that carries the label.
    fn matches(&self, text: &str) -> Result<bool, HwpError> {
        let previous = self.text()?;
        if text.is_empty() {
            return Ok(self.marks.iter().all(Option::is_none));
        }
        Ok(text == previous
            && self.base == [true; 2]
            && self
                .masters
                .iter()
                .zip(&self.marks)
                .all(|(master, mark)| receives_watermark(master) == mark.is_some()))
    }
}

fn base_pages(masters: &[MasterPage]) -> [bool; 2] {
    let mut pages = [false; 2];
    for master in masters.iter().filter(|master| !master.is_extension) {
        match master.apply_to {
            HeaderFooterApply::Both => return [true; 2],
            HeaderFooterApply::Odd => pages[0] = true,
            HeaderFooterApply::Even => pages[1] = true,
        }
    }
    pages
}

fn receives_watermark(master: &MasterPage) -> bool {
    !master.is_extension || !master.overlap || master.replace_base
}

fn remove_watermark_paragraph(master: &mut MasterPage, paragraph: usize) {
    master.paragraphs.remove(paragraph);
    // A blank local master suppresses an earlier section's watermark and
    // needs a paragraph just like a newly created empty master.
    if master.paragraphs.is_empty() {
        master.paragraphs.push(Paragraph::default());
    }
    update_raw_master_count(master);
}

fn update_raw_master_count(master: &mut MasterPage) {
    // HWP keeps the original master list header, including its paragraph count.
    if let Some(count) = master.raw_list_header.get_mut(..2) {
        count.copy_from_slice(&(master.paragraphs.len() as u16).to_le_bytes());
    }
}

struct Placement {
    text_width: u32,
    text_height: u32,
    shape_width: i32,
    font_size: i32,
}

impl Placement {
    fn new(page: &crate::model::page::PageDef, text: &str) -> Result<Self, HwpError> {
        let (width, height) = if page.landscape {
            (page.height, page.width)
        } else {
            (page.width, page.height)
        };
        let text_width = width
            .saturating_sub(page.margin_left)
            .saturating_sub(page.margin_right)
            .saturating_sub(page.margin_gutter);
        let text_height = height
            .saturating_sub(page.margin_top)
            .saturating_sub(page.margin_bottom)
            .saturating_sub(page.margin_header)
            .saturating_sub(page.margin_footer);
        let shape_width = i32::try_from(u64::from(width) * 9 / 10)
            .map_err(|_| error("워터마크를 배치할 수 없는 용지 크기입니다."))?;
        // Leave room for wide glyphs and mixed fallback fonts. A shorter message
        // uses 28 pt and a longer one scales down to stay on a single line.
        let units = text
            .chars()
            .map(|c| match c.width() {
                Some(0) => 0,
                Some(1) => 10,
                _ => 13,
            })
            .sum::<i32>()
            + 10;
        let font_size = ((i64::from(shape_width) * 10 / i64::from(units)) as i32).min(2800);
        if text_width == 0 || text_height == 0 || font_size < 600 || height < 2 * font_size as u32 {
            return Err(error("워터마크를 배치하기에 용지가 작습니다."));
        }
        Ok(Self {
            text_width,
            text_height,
            shape_width,
            font_size,
        })
    }

    fn paragraph(
        &self,
        text: &str,
        char_shape_id: u32,
        para_shape_id: u16,
        instance_id: u32,
        drawing_id: u32,
        marker: &str,
    ) -> Paragraph {
        let width = self.shape_width;
        let height = self.font_size * 2;
        let mut label = Paragraph {
            char_count: 1,
            has_para_text: true,
            para_shape_id,
            line_segs: vec![LineSeg {
                line_height: self.font_size,
                text_height: self.font_size,
                baseline_distance: self.font_size * 85 / 100,
                segment_width: width,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
                ..Default::default()
            }],
            ..Default::default()
        };
        label.set_single_char_shape(char_shape_id);
        label.insert_text_at(0, text);
        let mut drawing = DrawingObjAttr {
            shape_attr: ShapeComponentAttr {
                ctrl_id: RECTANGLE,
                is_two_ctrl_id: true,
                original_width: width as u32,
                original_height: height as u32,
                current_width: width as u32,
                current_height: height as u32,
                local_file_version: 1,
                rotation_center: Point {
                    x: width / 2,
                    y: height / 2,
                },
                ..Default::default()
            },
            inst_id: drawing_id,
            text_box: Some(TextBox {
                vertical_align: VerticalAlign::Center,
                text_margin_explicit: true,
                max_width: width as u32,
                paragraphs: vec![label],
                ..Default::default()
            }),
            ..Default::default()
        };
        drawing.sync_text_box_storage_bit();
        let rectangle = RectangleShape {
            common: CommonObjAttr {
                ctrl_id: RECTANGLE,
                width: width as u32,
                height: height as u32,
                instance_id,
                allow_overlap: true,
                vert_align: VertAlign::Center,
                horz_align: HorzAlign::Center,
                text_wrap: TextWrap::BehindText,
                description: marker.to_owned(),
                ..Default::default()
            },
            drawing,
            x_coords: [0, width, width, 0],
            y_coords: [0, 0, height, height],
            ..Default::default()
        };
        Paragraph {
            char_count: 9,
            control_mask: 0x0000_0800,
            controls: vec![Control::Shape(Box::new(ShapeObject::Rectangle(rectangle)))],
            ctrl_data_records: vec![None],
            has_para_text: true,
            ..Default::default()
        }
    }
}

impl DocumentCore {
    fn section_watermarks(&self, section: usize) -> Result<SectionWatermarks<'_>, HwpError> {
        let target = self
            .document
            .sections
            .get(section)
            .ok_or_else(|| error("워터마크를 조회할 구역이 없습니다."))?;
        let masters = &target.section_def.master_pages;
        let base = base_pages(masters);
        let mut inherited = [false; 2];
        for (index, parity) in [HeaderFooterApply::Odd, HeaderFooterApply::Even]
            .into_iter()
            .enumerate()
        {
            // Match the last base master governing this parity, even when a
            // local master currently hides it. Clearing must keep it hidden.
            let earlier = self.document.sections[..section]
                .iter()
                .rev()
                .flat_map(|earlier| earlier.section_def.master_pages.iter().rev())
                .find(|master| {
                    !master.is_extension
                        && (master.apply_to == parity || master.apply_to == HeaderFooterApply::Both)
                });
            if let Some(master) = earlier {
                inherited[index] = true;
                if !base[index] && managed_watermark(master)?.is_some() {
                    return Err(error(
                        "앞 구역에서 이어 받은 워터마크는 이 구역에서 편집할 수 없습니다.",
                    ));
                }
            }
        }
        let marks = masters
            .iter()
            .map(managed_watermark)
            .collect::<Result<_, _>>()?;
        Ok(SectionWatermarks {
            masters,
            marks,
            base,
            inherited,
        })
    }

    /// Read the managed print-watermark text owned by this section.
    pub fn text_watermark(&self, section: usize) -> Result<String, HwpError> {
        Ok(self.section_watermarks(section)?.text()?.to_owned())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn text_watermark_matches(
        &self,
        section: usize,
        text: &str,
    ) -> Result<bool, HwpError> {
        self.section_watermarks(section)?.matches(text)
    }

    /// Apply a printable watermark to the selected section. Empty text clears it.
    /// Return false if no mutation is required.
    pub fn set_text_watermark(&mut self, section: usize, text: &str) -> Result<bool, HwpError> {
        if !matches!(self.source_format, FileFormat::Hwp | FileFormat::Hwpx) {
            return Err(error("워터마크 편집은 HWP와 HWPX 문서에서 지원합니다."));
        }
        if !text.is_empty()
            && (text.trim().is_empty()
                || text.chars().count() > 64
                || text.chars().any(|c| {
                    c.is_control()
                        || matches!(
                            c,
                            '\u{2028}' | '\u{2029}' | '\u{fffc}' | '\u{fffe}' | '\u{ffff}'
                        )
                }))
        {
            return Err(error("워터마크는 줄바꿈 없는 1~64자의 문구를 입력하세요."));
        }
        let state = self.section_watermarks(section)?;
        if state.matches(text)? {
            return Ok(false);
        }
        let SectionWatermarks {
            masters,
            marks,
            base,
            inherited,
        } = state;
        // A newly created base could hide another section's content, and this
        // section's master must never change what is printed in the next one.
        if (!text.is_empty()
            && inherited
                .into_iter()
                .zip(base)
                .any(|(earlier, local)| earlier && !local))
            || self
                .document
                .sections
                .get(section + 1)
                .is_some_and(|next| base_pages(&next.section_def.master_pages) != [true; 2])
        {
            return Err(error(
                "다른 구역과 바탕쪽을 공유하는 구역의 워터마크는 편집할 수 없습니다.",
            ));
        }
        let mut remove = Vec::new();
        let mut replace = Vec::new();
        let mut add = Vec::new();
        let mut create = None;
        let placement = if text.is_empty() {
            for (index, mark) in marks.iter().enumerate() {
                if let Some(mark) = mark {
                    let exposes_earlier_page = match masters[index].apply_to {
                        HeaderFooterApply::Both => inherited.contains(&true),
                        HeaderFooterApply::Odd => inherited[0],
                        HeaderFooterApply::Even => inherited[1],
                    };
                    let whole_master = mark.generated_master
                        && masters[index].paragraphs.len() == 1
                        && !exposes_earlier_page;
                    remove.push((index, mark.paragraph, whole_master));
                }
            }
            None
        } else {
            if masters.iter().any(|master| {
                receives_watermark(master)
                    && (master.page_front || (master.text_width == 0 && master.text_height == 0))
            }) {
                return Err(error(
                    "이 바탕쪽에는 본문 뒤 워터마크를 배치할 수 없습니다.",
                ));
            }
            let mut ids = Allocator {
                used: used_instance_ids(&self.document),
                next: 1,
            };
            for (index, (master, mark)) in masters.iter().zip(&marks).enumerate() {
                if !receives_watermark(master) {
                    if let Some(mark) = mark {
                        // An overlapping extension already has a watermarked base.
                        remove.push((index, mark.paragraph, false));
                    }
                } else if let Some(mark) = mark {
                    replace.push((
                        index,
                        mark.paragraph,
                        mark.generated_master,
                        mark.instance_id,
                        mark.drawing_id,
                    ));
                } else {
                    if master.paragraphs.len() >= u16::MAX as usize {
                        return Err(error("바탕쪽에 워터마크를 추가할 공간이 없습니다."));
                    }
                    add.push((index, ids.common()?));
                }
            }
            let missing = match base {
                [false, false] => Some(HeaderFooterApply::Both),
                [true, false] => Some(HeaderFooterApply::Even),
                [false, true] => Some(HeaderFooterApply::Odd),
                [true, true] => None,
            };
            if let Some(apply_to) = missing {
                create = Some((apply_to, ids.common()?));
            }
            Some(Placement::new(
                &self.document.sections[section].section_def.page_def,
                text,
            )?)
        };

        // All inputs, target anchors and IDs have been validated. Hand off HWP raw
        // master-page records to the model before changing its paragraph lists.
        Self::release_raw_master_pages_in_document(&mut self.document, section)?;
        if let Some(placement) = placement {
            let (char_style, para_style) = self.watermark_styles(placement.font_size);
            let masters = &mut self.document.sections[section].section_def.master_pages;
            let label = |id, drawing_id, generated| {
                placement.paragraph(
                    text,
                    char_style,
                    para_style,
                    id,
                    drawing_id,
                    if generated {
                        GENERATED_MASTER
                    } else {
                        EXISTING_MASTER
                    },
                )
            };
            for (index, paragraph, generated, id, drawing_id) in replace {
                masters[index].paragraphs[paragraph] = label(id, drawing_id, generated);
            }
            for (index, id) in add {
                let master = &mut masters[index];
                master.paragraphs.push(label(id, subject_alias(id), false));
                update_raw_master_count(master);
            }
            for (index, paragraph, _) in remove.drain(..) {
                // Only overlapping extensions may contain an obsolete anchor here.
                let master = &mut masters[index];
                remove_watermark_paragraph(master, paragraph);
            }
            if let Some((apply_to, id)) = create {
                let index = masters
                    .iter()
                    .position(|master| master.is_extension)
                    .unwrap_or(masters.len());
                masters.insert(
                    index,
                    MasterPage {
                        apply_to,
                        paragraphs: vec![label(id, subject_alias(id), true)],
                        text_width: placement.text_width,
                        text_height: placement.text_height,
                        hwpx_page_number: Some(0),
                        ..Default::default()
                    },
                );
            }
            self.rebuild_resolved_styles();
        }
        let masters = &mut self.document.sections[section].section_def.master_pages;
        for (index, paragraph, whole_master) in remove.into_iter().rev() {
            if whole_master {
                masters.remove(index);
            } else {
                let master = &mut masters[index];
                remove_watermark_paragraph(master, paragraph);
            }
        }
        self.document.sections[section].raw_stream = None;
        self.sync_section_def_controls_from_section(section);
        self.mark_section_dirty(section);
        self.paginate_if_needed();
        Ok(true)
    }

    fn watermark_styles(&mut self, size: i32) -> (u32, u16) {
        let doc_info = &mut self.document.doc_info;
        let char_style = CharShape {
            font_ids: doc_info
                .char_shapes
                .first()
                .map_or([0; 7], |style| style.font_ids),
            base_size: size,
            text_color: WATERMARK_COLOR,
            ..Default::default()
        };
        let char_id = doc_info
            .char_shapes
            .iter()
            .position(|style| *style == char_style)
            .unwrap_or_else(|| {
                let id = doc_info.char_shapes.len();
                doc_info.char_shapes.push(char_style);
                doc_info.raw_stream_dirty = true;
                id
            });
        let para_style = ParaShape {
            alignment: Alignment::Center,
            ..Default::default()
        };
        let para_id = doc_info
            .para_shapes
            .iter()
            .position(|style| *style == para_style)
            .unwrap_or_else(|| {
                let id = doc_info.para_shapes.len();
                doc_info.para_shapes.push(para_style);
                doc_info.raw_stream_dirty = true;
                id
            });
        (char_id as u32, para_id as u16)
    }
}
