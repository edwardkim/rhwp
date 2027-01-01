//! 머리말·꼬리말과 각주·미주 글의 커서·선택·누르기 좌표.
//!
//! 이 글들은 본문 문단이 아니라 그 문단에 든 컨트롤의 문단이다. 주소는 표 칸과 같은
//! 셀 경로로 잇고(셀 0), 좌표는 렌더 트리가 그 글에 붙인 표식으로 찾는다. 커서·선택·줄
//! 이동이 같은 글자 상자 목록을 읽어 서로 어긋나지 않는다.

use super::super::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeInteractionBounds, NativeSelectionRect,
    NativeStory, NativeStoryKind, NativeTextPosition,
};
use super::super::{header_footer_apply_from_u8, header_footer_apply_to_u8, DocumentCore};
use super::cursor_nav::cursor_positions_for_render_run;
use super::cursor_rect::{footnote_area_at, footnote_area_nodes};
use crate::error::HwpError;
use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::pagination::{FootnoteSource, TableFootnotePathEntry};
use crate::renderer::render_tree::{RenderNode, RenderNodeType, TextRunNode};

/// 머리말·꼬리말 문단 표식은 `usize::MAX - 문단`, 각주 문단 표식은 `usize::MAX - 2000 - 문단`이다.
const FOOTNOTE_PARAGRAPH_MARKER: usize = usize::MAX - 2000;

/// 커서가 놓인 글과 그 주소.
pub(in crate::document_core) struct StoryTarget<'a> {
    pub kind: NativeStoryKind,
    section: usize,
    host: usize,
    /// 그 글을 가진 컨트롤까지의 경로. 마지막 항목이 컨트롤이고 문단 번호는 쓰지 않는다.
    path: Vec<(usize, usize, usize)>,
    pub paragraphs: &'a [Paragraph],
    apply_to: Option<u8>,
    endnote: Option<&'a crate::model::footnote::Endnote>,
}

/// 한 글자 상자. 글자 자리는 그 문단의 모델 글자로 센다.
struct StoryRun {
    page: u32,
    paragraph: usize,
    start: usize,
    /// 첫 글자 앞부터 마지막 글자 뒤까지의 쪽 안 x.
    x: Vec<f64>,
    y: f64,
    height: f64,
    baseline: f64,
    font_size: f64,
}

/// 화면에 보이는 한 줄. 글자가 없는 문단도 한 줄이다.
struct StoryLine {
    page: Option<u32>,
    paragraph: usize,
    start: usize,
    end: usize,
    top: f64,
    bottom: f64,
    baseline: f64,
    points: Vec<(usize, f64)>,
}

pub(in crate::document_core) struct StoryCaret {
    pub page: u32,
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

impl StoryRun {
    fn end(&self) -> usize {
        self.start + self.x.len().saturating_sub(1)
    }

    fn x_at(&self, offset: usize) -> f64 {
        self.x[offset.saturating_sub(self.start).min(self.x.len() - 1)]
    }

    fn same_line(&self, line: &StoryLine) -> bool {
        line.page == Some(self.page)
            && line.paragraph == self.paragraph
            && (self.y + self.baseline - line.baseline).abs() < self.font_size.max(1.0) * 0.5
    }

    fn caret(&self, offset: usize) -> StoryCaret {
        StoryCaret {
            page: self.page,
            x: self.x_at(offset),
            y: self.y + self.baseline - self.font_size * 0.8,
            height: self.font_size,
        }
    }
}

impl StoryLine {
    fn nearest(&self, x: f64, last_of_paragraph: bool) -> usize {
        self.points
            .iter()
            // 줄 끝 자리는 다음 줄의 첫 자리이기도 하다. 그 줄에 머물도록 마지막 줄에서만 고른다.
            .filter(|(offset, _)| last_of_paragraph || *offset < self.end)
            .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
            .map_or(self.start, |point| point.0)
    }
}

impl DocumentCore {
    /// 위치가 머리말·꼬리말이나 각주·미주의 글을 가리키면 그 글. 그 안의 표 칸은 표가 맡는다.
    pub(in crate::document_core) fn story_target(
        &self,
        position: &NativeTextPosition,
    ) -> Option<StoryTarget<'_>> {
        let (last, host) = position.cell_path.split_last()?;
        let section = position.section as usize;
        let paragraph = position.paragraph as usize;
        let host_path = legacy_cell_path(host);
        let holder = if host_path.is_empty() {
            self.document
                .sections
                .get(section)?
                .paragraphs
                .get(paragraph)?
        } else {
            self.resolve_paragraph_by_path(section, paragraph, &host_path)
                .ok()?
        };
        let (kind, paragraphs, apply_to, endnote) = match holder
            .controls
            .get(last.control as usize)?
        {
            Control::Header(header) => (
                NativeStoryKind::Header,
                &header.paragraphs,
                Some(header_footer_apply_to_u8(header.apply_to)),
                None,
            ),
            Control::Footer(footer) => (
                NativeStoryKind::Footer,
                &footer.paragraphs,
                Some(header_footer_apply_to_u8(footer.apply_to)),
                None,
            ),
            Control::Footnote(note) => (NativeStoryKind::Footnote, &note.paragraphs, None, None),
            Control::Endnote(note) => (
                NativeStoryKind::Endnote,
                &note.paragraphs,
                None,
                Some(note.as_ref()),
            ),
            _ => return None,
        };
        let mut path = host_path;
        path.push((last.control as usize, last.cell as usize, 0));
        Some(StoryTarget {
            kind,
            section,
            host: paragraph,
            path,
            paragraphs,
            apply_to,
            endnote,
        })
    }

