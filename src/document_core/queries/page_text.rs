//! 접근성 어댑터가 읽는 **쪽별 본문 텍스트 범위**.
//!
//! 한 쪽의 렌더 트리가 실제로 배치한 문단·표 셀 문단을 구조 순서로 돌려준다. 여러 쪽에
//! 걸친 문단은 각 쪽이 소유한 반열린 구간 `[start, end)`만 담으므로 연속한 쪽을 이어
//! 붙이면 원문이 정확히 한 번 나온다. Native 접근성 스냅샷은 이 범위를 사용한다.
//!
//! 렌더 트리의 `char_start`는 인라인 개체를 한 칸으로 세는 **편집(논리) 오프셋**이다. 공개
//! 범위는 `Paragraph::text`의 유니코드 스칼라 오프셋이며, 두 좌표는 `inline_offsets`로
//! 대응시킨다.

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
mod pdf_tags;
mod regions;

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
pub(crate) use pdf_tags::PdfStructureBuilder;
pub(crate) use regions::{author_description, author_text};
pub use regions::{
    PageTextAnchor, PageTextRegion, PageTextRegionItem, PageTextRegionItemKind, PageTextRegionKind,
    PageTextStructure, MAX_PAGE_TEXT_REGIONS,
};

use std::cell::OnceCell;
use std::collections::HashMap;

use serde::Serialize;

use crate::document_core::helpers::{
    find_control_text_positions, logical_to_text_offset, step_paragraphs,
};
use crate::document_core::native_interaction::{
    NativeCellPathEntry, NativeInteractionBounds, NativeTextPosition, NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::document_core::{DocumentCore, TABLE_CAPTION_CELL_SENTINEL};
use crate::error::HwpError;
use crate::model::{control::Control, paragraph::Paragraph};
use crate::renderer::layout::CellContext;
use crate::renderer::render_tree::{
    BoundingBox, FieldMarkerType, NodeId, PageRenderTree, RenderNode, RenderNodeType, TextRunNode,
};

use regions::Regions;

/// 한 쪽에서 방문하는 렌더 노드 상한.
pub const MAX_PAGE_TEXT_WORK_ITEMS: usize = 10_000;
pub const MAX_PAGE_TEXT_NODES: usize = 1_000;
pub const MAX_PAGE_TEXT_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PageTextLimitation {
    NodeLimit,
    TextLimit,
    DepthLimit,
    TraversalLimit,
    GeometryLimit,
    GeometryUnavailable,
    SelectionGeometryUnsupported,
    InlineObjects,
    HeadersFooters,
    Notes,
    ShapesAndTextBoxes,
    Captions,
    MasterPages,
    OtherControlSemantics,
}

impl PageTextLimitation {
    /// 문서에 표현할 수 없는 내용이 아니라 요청 한도 때문에 생긴 생략인지.
    pub fn is_budget(self) -> bool {
        matches!(
            self,
            Self::NodeLimit
                | Self::TextLimit
                | Self::DepthLimit
                | Self::TraversalLimit
                | Self::GeometryLimit
        )
    }
}

/// Zero-based cell origin and spans in the immediate containing table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextCellLayout {
    pub row: u16,
    pub column: u16,
    pub row_span: u16,
    pub column_span: u16,
    pub row_count: u16,
    pub column_count: u16,
}

/// 문단 전체를 기준으로 본 쪽 조각의 위치.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextFragment {
    /// 문단 전체의 스칼라 수.
    pub paragraph_length: u32,
    pub continued_from_previous_page: bool,
    pub continues_on_next_page: bool,
    /// 앞쪽에 이미 나온 표 제목행을 이 쪽에 다시 그린 셀.
    pub repeated_header: bool,
    /// 편집 오프셋에서 한 칸을 차지하는 인라인 개체들의 스칼라 위치(오름차순, 중복 가능).
    pub inline_offsets: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextNode {
    /// 문서 안의 문단 주소. 같은 문단은 모든 쪽에서 같은 값을 갖는다.
    pub key: String,
    pub start: NativeTextPosition,
    pub end: NativeTextPosition,
    pub text: String,
    /// 이 쪽이 소유한 범위를 요청 한도 안에서 모두 담았는지.
    pub text_complete: bool,
    pub page_bounds: Vec<NativeInteractionBounds>,
    /// 주소의 `cell_path`와 같은 순서로, 바깥 표부터 각 단계의 셀 위치.
    pub cell_layouts: Vec<PageTextCellLayout>,
    pub fragment: PageTextFragment,
    /// 개요·목록 의미. `semantics`를 요청하지 않았으면 비어 있다.
    #[serde(flatten)]
    pub structure: PageTextStructure,
}

