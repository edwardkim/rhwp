//! 편집으로 높이가 바뀐 글자처럼 취급 표의 크기와 그 표가 놓인 본문 저장 줄을 맞춘다.
//!
//! 한컴은 칸 높이(cellSz)는 그대로 두고 표 높이(sz)를 행 내용으로 다시 정한다. 표가 놓인
//! 저장 줄도 같은 차이만큼 키우거나 줄이고, 그 뒤 줄과 뒤 문단의 vpos를 같은 차이만큼
//! 옮긴다. 표 앞 줄(구역·단 정의만 든 줄 등)과 문단 사이 간격은 저장값 그대로 둔다.
//! 저장 줄이 옛 높이로 남으면 그 줄을 쓰는 배치가 표를 거절하고, 다시 열면 뒤 문단이
//! 옛 줄 끝으로 올라붙는다. 높이는 쪽 나누기가 잰 값을 쓰고, 줄을 고치면 쪽을 다시 나눈다.
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::model::document::Document;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::shape::{TextWrap, VertRelTo};
use crate::renderer::composer::{line_flow_advance_hu, paragraph_flow_end};
use crate::renderer::layout::control_line_seg_index;
use crate::renderer::pagination::{PageContent, PageItem};
use crate::renderer::render_tree::{RenderNode, RenderNodeType};
use crate::renderer::{hwpunit_to_px, px_to_hwpunit};

/// px 왕복 반올림 오차는 높이 변화로 보지 않는다.
const ROUNDING_HU: i64 = 10;

/// 고치는 중인 글자처럼 취급 그림·도형의 자리와 고치기 전 점유 크기(HU).
/// `owner`는 그 개체가 든 문단까지의 칸 경로이고, 본문 개체면 비어 있다.
pub(crate) struct InlineObject {
    section: usize,
    paragraph: usize,
    owner: Vec<(usize, usize, usize)>,
    control: usize,
    size: (i32, i32),
}

/// 직전 쪽 나누기 측정과 비교할 표: (구역, 문단, 컨트롤, 직전 측정 높이 px).
pub(crate) type TacHostRowCandidate = (usize, usize, usize, f64);

/// 저장 사본에서 고칠 쪽 시작 자리.
#[derive(Default)]
pub(crate) struct ShiftedPageStarts {
    /// 옮긴 문단의 첫 줄에서 시작하는 쪽: (구역, 문단, 앞 쪽에서 넘어온 그림 아래에 놓인 자리).
    paragraphs: Vec<(usize, usize, Option<i32>)>,
    /// 옮긴 문단의 중간 줄에 고칠 쪽 시작이 있는가.
    rows: bool,
    /// 구역마다 편집에서 밀린 쪽인가. 이동은 옛 쪽 경계에서 멈추지만 그 뒤 쪽들의 시작 자리도 바뀐다.
    displaced: Vec<Vec<bool>>,
    /// 앞 쪽에서 나뉜 표의 마지막 조각 뒤에 놓인 문단.
    table_followers: Vec<TableFollower>,
    /// 밀려서 행 중간에서 나뉜 표에 새 쪽 시작을 적어야 하는가.
    split_tables: bool,
}

/// 표의 자리: (구역, 문단, 개체).
pub(crate) type SplitTables = std::collections::BTreeMap<(usize, usize, usize), SplitAt>;

/// 편집으로 밀려 나뉘는 자리가 바뀐 표의 첫 조각이 끝나는 자리.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SplitAt {
    /// 행과 행 사이.
    RowEnd,
    /// 행 중간. 칸에 쪽 시작을 적어야 같은 자리에서 나뉜다.
    InsideRow,
}

/// 나뉜 표의 마지막 조각과 같은 쪽에 놓인 뒤 문단.
struct TableFollower {
    section: usize,
    /// 표가 달린 문단.
    host: usize,
    para: usize,
    /// 그 문단 첫 줄이 놓인 자리. 쪽 위에서 잰 HWPUNIT이다.
    top: i32,
}

impl ShiftedPageStarts {
    pub(crate) fn is_empty(&self) -> bool {
        self.paragraphs.is_empty()
            && !self.rows
            && self.table_followers.is_empty()
            && !self.split_tables
    }
}

/// 한 단짜리 쪽에 놓인 글 문단 조각.
struct PlacedRows {
    para_idx: usize,
    /// 문단 전체면 None.
    lines: Option<std::ops::Range<usize>>,
    /// 앞 쪽에서 넘어온 쪽의 첫 항목인가.
    opens_page: bool,
}

impl PlacedRows {
    /// 옮긴 문단이 이 쪽에 놓은 저장 줄. 화면의 줄이 저장 줄보다 많으면 줄 번호로 자리를 찾을 수 없다.
    fn rows(&self, paragraphs: &[Paragraph], displaced: bool) -> Option<std::ops::Range<usize>> {
        let para = paragraphs.get(self.para_idx)?;
        let rows = self.lines.clone().unwrap_or(0..para.line_segs.len());
        ((displaced || para.stored_flow_shifted) && rows.end <= para.line_segs.len())
            .then_some(rows)
    }

    fn needs_writing(&self, paragraphs: &[Paragraph], displaced: bool) -> bool {
        let Some(rows) = self.rows(paragraphs, displaced) else {
            return false;
        };
        let para = &paragraphs[self.para_idx];
        (self.opens_page && rows.start > 0 && continued_row(para, rows.start).is_some())
            || (rows.start + 1..rows.end).any(|row| stale_row_origin(para, row).is_some())
    }
}

/// 글자처럼 취급해 문단의 줄에 든 개체를 뺀 쪽 항목. 이런 개체는 문단 항목 뒤에 따로 놓이지만 자리는
/// 줄이 이미 차지한다.
fn flow_items<'a>(
    column: &'a crate::renderer::pagination::ColumnContent,
    paragraphs: &[Paragraph],
) -> Vec<&'a PageItem> {
    column
        .items
        .iter()
        .filter(|item| {
            !matches!(item, PageItem::Shape { para_index, control_index, .. }
                if paragraphs
                    .get(*para_index)
                    .and_then(|para| para.controls.get(*control_index))
                    .is_some_and(crate::model::control::Control::is_treat_as_char_object))
        })
        .collect()
}

/// 한 단짜리 쪽에 놓인 글 문단 조각을 문서 순서로 준다.
fn placed_rows_on(
    page: &PageContent,
    follows_page: bool,
    paragraphs: &[Paragraph],
) -> Vec<PlacedRows> {
    let items = match page.column_contents.as_slice() {
        [column] => column.items.as_slice(),
        _ => &[],
    };
    let place = |(index, item): (usize, &PageItem)| {
        let (para_idx, lines) = match *item {
            PageItem::FullParagraph { para_index } => (para_index, None),
            PageItem::PartialParagraph {
                para_index,
                start_line,
                end_line,
            } => (para_index, Some(start_line..end_line)),
            PageItem::Shape { .. } if index == 0 => {
                let (para, row) = inline_object_row(item, paragraphs)?;
                (para, Some(row..row + 1))
            }
            _ => return None,
        };
        Some(PlacedRows {
            para_idx,
            lines,
            opens_page: follows_page && index == 0,
        })
    };
    items.iter().enumerate().filter_map(place).collect()
}

/// 글자처럼 취급한 도형 항목이 놓인 (문단, 줄). 도형만 있는 줄은 문단 항목 없이 도형으로만 나온다.
fn inline_object_row(item: &PageItem, paragraphs: &[Paragraph]) -> Option<(usize, usize)> {
    let PageItem::Shape {
        para_index,
        control_index,
        ..
    } = *item
    else {
        return None;
    };
    let para = paragraphs.get(para_index)?;
    para.controls
        .get(control_index)?
        .is_treat_as_char_object()
        .then(|| control_line_seg_index(para, control_index))
        .flatten()
        .map(|row| (para_index, row))
}

/// 쪽을 다시 나누는 동안 새 쪽을 연 줄(구역, 문단, 줄).
pub(crate) type OpenedPages = std::collections::HashSet<(usize, usize, usize)>;

impl DocumentCore {
    /// 편집 대상이 알려진 경우 구역을 다시 조합하기 전에 그 표의 직전 측정값만 보관한다.
    pub(crate) fn tac_host_row_candidate(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
    ) -> Option<TacHostRowCandidate> {
        let control = self
            .document
            .sections
            .get(section_idx)?
            .paragraphs
            .get(para_idx)?
            .controls
            .get(control_idx)?;
        if !matches!(control, Control::Table(table) if table.common.treat_as_char) {
            return None;
        }
        let previous = self
            .measured_sections
            .get(section_idx)?
            .get_measured_table(para_idx, control_idx)?;
        Some((section_idx, para_idx, control_idx, previous.total_height))
    }

    /// 캡션 글을 고치기 직전에 부른다. `path` 끝 마디가 그림이나 도형의 캡션일 때만 적는다.
    pub(crate) fn remember_caption_host(
        &mut self,
        section: usize,
        paragraph: usize,
        path: &[(usize, usize, usize)],
    ) {
        let Some((&(control, cell, _), owner)) = path.split_last() else {
            return;
        };
        let caption = match self.inline_object_host(section, paragraph, owner) {
            Some(host) => match host.controls.get(control) {
                Some(Control::Picture(_)) => true,
                Some(Control::Shape(_)) => cell == super::TABLE_CAPTION_CELL_SENTINEL,
                _ => false,
            },
            None => false,
        };
        if caption {
            self.remember_inline_object(section, paragraph, owner, control);
        }
    }

    /// 글자처럼 취급 그림·도형을 고치기 직전에 부른다. 한 편집이 같은 개체를 여러 번 만지면
    /// 처음 크기를 지킨다.
    pub(crate) fn remember_inline_object(
        &mut self,
        section: usize,
        paragraph: usize,
        owner: &[(usize, usize, usize)],
        control: usize,
    ) {
        let Some(size) = self.inline_object_size(section, paragraph, owner, control) else {
            return;
        };
        if self.inline_object.as_ref().is_some_and(|object| {
            (object.section, object.paragraph, object.control) == (section, paragraph, control)
                && object.owner == owner
        }) {
            return;
        }
        self.sync_inline_object();
        self.inline_object = Some(InlineObject {
            section,
            paragraph,
            owner: owner.to_vec(),
            control,
            size,
        });
    }

    /// 고친 개체의 점유 크기가 달라졌으면(캡션 줄 수가 바뀐 때 등) 그 개체가 놓인 글줄을 다시
    /// 잡는다. 옛 높이로 남은 줄은 개체를 줄 위로 밀어 올리고 뒤 문단이 캡션에 겹친다.
    pub(crate) fn sync_inline_object(&mut self) {
        let Some(InlineObject {
            section,
            paragraph,
            owner,
            control,
            size,
        }) = self.inline_object.take()
        else {
            return;
        };
        if self
            .inline_object_size(section, paragraph, &owner, control)
            .is_none_or(|now| now == size)
        {
            return;
        }
        if let Some(&(_, _, inner)) = owner.last() {
            self.reflow_cell_paragraph_by_path(section, paragraph, &owner, inner);
            self.recalculate_cell_paragraph_vpos_by_path(section, paragraph, &owner, inner, None);
        } else {
            let stored_end =
                paragraph_flow_end(&self.document.sections[section].paragraphs[paragraph]);
            self.reflow_paragraph(section, paragraph);
            let hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos(
                &mut self.document.sections[section].paragraphs,
                paragraph,
                None,
                stored_end,
                &self.styles,
                self.dpi,
                hwp3_layout,
            );
        }
        self.document.sections[section].raw_stream = None;
        self.recompose_section(section);
    }

    fn inline_object_host(
        &self,
        section: usize,
        paragraph: usize,
        owner: &[(usize, usize, usize)],
    ) -> Option<&Paragraph> {
        if owner.is_empty() {
            self.document
                .sections
                .get(section)?
                .paragraphs
                .get(paragraph)
        } else {
            self.resolve_paragraph_by_path(section, paragraph, owner)
                .ok()
        }
    }

    pub(crate) fn inline_object_size(
        &self,
        section: usize,
        paragraph: usize,
        owner: &[(usize, usize, usize)],
        control: usize,
    ) -> Option<(i32, i32)> {
        let control = self
            .inline_object_host(section, paragraph, owner)?
            .controls
            .get(control)?;
        matches!(control, Control::Picture(_) | Control::Shape(_))
            .then(|| crate::renderer::composer::inline_control_size_hwp(control))
            .flatten()
    }

    /// 이번 쪽 나누기에서 다시 잴, 바뀐 문단의 글자처럼 취급 표와 직전 측정 높이.
    /// 구역 전체를 다시 재면 바뀐 문단을 알 수 없으므로, 이 세션에서 칸의 줄을 다시 짰고
    /// 높이 0인 행이 있어 저장 격자로 행을 다시 푸는 표만 넣는다. 그 밖의 표는 중첩 표를
    /// 나누기만 해도 다시 잰 높이가 저장 높이보다 작을 수 있어 저장 높이를 지킨다.
    pub(crate) fn tac_host_row_candidates(&self) -> Vec<TacHostRowCandidate> {
        let mut candidates = Vec::new();
        for (section_idx, dirty) in self.dirty_paragraphs.iter().enumerate() {
            let (Some(section), Some(measured)) = (
                self.document.sections.get(section_idx),
                self.measured_sections.get(section_idx),
            ) else {
                continue;
            };
            let dirty = dirty.as_deref();
            for (para_idx, para) in section.paragraphs.iter().enumerate() {
                if dirty.is_some_and(|bits| !bits.get(para_idx).copied().unwrap_or(false)) {
                    continue;
                }
                for (control_idx, control) in para.controls.iter().enumerate() {
                    let Control::Table(table) = control else {
                        continue;
                    };
                    if !table.common.treat_as_char {
                        continue;
                    }
                    if let Some(previous) = measured.get_measured_table(para_idx, control_idx) {
                        if dirty.is_none()
                            && !(table.has_edited_cell_lines()
                                && previous.row_heights.contains(&0.0))
                        {
                            continue;
                        }
                        candidates.push((
                            section_idx,
                            para_idx,
                            control_idx,
                            previous.total_height,
                        ));
                    }
                }
            }
        }
        candidates
    }

    /// 쪽 나누기가 방금 잰 높이가 직전과 달라진 표의 저장 줄을 맞춘다. 바꾼 것이 있으면 true다.
    /// 쪽 나누기와 같은 측정값을 쓰므로, 다시 쪽을 나누면 저장 줄 경로가 표를 받아들인다.
    pub(crate) fn sync_tac_host_rows(&mut self, candidates: &[TacHostRowCandidate]) -> bool {
        let rounding = hwpunit_to_px(ROUNDING_HU as i32, self.dpi);
        let mut changed = false;
        for &(section_idx, para_idx, control_idx, previous) in candidates {
            let Some(current) = self
                .measured_sections
                .get(section_idx)
                .and_then(|section| section.get_measured_table(para_idx, control_idx))
                .map(|table| table.total_height)
            else {
                continue;
            };
            if (current - previous).abs() <= rounding {
                continue;
            }
            changed |= self.sync_tac_host_row(section_idx, para_idx, control_idx, current);
        }
        changed
    }

    /// 표 줄을 맞추며 옮긴 문단이 지금 쪽 나누기에서 한 단짜리 쪽 맨 앞에 놓였는데 저장 줄은
    /// 앞 쪽에 이어 있는 자리. 문단 중간 줄에서 쪽이 바뀌는 자리가 있는지도 함께 본다.
    pub(crate) fn shifted_page_starts(&self) -> ShiftedPageStarts {
        let mut found = ShiftedPageStarts::default();
        found.split_tables = !self.moved_split_tables().is_empty();
        let mut first_page = 0;
        for (section_idx, result) in self.pagination.iter().enumerate() {
            let Some(section) = self.document.sections.get(section_idx) else {
                break;
            };
            let paragraphs = &section.paragraphs;
            let displaced = self.displaced_pages(&result.pages, paragraphs);
            for (page_idx, page) in result.pages.iter().enumerate() {
                if displaced[page_idx] {
                    found.table_followers.extend(self.table_follower(
                        page,
                        section_idx,
                        first_page + page_idx,
                    ));
                }
                found.rows |= placed_rows_on(page, page_idx > 0, paragraphs)
                    .iter()
                    .any(|item| item.needs_writing(paragraphs, displaced[page_idx]));
                let Some(previous) = page_idx.checked_sub(1).map(|index| &result.pages[index])
                else {
                    continue;
                };
                if let Some((para_idx, bottom)) =
                    self.start_below_carried_table(previous, page, paragraphs)
                {
                    if continues_previous(paragraphs, para_idx).is_some() {
                        found.paragraphs.push((section_idx, para_idx, Some(bottom)));
                    }
                    continue;
                }
                // 글줄은 앞 쪽에 남고 자기 표만 넘어온 문단은 이 쪽에서 시작하지 않는다.
                let Some(para_idx) = page_start_paragraph(page, paragraphs)
                    .filter(|&index| !self.keeps_first_line(previous, paragraphs, index))
                else {
                    continue;
                };
                // 이 쪽 뒤쪽에서만 편집했고 다음 문단의 자리가 되돌아가 있으면, 표만 넘어온 쪽 경계가 이미 적혀 있다.
                let shifted = paragraphs
                    .get(para_idx)
                    .is_some_and(|para| para.stored_flow_shifted);
                let start_moved = displaced[page_idx - 1] || shifted;
                if next_rewinds(paragraphs, para_idx)
                    && (!start_moved || page_opens_with_detached_table(page, paragraphs, self.dpi))
                {
                    continue;
                }
                // 앞 쪽에 이어 있지 않아도, 이제 이 쪽에 없는 그림 아래에 적힌 채면 쪽 위로 고친다.
                if displaced[page_idx]
                    && !opens_with_carried_band(page, paragraphs)
                    && stored_below_departed_picture(page, paragraphs, para_idx).is_some()
                    && reads_as_page_start(paragraphs, para_idx)
                {
                    found.paragraphs.push((section_idx, para_idx, None));
                    continue;
                }
                if (displaced[page_idx] || shifted)
                    && continues_previous(paragraphs, para_idx).is_some()
                    && reads_as_page_start(paragraphs, para_idx)
                {
                    let below_carried = carried_picture_bottom(page, paragraphs).or_else(|| {
                        opens_with_carried_band(page, paragraphs)
                            .then(|| {
                                let tree = self
                                    .build_page_tree(u32::try_from(first_page + page_idx).ok()?)
                                    .ok()?;
                                let line = body_line_top(&tree.root, section_idx, para_idx)?;
                                Some(px_to_hwpunit(line - page.layout.body_area.y, self.dpi))
                            })
                            .flatten()
                    });
                    found
                        .paragraphs
                        .push((section_idx, para_idx, below_carried));
                }
            }
            found.displaced.push(displaced);
            first_page += result.pages.len();
        }
        found
    }

