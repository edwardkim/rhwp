//! HWP/HWPX/HML 문서 IR → DOCX(Office Open XML) 내보내기.
//!
//! OOXML 패키지 작성은 커뮤니티 라이브러리 [bokuweb/docx-rs](https://github.com/bokuweb/docx-rs)
//! (MIT)에 맡기고, 이 모듈은 rhwp 문서 모델을 그 위에 옮기는 변환 계층이다.
//! docx-rs 를 그대로 쓰면 빠지는 HWP 특유의 부분을 여기서 보강한다.
//!
//! - 글꼴: 한글 슬롯 → `w:eastAsia`, 영문 슬롯 → `w:ascii`/`w:hAnsi` 로 나눠 싣는다.
//! - 단위: HWPUNIT(1/7200in)·해석된 px 값을 twip·half-point·EMU 로 환산한다.
//! - 표: HWP 의 (행, 열, 행병합, 열병합) 셀 목록을 OOXML 격자(`gridSpan` + `vMerge`)로 재구성한다.
//! - 개체 위치: 문단 문자 축(UTF-16)의 확장 제어 자리(8 유닛)를 따라 그림·각주를
//!   글자 사이 원래 위치에 놓고, 표·글상자는 문단을 나눠 그 자리에 블록으로 넣는다.
//! - 이미지: docx-rs 는 모든 미디어를 `.png` 로 싣기 때문에 PNG 가 아닌 비트맵은
//!   PNG 로 다시 인코딩한다. 디코딩할 수 없는 형식(WMF/EMF 등)은 생략한다.
//! - 손실 보고: 옮기지 못한 개체(변환할 수 없는 그림, 수식, 도형 그래픽, 차트·OLE,
//!   양식 개체, 숨은 설명, 머리말·각주 안의 각주 등)는 HWP/HWPX 저장과 같은
//!   content-loss 보고서([`crate::serializer::ContentLossReport`])에 한 건씩 남긴다.
//!
//! 화면 조판을 재현하는 경로가 아니라 편집 가능한 Word 문서를 만드는 저장 경로다.
//! 줄 나눔·쪽 나눔은 Word 가 다시 계산한다.

use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::header_footer::HeaderFooterApply;
use crate::model::paragraph::{ColumnBreakType, Paragraph};
use crate::model::style::{Alignment, BorderLineType, LineSpacingType, UnderlineType};
use crate::model::table::Table;
use crate::renderer::style_resolver::ResolvedBorderStyle;
use crate::serializer::{
    ContentLoss, ContentLossReason, ContentLossReport, SerializedDocument, SerializedFormat,
};

use docx_rs as dx;

/// 표 중첩 상한 — 악성 입력의 무한 재귀를 막는다(클립보드 HTML 내보내기와 같은 값).
const MAX_TABLE_DEPTH: usize = 16;
/// HWP 한 확장 제어 문자가 차지하는 UTF-16 유닛 수.
const EXTENDED_CONTROL_UNITS: u32 = 8;
/// HWPUNIT → EMU (914400 EMU/in ÷ 7200 HWPUNIT/in).
const EMU_PER_HWPUNIT: u64 = 127;

/// 본문·셀에 들어가는 블록.
enum Block {
    Paragraph(Box<dx::Paragraph>),
    Table(Box<dx::Table>),
}

/// 문단 안에서 텍스트 사이에 끼는 개체의 처리 방식.
enum Inline<'a> {
    /// 글자처럼 이어지는 개체(그림·각주) — 같은 문단의 run 으로 넣는다.
    Run(Box<dx::Run>),
    /// 블록 개체(표·글상자) — 문단을 끊고 그 자리에 넣는다.
    Blocks(Vec<Block>),
    /// 내보내지 않는 제어(구역 정의·책갈피 등).
    Skip(std::marker::PhantomData<&'a ()>),
}

struct DocxWriter<'a> {
    core: &'a DocumentCore,
    dpi: f64,
    /// 각주 참조를 넣을 수 있는 자리인가. OOXML 은 머리말·꼬리말·각주 본문 안의
    /// 각주 참조를 허용하지 않으므로(Word 가 파일을 손상으로 판정) 그 안에서는 끈다.
    notes_allowed: std::cell::Cell<bool>,
    /// 지금 내보내는 구역 번호 — 오른쪽 끝 자동 탭의 본문 폭을 구역마다 계산한다.
    section_idx: std::cell::Cell<usize>,
    /// 이번 변환에서 DOCX 에 옮기지 못한 내용.
    losses: std::cell::RefCell<Vec<ContentLoss>>,
}

impl DocumentCore {
    /// 현재 문서를 DOCX 바이트로 내보낸다.
    pub fn export_docx_native(&self) -> Result<Vec<u8>, HwpError> {
        Ok(self.export_docx_with_report_native()?.into_bytes())
    }

    /// 현재 문서를 DOCX 로 내보내고, 옮기지 못한 내용을 content-loss 보고서로 함께 돌려준다.
    pub fn export_docx_with_report_native(&self) -> Result<SerializedDocument, HwpError> {
        let writer = DocxWriter {
            core: self,
            dpi: if self.dpi > 0.0 { self.dpi } else { 96.0 },
            notes_allowed: std::cell::Cell::new(true),
            section_idx: std::cell::Cell::new(0),
            losses: std::cell::RefCell::new(Vec::new()),
        };
        let bytes = writer.write()?;
        let mut report = ContentLossReport::new(SerializedFormat::Docx);
        for loss in writer.losses.into_inner() {
            report.record(loss);
        }
        Ok(SerializedDocument::new(bytes, report))
    }
}

