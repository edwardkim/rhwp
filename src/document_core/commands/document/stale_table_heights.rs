//! 저장 뒤 칸 글이 바뀐 자리차지 표의 높이를 행에서 다시 구한다 (#10247).
//!
//! 칸 글을 바꾸면서 그 문단의 `linesegarray` 만 지운 HWPX 는 나머지 칸의 저장 줄과 표
//! 높이(`hp:sz`)를 예전 내용 그대로 지닌다. 한/글 2020 은 이런 표를 열 때 줄 없는 칸을 다시
//! 짜고, 표 높이를 행 높이 합으로 다시 구하며, 표 뒤 줄의 세로 위치도 줄어든 만큼 당긴다.
//!
//! ```text
//!   결재문서 36443652 머리 표     파일 sz   한/글 재저장 sz
//!   칸 선언 합 16312 + 로고 행 341   18476  →  16653   (뒤 문단 vpos 도 −1823)
//! ```
//!
//! 한/글 2020 재저장 대조(문서 37건): 모든 칸에 저장 줄이 있는 자리차지 표 88개는 선언이 행
//! 합보다 커도 `sz` 가 그대로이고, 저장 줄이 있는 칸과 없는 칸이 섞인 표만 다시 쓰였다. 그래서
//! 섞인 표만 고친다. 줄이 하나도 없는 표는 생성기가 쓴 선언 높이를 최소 높이로 지킨다(#2070).
//!
//! 행이 선언보다 큰 표는 조판이 이미 내용 높이로 키우므로 줄어드는 쪽만 다룬다.
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{TextWrap, VertAlign, VertRelTo};
use crate::model::table::Table;
use crate::renderer::height_measurer::HeightMeasurer;
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::{para_has_no_stored_line_segs, px_to_hwpunit};

/// 저장 좌표와 저장 개체 상자는 같은 HWPUNIT 격자에 있다. 반올림 한 눈금만 허용한다.
const SAME_POSITION_HU: i32 = 2;

/// 본문 쪽 위 기준 세로 구간 `[top, bottom)`.
struct Band {
    top: i32,
    bottom: i32,
}

impl DocumentCore {
    pub(super) fn refresh_stale_table_heights(&mut self) {
        let profile = self.effective_layout_profile();
        if !profile.hwpx_stored_layout() || profile.session_edited() {
            return;
        }
        let measurer = self.table_content_measurer();
        for section in &mut self.document.sections {
            for index in 0..section.paragraphs.len() {
                for control in 0..section.paragraphs[index].controls.len() {
                    let Control::Table(table) = &mut section.paragraphs[index].controls[control]
                    else {
                        continue;
                    };
                    let Some(removed) = refresh_height(table, &measurer, &self.styles, self.dpi)
                    else {
                        continue;
                    };
                    let advance = i32::from(table.outer_margin_top)
                        .saturating_add(i32::from(table.outer_margin_bottom))
                        .saturating_add(table.common.height as i32)
                        .saturating_add(removed);
                    pull_following_lines(
                        &mut section.paragraphs,
                        index,
                        advance,
                        removed,
                        &self.styles,
                        self.dpi,
                    );
                }
            }
        }
    }
}

/// 저장 줄이 있는 칸 문단과 없는 칸 문단이 섞였는가.
fn cell_lines_partly_dropped(table: &Table) -> bool {
    let mut paragraphs = table.cells.iter().flat_map(|cell| &cell.paragraphs);
    paragraphs
        .next()
        .map(para_has_no_stored_line_segs)
        .is_some_and(|first| paragraphs.any(|para| para_has_no_stored_line_segs(para) != first))
}

/// 표 높이를 행 높이 합으로 고치고 줄어든 양을 돌려준다.
fn refresh_height(
    table: &mut Table,
    measurer: &HeightMeasurer,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let declared = i32::try_from(table.common.height).ok()?;
    if table.common.treat_as_char
        || table.common.size_protect
        || table.common.text_wrap != TextWrap::TopAndBottom
        || !cell_lines_partly_dropped(table)
    {
        return None;
    }
    // 선언 높이를 비우고 재면 행은 칸 선언과 내용만으로 정해진다.
    table.common.height = 0;
    let measured = measurer.measure_table(table, 0, 0, styles);
    table.common.height = declared as u32;
    let body = px_to_hwpunit(*measured.cumulative_heights.last()?, dpi)
        .saturating_add(table.outer_cell_spacing_hu());
    let removed = declared - body;
    if body <= 0 || removed <= SAME_POSITION_HU {
        return None;
    }
    table.sync_ctrl_height(body as u32);
    Some(removed)
}