#[derive(Debug, Clone, Copy)]
pub struct PageTextLimits {
    pub max_nodes: usize,
    pub max_text_bytes: usize,
    pub max_depth: usize,
    /// 앞선 응답의 `next_node_offset`. 0은 쪽의 처음이다.
    pub node_offset: usize,
    /// 개요·목록 의미와, 본문 노드에 담기지 않는 머리말·각주·글상자·캡션·그림·수식까지 읽는다.
    pub semantics: bool,
}

impl Default for PageTextLimits {
    fn default() -> Self {
        Self {
            max_nodes: MAX_PAGE_TEXT_NODES,
            max_text_bytes: MAX_PAGE_TEXT_BYTES,
            max_depth: NATIVE_CELL_PATH_MAX_DEPTH,
            node_offset: 0,
            semantics: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageText {
    pub page: u32,
    pub nodes: Vec<PageTextNode>,
    pub complete: bool,
    pub truncated: bool,
    pub limitations: Vec<PageTextLimitation>,
    /// 노드·텍스트 한도 뒤에 남은 문단이 있으면 다음 요청의 `node_offset`.
    pub next_node_offset: Option<usize>,
    /// `semantics`를 요청한 쪽의 처음 응답에만 읽는 순서로 담는다.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<PageTextRegion>,
}

impl PageText {
    fn note(&mut self, limitation: PageTextLimitation) {
        self.complete = false;
        self.truncated |= limitation.is_budget();
        if !self.limitations.contains(&limitation) {
            self.limitations.push(limitation);
        }
    }
}

impl DocumentCore {
    /// 한 쪽이 소유한 본문·표 셀 텍스트를 구조 순서로 조회한다. 문서를 바꾸지 않는다.
    pub fn page_text_ranges(
        &self,
        page: u32,
        limits: &PageTextLimits,
    ) -> Result<PageText, HwpError> {
        let mut current =
            self.page_paragraphs(page, limits.semantics.then_some(limits.max_depth))?;
        // 이웃 쪽은 문단이 쪽 경계를 넘을 가능성이 있을 때만 조판·수집한다.
        let previous = Neighbor::new(self, page.checked_sub(1));
        let next = Neighbor::new(self, (page + 1 < self.page_count()).then_some(page + 1));

        let mut result = PageText {
            page,
            nodes: Vec::new(),
            complete: true,
            truncated: false,
            limitations: Vec::new(),
            next_node_offset: None,
            regions: Vec::new(),
        };
        let mut remaining = limits.max_text_bytes;
        let mut index = 0;
        // 실제로 전달하는 문단의 수집 순번. 영역의 순번을 여기에 맞춘다.
        let mut kept = Vec::new();
        let mut visited = 0;
        for (at, item) in current.items.iter().enumerate() {
            visited = at + 1;
            if item.position.cell_path.len() > limits.max_depth {
                result.note(PageTextLimitation::DepthLimit);
                continue;
            }
            let Some(resolved) = resolve(self, &item.position) else {
                result.note(PageTextLimitation::OtherControlSemantics);
                continue;
            };
            let Some(range) = owned_range(item, &resolved, &previous, &next)? else {
                continue;
            };
            kept.push(at);
            if index < limits.node_offset {
                index += 1;
                continue;
            }
            if result.nodes.len() == limits.max_nodes {
                result.note(PageTextLimitation::NodeLimit);
                result.next_node_offset = Some(index);
                break;
            }
            let text = scalar_slice(&resolved.paragraph.text, range.start, range.end);
            if text.len() > remaining && !result.nodes.is_empty() {
                // 문단 중간에서 끊지 않아야 이어받은 응답과 겹치거나 빠지지 않는다.
                result.note(PageTextLimitation::TextLimit);
                result.next_node_offset = Some(index);
                break;
            }
            let mut byte_end = text.len().min(remaining);
            while !text.is_char_boundary(byte_end) {
                byte_end -= 1;
            }
            let text_complete = byte_end == text.len();
            let text = text[..byte_end].to_owned();
            remaining -= text.len();
            let mut start = item.position.clone();
            start.scalar_offset = range.start as u32;
            let mut end = start.clone();
            end.scalar_offset += text.chars().count() as u32;
            result.nodes.push(PageTextNode {
                key: address_key(&item.position),
                start,
                end,
                text,
                text_complete,
                page_bounds: item.bounds.clone(),
                cell_layouts: resolved.cell_layouts,
                fragment: PageTextFragment {
                    paragraph_length: resolved.length as u32,
                    continued_from_previous_page: range.continued,
                    continues_on_next_page: range.continues,
                    repeated_header: range.repeated_header,
                    inline_offsets: inline_offsets(resolved.paragraph),
                },
                structure: if limits.semantics {
                    let marker = current.markers.get(&address_key(&item.position)).cloned();
                    PageTextStructure::new(self, resolved.paragraph, marker)
                } else {
                    PageTextStructure::default()
                },
            });
            index += 1;
            if !text_complete {
                // 한 문단이 한도보다 길면 잘라서 알리고, 그 뒤 문단은 이어 읽게 한다.
                result.note(PageTextLimitation::TextLimit);
                result.next_node_offset = Some(index);
                break;
            }
        }
        for limitation in &current.omitted {
            result.note(*limitation);
        }
        if limits.node_offset == 0 {
            result.regions = std::mem::take(&mut current.regions);
            if !result.regions.is_empty() {
                // 한도에서 멈췄으면 다음 응답이 전달할 문단까지 센다.
                for (at, item) in current.items.iter().enumerate().skip(visited) {
                    if item.position.cell_path.len() > limits.max_depth {
                        continue;
                    }
                    let Some(resolved) = resolve(self, &item.position) else {
                        continue;
                    };
                    if owned_range(item, &resolved, &previous, &next)?.is_some() {
                        kept.push(at);
                    }
                }
            }
            for region in &mut result.regions {
                region.node_index = kept.partition_point(|at| *at < region.node_index);
            }
        }
        if current.limited {
            result.note(PageTextLimitation::TraversalLimit);
        }
        Ok(result)
    }

    /// 편집 오프셋과 스칼라 위치가 일치하도록 인라인 개체를 U+FFFC로 나타낸 문단 글.
    pub fn caret_paragraph_text(
        &self,
        section: usize,
        paragraph: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<String, HwpError> {
        let paragraph = if path.is_empty() {
            self.document()
                .sections
                .get(section)
                .and_then(|section| section.paragraphs.get(paragraph))
                .ok_or_else(|| {
                    HwpError::RenderError(format!("문단 {section}:{paragraph} 범위 초과"))
                })?
        } else {
            self.resolve_paragraph_by_path(section, paragraph, path)?
        };
        let mut inline = inline_offsets(paragraph).into_iter().peekable();
        let mut text = String::with_capacity(paragraph.text.len());
        for (index, character) in paragraph.text.chars().enumerate() {
            while inline.next_if(|at| *at as usize <= index).is_some() {
                text.push('\u{FFFC}');
            }
            text.push(character);
        }
        text.extend(inline.map(|_| '\u{FFFC}'));
        Ok(text)
    }

    fn page_paragraphs(
        &self,
        page: u32,
        semantics: Option<usize>,
    ) -> Result<PageParagraphs, HwpError> {
        self.with_page_tree_cached(page, |tree| {
            Ok(PageParagraphs::collect(self, tree, semantics, Some(page)))
        })
    }
}

/// 문단 주소를 문자열로 만든다. revision은 포함하지 않는다.
pub(crate) fn address_key(position: &NativeTextPosition) -> String {
    use std::fmt::Write;
    let mut key = format!("s{}:p{}", position.section, position.paragraph);
    for entry in &position.cell_path {
        let _ = write!(
            key,
            ":t{}:c{}:p{}",
            entry.control, entry.cell, entry.paragraph
        );
    }
    key
}

/// 문단 목록에 보조 기술로 전달하지 못하는 실제 내용이 있는지. 새 문서가 만드는 빈
/// 머리말·꼬리말·바탕쪽은 생략된 내용이 아니다.
pub(crate) fn paragraphs_have_content(paragraphs: &[Paragraph]) -> bool {
    paragraphs.iter().any(|paragraph| {
        !paragraph.text.trim().is_empty()
            || paragraph
                .controls
                .iter()
                .any(|control| !matches!(control, Control::SectionDef(_) | Control::ColumnDef(_)))
    })
}

struct OwnedRange {
    start: usize,
    end: usize,
    continued: bool,
    continues: bool,
    repeated_header: bool,
}

struct Resolved<'a> {
    paragraph: &'a Paragraph,
    length: usize,
    cell_layouts: Vec<PageTextCellLayout>,
    in_repeatable_header: bool,
}

fn resolve<'a>(core: &'a DocumentCore, position: &NativeTextPosition) -> Option<Resolved<'a>> {
    let section = core.document().sections.get(position.section as usize)?;
    let mut paragraph = section.paragraphs.get(position.paragraph as usize)?;
    let mut cell_layouts = Vec::with_capacity(position.cell_path.len());
    let mut in_repeatable_header = false;
    let mut only_tables = true;
    for (depth, entry) in position.cell_path.iter().enumerate() {
        let table = match paragraph.controls.get(entry.control as usize)? {
            Control::Table(table) if entry.cell as usize != TABLE_CAPTION_CELL_SENTINEL => table,
            // 글상자·캡션·머리말·바탕쪽·각주는 표가 아니므로 셀 위치가 없다.
            own => {
                let paragraphs = match own {
                    Control::SectionDef(_) if depth == 0 => {
                        let masters = &section.section_def.master_pages;
                        &masters.get(entry.cell as usize)?.paragraphs[..]
                    }
                    _ => step_paragraphs(own, entry.cell as usize)?,
                };
                paragraph = paragraphs.get(entry.paragraph as usize)?;
                only_tables = false;
                continue;
            }
        };
        let cell = table.cells.get(entry.cell as usize)?;
        paragraph = cell.paragraphs.get(entry.paragraph as usize)?;
        // 제목행 셀 안의 중첩 표도 바깥 제목행과 함께 다시 그려진다.
        in_repeatable_header |= table.repeat_header && (cell.is_header || cell.row == 0);
        if only_tables {
            cell_layouts.push(PageTextCellLayout {
                row: cell.row,
                column: cell.col,
                row_span: cell.row_span,
                column_span: cell.col_span,
                row_count: table.row_count,
                column_count: table.col_count,
            });
        }
    }
    Some(Resolved {
        paragraph,
        length: paragraph.text.chars().count(),
        cell_layouts,
        in_repeatable_header,
    })
}

/// 쪽에 보이는 글자 범위를 소유 범위로 넓힌다. 줄 끝에서 그리지 않은 공백·강제 줄 바꿈은
/// 앞 조각이 소유하고, 첫·마지막 조각은 문단의 양 끝까지 소유한다.
fn owned_range(
    item: &PageParagraph,
    resolved: &Resolved<'_>,
    previous: &Neighbor<'_>,
    next: &Neighbor<'_>,
) -> Result<Option<OwnedRange>, HwpError> {
    let whole = |repeated_header| OwnedRange {
        start: 0,
        end: resolved.length,
        continued: false,
        continues: false,
        repeated_header,
    };
    let Some((first, last)) = item.visible else {
        // 개체 옆에 그린 본문처럼 글자 주소가 없는 run은 문단을 소유한 표만 알 수 있다.
        // 표가 나뉘면 문단이 처음 나온 쪽에서 한 번만 전달한다.
        if resolved.length == 0
            || previous.paragraph(&item.position)?.is_some()
            || next.visible(&item.position)?.is_some()
        {
            return Ok(None);
        }
        return Ok(Some(whole(false)));
    };
    if resolved.length == 0 {
        // 표나 그림만 담은 문단은 자식 노드가 내용을 전달한다. 빈 문단·빈 셀은 남긴다.
        let host = resolved
            .paragraph
            .controls
            .iter()
            .any(|control| !matches!(control, Control::SectionDef(_) | Control::ColumnDef(_)));
        if host {
            return Ok(None);
        }
    }
    let mut range = whole(false);
    let first = first.min(resolved.length);
    let last = last.min(resolved.length);
    if first > 0 {
        if let Some((before, _)) = previous.visible(&item.position)? {
            if before < first {
                range.start = first;
                range.continued = true;
            }
        }
    }
    if last < resolved.length {
        if let Some((after, _)) = next.visible(&item.position)? {
            if after > first && after <= resolved.length {
                range.end = after;
                range.continues = true;
            }
        }
    }
    if resolved.in_repeatable_header && !range.continued {
        range.repeated_header = previous.paragraph(&item.position)?.is_some();
    }
    Ok(Some(range))
}

/// 텍스트 오프셋을 편집 오프셋으로 바꿀 때 필요한 인라인 개체 위치.
fn inline_offsets(paragraph: &Paragraph) -> Vec<u32> {
    if !paragraph.controls.iter().any(Control::is_logical_inline) {
        return Vec::new();
    }
    let positions = find_control_text_positions(paragraph);
    let mut offsets: Vec<u32> = paragraph
        .controls
        .iter()
        .zip(positions)
        .filter(|(control, _)| control.is_logical_inline())
        .map(|(_, position)| position as u32)
        .collect();
    offsets.sort_unstable();
    offsets
}

/// 컨트롤이 놓인 글의 스칼라 위치.
fn inline_position(paragraph: &Paragraph, control: usize) -> Option<usize> {
    let length = paragraph.text.chars().count();
    find_control_text_positions(paragraph)
        .get(control)
        .map(|position| (*position).min(length))
}

fn scalar_slice(text: &str, start: usize, end: usize) -> &str {
    let byte = |scalar: usize| {
        text.char_indices()
            .nth(scalar)
            .map_or(text.len(), |(index, _)| index)
    };
    &text[byte(start)..byte(end)]
}

struct Neighbor<'a> {
    core: &'a DocumentCore,
    page: Option<u32>,
    paragraphs: OnceCell<PageParagraphs>,
}