impl<'a> DocxWriter<'a> {
    fn write(&self) -> Result<Vec<u8>, HwpError> {
        let document = &self.core.document;
        let mut docx = dx::Docx::new();

        // 기본 글꼴: 한글 문서에서 흔한 맑은 고딕/함초롬바탕 대신, 첫 글자 모양의 글꼴을 쓴다.
        if let Some(cs) = self.core.styles.char_styles.first() {
            docx = docx.default_fonts(self.run_fonts(cs));
            let size = self.half_points(cs.font_size);
            if size > 0 {
                docx = docx.default_size(size);
            }
        }

        let (header, footer) = self.header_footer();
        if let Some(h) = header {
            docx = docx.header(h);
        }
        if let Some(f) = footer {
            docx = docx.footer(f);
        }

        // HWP 구역마다 DOCX 구역을 만든다: 앞 구역들은 마지막 문단의 sectPr 로 닫고, 마지막
        // 구역은 문서 sectPr 에 싣는다. 머리말·꼬리말은 하나를 모든 구역이 함께 참조한다.
        let header_ref = docx.document.section_property.header_reference.clone();
        let footer_ref = docx.document.section_property.footer_reference.clone();
        let last_section = document.sections.len().saturating_sub(1);
        for (section_idx, section) in document.sections.iter().enumerate() {
            self.section_idx.set(section_idx);
            let mut blocks = Vec::new();
            for (para_idx, para) in section.paragraphs.iter().enumerate() {
                let section_start = section_idx > 0 && para_idx == 0;
                blocks.extend(self.paragraph_blocks_with(para, 0, section_start));
            }
            if section_idx < last_section {
                let mut sp = self.section_property(section);
                sp.header_reference = header_ref.clone();
                sp.footer_reference = footer_ref.clone();
                // sectPr 은 문단에만 붙는다. 구역이 표로 끝나면 높이 없는 문단을 덧붙인다.
                match blocks.pop() {
                    Some(Block::Paragraph(p)) => {
                        blocks.push(Block::Paragraph(Box::new(p.section_property(sp))))
                    }
                    other => {
                        blocks.extend(other);
                        blocks.push(Block::Paragraph(Box::new(
                            section_end_marker().section_property(sp),
                        )));
                    }
                }
            } else {
                let sp = self.section_property(section);
                docx.document.section_property.page_size = sp.page_size;
                docx.document.section_property.page_margin = sp.page_margin;
            }
            for block in blocks {
                docx = match block {
                    Block::Paragraph(p) => docx.add_paragraph(*p),
                    Block::Table(t) => docx.add_table(*t),
                };
            }
        }

        let mut cursor = std::io::Cursor::new(Vec::new());
        docx.build()
            .pack(&mut cursor)
            .map_err(|e| HwpError::RenderError(format!("DOCX 패키징 실패: {e}")))?;
        Ok(cursor.into_inner())
    }

    /// 구역의 용지 크기·방향·여백을 DOCX 구역 속성으로 옮긴다.
    fn section_property(&self, section: &crate::model::document::Section) -> dx::SectionProperty {
        let pd = &section.section_def.page_def;
        let mut sp = dx::SectionProperty::new();
        let (w, h) = (pd.width as i64, pd.height as i64);
        if w > 0 && h > 0 {
            // HWP 의 landscape 는 width/height 를 바꾸지 않고 플래그로만 표시한다.
            let (w, h) = if pd.landscape && w < h {
                (h, w)
            } else {
                (w, h)
            };
            sp = sp.page_size(
                dx::PageSize::new().size(hwpunit_to_twip(w) as u32, hwpunit_to_twip(h) as u32),
            );
            if pd.landscape {
                sp = sp.page_orient(dx::PageOrientationType::Landscape);
            }
        }
        sp.page_margin(
            dx::PageMargin::new()
                .top(hwpunit_to_twip(pd.margin_top as i64 + pd.margin_header as i64) as i32)
                .bottom(hwpunit_to_twip(pd.margin_bottom as i64 + pd.margin_footer as i64) as i32)
                .left(hwpunit_to_twip(pd.margin_left as i64) as i32)
                .right(hwpunit_to_twip(pd.margin_right as i64) as i32)
                .header(hwpunit_to_twip(pd.margin_top as i64) as i32)
                .footer(hwpunit_to_twip(pd.margin_bottom as i64) as i32)
                .gutter(hwpunit_to_twip(pd.margin_gutter as i64) as i32),
        )
    }

    // ── 머리말/꼬리말 ───────────────────────────────────────────────

    /// 첫 구역의 머리말·꼬리말(양쪽 > 홀수 > 짝수 우선)을 DOCX 기본 머리말로 옮긴다.
    fn header_footer(&self) -> (Option<dx::Header>, Option<dx::Footer>) {
        let mut header: Option<(u8, &[Paragraph])> = None;
        let mut footer: Option<(u8, &[Paragraph])> = None;
        let rank = |apply: &HeaderFooterApply| match apply {
            HeaderFooterApply::Both => 0u8,
            HeaderFooterApply::Odd => 1,
            HeaderFooterApply::Even => 2,
        };
        let Some(section) = self.core.document.sections.first() else {
            return (None, None);
        };
        for para in &section.paragraphs {
            for ctrl in &para.controls {
                match ctrl {
                    Control::Header(h) => {
                        let r = rank(&h.apply_to);
                        if header.is_none_or(|(best, _)| r < best) {
                            header = Some((r, &h.paragraphs));
                        }
                    }
                    Control::Footer(f) => {
                        let r = rank(&f.apply_to);
                        if footer.is_none_or(|(best, _)| r < best) {
                            footer = Some((r, &f.paragraphs));
                        }
                    }
                    _ => {}
                }
            }
        }
        let header = header.map(|(_, paras)| {
            self.flat_paragraphs(paras)
                .into_iter()
                .fold(dx::Header::new(), |h, p| h.add_paragraph(p))
        });
        let footer = footer.map(|(_, paras)| {
            self.flat_paragraphs(paras)
                .into_iter()
                .fold(dx::Footer::new(), |f, p| f.add_paragraph(p))
        });
        (header, footer)
    }

    /// 머리말·각주처럼 문단만 받는 자리용: 표 블록은 셀 텍스트 문단으로 펼친다.
    fn flat_paragraphs(&self, paras: &[Paragraph]) -> Vec<dx::Paragraph> {
        // 이 자리(머리말·꼬리말·각주 본문)에는 각주 참조를 넣지 않는다.
        let saved = self.notes_allowed.replace(false);
        let out = self.flat_paragraphs_inner(paras);
        self.notes_allowed.set(saved);
        out
    }

    fn flat_paragraphs_inner(&self, paras: &[Paragraph]) -> Vec<dx::Paragraph> {
        let mut out = Vec::new();
        for para in paras {
            for block in self.paragraph_blocks(para, MAX_TABLE_DEPTH) {
                if let Block::Paragraph(p) = block {
                    out.push(*p);
                }
            }
        }
        if out.is_empty() {
            out.push(dx::Paragraph::new());
        }
        out
    }