    /// `index` 문단의 첫 글줄이 이 쪽에 남는가. 쪽 끝에 붙여 둔 빈 글줄이라도 본문 아래로 넘치면 한글은 그
    /// 글줄부터 다음 쪽에 둔다.
    fn keeps_first_line(&self, page: &PageContent, paragraphs: &[Paragraph], index: usize) -> bool {
        let overflows = || {
            let [column] = page.column_contents.as_slice() else {
                return false;
            };
            let height = i64::from(px_to_hwpunit(page.layout.body_area.height, self.dpi));
            column.items.last().is_some_and(|item| {
                item.para_index() == index
                    && matches!(
                        item,
                        PageItem::FullParagraph { .. }
                            | PageItem::PartialParagraph { start_line: 0, .. }
                    )
            }) && page_flow_extent(column, paragraphs, height, self.dpi)
                .is_some_and(|extent| extent.overflows)
        };
        // 표 옆으로 글이 올라간 쪽은 저장 위치의 간격이 화면보다 넓다. 그려진 줄이 본문 안에 있으면 남는다.
        let drawn_inside = || {
            let first_page: usize = self
                .pagination
                .iter()
                .take(page.section_index)
                .map(|result| result.pages.len())
                .sum();
            let tree = self
                .build_page_tree(u32::try_from(first_page + page.page_index as usize).ok()?)
                .ok()?;
            let top = body_line_top(&tree.root, page.section_index, index)?;
            let line = paragraphs.get(index)?.line_segs.first()?;
            let body = &page.layout.body_area;
            Some(top + hwpunit_to_px(line.line_height, self.dpi) <= body.y + body.height + 0.5)
        };
        holds_paragraph(page, index) && (!overflows() || drawn_inside() == Some(true))
    }

    /// 편집으로 밀려 쪽 끝에서 나뉜 표: (구역, 문단, 개체). 행 중간에서 나뉜 표는 둘로 나뉘었고 칸에 쪽
    /// 시작이 없는 것만 고른다. 한컴은 다음 쪽으로 넘어간 칸 줄의 위치를 0부터 다시 적는다. 그 자리가 없으면 다시 열 때 한 쪽에 있던
    /// 표로 읽어 통째로 다음 쪽에 넘긴다. 한 쪽보다 긴 표는 통째로 넘어갈 수 없으므로 보지 않는다. 여러 행에 걸친 칸이
    /// 있는 행은 자른 자리를 적으면 걸친 행을 한 묶음으로 나누므로 적지 않는다.
    pub(crate) fn moved_split_tables(&self) -> SplitTables {
        let mut found = SplitTables::new();
        for (section_idx, result) in self.pagination.iter().enumerate() {
            let Some(section) = self.document.sections.get(section_idx) else {
                break;
            };
            let paragraphs = &section.paragraphs;
            if !paragraphs.iter().any(|para| para.stored_flow_shifted) {
                continue;
            }
            let displaced = self.displaced_pages(&result.pages, paragraphs);
            let mut pieces = std::collections::BTreeMap::<
                (usize, usize),
                (usize, Option<(usize, SplitAt)>),
            >::new();
            for (page, displaced) in result.pages.iter().zip(displaced) {
                for item in page.column_contents.iter().flat_map(|column| &column.items) {
                    let PageItem::PartialTable {
                        para_index,
                        control_index,
                        is_continuation,
                        end_row,
                        end_cut,
                        ..
                    } = item
                    else {
                        continue;
                    };
                    let (count, cut) = pieces.entry((*para_index, *control_index)).or_default();
                    *count += 1;
                    if displaced && !*is_continuation {
                        let at = if end_cut.is_empty() {
                            SplitAt::RowEnd
                        } else {
                            SplitAt::InsideRow
                        };
                        *cut = end_row.checked_sub(1).map(|row| (row, at));
                    }
                }
            }
            found.extend(
                pieces
                    .into_iter()
                    .filter_map(|((para, control), (count, cut))| {
                        let (row, at) = cut.filter(|_| count > 1)?;
                        let Some(Control::Table(table)) =
                            paragraphs.get(para)?.controls.get(control)
                        else {
                            return None;
                        };
                        let spanned = || {
                            table.cells.iter().any(|cell| {
                                cell.row_span > 1
                                    && (usize::from(cell.row)
                                        ..usize::from(cell.row) + usize::from(cell.row_span))
                                        .contains(&row)
                            })
                        };
                        (at == SplitAt::RowEnd
                            || (count == 2 && !spanned() && !holds_cell_page_origin(table)))
                        .then_some(((section_idx, para, control), at))
                    }),
            );
        }
        found
    }