    /// 위치가 머리말·꼬리말이나 주석의 문단이면 참. 그 안의 표 칸은 아니다.
    pub(crate) fn native_is_story_text(&self, position: &NativeTextPosition) -> bool {
        self.story_target(position).is_some()
    }

    /// 커서가 놓인 글의 종류. 머리말 안 표 칸도 머리말이다.
    pub(crate) fn native_story(&self, position: &NativeTextPosition) -> Option<NativeStory> {
        let mut root = position.clone();
        while !root.cell_path.is_empty() {
            if let Some(story) = self.story_target(&root) {
                return Some(NativeStory {
                    kind: story.kind,
                    section: position.section,
                    apply_to: story.apply_to,
                    path_length: root.cell_path.len() as u32,
                });
            }
            root.cell_path.pop();
        }
        None
    }

    /// 주석 번호 뒤 첫 글자 자리. 번호와 그 자리표는 글로 고치지 않는다.
    pub(crate) fn native_story_text_start(&self, position: &NativeTextPosition) -> u32 {
        if position
            .cell_path
            .last()
            .is_none_or(|entry| entry.paragraph != 0)
        {
            return 0;
        }
        self.story_target(position)
            .filter(|story| {
                matches!(
                    story.kind,
                    NativeStoryKind::Footnote | NativeStoryKind::Endnote
                )
            })
            .and_then(|story| story.paragraphs.first())
            .map_or(0, note_text_start)
    }

    /// 그 머리말·꼬리말을 실제로 그린 쪽. 고른 쪽이 그 가운데 하나면 그 쪽이다.
    pub(crate) fn header_footer_page(
        &self,
        section: usize,
        is_header: bool,
        apply_to: u8,
        page: Option<u32>,
    ) -> Option<u32> {
        let shows =
            |page: u32| self.resolve_header_footer_target(page, is_header) == (section, apply_to);
        let pages = self.page_count();
        page.filter(|page| *page < pages && shows(*page))
            .or_else(|| (0..pages).find(|page| shows(*page)))
    }

    /// 경로의 컨트롤이 그 구역·적용 쪽의 첫 정의일 때만 화면 좌표와 이어진다.
    fn story_header_footer_is_shown(&self, story: &StoryTarget<'_>) -> bool {
        let [(control, _, _)] = story.path[..] else {
            return false;
        };
        story.apply_to.is_some_and(|apply_to| {
            self.find_header_footer_control(
                story.section,
                story.kind == NativeStoryKind::Header,
                header_footer_apply_from_u8(apply_to),
            ) == Some((story.host, control))
        })
    }

    /// 그 각주를 그린 (쪽, 쪽 안 각주 번호). 긴 각주는 여러 쪽에 이어진다.
    fn story_footnote_places(&self, story: &StoryTarget<'_>) -> Vec<(u32, usize)> {
        let base = self.global_page_base_for_section(story.section);
        self.pagination
            .get(story.section)
            .into_iter()
            .flat_map(|pages| pages.pages.iter().enumerate())
            .flat_map(|(index, page)| {
                page.footnotes
                    .iter()
                    .enumerate()
                    .map(move |(note, footnote)| (base + index as u32, note, &footnote.source))
            })
            .filter(|(_, _, source)| {
                let (host, path) = footnote_source_path(source);
                host == story.host && path == story.path
            })
            .map(|(page, note, _)| (page, note))
            .collect()
    }