    // ── 문단 ───────────────────────────────────────────────────────

    /// HWP 문단 하나를 DOCX 블록 목록으로 바꾼다. 문단 중간의 표·글상자는 문단을 나눈다.
    fn paragraph_blocks(&self, para: &Paragraph, depth: usize) -> Vec<Block> {
        self.paragraph_blocks_with(para, depth, false)
    }

    fn paragraph_blocks_with(
        &self,
        para: &Paragraph,
        depth: usize,
        suppress_page_break: bool,
    ) -> Vec<Block> {
        let chars: Vec<char> = para.text.chars().collect();
        let style_ranges = self.core.get_char_style_ranges(para, 0, chars.len());
        let control_slots = control_char_slots(para, chars.len());

        let mut blocks: Vec<Block> = Vec::new();
        // 쪽 나눔 속성은 실제로 내보내는 첫 문단 조각이 이어받는다: 조각을 내보낼 때만
        // 다음 조각을 쪽 나눔 없는 껍데기로 바꾼다.
        let mut current = self.paragraph_shell(para, true, suppress_page_break);
        let mut has_content = false;
        // 아직 내보내지 않은 쪽 나눔. 표가 먼저 나오면 표는 쪽 나눔 속성을 가질 수 없으므로
        // 높이가 거의 없는 쪽 나눔 문단을 앞에 둔다.
        let mut pending_break = self.page_break_requested(para, suppress_page_break);

        let flush = |blocks: &mut Vec<Block>,
                     current: &mut dx::Paragraph,
                     has_content: &mut bool,
                     pending_break: &mut bool| {
            if *has_content {
                let finished = std::mem::replace(current, self.paragraph_shell(para, false, false));
                blocks.push(Block::Paragraph(Box::new(finished)));
                *pending_break = false;
            } else if *pending_break {
                blocks.push(Block::Paragraph(Box::new(page_break_marker())));
                *current = self.paragraph_shell(para, false, false);
                *pending_break = false;
            }
            *has_content = false;
        };

        let mut ctrl_iter = para.controls.iter();
        let mut char_idx = 0usize;
        for &(range_start, range_end, shape_id) in &style_ranges {
            let mut text = String::new();
            let mut i = range_start.max(char_idx);
            while i < range_end {
                // 이 글자 앞에 끼어 있는 제어들을 먼저 처리한다.
                for _ in 0..control_slots[i] {
                    if let Some(ctrl) = ctrl_iter.next() {
                        if !text.is_empty() {
                            current = current.add_run(self.text_run(&text, shape_id));
                            text.clear();
                            has_content = true;
                        }
                        match self.inline_control(ctrl, depth) {
                            Inline::Run(run) => {
                                current = current.add_run(*run);
                                has_content = true;
                            }
                            Inline::Blocks(inner) => {
                                flush(
                                    &mut blocks,
                                    &mut current,
                                    &mut has_content,
                                    &mut pending_break,
                                );
                                blocks.extend(inner);
                            }
                            Inline::Skip(_) => {}
                        }
                    }
                }
                let ch = chars[i];
                match ch {
                    '\t' | '\n' => {
                        if !text.is_empty() {
                            current = current.add_run(self.text_run(&text, shape_id));
                            text.clear();
                        }
                        let run = self.styled_run(shape_id);
                        current = current.add_run(if ch == '\t' {
                            run.add_tab()
                        } else {
                            run.add_break(dx::BreakType::TextWrapping)
                        });
                        has_content = true;
                    }
                    c if c.is_control() => {}
                    c => text.push(c),
                }
                i += 1;
            }
            char_idx = i;
            if !text.is_empty() {
                current = current.add_run(self.text_run(&text, shape_id));
                has_content = true;
            }
        }

        // 문단 끝(마지막 글자 뒤)의 제어 + 위치를 특정하지 못한 나머지 제어.
        let trailing_shape = style_ranges.last().map(|r| r.2).unwrap_or(0);
        for ctrl in ctrl_iter {
            match self.inline_control(ctrl, depth) {
                Inline::Run(run) => {
                    current = current.add_run(*run);
                    has_content = true;
                }
                Inline::Blocks(inner) => {
                    flush(
                        &mut blocks,
                        &mut current,
                        &mut has_content,
                        &mut pending_break,
                    );
                    blocks.extend(inner);
                }
                Inline::Skip(_) => {}
            }
        }

        // 빈 문단은 빈 줄로 남긴다. 표만 있던 문단은 표 뒤에 빈 문단을 덧붙이지 않는다.
        let only_blocks = !blocks.is_empty() && !has_content;
        if !only_blocks {
            if !has_content {
                // 빈 줄의 높이가 글자 크기를 따르도록 문단 기호 글자 모양을 지정한다.
                current = current.size(self.half_points_of(trailing_shape).max(2));
            }
            blocks.push(Block::Paragraph(Box::new(current)));
        }
        blocks
    }

    /// 문단 속성만 채운 빈 DOCX 문단. `first` 일 때만 쪽 나눔을 싣는다.
    /// 이 문단 앞에서 쪽을 나눠야 하는가. 구역 첫 문단은 DOCX 구역 나누기(다음 쪽)가
    /// 이미 새 쪽을 시작하므로 `suppress` 로 중복 쪽 나눔(빈 쪽)을 막는다.
    fn page_break_requested(&self, para: &Paragraph, suppress: bool) -> bool {
        !suppress
            && matches!(
                para.column_type,
                ColumnBreakType::Page | ColumnBreakType::Section
            )
            && !para.page_break_synthesized
    }