    /// 쪽이 앞 쪽에서 나뉜 표의 마지막 조각으로 시작하면 그 뒤에서 처음 글줄이 놓인 문단.
    fn table_follower(
        &self,
        page: &PageContent,
        section: usize,
        page_num: usize,
    ) -> Option<TableFollower> {
        let [column] = page.column_contents.as_slice() else {
            return None;
        };
        let (
            PageItem::PartialTable {
                para_index: host,
                is_continuation: true,
                ..
            },
            following,
        ) = column.items.split_first()?
        else {
            return None;
        };
        let paragraphs = &self.document.sections.get(section)?.paragraphs;
        // 옛 쪽 경계를 넘으면 저장 위치가 한 흐름이 아니다.
        let mut candidates = Vec::new();
        let mut split_again = Vec::new();
        let mut previous = None;
        for item in following {
            let (para, row) = match *item {
                PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
                    (para_index, 0)
                }
                PageItem::PartialParagraph {
                    para_index,
                    start_line,
                    ..
                } => (para_index, start_line),
                // 앞 표의 마지막 조각 아래에서 시작해 또 나뉜 표.
                PageItem::PartialTable {
                    para_index,
                    is_continuation: false,
                    ..
                } => {
                    split_again.push(para_index);
                    (para_index, 0)
                }
                PageItem::PartialTable { .. } | PageItem::Shape { .. } => continue,
                _ => return None,
            };
            let line = paragraphs.get(para)?.line_segs.get(row)?.vertical_pos;
            // 표가 달린 문단의 글줄이 표 아래에 있으면 그 글줄이 마지막 조각을 따른다.
            if para < *host || previous.is_some_and(|previous| line < previous) {
                return None;
            }
            previous = Some(line);
            if row == 0 {
                candidates.push(para);
            }
        }
        if candidates.is_empty() {
            return None;
        }
        let tree = self.build_page_tree(u32::try_from(page_num).ok()?).ok()?;
        let bottom = body_table_bottom(&tree.root, section, *host)?;
        candidates.into_iter().find_map(|para| {
            let line = body_line_top(&tree.root, section, para).or_else(|| {
                split_again
                    .contains(&para)
                    .then(|| self.textless_host_top(&tree.root, section, para))?
            })?;
            // 표 옆이나 위에 놓인 글은 표의 끝을 말해 주지 않는다.
            (line + 1.0 >= bottom).then(|| TableFollower {
                section,
                host: *host,
                para,
                top: px_to_hwpunit(line - page.layout.body_area.y, self.dpi),
            })
        })
    }

    /// 글 없이 표 하나만 달린 문단의 줄이 놓일 자리(px). 표는 이 줄에서 세로 위치와 바깥 여백만큼 아래에 놓인다.
    fn textless_host_top(&self, root: &RenderNode, section: usize, para: usize) -> Option<f64> {
        let host = self.document.sections.get(section)?.paragraphs.get(para)?;
        let [Control::Table(table)] = host.controls.as_slice() else {
            return None;
        };
        let offset = i32::try_from(table.common.vertical_offset).ok()?;
        let lead = offset.saturating_add(i32::from(table.outer_margin_top));
        Some(body_table_top(root, section, para)? - hwpunit_to_px(lead, self.dpi))
    }

    /// 쪽마다 편집에서 밀린 쪽인가.
    fn displaced_pages(&self, pages: &[PageContent], paragraphs: &[Paragraph]) -> Vec<bool> {
        let mut displaced = false;
        pages
            .iter()
            .map(|page| {
                displaced = self.page_is_displaced(page, paragraphs, displaced);
                displaced
            })
            .collect()
    }

    /// 저장 사본에서 그 문단부터 쪽 원점 좌표로 적는다. 한컴은 쪽 첫 문단의 첫 줄 vpos를 그
    /// 문단 위 간격으로 적는다. 앞 쪽에 잇는 저장 줄이 남으면 다시 열 때 저장 사다리를 따르는
    /// 조판이 그 문단을 앞 쪽에 둔다. 편집 중인 저장 줄은 이어 둔 채라 다음 편집도 쪽을 새로
    /// 나눈다(쪽 원점을 편집 중에 적으면 표가 더 자랄 때 그 자리가 강제 쪽 나눔으로 남는다).
    pub(crate) fn write_page_starts(&self, document: &mut Document, starts: &ShiftedPageStarts) {
        let mut opened = Vec::new();
        for &(section_idx, para_idx, below_carried) in &starts.paragraphs {
            let Some(paragraphs) = document
                .sections
                .get_mut(section_idx)
                .map(|section| &mut section.paragraphs)
            else {
                continue;
            };
            let page = self.pagination.get(section_idx).and_then(|result| {
                result
                    .pages
                    .iter()
                    .find(|page| page_start_paragraph(page, paragraphs) == Some(para_idx))
            });
            let departed = page
                .filter(|_| below_carried.is_none())
                .and_then(|page| stored_below_departed_picture(page, paragraphs, para_idx));
            if !self.open_page_at(paragraphs, para_idx, below_carried)
                && !departed.is_some_and(|line| {
                    self.move_page_start(paragraphs, para_idx, line, line, None)
                })
            {
                continue;
            }
            opened.push((section_idx, para_idx));

            // If the edited paragraph flow moved material onto a new page
            // before its former start, the old zero must not open a second
            // page. Use only adjacent, complete items accepted on this
            // actual single-column page. Explicit breaks and split items
            // retain their own source frames.
            if let Some(page) = page {
                self.join_page_origins(page, paragraphs, None);
            }
        }
        if starts.rows {
            self.write_page_row_starts(document, starts, &opened);
        }
        let mut previous_follower = None;
        for follower in &starts.table_followers {
            if let Some(section) = document.sections.get_mut(follower.section) {
                // 앞 표의 마지막 조각 아래에 다음 표의 첫 조각이 놓이면 그 줄은 이미
                // 앞 조각의 쪽에 속한다. 다시 기록한 좌표의 역전은 이월의 근거가 아니다.
                let host_on_previous_page =
                    previous_follower == Some((follower.section, follower.host));
                write_table_follower(&mut section.paragraphs, follower, host_on_previous_page);
                previous_follower = Some((follower.section, follower.para));
            }
        }
    }

    /// 밀린 쪽에 놓인 표의 칸에서 옛 쪽 경계를 잇고, 고친 표가 달린 문단을 돌려준다. 그대로 두면 표가
    /// 옛 행에서 쪽을 나눠 그 쪽의 남은 자리가 빈다.
    fn join_table_cell_origins(
        &self,
        page: &PageContent,
        pages: &[PageContent],
        paragraphs: &mut [Paragraph],
    ) -> Vec<usize> {
        let mut changed = Vec::new();
        for item in page.column_contents.iter().flat_map(|column| &column.items) {
            let (PageItem::Table {
                para_index,
                control_index,
            }
            | PageItem::PartialTable {
                para_index,
                control_index,
                ..
            }) = *item
            else {
                continue;
            };
            let Some(Control::Table(table)) = paragraphs
                .get_mut(para_index)
                .and_then(|para| para.controls.get_mut(control_index))
            else {
                continue;
            };
            if !holds_cell_page_origin(table)
                || self.splits_at_cell_origins(pages, (para_index, control_index), table)
            {
                continue;
            }
            let mut joined = false;
            for cell in &mut table.cells {
                joined |= self.join_cell_page_origins(&mut cell.paragraphs);
            }
            if joined {
                changed.push(para_index);
            }
        }
        changed
    }

    /// 표가 지금도 칸에 저장된 쪽 시작에서 나뉘는가. 행 중간에서 나뉜 자리의 행과 줄이 저장된 쪽 시작과
    /// 모두 같고, 나뉜 쪽마다 한 줄이 더 들어갈 자리가 없어야 한다. 이때 저장된 자리를 지우면 한컴이
    /// 넣지 않는 줄까지 앞 쪽에 담긴다.
    fn splits_at_cell_origins(
        &self,
        pages: &[PageContent],
        (para, control): (usize, usize),
        table: &crate::model::table::Table,
    ) -> bool {
        let margin = i32::from(table.outer_margin_bottom);
        let mut cuts = Vec::new();
        let mut pieces: Vec<_> = pages
            .iter()
            .flat_map(|page| {
                page.column_contents
                    .iter()
                    .map(move |column| (page, column))
            })
            .flat_map(|(page, column)| column.items.iter().map(move |item| (page, column, item)))
            .filter_map(|(page, column, item)| match item {
                PageItem::PartialTable {
                    para_index,
                    control_index,
                    end_row,
                    end_cut,
                    ..
                } if (*para_index, *control_index) == (para, control) => {
                    Some((page, column, *end_row, end_cut))
                }
                _ => None,
            })
            .collect();
        // 마지막 조각의 끝은 표의 끝이지 나뉜 자리가 아니다.
        pieces.pop();
        for (page, column, end_row, end_cut) in pieces {
            if end_cut.is_empty() {
                continue;
            }
            let Some(row) = end_row.checked_sub(1) else {
                return false;
            };
            let line = table
                .cells
                .iter()
                .filter(|cell| usize::from(cell.row) == row)
                .flat_map(|cell| {
                    let padding = i32::from(cell.padding.bottom);
                    cell.paragraphs
                        .iter()
                        .flat_map(|para| &para.line_segs)
                        .map(move |line| line.line_height + line.line_spacing + padding)
                })
                .max()
                .unwrap_or(0);
            let room = page.layout.body_area.height - column.used_height;
            if px_to_hwpunit(room, self.dpi) >= line.saturating_add(margin) {
                return false;
            }
            let turn = cuts.iter().filter(|&&cut| cut == row).count();
            if cut_moved_off_cell_origin(table, row, turn, end_cut) {
                return false;
            }
            cuts.push(row);
        }
        cuts_match_cell_origins(table, cuts)
    }

    /// 칸 안의 줄에 남은 옛 쪽 경계를 앞 줄 끝에 잇는다. 쪽에 걸쳐 나뉜 표는 다음 쪽으로 넘어간 칸
    /// 줄의 저장 위치가 0부터 다시 시작한다. 표가 밀려 나뉘는 행이 달라졌는데 그 자리가 남으면 다시
    /// 열 때 옛 행에서 또 나뉜다. 옮긴 줄이 있으면 true다.
    fn join_cell_page_origins(&self, paragraphs: &mut [Paragraph]) -> bool {
        let mut joined = false;
        let mut previous: Option<(usize, usize)> = None;
        let mut delta = 0;
        for index in 0..paragraphs.len() {
            for row in 0..paragraphs[index].line_segs.len() {
                if let Some((before, last)) = previous {
                    if cell_page_starts_at(paragraphs, (before, last), (index, row), delta) {
                        let Some(end) = self.cell_line_end(paragraphs, (before, last), index)
                        else {
                            return joined;
                        };
                        delta = end.saturating_sub(paragraphs[index].line_segs[row].vertical_pos);
                    }
                }
                if delta != 0 {
                    joined = true;
                    let para = &mut paragraphs[index];
                    let line = &mut para.line_segs[row];
                    line.vertical_pos = line.vertical_pos.saturating_add(delta);
                    if let Some(position) = para
                        .source_line_seg_vertical_pos
                        .as_mut()
                        .and_then(|positions| positions.get_mut(row))
                    {
                        *position = line.vertical_pos;
                    }
                }
                previous = Some((index, row));
            }
        }
        joined
    }

    /// 앞 줄에 이어질 `next` 문단 줄의 저장 위치. 떠 있는 개체가 벌린 자리는 저장 줄로 잴 수 없어
    /// `None`이다.
    fn cell_line_end(
        &self,
        paragraphs: &[Paragraph],
        (before, last): (usize, usize),
        next: usize,
    ) -> Option<i32> {
        let para = &paragraphs[before];
        let line = &para.line_segs[last];
        let end = line
            .vertical_pos
            .saturating_add(line_flow_advance_hu(line, para.controls.is_empty()));
        if before == next {
            return Some(end);
        }
        let floating = para.controls.iter().any(|control| match control {
            Control::Table(table) => !table.common.treat_as_char,
            Control::Picture(picture) => !picture.common.treat_as_char,
            Control::Shape(shape) => !shape.common().treat_as_char,
            _ => false,
        });
        let style = |index: usize| {
            self.styles
                .para_styles
                .get(paragraphs[index].para_shape_id as usize)
        };
        let gap = style(before).map_or(0.0, |style| style.spacing_after)
            + style(next).map_or(0.0, |style| style.spacing_before);
        (!floating).then(|| end.saturating_add(px_to_hwpunit(gap, self.dpi)))
    }

    /// 편집으로 밀려난 문단이 옛 쪽 원점을 지닌 채 쪽 중간에 왔으면 앞 문단 끝에 잇는다. 고친
    /// 것이 있으면 true다. 그대로 두면 그 문단이 앞 문단과 같은 자리에 겹치고, 쪽 높이가 모자라게
    /// 잡혀 넘친 줄이 다음 쪽으로 가지 않는다. 다시 쪽을 나누면 뒤 쪽의 원점도 중간에 올 수
    /// 있으므로 고칠 것이 없을 때까지 부른다. `opened`는 그동안 새 쪽을 연 줄이다. 줄마다 한 번만
    /// 열고, 그 밖에는 부를 때마다 옛 원점이 줄어 반드시 끝난다.
    pub(crate) fn join_displaced_page_origins(&mut self, opened: &mut OpenedPages) -> bool {
        let mut joined = false;
        for section_idx in 0..self.pagination.len().min(self.document.sections.len()) {
            let shifted = |para: &Paragraph| para.stored_flow_shifted;
            if !self.document.sections[section_idx]
                .paragraphs
                .iter()
                .any(shifted)
            {
                continue;
            }
            let mut paragraphs =
                std::mem::take(&mut self.document.sections[section_idx].paragraphs);
            let mut moved = Vec::new();
            let pages = &self.pagination[section_idx].pages;
            let displaced = self.displaced_pages(pages, &paragraphs);
            // 넘어간 그림 뒤 글이 앞 쪽으로 돌아오면 쪽 경계가 바뀌므로 먼저 고친다.
            for (page, _) in pages.iter().zip(&displaced).filter(|(_, moved)| **moved) {
                moved = self.follow_carried_object(page, &mut paragraphs);
                if moved.is_empty() {
                    moved = self.follow_carried_table(page, &mut paragraphs, |host, back| {
                        let mut first =
                            |kind| opened.insert((section_idx, host, usize::MAX - kind));
                        if back {
                            first(0)
                        } else {
                            first(1) || first(2)
                        }
                    });
                }
                if !moved.is_empty() {
                    break;
                }
            }
            if moved.is_empty() {
                for (pair, _) in pages
                    .windows(2)
                    .zip(&displaced)
                    .filter(|(_, moved)| **moved)
                {
                    moved = self.return_text_above_object(&pair[0], &pair[1], &mut paragraphs);
                    if !moved.is_empty() {
                        break;
                    }
                }
            }
            let settled = moved.is_empty();
            for (page, displaced) in pages.iter().zip(displaced).filter(|_| settled) {
                if page.column_contents.len() == 1 {
                    let edited = Some(displaced);
                    moved.extend(self.join_page_origins(page, &mut paragraphs, edited));
                }
                if displaced {
                    moved.extend(self.join_table_cell_origins(page, pages, &mut paragraphs));
                }
            }
            // 이으면 뒤 쪽 경계가 모두 바뀌므로 밀린 쪽은 앞에서부터 하나씩 고친다.
            if moved.is_empty() {
                let pages = &self.pagination[section_idx].pages;
                let displaced = self.displaced_pages(pages, &paragraphs);
                for (page, _) in pages
                    .iter()
                    .zip(displaced)
                    .filter(|(_, displaced)| *displaced)
                {
                    moved = join_row_origins_inside(page, &mut paragraphs);
                    if !moved.is_empty() {
                        break;
                    }
                }
            }
            if moved.is_empty() {
                let mut displaced = false;
                for pages in self.pagination[section_idx].pages.windows(2) {
                    let start_displaced = displaced
                        && !page_start_paragraph(&pages[0], &paragraphs)
                            .and_then(|start| paragraphs.get(start))
                            .is_some_and(|para| self.stored_at_page_origin(para));
                    displaced = self.page_is_displaced(&pages[0], &paragraphs, displaced);
                    if !displaced {
                        continue;
                    }
                    moved = self.split_overflowing_paragraph(
                        &pages[0],
                        &pages[1],
                        &mut paragraphs,
                        |para, row| opened.insert((section_idx, para, row)),
                    );
                    if moved.is_empty() {
                        moved = self.join_origin_after_overflow(
                            &pages[0],
                            &pages[1],
                            &mut paragraphs,
                            start_displaced,
                        );
                    }
                    if moved.is_empty() {
                        moved = self.join_row_origin(&pages[0], &pages[1], &mut paragraphs);
                    }
                    if !moved.is_empty() {
                        break;
                    }
                }
            }
            // 이으면 쪽 경계가 바뀌므로, 더 이을 것이 없는 쪽에서만 넘친 빈 문단을 본다.
            if moved.is_empty() {
                for page in &self.pagination[section_idx].pages {
                    moved = self.open_page_for_blank_overflow(page, &mut paragraphs, |para| {
                        opened.insert((section_idx, para, 0))
                    });
                    if !moved.is_empty() {
                        break;
                    }
                }
            }
            self.document.sections[section_idx].paragraphs = paragraphs;
            if moved.is_empty() {
                continue;
            }
            joined = true;
            for index in moved {
                self.mark_paragraph_dirty(section_idx, index);
            }
            self.mark_section_dirty(section_idx);
        }
        joined
    }

    /// 앞 문단에 이은 빈 문단이 쪽 바닥을 넘으면 그 문단에서 새 쪽을 연다. 한컴은 쪽을 채우던 빈
    /// 문단이 밀려 넘치면 빈 쪽을 만든다. 좌표를 이어 두기만 하면 넘친 빈 문단이 쪽 끝에 흡수된다.
    fn open_page_for_blank_overflow(
        &self,
        page: &PageContent,
        paragraphs: &mut [Paragraph],
        mut first_opening: impl FnMut(usize) -> bool,
    ) -> Vec<usize> {
        let [column] = page.column_contents.as_slice() else {
            return Vec::new();
        };
        let (first, row) = match column.items.first() {
            Some(&PageItem::FullParagraph { para_index }) => (para_index, 0),
            Some(&PageItem::PartialParagraph {
                para_index,
                start_line,
                ..
            }) => (para_index, start_line),
            _ => return Vec::new(),
        };
        let Some(top) = paragraphs
            .get(first)
            .and_then(|para| para.line_segs.get(row))
            .map(|line| i64::from(line.vertical_pos))
        else {
            return Vec::new();
        };
        let height = i64::from(px_to_hwpunit(page.layout.body_area.height, self.dpi));
        // 글이 있는 문단은 쪽 나누기가 남은 높이로 넘기고, 다음 본문으로 이어지는 빈 문단은
        // 한컴도 쪽 끝에 감춘다. 쪽 나눔 앞에서 끝나는 빈 문단만 빈 쪽을 이룬다.
        let overflow = column
            .items
            .iter()
            .map(PageItem::para_index)
            .find(|&index| {
                index > first
                    && paragraphs.get(index).is_some_and(|para| {
                        para.stored_flow_shifted
                            && para.starts_blank_run_line()
                            && para.line_segs.first().is_some_and(|line| {
                                i64::from(line.vertical_pos) + i64::from(line.line_height) - top
                                    >= height
                            })
                    })
            });
        // 구역의 빈 줄 감추기를 켜면 한글은 쪽 첫머리의 빈 줄을 두 개까지 감추므로 빈 쪽이 생기지 않는다.
        let hidden = |index: usize| {
            const HIDDEN_AT_PAGE_TOP: usize = 2;
            let hides = self
                .document
                .sections
                .get(page.section_index)
                .is_some_and(|section| section.section_def.hide_empty_line);
            hides
                && paragraphs[index..]
                    .iter()
                    .take_while(|para| para.starts_blank_run_line())
                    .count()
                    <= HIDDEN_AT_PAGE_TOP
        };
        let Some(index) = overflow.filter(|&index| {
            crate::model::paragraph::blank_run_ends_at_page_break(paragraphs, index)
                && !hidden(index)
                && first_opening(index)
        }) else {
            return Vec::new();
        };
        if self.open_page_at(paragraphs, index, None) {
            vec![index]
        } else {
            Vec::new()
        }
    }

    /// 그림이나 도형 하나만 든 한 줄 문단이 한 단짜리 쪽에 있는가. 이런 문단의 뒤 글은
    /// [`Self::follow_carried_object`]가 개체가 놓인 쪽을 보고 정한다.
    pub(crate) fn carries_lone_object(&self, section: usize, para: usize) -> bool {
        let host = &self.document.sections[section].paragraphs[para];
        host.line_segs.len() == 1
            && matches!(
                host.controls.as_slice(),
                [Control::Picture(_) | Control::Shape(_)]
            )
            && self.pagination.get(section).is_some_and(|result| {
                result
                    .pages
                    .iter()
                    .filter(|page| holds_paragraph(page, para))
                    .all(|page| page.column_contents.len() == 1)
            })
    }

    /// 편집으로 밀린 문단의 자리차지 그림이 다음 쪽으로 넘어갔으면 그 그림만큼 내려가 있던 뒤 글을
    /// 문단의 글줄에 잇고, 넘어갔던 그림이 돌아왔으면 뒤 글을 다시 그림 아래에 둔다. 한글은 글줄과 뒤
    /// 글을 앞 쪽에 두고 그림만 넘기며, 뒤 글의 저장 위치도 그림이 놓인 쪽에서만 그림 높이를 센다.
    fn follow_carried_object(
        &self,
        page: &PageContent,
        paragraphs: &mut [Paragraph],
    ) -> Vec<usize> {
        let [column] = page.column_contents.as_slice() else {
            return Vec::new();
        };
        // 그림만 넘어온 쪽에는 문단의 글줄이 없으므로 글줄이 놓인 쪽만 본다.
        for host in column.items.iter().filter_map(|item| match item {
            PageItem::FullParagraph { para_index } => Some(*para_index),
            _ => None,
        }) {
            let (Some(para), Some(next)) = (paragraphs.get(host), paragraphs.get(host + 1)) else {
                continue;
            };
            let ([line], [control], Some(following)) = (
                para.line_segs.as_slice(),
                para.controls.as_slice(),
                next.line_segs.first(),
            ) else {
                continue;
            };
            let common = match control {
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                _ => continue,
            };
            if !para.stored_flow_shifted
                || next.column_type != crate::model::paragraph::ColumnBreakType::None
                || !crate::renderer::float_placement::is_para_topbottom_float(common)
            {
                continue;
            }
            let joined = line
                .vertical_pos
                .saturating_add(line_flow_advance_hu(line, false))
                .saturating_add(self.gap_above(paragraphs, host + 1));
            let below_object = line
                .vertical_pos
                .saturating_add((common.vertical_offset as i32).max(0))
                .saturating_add(common.height as i32)
                .saturating_add(i32::from(common.margin.top) + i32::from(common.margin.bottom));
            // 글줄이 처음부터 그림 아래에 있는 문단은 글줄 자리에 그림 높이가 이미 들어 있다.
            if self.line_starts_below(paragraphs, host, below_object - line.vertical_pos) {
                // 그림만 넘어갔으면 글줄은 앞 문단 바로 아래로 돌아온다.
                let delta = host
                    .checked_sub(1)
                    .and_then(|previous| paragraph_flow_end(&paragraphs[previous]))
                    .map(|end| end + self.gap_above(paragraphs, host) - line.vertical_pos)
                    .filter(|&delta| delta < 0 && sends_object_on(column, host, para));
                let Some(delta) = delta else {
                    continue;
                };
                let shift = FlowShift::to_previous_paragraph(paragraphs, host - 1, host, delta);
                return shift_following(paragraphs, host, None, shift);
            }
            let at = |target: i32| i64::from(following.vertical_pos) - i64::from(target);
            let target = if sends_object_on(column, host, para) {
                // 원본에서도 그림이 넘어가 있었으면 뒤 글은 그림이 놓인 쪽의 자리를 지닌다. 이제 문단의
                // 글줄과 같은 쪽에 왔으면 그 자리는 옛 쪽의 것이다.
                let holds_old_page = following.vertical_pos < line.vertical_pos
                    && column.items.iter().any(|item| {
                        matches!(item, PageItem::FullParagraph { para_index } if *para_index == host + 1)
                    });
                // 그림은 위 간격을 뺀 문단 위끝에서 재므로, 돌아온 그림 아래에 둔 글도 그만큼 위에 있다.
                let below = below_object.saturating_sub(self.gap_above(paragraphs, host));
                ((at(below) >= -ROUNDING_HU || holds_old_page) && below > joined).then_some(joined)
            } else {
                // 그림만 넘어온 옛 쪽에서는 뒤 글이 쪽 맨 위에 놓인 그림 바로 아래 자리를 지녔다.
                let below_carried = at(below_object
                    .saturating_sub(line.vertical_pos)
                    .saturating_sub((common.vertical_offset as i32).max(0)))
                .abs()
                    <= ROUNDING_HU
                    && following.vertical_pos < line.vertical_pos;
                let returned = (at(joined).abs() <= ROUNDING_HU || below_carried)
                    && !crate::renderer::topbottom_float_displaced_below_following_flow(
                        para,
                        Some(next),
                        common,
                        self.dpi,
                    );
                if returned && !self.line_fits_above(paragraphs, host, common) {
                    // 글줄이 그림 위에 들어가지 않으면 글줄부터 그림 아래로 간다.
                    let delta = below_object
                        .saturating_sub(self.gap_above(paragraphs, host))
                        .saturating_sub(line.vertical_pos);
                    if host == 0 || delta <= 0 {
                        continue;
                    }
                    let shift = FlowShift::to_previous_paragraph(paragraphs, host - 1, host, delta);
                    let mut moved = shift_following(paragraphs, host, None, shift);
                    if below_carried {
                        // 옛 쪽의 자리를 지닌 뒤 글은 함께 움직이지 않으므로 글줄에 따로 잇는다.
                        let old = paragraphs[host + 1].line_segs[0].vertical_pos;
                        let delta = joined.saturating_add(delta).saturating_sub(old);
                        let shift =
                            FlowShift::to_previous_paragraph(paragraphs, host, host + 1, delta);
                        moved.extend(shift_following(paragraphs, host + 1, None, shift));
                    }
                    return moved;
                }
                returned
                    .then(|| below_object - self.gap_above(paragraphs, host))
                    .filter(|&below| below > joined)
            };
            let Some(target) = target else {
                continue;
            };
            let delta = target.saturating_sub(following.vertical_pos);
            let shift = FlowShift::to_previous_paragraph(paragraphs, host, host + 1, delta);
            return shift_following(paragraphs, host + 1, None, shift);
        }
        Vec::new()
    }

    /// 앞 쪽 문단의 표 하나만 넘어온 쪽이면, 편집으로 옮긴 첫 문단과 그 표의 아래끝(HWPUNIT, 쪽 위 기준). 한글은
    /// 그 문단의 첫 글줄을 문단 위 간격 없이 표 바로 아래에 적는다.
    fn start_below_carried_table(
        &self,
        previous: &PageContent,
        page: &PageContent,
        paragraphs: &[Paragraph],
    ) -> Option<(usize, i32)> {
        let [column] = page.column_contents.as_slice() else {
            return None;
        };
        let [PageItem::Table {
            para_index: host,
            control_index,
        }, PageItem::FullParagraph { para_index }
        | PageItem::PartialParagraph {
            para_index,
            start_line: 0,
            ..
        }
        | PageItem::Table { para_index, .. }, ..] = column.items.as_slice()
        else {
            return None;
        };
        let Some(Control::Table(table)) = paragraphs.get(*host)?.controls.get(*control_index)
        else {
            return None;
        };
        if host >= para_index
            || !paragraphs.get(*para_index)?.stored_flow_shifted
            || !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
            || !self.keeps_first_line(previous, paragraphs, *host)
        {
            return None;
        }
        let measured = self
            .measured_tables
            .get(page.section_index)
            .into_iter()
            .flatten()
            .find(|measured| {
                (measured.para_index, measured.control_index) == (*host, *control_index)
            })
            .map_or(0, |measured| px_to_hwpunit(measured.total_height, self.dpi));
        Some((
            *para_index,
            (table.common.height as i32)
                .max(measured)
                .saturating_add(i32::from(table.outer_margin_top))
                .saturating_add(i32::from(table.outer_margin_bottom)),
        ))
    }

    /// 나뉘지 않는 자리차지 표만 다음 쪽으로 넘어갔으면, 표 아래에 있던 글을 앞 글에 잇는다. 세로 오프셋이
    /// 있는 표는 글 몇 문단 아래에 놓이므로 표 자리만큼 벌어진 첫 문단을 찾는다. 넘어갔던 표가 글줄이 있는
    /// 쪽으로 돌아왔으면 표 자리에 들어가 있는 첫 문단부터 표 아래로 되돌린다. 글줄이 표 아래에 있는 문단은
    /// 표만 넘어가지 않으므로 보지 않는다. `allow`는 이번 쪽 나눔에서 그 표 뒤 글을 더 옮겨도 되는지 알려
    /// 준다. 되돌리기는 한 번, 잇기는 그 앞뒤로 한 번씩이라 넘어감과 돌아옴이 되풀이되지 않는다.
    fn follow_carried_table(
        &self,
        page: &PageContent,
        paragraphs: &mut [Paragraph],
        mut allow: impl FnMut(usize, bool) -> bool,
    ) -> Vec<usize> {
        let [column] = page.column_contents.as_slice() else {
            return Vec::new();
        };
        for host in column.items.iter().filter_map(|item| match item {
            PageItem::FullParagraph { para_index } => Some(*para_index),
            PageItem::PartialParagraph {
                para_index,
                start_line: 0,
                ..
            } => Some(*para_index),
            _ => None,
        }) {
            let Some(para) = paragraphs.get(host).filter(|para| para.stored_flow_shifted) else {
                continue;
            };
            let ([line], [Control::Table(table)]) =
                (para.line_segs.as_slice(), para.controls.as_slice())
            else {
                continue;
            };
            let stays = column.items.iter().any(|item| {
                matches!(item, PageItem::Table { para_index, .. } | PageItem::PartialTable { para_index, .. }
                    if *para_index == host)
            });
            if !crate::renderer::float_placement::is_para_topbottom_float(&table.common)
                || line_is_below_table(paragraphs, host, table.common.height as i32)
            {
                continue;
            }
            // 한글은 표의 세로 오프셋을 문단 위 간격 앞에서 잰다. 글이 없는 문단은 글줄에서 잰다.
            let spacing_before = self
                .styles
                .para_styles
                .get(para.para_shape_id as usize)
                .filter(|_| !para.text.trim().is_empty())
                .map_or(0, |style| px_to_hwpunit(style.spacing_before, self.dpi));
            let table_top = line
                .vertical_pos
                .saturating_sub(spacing_before)
                .saturating_add((table.common.vertical_offset as i32).max(0));
            let below_table = table_top
                .saturating_add(table.common.height as i32)
                .saturating_add(i32::from(table.outer_margin_top))
                .saturating_add(i32::from(table.outer_margin_bottom));
            let mut previous = host;
            for next in host + 1..paragraphs.len() {
                let para = &paragraphs[next];
                let Some(first) = para.line_segs.first() else {
                    break;
                };
                let Some(end) = paragraph_flow_end(&paragraphs[previous]) else {
                    break;
                };
                if para.column_type != crate::model::paragraph::ColumnBreakType::None
                    || first.vertical_pos < end
                {
                    break;
                }
                if stays {
                    let on_page = column.items.iter().any(|item| {
                        matches!(item, PageItem::FullParagraph { para_index }
                            | PageItem::PartialParagraph { para_index, start_line: 0, .. }
                            | PageItem::Table { para_index, .. } if *para_index == next)
                    });
                    let above = first.vertical_pos.saturating_add(first.line_height) <= table_top;
                    if on_page && above {
                        previous = next;
                        continue;
                    }
                    let delta = below_table.saturating_sub(first.vertical_pos);
                    if !on_page || i64::from(delta) <= ROUNDING_HU || !allow(host, true) {
                        break;
                    }
                    let shift = FlowShift::to_previous_paragraph(paragraphs, previous, next, delta);
                    return shift_following(paragraphs, next, None, shift);
                }
                let joined = end.saturating_add(self.gap_above(paragraphs, next));
                if i64::from(first.vertical_pos.saturating_sub(joined)) > ROUNDING_HU {
                    if first.vertical_pos.abs_diff(below_table) > 2000 || !allow(host, false) {
                        break;
                    }
                    let delta = joined.saturating_sub(first.vertical_pos);
                    let shift = FlowShift::to_previous_paragraph(paragraphs, previous, next, delta);
                    return shift_following(paragraphs, next, None, shift);
                }
                previous = next;
            }
        }
        Vec::new()
    }

    /// 문단 위 간격과 첫 글줄이 문단 위끝에서 개체까지의 빈자리에 들어가는지. 들어가면 한글은 글줄을 개체
    /// 위에 둔다.
    fn line_fits_above(
        &self,
        paragraphs: &[Paragraph],
        index: usize,
        common: &crate::model::shape::CommonObjAttr,
    ) -> bool {
        paragraphs[index].line_segs.first().is_some_and(|line| {
            i64::from(common.vertical_offset as i32) + i64::from(ROUNDING_HU)
                >= i64::from(self.gap_above(paragraphs, index)) + i64::from(line.line_height)
        })
    }

    /// `index`의 첫 줄이 앞 문단 끝에서 `extent`만큼 내려가 있는지. 개체는 위 간격을 포함한 문단 위끝부터 잰다.
    fn line_starts_below(&self, paragraphs: &[Paragraph], index: usize, extent: i32) -> bool {
        let Some(top) = paragraphs[index]
            .line_segs
            .first()
            .map(|line| line.vertical_pos)
        else {
            return false;
        };
        // 앞 문단보다 위에 있으면 새 쪽의 첫 문단이므로 쪽 위에서 잰다.
        let origin = paragraphs[..index]
            .iter()
            .rev()
            .find_map(paragraph_flow_end)
            .filter(|&end| end <= top)
            .unwrap_or(0);
        extent > self.gap_above(paragraphs, index)
            && i64::from(top) - i64::from(origin) >= i64::from(extent) - i64::from(ROUNDING_HU)
    }

    /// 자리차지 개체 아래에 있던 글줄이 그 자리 그대로 밀려 개체와 함께 다음 쪽을 열었으면, 글줄을 앞 쪽의
    /// 앞 문단 바로 아래로 되돌린다. 한글은 앞 쪽에 남은 자리에 개체가 들어가지 않으면 개체만 넘기고 글줄은
    /// 앞 글에 잇는다. 개체는 들어가고 그 아래 글줄만 들어가지 않으면 함께 넘긴다.
    fn return_text_above_object(
        &self,
        previous: &PageContent,
        page: &PageContent,
        paragraphs: &mut [Paragraph],
    ) -> Vec<usize> {
        let ([before], [column]) = (
            previous.column_contents.as_slice(),
            page.column_contents.as_slice(),
        ) else {
            return Vec::new();
        };
        let Some(&PageItem::FullParagraph { para_index: host }) = column.items.first() else {
            return Vec::new();
        };
        let Some(end) = host
            .checked_sub(1)
            .filter(|&last| holds_paragraph(previous, last))
            .and_then(|last| paragraph_flow_end(&paragraphs[last]))
        else {
            return Vec::new();
        };
        let Some(para) = paragraphs.get(host) else {
            return Vec::new();
        };
        let ([line], [control]) = (para.line_segs.as_slice(), para.controls.as_slice()) else {
            return Vec::new();
        };
        let common = match control {
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            _ => return Vec::new(),
        };
        let extent = (common.vertical_offset as i32)
            .max(0)
            .saturating_add(common.height as i32)
            .saturating_add(i32::from(common.margin.top) + i32::from(common.margin.bottom));
        // 쪽이 쓴 높이에는 옮긴 글줄이 지나간 개체 자리가 들어 있으므로 앞 문단의 끝을 글줄에서 잰다.
        let height = i64::from(px_to_hwpunit(previous.layout.body_area.height, self.dpi));
        let Some(flow) = page_flow_extent(before, paragraphs, height, self.dpi) else {
            return Vec::new();
        };
        let style = |index: usize| {
            self.styles
                .para_styles
                .get(paragraphs[index].para_shape_id as usize)
        };
        let first_gap = page_start_paragraph(previous, paragraphs)
            .and_then(style)
            .map_or(0.0, |style| style.spacing_before);
        let after = style(host - 1).map_or(0.0, |style| style.spacing_after);
        let flow_end = hwpunit_to_px(flow.end as i32, self.dpi) + first_gap + after;
        let gap = self.gap_above(paragraphs, host);
        let line_end = flow_end - after + hwpunit_to_px(gap + line.line_height, self.dpi);
        let body = previous.layout.body_area.height;
        if !para.stored_flow_shifted
            || para.column_type != crate::model::paragraph::ColumnBreakType::None
            || !crate::renderer::float_placement::is_para_topbottom_float(common)
            || line.vertical_pos <= end
            || !self.line_starts_below(paragraphs, host, extent)
            || line_end > body
            || crate::renderer::float_placement::overflow_para_object_next_page_placement(
                control, flow_end, false, body, self.dpi,
            )
            .is_none()
        {
            return Vec::new();
        }
        let delta = end + gap - line.vertical_pos;
        let shift = FlowShift::to_previous_paragraph(paragraphs, host - 1, host, delta);
        shift_following(paragraphs, host, None, shift)
    }

    /// 한 쪽 안에서 옛 쪽 원점이 남은 문단을 앞 문단 끝에 잇고, 옮긴 문단을 돌려준다. `edited`는 편집
    /// 중인 저장 줄이면 그 쪽이 밀렸는지이고, 저장 사본이면 `None`이다. 밀리지 않은 쪽에서는 앞 문단이
    /// 이번 편집에서 옮겨진 자리만 본다.
    fn join_page_origins(
        &self,
        page: &PageContent,
        paragraphs: &mut [Paragraph],
        edited: Option<bool>,
    ) -> Vec<usize> {
        let mut moved = Vec::new();
        // 나뉘었던 표의 파일 높이는 첫 조각의 높이이므로, 한 쪽에 놓인 표는 잰 높이를 쓴다.
        let placed = |para: usize, control: usize| {
            self.measured_tables
                .get(page.section_index)?
                .iter()
                .find(|table| table.para_index == para && table.control_index == control)
                .map(|table| px_to_hwpunit(table.total_height, self.dpi))
        };
        // 저장 사본의 위치는 쪽 위에서 재고, 편집 중에는 쪽 첫 문단의 자리가 쪽 위다.
        let page_top = if edited.is_none() {
            Some(0)
        } else {
            page_start_paragraph(page, paragraphs)
                .and_then(|start| paragraphs.get(start)?.line_segs.first())
                .map(|line| line.vertical_pos)
        };
        // 넘어온 그림 아래에서 시작한 쪽이면 옛 쪽 첫 줄도 같은 자리에 저장돼 있다.
        let band_origin = (edited.is_none() && opens_with_carried_band(page, paragraphs))
            .then(|| {
                let para = paragraphs.get(page_start_paragraph(page, paragraphs)?)?;
                Some(para.line_segs.first()?.vertical_pos)
            })
            .flatten();
        // 저장 사본에서만 본다. 편집 줄에서도 같은 자리에 겹친 두 문단은 파일이 처음부터 그렇게 적은 것이다.
        let overlaps_in_file = |previous: usize, next: usize| {
            let line = |index: usize| {
                let section = self.document.sections.get(page.section_index)?;
                Some(
                    section
                        .paragraphs
                        .get(index)?
                        .line_segs
                        .first()?
                        .vertical_pos,
                )
            };
            edited.is_none() && line(previous).is_some_and(|top| line(next) == Some(top))
        };
        for column in &page.column_contents {
            let items = flow_items(column, paragraphs);
            for (at, pair) in items.windows(2).enumerate() {
                let mut carried_table_end = None;
                let previous = match *pair[0] {
                    PageItem::FullParagraph { para_index }
                    | PageItem::PartialParagraph { para_index, .. } => {
                        if let Some(PageItem::Table { control_index, .. }) = at
                            .checked_sub(1)
                            .and_then(|before| items.get(before))
                            .filter(|before| before.para_index() == para_index)
                        {
                            carried_table_end =
                                gathered_table_end(paragraphs, para_index, *control_index, &placed);
                        }
                        para_index
                    }
                    // 표 뒤에서는 문단의 마지막 줄 끝이 표 끝일 때만 이을 자리를 안다.
                    PageItem::Table {
                        para_index,
                        control_index,
                    } if last_line_covers_table(
                        paragraphs,
                        para_index,
                        control_index,
                        self.gap_above(paragraphs, para_index),
                        placed(para_index, control_index),
                    ) =>
                    {
                        para_index
                    }
                    // 글 없는 문단의 자리차지 표 뒤 글은 문단 줄 위치에서 표 상자만큼 내려간 자리에 온다.
                    PageItem::Table {
                        para_index,
                        control_index,
                    } if at > 0 && edited != Some(false) => {
                        carried_table_end =
                            carried_table_extent(paragraphs, para_index, control_index, &placed)
                                .and_then(|extent| {
                                    let host = paragraphs.get(para_index)?;
                                    let line = host.line_segs.first()?;
                                    let next = paragraphs.get(para_index + 1)?.line_segs.first()?;
                                    // 뒤 글이 이미 문단 줄 아래에 있으면 옛 쪽 원점이 아니다.
                                    (host.text.trim().is_empty()
                                        && next.vertical_pos < line.vertical_pos)
                                        .then(|| line.vertical_pos.saturating_add(extent))
                                });
                        if carried_table_end.is_none() {
                            continue;
                        }
                        para_index
                    }
                    // 문단의 줄은 앞 쪽에 남고 표만 넘어와 쪽을 열었으면 뒤 글은 표 상자 끝에 이어진다.
                    PageItem::Table {
                        para_index,
                        control_index,
                    } if at == 0 => {
                        let first = |index: usize| {
                            Some(paragraphs.get(index)?.line_segs.first()?.vertical_pos)
                        };
                        // 문단의 줄도 이 쪽에 있으면 뒤 글은 이미 그 줄에 이어져 있다.
                        let line_stays_behind = first(para_index)
                            .zip(first(para_index + 1))
                            .is_some_and(|(host, next)| next < host);
                        // 문단과 뒤 글이 함께 표 높이보다 멀리 밀렸으면 쪽 위에서 잰 자리가 아니라 옛 나머지 조각
                        // 아래 자리가 밀린 것이다. 문단의 줄도 함께 넘어왔으므로 그 줄에서 잰다.
                        let pushed_from = |extent: i32| {
                            let (host, next) =
                                (paragraphs.get(para_index)?, paragraphs.get(para_index + 1)?);
                            (host.stored_flow_shifted
                                && next.stored_flow_shifted
                                && first(para_index + 1)?
                                    > extent.saturating_add(ROUNDING_HU as i32))
                            .then(|| first(para_index))?
                        };
                        carried_table_end = line_stays_behind
                            .then(|| {
                                carried_table_extent(paragraphs, para_index, control_index, &placed)
                            })
                            .flatten()
                            .map(|extent| extent.saturating_add(pushed_from(extent).unwrap_or(0)));
                        if carried_table_end.is_none() {
                            continue;
                        }
                        para_index
                    }
                    // 한 쪽에 있던 표가 밀려 나뉘면 옛 쪽 첫 글은 마지막 조각 아래로 온다. 옛 자리가 남으면 그 쪽의
                    // 글을 쪽 위에서부터 센 것으로 보고 넘치는 줄까지 이 쪽에 담는다. 표 문단의 줄 바로 뒤에
                    // 이으면 표만 다음 쪽으로 넘어간 문서로 읽으므로 표 높이만큼 내려 잇는다.
                    PageItem::PartialTable {
                        para_index,
                        control_index,
                        is_continuation: true,
                        ..
                    } if at == 0
                        && edited == Some(true)
                        && pair[1].para_index() == para_index + 1
                        && paragraphs
                            .get(para_index + 1)
                            .is_some_and(|para| self.stored_at_page_origin(para)) =>
                    {
                        carried_table_end =
                            carried_table_extent(paragraphs, para_index, control_index, &placed)
                                .zip(paragraphs[para_index].line_segs.first())
                                .map(|(extent, line)| line.vertical_pos.saturating_add(extent));
                        para_index
                    }
                    _ => continue,
                };
                if edited == Some(false)
                    && !paragraphs
                        .get(previous)
                        .is_some_and(|para| para.stored_flow_shifted)
                {
                    continue;
                }
                let next = match *pair[1] {
                    // 쪽 끝에서 나뉜 문단이나 표의 첫 조각도 그 문단이 이 쪽에서 시작한 자리다.
                    PageItem::FullParagraph { para_index }
                    | PageItem::PartialParagraph {
                        para_index,
                        start_line: 0,
                        ..
                    }
                    | PageItem::Table { para_index, .. }
                    | PageItem::PartialTable {
                        para_index,
                        is_continuation: false,
                        ..
                    } => para_index,
                    _ => continue,
                };
                if previous.checked_add(1) != Some(next) || overlaps_in_file(previous, next) {
                    continue;
                }
                moved.extend(self.join_page_origin(
                    paragraphs,
                    previous,
                    next,
                    page_top,
                    carried_table_end,
                    band_origin,
                ));
            }
        }
        moved
    }

    /// `index` 문단과 앞 문단 사이의 문단 간격.
    fn gap_above(&self, paragraphs: &[Paragraph], index: usize) -> i32 {
        let style = |index: usize| {
            self.styles
                .para_styles
                .get(paragraphs.get(index)?.para_shape_id as usize)
        };
        let after = index
            .checked_sub(1)
            .and_then(style)
            .map_or(0.0, |style| style.spacing_after);
        let before = style(index).map_or(0.0, |style| style.spacing_before);
        px_to_hwpunit(after + before, self.dpi)
    }

    /// 편집한 자리부터 밀림이 이어진 쪽인가. 옮긴 문단이 있거나, 앞 쪽에서 밀린 채로 옛 쪽 첫머리가
    /// 아닌 줄에서 시작하면 그렇다. 옛 쪽 첫머리에서 다시 시작한 쪽은 밀림이 끝난 쪽이다.
    fn page_is_displaced(
        &self,
        page: &PageContent,
        paragraphs: &[Paragraph],
        previous_displaced: bool,
    ) -> bool {
        let items = || page.column_contents.iter().flat_map(|column| &column.items);
        let starts_at_origin = page_start_paragraph(page, paragraphs)
            .and_then(|start| paragraphs.get(start))
            .is_some_and(|para| self.stored_at_page_origin(para))
            || matches!(items().next(), Some(&PageItem::PartialParagraph { para_index, start_line, .. })
                if paragraphs
                    .get(para_index)
                    .is_some_and(|para| stale_row_origin(para, start_line).is_some()))
            || items()
                .next()
                .and_then(|item| inline_object_row(item, paragraphs))
                .is_some_and(|(para, row)| stale_row_origin(&paragraphs[para], row).is_some());
        (previous_displaced && !starts_at_origin)
            || items().any(|item| {
                let (PageItem::FullParagraph { para_index }
                | PageItem::PartialParagraph { para_index, .. }
                | PageItem::Table { para_index, .. }
                | PageItem::PartialTable { para_index, .. }) = item
                else {
                    return false;
                };
                paragraphs
                    .get(*para_index)
                    .is_some_and(|para| para.stored_flow_shifted)
            })
    }

    /// 편집으로 밀린 글이 본문 아래로 넘쳤는데 다음 쪽이 옛 쪽 원점으로 시작하면 그 원점을 앞 문단
    /// 끝에 잇는다. 옛 원점이 남으면 넘친 글을 앞 쪽에 억지로 담고, 다시 열면 넘친 글만 한 쪽이
    /// 된다. 한컴은 넘친 글을 다음 쪽으로 넘기고 뒤 문단을 바로 잇는다.
    fn join_origin_after_overflow(
        &self,
        page: &PageContent,
        next_page: &PageContent,
        paragraphs: &mut [Paragraph],
        start_displaced: bool,
    ) -> Vec<usize> {
        let ([column], Some(next)) = (
            page.column_contents.as_slice(),
            page_start_paragraph(next_page, paragraphs),
        ) else {
            return Vec::new();
        };
        let Some(
            &PageItem::FullParagraph {
                para_index: previous,
            }
            | &PageItem::PartialParagraph {
                para_index: previous,
                ..
            }
            | &PageItem::Table {
                para_index: previous,
                ..
            },
        ) = flow_items(column, paragraphs).last().copied()
        else {
            return Vec::new();
        };
        let height = i64::from(px_to_hwpunit(page.layout.body_area.height, self.dpi));
        let Some(extent) = page_flow_extent(column, paragraphs, height, self.dpi) else {
            return Vec::new();
        };
        // 밀린 글이 쪽 앞쪽에서 끝나 다음 문단이 들어갈 자리가 남아도 옛 원점이 쪽을 나눈다.
        // 첫머리가 밀리지 않은 쪽의 HWP3 쪽 경계는 한컴이 그 자리에서 넘긴 기록이라 그대로 둔다.
        let fits = !extent.after_table
            && paragraphs.get(next).is_some_and(|para| {
                if para.page_break_synthesized && !start_displaced {
                    return false;
                }
                let rows = para
                    .line_segs
                    .iter()
                    .map(|line| i64::from(line.line_height));
                extent.end + rows.sum::<i64>() < height
            });
        // 밀려서 새 쪽을 연 표만 놓인 쪽은 표 뒤의 저장 위치가 되돌아가도 조판이 쓴 높이로 남은 자리를 안다.
        let below_moved_table = match *flow_items(column, paragraphs) {
            [&PageItem::Table {
                para_index,
                control_index,
            }] if paragraphs[para_index].text.trim().is_empty()
                && paragraphs[para_index].stored_flow_shifted
                && continues_previous(paragraphs, para_index).is_some() =>
            {
                carried_table_extent(paragraphs, para_index, control_index, &|_, _| None)
                    .zip(paragraphs[para_index].line_segs.first())
                    .map(|(extent, line)| line.vertical_pos.saturating_add(extent))
            }
            _ => None,
        }
        .filter(|_| {
            let lines = paragraphs[next]
                .line_segs
                .iter()
                .map(|line| i64::from(line.line_height));
            i64::from(px_to_hwpunit(column.used_height, self.dpi)) + lines.sum::<i64>() < height
        });
        if !(extent.overflows || fits || below_moved_table.is_some())
            || previous.checked_add(1) != Some(next)
        {
            return Vec::new();
        }
        self.join_page_origin(paragraphs, previous, next, None, below_moved_table, None)
    }

    /// 밀린 문단의 마지막 줄들만 넘쳤는데 문단이 통째로 다음 쪽에 놓였거나 넘친 채 앞 쪽에 남았으면
    /// 넘친 첫 줄을 쪽 원점으로 적는다. 한컴은 들어가는 줄만 앞 쪽에 남긴다.
    fn split_overflowing_paragraph(
        &self,
        page: &PageContent,
        next_page: &PageContent,
        paragraphs: &mut [Paragraph],
        mut first_opening: impl FnMut(usize, usize) -> bool,
    ) -> Vec<usize> {
        let [column] = page.column_contents.as_slice() else {
            return Vec::new();
        };
        let height = i64::from(px_to_hwpunit(page.layout.body_area.height, self.dpi));
        let Some(extent) = page_flow_extent(column, paragraphs, height, self.dpi) else {
            return Vec::new();
        };
        let kept = flow_items(column, paragraphs)
            .last()
            .and_then(|item| match **item {
                PageItem::FullParagraph { para_index } => Some((para_index, 0)),
                PageItem::PartialParagraph {
                    para_index,
                    start_line,
                    end_line,
                } if paragraphs
                    .get(para_index)
                    .is_some_and(|para| para.line_segs.len() == end_line) =>
                {
                    Some((para_index, start_line))
                }
                _ => None,
            })
            .filter(|_| extent.overflows);
        let pushed = page_start_paragraph(next_page, paragraphs)
            .filter(|&next| {
                paragraphs
                    .get(next)
                    .is_some_and(|para| para.stored_flow_shifted)
                    && continues_previous(paragraphs, next).is_some()
            })
            .map(|next| (next, 0));
        for (index, start) in [kept, pushed].into_iter().flatten() {
            let Some(row) = self
                .first_overflowing_row(&paragraphs[index], extent.base, height)
                .filter(|&row| row > start)
            else {
                continue;
            };
            if !first_opening(index, row) {
                continue;
            }
            let origin = paragraphs[index].line_segs[row].vertical_pos;
            align_file_positions_before(paragraphs, index, row);
            let shift = FlowShift::to_page_top(paragraphs, index, row, -origin);
            shift_from_row(paragraphs, index, row, shift);
            return vec![index];
        }
        Vec::new()
    }

    /// 줄 사이에서 쪽을 나눌 수 있는 글 문단이 본문에 들어가지 않는 첫 줄. 한컴은 아래끝이 본문 끝과
    /// 꼭 같은 줄도 다음 쪽에 둔다.
    fn first_overflowing_row(&self, para: &Paragraph, base: i64, height: i64) -> Option<usize> {
        let splittable = para
            .controls
            .iter()
            .all(crate::renderer::composer::control_is_width_neutral_marker)
            && para.column_type == crate::model::paragraph::ColumnBreakType::None
            && self
                .styles
                .para_styles
                .get(para.para_shape_id as usize)
                .is_some_and(|style| {
                    !style.page_break_before && !style.keep_lines && !style.widow_orphan
                })
            && para
                .line_segs
                .windows(2)
                .all(|pair| pair[0].vertical_pos < pair[1].vertical_pos);
        let row = para
            .line_segs
            .iter()
            .take_while(|line| {
                base + i64::from(line.vertical_pos) + i64::from(line.line_height) < height
            })
            .count();
        (splittable && row < para.line_segs.len()).then_some(row)
    }

    /// 밀린 쪽을 다 채우지 않았는데 문단 중간 줄에서 다음 쪽으로 넘어갔으면, 그 줄에 남은 옛 쪽 원점을
    /// 앞 줄 끝에 잇는다. 한컴은 남은 자리에 줄을 이어 놓는다.
    fn join_row_origin(
        &self,
        page: &PageContent,
        next_page: &PageContent,
        paragraphs: &mut [Paragraph],
    ) -> Vec<usize> {
        let ([column], [next_column]) = (
            page.column_contents.as_slice(),
            next_page.column_contents.as_slice(),
        ) else {
            return Vec::new();
        };
        let (
            Some(&PageItem::PartialParagraph {
                para_index,
                end_line: row,
                ..
            }),
            Some(&PageItem::PartialParagraph {
                para_index: continued,
                start_line,
                ..
            }),
        ) = (
            flow_items(column, paragraphs).last().copied(),
            next_column.items.first(),
        )
        else {
            return Vec::new();
        };
        if para_index != continued || row != start_line {
            return Vec::new();
        }
        let Some((para, end)) = paragraphs
            .get(para_index)
            .and_then(|para| Some((para, stale_row_origin(para, row)?)))
        else {
            return Vec::new();
        };
        let height = i64::from(px_to_hwpunit(page.layout.body_area.height, self.dpi));
        let line_height = i64::from(para.line_segs[row].line_height);
        if !page_flow_extent(column, paragraphs, height, self.dpi)
            .is_some_and(|extent| extent.end + line_height < height)
        {
            return Vec::new();
        }
        let shift = FlowShift::to_previous_row(&paragraphs[para_index], row, end);
        shift_from_row(paragraphs, para_index, row, shift);
        vec![para_index]
    }

    /// `next`가 옛 쪽 원점에 저장돼 있으면 `previous` 끝에 잇고, 옮긴 문단을 돌려준다. 사용자가 넣은
    /// 쪽 나눔과 조판이 만든 줄은 그대로 둔다.
    fn join_page_origin(
        &self,
        paragraphs: &mut [Paragraph],
        previous: usize,
        next: usize,
        page_top: Option<i32>,
        carried_table_end: Option<i32>,
        band_origin: Option<i32>,
    ) -> Vec<usize> {
        let Some((current, line)) = paragraphs
            .get(next)
            .and_then(|para| Some((para, para.line_segs.first()?)))
        else {
            return Vec::new();
        };
        let style = |para: &Paragraph| self.styles.para_styles.get(para.para_shape_id as usize);
        let spacing = |previous: &Paragraph| {
            px_to_hwpunit(
                style(previous).map_or(0.0, |style| style.spacing_after)
                    + style(current).map_or(0.0, |style| style.spacing_before),
                self.dpi,
            )
        };
        // 앞 문단의 뒤 간격이 쪽을 넘어오면 한컴은 그 간격까지 더해 쪽 첫 줄을 적는다.
        let origin_after_spacing = paragraphs.get(previous).is_some_and(|previous| {
            i64::from(line.vertical_pos - spacing(previous)).abs() <= ROUNDING_HU
        });
        // 앞 쪽들에 걸쳐 나뉘었던 표가 한 쪽에 모이면 뒤 글에는 옛 나머지 조각 아래 자리가 남는다.
        let after_split_table = carried_table_end.is_some() && line.vertical_pos > 0;
        // 옛 쪽 첫 글은 그때 쪽 위를 차지하던 그림 아래에 저장돼 있다. 넘어온 그림이 달라졌으면 새 자리보다
        // 아래일 수도 있다.
        let below_band = band_origin.is_some_and(|origin| {
            let gap = i64::from(line.vertical_pos) - i64::from(origin);
            gap.abs() <= ROUNDING_HU || (gap > 0 && !current.stored_flow_shifted)
        });
        // 옛 쪽에서 앞 문단이 첫 줄이었으면 이 문단은 두 번째 줄 자리에 저장돼 있다. 앞 문단이 이 쪽 가운데로
        // 밀리면 이 문단만 옛 자리에 남는다.
        let second_on_old_page = paragraphs.get(previous).is_some_and(|before| {
            let first = before.line_segs.first().map(|line| line.vertical_pos);
            before.starts_blank_run_line()
                && paragraph_flow_end(before)
                    .zip(first)
                    .is_some_and(|(end, first)| {
                        let second = end - first + spacing(before);
                        i64::from(line.vertical_pos - second).abs() <= ROUNDING_HU
                    })
        });
        // 옛 쪽이 넘어온 표나 그림으로 시작했으면 그 바로 아래 자리에 저장돼 있다. 표나 그림을 단 문단의 글줄과
        // 그 뒤 빈 줄은 앞 쪽에 남아 있었으므로 몇 문단 앞까지 본다.
        let below_carried_object = (previous.saturating_sub(3)..=previous).any(|index| {
            paragraphs[index].controls.iter().any(|control| {
                let bottom = match control {
                    Control::Table(table)
                        if crate::renderer::float_placement::is_para_topbottom_float(
                            &table.common,
                        ) =>
                    {
                        i64::from(table.common.height)
                            + i64::from(table.outer_margin_top)
                            + i64::from(table.outer_margin_bottom)
                    }
                    Control::Picture(picture) => match picture_flow_height(picture) {
                        Some(height) => i64::from(height),
                        None => return false,
                    },
                    _ => return false,
                };
                (bottom - i64::from(line.vertical_pos)).abs() <= ROUNDING_HU
            })
        });
        if !(self.stored_at_page_origin(current)
            || below_carried_object
            || origin_after_spacing
            || after_split_table
            || second_on_old_page
            || below_band)
            || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
            || (current.column_type != crate::model::paragraph::ColumnBreakType::None
                && !current.page_break_synthesized)
            || style(current).is_some_and(|style| style.page_break_before)
        {
            return Vec::new();
        }
        let fixed_band = page_fixed_band_in_flow(paragraphs, next);
        if fixed_band && page_top.is_none() {
            return Vec::new();
        }
        let origin = line.vertical_pos;
        let Some(end) = carried_table_end
            .or_else(|| paragraph_flow_end(&paragraphs[previous]))
            .filter(|&end| origin < end || below_band)
        else {
            return Vec::new();
        };
        // 글줄이 자기 그림이나 표 아래에 있었으면 옮긴 뒤에도 그 아래에 있다.
        let own_object = crate::renderer::composer::stored_object_lead(
            paragraphs,
            next,
            &self.styles,
            self.dpi,
            self.document.layout_profile().hwp3_layout(),
        )
        .filter(|_| origin < end && !below_carried_object)
        .unwrap_or(0);
        let delta = end
            .saturating_add(spacing(&paragraphs[previous]))
            .saturating_add(own_object)
            .saturating_sub(origin);
        // 파일에 없던 자동 쪽 경계는 글이 밀리면 함께 사라진다.
        if std::mem::take(&mut paragraphs[next].page_break_synthesized) {
            paragraphs[next].column_type = crate::model::paragraph::ColumnBreakType::None;
        }
        let shift = FlowShift::to_previous_paragraph(paragraphs, previous, next, delta);
        match page_top.filter(|_| fixed_band) {
            Some(top) => self.shift_beside_fixed_band(paragraphs, next, shift, top),
            None => shift_following(paragraphs, next, None, shift),
        }
    }

    /// 용지나 쪽에 고정한 개체가 있는 흐름을 옮긴다. 옮기기 전 위치는 옛 쪽 위에서, 옮긴 위치는 `page_top`에서
    /// 잰다. 개체는 제자리에 있으므로 개체가 벌린 간격은 옮기지 않는다. 간격 뒤 문단은 앞 문단에 잇되 원래
    /// 자리보다 위로 가지 않는다.
    fn shift_beside_fixed_band(
        &self,
        paragraphs: &mut [Paragraph],
        from: usize,
        mut shift: FlowShift,
        page_top: i32,
    ) -> Vec<usize> {
        let spacing = |para: &Paragraph, after: bool| {
            let style = self.styles.para_styles.get(para.para_shape_id as usize);
            let px = style.map_or(0.0, |style| {
                if after {
                    style.spacing_after
                } else {
                    style.spacing_before
                }
            });
            px_to_hwpunit(px, self.dpi)
        };
        let mut shifted = Vec::new();
        let mut previous: Option<(i32, i32)> = None; // (옮기기 전 끝, 뒤 간격)
        for index in from..paragraphs.len() {
            let para = &mut paragraphs[index];
            let Some(first) = para.line_segs.first().map(|line| line.vertical_pos) else {
                continue;
            };
            if let Some((end, after)) = previous {
                if first < end {
                    break;
                }
                let joined = end
                    .saturating_add(after)
                    .saturating_add(spacing(para, false));
                if i64::from(first) > i64::from(joined) + ROUNDING_HU {
                    let fixed = first.saturating_add(page_top);
                    let line = joined.saturating_add(shift.line).max(fixed) - first;
                    shift.file = shift.file.saturating_add(line - shift.line);
                    shift.line = line;
                }
            }
            previous = paragraph_flow_end(para).map(|end| (end, spacing(para, true)));
            shifted.push(index);
            if shift.line == 0 || shift_rows(para, 0, &mut shift) {
                break;
            }
        }
        shifted
    }

    /// 첫 줄이 쪽 첫 문단의 자리에 저장돼 있는가. 한컴은 그 자리를 0이나 문단 위 간격으로 적는다.
    fn stored_at_page_origin(&self, para: &Paragraph) -> bool {
        let Some(line) = para.line_segs.first() else {
            return false;
        };
        let spacing_before = self
            .styles
            .para_styles
            .get(para.para_shape_id as usize)
            .map_or(0, |style| px_to_hwpunit(style.spacing_before, self.dpi));
        line.vertical_pos == 0
            || (line.vertical_pos > 0
                && i64::from(line.vertical_pos - spacing_before).abs() <= ROUNDING_HU)
    }

    /// 쪽을 여는 문단의 첫 글줄 위에 통째로 놓인 자기 표의 높이. 표가 쪽보다 크면 여러 쪽에 나뉘므로 뺀다.
    fn own_table_above(&self, paragraphs: &[Paragraph], para_idx: usize) -> i32 {
        crate::renderer::composer::page_opening_table_lead(
            paragraphs,
            para_idx,
            &self.styles,
            self.dpi,
        )
        .filter(|&lead| {
            crate::renderer::composer::section_body_height(&paragraphs[..=para_idx])
                .is_none_or(|body| lead < body)
        })
        .unwrap_or(0)
    }

    /// 앞 쪽에 이어 있는 문단의 첫 줄부터 쪽 원점 좌표로 옮긴다. 첫 줄은 `top`에, 없으면 문단 위
    /// 간격과 위에 놓인 자기 표 아래에 놓는다. 고친 것이 있으면 true.
    fn open_page_at(
        &self,
        paragraphs: &mut [Paragraph],
        para_idx: usize,
        top: Option<i32>,
    ) -> bool {
        let Some((first, previous_end)) = continues_previous(paragraphs, para_idx) else {
            return false;
        };
        self.move_page_start(paragraphs, para_idx, first, previous_end, top)
    }

    /// 지금 `first`에 적힌 첫 줄을 쪽 원점 좌표로 옮긴다. `previous_end`는 이어 옮길 흐름이 시작하는 자리다.
    fn move_page_start(
        &self,
        paragraphs: &mut [Paragraph],
        para_idx: usize,
        first: i32,
        previous_end: i32,
        top: Option<i32>,
    ) -> bool {
        let top = top.unwrap_or_else(|| {
            self.styles
                .para_styles
                .get(paragraphs[para_idx].para_shape_id as usize)
                .map_or(0, |style| {
                    px_to_hwpunit(style.spacing_before, self.dpi).max(0)
                })
                + self.own_table_above(paragraphs, para_idx)
        });
        // 문단 중간에서 다시 쪽이 바뀌면 그 줄도 쪽 원점이다. 첫 줄까지 원점으로 적으면 저장 위치가
        // 되돌아가지 않아 그 줄의 쪽 경계가 사라진다.
        let hides_later_page = paragraphs[para_idx].line_segs.windows(2).any(|pair| {
            pair[1].vertical_pos < pair[0].vertical_pos
                && i64::from(pair[1].vertical_pos)
                    >= i64::from(pair[0].vertical_pos) + i64::from(top) - i64::from(first)
        });
        if hides_later_page {
            return false;
        }
        align_file_positions_before(paragraphs, para_idx, 0);
        let shift = FlowShift::to_page_top(paragraphs, para_idx, 0, top.saturating_sub(first));
        shift_following(paragraphs, para_idx, Some(previous_end), shift);
        true
    }

    /// 문단 첫 줄의 자리를 먼저 적은 뒤, 옮긴 문단의 중간 줄에서 쪽이 바뀌는 자리를 저장 사본에 적는다.
    ///
    /// 지금 쪽이 시작하는 줄은 쪽 원점 0으로 적고, 옮기기 전에 쪽이 시작하던 줄에 남은 0은 앞
    /// 줄에 이어 적는다. 둘 중 하나라도 남으면 다시 열 때 옛 줄에서 쪽이 바뀐다. 문서 순서로
    /// 고쳐, 앞에서 옮긴 줄 끝에 뒤 줄을 잇는다.
    /// `first_rows`는 첫 줄의 자리를 이미 적은 문단이다. 그 줄은 쪽 위에서 잰 값이라 앞 문단 끝에서 다시 재지 않는다.
    fn write_page_row_starts(
        &self,
        document: &mut Document,
        starts: &ShiftedPageStarts,
        first_rows: &[(usize, usize)],
    ) {
        for (section_idx, result) in self.pagination.iter().enumerate() {
            let Some(section) = document.sections.get_mut(section_idx) else {
                continue;
            };
            let paragraphs = &mut section.paragraphs;
            for (page_idx, page) in result.pages.iter().enumerate() {
                let mut opened = false;
                for item in placed_rows_on(page, page_idx > 0, paragraphs) {
                    let displaced = starts
                        .displaced
                        .get(section_idx)
                        .and_then(|pages| pages.get(page_idx))
                        .is_some_and(|&displaced| displaced);
                    let Some(rows) = item.rows(paragraphs, displaced) else {
                        continue;
                    };
                    if item.opens_page && rows.start == 0 {
                        opened = first_rows.contains(&(section_idx, item.para_idx))
                            || self.open_page_at(paragraphs, item.para_idx, None);
                    } else if item.opens_page {
                        if let Some(origin) = continued_row(&paragraphs[item.para_idx], rows.start)
                        {
                            align_file_positions_before(paragraphs, item.para_idx, rows.start);
                            let shift = FlowShift::to_page_top(
                                paragraphs,
                                item.para_idx,
                                rows.start,
                                -origin,
                            );
                            shift_from_row(paragraphs, item.para_idx, rows.start, shift);
                            opened = true;
                        }
                    }
                    for row in rows.start + 1..rows.end {
                        if let Some(end) = stale_row_origin(&paragraphs[item.para_idx], row) {
                            let shift =
                                FlowShift::to_previous_row(&paragraphs[item.para_idx], row, end);
                            shift_from_row(paragraphs, item.para_idx, row, shift);
                        }
                    }
                }
                if opened {
                    self.join_page_origins(page, paragraphs, None);
                }
            }
        }
    }

    fn sync_tac_host_row(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        measured_px: f64,
    ) -> bool {
        // 행마다 px로 바꿔 더한 합은 정수 HWPUNIT보다 조금 작을 수 있다. 버리면 표 높이가 행 합보다
        // 1 작아져 다시 열 때 저장 격자가 닫히지 않는다.
        let content = (measured_px / crate::renderer::hwpunit_to_px(1, self.dpi)).round() as i64;
        let Some(paragraphs) = self
            .document
            .sections
            .get_mut(section_idx)
            .map(|section| &mut section.paragraphs)
        else {
            return false;
        };
        let Some(declared) = paragraphs
            .get(para_idx)
            .and_then(|para| para.controls.get(control_idx))
            .and_then(|ctrl| match ctrl {
                Control::Table(table) => Some(i64::from(table.common.height)),
                _ => None,
            })
        else {
            return false;
        };
        let Some(shifted) = move_host_row(paragraphs, para_idx, control_idx, declared, content)
        else {
            return false;
        };
        self.recompose_paragraph(section_idx, para_idx);
        self.mark_paragraph_dirty(section_idx, para_idx);
        for index in shifted {
            self.mark_paragraph_dirty(section_idx, index);
        }
        self.mark_section_dirty(section_idx);
        true
    }
}