impl<'a> Neighbor<'a> {
    fn new(core: &'a DocumentCore, page: Option<u32>) -> Self {
        Self {
            core,
            page,
            paragraphs: OnceCell::new(),
        }
    }

    fn paragraph(&self, position: &NativeTextPosition) -> Result<Option<&PageParagraph>, HwpError> {
        let Some(page) = self.page else {
            return Ok(None);
        };
        if self.paragraphs.get().is_none() {
            let _ = self.paragraphs.set(self.core.page_paragraphs(page, None)?);
        }
        let paragraphs = self.paragraphs.get().expect("set above");
        Ok(paragraphs
            .items
            .binary_search_by(|item| order(&item.position).cmp(order(position)))
            .ok()
            .map(|index| &paragraphs.items[index]))
    }

    fn visible(&self, position: &NativeTextPosition) -> Result<Option<(usize, usize)>, HwpError> {
        Ok(self.paragraph(position)?.and_then(|item| item.visible))
    }
}

/// 구조 순서: 문단 자신의 글이 그 문단이 소유한 표의 셀보다 먼저 온다.
fn order(position: &NativeTextPosition) -> impl Iterator<Item = u32> + '_ {
    [position.section, position.paragraph].into_iter().chain(
        position
            .cell_path
            .iter()
            .flat_map(|entry| [entry.control, entry.cell, entry.paragraph]),
    )
}