    fn paragraph_shell(
        &self,
        para: &Paragraph,
        first: bool,
        suppress_break: bool,
    ) -> dx::Paragraph {
        let mut p = dx::Paragraph::new();
        if first && self.page_break_requested(para, suppress_break) {
            p = p.page_break_before(true);
        }
        let Some(ps) = self
            .core
            .styles
            .para_styles
            .get(para.para_shape_id as usize)
        else {
            return p;
        };
        p = p.align(match ps.alignment {
            Alignment::Left => dx::AlignmentType::Left,
            Alignment::Right => dx::AlignmentType::Right,
            Alignment::Center => dx::AlignmentType::Center,
            Alignment::Justify => dx::AlignmentType::Both,
            Alignment::Distribute | Alignment::Split => dx::AlignmentType::Distribute,
        });

        // HWP 들여쓰기(+)는 첫 줄만 안으로, 내어쓰기(-)는 둘째 줄부터 안으로 들어간다.
        let left = self.px_to_twip(ps.margin_left);
        let right = self.px_to_twip(ps.margin_right);
        let indent = self.px_to_twip(ps.indent);
        let (start, special) = if indent > 0 {
            (left, Some(dx::SpecialIndentType::FirstLine(indent)))
        } else if indent < 0 {
            (left - indent, Some(dx::SpecialIndentType::Hanging(-indent)))
        } else {
            (left, None)
        };
        if start != 0 || right != 0 || special.is_some() {
            p = p.indent(Some(start), special, Some(right), None);
        }

        let mut spacing = dx::LineSpacing::new()
            .before(self.px_to_twip(ps.spacing_before).max(0) as u32)
            .after(self.px_to_twip(ps.spacing_after).max(0) as u32);
        spacing = match ps.line_spacing_type {
            // HWP 비율 줄 간격은 "줄의 가장 큰 글자 크기 × 비율"이 줄 높이다(Word 의 auto 배수는
            // 글꼴 고유 줄 높이의 배수라 의미가 다르다). 문단 최대 글자 크기로 줄 높이를 구해
            // atLeast 로 싣는다 — 더 큰 개체·글자가 있으면 Word 가 그만큼 늘린다.
            // 100% 미만(줄을 좁히는 간격)은 atLeast 로는 줄일 수 없으므로 exact 로 싣는다.
            // 다만 그림·표 같은 개체가 있는 문단은 exact 가 개체를 잘라 내므로 atLeast 를 유지한다.
            LineSpacingType::Percent => {
                let max_px = self.max_font_px(para);
                if max_px > 0.0 {
                    let rule = if ps.line_spacing < 100.0 && !has_inline_object(para) {
                        dx::LineSpacingType::Exact
                    } else {
                        dx::LineSpacingType::AtLeast
                    };
                    spacing
                        .line_rule(rule)
                        .line(self.px_to_twip(max_px * ps.line_spacing / 100.0).max(1))
                } else {
                    spacing
                        .line_rule(dx::LineSpacingType::Auto)
                        .line((ps.line_spacing * 240.0 / 100.0).round().max(1.0) as i32)
                }
            }
            LineSpacingType::Fixed => spacing
                .line_rule(dx::LineSpacingType::Exact)
                .line(self.px_to_twip(ps.line_spacing).max(1)),
            LineSpacingType::Minimum => spacing
                .line_rule(dx::LineSpacingType::AtLeast)
                .line(self.px_to_twip(ps.line_spacing).max(1)),
            // 줄 간격 '여백만 지정'은 글자 높이 + 값이므로 단일 줄 간격으로 근사한다.
            LineSpacingType::SpaceOnly => spacing.line_rule(dx::LineSpacingType::Auto).line(240),
        };
        p = p.line_spacing(spacing);

        for stop in &ps.tab_stops {
            p = p.add_tab(
                dx::Tab::new()
                    .pos(self.px_to_twip(stop.position).max(0) as usize)
                    .val(match stop.tab_type {
                        1 => dx::TabValueType::Right,
                        2 => dx::TabValueType::Center,
                        3 => dx::TabValueType::Decimal,
                        _ => dx::TabValueType::Left,
                    })
                    .leader(tab_leader(stop.fill_type)),
            );
        }
        // '오른쪽 끝 자동 탭'(목차 등)은 본문 폭 끝의 오른쪽 탭으로 옮긴다.
        if ps.auto_tab_right {
            let width = self.body_width_twip() - right;
            if width > 0 {
                p = p.add_tab(
                    dx::Tab::new()
                        .pos(width as usize)
                        .val(dx::TabValueType::Right)
                        .leader(tab_leader(
                            ps.tab_stops.last().map(|t| t.fill_type).unwrap_or(0),
                        )),
                );
            }
        }
        if ps.keep_with_next {
            p = p.keep_next(true);
        }
        if ps.keep_lines {
            p = p.keep_lines(true);
        }
        if ps.widow_orphan {
            p = p.widow_control(true);
        }
        p
    }

    /// 문단에 쓰인 글자 모양 중 가장 큰 글자 크기(px).
    fn max_font_px(&self, para: &Paragraph) -> f64 {
        let ids: Vec<u32> = if para.char_shapes.is_empty() {
            vec![0]
        } else {
            para.char_shapes.iter().map(|r| r.char_shape_id).collect()
        };
        ids.iter()
            .filter_map(|id| self.core.styles.char_styles.get(*id as usize))
            .map(|cs| cs.font_size)
            .fold(0.0, f64::max)
    }

    /// 지금 내보내는 구역의 본문 폭(twip).
    fn body_width_twip(&self) -> i32 {
        self.core
            .document
            .sections
            .get(self.section_idx.get())
            .map(|s| {
                let pd = &s.section_def.page_def;
                let w = if pd.landscape {
                    pd.width.max(pd.height)
                } else {
                    pd.width
                } as i64;
                hwpunit_to_twip(
                    w - pd.margin_left as i64 - pd.margin_right as i64 - pd.margin_gutter as i64,
                ) as i32
            })
            .unwrap_or(0)
    }

    // ── 글자 ───────────────────────────────────────────────────────

    fn text_run(&self, text: &str, shape_id: u32) -> dx::Run {
        self.styled_run(shape_id).add_text(text)
    }