/// 한 문단 목록(본문·셀·글상자) 안에서 `paragraphs[para_idx]`의 글자처럼 취급 표가
/// `declared`에서 `content`로 높이가 바뀌었을 때, 표가 놓인 저장 줄과 같은 저장 흐름의
/// 뒤 문단 vpos를 같은 차이만큼 옮기고 표 높이를 갱신한다.
/// 바뀐 뒤 문단 번호 목록을 돌려주며, 아무것도 바꾸지 않으면 None이다.
pub(crate) fn move_host_row(
    paragraphs: &mut [Paragraph],
    para_idx: usize,
    control_idx: usize,
    declared: i64,
    content: i64,
) -> Option<Vec<usize>> {
    let para = paragraphs.get(para_idx)?;
    let Some(Control::Table(table)) = para.controls.get(control_idx) else {
        return None;
    };
    if !table.common.treat_as_char
        || table.caption.is_some()
        || table.common.height == 0
        || declared <= 0
    {
        return None;
    }
    // 표 외곽 상자 전체가 그 줄의 글자 높이일 때만 표가 그 저장 줄을 소유한다.
    let row = control_line_seg_index(para, control_idx)?;
    let seg = para.line_segs.get(row)?;
    let old_band =
        declared + i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    if seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0 || i64::from(seg.text_height) != old_band
    {
        return None;
    }
    let delta = content - declared;
    if delta.abs() <= ROUNDING_HU || content <= 0 {
        return None;
    }
    let (Ok(content), Ok(delta), Ok(old_band)) = (
        u32::try_from(content),
        i32::try_from(delta),
        i32::try_from(old_band),
    ) else {
        return None;
    };
    let new_band = old_band.saturating_add(delta);
    let old_end = paragraph_flow_end(para);

    let para = &mut paragraphs[para_idx];
    if let Some(Control::Table(table)) = para.controls.get_mut(control_idx) {
        table.sync_ctrl_height(content);
    }
    for (index, seg) in para.line_segs.iter_mut().enumerate() {
        // 한컴은 문단의 모든 줄 line_height에 가장 높은 줄 높이를 적는다.
        if seg.line_height == old_band {
            seg.line_height = new_band;
        }
        if index == row {
            seg.text_height = new_band;
            seg.baseline_distance = ((i64::from(seg.baseline_distance) * i64::from(new_band)
                + i64::from(old_band) / 2)
                / i64::from(old_band)) as i32;
        } else if index > row {
            seg.vertical_pos = seg.vertical_pos.saturating_add(delta);
        }
    }
    shift_source_positions(para, row + 1, delta);
    Some(shift_following(
        paragraphs,
        para_idx + 1,
        old_end,
        FlowShift::same(delta),
    ))
}