#[derive(Default)]
struct PageParagraphs {
    items: Vec<PageParagraph>,
    index_by_address: HashMap<String, usize>,
    omitted: Vec<PageTextLimitation>,
    limited: bool,
    regions: Vec<PageTextRegion>,
    /// 문단 주소마다 이 쪽에 그린 번호·글머리표.
    markers: HashMap<String, String>,
    /// 참이면 아래 두 값과 `PageParagraph::ink`에 그린 노드를 적고 쪽 한도를 넓힌다.
    record: bool,
    cells: Vec<DrawnCell>,
    /// 클립 밖이라 이 쪽에 보이지 않는 글.
    hidden: Vec<NodeId>,
}

/// 문단 글을 그린 렌더 노드.
struct Ink {
    node: NodeId,
    /// 편집 오프셋의 `[처음, 끝)`. 번호·글머리표처럼 글자 주소가 없으면 `None`이다.
    span: Option<(usize, usize)>,
    bounds: Option<BoundingBox>,
    blank: bool,
}

/// 이 쪽에 그린 셀. 주소의 마지막 단계는 셀이고 그 문단 순번은 뜻이 없다.
struct DrawnCell {
    position: NativeTextPosition,
    bounds: BoundingBox,
}

/// 내보내기는 화면 조회보다 큰 쪽도 끝까지 읽는다.
const MAX_RECORDED_WORK_ITEMS: usize = 1_000_000;

