//! Project ordered HWP text, controls and section geometry onto editable Word blocks.
use super::{
    check_cancelled, limit, unsupported, DocumentCore, Xml, DECL, MAX_BYTES, OFFICE_RELS, W,
};
use crate::model::control::{AutoNumberType, Control};
use crate::model::image::Picture;
use crate::model::page::PageDef;
use crate::model::paragraph::{ColumnBreakType, Paragraph};
use crate::model::style::{Alignment, LineSpacingType, UnderlineType};
use crate::model::table::{Table, VerticalAlign};
use std::collections::BTreeSet;
use std::io::{self, Write};

const MAX_DEPTH: usize = 8;

pub(super) fn document_xml(
    core: &DocumentCore,
    pictures: &mut BTreeSet<u16>,
    cancelled: &mut impl FnMut() -> bool,
) -> io::Result<Xml> {
    let mut body = Body {
        core,
        xml: Xml::default(),
        pictures,
        drawing_id: 0,
        cancelled,
    };
    write!(
        body.xml,
        r#"{DECL}<w:document xmlns:w="{W}" xmlns:r="{OFFICE_RELS}" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>"#
    )?;
    if core.document.sections.is_empty() {
        body.xml.markup("<w:p/>")?;
    }
    for (i, section) in core.document.sections.iter().enumerate() {
        check_cancelled(body.cancelled)?;
        if section.section_def.master_pages.iter().any(|p| {
            p.paragraphs
                .iter()
                .any(|p| !p.text.is_empty() || !p.controls.is_empty())
        }) {
            return Err(unsupported("바탕쪽"));
        }
        let last_section = i + 1 == core.document.sections.len();
        let page = &section.section_def.page_def;
        if section.paragraphs.is_empty() {
            body.xml.markup("<w:p>")?;
            if !last_section {
                body.xml.markup("<w:pPr>")?;
                section_properties(&mut body.xml, page)?;
                body.xml.markup("</w:pPr>")?;
            }
            body.xml.markup("</w:p>")?;
        }
        for (j, para) in section.paragraphs.iter().enumerate() {
            let section_end = (!last_section && j + 1 == section.paragraphs.len()).then_some(page);
            body.paragraph(para, 0, section_end)?;
        }
        if last_section {
            section_properties(&mut body.xml, page)?;
        }
    }
    body.xml.markup("</w:body></w:document>")?;
    Ok(body.xml)
}

fn twips(hu: u32) -> u32 {
    ((u64::from(hu) + 2) / 5) as u32
}

fn section_properties(xml: &mut Xml, page: &PageDef) -> io::Result<()> {
    let (mut w, mut h) = (page.width, page.height);
    if w == 0 || h == 0 {
        (w, h) = (59528, 84188);
    }
    let orientation = if page.landscape {
        std::mem::swap(&mut w, &mut h);
        "landscape"
    } else {
        "portrait"
    };
    write!(
        xml,
        r#"<w:sectPr><w:pgSz w:w="{}" w:h="{}" w:orient="{orientation}"/><w:pgMar w:top="{}" w:right="{}" w:bottom="{}" w:left="{}" w:header="{}" w:footer="{}" w:gutter="{}"/></w:sectPr>"#,
        twips(w),
        twips(h),
        twips(page.margin_top.saturating_add(page.margin_header)),
        twips(page.margin_right),
        twips(page.margin_bottom.saturating_add(page.margin_footer)),
        twips(page.margin_left),
        twips(page.margin_top),
        twips(page.margin_bottom),
        twips(page.margin_gutter)
    )
}

struct Body<'a, F> {
    core: &'a DocumentCore,
    xml: Xml,
    pictures: &'a mut BTreeSet<u16>,
    drawing_id: u32,
    cancelled: &'a mut F,
}

#[derive(Default)]
struct ParagraphState {
    open: bool,
    block_emitted: bool,
}

