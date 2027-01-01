//! 앞 구역의 개요를 이어 번호가 바뀐 제목부터 저장 줄과 쪽 경계를 다시 잡는다 (문서 #746).
//!
//! 구역의 개요 정의가 앞 구역과 다르고 시작 번호가 0이면 한/글은 열 때 앞 구역의 번호를 잇는다.
//! 저장 줄은 그 구역만 따로 센 번호로 짠 것이라 한/글 2020 Print 는 그 제목의 줄을 다시 나누고
//! 뒤 본문의 쪽 경계도 다시 잡는다.
//! - 270쪽 "4. 시설 내 …": 저장 첫 줄은 "상관"에서 끝나지만 인쇄본은 "상관성"까지 담는다.
//! - 252쪽 "제2절 …" 뒤 본문: 저장 줄은 넷째 줄 뒤에서 쪽을 나누지만 다섯째 줄도 본문에 들어가고,
//!   인쇄본은 다섯째 줄까지 252쪽에 둔다.
//!
//! 개체가 있는 문단, 나누기와 쪽 나눔 조건이 있는 문단에서는 뒤 저장 좌표가 그대로 맞을 때만 고친다.
use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::page::PageAreas;
use crate::model::paragraph::{ColumnBreakType, LineSeg, Paragraph};
use crate::renderer::composer::{reflow_line_segs_in_stored_section, ParagraphBox};
use crate::renderer::page_layout::PageLayoutInfo;
use crate::renderer::style_resolver::{primary_font_name, ResolvedStyleSet};

const FIRST_LINE_TAGS: u32 = LineSeg::TAG_FIRST_LINE_OF_PAGE | LineSeg::TAG_FIRST_LINE_OF_COLUMN;

pub(super) fn refresh(document: &mut Document, styles: &ResolvedStyleSet, dpi: f64) {
    let profile = document.layout_profile();
    if !profile.hwp5_stored_pagination_layout() || profile.session_edited() {
        return;
    }
    let sections = crate::renderer::layout::outlines_renumbered_by_preceding_section(
        &document.sections,
        styles,
    );
    if sections.is_empty() {
        return;
    }
    let styles = &with_true_type_bold_human(styles);
    for (section_index, renumbered) in sections {
        let section = &mut document.sections[section_index];
        let page_def = &section.section_def.page_def;
        let column_def = super::DocumentCore::find_initial_column_def(&section.paragraphs);
        if column_def.column_count > 1 {
            continue;
        }
        let width = PageLayoutInfo::from_page_def(page_def, &column_def, dpi)
            .body_area
            .width;
        let body = PageAreas::from_page_def(page_def).body_area;
        let first = renumbered[0];
        if let Some(lines) = repaginate(
            &section.paragraphs[first..],
            &renumbered
                .iter()
                .map(|index| index - first)
                .collect::<Vec<_>>(),
            styles,
            body.bottom - body.top,
            width,
            dpi,
        ) {
            for (para, lines) in section.paragraphs[first..].iter_mut().zip(lines) {
                para.line_segs = lines;
            }
        }
    }
}

/// 한/글 2020 인쇄 환경은 `휴먼명조`를 TrueType으로 공급하므로 다시 나눈 줄의 굵은 한글은
/// 1.05em이 아니라 1em을 전진한다. 270쪽 제목의 첫 줄이 이 폭으로만 "상관성"까지 담는다.
fn with_true_type_bold_human(styles: &ResolvedStyleSet) -> ResolvedStyleSet {
    let mut styles = styles.clone();
    for style in styles.char_styles.iter_mut().filter(|style| style.bold) {
        for lang in 0..style.font_families_hft_fullwidth_dot.len() {
            let family = style.font_family_for_lang(lang);
            if matches!(
                primary_font_name(family).trim_matches(['\'', '"']),
                "휴먼명조" | "HumanMyeongJo"
            ) {
                style.font_families_hft_fullwidth_dot[lang] = false;
            }
        }
    }
    styles
}

/// 저장 줄 간격은 그대로 두고 쪽 경계만 다시 잡은 줄이다. 끝까지 고치지 못하면 그 앞까지다.
fn repaginate(
    paragraphs: &[Paragraph],
    renumbered: &[usize],
    styles: &ResolvedStyleSet,
    body_height: i32,
    width: f64,
    dpi: f64,
) -> Option<Vec<Vec<LineSeg>>> {
    let mut result: Vec<Vec<LineSeg>> = Vec::new();
    let mut accepted = 0;
    // 새 좌표 − 저장 좌표. 0이면 뒤 문단의 저장 좌표가 그대로 유효하다.
    let mut shift = 0;
    // 앞 줄의 저장 세로 위치와 새 줄 끝(줄 간격과 문단 간격 포함)이다.
    let mut previous: Option<(i32, i32)> = None;
    for (index, para) in paragraphs.iter().enumerate() {
        let style = styles.para_styles.get(para.para_shape_id as usize)?;
        let flows = para
            .controls
            .iter()
            .all(|control| matches!(control, Control::SectionDef(_) | Control::ColumnDef(_)))
            && (index == 0 || para.column_type == ColumnBreakType::None)
            && (index == 0 || !style.page_break_before)
            && !style.widow_orphan
            && !style.keep_with_next
            && !style.keep_lines
            && !para.line_segs.is_empty();
        if !flows {
            break;
        }
        let before = (style.spacing_before * 7200.0 / dpi).round() as i32;
        let after = (style.spacing_after * 7200.0 / dpi).round() as i32;
        let stored_first = para.line_segs[0].vertical_pos;
        let mut lines = if renumbered.contains(&index) {
            let mut fresh = para.clone();
            fresh.replace_line_segs(Vec::new());
            let frame = ParagraphBox::body_for_style(width, Some(style), dpi);
            reflow_line_segs_in_stored_section(&mut fresh, frame, styles, dpi);
            let origin = fresh.line_segs.first()?.vertical_pos;
            for line in &mut fresh.line_segs {
                line.vertical_pos += stored_first - origin;
            }
            fresh.line_segs
        } else {
            para.line_segs.clone()
        };
        for (line_index, line) in lines.iter_mut().enumerate() {
            let stored = line.vertical_pos;
            if let Some((stored_previous, end)) = previous {
                let next = end + if line_index == 0 { before } else { 0 };
                let new_page = if stored < stored_previous {
                    shift = next - stored;
                    next + line.line_height > body_height
                } else {
                    stored + shift + line.line_height > body_height
                };
                if new_page {
                    shift = -stored;
                }
                line.vertical_pos = stored + shift;
                if new_page {
                    line.tag |= FIRST_LINE_TAGS;
                } else {
                    line.tag &= !FIRST_LINE_TAGS;
                }
            }
            previous = Some((
                stored,
                line.vertical_pos + line.line_height + line.line_spacing,
            ));
        }
        // 줄 수가 바뀐 제목 뒤에서는 뒤 문단의 저장 좌표를 그 차이만큼 옮긴다.
        let stored_last = para.line_segs.last()?;
        let stored_end =
            stored_last.vertical_pos + stored_last.line_height + stored_last.line_spacing;
        let (_, end) = previous?;
        if renumbered.contains(&index) {
            shift = end - stored_end;
        }
        previous = Some((stored_last.vertical_pos, end + after));
        result.push(lines);
        if shift == 0 {
            accepted = result.len();
        }
    }
    if result.len() == paragraphs.len() {
        accepted = result.len();
    }
    result.truncate(accepted);
    (accepted > 0).then_some(result)
}