struct PageParagraph {
    position: NativeTextPosition,
    bounds: Vec<NativeInteractionBounds>,
    /// 수집 중에는 편집 오프셋, `finish` 뒤에는 스칼라 오프셋의 `[처음, 끝)`.
    visible: Option<(usize, usize)>,
    ink: Vec<Ink>,
}

impl PageParagraphs {
    fn collect(
        core: &DocumentCore,
        tree: &PageRenderTree,
        semantics: Option<usize>,
        // 화면 조회의 쪽 번호. 없으면 PDF 태그를 만들 기록이다.
        page: Option<u32>,
    ) -> Self {
        let record = page.is_none();
        let mut collector = Self {
            record,
            ..Self::default()
        };
        let mut regions = semantics.map(|max_depth| Regions::new(core, max_depth, page));
        collector.walk(&tree.root, tree.root.bbox, regions.as_mut());
        collector.finish(core);
        if let Some(mut regions) = regions {
            let order: Vec<_> = collector
                .items
                .iter()
                .map(|item| item.position.clone())
                .collect();
            collector.cells = std::mem::take(&mut regions.drawn_cells);
            let (items, limits) = regions.finish(&order);
            collector.regions = items;
            for limitation in limits {
                collector.omit(limitation);
            }
        }
        collector
    }