    /// 그 미주 문단을 그린 구역, 그 구역에서 쓰는 문단 번호와 쪽들.
    fn story_endnote_place(
        &self,
        story: &StoryTarget<'_>,
        paragraph: usize,
    ) -> Option<(usize, usize, Vec<u32>)> {
        let (top, cell_path) = endnote_owner_path(&story.path)?;
        let (first, _, virtual_paragraph, section) = self.find_endnote_edit_target_in(
            story.section,
            story.host,
            top,
            &cell_path,
            paragraph,
        )?;
        let base = self.global_page_base_for_section(section);
        let pages = self
            .pagination
            .get(section)?
            .pages
            .iter()
            .enumerate()
            .skip((first - base) as usize)
            .take_while(|(_, page)| {
                page.column_contents
                    .iter()
                    .flat_map(|column| column.items.iter())
                    .any(|item| item.para_index() == virtual_paragraph)
            })
            .map(|(index, _)| base + index as u32)
            .collect();
        Some((section, virtual_paragraph, pages))
    }

    /// 문단 범위의 글자 상자를 읽는 순서로 모은다.
    fn story_runs(
        &self,
        story: &StoryTarget<'_>,
        paragraphs: std::ops::RangeInclusive<usize>,
        page: Option<u32>,
    ) -> Result<Vec<StoryRun>, HwpError> {
        let mut runs = Vec::new();
        match story.kind {
            NativeStoryKind::Header | NativeStoryKind::Footer => {
                let is_header = story.kind == NativeStoryKind::Header;
                let apply_to = story.apply_to.unwrap_or(0);
                let Some(page) = self
                    .story_header_footer_is_shown(story)
                    .then(|| self.header_footer_page(story.section, is_header, apply_to, page))
                    .flatten()
                else {
                    return Ok(runs);
                };
                let tree = self.shared_page_tree_cached(page)?;
                for node in &tree.root.children {
                    let shown = match node.node_type {
                        RenderNodeType::Header => is_header,
                        RenderNodeType::Footer => !is_header,
                        _ => false,
                    };
                    if shown {
                        collect_runs(node, page, &mut runs, &|run| {
                            let paragraph = usize::MAX - run.para_index?;
                            (run.cell_context.is_none() && paragraphs.contains(&paragraph))
                                .then_some(paragraph)
                        });
                    }
                }
            }
            NativeStoryKind::Footnote => {
                for (page, note) in self.story_footnote_places(story) {
                    let tree = self.shared_page_tree_cached(page)?;
                    for area in footnote_area_nodes(&tree.root) {
                        collect_runs(area, page, &mut runs, &|run| {
                            let paragraph =
                                FOOTNOTE_PARAGRAPH_MARKER.checked_sub(run.para_index?)?;
                            (run.section_index == Some(note) && paragraphs.contains(&paragraph))
                                .then_some(paragraph)
                        });
                    }
                }
            }
            NativeStoryKind::Endnote => {
                for paragraph in paragraphs {
                    let Some((section, virtual_paragraph, pages)) =
                        self.story_endnote_place(story, paragraph)
                    else {
                        continue;
                    };
                    let first = runs.len();
                    for page in pages {
                        let tree = self.shared_page_tree_cached(page)?;
                        collect_runs(&tree.root, page, &mut runs, &|run| {
                            (run.section_index == Some(section)
                                && run.para_index == Some(virtual_paragraph))
                            .then_some(paragraph)
                        });
                    }
                    if paragraph == 0 {
                        // 미주 첫 문단은 번호를 앞에 붙여 그린다. 번호 글자를 빼고 원래 글자로 센다.
                        let (number, leading) = story.endnote.map_or((0, 0), |note| {
                            crate::renderer::typeset::endnote_first_para_prefix(note)
                        });
                        let tail = runs.split_off(first);
                        runs.extend(
                            tail.into_iter()
                                .filter_map(|run| run.without_prefix(number, leading)),
                        );
                    }
                }
            }
        }
        // 렌더 트리는 단·줄 순서로 그린다. 같은 문단은 글자 순서로 읽는다.
        runs.sort_by(|a, b| {
            (a.paragraph, a.start, a.page)
                .cmp(&(b.paragraph, b.start, b.page))
                .then(a.y.total_cmp(&b.y))
        });
        Ok(runs)
    }