impl<F: FnMut() -> bool> Body<'_, F> {
    fn paragraph(
        &mut self,
        p: &Paragraph,
        depth: usize,
        section_end: Option<&PageDef>,
    ) -> io::Result<()> {
        check_cancelled(self.cancelled)?;
        if depth > MAX_DEPTH || p.text.len() > MAX_BYTES || p.controls.len() > MAX_BYTES / 32 {
            return Err(limit());
        }
        let mut state = ParagraphState::default();
        // Controls may own a source character (U+FFFC, an automatic-number
        // placeholder), or lie in the 8 UTF-16 unit gap before a real character.
        let structural_only = p.controls.iter().all(|c| {
            matches!(c, Control::SectionDef(_))
                || matches!(c, Control::ColumnDef(col) if col.column_count <= 1)
        });
        let positions = if structural_only {
            Vec::new()
        } else {
            p.control_source_positions()
        };
        let mut controls = positions.iter().zip(&p.controls).peekable();
        let mut styles = p.char_shapes.iter().peekable();
        let mut shape = p.char_shapes.first().map_or(0, |s| s.char_shape_id);
        let mut run_start = 0;
        let mut fallback_utf16: u32 = 0;
        // Tables split a Word paragraph. A section break attached to this host
        // must follow its last block, including an embedded table.
        let have_table = p.controls.iter().any(|c| matches!(c, Control::Table(_)));
        let break_on_paragraph = if have_table { None } else { section_end };
        if let Some(marker) = p.numbering_marker.text().filter(|s| !s.is_empty()) {
            self.open_paragraph(&mut state, p, break_on_paragraph)?;
            self.run(marker, shape)?;
            self.xml.markup("<w:r><w:tab/></w:r>")?;
        }
        for (idx, (byte, ch)) in p
            .text
            .char_indices()
            .chain(std::iter::once((p.text.len(), '\0')))
            .enumerate()
        {
            if idx % 1024 == 0 {
                check_cancelled(self.cancelled)?;
            }
            let end = byte == p.text.len();
            let at = p.char_offsets.get(idx).copied().unwrap_or(fallback_utf16);
            let mut next = shape;
            while styles.peek().is_some_and(|s| s.start_pos <= at) {
                next = styles.next().unwrap().char_shape_id;
            }
            if next != shape
                || byte.saturating_sub(run_start) >= 8192
                || end
                || controls
                    .peek()
                    .is_some_and(|(pos, _)| pos.char_index <= idx)
            {
                if run_start < byte {
                    self.open_paragraph(&mut state, p, break_on_paragraph)?;
                    self.run(&p.text[run_start..byte], shape)?;
                }
                shape = next;
                run_start = byte;
                while controls
                    .peek()
                    .is_some_and(|(pos, _)| end || pos.char_index <= idx)
                {
                    let (pos, ctrl) = controls.next().unwrap();
                    check_cancelled(self.cancelled)?;
                    match ctrl {
                        Control::SectionDef(_) => {}
                        Control::ColumnDef(c) if c.column_count <= 1 => {}
                        Control::Table(table) => {
                            if !state.open
                                && !state.block_emitted
                                && p.column_type == ColumnBreakType::Page
                                && !p.page_break_synthesized
                            {
                                self.open_paragraph(&mut state, p, None)?;
                            }
                            if state.open {
                                self.xml.markup("</w:p>")?;
                                state.open = false;
                            }
                            self.table(table, depth)?;
                            state.block_emitted = true;
                        }
                        Control::Picture(pic) => {
                            self.open_paragraph(&mut state, p, break_on_paragraph)?;
                            self.picture(pic)?;
                        }
                        Control::AutoNumber(n)
                            if matches!(
                                n.number_type,
                                AutoNumberType::Page | AutoNumberType::TotalPage
                            ) =>
                        {
                            self.open_paragraph(&mut state, p, break_on_paragraph)?;
                            let field = if matches!(n.number_type, AutoNumberType::Page) {
                                "PAGE"
                            } else {
                                "NUMPAGES"
                            };
                            write!(
                                self.xml,
                                r#"<w:fldSimple w:instr="{field}"><w:r><w:t>{}</w:t></w:r></w:fldSimple>"#,
                                n.assigned_number.max(1)
                            )?;
                        }
                        other => return Err(unsupported(control_label(other))),
                    }
                    if pos.owns_char && !end {
                        run_start = byte + ch.len_utf8();
                    }
                }
            }
            fallback_utf16 = at.saturating_add(ch.len_utf16() as u32);
        }
        if !state.open && (!state.block_emitted || depth > 0 || section_end.is_some()) {
            self.open_paragraph(&mut state, p, section_end)?;
        } else if have_table {
            if let Some(page) = section_end {
                if state.open {
                    self.xml.markup("</w:p>")?;
                }
                self.xml.markup("<w:p><w:pPr>")?;
                section_properties(&mut self.xml, page)?;
                self.xml.markup("</w:pPr>")?;
                state.open = true;
            }
        }
        if state.open {
            self.xml.markup("</w:p>")?;
        }
        Ok(())
    }

    fn open_paragraph(
        &mut self,
        state: &mut ParagraphState,
        p: &Paragraph,
        section_end: Option<&PageDef>,
    ) -> io::Result<()> {
        if state.open {
            return Ok(());
        }
        let first = !state.block_emitted;
        state.open = true;
        state.block_emitted = true;
        self.xml.markup("<w:p><w:pPr>")?;
        let style = self
            .core
            .styles
            .para_styles
            .get(usize::from(p.para_shape_id));
        if style.is_some_and(|s| s.keep_with_next) {
            self.xml.markup("<w:keepNext/>")?;
        }
        if style.is_some_and(|s| s.keep_lines) {
            self.xml.markup("<w:keepLines/>")?;
        }
        if first
            && ((p.column_type == ColumnBreakType::Page && !p.page_break_synthesized)
                || style.is_some_and(|s| s.page_break_before))
        {
            self.xml.markup("<w:pageBreakBefore/>")?;
        }
        if let Some(s) = style {
            let px_twips = |v: f64| (v * 1440.0 / self.core.dpi).round() as i32;
            let (line, rule) = match s.line_spacing_type {
                LineSpacingType::Percent => ((s.line_spacing * 2.4).round() as i32, "auto"),
                LineSpacingType::Fixed => (px_twips(s.line_spacing), "exact"),
                LineSpacingType::Minimum => (px_twips(s.line_spacing), "atLeast"),
                // Word에는 여백만 지정하는 단위가 없다. 가장 큰 글자 높이에 여백을 더한다.
                LineSpacingType::SpaceOnly => {
                    let em = p
                        .char_shapes
                        .iter()
                        .filter_map(|span| {
                            self.core
                                .styles
                                .char_styles
                                .get(span.char_shape_id as usize)
                        })
                        .map(|style| style.font_size)
                        .reduce(f64::max)
                        .unwrap_or(self.core.dpi * 10.0 / 72.0);
                    (px_twips(em + s.line_spacing), "atLeast")
                }
            };
            write!(
                self.xml,
                r#"<w:spacing w:before="{}" w:after="{}""#,
                px_twips(s.spacing_before).max(0),
                px_twips(s.spacing_after).max(0)
            )?;
            if line > 0 {
                write!(self.xml, r#" w:line="{line}" w:lineRule="{rule}""#)?;
            }
            let indent = px_twips(s.indent);
            let indent_kind = if indent < 0 { "hanging" } else { "firstLine" };
            let align = match s.alignment {
                Alignment::Left => "left",
                Alignment::Center => "center",
                Alignment::Right => "right",
                Alignment::Distribute | Alignment::Split => "distribute",
                Alignment::Justify => "both",
            };
            write!(
                self.xml,
                r#"/><w:ind w:left="{}" w:right="{}" w:{indent_kind}="{}"/><w:jc w:val="{align}"/>"#,
                px_twips(s.margin_left),
                px_twips(s.margin_right),
                indent.unsigned_abs()
            )?;
        }
        if let Some(page) = section_end {
            section_properties(&mut self.xml, page)?;
        }
        self.xml.markup("</w:pPr>")?;
        if first && p.column_type == ColumnBreakType::Column {
            self.xml.markup(r#"<w:r><w:br w:type="column"/></w:r>"#)?;
        }
        Ok(())
    }

    fn run(&mut self, text: &str, id: u32) -> io::Result<()> {
        self.xml.markup("<w:r>")?;
        let info = &self.core.document.doc_info;
        if let Some(cs) = info.char_shapes.get(id as usize) {
            self.xml.markup("<w:rPr><w:rFonts")?;
            for (slot, attr) in [(0, "eastAsia"), (1, "ascii"), (1, "hAnsi")] {
                if let Some(font) = info
                    .font_faces
                    .get(slot)
                    .and_then(|faces| faces.get(usize::from(cs.font_ids[slot])))
                {
                    write!(self.xml, " w:{attr}=\"")?;
                    self.xml.escaped(&font.name)?;
                    self.xml.markup("\"")?;
                }
            }
            self.xml.markup("/>")?;
            if cs.bold {
                self.xml.markup("<w:b/>")?;
            }
            if cs.italic {
                self.xml.markup("<w:i/>")?;
            }
            if cs.strikethrough {
                self.xml.markup("<w:strike/>")?;
            }
            if let Some(c) = rgb(cs.text_color) {
                write!(self.xml, r#"<w:color w:val="{c:06X}"/>"#)?;
            }
            let spacing = i64::from(cs.spacings[0]) * i64::from(cs.base_size) / 500;
            if spacing != 0 {
                write!(self.xml, r#"<w:spacing w:val="{spacing}"/>"#)?;
            }
            if cs.ratios[0] != 100 && cs.ratios[0] != 0 {
                write!(self.xml, r#"<w:w w:val="{}"/>"#, cs.ratios[0])?;
            }
            if cs.base_size > 0 {
                write!(
                    self.xml,
                    r#"<w:sz w:val="{}"/>"#,
                    ((i64::from(cs.base_size) + 25) / 50).clamp(2, 1638)
                )?;
            }
            if cs.underline_type != UnderlineType::None {
                self.xml.markup(r#"<w:u w:val="single"/>"#)?;
            }
            if let Some(c) = crate::model::color::char_shade(cs.shade_color).and_then(rgb) {
                write!(self.xml, r#"<w:shd w:val="clear" w:fill="{c:06X}"/>"#)?;
            }
            if cs.superscript || cs.subscript {
                let val = if cs.superscript {
                    "superscript"
                } else {
                    "subscript"
                };
                write!(self.xml, r#"<w:vertAlign w:val="{val}"/>"#)?;
            }
            self.xml.markup("</w:rPr>")?;
        }
        let mut start = 0;
        let mut prior_cr = false;
        for (byte, ch) in text.char_indices() {
            let control = match ch {
                '\t' => "<w:tab/>",
                '\n' if prior_cr => "",
                '\n' | '\r' | '\u{b}' => "<w:br/>",
                _ => {
                    prior_cr = false;
                    continue;
                }
            };
            self.text_node(&text[start..byte])?;
            self.xml.markup(control)?;
            start = byte + ch.len_utf8();
            prior_cr = ch == '\r';
        }
        self.text_node(&text[start..])?;
        self.xml.markup("</w:r>")
    }

    fn text_node(&mut self, text: &str) -> io::Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        self.xml.markup(r#"<w:t xml:space="preserve">"#)?;
        self.xml.escaped(text)?;
        self.xml.markup("</w:t>")
    }

    fn table(&mut self, t: &Table, depth: usize) -> io::Result<()> {
        if depth >= MAX_DEPTH
            || usize::from(t.row_count) * usize::from(t.col_count) > MAX_BYTES / 32
        {
            return Err(limit());
        }
        if t.row_count == 0 || t.col_count == 0 || t.col_count > 63 {
            return Err(unsupported("표의 행·열 개수"));
        }
        if t.caption.as_ref().is_some_and(|c| !c.paragraphs.is_empty()) {
            return Err(unsupported("표 캡션"));
        }
        for (index, cell) in t.cells.iter().enumerate() {
            if index % 128 == 0 {
                check_cancelled(self.cancelled)?;
            }
            if cell.row >= t.row_count
                || cell.col >= t.col_count
                || cell.row_span == 0
                || cell.col_span == 0
                || cell.row_span > t.row_count - cell.row
                || cell.col_span > t.col_count - cell.col
                || !t
                    .cell_at(cell.row, cell.col)
                    .is_some_and(|anchor| std::ptr::eq(anchor, cell))
            {
                return Err(unsupported("겹치거나 범위를 벗어난 표 셀"));
            }
        }
        self.xml.markup(r#"<w:tbl><w:tblPr><w:tblW w:w="0" w:type="auto"/><w:tblLayout w:type="fixed"/></w:tblPr><w:tblGrid>"#)?;
        for w in t.get_column_widths() {
            write!(self.xml, r#"<w:gridCol w:w="{}"/>"#, twips(w))?;
        }
        self.xml.markup("</w:tblGrid>")?;
        let heights = t.get_row_heights();
        for row in 0..t.row_count {
            check_cancelled(self.cancelled)?;
            self.xml.markup("<w:tr>")?;
            if let Some(height) = heights.get(usize::from(row)).copied().filter(|h| *h > 0) {
                write!(
                    self.xml,
                    r#"<w:trPr><w:trHeight w:val="{}" w:hRule="atLeast"/></w:trPr>"#,
                    twips(height)
                )?;
            }
            let mut col = 0;
            while col < t.col_count {
                let Some(cell) = t.cell_at(row, col) else {
                    self.xml.markup("<w:tc><w:p/></w:tc>")?;
                    col += 1;
                    continue;
                };
                if cell.col != col {
                    return Err(unsupported("겹친 표 셀"));
                }
                write!(
                    self.xml,
                    r#"<w:tc><w:tcPr><w:tcW w:w="{}" w:type="dxa"/>"#,
                    twips(cell.width)
                )?;
                if cell.col_span > 1 {
                    write!(self.xml, r#"<w:gridSpan w:val="{}"/>"#, cell.col_span)?;
                }
                if cell.row_span > 1 {
                    let merge = if cell.row == row {
                        "restart"
                    } else {
                        "continue"
                    };
                    write!(self.xml, r#"<w:vMerge w:val="{merge}"/>"#)?;
                }
                if let Some(border) = cell
                    .border_fill_id
                    .checked_sub(1)
                    .and_then(|id| self.core.styles.border_styles.get(usize::from(id)))
                {
                    self.xml.markup("<w:tcBorders>")?;
                    for (tag, side) in [("top", 2), ("left", 0), ("bottom", 3), ("right", 1)] {
                        let b = &border.borders[side];
                        use crate::model::style::BorderLineType::*;
                        let val = match b.line_type {
                            None => "nil",
                            Dash | LongDash => "dashed",
                            Dot | Circle => "dotted",
                            DashDot => "dotDash",
                            DashDotDot => "dotDotDash",
                            Double | ThinThickDouble | ThickThinDouble => "double",
                            ThinThickThinTriple => "triple",
                            Wave => "wave",
                            DoubleWave => "doubleWave",
                            _ => "single",
                        };
                        let mm = crate::model::style::BORDER_WIDTHS
                            .get(usize::from(b.width))
                            .map_or(0.1, |&(mm, _)| mm);
                        write!(
                            self.xml,
                            r#"<w:{tag} w:val="{val}" w:sz="{}" w:color="{:06X}"/>"#,
                            (mm * 8.0 * 72.0 / 25.4).round().clamp(2.0, 96.0) as u8,
                            rgb(b.color).unwrap_or(0)
                        )?;
                    }
                    self.xml.markup("</w:tcBorders>")?;
                    if let Some(c) = border.fill_color.and_then(rgb) {
                        write!(self.xml, r#"<w:shd w:val="clear" w:fill="{c:06X}"/>"#)?;
                    }
                }
                let padding = cell.effective_padding(&t.padding);
                self.xml.markup("<w:tcMar>")?;
                for (side, value) in [
                    ("top", padding.top),
                    ("left", padding.left),
                    ("bottom", padding.bottom),
                    ("right", padding.right),
                ] {
                    write!(
                        self.xml,
                        r#"<w:{side} w:w="{}" w:type="dxa"/>"#,
                        twips(value.max(0) as u32)
                    )?;
                }
                let align = match cell.vertical_align {
                    VerticalAlign::Top => "top",
                    VerticalAlign::Center => "center",
                    VerticalAlign::Bottom => "bottom",
                };
                write!(
                    self.xml,
                    r#"</w:tcMar><w:vAlign w:val="{align}"/></w:tcPr>"#
                )?;
                if cell.row == row && !cell.paragraphs.is_empty() {
                    for p in &cell.paragraphs {
                        self.paragraph(p, depth + 1, None)?;
                    }
                } else {
                    self.xml.markup("<w:p/>")?;
                }
                self.xml.markup("</w:tc>")?;
                col += cell.col_span;
            }
            self.xml.markup("</w:tr>")?;
        }
        self.xml.markup("</w:tbl>")
    }

    fn picture(&mut self, p: &Picture) -> io::Result<()> {
        if p.caption.as_ref().is_some_and(|c| !c.paragraphs.is_empty()) {
            return Err(unsupported("그림 캡션"));
        }
        let crop = picture_crop(p)?;
        let image = p.image_attr.bin_data_id;
        if image == 0 {
            return Err(unsupported("연결 또는 누락된 그림"));
        }
        self.pictures.insert(image);
        self.drawing_id += 1;
        let id = self.drawing_id;
        let cx = u64::from(p.common.width.max(1)) * 127;
        let cy = u64::from(p.common.height.max(1)) * 127;
        write!(
            self.xml,
            r#"<w:r><w:drawing><wp:inline><wp:extent cx="{cx}" cy="{cy}"/><wp:docPr id="{id}" name="Picture {id}" descr=""#
        )?;
        self.xml.escaped(&p.common.description)?;
        write!(
            self.xml,
            r#""/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{id}" name="Picture {id}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="image{image}"/>{crop}<a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"#
        )
    }
}

// DrawingML의 srcRect는 원본 각 변에서 잘라 낸 비율을 1/1000 %로 저장한다.
fn picture_crop(p: &Picture) -> io::Result<String> {
    let Some((left, top, right, bottom)) = p.render_crop_rect() else {
        return Ok(String::new());
    };
    let (width, height) = p
        .crop_reference_size()
        .ok_or_else(|| unsupported("원본 크기를 모르는 그림 자르기"))?;
    if bottom <= top || width == 0 || height == 0 {
        return Err(unsupported("빈 그림 자르기"));
    }
    let percent = |n: i64, size: u32| (n as f64 * 100_000.0 / f64::from(size)).round() as i64;
    let l = percent(left.into(), width);
    let t = percent(top.into(), height);
    let r = percent(i64::from(width) - i64::from(right), width);
    let b = percent(i64::from(height) - i64::from(bottom), height);
    Ok(format!(r#"<a:srcRect l="{l}" t="{t}" r="{r}" b="{b}"/>"#))
}

fn rgb(color: u32) -> Option<u32> {
    crate::model::color::opaque_rgb(color).map(|bgr| bgr.swap_bytes() >> 8)
}

fn control_label(c: &Control) -> &'static str {
    match c {
        Control::Equation(_) => "수식",
        Control::Shape(_) => "도형 또는 글상자",
        Control::Header(_) => "머리말",
        Control::Footer(_) => "꼬리말",
        Control::Footnote(_) => "각주",
        Control::Endnote(_) => "미주",
        Control::Field(_) => "필드",
        Control::Form(_) => "양식 개체",
        Control::ColumnDef(_) => "다단",
        Control::Hyperlink(_) => "하이퍼링크",
        Control::Ruby(_) => "덧말",
        Control::CharOverlap(_) => "글자 겹침",
        Control::Bookmark(_) => "책갈피",
        Control::IndexMark(_) => "찾아보기 표식",
        Control::HiddenComment(_) => "숨은 설명",
        Control::AutoNumber(_)
        | Control::NewNumber(_)
        | Control::PageNumberPos(_)
        | Control::PageNumCtrl(_) => "번호 설정",
        Control::PageHide(_) => "감추기",
        _ => "한글 문서 제어 요소",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_insets_use_original_coordinates_and_do_not_disclose_a_missing_crop() {
        let mut picture = Picture::default();
        assert_eq!(picture_crop(&picture).unwrap(), "");
        picture.img_dim = (2000, 500);
        picture.crop.left = 100;
        picture.crop.right = 1800;
        picture.crop.top = 100;
        picture.crop.bottom = 350;
        assert_eq!(
            picture_crop(&picture).unwrap(),
            r#"<a:srcRect l="5000" t="20000" r="10000" b="30000"/>"#
        );
        picture.crop.bottom = 100;
        assert!(picture_crop(&picture).is_err());
    }
}