    fn walk(
        &mut self,
        root: &RenderNode,
        page_bounds: BoundingBox,
        mut regions: Option<&mut Regions<'_>>,
    ) {
        // A stack of child iterators keeps auxiliary memory tied to tree depth.
        let mut pending = vec![(std::slice::from_ref(root).iter(), page_bounds)];
        let mut visited = 0;
        let limit = if self.record {
            MAX_RECORDED_WORK_ITEMS
        } else {
            MAX_PAGE_TEXT_WORK_ITEMS
        };
        loop {
            let depth = pending.len();
            let Some((nodes, clip)) = pending.last_mut() else {
                break;
            };
            let Some(node) = nodes.next() else {
                pending.pop();
                continue;
            };
            let parent_clip = *clip;
            if visited == limit {
                self.limited = true;
                return;
            }
            visited += 1;
            if let Some(regions) = regions.as_deref_mut() {
                if node.visible && !node.editor_only && regions.visit(node, parent_clip, depth) {
                    continue;
                }
            }
            if let Some(clip) = self.visit(node, parent_clip) {
                if !node.children.is_empty() {
                    pending.push((node.children.iter(), clip));
                }
            }
        }
    }

    /// 자식을 계속 방문할 때의 클립을 돌려준다.
    fn visit(&mut self, node: &RenderNode, clip: BoundingBox) -> Option<BoundingBox> {
        use PageTextLimitation as Limit;
        use RenderNodeType as Node;
        if !node.visible || node.editor_only {
            return None;
        }
        let omitted_region = match &node.node_type {
            Node::Header | Node::Footer => Some(Limit::HeadersFooters),
            Node::MasterPage => Some(Limit::MasterPages),
            Node::FootnoteArea => Some(Limit::Notes),
            Node::TextBox => Some(Limit::ShapesAndTextBoxes),
            _ => None,
        };
        if let Some(limitation) = omitted_region {
            if has_visible_content(node) {
                self.omit(limitation);
            }
            return None;
        }
        match &node.node_type {
            Node::Body {
                clip_rect: Some(body),
            } => clip_box(clip, *body),
            Node::TableCell(cell) if cell.clip => clip_box(clip, node.bbox),
            Node::Table(table) => {
                if let (Some(section), Some(paragraph)) = (table.section_index, table.para_index) {
                    if clip_box(node.bbox, clip).is_some() {
                        if let Some(position) =
                            text_position(section, Some(paragraph), table.cell_context.as_ref())
                        {
                            self.item(position);
                        }
                    }
                }
                Some(clip)
            }
            Node::TextRun(run) => {
                self.text_run(node, run, clip);
                Some(clip)
            }
            _ => Some(clip),
        }
    }