    fn story_lines(
        story: &StoryTarget<'_>,
        paragraphs: std::ops::RangeInclusive<usize>,
        runs: &[StoryRun],
    ) -> Vec<StoryLine> {
        let mut lines: Vec<StoryLine> = Vec::new();
        for paragraph in paragraphs {
            let first = lines.len();
            for run in runs.iter().filter(|run| run.paragraph == paragraph) {
                let points = run
                    .x
                    .iter()
                    .enumerate()
                    .map(|(index, x)| (run.start + index, *x));
                match lines[first..].last_mut().filter(|line| run.same_line(line)) {
                    Some(line) => {
                        line.end = line.end.max(run.end());
                        line.top = line.top.min(run.y);
                        line.bottom = line.bottom.max(run.y + run.height);
                        line.points.extend(points);
                    }
                    None => lines.push(StoryLine {
                        page: Some(run.page),
                        paragraph,
                        start: run.start,
                        end: run.end(),
                        top: run.y,
                        bottom: run.y + run.height,
                        baseline: run.y + run.baseline,
                        points: points.collect(),
                    }),
                }
            }
            if lines.len() == first {
                let end = story
                    .paragraphs
                    .get(paragraph)
                    .map_or(0, |paragraph| paragraph.text.chars().count());
                lines.push(StoryLine {
                    page: None,
                    paragraph,
                    start: 0,
                    end,
                    top: 0.0,
                    bottom: 0.0,
                    baseline: 0.0,
                    points: Vec::new(),
                });
            }
        }
        lines
    }

    /// 그 글을 그린 쪽의 커서 자리. 화면에 없으면 `None`이다.
    pub(in crate::document_core) fn story_caret(
        &self,
        story: &StoryTarget<'_>,
        position: &NativeTextPosition,
        page: Option<u32>,
    ) -> Result<Option<StoryCaret>, HwpError> {
        let paragraph = position.leaf_paragraph() as usize;
        let offset = position.scalar_offset as usize;
        let runs = self.story_runs(story, paragraph..=paragraph, page)?;
        let mut best: Option<&StoryRun> = None;
        for run in runs
            .iter()
            .filter(|run| (run.start..=run.end()).contains(&offset))
        {
            // 줄이 넘어가는 자리는 다음 줄 앞이고, 글자처럼 든 개체 앞뒤는 지난 개체 수로 고른다.
            let replaces = best.is_none_or(|previous| {
                run.start == offset
                    && previous.end() == offset
                    && (position.inline_affinity > 0
                        || (run.y + run.baseline - previous.y - previous.baseline).abs()
                            >= run.font_size.max(1.0) * 0.5
                        || run.page != previous.page)
            });
            if replaces {
                best = Some(run);
            }
        }
        if let Some(run) = best.or_else(|| {
            runs.iter()
                .rev()
                .find(|run| run.start <= offset)
                .or_else(|| runs.first())
        }) {
            return Ok(Some(run.caret(offset)));
        }
        self.empty_story_caret(story, paragraph, offset, page)
    }

    /// 글자가 없는 문단은 그 줄이나 주석 번호 뒤에 커서를 둔다.
    fn empty_story_caret(
        &self,
        story: &StoryTarget<'_>,
        paragraph: usize,
        offset: usize,
        page: Option<u32>,
    ) -> Result<Option<StoryCaret>, HwpError> {
        let json = match story.kind {
            NativeStoryKind::Header | NativeStoryKind::Footer => {
                let is_header = story.kind == NativeStoryKind::Header;
                let apply_to = story.apply_to.unwrap_or(0);
                let Some(page) = self
                    .story_header_footer_is_shown(story)
                    .then(|| self.header_footer_page(story.section, is_header, apply_to, page))
                    .flatten()
                else {
                    return Ok(None);
                };
                self.get_cursor_rect_in_header_footer_native(
                    story.section,
                    is_header,
                    apply_to,
                    paragraph,
                    offset,
                    i32::try_from(page).unwrap_or(-1),
                )?
            }
            NativeStoryKind::Footnote => {
                // 앞 문단이 있는 쪽 가운데 마지막이 빈 문단을 그린 쪽이다.
                let Some((page, note)) = self.story_footnote_places(story).into_iter().next_back()
                else {
                    return Ok(None);
                };
                self.get_cursor_rect_in_footnote_native(page, note, paragraph, offset)?
            }
            NativeStoryKind::Endnote => {
                let Some((section, virtual_paragraph, pages)) =
                    self.story_endnote_place(story, paragraph)
                else {
                    return Ok(None);
                };
                for page in pages {
                    let tree = self.shared_page_tree_cached(page)?;
                    if let Some(caret) =
                        empty_line_caret(&tree.root, page, section, virtual_paragraph)
                    {
                        return Ok(Some(caret));
                    }
                }
                return Ok(None);
            }
        };
        let value = |key: &str| super::super::helpers::json_f64(&json, key);
        Ok((|| {
            Some(StoryCaret {
                page: value("pageIndex")? as u32,
                x: value("x")?,
                y: value("y")?,
                height: value("height")?,
            })
        })())
    }