/// 쪽에 고정된 자리차지 표의 구간. 흐름이 당겨져도 움직이지 않고 줄을 아래로 민다.
fn page_fixed_band(control: &Control) -> Option<Band> {
    let Control::Table(table) = control else {
        return None;
    };
    let common = &table.common;
    if common.treat_as_char
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Page
        || common.vert_align != VertAlign::Top
        || common.vertical_offset == 0
    {
        return None;
    }
    // 쪽 기준 오프셋은 바깥여백의 바깥쪽 끝이다.
    let top = common.vertical_offset as i32;
    Some(Band {
        top,
        bottom: top
            .saturating_add(i32::from(table.outer_margin_top))
            .saturating_add(common.height as i32)
            .saturating_add(i32::from(table.outer_margin_bottom)),
    })
}

/// 표 뒤 저장 줄을 줄어든 만큼 당긴다. 저장 위치가 되돌아가면 새 쪽이므로 멈춘다.
///
/// `advance` 는 고치기 전 표가 흐름에서 차지한 높이다. 앵커 문단의 줄은 표를 지나 놓인
/// 것만 당긴다 — 표보다 위에 있는 앵커 글은 표 높이와 무관하다.
fn pull_following_lines(
    paragraphs: &mut [Paragraph],
    anchor: usize,
    advance: i32,
    removed: i32,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let spacing = |para: &Paragraph, before: bool| {
        styles
            .para_styles
            .get(usize::from(para.para_shape_id))
            .map_or(0, |style| {
                let px = if before {
                    style.spacing_before
                } else {
                    style.spacing_after
                };
                px_to_hwpunit(px, dpi)
            })
    };
    let anchor_first = paragraphs[anchor].line_segs.first().map(|s| s.vertical_pos);
    let anchor_top = anchor
        .checked_sub(1)
        .and_then(|previous| paragraphs[previous].line_segs.last())
        .map(|line| line.vertical_pos + line.line_height + line.line_spacing)
        .filter(|end| anchor_first.is_some_and(|first| first >= *end))
        .unwrap_or(0);
    let mut bands = Vec::new();
    let mut previous: Option<(i32, i32, i32)> = None; // (저장 위치, 새 위치, 줄 높이 + 줄 간격)
    let mut gap_after = 0;
    for index in anchor..paragraphs.len() {
        bands.extend(
            paragraphs[index]
                .controls
                .iter()
                .filter_map(page_fixed_band),
        );
        let mut gap = gap_after + spacing(&paragraphs[index], true);
        gap_after = spacing(&paragraphs[index], false);
        let para = &mut paragraphs[index];
        if para_has_no_stored_line_segs(para) {
            continue;
        }
        for (line_index, line) in para.line_segs.iter_mut().enumerate() {
            let stored = line.vertical_pos;
            let mut moved = match previous {
                None if index == anchor && stored < anchor_top + advance => {
                    continue;
                }
                None => stored - removed,
                Some((previous_stored, _, _)) if stored <= previous_stored => return,
                // 고정 표 아래로 밀렸던 줄은 앞 줄에 이어 다시 놓아 본다.
                Some((_, previous_new, pitch))
                    if bands
                        .iter()
                        .any(|band| (stored - band.bottom).abs() <= SAME_POSITION_HU) =>
                {
                    previous_new + pitch + gap
                }
                Some((previous_stored, previous_new, _)) => previous_new + stored - previous_stored,
            };
            for band in &bands {
                if moved < band.bottom && moved + line.line_height > band.top {
                    moved = band.bottom;
                }
            }
            previous = Some((stored, moved, line.line_height + line.line_spacing));
            gap = 0;
            line.vertical_pos = moved;
            if let Some(source) = para
                .source_line_seg_vertical_pos
                .as_mut()
                .and_then(|positions| positions.get_mut(line_index))
            {
                *source += moved - stored;
            }
        }
    }
}