    fn styled_run(&self, shape_id: u32) -> dx::Run {
        let mut run = dx::Run::new();
        let Some(cs) = self.core.styles.char_styles.get(shape_id as usize) else {
            return run;
        };
        run = run.fonts(self.run_fonts(cs));
        let size = self.half_points(cs.font_size);
        if size > 0 {
            run = run.size(size);
        }
        if cs.bold {
            run = run.bold();
        }
        if cs.italic {
            run = run.italic();
        }
        let color = hex_color(cs.text_color);
        if color != "000000" {
            run = run.color(color);
        }
        if !matches!(cs.underline, UnderlineType::None) {
            run = run.underline("single");
        }
        if cs.strikethrough {
            run = run.strike();
        }
        // 자간(px) → 1/20pt
        let spacing = self.px_to_twip(cs.letter_spacing);
        if spacing != 0 {
            run = run.character_spacing(spacing);
        }
        // 해석된 장평은 비율(1.0 = 100%)이다. OOXML w:w 는 1..=600 퍼센트.
        let stretch = (cs.ratio * 100.0).round() as i32;
        if cs.ratio > 0.0 && stretch != 100 {
            run = run.stretch(stretch.clamp(1, 600));
        }
        if cs.superscript {
            run.run_property = run.run_property.vert_align(dx::VertAlignType::SuperScript);
        } else if cs.subscript {
            run.run_property = run.run_property.vert_align(dx::VertAlignType::SubScript);
        }
        run
    }

    fn run_fonts(&self, cs: &crate::renderer::style_resolver::ResolvedCharStyle) -> dx::RunFonts {
        // font_families: 0=한글, 1=영문, 2=한자, 3=일어, 4=외국어, 5=기호, 6=사용자
        let hangul = cs
            .font_families
            .first()
            .filter(|f| !f.is_empty())
            .cloned()
            .unwrap_or_else(|| cs.font_family.clone());
        let latin = cs
            .font_families
            .get(1)
            .filter(|f| !f.is_empty())
            .cloned()
            .unwrap_or_else(|| hangul.clone());
        let mut fonts = dx::RunFonts::new();
        if !latin.is_empty() {
            fonts = fonts.ascii(latin.clone()).hi_ansi(latin.clone()).cs(latin);
        }
        if !hangul.is_empty() {
            fonts = fonts.east_asia(hangul).hint("eastAsia");
        }
        fonts
    }

    fn half_points_of(&self, shape_id: u32) -> usize {
        self.core
            .styles
            .char_styles
            .get(shape_id as usize)
            .map(|cs| self.half_points(cs.font_size))
            .unwrap_or(20)
    }

    fn half_points(&self, px: f64) -> usize {
        if px <= 0.0 {
            return 0;
        }
        (px * 72.0 / self.dpi * 2.0).round().max(1.0) as usize
    }

    fn px_to_twip(&self, px: f64) -> i32 {
        (px * 1440.0 / self.dpi).round() as i32
    }

    // ── 개체 ───────────────────────────────────────────────────────

    /// 옮기지 못한 개체 한 건을 기록한다. `what` 은 사용자에게 보이는 설명이다.
    fn omit(&self, what: &str, reason: ContentLossReason, resource_id: Option<u16>) {
        self.losses.borrow_mut().push(ContentLoss::control_omitted(
            format!("{}구역 {what}", self.section_idx.get() + 1),
            reason,
            resource_id,
        ));
    }