    /// 같은 글 안의 선택을 줄마다 한 사각형으로 만든다.
    pub(in crate::document_core) fn story_selection_rects(
        &self,
        story: &StoryTarget<'_>,
        start: &NativeTextPosition,
        end: &NativeTextPosition,
        page: Option<u32>,
    ) -> Result<Vec<NativeSelectionRect>, HwpError> {
        let first = start.leaf_paragraph() as usize;
        let last = end.leaf_paragraph() as usize;
        let runs = self.story_runs(story, first..=last, page)?;
        let mut rects = Vec::new();
        for line in Self::story_lines(story, first..=last, &runs) {
            let Some(page) = line.page else {
                continue;
            };
            let from = if line.paragraph == first {
                line.start.max(start.scalar_offset as usize)
            } else {
                line.start
            };
            let to = if line.paragraph == last {
                line.end.min(end.scalar_offset as usize)
            } else {
                line.end
            };
            if from >= to {
                continue;
            }
            let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
            for (_, x) in line
                .points
                .iter()
                .filter(|(offset, _)| (from..=to).contains(offset))
            {
                left = left.min(*x);
                right = right.max(*x);
            }
            if left.is_finite() {
                rects.push(NativeSelectionRect {
                    page,
                    bounds: NativeInteractionBounds {
                        x: left,
                        y: line.top,
                        width: (right - left).max(1.0),
                        height: line.bottom - line.top,
                    },
                });
            }
        }
        rects.sort_by(|a, b| {
            a.page
                .cmp(&b.page)
                .then(a.bounds.y.total_cmp(&b.bounds.y))
                .then(a.bounds.x.total_cmp(&b.bounds.x))
        });
        Ok(rects)
    }

    /// 보이는 줄로 한 줄 위아래로 옮긴다. 그 글의 처음과 끝에서는 제자리다.
    pub(in crate::document_core) fn story_vertical_target(
        &self,
        story: &StoryTarget<'_>,
        position: &NativeTextPosition,
        down: bool,
        preferred_x: Option<f64>,
        page: Option<u32>,
    ) -> Result<(NativeTextPosition, f64), HwpError> {
        let paragraph = position.leaf_paragraph() as usize;
        let offset = position.scalar_offset as usize;
        let last = story.paragraphs.len().saturating_sub(1);
        let range = paragraph.saturating_sub(1)..=(paragraph + 1).min(last);
        let runs = self.story_runs(story, range.clone(), page)?;
        let lines = Self::story_lines(story, range, &runs);
        let current = lines
            .iter()
            .rposition(|line| line.paragraph == paragraph && line.start <= offset)
            .or_else(|| lines.iter().position(|line| line.paragraph == paragraph))
            .unwrap_or(0);
        let x = match preferred_x {
            Some(x) => x,
            None => self
                .story_caret(story, position, page)?
                .map_or(0.0, |caret| caret.x)
                .max(0.0),
        };
        let target = if down {
            Some(current + 1).filter(|index| *index < lines.len())
        } else {
            current.checked_sub(1)
        };
        let mut moved = position.clone();
        if let Some(index) = target {
            let line = &lines[index];
            let last_of_paragraph = lines
                .get(index + 1)
                .is_none_or(|next| next.paragraph != line.paragraph);
            moved.set_leaf_paragraph(line.paragraph as u32);
            moved.scalar_offset =
                self.clamp_story_offset(story, line.paragraph, line.nearest(x, last_of_paragraph));
        }
        Ok((moved, x))
    }

    fn clamp_story_offset(&self, story: &StoryTarget<'_>, paragraph: usize, offset: usize) -> u32 {
        let Some(leaf) = story.paragraphs.get(paragraph) else {
            return 0;
        };
        let start = if paragraph == 0
            && matches!(
                story.kind,
                NativeStoryKind::Footnote | NativeStoryKind::Endnote
            ) {
            note_text_start(leaf)
        } else {
            0
        };
        (offset.min(leaf.text.chars().count()) as u32).max(start)
    }