/// 한 문단 목록 안에서 `paragraphs[para_idx]`에 문단 기준으로 붙은 위아래 배치 표
/// (글자처럼 취급 아님)가 `declared`에서 `height`로 높이가 바뀌었을 때, 옛 표 아래 끝보다
/// 아래에 저장된 그 문단의 줄과 같은 저장 흐름의 뒤 문단 vpos를 같은 차이만큼 옮긴다.
/// 표 높이(sz)는 바꾸지 않는다. 옮긴 뒤 문단 번호 목록을 돌려주며, 옮길 것이 없으면 None이다.
pub(crate) fn move_block_below(
    paragraphs: &mut [Paragraph],
    para_idx: usize,
    control_idx: usize,
    declared: i64,
    height: i64,
) -> Option<Vec<usize>> {
    let para = paragraphs.get(para_idx)?;
    let Some(Control::Table(table)) = para.controls.get(control_idx) else {
        return None;
    };
    if table.common.treat_as_char
        || table.common.text_wrap != TextWrap::TopAndBottom
        || table.common.vert_rel_to != VertRelTo::Para
        || declared <= 0
    {
        return None;
    }
    let delta = i32::try_from(height - declared).ok()?;
    if i64::from(delta).abs() <= ROUNDING_HU {
        return None;
    }
    // 표 윗변은 앵커 문단 첫 줄에서 세로 오프셋만큼 내려온 자리다.
    let first = para.line_segs.first()?;
    let old_bottom =
        i64::from(first.vertical_pos) + i64::from(table.common.vertical_offset as i32) + declared;
    let below = |seg: &LineSeg| {
        seg.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
            && i64::from(seg.vertical_pos) >= old_bottom
    };
    let host_rows = para.line_segs.iter().position(below);
    let next_below = paragraphs
        .get(para_idx + 1)
        .and_then(|next| next.line_segs.first())
        .is_some_and(below);
    if host_rows.is_none() && !next_below {
        return None;
    }
    let old_end = paragraph_flow_end(&paragraphs[para_idx]);
    let para = &mut paragraphs[para_idx];
    if let Some(row) = host_rows {
        for seg in para.line_segs.iter_mut().skip(row) {
            seg.vertical_pos = seg.vertical_pos.saturating_add(delta);
        }
        shift_source_positions(para, row, delta);
        para.stored_flow_shifted = true;
    }
    if !next_below {
        return Some(Vec::new());
    }
    Some(shift_following(
        paragraphs,
        para_idx + 1,
        old_end,
        FlowShift::same(delta),
    ))
}