    fn inline_control(&self, ctrl: &'a Control, depth: usize) -> Inline<'a> {
        match ctrl {
            Control::Table(table) if depth < MAX_TABLE_DEPTH => {
                Inline::Blocks(vec![Block::Table(Box::new(self.table(table, depth)))])
            }
            Control::Table(table) => {
                // 중첩 상한을 넘은 표는 셀 텍스트만 문단으로 남긴다.
                let mut blocks = Vec::new();
                for cell in &table.cells {
                    for p in &cell.paragraphs {
                        blocks.extend(self.paragraph_blocks(p, depth));
                    }
                }
                Inline::Blocks(blocks)
            }
            Control::Picture(pic) => match self.picture_run(pic) {
                Some(run) => Inline::Run(Box::new(run)),
                None => Inline::Skip(std::marker::PhantomData),
            },
            Control::Shape(shape) => {
                let mut blocks = Vec::new();
                self.shape_text_blocks(shape, depth, &mut blocks);
                if blocks.is_empty() {
                    Inline::Skip(std::marker::PhantomData)
                } else {
                    Inline::Blocks(blocks)
                }
            }
            Control::Footnote(note) if self.notes_allowed.get() => {
                Inline::Run(Box::new(self.footnote_run(&note.paragraphs)))
            }
            Control::Endnote(note) if self.notes_allowed.get() => {
                Inline::Run(Box::new(self.footnote_run(&note.paragraphs)))
            }
            Control::Footnote(_) | Control::Endnote(_) => {
                self.omit(
                    "머리말·꼬리말·각주 안의 각주",
                    ContentLossReason::UnsupportedByOutputFormat,
                    None,
                );
                Inline::Skip(std::marker::PhantomData)
            }
            Control::Equation(_) => {
                self.omit("수식", ContentLossReason::UnsupportedByOutputFormat, None);
                Inline::Skip(std::marker::PhantomData)
            }
            Control::Form(_) => {
                self.omit(
                    "양식 개체",
                    ContentLossReason::UnsupportedByOutputFormat,
                    None,
                );
                Inline::Skip(std::marker::PhantomData)
            }
            Control::HiddenComment(_) => {
                self.omit(
                    "숨은 설명",
                    ContentLossReason::UnsupportedByOutputFormat,
                    None,
                );
                Inline::Skip(std::marker::PhantomData)
            }
            Control::Ruby(_) => {
                self.omit("덧말", ContentLossReason::UnsupportedByOutputFormat, None);
                Inline::Skip(std::marker::PhantomData)
            }
            Control::CharOverlap(_) => {
                self.omit(
                    "글자 겹치기",
                    ContentLossReason::UnsupportedByOutputFormat,
                    None,
                );
                Inline::Skip(std::marker::PhantomData)
            }
            Control::Unknown(_) => {
                self.omit(
                    "알 수 없는 개체",
                    ContentLossReason::UnsupportedByOutputFormat,
                    None,
                );
                Inline::Skip(std::marker::PhantomData)
            }
            // 구역·단 정의, 머리말·꼬리말(문서 단위로 따로 옮김), 번호·책갈피·찾아보기·
            // 쪽 번호·감추기·하이퍼링크·필드 표지는 글 내용이 아니라 조판·탐색 정보다.
            // 필드·하이퍼링크의 보이는 글자는 문단 텍스트로 그대로 남는다.
            Control::SectionDef(_)
            | Control::ColumnDef(_)
            | Control::Header(_)
            | Control::Footer(_)
            | Control::AutoNumber(_)
            | Control::NewNumber(_)
            | Control::PageNumberPos(_)
            | Control::Bookmark(_)
            | Control::IndexMark(_)
            | Control::PageNumCtrl(_)
            | Control::PageHide(_)
            | Control::Hyperlink(_)
            | Control::Field(_) => Inline::Skip(std::marker::PhantomData),
        }
    }

    /// 글상자(그룹 안 글상자 포함)의 문단을 본문 블록으로 꺼낸다.
    fn shape_text_blocks(
        &self,
        shape: &crate::model::shape::ShapeObject,
        depth: usize,
        out: &mut Vec<Block>,
    ) {
        use crate::model::shape::ShapeObject;
        match shape {
            ShapeObject::Group(group) => {
                for child in &group.children {
                    self.shape_text_blocks(child, depth, out);
                }
                return;
            }
            // 묶음 안 그림도 본문 그림과 같이 옮긴다.
            ShapeObject::Picture(pic) => {
                if let Some(run) = self.picture_run(pic) {
                    out.push(Block::Paragraph(Box::new(
                        dx::Paragraph::new().add_run(run),
                    )));
                }
                return;
            }
            ShapeObject::Chart(_) => {
                self.omit("차트", ContentLossReason::UnsupportedByOutputFormat, None);
                return;
            }
            ShapeObject::Ole(_) => {
                self.omit(
                    "OLE 개체",
                    ContentLossReason::UnsupportedByOutputFormat,
                    None,
                );
                return;
            }
            _ => {}
        }
        // 글상자의 글은 본문 문단으로 옮긴다. 선·면 같은 도형 그래픽 자체는 옮기지 못한다.
        let text_box = shape.drawing().and_then(|d| d.text_box.as_ref());
        match text_box {
            Some(tb) => {
                for p in &tb.paragraphs {
                    out.extend(self.paragraph_blocks(p, depth));
                }
                self.omit(
                    "글상자 테두리·배경(글은 본문 문단으로 옮김)",
                    ContentLossReason::UnsupportedByOutputFormat,
                    None,
                );
            }
            None => self.omit("도형", ContentLossReason::UnsupportedByOutputFormat, None),
        }
    }

    fn footnote_run(&self, paras: &[Paragraph]) -> dx::Run {
        let mut note = dx::Footnote::new();
        for p in self.flat_paragraphs(paras) {
            note = note.add_content(p);
        }
        dx::Run::new().add_footnote_reference(note)
    }

    fn picture_run(&self, pic: &crate::model::image::Picture) -> Option<dx::Run> {
        let id = pic.image_attr.bin_data_id;
        if id == 0 {
            self.omit(
                "그림(연결된 그림 데이터 없음)",
                ContentLossReason::RawPassthroughUnavailable,
                None,
            );
            return None;
        }
        let Some(bytes) = self
            .core
            .document
            .bin_data_content
            .get((id - 1) as usize)
            .and_then(|content| {
                content
                    .data
                    .load_limited(crate::model::bin_data::MAX_BIN_DATA_BYTES)
            })
        else {
            self.omit(
                "그림",
                ContentLossReason::ResourceReadFailedOrLimitExceeded,
                Some(id),
            );
            return None;
        };
        let Some((png, px_w, px_h)) = to_png(&bytes) else {
            let what = match image_kind(&bytes) {
                Some(kind) => format!("그림({kind} 형식은 변환할 수 없음)"),
                None => match image::guess_format(&bytes) {
                    // 형식은 알아보지만 데이터가 잘렸거나 손상된 경우.
                    Ok(fmt) => format!("그림({} 데이터를 읽을 수 없음)", image_format_name(fmt)),
                    Err(_) => "그림(변환할 수 없는 형식)".to_string(),
                },
            };
            self.omit(
                &what,
                ContentLossReason::UnsupportedByOutputFormat,
                Some(id),
            );
            return None;
        };
        let w_hu = pic.common.width as u64;
        let h_hu = pic.common.height as u64;
        let (w_emu, h_emu) = if w_hu > 0 && h_hu > 0 {
            (w_hu * EMU_PER_HWPUNIT, h_hu * EMU_PER_HWPUNIT)
        } else {
            // 개체 크기가 없으면 96dpi 원본 크기로 싣는다.
            (px_w as u64 * 9525, px_h as u64 * 9525)
        };
        let pic = dx::Pic::new_with_dimensions(png, px_w, px_h).size(
            w_emu.min(u32::MAX as u64) as u32,
            h_emu.min(u32::MAX as u64) as u32,
        );
        Some(dx::Run::new().add_image(pic))
    }

    // ── 표 ─────────────────────────────────────────────────────────

    fn table(&self, table: &Table, depth: usize) -> dx::Table {
        let rows = table.row_count.max(1) as usize;
        let cols = table.col_count.max(1) as usize;

        // 열 격자 폭: 한 칸짜리 셀의 폭을 우선 쓰고, 없으면 병합 셀 폭을 나눠 채운다.
        let mut grid: Vec<Option<i64>> = vec![None; cols];
        for cell in table.cells.iter().filter(|c| c.col_span == 1) {
            let c = cell.col as usize;
            if c < cols && grid[c].is_none() && cell.width > 0 {
                grid[c] = Some(cell.width as i64);
            }
        }
        for cell in table.cells.iter().filter(|c| c.col_span > 1) {
            let c0 = cell.col as usize;
            let c1 = (c0 + cell.col_span as usize).min(cols);
            if c0 >= c1 {
                continue;
            }
            let missing: Vec<usize> = (c0..c1).filter(|&c| grid[c].is_none()).collect();
            if missing.is_empty() {
                continue;
            }
            let known: i64 = (c0..c1).filter_map(|c| grid[c]).sum();
            let rest = (cell.width as i64 - known).max(0) / missing.len() as i64;
            for c in missing {
                grid[c] = Some(rest.max(1));
            }
        }
        let fallback = (table.common.width as i64 / cols as i64).max(7200 / 2);
        let grid_twip: Vec<usize> = grid
            .iter()
            .map(|w| hwpunit_to_twip(w.unwrap_or(fallback)).max(1) as usize)
            .collect();

        let mut out_rows = Vec::with_capacity(rows);
        for r in 0..rows {
            let mut cells = Vec::new();
            let mut c = 0usize;
            while c < cols {
                let anchored = table
                    .cells
                    .iter()
                    .find(|cell| cell.row as usize == r && cell.col as usize == c);
                let covering = || {
                    table.cells.iter().find(|cell| {
                        let (cr, cc) = (cell.row as usize, cell.col as usize);
                        cc == c && cr < r && r < cr + cell.row_span.max(1) as usize
                    })
                };
                if let Some(cell) = anchored {
                    let span = (cell.col_span.max(1) as usize).min(cols - c);
                    let width: usize = grid_twip[c..c + span].iter().sum();
                    let mut tc = dx::TableCell::new().width(width, dx::WidthType::Dxa);
                    if span > 1 {
                        tc = tc.grid_span(span);
                    }
                    if cell.row_span > 1 {
                        tc = tc.vertical_merge(dx::VMergeType::Restart);
                    }
                    tc = self.apply_cell_border_fill(tc, table, cell);
                    tc = tc.vertical_align(match cell.vertical_align {
                        crate::model::table::VerticalAlign::Top => dx::VAlignType::Top,
                        crate::model::table::VerticalAlign::Center => dx::VAlignType::Center,
                        crate::model::table::VerticalAlign::Bottom => dx::VAlignType::Bottom,
                    });
                    let mut last_was_table = true;
                    for p in &cell.paragraphs {
                        for block in self.paragraph_blocks(p, depth + 1) {
                            match block {
                                Block::Paragraph(p) => {
                                    tc = tc.add_paragraph(*p);
                                    last_was_table = false;
                                }
                                Block::Table(t) => {
                                    tc = tc.add_table(*t);
                                    last_was_table = true;
                                }
                            }
                        }
                    }
                    // OOXML 셀은 반드시 문단으로 끝나야 한다.
                    if last_was_table {
                        tc = tc.add_paragraph(dx::Paragraph::new());
                    }
                    cells.push(tc);
                    c += span;
                } else if let Some(cell) = covering() {
                    let span = (cell.col_span.max(1) as usize).min(cols - c);
                    let width: usize = grid_twip[c..c + span].iter().sum();
                    let mut tc = dx::TableCell::new()
                        .width(width, dx::WidthType::Dxa)
                        .vertical_merge(dx::VMergeType::Continue);
                    if span > 1 {
                        tc = tc.grid_span(span);
                    }
                    tc = self.apply_cell_border_fill(tc, table, cell);
                    cells.push(tc.add_paragraph(dx::Paragraph::new()));
                    c += span;
                } else {
                    cells.push(
                        dx::TableCell::new()
                            .width(grid_twip[c], dx::WidthType::Dxa)
                            .add_paragraph(dx::Paragraph::new()),
                    );
                    c += 1;
                }
            }
            let mut row = dx::TableRow::new(cells);
            // `row_sizes` 는 행별 셀 개수다. 행 높이는 그 행에서 시작하는 한 칸짜리 셀의
            // 높이(HWPUNIT)로 정하고, 글이 넘치면 Word 가 늘리도록 atLeast 로 싣는다.
            if let Some(h) = row_height_hwpunit(table, r) {
                row = row
                    .row_height(hwpunit_to_twip(h) as f32)
                    .height_rule(dx::HeightRule::AtLeast);
            }
            out_rows.push(row);
        }

        // 셀마다 테두리를 명시하므로 표 기본 테두리는 지운다.
        dx::Table::without_borders(out_rows)
            .set_grid(grid_twip.clone())
            .width(grid_twip.iter().sum(), dx::WidthType::Dxa)
            .layout(dx::TableLayoutType::Fixed)
            .margins(
                dx::TableCellMargins::new()
                    .margin_left(
                        hwpunit_to_twip(table.padding.left as i64).max(0) as usize,
                        dx::WidthType::Dxa,
                    )
                    .margin_right(
                        hwpunit_to_twip(table.padding.right as i64).max(0) as usize,
                        dx::WidthType::Dxa,
                    )
                    .margin_top(
                        hwpunit_to_twip(table.padding.top as i64).max(0) as usize,
                        dx::WidthType::Dxa,
                    )
                    .margin_bottom(
                        hwpunit_to_twip(table.padding.bottom as i64).max(0) as usize,
                        dx::WidthType::Dxa,
                    ),
            )
    }

    fn apply_cell_border_fill(
        &self,
        mut tc: dx::TableCell,
        table: &Table,
        cell: &crate::model::table::Cell,
    ) -> dx::TableCell {
        let fill_id = if cell.border_fill_id > 0 {
            cell.border_fill_id
        } else {
            table.border_fill_id
        };
        let Some(bs) = (fill_id as usize)
            .checked_sub(1)
            .and_then(|i| self.core.styles.border_styles.get(i))
        else {
            return tc;
        };
        tc = tc.set_borders(cell_borders(bs));
        if let Some(fill) = bs.fill_color {
            let hex = hex_color(fill);
            if hex != "ffffff" && hex != "FFFFFF" {
                tc = tc.shading(
                    dx::Shading::new()
                        .shd_type(dx::ShdType::Clear)
                        .color("auto")
                        .fill(hex),
                );
            }
        }
        tc
    }
}

// ── 순수 helper ─────────────────────────────────────────────────────

/// HWPUNIT(1/7200in) → twip(1/1440in)
fn hwpunit_to_twip(v: i64) -> i64 {
    (v as f64 / 5.0).round() as i64
}

/// HWP ColorRef(0x00BBGGRR) → OOXML `RRGGBB`
/// 문단에 줄 높이를 차지할 수 있는 개체(그림·표·도형·수식·양식)가 있는가.
fn has_inline_object(para: &Paragraph) -> bool {
    para.controls.iter().any(|c| {
        matches!(
            c,
            Control::Table(_)
                | Control::Shape(_)
                | Control::Picture(_)
                | Control::Equation(_)
                | Control::Form(_)
        )
    })
}

/// 행 `r` 의 높이(HWPUNIT): 그 행에서 시작하는 한 칸짜리(행 병합 없는) 셀 높이의 최댓값.
fn row_height_hwpunit(table: &Table, r: usize) -> Option<i64> {
    table
        .cells
        .iter()
        .filter(|c| c.row as usize == r && c.row_span <= 1 && c.height > 0)
        .map(|c| c.height as i64)
        .max()
}

fn hex_color(color: u32) -> String {
    let r = color & 0xFF;
    let g = (color >> 8) & 0xFF;
    let b = (color >> 16) & 0xFF;
    format!("{r:02X}{g:02X}{b:02X}")
}

/// 표 앞에 두는 쪽 나눔 전용 문단 — 줄 높이 1pt 로 거의 자리를 차지하지 않는다.
/// 표로 끝나는 구역을 닫을 sectPr 운반용 문단(높이를 최소로 줄인 빈 문단).
fn section_end_marker() -> dx::Paragraph {
    dx::Paragraph::new().size(2).line_spacing(
        dx::LineSpacing::new()
            .before(0)
            .after(0)
            .line_rule(dx::LineSpacingType::Exact)
            .line(20),
    )
}

fn page_break_marker() -> dx::Paragraph {
    dx::Paragraph::new()
        .page_break_before(true)
        .size(2)
        .line_spacing(
            dx::LineSpacing::new()
                .before(0)
                .after(0)
                .line_rule(dx::LineSpacingType::Exact)
                .line(20),
        )
}

/// HWP 탭 채움 종류(0=없음, 1=실선, 2=파선, 3=점선 …) → OOXML 탭 리더
fn tab_leader(fill_type: u8) -> dx::TabLeaderType {
    match fill_type {
        0 => dx::TabLeaderType::None,
        1 => dx::TabLeaderType::Underscore,
        2 => dx::TabLeaderType::Hyphen,
        _ => dx::TabLeaderType::Dot,
    }
}

/// HWP 테두리 굵기 인덱스(표 28) → mm
fn border_width_mm(index: u8) -> f64 {
    const MM: [f64; 16] = [
        0.1, 0.12, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.7, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0,
    ];
    MM[(index as usize).min(MM.len() - 1)]
}

fn cell_borders(bs: &ResolvedBorderStyle) -> dx::TableCellBorders {
    let positions = [
        dx::TableCellBorderPosition::Left,
        dx::TableCellBorderPosition::Right,
        dx::TableCellBorderPosition::Top,
        dx::TableCellBorderPosition::Bottom,
    ];
    let mut borders = dx::TableCellBorders::with_empty();
    for (i, pos) in positions.into_iter().enumerate() {
        let line = &bs.borders[i];
        let kind = match line.line_type {
            BorderLineType::None => continue,
            BorderLineType::Solid => dx::BorderType::Single,
            BorderLineType::Dash => dx::BorderType::Dashed,
            BorderLineType::Dot => dx::BorderType::Dotted,
            BorderLineType::Double => dx::BorderType::Double,
            _ => dx::BorderType::Single,
        };
        // OOXML 테두리 굵기 단위는 1/8pt, 유효 범위 2..=96
        let eighths = (border_width_mm(line.width) * 72.0 / 25.4 * 8.0).round() as usize;
        borders = borders.set(
            dx::TableCellBorder::new(pos)
                .border_type(kind)
                .size(eighths.clamp(2, 96))
                .color(hex_color(line.color)),
        );
    }
    borders
}

/// 글자 인덱스마다 그 글자 **앞**에 놓인 확장 제어 개수를 센다.
///
/// `char_offsets[i]` 는 i 번째 글자의 UTF-16 위치다. 앞 글자 끝과의 간격이 8 유닛의
/// 배수만큼 벌어져 있으면 그 자리에 확장 제어가 놓여 있다. 결과 길이는 `len + 1` 이며
/// 마지막 칸은 쓰지 않는다(문단 끝 제어는 호출자가 남은 제어로 처리한다).
fn control_char_slots(para: &Paragraph, len: usize) -> Vec<usize> {
    let mut slots = vec![0usize; len + 1];
    if para.char_offsets.len() < len {
        return slots;
    }
    let text: Vec<char> = para.text.chars().collect();
    let mut expected = 0u32;
    for (i, slot) in slots.iter_mut().enumerate().take(len) {
        let pos = para.char_offsets[i];
        if pos > expected {
            *slot = ((pos - expected) / EXTENDED_CONTROL_UNITS) as usize;
        }
        expected = pos + text.get(i).map(|c| c.len_utf16() as u32).unwrap_or(1);
    }
    // 문단 시작 위치를 다른 축으로 해석한 경우에도 제어 수를 넘지 않게 자른다.
    let total: usize = slots.iter().sum();
    if total > para.controls.len() {
        return vec![0usize; len + 1];
    }
    slots
}

/// 디코딩할 수 없는 그림의 형식 이름(사용자 안내용). 모르면 `None`.
fn image_kind(bytes: &[u8]) -> Option<&'static str> {
    // WMF: 배치 가능 헤더(D7 CD C6 9A) 또는 표준 헤더(01 00 09 00 / 02 00 09 00).
    if bytes.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A])
        || bytes.starts_with(&[0x01, 0x00, 0x09, 0x00])
        || bytes.starts_with(&[0x02, 0x00, 0x09, 0x00])
    {
        return Some("WMF");
    }
    // EMF: EMR_HEADER(1) 뒤 40바이트 위치의 " EMF" 서명.
    if bytes.len() >= 44
        && bytes.starts_with(&[0x01, 0x00, 0x00, 0x00])
        && &bytes[40..44] == b" EMF"
    {
        return Some("EMF");
    }
    None
}

fn image_format_name(fmt: image::ImageFormat) -> &'static str {
    fmt.extensions_str()
        .first()
        .copied()
        .map(|ext| match ext {
            "bmp" => "BMP",
            "jpg" | "jpeg" => "JPEG",
            "png" => "PNG",
            "gif" => "GIF",
            "tif" | "tiff" => "TIFF",
            _ => "그림",
        })
        .unwrap_or("그림")
}

/// 이미지 바이트를 PNG 로 맞춘다. docx-rs 는 미디어를 항상 `.png` 로 싣는다.
fn to_png(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory(bytes).ok()?;
    let (w, h) = (img.width(), img.height());
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some((bytes.to_vec(), w, h));
    }
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some((out.into_inner(), w, h))
}