    /// 누른 자리의 머리말·꼬리말 글. 그 영역이 아니거나 정의가 없으면 `None`이다.
    pub(in crate::document_core) fn header_footer_hit(
        &self,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<Option<(NativeTextPosition, Option<usize>)>, HwpError> {
        let area = decode(&self.hit_test_header_footer_native(page, x, y)?)?;
        if !area["hit"].as_bool().unwrap_or(false) {
            return Ok(None);
        }
        let is_header = area["isHeader"].as_bool().unwrap_or(true);
        let index = |key: &str| area[key].as_u64().map(|value| value as usize);
        let (Some(section), Some(apply_to)) = (index("sectionIndex"), index("applyTo")) else {
            return Ok(None);
        };
        self.header_footer_hit_in(page, section, is_header, apply_to as u8, x, y)
    }

    /// 고른 머리말·꼬리말에서 가장 가까운 글자 자리. 표 칸이면 두 번째 값이 그 칸의 논리 자리다.
    pub(in crate::document_core) fn header_footer_hit_in(
        &self,
        page: u32,
        section: usize,
        is_header: bool,
        apply_to: u8,
        x: f64,
        y: f64,
    ) -> Result<Option<(NativeTextPosition, Option<usize>)>, HwpError> {
        let Some((host, control)) = self.find_header_footer_control(
            section,
            is_header,
            header_footer_apply_from_u8(apply_to),
        ) else {
            return Ok(None);
        };
        if self.resolve_header_footer_target(page, is_header) != (section, apply_to) {
            return Ok(None);
        }
        let hit =
            decode(&self.hit_test_in_header_footer_target_native(
                page, section, is_header, apply_to, x, y,
            )?)?;
        if !hit["hit"].as_bool().unwrap_or(false) {
            return Ok(None);
        }
        let number = |value: &serde_json::Value, key: &str| value[key].as_u64().map(|v| v as usize);
        if let Some(path) = hit["cellPath"].as_array().filter(|path| path.len() > 1) {
            let path = path
                .iter()
                .map(|entry| {
                    Some(NativeCellPathEntry {
                        control: number(entry, "controlIndex")? as u32,
                        cell: number(entry, "cellIndex")? as u32,
                        paragraph: number(entry, "cellParaIndex")? as u32,
                    })
                })
                .collect::<Option<Vec<_>>>();
            let Some(cell_path) = path else {
                return Ok(None);
            };
            let position = NativeTextPosition {
                section: section as u32,
                paragraph: number(&hit, "parentParaIndex").unwrap_or(host) as u32,
                scalar_offset: 0,
                cell_path,
                inline_affinity: 0,
            };
            // 그림 캡션처럼 커서를 둘 수 없는 자리는 머리말 글로 되돌린다.
            if self.native_text_paragraph(&position).is_ok() {
                return Ok(Some((position, number(&hit, "charOffset"))));
            }
        }
        let paragraph = number(&hit, "paraIndex").unwrap_or(0);
        let mut position = story_position(section, host, &[], control, paragraph);
        let Some(story) = self.story_target(&position) else {
            return Ok(None);
        };
        let paragraph = paragraph.min(story.paragraphs.len().saturating_sub(1));
        position.set_leaf_paragraph(paragraph as u32);
        position.scalar_offset =
            self.clamp_story_offset(&story, paragraph, number(&hit, "charOffset").unwrap_or(0));
        Ok(Some((position, None)))
    }

    /// 누른 자리의 각주 글. 각주 영역 밖이면 `None`이다.
    pub(in crate::document_core) fn footnote_hit(
        &self,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<Option<NativeTextPosition>, HwpError> {
        if !self.page_has_footnote_footholds_native(page)
            || !decode(&self.hit_test_footnote_native(page, x, y)?)?["hit"]
                .as_bool()
                .unwrap_or(false)
        {
            return Ok(None);
        }
        let tree = self.shared_page_tree_cached(page)?;
        let y = footnote_area_at(&tree.root, x, y).map_or(y, |area| nearest_note_line(area, y));
        let hit = decode(&self.hit_test_in_footnote_native(page, x, y)?)?;
        let index = |key: &str| hit[key].as_u64().map(|value| value as usize);
        let (Some(note), Some(paragraph), Some(offset)) = (
            index("footnoteIndex"),
            index("fnParaIndex"),
            index("charOffset"),
        ) else {
            return Ok(None);
        };
        let base_and_local = self.find_section_for_page(page);
        let Some(source) = self
            .pagination
            .get(base_and_local.0)
            .and_then(|section| section.pages.get(base_and_local.1))
            .and_then(|page| page.footnotes.get(note))
            .map(|note| &note.source)
        else {
            return Ok(None);
        };
        let (host, path) = footnote_source_path(source);
        let Some(((control, _, _), host_path)) = path.split_last() else {
            return Ok(None);
        };
        let mut position = story_position(base_and_local.0, host, host_path, *control, paragraph);
        let Some(story) = self.story_target(&position) else {
            return Ok(None);
        };
        position.scalar_offset = self.clamp_story_offset(&story, paragraph, offset);
        Ok(Some(position))
    }

    /// 본문 히트가 준 가상 문단이 미주면 원래 미주 글의 자리.
    pub(in crate::document_core) fn endnote_hit(
        &self,
        section: usize,
        paragraph: usize,
        offset: usize,
    ) -> Option<NativeTextPosition> {
        let local = paragraph.checked_sub(self.document.sections.get(section)?.paragraphs.len())?;
        let source = self
            .pagination
            .get(section)?
            .endnote_para_sources
            .get(local)?;
        let mut host = Vec::new();
        let mut control = source.control_index;
        for entry in &source.cell_path {
            host.push((control, entry.cell_index, entry.cell_para_index));
            control = entry.control_index;
        }
        let mut position = story_position(
            source.section_index,
            source.para_index,
            &host,
            control,
            source.note_para_index,
        );
        let story = self.story_target(&position)?;
        let offset = if source.note_para_index == 0 {
            let (number, leading) = story.endnote.map_or((0, 0), |note| {
                crate::renderer::typeset::endnote_first_para_prefix(note)
            });
            offset.saturating_sub(number) + leading
        } else {
            offset
        };
        position.scalar_offset = self.clamp_story_offset(&story, source.note_para_index, offset);
        Some(position)
    }

    /// 끌어서 고르는 동안 시작한 글 밖으로 나가도 그 글의 가장 가까운 자리를 준다.
    pub(in crate::document_core) fn story_hit_within(
        &self,
        story: &StoryTarget<'_>,
        template: &NativeTextPosition,
        page: u32,
        x: f64,
        y: f64,
    ) -> Result<Option<NativeTextPosition>, HwpError> {
        let range = 0..=story.paragraphs.len().saturating_sub(1);
        let runs = self.story_runs(story, range.clone(), Some(page))?;
        let lines = Self::story_lines(story, range, &runs);
        let Some((index, line)) = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.page == Some(page))
            .min_by(|(_, a), (_, b)| {
                let distance = |line: &StoryLine| (line.top - y).max(y - line.bottom).max(0.0);
                distance(a).total_cmp(&distance(b))
            })
        else {
            return Ok(None);
        };
        let last_of_paragraph = lines
            .get(index + 1)
            .is_none_or(|next| next.paragraph != line.paragraph);
        let mut position = template.clone();
        position.set_leaf_paragraph(line.paragraph as u32);
        position.scalar_offset =
            self.clamp_story_offset(story, line.paragraph, line.nearest(x, last_of_paragraph));
        Ok(Some(position))
    }
}

impl StoryRun {
    fn without_prefix(mut self, prefix: usize, leading: usize) -> Option<Self> {
        let skip = prefix.saturating_sub(self.start);
        if skip >= self.x.len() || (skip > 0 && skip + 1 == self.x.len()) {
            return None;
        }
        self.x.drain(..skip);
        self.start = self.start + skip - prefix + leading;
        Some(self)
    }
}

fn decode(json: &str) -> Result<serde_json::Value, HwpError> {
    serde_json::from_str(json).map_err(|error| {
        HwpError::RenderError(format!("커서 위치 결과를 읽지 못했습니다: {error}"))
    })
}

fn story_position(
    section: usize,
    host: usize,
    host_path: &[(usize, usize, usize)],
    control: usize,
    paragraph: usize,
) -> NativeTextPosition {
    NativeTextPosition {
        section: section as u32,
        paragraph: host as u32,
        scalar_offset: 0,
        cell_path: host_path
            .iter()
            .chain([&(control, 0, paragraph)])
            .map(|&(control, cell, paragraph)| NativeCellPathEntry {
                control: control as u32,
                cell: cell as u32,
                paragraph: paragraph as u32,
            })
            .collect(),
        inline_affinity: 0,
    }
}

fn collect_runs(
    node: &RenderNode,
    page: u32,
    runs: &mut Vec<StoryRun>,
    paragraph_of: &dyn Fn(&TextRunNode) -> Option<usize>,
) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if let (Some(start), Some(paragraph)) = (run.char_start, paragraph_of(run)) {
            let mut x: Vec<f64> = cursor_positions_for_render_run(run, node.bbox.width)
                .into_iter()
                .map(|offset| node.bbox.x + offset)
                .collect();
            if x.is_empty() {
                x.push(node.bbox.x);
            }
            runs.push(StoryRun {
                page,
                paragraph,
                start,
                x,
                y: node.bbox.y,
                height: node.bbox.height,
                baseline: run.baseline,
                font_size: run.style.font_size,
            });
        }
    }
    for child in &node.children {
        collect_runs(child, page, runs, paragraph_of);
    }
}