/// `from` 문단부터 같은 저장 흐름에 용지나 쪽에 고정한 자리 차지 개체가 있는가. 이 개체는 글을 따라
/// 움직이지 않으므로, 개체가 벌린 간격까지 문단과 함께 옮기면 없는 빈자리가 생긴다.
fn page_fixed_band_in_flow(paragraphs: &[Paragraph], from: usize) -> bool {
    let mut previous_end: Option<i32> = None;
    for para in &paragraphs[from..] {
        let Some(first) = para.line_segs.first() else {
            continue;
        };
        if previous_end.is_some_and(|end| first.vertical_pos < end) {
            return false;
        }
        previous_end = paragraph_flow_end(para);
        let fixed_band = para.controls.iter().any(|control| {
            let common = match control {
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                Control::Table(table) => &table.common,
                _ => return false,
            };
            !common.treat_as_char
                && common.text_wrap == TextWrap::TopAndBottom
                && matches!(common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
        });
        if fixed_band {
            return true;
        }
    }
    false
}

/// 저장 흐름의 이동량. HWPX에서 온 문단은 화면에 쓰는 줄 위치와 파일에 쓰는 위치를 따로 가지며,
/// 편집은 화면 위치만 옮긴다. 같은 자리에 맞추려면 두 위치를 각각의 차이만큼 옮겨야 한다.
struct FlowShift {
    line: i32,
    file: i32,
    file_last: Option<i32>,
    file_page_ended: bool,
    /// 쪽 첫 줄로 옮기는가. 두 위치가 이미 같은 문단은 화면 위치와 함께 옮겨야 옮긴 뒤에도 같다.
    to_page_top: bool,
}

impl FlowShift {
    /// 두 위치를 같은 차이만큼 옮긴다.
    fn same(delta: i32) -> Self {
        Self::with_file(delta, delta)
    }

    fn with_file(line: i32, file: i32) -> Self {
        Self {
            line,
            file,
            file_last: None,
            file_page_ended: false,
            to_page_top: false,
        }
    }

    /// `index` 문단의 `row` 줄을 쪽 첫 줄로 옮긴다. 옮긴 뒤에는 두 위치가 같다. 그 문단에 파일 위치가
    /// 없으면 같은 흐름에서 처음 나오는 파일 위치로 차이를 잰다.
    fn to_page_top(paragraphs: &[Paragraph], index: usize, row: usize, delta: i32) -> Self {
        let gap = file_position_gap(&paragraphs[index], row)
            .or_else(|| following_position_gap(paragraphs, index))
            .unwrap_or(0);
        Self {
            to_page_top: true,
            ..Self::with_file(delta, delta.saturating_add(gap))
        }
    }

    /// `row` 줄을 같은 문단의 앞 줄에 잇는다.
    fn to_previous_row(para: &Paragraph, row: usize, delta: i32) -> Self {
        let gap = |row| file_position_gap(para, row).unwrap_or(0);
        let file = delta.saturating_add(gap(row) - row.checked_sub(1).map_or(0, gap));
        Self::with_file(delta, file)
    }

    /// `next` 문단을 `previous` 끝에 잇는다. 파일 위치는 파일 위치가 있는 앞 문단을 기준으로 잰다.
    fn to_previous_paragraph(
        paragraphs: &[Paragraph],
        previous: usize,
        next: usize,
        delta: i32,
    ) -> Self {
        let previous_gap = paragraphs[..=previous]
            .iter()
            .rev()
            .find_map(|para| file_position_gap(para, para.line_segs.len().checked_sub(1)?))
            .unwrap_or(0);
        let gap = file_position_gap(&paragraphs[next], 0).unwrap_or(previous_gap);
        Self::with_file(delta, delta.saturating_add(gap - previous_gap))
    }
}

/// `row` 줄의 화면 위치가 파일 위치보다 얼마나 아래인가.
fn file_position_gap(para: &Paragraph, row: usize) -> Option<i32> {
    let file = *para.source_line_seg_vertical_pos.as_ref()?.get(row)?;
    Some(para.line_segs.get(row)?.vertical_pos.saturating_sub(file))
}

/// 새 쪽을 여는 줄 앞에서, 편집이 화면 위치만 내린 줄들의 파일 위치를 화면 위치에 맞춘다. 파일의 앞 쪽
/// 끝이 본문 안쪽에 남으면 다시 열 때 새 쪽 원점을 쪽 경계로 읽지 않고 앞 줄에 잇는다.
fn align_file_positions_before(paragraphs: &mut [Paragraph], index: usize, row: usize) {
    let previous_line = |paragraphs: &[Paragraph], para: usize, row: usize| {
        row.checked_sub(1).map(|last| (para, last)).or_else(|| {
            (0..para).rev().find_map(|para| {
                let last = paragraphs[para].line_segs.len().checked_sub(1)?;
                Some((para, last))
            })
        })
    };
    let gap_at = |paragraphs: &[Paragraph], line: (usize, usize)| {
        file_position_gap(&paragraphs[line.0], line.1)
    };
    let Some(last) = previous_line(paragraphs, index, row) else {
        return;
    };
    let Some(gap) = gap_at(paragraphs, last).filter(|&gap| gap > 0) else {
        return;
    };
    let mut delta = gap;
    let mut first = last;
    while let Some(before) = previous_line(paragraphs, first.0, first.1) {
        let Some(before_gap) = gap_at(paragraphs, before) else {
            break;
        };
        // 두 줄이 화면과 파일 모두에서 이어지고 차이가 한 줄보다 작으면 문단 간격을 적는 방식만 다른
        // 같은 묶음이다. 여기서 끊으면 앞 줄만 옛 자리에 남아 다시 열 때 그 줄이 쪽을 연다.
        let line_height = paragraphs[first.0].line_segs[first.1].line_height;
        if before_gap == gap || (before_gap > 0 && (before_gap - gap).abs() < line_height) {
            first = before;
            continue;
        }
        // 차이가 바뀌는 곳에서 파일 위치가 이미 앞 줄에 이어지면 어긋난 것은 화면 위치다.
        let line = &paragraphs[before.0].line_segs[before.1];
        let next = paragraphs[first.0].line_segs[first.1].vertical_pos;
        let screen = i64::from(next)
            - i64::from(line.vertical_pos)
            - i64::from(line.line_height)
            - i64::from(line.line_spacing);
        let file = screen - i64::from(gap) + i64::from(before_gap);
        if file.abs() < screen.abs() {
            return;
        }
        // 화면에서는 이어진 두 줄인데 파일 위치만 옛 쪽 원점으로 되돌아가 있으면, 화면 위치가 아니라 앞 줄의
        // 파일 위치에 잇는다. 화면 위치에 맞추면 앞 쪽까지 쌓인 높이가 두 줄 사이 빈 자리로 남는다.
        if screen == 0 && file < 0 {
            delta = gap.saturating_sub(before_gap);
        }
        break;
    }
    for para in first.0..=last.0 {
        let start = if para == first.0 { first.1 } else { 0 };
        let end = if para == last.0 {
            last.1 + 1
        } else {
            paragraphs[para].line_segs.len()
        };
        if let Some(positions) = paragraphs[para]
            .source_line_seg_vertical_pos
            .as_mut()
            .and_then(|positions| positions.get_mut(start..end))
        {
            for position in positions {
                *position = position.saturating_add(delta);
            }
        }
    }
}

/// `index` 뒤에 이어지는 같은 저장 흐름에서 처음 나오는 화면 위치와 파일 위치의 차이.
fn following_position_gap(paragraphs: &[Paragraph], index: usize) -> Option<i32> {
    let mut previous = paragraphs[index].line_segs.last()?.vertical_pos;
    for para in &paragraphs[index + 1..] {
        let Some(first) = para.line_segs.first() else {
            continue;
        };
        if first.vertical_pos < previous {
            return None;
        }
        if let Some(gap) = file_position_gap(para, 0) {
            return Some(gap);
        }
        previous = para.line_segs.last()?.vertical_pos;
    }
    None
}

/// `from` 문단부터 같은 저장 흐름의 문단 vpos를 `delta`만큼 옮기고 옮긴 문단을 돌려준다.
/// 쪽·단 시작으로 vpos가 앞 문단 끝보다 작아지는 문단부터는 저장 좌표를 그대로 둔다. 문단
/// 중간에서 쪽이 바뀌면 그 앞 줄까지만 옮긴다.
fn shift_following(
    paragraphs: &mut [Paragraph],
    from: usize,
    mut previous_end: Option<i32>,
    mut shift: FlowShift,
) -> Vec<usize> {
    let mut shifted = Vec::new();
    let mut previous_empty_box = None;
    for (index, next) in paragraphs.iter_mut().enumerate().skip(from) {
        let empty_box = next.stored_empty_line_box();
        let shared_origin = empty_box.is_some() && empty_box == previous_empty_box;
        previous_empty_box = empty_box;
        let Some(first) = next.line_segs.first() else {
            continue;
        };
        if !shared_origin && previous_end.is_some_and(|end| first.vertical_pos < end) {
            break;
        }
        previous_end = paragraph_flow_end(next);
        shifted.push(index);
        if shift_rows(next, 0, &mut shift) {
            break;
        }
    }
    shifted
}

/// 문단의 `from` 줄부터 옮긴다. 쪽 원점으로 되돌아가는 줄을 만나면 그 앞에서 멈추고 true다.
fn shift_rows(para: &mut Paragraph, from: usize, shift: &mut FlowShift) -> bool {
    let reset = (from + 1..para.line_segs.len())
        .find(|&row| para.line_segs[row].vertical_pos < para.line_segs[row - 1].vertical_pos);
    let end = reset.unwrap_or(para.line_segs.len());
    let file = if shift.to_page_top && file_position_gap(para, from) == Some(0) {
        shift.line
    } else {
        shift.file
    };
    para.stored_flow_shifted = true;
    for seg in &mut para.line_segs[from..end] {
        seg.vertical_pos = seg.vertical_pos.saturating_add(shift.line);
    }
    if let Some(positions) = para.source_line_seg_vertical_pos.as_mut() {
        for position in positions.iter_mut().take(end).skip(from) {
            // 화면 좌표는 옛 쪽을 이어 쌓기도 하지만 파일 좌표는 쪽마다 새로 시작한다.
            if shift.file_last.is_some_and(|last| *position < last) {
                shift.file_page_ended = true;
            }
            if shift.file_page_ended {
                break;
            }
            shift.file_last = Some(*position);
            *position = position.saturating_add(file);
        }
    }
    reset.is_some()
}

/// `row` 줄부터 같은 저장 흐름의 줄과 뒤 문단을 옮긴다.
fn shift_from_row(paragraphs: &mut [Paragraph], para_idx: usize, row: usize, mut shift: FlowShift) {
    let end = paragraph_flow_end(&paragraphs[para_idx]);
    if !shift_rows(&mut paragraphs[para_idx], row, &mut shift) {
        shift_following(paragraphs, para_idx + 1, end, shift);
    }
}

/// 앞 줄에 이어 저장한 원본 줄이면 그 vpos.
fn continued_row(para: &Paragraph, row: usize) -> Option<i32> {
    let (previous, current) = (
        para.line_segs.get(row.checked_sub(1)?)?,
        para.line_segs.get(row)?,
    );
    (current.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && current.vertical_pos > previous.vertical_pos)
        .then_some(current.vertical_pos)
}

/// 밀린 쪽 가운데 놓인 문단의 중간 줄에 남은 옛 쪽 원점을 앞 줄 끝에 잇고, 옮긴 문단을 돌려준다.
/// 그대로 두면 그 줄부터 뒤 문단이 쪽 위로 당겨져 앞 글과 겹친다.
fn join_row_origins_inside(page: &PageContent, paragraphs: &mut [Paragraph]) -> Vec<usize> {
    let mut moved = Vec::new();
    for item in placed_rows_on(page, false, paragraphs) {
        let Some(rows) = item.rows(paragraphs, true) else {
            continue;
        };
        for row in rows.start + 1..rows.end {
            if let Some(end) = stale_row_origin(&paragraphs[item.para_idx], row) {
                let shift = FlowShift::to_previous_row(&paragraphs[item.para_idx], row, end);
                shift_from_row(paragraphs, item.para_idx, row, shift);
                moved.push(item.para_idx);
            }
        }
    }
    moved
}

/// 쪽 원점 0이 남은 줄이면 앞 줄 끝까지의 거리.
fn stale_row_origin(para: &Paragraph, row: usize) -> Option<i32> {
    let (previous, current) = (
        para.line_segs.get(row.checked_sub(1)?)?,
        para.line_segs.get(row)?,
    );
    (current.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && current.vertical_pos == 0
        // 바로 앞 줄에서 쪽이 새로 열렸으면 앞 줄도 0이다. 개체 양옆에 나뉜 한 줄은 가로 자리가 다르다.
        && (previous.vertical_pos > 0
            || (previous.vertical_pos == 0 && previous.column_start == current.column_start)))
        .then(|| {
            previous
                .vertical_pos
                .saturating_add(line_flow_advance_hu(previous, para.controls.is_empty()))
        })
}

/// 본문에 놓인 문단 첫 줄의 위(px). 칸이나 글상자 안의 줄은 보지 않는다.
fn body_line_top(node: &RenderNode, section: usize, para: usize) -> Option<f64> {
    match &node.node_type {
        RenderNodeType::TextLine(line) => (line.section_index == Some(section)
            && line.para_index == Some(para)
            && line.line_index.is_none_or(|index| index == 0))
        .then_some(node.bbox.y),
        RenderNodeType::Page(_) | RenderNodeType::Body { .. } | RenderNodeType::Column(_) => node
            .children
            .iter()
            .find_map(|child| body_line_top(child, section, para)),
        _ => None,
    }
}

/// 본문에 놓인 표의 위(px).
fn body_table_top(node: &RenderNode, section: usize, para: usize) -> Option<f64> {
    match &node.node_type {
        RenderNodeType::Table(table) => (table.section_index == Some(section)
            && table.para_index == Some(para))
        .then_some(node.bbox.y),
        RenderNodeType::Page(_) | RenderNodeType::Body { .. } | RenderNodeType::Column(_) => node
            .children
            .iter()
            .find_map(|child| body_table_top(child, section, para)),
        _ => None,
    }
}

/// 본문에 놓인 표의 아래(px).
fn body_table_bottom(node: &RenderNode, section: usize, para: usize) -> Option<f64> {
    match &node.node_type {
        RenderNodeType::Table(table) => (table.section_index == Some(section)
            && table.para_index == Some(para))
        .then_some(node.bbox.y + node.bbox.height),
        RenderNodeType::Page(_) | RenderNodeType::Body { .. } | RenderNodeType::Column(_) => node
            .children
            .iter()
            .find_map(|child| body_table_bottom(child, section, para)),
        _ => None,
    }
}

/// 표의 마지막 조각이 `delta`만큼 길어졌으면 첫 조각 높이를 그만큼 줄여 적는다. 한컴은 나뉜 표의
/// 높이에 첫 조각만 적으므로 `표 높이 + 표 뒤 줄 위치 = 행 높이의 합`이다. 한쪽만 고치면 다시 열 때
/// 첫 조각이 옛 높이만큼 자리를 요구해 표가 통째로 다음 쪽으로 간다.
fn shorten_first_piece(host: &mut Paragraph, delta: i32) {
    let Some(line) = host
        .line_segs
        .first()
        .map(|line| i64::from(line.vertical_pos))
    else {
        return;
    };
    let [Control::Table(table)] = host.controls.as_mut_slice() else {
        return;
    };
    let rows: i64 = table.get_row_heights().into_iter().map(i64::from).sum();
    let first_piece = i64::from(table.common.height);
    let margins = i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    if (first_piece + line - rows).abs() > margins + ROUNDING_HU {
        return;
    }
    if let Some(height) = u32::try_from(first_piece - i64::from(delta))
        .ok()
        .filter(|&height| height > 0)
    {
        table.sync_ctrl_height(height);
    }
}

/// 나뉜 표의 마지막 조각 뒤에 놓인 글을 그 조각의 끝에 맞춰 적는다. 표가 밀려 마지막 조각의 높이가
/// 달라졌는데 옛 자리가 남으면, 다시 열 때 그 자리에 맞춰 표를 다른 행에서 나눈다.
fn write_table_follower(
    paragraphs: &mut [Paragraph],
    follower: &TableFollower,
    host_on_previous_page: bool,
) {
    let first = |index: usize| {
        paragraphs
            .get(index)
            .and_then(|para| para.line_segs.first())
            .map(|line| line.vertical_pos)
    };
    let Some(current) = first(follower.para) else {
        return;
    };
    // 다시 열 때 이 위치까지 마지막 조각을 늘리므로, 조각보다 아래에 남은 자리도 맞춘다.
    let delta = follower.top.saturating_sub(current);
    if i64::from(delta).abs() <= ROUNDING_HU {
        return;
    }
    // 표가 달린 문단의 줄도 마지막 조각 아래에 저장돼 있으면 앞 문단보다 위로 되돌아가 있다.
    let host_follows = follower.para == follower.host
        || !host_on_previous_page
            && follower.host.checked_sub(1).is_some_and(|previous| {
                first(follower.host)
                    .zip(first(previous))
                    .is_some_and(|(host, previous)| host < previous && host <= current)
            });
    let from = if host_follows {
        shorten_first_piece(&mut paragraphs[follower.host], delta);
        follower.host
    } else {
        follower.host + 1
    };
    let shift = FlowShift::to_page_top(paragraphs, from, 0, delta);
    shift_following(paragraphs, from, None, shift);
}

/// 칸 안에서 앞 줄 다음 줄이 쪽을 새로 여는가. 앞 줄은 이미 `delta`만큼 옮겼다.
fn cell_page_starts_at(
    paragraphs: &[Paragraph],
    (before, last): (usize, usize),
    (index, row): (usize, usize),
    delta: i32,
) -> bool {
    let previous = &paragraphs[before].line_segs[last];
    let current = &paragraphs[index].line_segs[row];
    let origin = previous.vertical_pos.saturating_sub(delta);
    // 개체 양옆에 나뉜 한 줄은 세로 자리가 같고 가로 자리가 다르다.
    let same_line = before == index && previous.column_start != current.column_start;
    current.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY == 0
        && (current.vertical_pos < origin || (current.vertical_pos == origin && !same_line))
}

/// 쪽에 걸쳐 나눌 수 있는 표의 칸 안에 쪽을 새로 여는 줄이 있는가.
fn holds_cell_page_origin(table: &crate::model::table::Table) -> bool {
    table.layout_page_break() != crate::model::table::TablePageBreak::None
        && table
            .cells
            .iter()
            .any(|cell| cell_page_origins(&cell.paragraphs) > 0)
}

/// `row` 행을 `turn`번째로 나눈 자리가 그 행의 칸에 저장된 `turn`번째 쪽 시작 줄과 다른가. `cut`은 이 행에만
/// 걸친 칸마다 앞 쪽들에 놓은 줄 수다. 쪽 끝에 닿는 줄 하나는 편집하지 않은 문서에서도 저장된 자리와 다르게
/// 나뉘므로 한 줄 차이는 같은 자리로 본다. 개체가 든 칸은 줄 수로 셀 수 없어 보지 않는다.
fn cut_moved_off_cell_origin(
    table: &crate::model::table::Table,
    row: usize,
    turn: usize,
    cut: &[usize],
) -> bool {
    let mut cells: Vec<_> = table
        .cells
        .iter()
        .filter(|cell| usize::from(cell.row) == row && cell.row_span == 1)
        .collect();
    cells.sort_by_key(|cell| cell.col);
    cells.len() == cut.len()
        && cells.iter().zip(cut).any(|(cell, &placed)| {
            cell.paragraphs.iter().all(|para| para.controls.is_empty())
                && cell_page_origin_lines(&cell.paragraphs)
                    .nth(turn)
                    .is_some_and(|origin| origin.abs_diff(placed) > 1)
        })
}

/// 칸 안에서 쪽을 새로 여는 줄이 칸의 몇 번째 줄인지 차례로 준다.
fn cell_page_origin_lines(paragraphs: &[Paragraph]) -> impl Iterator<Item = usize> + '_ {
    let rows: Vec<(usize, usize)> = paragraphs
        .iter()
        .enumerate()
        .flat_map(|(index, para)| (0..para.line_segs.len()).map(move |row| (index, row)))
        .collect();
    (1..rows.len())
        .filter(move |&line| cell_page_starts_at(paragraphs, rows[line - 1], rows[line], 0))
}