    fn text_run(&mut self, node: &RenderNode, run: &TextRunNode, clip: BoundingBox) {
        let (Some(section), Some(start)) = (run.section_index, run.char_start) else {
            self.marker(node, run, clip);
            return;
        };
        if let Some(cell) = &run.cell_context {
            if cell.in_textbox {
                return self.omit_text(run, PageTextLimitation::ShapesAndTextBoxes);
            }
            if cell
                .path
                .iter()
                .any(|entry| entry.cell_index == TABLE_CAPTION_CELL_SENTINEL)
            {
                return self.omit_text(run, PageTextLimitation::Captions);
            }
            if cell.path.len() > NATIVE_CELL_PATH_MAX_DEPTH {
                return self.omit_text(run, PageTextLimitation::DepthLimit);
            }
        }
        let Some(position) = text_position(section, run.para_index, run.cell_context.as_ref())
        else {
            return;
        };
        let bounds = clip_box(node.bbox, clip);
        // 빈 문단·빈 셀의 run은 폭이 0이다. 줄이 이 쪽 안에 있으면 읽을 위치로 남긴다.
        let empty_visible = node.bbox.width <= 0.0
            && clip_box(
                BoundingBox {
                    width: 1.0,
                    ..node.bbox
                },
                clip,
            )
            .is_some();
        if bounds.is_none() && !empty_visible {
            if self.record {
                self.hidden.push(node.id);
            }
            return;
        }
        let end = start + run.logical_char_count();
        let index = self.item(position);
        let item = &mut self.items[index];
        item.visible = Some(item.visible.map_or((start, end), |(first, last)| {
            (first.min(start), last.max(end))
        }));
        if self.record {
            self.items[index].ink.push(Ink {
                node: node.id,
                span: Some((start, end)),
                bounds,
                blank: run.display_or_text().trim().is_empty(),
            });
        }
        let item = &mut self.items[index];
        if let Some(bounds) = bounds {
            item.bounds.push(NativeInteractionBounds {
                x: bounds.x,
                y: bounds.y,
                width: bounds.width,
                height: bounds.height,
            });
        }
    }