fn empty_line_caret(
    node: &RenderNode,
    page: u32,
    section: usize,
    paragraph: usize,
) -> Option<StoryCaret> {
    match &node.node_type {
        // 번호만 그린 첫 문단은 번호 뒤가 글의 시작이다.
        RenderNodeType::TextRun(run)
            if run.section_index == Some(section) && run.para_index == Some(paragraph) =>
        {
            return Some(StoryCaret {
                page,
                x: node.bbox.x + node.bbox.width,
                y: node.bbox.y + run.baseline - run.style.font_size * 0.8,
                height: run.style.font_size,
            });
        }
        RenderNodeType::TextLine(line)
            if line.section_index == Some(section)
                && line.para_index == Some(paragraph)
                && node.children.is_empty() =>
        {
            return Some(StoryCaret {
                page,
                x: node.bbox.x,
                y: node.bbox.y,
                height: node.bbox.height.max(1.0),
            });
        }
        _ => {}
    }
    node.children
        .iter()
        .find_map(|child| empty_line_caret(child, page, section, paragraph))
}

/// 줄 사이 빈 곳을 누르면 가장 가까운 줄의 가운데로 옮긴다. 각주 히트는 글자 상자 밖을 누르면
/// 번호가 있는 첫 줄을 고른다.
fn nearest_note_line(area: &RenderNode, y: f64) -> f64 {
    fn visit(node: &RenderNode, y: f64, best: &mut Option<(f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run
                .para_index
                .is_some_and(|index| index > usize::MAX - 3000)
            {
                let (top, bottom) = (node.bbox.y, node.bbox.y + node.bbox.height);
                let distance = (top - y).max(y - bottom).max(0.0);
                if best.is_none_or(|(nearest, _)| distance < nearest) {
                    *best = Some((distance, (top + bottom) / 2.0));
                }
            }
        }
        for child in &node.children {
            visit(child, y, best);
        }
    }
    let mut best = None;
    visit(area, y, &mut best);
    best.filter(|(distance, _)| *distance > 0.0)
        .map_or(y, |(_, middle)| middle)
}