/// 칸 안에서 쪽을 새로 여는 줄의 수.
fn cell_page_origins(paragraphs: &[Paragraph]) -> usize {
    cell_page_origin_lines(paragraphs).count()
}

/// 행 중간에서 나뉜 행(`cuts`)이 칸에 저장된 쪽 시작의 행과 모두 짝이 맞는가. 여러 행에 걸친 칸의 쪽 시작은
/// 걸친 행 가운데 어느 행에서 나뉘어도 같은 자리다.
fn cuts_match_cell_origins(table: &crate::model::table::Table, mut cuts: Vec<usize>) -> bool {
    let mut rows = std::collections::BTreeMap::<usize, usize>::new();
    let mut spans = Vec::new();
    for cell in &table.cells {
        let count = cell_page_origins(&cell.paragraphs);
        let row = usize::from(cell.row);
        if count == 0 {
            continue;
        }
        if cell.row_span > 1 {
            spans.push((row..row + usize::from(cell.row_span), count));
        } else {
            let most = rows.entry(row).or_default();
            *most = count.max(*most);
        }
    }
    for (row, count) in &rows {
        for _ in 0..*count {
            let Some(at) = cuts.iter().position(|cut| cut == row) else {
                return false;
            };
            cuts.swap_remove(at);
        }
    }
    spans.sort_by_key(|(range, _)| (range.len(), range.start));
    let mut matched: Vec<usize> = rows
        .iter()
        .flat_map(|(&row, &count)| std::iter::repeat_n(row, count))
        .collect();
    for (range, count) in spans {
        let held = matched.iter().filter(|row| range.contains(row)).count();
        for _ in held..count {
            let Some(at) = cuts.iter().position(|cut| range.contains(cut)) else {
                return false;
            };
            matched.push(cuts.swap_remove(at));
        }
    }
    cuts.is_empty()
}