    /// 번호와 글머리표는 글자 주소 없이 문단 첫 줄에 그린다.
    fn marker(&mut self, node: &RenderNode, run: &TextRunNode, clip: BoundingBox) {
        let text = run.display_or_text().trim();
        if text.is_empty()
            || run.field_marker != FieldMarkerType::None
            || clip_box(node.bbox, clip).is_none()
        {
            return;
        }
        let position = run
            .section_index
            .and_then(|section| text_position(section, run.para_index, run.cell_context.as_ref()));
        if let Some(position) = position {
            if self.record {
                let index = self.item(position.clone());
                self.items[index].ink.push(Ink {
                    node: node.id,
                    span: None,
                    bounds: Some(node.bbox),
                    blank: false,
                });
            }
            self.markers
                .entry(address_key(&position))
                // 기호 글꼴의 사용자 정의 문자는 소리로 읽을 이름이 없다.
                .or_insert_with(|| {
                    if text.chars().all(|c| ('\u{E000}'..='\u{F8FF}').contains(&c)) {
                        "•".to_owned()
                    } else {
                        text.to_owned()
                    }
                });
        }
    }

    fn item(&mut self, position: NativeTextPosition) -> usize {
        let key = address_key(&position);
        if let Some(index) = self.index_by_address.get(&key) {
            return *index;
        }
        self.items.push(PageParagraph {
            position,
            bounds: Vec::new(),
            visible: None,
            ink: Vec::new(),
        });
        self.index_by_address.insert(key, self.items.len() - 1);
        self.items.len() - 1
    }

    fn omit_text(&mut self, run: &TextRunNode, limitation: PageTextLimitation) {
        if !run.text.trim().is_empty() {
            self.omit(limitation);
        }
    }

    fn omit(&mut self, limitation: PageTextLimitation) {
        if !self.omitted.contains(&limitation) {
            self.omitted.push(limitation);
        }
    }

    /// 편집 오프셋을 스칼라 오프셋으로 바꾸고 다단·떠 있는 표와 무관한 구조 순서로 정렬한다.
    fn finish(&mut self, core: &DocumentCore) {
        for item in &mut self.items {
            let Some((first, last)) = item.visible else {
                continue;
            };
            if let Some(resolved) = resolve(core, &item.position) {
                item.visible = Some((
                    logical_to_text_offset(resolved.paragraph, first).0,
                    logical_to_text_offset(resolved.paragraph, last).0,
                ));
            }
        }
        self.index_by_address.clear();
        self.items
            .sort_by(|a, b| order(&a.position).cmp(order(&b.position)));
    }
}

/// 본문 밖 영역이 실제로 읽을 내용이나 개체를 그리는지. 배치용 컨테이너, 빈 run과
/// 구분선만 있는 영역은 생략된 내용으로 보고하지 않는다.
fn has_visible_content(root: &RenderNode) -> bool {
    use RenderNodeType as Node;
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if !node.visible || node.editor_only {
            continue;
        }
        let content = match &node.node_type {
            Node::TextRun(run) => {
                let text = run.display_text.as_ref().unwrap_or(&run.text);
                !text.trim().is_empty()
            }
            Node::Image(_)
            | Node::Equation(_)
            | Node::FormObject(_)
            | Node::Placeholder(_)
            | Node::RawSvg(_) => true,
            _ => false,
        };
        if content {
            return true;
        }
        pending.extend(&node.children);
    }
    false
}

fn text_position(
    section: usize,
    paragraph: Option<usize>,
    cell: Option<&CellContext>,
) -> Option<NativeTextPosition> {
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
        None => (paragraph?, Vec::new()),
    };
    Some(NativeTextPosition {
        section: u32::try_from(section).ok()?,
        paragraph: u32::try_from(paragraph).ok()?,
        scalar_offset: 0,
        cell_path,
        inline_affinity: 0,
    })
}

pub(crate) fn clip_box(bounds: BoundingBox, clip: BoundingBox) -> Option<BoundingBox> {
    let left = bounds.x.max(clip.x);
    let top = bounds.y.max(clip.y);
    let right = (bounds.x + bounds.width).min(clip.x + clip.width);
    let bottom = (bounds.y + bounds.height).min(clip.y + clip.height);
    ([left, top, right, bottom].into_iter().all(f64::is_finite) && right > left && bottom > top)
        .then(|| BoundingBox::new(left, top, right - left, bottom - top))
}