/// 주석 번호 자동 번호와 그 자리표 뒤의 첫 글자 자리.
fn note_text_start(paragraph: &Paragraph) -> u32 {
    let has_number = paragraph
        .controls
        .iter()
        .zip(paragraph.control_text_positions())
        .any(|(control, position)| {
            position <= 1
                && matches!(control, Control::AutoNumber(number)
                if matches!(
                    number.number_type,
                    crate::model::control::AutoNumberType::Footnote
                        | crate::model::control::AutoNumberType::Endnote
                ))
        });
    if !has_number {
        return 0;
    }
    paragraph
        .text
        .chars()
        .take(2)
        .take_while(|ch| *ch == ' ')
        .count() as u32
}

/// 쪽 배정이 적은 각주 출처를 셀 경로로 바꾼다. 마지막 항목이 각주 컨트롤이다.
fn footnote_source_path(source: &FootnoteSource) -> (usize, Vec<(usize, usize, usize)>) {
    match source {
        FootnoteSource::Body {
            para_index,
            control_index,
        } => (*para_index, vec![(*control_index, 0, 0)]),
        FootnoteSource::TableCell {
            para_index,
            table_control_index,
            cell_index,
            cell_para_index,
            cell_control_index,
        } => (
            *para_index,
            vec![
                (*table_control_index, *cell_index, *cell_para_index),
                (*cell_control_index, 0, 0),
            ],
        ),
        FootnoteSource::NestedTableCell {
            para_index,
            table_control_index,
            cell_path,
        } => {
            let mut control = *table_control_index;
            let mut path = Vec::with_capacity(cell_path.len() + 1);
            for entry in cell_path {
                path.push((control, entry.cell_index, entry.cell_para_index));
                control = entry.control_index;
            }
            path.push((control, 0, 0));
            (*para_index, path)
        }
        FootnoteSource::ShapeTextBox {
            para_index,
            shape_control_index,
            textbox_index,
            tb_para_index,
            tb_control_index,
        } => (
            *para_index,
            vec![
                (*shape_control_index, *textbox_index, *tb_para_index),
                (*tb_control_index, 0, 0),
            ],
        ),
    }
}

/// 셀 경로를 미주 소유 경로(가장 바깥 컨트롤과 그 아래 셀들)로 바꾼다.
fn endnote_owner_path(
    path: &[(usize, usize, usize)],
) -> Option<(usize, Vec<TableFootnotePathEntry>)> {
    let top = path.first()?.0;
    let entries = path
        .windows(2)
        .map(|pair| TableFootnotePathEntry {
            cell_index: pair[0].1,
            cell_para_index: pair[0].2,
            control_index: pair[1].0,
        })
        .collect();
    Some((top, entries))
}