/// 저장 줄로 잰 한 쪽의 글 흐름. 쪽 위를 0으로 둔 HWPUNIT이다.
struct PageFlowExtent {
    /// 저장 위치에 더하면 쪽 안의 자리가 되는 값.
    base: i64,
    end: i64,
    overflows: bool,
    after_table: bool,
}

/// 글자처럼 취급한 표가 저장 줄 하나의 높이 안에 들어 있는가. 이 줄의 끝이 곧 표의 끝이다.
fn line_holds_table(para: &Paragraph, control_index: usize) -> bool {
    let Some(Control::Table(table)) = para.controls.get(control_index) else {
        return false;
    };
    table.common.treat_as_char
        && control_line_seg_index(para, control_index)
            .and_then(|row| para.line_segs.get(row))
            .is_some_and(|line| i64::from(line.line_height) >= i64::from(table.common.height))
}

/// 문단 마지막 줄의 끝이 표의 끝보다 아래인가. 표가 줄 안에 들어 있거나, 줄이 자리차지 표 아래에
/// 저장돼 있으면 그렇다. `gap`은 앞 문단과의 문단 간격이고 `placed`는 한 쪽에 놓인 표의 잰 높이다.
fn last_line_covers_table(
    paragraphs: &[Paragraph],
    para_idx: usize,
    control_index: usize,
    gap: i32,
    placed: Option<i32>,
) -> bool {
    let Some(para) = paragraphs.get(para_idx) else {
        return false;
    };
    if line_holds_table(para, control_index) {
        return true;
    }
    let (Some(Control::Table(table)), Some(first), Some(previous_end)) = (
        para.controls.get(control_index),
        para.line_segs.first(),
        para_idx
            .checked_sub(1)
            .and_then(|previous| paragraph_flow_end(&paragraphs[previous])),
    ) else {
        return false;
    };
    crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        && i64::from(first.vertical_pos)
            >= i64::from(previous_end)
                + i64::from(gap)
                + i64::from(table.common.height as i32).max(i64::from(placed.unwrap_or(0)))
}

/// 글줄이 높이 `height`인 자기 표 아래에 저장돼 있는지. 앞 글과 글줄 사이에 표가 들어갈 만큼 벌어져 있다.
fn line_is_below_table(paragraphs: &[Paragraph], host: usize, height: i32) -> bool {
    let Some(line) = paragraphs[host].line_segs.first() else {
        return false;
    };
    let before = host
        .checked_sub(1)
        .and_then(|index| paragraph_flow_end(&paragraphs[index]))
        .filter(|&end| end <= line.vertical_pos)
        .unwrap_or(0);
    line.vertical_pos.saturating_sub(before) >= height
}

/// 문단의 줄을 앞 쪽에 두고 다음 쪽으로 넘어간 자리차지 표가 쪽 위에서 차지하는 높이.
fn carried_table_extent(
    paragraphs: &[Paragraph],
    para_idx: usize,
    control_index: usize,
    placed: &dyn Fn(usize, usize) -> Option<i32>,
) -> Option<i32> {
    let para = paragraphs.get(para_idx)?;
    let Some(Control::Table(table)) = para.controls.get(control_index) else {
        return None;
    };
    (crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        && para.controls.len() == 1)
        .then(|| {
            (table.common.vertical_offset as i32)
                .max(0)
                .saturating_add(
                    (table.common.height as i32).max(placed(para_idx, control_index).unwrap_or(0)),
                )
                .saturating_add(i32::from(table.outer_margin_top))
                .saturating_add(i32::from(table.outer_margin_bottom))
        })
}

/// 뒤 문단이 표의 나머지 조각 아래 자리로 저장돼 있거나, 표만 다음 쪽으로 넘어가 글줄 바로 뒤에 저장돼
/// 있는데 표가 글줄과 한 쪽에 온전히 놓였으면 그 표의 끝.
fn gathered_table_end(
    paragraphs: &[Paragraph],
    para_idx: usize,
    control_index: usize,
    placed: &dyn Fn(usize, usize) -> Option<i32>,
) -> Option<i32> {
    let extent = carried_table_extent(paragraphs, para_idx, control_index, placed)?;
    let para = paragraphs.get(para_idx)?;
    let line = para.line_segs.first()?;
    let host = line.vertical_pos;
    let successor = paragraphs.get(para_idx + 1)?;
    let next = successor.line_segs.first()?.vertical_pos;
    // 두 문단이 함께 밀렸으면 옛 조각 아래 자리도 그만큼 내려가 있어 표 높이와 견줄 수 없다.
    let moved_together = para.stored_flow_shifted && successor.stored_flow_shifted;
    let old_remainder = next > 0 && next < host && (moved_together || next < extent);
    // 표가 글줄 아래에 놓이는 문단이어야 뒤 글이 표만큼 내려간다.
    let table_was_carried = para.line_segs.len() == 1
        && matches!(para.controls.get(control_index), Some(Control::Table(table))
            if table.common.vertical_offset as i32 >= line.line_height)
        && paragraph_flow_end(para).is_some_and(|end| (next - end).abs() <= ROUNDING_HU as i32);
    (old_remainder || table_was_carried).then(|| host.saturating_add(extent))
}

/// 표가 이 쪽에서 나뉘거나 표 뒤에서 저장 위치가 되돌아가면 잴 수 없어 `None`이다. 앞 쪽에서 넘어온 표
/// 조각이나 그림으로 시작한 쪽은 그 높이가 저장 위치에 없으므로 조판이 쓴 높이에서 거꾸로 잰다.
fn page_flow_extent(
    column: &crate::renderer::pagination::ColumnContent,
    paragraphs: &[Paragraph],
    height: i64,
    dpi: f64,
) -> Option<PageFlowExtent> {
    // 옮긴 문단의 중간 줄에도 옛 쪽 원점이 남아 있으므로, 되돌아간 줄은 앞 줄 끝에 이어 잰다.
    let mut base = 0i64;
    let mut line_end = None;
    let mut bottom = i64::MIN;
    let mut carried_top = false;
    let mut after_table = false;
    // 글줄과 표가 따로 놓인 문단의 줄은 한 번만 잰다.
    let mut measured = (usize::MAX, 0);
    for item in flow_items(column, paragraphs) {
        let (para_index, mut rows, table) = match *item {
            PageItem::FullParagraph { para_index } => (para_index, 0..usize::MAX, false),
            PageItem::PartialParagraph {
                para_index,
                start_line,
                end_line,
            } => (para_index, start_line..end_line, false),
            PageItem::Table {
                para_index,
                control_index,
            } => {
                let in_line = paragraphs
                    .get(para_index)
                    .is_some_and(|para| line_holds_table(para, control_index));
                (para_index, 0..usize::MAX, !in_line)
            }
            PageItem::PartialTable {
                is_continuation: true,
                ..
            } if line_end.is_none() => {
                carried_top = true;
                continue;
            }
            PageItem::Shape { .. } if line_end.is_none() => {
                carried_top = true;
                continue;
            }
            _ => return None,
        };
        let para = paragraphs.get(para_index)?;
        // 다음 쪽으로 넘긴 그림의 높이는 조판이 쓴 높이에 남아 있다.
        if carried_top && sends_object_on(column, para_index, para) {
            return None;
        }
        if measured.0 == para_index {
            rows.start = rows.start.max(measured.1);
        }
        measured = (para_index, rows.end.min(para.line_segs.len()));
        let lines = para.line_segs.iter().take(rows.end).skip(rows.start);
        for line in lines {
            let top = i64::from(line.vertical_pos);
            match line_end {
                None => base = -top,
                // 표가 차지한 높이는 뒤 줄의 저장 위치에만 있어, 표 뒤에서 되돌아가면 잴 수 없다.
                Some(_) if after_table && base + top < line_end.unwrap_or(0) => return None,
                Some(end) if base + top < end => base = end - top,
                Some(_) => {}
            }
            line_end =
                Some(base + top + i64::from(line_flow_advance_hu(line, para.controls.is_empty())));
            // 한컴은 글이 없는 문단도 넘치면 다음 쪽에서 시작한다.
            bottom = bottom.max(base + top + i64::from(line.line_height));
            after_table = table;
        }
    }
    let end = line_end?;
    let carried = if carried_top {
        i64::from(px_to_hwpunit(column.used_height, dpi)) - end
    } else {
        0
    };
    Some(PageFlowExtent {
        base: base + carried,
        end: end + carried,
        overflows: bottom + carried > height + i64::from(ROUNDING_HU),
        after_table,
    })
}

/// 문단의 글줄은 이 쪽에 있고 문단 기준 자리차지 그림이나 도형은 다음 쪽으로 넘어갔는가.
fn sends_object_on(
    column: &crate::renderer::pagination::ColumnContent,
    para: usize,
    paragraph: &Paragraph,
) -> bool {
    paragraph
        .controls
        .iter()
        .enumerate()
        .any(|(index, control)| {
            let common = match control {
                Control::Picture(picture) => &picture.common,
                Control::Shape(shape) => shape.common(),
                _ => return false,
            };
            crate::renderer::float_placement::is_para_topbottom_float(common)
                && !column.items.iter().any(|item| {
                    matches!(item, PageItem::Shape { para_index, control_index, .. }
                        if (*para_index, *control_index) == (para, index))
                })
        })
}

/// 한 단짜리 쪽의 첫 항목이 문단 첫 줄에서 시작하면 그 문단.
fn page_start_paragraph(page: &PageContent, paragraphs: &[Paragraph]) -> Option<usize> {
    let [column] = page.column_contents.as_slice() else {
        return None;
    };
    // 앞 쪽에 글줄이 남은 문단의 띄운 도형은 쪽의 첫 글줄이 아니다.
    let first = column.items.iter().find(|item| {
        !matches!(item, PageItem::Shape { .. }) || inline_object_row(item, paragraphs).is_some()
    })?;
    match first {
        PageItem::Shape { .. } => inline_object_row(first, paragraphs)
            .filter(|&(_, row)| row == 0)
            .map(|(para, _)| para),
        PageItem::FullParagraph { para_index } | PageItem::Table { para_index, .. } => {
            Some(*para_index)
        }
        PageItem::PartialParagraph {
            para_index,
            start_line: 0,
            ..
        } => Some(*para_index),
        _ => None,
    }
}

/// 쪽이 앞 쪽 문단에서 넘어온 자리 차지 그림으로 시작하는가. 쪽의 첫 글줄은 그 그림 아래에 온다.
fn opens_with_carried_band(page: &PageContent, paragraphs: &[Paragraph]) -> bool {
    page.column_contents
        .iter()
        .flat_map(|column| &column.items)
        .map_while(|item| match *item {
            PageItem::Shape {
                para_index,
                control_index,
                ..
            } => Some((para_index, control_index)),
            _ => None,
        })
        .any(|(para, control)| {
            let common = match paragraphs
                .get(para)
                .and_then(|para| para.controls.get(control))
            {
                Some(Control::Picture(picture)) => &picture.common,
                Some(Control::Shape(shape)) => shape.common(),
                _ => return false,
            };
            !common.treat_as_char && common.text_wrap == TextWrap::TopAndBottom
        })
}

/// 쪽이 앞 쪽에서 넘어온 그림 하나로 시작하면 그 그림의 아래끝(HWPUNIT, 쪽 위 기준).
///
/// 한글은 넘어온 그림을 본문 맨 위에 두고, 첫 글줄을 문단 위 간격 없이 그림 바로 아래에 적는다.
fn carried_picture_bottom(page: &PageContent, paragraphs: &[Paragraph]) -> Option<i32> {
    let [column] = page.column_contents.as_slice() else {
        return None;
    };
    let [PageItem::Shape {
        para_index,
        control_index,
        ..
    }, next, ..] = column.items.as_slice()
    else {
        return None;
    };
    if matches!(next, PageItem::Shape { .. }) {
        return None;
    }
    let Control::Picture(picture) = paragraphs.get(*para_index)?.controls.get(*control_index)?
    else {
        return None;
    };
    picture_flow_height(picture)
}

/// 문단 기준 자리차지 그림이 흐름에서 차지하는 높이(바깥 여백 포함). 캡션이 달린 그림은 캡션 높이를
/// 따로 재야 하므로 뺀다.
fn picture_flow_height(picture: &crate::model::image::Picture) -> Option<i32> {
    (crate::renderer::float_placement::is_para_topbottom_float(&picture.common)
        && picture.caption.is_none())
    .then(|| {
        (picture.common.height as i32)
            .saturating_add(i32::from(picture.common.margin.top))
            .saturating_add(i32::from(picture.common.margin.bottom))
    })
}

/// 쪽 첫 줄이 앞 쪽에서 넘어온 그림 바로 아래에 적혀 있는데 그 그림이 이제 이 쪽에 없으면 그 저장 위치.
fn stored_below_departed_picture(
    page: &PageContent,
    paragraphs: &[Paragraph],
    para_idx: usize,
) -> Option<i32> {
    /// 넘어온 그림의 문단과 그 아래 첫 줄 사이에 놓일 수 있는 문단 수.
    const REACH: usize = 8;
    let line = paragraphs.get(para_idx)?.line_segs.first()?.vertical_pos;
    (para_idx.saturating_sub(REACH)..para_idx)
        .filter(|&host| !holds_paragraph(page, host))
        .flat_map(|host| &paragraphs[host].controls)
        .any(|control| {
            matches!(control, Control::Picture(picture)
                if picture_flow_height(picture)
                    .is_some_and(|height| i64::from(height - line).abs() <= ROUNDING_HU))
        })
        .then_some(line)
}

/// 문단의 세로 오프셋을 떼고 쪽 위에 놓은 표는 표만 이월된 것이다.
/// 그 표의 문단 줄을 쪽 위로 옮겨 적으면 재열기 때 오프셋이 다시 붙는다.
fn page_opens_with_detached_table(page: &PageContent, paragraphs: &[Paragraph], dpi: f64) -> bool {
    let [column] = page.column_contents.as_slice() else {
        return false;
    };
    let Some(PageItem::Table {
        para_index,
        control_index,
        ..
    }) = column.items.first()
    else {
        return false;
    };
    let Some(para) = paragraphs.get(*para_index) else {
        return false;
    };
    let Some(Control::Table(table)) = para.controls.get(*control_index) else {
        return false;
    };
    let offset = table.common.vertical_offset as i32;
    offset > 0
        && para.text.is_empty()
        && crate::renderer::float_placement::is_para_topbottom_float(&table.common)
        && column
            .paragraph_float_placements
            .get(&(*para_index, *control_index))
            .is_some_and(|placed| placed.table_top < hwpunit_to_px(offset, dpi))
}

/// 다음 문단의 첫 줄이 이 문단보다 위에 적혀 있는가. 표만 다음 쪽으로 넘어간 자리가 그렇게 적힌다.
fn next_rewinds(paragraphs: &[Paragraph], para_idx: usize) -> bool {
    let first = |index: usize| Some(paragraphs.get(index)?.line_segs.first()?.vertical_pos);
    first(para_idx)
        .zip(first(para_idx + 1))
        .is_some_and(|(line, next)| next < line)
}

/// 쪽에 그 문단의 글이나 개체가 놓였는가.
fn holds_paragraph(page: &PageContent, para_idx: usize) -> bool {
    page.column_contents
        .iter()
        .flat_map(|column| &column.items)
        .any(|item| item.para_index() == para_idx)
}

/// `para_idx`의 저장 위치를 쪽 위로 고쳐 적으면 다시 열 때 쪽 경계로 읽히는가. 앞 줄이 5000HU 아래에서
/// 끝나야 되돌아간 자리를 쪽 경계로 읽는다. 표 높이를 세지 않는 파일에서는 앞 줄이 그보다 위에 있어, 고쳐
/// 적은 글이 앞 쪽 끝에 놓인다.
fn reads_as_page_start(paragraphs: &[Paragraph], para_idx: usize) -> bool {
    para_idx
        .checked_sub(1)
        .and_then(|previous| paragraphs.get(previous)?.line_segs.last())
        .is_some_and(|line| line.vertical_pos.saturating_add(line.line_height) > 5000)
}

/// 저장 줄이 앞 문단 흐름에 이어 있으면 (첫 줄 vpos, 앞 문단 끝).
fn continues_previous(paragraphs: &[Paragraph], para_idx: usize) -> Option<(i32, i32)> {
    let first = paragraphs.get(para_idx)?.line_segs.first()?;
    let previous_end = paragraph_flow_end(paragraphs.get(para_idx.checked_sub(1)?)?)?;
    (first.vertical_pos >= previous_end).then_some((first.vertical_pos, previous_end))
}

/// HWPX 저장이 되돌려 쓰는 원본 vpos도 같은 줄만큼 옮긴다.
fn shift_source_positions(para: &mut Paragraph, from: usize, delta: i32) {
    if let Some(positions) = para.source_line_seg_vertical_pos.as_mut() {
        for position in positions.iter_mut().skip(from) {
            *position = position.saturating_add(delta);
        }
    }
}
