//! 본문 글 노드에 담기지 않는 영역과 개체를 읽을 순서대로 모은다.
//!
//! 글은 쪽에 실제로 그린 줄에서 읽는다. 쪽 번호·자동 번호처럼 모델에는 자리만 있는 값이
//! 화면과 같고, 쪽을 넘는 각주도 각 쪽이 그린 만큼만 전달된다. 개체 주소와 설명은 문서
//! 모델로 확인하며, 확인하지 못한 주소를 지어내지 않는다.

use std::collections::{HashMap, HashSet};

use super::{
    address_key, clip_box, inline_position, order, resolve, DrawnCell, PageTextCellLayout,
    PageTextLimitation, MAX_PAGE_TEXT_BYTES, MAX_PAGE_TEXT_WORK_ITEMS, MAX_RECORDED_WORK_ITEMS,
};
use crate::document_core::helpers::get_textbox_from_shape;
use crate::document_core::native_interaction::{
    NativeCellPathEntry, NativeInteractionBounds, NativeTextPosition, NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::document_core::queries::form_control::FormControlState;
use crate::document_core::{DocumentCore, TABLE_CAPTION_CELL_SENTINEL};
use crate::model::{control::Control, paragraph::Paragraph, shape::CommonObjAttr};
use crate::renderer::layout::{CellContext, CellPathEntry};
use crate::renderer::pagination::FootnoteSource;
use crate::renderer::render_tree::{
    doc_path_for_node, BoundingBox, FieldMarkerType, FormObjectNode, NodeId, RenderNode,
    RenderNodeType, TableNode, TextRunNode,
};
use serde::Serialize;

/// 한 쪽에서 돌려주는 영역·개체 수의 상한.
pub const MAX_PAGE_TEXT_REGIONS: usize = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PageTextRegionKind {
    MasterPage,
    Header,
    Footer,
    /// 쪽 아래에 모은 각주.
    Footnotes,
    /// 본문 뒤에 이어 조판한 미주.
    Endnotes,
    /// 본문에 놓인 각주·미주 번호. `label`이 화면의 번호다.
    NoteReference,
    TextBox,
    /// `anchor.control`이 가리키는 개체의 캡션.
    Caption,
    /// 설명이 있는 표. 표의 글은 본문 노드가 전달한다.
    Table,
    Picture,
    /// `label`은 설명문, 없으면 수식 스크립트다.
    Equation,
    /// 설명이 있는 그리기 개체.
    Drawing,
    /// 차트·OLE 개체.
    Object,
    /// 양식 개체. 상태와 값은 `form`에 있다.
    Form,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PageTextRegionItemKind {
    Paragraph,
    /// 영역 안의 그림. 글이 비어 있으면 설명이 없는 그림이다.
    Picture,
}

/// 영역 안에서 한 번에 읽는 문단 또는 그림.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextRegionItem {
    pub kind: PageTextRegionItemKind,
    pub text: String,
    pub page_bounds: Vec<NativeInteractionBounds>,
    /// 이 항목을 그린 렌더 노드. PDF 태그를 만들 때만 채운다.
    #[serde(skip)]
    pub(super) ink: Vec<NodeId>,
    /// 각주 영역 안에서 몇 번째 각주인지. PDF 태그를 만들 때만 채운다.
    #[serde(skip)]
    pub(super) note: Option<usize>,
}

/// 영역이나 개체를 소유한 본문·표 셀 문단.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextAnchor {
    /// `scalar_offset`은 문단 글에서 개체가 놓인 위치다.
    pub position: NativeTextPosition,
    /// 문단의 컨트롤 순번.
    pub control: u32,
    /// 글줄 안에 글자처럼 놓였는지. 거짓이면 문단 글 뒤에 읽는다.
    pub inline: bool,
    /// `position.cell_path`와 같은 순서의 셀 위치. 경로가 글상자나 머리말·꼬리말을 지나면
    /// 그 앞의 표까지만 있다.
    pub cell_layouts: Vec<PageTextCellLayout>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextRegion {
    pub kind: PageTextRegionKind,
    /// 한 쪽 안에서 유일하고, 내용만 바뀐 편집 뒤에도 유지되는 이름.
    pub key: String,
    /// 이 영역보다 먼저 읽는 본문 노드 수. 이어 읽는 쪽은 처음부터 센 값이다.
    pub node_index: usize,
    /// 없으면 쪽 자체에 속한 영역이다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<PageTextAnchor>,
    /// 문서에 저장된 설명문이나 화면의 번호.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// 양식 개체의 종류·상태·값. `anchor`가 값을 바꿀 때 쓰는 주소다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<FormControlState>,
    pub items: Vec<PageTextRegionItem>,
    pub page_bounds: Vec<NativeInteractionBounds>,
    /// 이 영역을 통째로 그린 렌더 노드. PDF 태그를 만들 때만 채운다.
    #[serde(skip)]
    pub(super) ink: Vec<NodeId>,
}

/// 문단의 개요·목록 의미.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageTextStructure {
    /// 1부터 시작하는 개요 수준. PDF 책갈피와 같은 `Outline` 문단만 갖는다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_level: Option<u8>,
    /// 1부터 시작하는 번호·글머리표 목록의 수준.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_level: Option<u8>,
    /// 이 쪽에 그린 번호나 글머리표. 문단 글에는 들어 있지 않다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<String>,
}

impl PageTextStructure {
    pub(super) fn new(core: &DocumentCore, paragraph: &Paragraph, marker: Option<String>) -> Self {
        use crate::model::style::HeadType;
        let Some(shape) = core
            .document()
            .doc_info
            .para_shapes
            .get(paragraph.para_shape_id as usize)
        else {
            return Self::default();
        };
        let level = shape.para_level.saturating_add(1);
        let (heading_level, list_level) = match shape.head_type {
            HeadType::None => return Self::default(),
            HeadType::Outline => (Some(level), None),
            HeadType::Number | HeadType::Bullet => (None, Some(level)),
        };
        Self {
            heading_level,
            list_level,
            marker,
        }
    }
}

pub(super) struct Regions<'a> {
    core: &'a DocumentCore,
    max_depth: usize,
    items: Vec<PageTextRegion>,
    keys: HashSet<String>,
    by_key: HashMap<String, usize>,
    /// 방문 깊이와 그 깊이의 셀이 가리키는 주소. 마지막 단계의 문단은 정해지지 않았다.
    cells: Vec<(usize, NativeTextPosition)>,
    tables: Vec<(usize, Option<(NativeTextPosition, u32)>)>,
    /// 묶음 전체를 그림 하나로 전달했으므로 그 안의 그림을 다시 전달하지 않는 깊이.
    grouped: Option<usize>,
    textbox: Option<(usize, CellContext)>,
    /// 화면 조회의 쪽 번호.
    page: Option<u32>,
    /// 지금 읽는 글상자·머리말·바탕쪽·미주의 문단 목록.
    story: Option<Host>,
    /// 지금 읽는 각주 영역의 각주들. 글줄과 표가 구역 자리에 이 순번을 담는다.
    notes: Vec<Option<Host>>,
    /// 이 쪽에 그렸지만 아직 읽지 않은 바탕쪽. 없으면 아직 찾지 않았다.
    masters: Option<std::vec::IntoIter<Option<Host>>>,
    used_controls: HashSet<(String, usize)>,
    line: Option<(usize, NativeTextPosition)>,
    work: usize,
    text_bytes: usize,
    pub(super) limits: Vec<PageTextLimitation>,
    record: bool,
    pub(super) drawn_cells: Vec<DrawnCell>,
    /// 본문 밖에 놓인 양식의 이름과 그 영역.
    outside: HashMap<String, PageTextRegionKind>,
}

impl<'a> Regions<'a> {
    pub(super) fn new(core: &'a DocumentCore, max_depth: usize, page: Option<u32>) -> Self {
        Self {
            core,
            max_depth,
            items: Vec::new(),
            keys: HashSet::new(),
            by_key: HashMap::new(),
            cells: Vec::new(),
            tables: Vec::new(),
            grouped: None,
            textbox: None,
            page,
            story: None,
            notes: Vec::new(),
            masters: None,
            used_controls: HashSet::new(),
            line: None,
            work: 0,
            text_bytes: 0,
            limits: Vec::new(),
            record: page.is_none(),
            drawn_cells: Vec::new(),
            outside: HashMap::new(),
        }
    }

    /// 화면 조회의 상한. 내보내기는 같은 비율로 넓힌다.
    fn cap(&self, limit: usize) -> usize {
        if self.record {
            limit.saturating_mul(MAX_RECORDED_WORK_ITEMS / MAX_PAGE_TEXT_WORK_ITEMS)
        } else {
            limit
        }
    }

    /// 참이면 이 노드와 자식을 영역으로 옮겼으므로 본문 수집에서 뺀다.
    pub(super) fn visit(&mut self, node: &RenderNode, clip: BoundingBox, depth: usize) -> bool {
        use PageTextRegionKind as Kind;
        use RenderNodeType as Node;
        self.cells.retain(|(at, _)| *at < depth);
        self.tables.retain(|(at, ..)| *at < depth);
        self.grouped = self.grouped.filter(|at| *at < depth);
        self.line = self.line.take().filter(|(at, _)| *at < depth);
        if let Some(source) = &node.textbox_source {
            self.textbox = Some(source.clone());
        }
        // 미주에 든 개체. 표·글줄·수식은 아래에서 자기 주소로 가린다.
        if self.cells.is_empty()
            && !matches!(node.node_type, Node::Table(_) | Node::Equation(_))
            && doc_path_for_node(node)
                .is_some_and(|path| self.is_endnote(Some(path[0] as usize), Some(path[1] as usize)))
        {
            return self.endnote(node, clip);
        }
        match &node.node_type {
            Node::MasterPage => self.page_region(Kind::MasterPage, node, clip),
            Node::Header => self.page_region(Kind::Header, node, clip),
            Node::Footer => self.page_region(Kind::Footer, node, clip),
            Node::FootnoteArea => self.page_region(Kind::Footnotes, node, clip),
            Node::TextBox => {
                self.text_box(node, clip);
                true
            }
            Node::Table(table) => {
                // 셀 안의 표는 문단 순번이 셀 기준이라 미주와 비교할 수 없다.
                if self.cells.is_empty() && self.is_endnote(table.section_index, table.para_index) {
                    return self.endnote(node, clip);
                }
                let host = self.table_host(table);
                if let Some((position, control)) = &host {
                    self.described(Kind::Table, node, clip, position, *control);
                }
                // 주소를 모르는 표도 넣어 그 칸이 바깥 표의 칸이 되지 않게 한다.
                self.tables.push((
                    depth,
                    host.and_then(|(position, control)| Some((position, control.try_into().ok()?))),
                ));
                false
            }
            Node::TableCell(cell) => {
                if let (Some((_, Some((table, control)))), Some(cell)) =
                    (self.tables.last(), cell.model_cell_index)
                {
                    let mut position = table.clone();
                    position.cell_path.push(NativeCellPathEntry {
                        control: *control,
                        cell,
                        paragraph: 0,
                    });
                    if let (true, Some(bounds)) = (self.record, clip_box(node.bbox, clip)) {
                        self.drawn_cells.push(DrawnCell {
                            position: position.clone(),
                            bounds,
                        });
                    }
                    self.cells.push((depth, position));
                }
                false
            }
            Node::TextLine(line) => {
                self.line = line_address(node).map(|position| (depth, position));
                // 표만 든 문단의 끝 표시 줄은 글 조각에만 문단 순번이 있다.
                let run = node
                    .children
                    .iter()
                    .find_map(|child| match &child.node_type {
                        Node::TextRun(run) => Some((run.section_index, run.para_index)),
                        _ => None,
                    });
                let (section, paragraph) = match line.para_index {
                    None => run.unwrap_or_default(),
                    own => (line.section_index, own),
                };
                if self.is_endnote(section, paragraph) && self.cells.is_empty() {
                    return self.endnote(node, clip);
                }
                if let Some((position, control)) = caption_owner(node) {
                    self.caption(node, clip, &position, control);
                    return true;
                }
                false
            }
            Node::Equation(equation) => {
                if equation.note_ref.is_some() {
                    return self.endnote(node, clip);
                }
                self.equation(node, clip);
                true
            }
            Node::FootnoteMarker(marker) => {
                self.note_reference(node, clip, marker);
                true
            }
            Node::Image(image) => {
                if self.grouped.is_none() && image.fill_mode.is_none() {
                    self.placed(Kind::Picture, node, clip);
                }
                true
            }
            Node::RawSvg(raw) => {
                if let Some(source) = &raw.control_ref {
                    let steps = raw.cell_context.as_ref();
                    let paragraph = steps.map_or(source.para_index, |cell| cell.parent_para_index);
                    let steps = steps.map_or(&[][..], |cell| &cell.path);
                    if let Some(position) = address(source.section_index, paragraph, steps) {
                        self.object(Kind::Object, node, clip, &position, source.control_index);
                    }
                }
                true
            }
            Node::Placeholder(placeholder) => {
                if let Some(source) = &placeholder.control_ref {
                    // 셀 안의 자리표시자는 경로를 갖지 않으므로 본문 직속일 때만 주소가 맞다.
                    if self.cells.is_empty() {
                        let kind = if source.kind == "picture" {
                            Kind::Picture
                        } else {
                            Kind::Object
                        };
                        if let Some(position) =
                            address(source.section_index, source.para_index, &[])
                        {
                            self.object(kind, node, clip, &position, source.control_index);
                        }
                    }
                }
                true
            }
            Node::Group(_) => {
                if self.grouped.is_none() {
                    let (picture, text) = contents(node);
                    if picture {
                        self.placed(Kind::Picture, node, clip);
                        self.grouped = Some(depth);
                    } else {
                        self.placed(Kind::Drawing, node, clip);
                    }
                    // 묶음 안의 글상자는 따로 읽으므로 계속 내려간다.
                    return !text;
                }
                false
            }
            Node::Rectangle(_) | Node::Ellipse(_) | Node::Path(_) | Node::Line(_) => {
                // 글상자의 설명은 글상자 영역이 전달한다.
                if self.grouped.is_none() && node.textbox_source.is_none() {
                    self.placed(Kind::Drawing, node, clip);
                }
                false
            }
            Node::FormObject(form) => {
                self.form(node, clip, form);
                true
            }
            _ => false,
        }
    }

    /// 읽는 순서로 정렬한다. 머리말은 앞, 각주와 꼬리말은 뒤에 온다.
    pub(super) fn finish(
        mut self,
        nodes: &[NativeTextPosition],
    ) -> (Vec<PageTextRegion>, Vec<PageTextLimitation>) {
        fn is_caption(region: &PageTextRegion) -> bool {
            region.kind == PageTextRegionKind::Caption
        }
        fn rank(kind: PageTextRegionKind, anchored: bool) -> u8 {
            match kind {
                PageTextRegionKind::MasterPage => 0,
                PageTextRegionKind::Header => 1,
                _ if anchored => 2,
                PageTextRegionKind::Endnotes => 4,
                PageTextRegionKind::Footnotes => 5,
                PageTextRegionKind::Footer => 6,
                _ => 3,
            }
        }
        self.items
            .retain(|region| !region.items.is_empty() || region.anchor.is_some());
        // 본문 밖의 양식은 주소가 있어도 본문이 아니라 그 영역 바로 뒤에서 읽는다.
        let outside = std::mem::take(&mut self.outside);
        let rank = |region: &PageTextRegion| match outside.get(&region.key) {
            Some(kind) => rank(*kind, false),
            None => rank(region.kind, region.anchor.is_some()),
        };
        let placed = |region: &PageTextRegion| {
            let anchor = region.anchor.clone();
            anchor.filter(|_| !outside.contains_key(&region.key))
        };
        self.items
            .sort_by(|left, right| match (&placed(left), &placed(right)) {
                (Some(a), Some(b)) => {
                    let (a_owner, a_inside) = caption_split(a);
                    let (b_owner, b_inside) = caption_split(b);
                    // 캡션은 자기 개체 바로 뒤에, 캡션 안의 양식은 그 캡션 바로 뒤에 읽는다.
                    (a_owner.cmp(&b_owner))
                        .then_with(|| a_inside.is_some().cmp(&b_inside.is_some()))
                        .then_with(|| is_caption(left).cmp(&is_caption(right)))
                        .then_with(|| a_inside.cmp(&b_inside))
                }
                _ => rank(left).cmp(&rank(right)).then_with(|| {
                    let form = |region: &PageTextRegion| outside.contains_key(&region.key);
                    form(left).cmp(&form(right))
                }),
            });
        for region in &mut self.items {
            region.node_index = match &placed(region) {
                Some(anchor) => {
                    nodes.partition_point(|node| order(node).lt(caption_split(anchor).0))
                }
                None if rank(region) < 2 => 0,
                None => nodes.len(),
            };
        }
        (self.items, self.limits)
    }

    /// 표를 품은 문단. 셀 안의 표는 경로가 없으면 문단 순번을 셀 기준으로 본다.
    /// 표를 담은 문단과 그 안의 컨트롤 순번.
    fn table_host(&self, table: &TableNode) -> Option<(NativeTextPosition, usize)> {
        let section = table.section_index?;
        let own = |position: NativeTextPosition, control: usize| {
            // 바로 바깥 표를 가리키면 이 표의 주소가 아니다.
            let outer = self.tables.last().and_then(|(_, outer)| outer.as_ref());
            let outer = outer.is_some_and(|(host, outer)| {
                *outer as usize == control && address_key(host) == address_key(&position)
            });
            if outer {
                return None;
            }
            unwrapped_table(self.core, position, control, table)
        };
        // 셀 안의 표는 경로의 마지막 단계가 표 자신이다.
        if let Some(context) = &table.cell_context {
            if let Some((step, host)) = context.path.split_last() {
                if let Some(found) = address(section, context.parent_para_index, host)
                    .and_then(|position| own(position, step.control_index))
                {
                    return Some(found);
                }
            }
        }
        let control = table.control_index?;
        let position = match (&table.cell_context, self.cells.last()) {
            (Some(cell), _) => address(section, cell.parent_para_index, &cell.path)?,
            (None, None) => address(section, table.para_index?, &[])?,
            (None, Some((_, cell))) => {
                let mut position = cell.clone();
                position.cell_path.last_mut()?.paragraph = u32::try_from(table.para_index?).ok()?;
                position
            }
        };
        own(position, control)
    }

    fn is_endnote(&self, section: Option<usize>, paragraph: Option<usize>) -> bool {
        // 미주 문단은 구역 본문 뒤의 가상 순번을 쓴다.
        let (Some(section), Some(paragraph)) = (section, paragraph) else {
            return false;
        };
        self.core
            .document()
            .sections
            .get(section)
            .is_some_and(|section| paragraph >= section.paragraphs.len())
    }

    fn page_region(
        &mut self,
        kind: PageTextRegionKind,
        node: &RenderNode,
        clip: BoundingBox,
    ) -> bool {
        if !self.record {
            match kind {
                PageTextRegionKind::MasterPage => self.story = self.next_master(),
                PageTextRegionKind::Footnotes => self.notes = self.note_hosts(),
                PageTextRegionKind::Endnotes => self.story = self.endnote_host(node),
                _ => {
                    let source = node.header_footer_source.as_ref();
                    self.story = source.and_then(|(section, source)| {
                        let (paragraph, control) =
                            (source.outer_para_index, source.outer_control_index);
                        Host::below(address(*section, paragraph, &[])?, control, 0)
                    });
                }
            }
        }
        let before = self.items.len();
        let mut items = self.flatten(node, clip);
        self.story = None;
        self.notes.clear();
        let forms = self.items[before..].iter();
        self.outside
            .extend(forms.map(|region| (region.key.clone(), kind)));
        if kind == PageTextRegionKind::MasterPage {
            // 바탕쪽의 설명 없는 그림은 배경이다.
            items.retain(|item| !item.text.is_empty());
        }
        if !items.is_empty() {
            let name = match kind {
                PageTextRegionKind::MasterPage => "masterPage",
                PageTextRegionKind::Header => "header",
                PageTextRegionKind::Footer => "footer",
                PageTextRegionKind::Endnotes => "endnotes",
                _ => "footnotes",
            };
            self.append(name.to_owned(), kind, None, None, node, clip, items);
        }
        true
    }

    /// 이 쪽에 그린 바탕쪽을 그린 순서대로 하나씩 준다.
    fn next_master(&mut self) -> Option<Host> {
        if self.masters.is_none() {
            let page = self.page.and_then(|page| self.core.find_page(page).ok());
            let hosts: Vec<_> = page
                .into_iter()
                .flat_map(|(page, ..)| {
                    let hidden =
                        (page.page_hide.as_ref()).is_some_and(|hide| hide.hide_master_page);
                    let base = page.active_master_page.iter().filter(move |_| !hidden);
                    base.chain(&page.extra_master_pages)
                })
                .filter_map(|source| {
                    let sections = &self.core.document().sections;
                    let section = sections.get(source.section_index)?;
                    let slot = source.master_page_index;
                    let master = section.section_def.master_pages.get(slot)?;
                    // 렌더러가 건너뛰는 바탕쪽은 노드가 없다.
                    if master.paragraphs.is_empty()
                        || (master.text_width == 0 && master.text_height == 0)
                    {
                        return None;
                    }
                    let mut paragraphs = section.paragraphs.iter().enumerate();
                    Some(paragraphs.find_map(|(at, paragraph)| {
                        let mut controls = paragraph.controls.iter();
                        let control =
                            controls.position(|own| matches!(own, Control::SectionDef(_)))?;
                        Host::below(address(source.section_index, at, &[])?, control, slot)
                    }))
                })
                .collect();
            self.masters = Some(hosts.into_iter());
        }
        self.masters.as_mut()?.next()?
    }

    /// 이 쪽의 각주들. 렌더러가 글줄에 담는 순번과 같은 순서다.
    fn note_hosts(&self) -> Vec<Option<Host>> {
        let Some((page, ..)) = self.page.and_then(|page| self.core.find_page(page).ok()) else {
            return Vec::new();
        };
        let host = |source: &FootnoteSource| {
            let (paragraph, control, step) = match source {
                FootnoteSource::Body {
                    para_index,
                    control_index,
                } => (*para_index, *control_index, None),
                FootnoteSource::TableCell {
                    para_index,
                    table_control_index,
                    cell_index,
                    cell_para_index,
                    cell_control_index,
                } => (
                    *para_index,
                    *table_control_index,
                    Some((*cell_index, *cell_para_index, *cell_control_index)),
                ),
                FootnoteSource::ShapeTextBox {
                    para_index,
                    shape_control_index,
                    textbox_index,
                    tb_para_index,
                    tb_control_index,
                } => (
                    *para_index,
                    *shape_control_index,
                    Some((*textbox_index, *tb_para_index, *tb_control_index)),
                ),
                FootnoteSource::NestedTableCell {
                    para_index,
                    table_control_index,
                    cell_path,
                } => {
                    let steps = cell_path.iter();
                    return Host::note(
                        address(page.section_index, *para_index, &[])?,
                        *table_control_index,
                        steps.map(|step| {
                            (step.cell_index, step.cell_para_index, step.control_index)
                        }),
                    );
                }
            };
            let position = address(page.section_index, paragraph, &[])?;
            Host::note(position, control, step.into_iter())
        };
        page.footnotes
            .iter()
            .map(|note| host(&note.source))
            .collect()
    }

    /// 미주 문단은 구역 본문 뒤의 가상 순번으로 그린다. 그 순번에서 원래 미주를 찾는다.
    fn endnote_host(&self, node: &RenderNode) -> Option<Host> {
        let (section, drawn) = match &node.node_type {
            RenderNodeType::TextLine(line) => (line.section_index?, line.para_index?),
            RenderNodeType::Table(table) => (table.section_index?, table.para_index?),
            _ => {
                let path = doc_path_for_node(node)?;
                (*path.first()? as usize, *path.get(1)? as usize)
            }
        };
        let body = self.core.document().sections.get(section)?.paragraphs.len();
        let sources = &self.core.pagination.get(section)?.endnote_para_sources;
        let source = sources.get(drawn.checked_sub(body)?)?;
        let steps = source.cell_path.iter();
        let host = Host::note(
            address(source.section_index, source.para_index, &[])?,
            source.control_index,
            steps.map(|step| (step.cell_index, step.cell_para_index, step.control_index)),
        )?;
        Some(Host {
            drawn: Some((drawn, source.note_para_index)),
            ..host
        })
    }

    fn endnote(&mut self, node: &RenderNode, clip: BoundingBox) -> bool {
        self.page_region(PageTextRegionKind::Endnotes, node, clip)
    }

    fn text_box(&mut self, node: &RenderNode, clip: BoundingBox) {
        let source = self.textbox.take();
        let owner = source.as_ref().and_then(|(section, cell)| {
            let (last, host) = cell.path.split_last()?;
            let position = address(*section, cell.parent_para_index, host)?;
            Some((position, last.control_index))
        });
        // PDF 태그는 글상자 하나로 묶으므로 양식도 그 안의 글로 둔다.
        self.story = source
            .filter(|_| !self.record)
            .and_then(|(section, cell)| address(section, cell.parent_para_index, &cell.path))
            .map(Host::from);
        let items = self.flatten(node, clip);
        self.story = None;
        let anchor = owner.and_then(|(position, control)| self.anchor(&position, control));
        let label = anchor.as_ref().and_then(|anchor| self.label(anchor));
        if items.is_empty() && label.is_none() {
            return;
        }
        let key = self.unique("textBox", anchor.as_ref());
        self.append(
            key,
            PageTextRegionKind::TextBox,
            anchor,
            label,
            node,
            clip,
            items,
        );
    }

    /// 여러 줄로 나뉜 캡션을 한 영역으로 모은다.
    fn caption(
        &mut self,
        node: &RenderNode,
        clip: BoundingBox,
        position: &NativeTextPosition,
        control: usize,
    ) {
        let items = self.flatten(node, clip);
        if items.is_empty() {
            return;
        }
        let anchor = self.anchor(position, control);
        let key = format!("caption:{}:k{control}", super::address_key(position));
        self.append(
            key,
            PageTextRegionKind::Caption,
            anchor,
            None,
            node,
            clip,
            items,
        );
    }

    fn equation(&mut self, node: &RenderNode, clip: BoundingBox) {
        let RenderNodeType::Equation(equation) = &node.node_type else {
            return;
        };
        let Some((position, control)) = self.matching_control(
            self.line_host(|| {
                let (section, paragraph) = (equation.section_index?, equation.para_index?);
                match self.cells.last() {
                    Some((_, cell)) => {
                        let mut position = cell.clone();
                        position.cell_path.last_mut()?.paragraph =
                            u32::try_from(equation.cell_para_index.unwrap_or(0)).ok()?;
                        Some(position)
                    }
                    None => address(section, paragraph, &[]),
                }
            }),
            |control| matches!(control, Control::Equation(own) if own.script == equation.script),
        ) else {
            self.limit(PageTextLimitation::InlineObjects);
            return;
        };
        let Some(anchor) = self.anchor(&position, control) else {
            return;
        };
        let label = self.label(&anchor).or_else(|| {
            let script = readable_script(&equation.script);
            (!script.is_empty()).then_some(script)
        });
        self.push(
            PageTextRegionKind::Equation,
            "equation",
            anchor,
            label,
            node,
            clip,
        );
    }

    fn note_reference(
        &mut self,
        node: &RenderNode,
        clip: BoundingBox,
        marker: &crate::renderer::render_tree::FootnoteMarkerNode,
    ) {
        let label = marker.text.trim();
        let Some((position, control)) = self.matching_control(
            self.line_host(|| address(marker.section_index, marker.para_index, &[])),
            |control| matches!(control, Control::Footnote(_) | Control::Endnote(_)),
        ) else {
            return;
        };
        if let Some(anchor) = self.anchor(&position, control) {
            let label = (!label.is_empty()).then(|| label.to_owned());
            self.push(
                PageTextRegionKind::NoteReference,
                "note",
                anchor,
                label,
                node,
                clip,
            );
        }
    }

    /// 렌더 노드가 문서 주소를 가진 개체.
    fn placed(&mut self, kind: PageTextRegionKind, node: &RenderNode, clip: BoundingBox) {
        let Some(path) = doc_path_for_node(node) else {
            return;
        };
        // 셀 안 개체의 문단 순번은 셀 기준일 수 있다. 표 노드에서 얻은 주소로 바로잡는다.
        let (Some((&control, steps)), true) = (path.split_last(), path.len() % 3 == 0) else {
            return;
        };
        let mut position = NativeTextPosition {
            section: steps[0],
            paragraph: steps[1],
            inline_affinity: 0,
            scalar_offset: 0,
            cell_path: steps[2..]
                .chunks_exact(3)
                .map(|step| NativeCellPathEntry {
                    control: step[0],
                    cell: step[1],
                    paragraph: step[2],
                })
                .collect(),
        };
        let own = |found: &Control| match kind {
            PageTextRegionKind::Picture => matches!(found, Control::Picture(_) | Control::Shape(_)),
            _ => matches!(found, Control::Shape(_)),
        };
        let addressed = |position: &NativeTextPosition| {
            resolve(self.core, position)
                .and_then(|found| found.paragraph.controls.get(control as usize))
                .is_some_and(own)
        };
        let mut found = addressed(&position);
        if let Some((_, cell)) = self.cells.last() {
            // 중첩 셀의 개체는 바깥 문단만 알거나 안쪽 한 단계만 안다.
            let mut inside = cell.clone();
            let paragraph = position
                .cell_path
                .last()
                .map_or(position.paragraph, |step| step.paragraph);
            if let Some(last) = inside.cell_path.last_mut() {
                last.paragraph = paragraph;
            }
            if position != inside {
                position = inside;
                found = position.cell_path.len() == cell.cell_path.len() && addressed(&position);
            }
            if !found {
                let Some((position, control)) = self.next_in_cell(&own) else {
                    self.limit(PageTextLimitation::InlineObjects);
                    return;
                };
                self.placed_at(kind, node, clip, &position, control);
                return;
            }
        }
        if !found {
            self.limit(PageTextLimitation::InlineObjects);
            return;
        }
        self.used_controls
            .insert((super::address_key(&position), control as usize));
        self.placed_at(kind, node, clip, &position, control as usize);
    }

    /// 문단을 알 수 없는 셀 안 개체는 그린 순서대로 셀의 다음 개체와 짝짓는다.
    fn next_in_cell(
        &mut self,
        matches: &impl Fn(&Control) -> bool,
    ) -> Option<(NativeTextPosition, usize)> {
        let mut position = self.cells.last()?.1.clone();
        loop {
            // 셀의 문단을 다 보면 주소를 풀 수 없어 끝난다.
            resolve(self.core, &position)?;
            if let Some(found) = self.matching_control(Some(position.clone()), matches) {
                return Some(found);
            }
            position.cell_path.last_mut()?.paragraph += 1;
        }
    }

    fn placed_at(
        &mut self,
        kind: PageTextRegionKind,
        node: &RenderNode,
        clip: BoundingBox,
        position: &NativeTextPosition,
        control: usize,
    ) {
        if kind == PageTextRegionKind::Drawing {
            self.described(kind, node, clip, position, control);
        } else {
            self.object(kind, node, clip, position, control);
        }
    }

    fn object(
        &mut self,
        kind: PageTextRegionKind,
        node: &RenderNode,
        clip: BoundingBox,
        position: &NativeTextPosition,
        control: usize,
    ) {
        // 주소를 확인하지 못한 그림도 있다는 사실은 알린다.
        let Some(anchor) = self.anchor(position, control) else {
            self.limit(PageTextLimitation::InlineObjects);
            return;
        };
        let label = self.label(&anchor);
        self.push(kind, "object", anchor, label, node, clip);
    }

    /// `host`의 문단들에서 화면의 양식을 찾아 전달한다. 거짓이면 찾지 못했다.
    fn story_form(
        &mut self,
        node: &RenderNode,
        clip: BoundingBox,
        form: &FormObjectNode,
        host: &Host,
    ) -> bool {
        let found = self.control_in(host, form.para_index, form.control_index, |_, _, found| {
            draws(form, found).then_some(())
        });
        let Some((position, control, ())) = found else {
            return false;
        };
        self.form_region(node, clip, Some((position, control)));
        true
    }

    /// `host`의 문단들에서 화면의 표를 찾는다.
    fn table_in(&mut self, host: &Host, table: &TableNode) -> Option<(NativeTextPosition, u32)> {
        let core = self.core;
        let (paragraph, control) = (table.para_index?, table.control_index?);
        let (.., (position, control)) =
            self.control_in(host, paragraph, control, |position, control, _| {
                unwrapped_table(core, position.clone(), control, table)
            })?;
        Some((position, control.try_into().ok()?))
    }

    /// `host`의 문단에 놓인 글상자의 주소. 화면이 알려 준 자리가 글상자가 아니면 없다.
    fn textbox_in(&self, host: &Host, source: &CellContext) -> Option<Host> {
        let (own, paragraph) = innermost(source)?;
        let host = Host::below(host.at(paragraph)?, own.control_index, own.cell_index)?;
        resolve(self.core, &host.position).map(|_| host)
    }

    /// 캡션 줄이면 그 캡션의 문단 목록. 캡션을 단 개체는 `host`에 있고, `host`가 없으면 본문에 있다.
    fn caption_in(&self, host: Option<&Host>, line: &RenderNode) -> Option<Host> {
        let RenderNodeType::TextLine(node) = &line.node_type else {
            return None;
        };
        let context = line_context(line).map(|(_, context)| context);
        let paragraph = match (
            context.and_then(|context| context.path.last()),
            node.caption_owner,
        ) {
            (Some(own), _) => own.cell_para_index,
            (None, Some(owner)) => owner.caption_ordinal,
            _ => return None,
        };
        let (position, control) = match host {
            None => caption_owner(line)?,
            Some(host) => {
                let (paragraph, control) = match (context.and_then(innermost), node.caption_owner) {
                    (Some((own, paragraph)), owner)
                        if owner.is_some() || own.cell_index == TABLE_CAPTION_CELL_SENTINEL =>
                    {
                        (paragraph, own.control_index)
                    }
                    (None, Some(owner)) => (owner.para_idx, owner.control_idx),
                    _ => return None,
                };
                (host.at(paragraph)?, control)
            }
        };
        let cell = match resolve(self.core, &position)?
            .paragraph
            .controls
            .get(control)?
        {
            Control::Table(_) | Control::Shape(_) => TABLE_CAPTION_CELL_SENTINEL,
            _ => 0,
        };
        let host = Host::below(position, control, cell)?;
        // 캡션의 문단은 모두 순번 0으로 그린다.
        resolve(self.core, &host.position).map(|_| Host {
            drawn: Some((0, paragraph)),
            ..host
        })
    }

    /// 화면이 알려 준 자리의 컨트롤, 맞지 않으면 아직 쓰지 않은 첫 컨트롤.
    fn control_in<T>(
        &mut self,
        host: &Host,
        paragraph: usize,
        control: usize,
        accept: impl Fn(&NativeTextPosition, usize, &Control) -> Option<T>,
    ) -> Option<(NativeTextPosition, usize, T)> {
        let paragraph = host.paragraph(paragraph);
        let at = |paragraph: usize| {
            let mut position = host.position.clone();
            position.cell_path.last_mut()?.paragraph = u32::try_from(paragraph).ok()?;
            let found = resolve(self.core, &position)?.paragraph;
            Some((super::address_key(&position), position, found))
        };
        let free = |key: &String, index: usize| !self.used_controls.contains(&(key.clone(), index));
        let direct = at(paragraph).and_then(|(key, position, found)| {
            let value = accept(&position, control, found.controls.get(control)?)?;
            free(&key, control).then_some((key, position, control, value))
        });
        let (key, position, control, value) = direct.or_else(|| {
            (0..).map_while(at).find_map(|(key, position, found)| {
                let mut controls = found.controls.iter().enumerate();
                let (index, value) = controls.find_map(|(index, found)| {
                    Some((index, accept(&position, index, found)?))
                        .filter(|(index, _)| free(&key, *index))
                })?;
                Some((key, position, index, value))
            })
        })?;
        self.used_controls.insert((key, control));
        Some((position, control, value))
    }

    fn form(&mut self, node: &RenderNode, clip: BoundingBox, form: &FormObjectNode) {
        let own = |found: &Control| draws(form, found);
        // 셀 안 개체의 문단 순번은 가장 안쪽 셀 기준이다.
        let position = match self.cells.last() {
            Some((_, cell)) => {
                let mut position = cell.clone();
                if let (Some(last), Ok(paragraph)) = (
                    position.cell_path.last_mut(),
                    u32::try_from(form.para_index),
                ) {
                    last.paragraph = paragraph;
                }
                Some(position)
            }
            None => address(form.section_index, form.para_index, &[]),
        };
        let direct = position.filter(|position| {
            resolve(self.core, position)
                .and_then(|found| found.paragraph.controls.get(form.control_index))
                .is_some_and(own)
        });
        let found = match direct {
            Some(position) => {
                self.used_controls
                    .insert((super::address_key(&position), form.control_index));
                Some((position, form.control_index))
            }
            None => self.next_in_cell(&own),
        };
        self.form_region(node, clip, found);
    }

    fn form_region(
        &mut self,
        node: &RenderNode,
        clip: BoundingBox,
        found: Option<(NativeTextPosition, usize)>,
    ) {
        let anchor = found.and_then(|(position, control)| self.anchor(&position, control));
        let state = anchor.as_ref().and_then(|anchor| {
            match resolve(self.core, &anchor.position)?
                .paragraph
                .controls
                .get(anchor.control as usize)?
            {
                Control::Form(form) => Some(FormControlState::new(self.core.document(), form)),
                _ => None,
            }
        });
        let (Some(anchor), Some(state)) = (anchor, state) else {
            self.limit(PageTextLimitation::OtherControlSemantics);
            return;
        };
        self.text_bytes += state.text_bytes();
        if self.text_bytes > self.cap(MAX_PAGE_TEXT_BYTES) {
            self.limit(PageTextLimitation::TraversalLimit);
            return;
        }
        let label = self.label(&anchor);
        self.push(PageTextRegionKind::Form, "form", anchor, label, node, clip);
        if let Some(region) = self.items.last_mut() {
            if region.kind == PageTextRegionKind::Form && region.form.is_none() {
                region.form = Some(state);
            }
        }
    }

    /// 설명이 있을 때만 전달한다. 선과 장식 도형은 읽을 내용이 아니다.
    fn described(
        &mut self,
        kind: PageTextRegionKind,
        node: &RenderNode,
        clip: BoundingBox,
        position: &NativeTextPosition,
        control: usize,
    ) {
        let Some(anchor) = self.anchor(position, control) else {
            return;
        };
        if let Some(label) = self.label(&anchor) {
            self.push(kind, "object", anchor, Some(label), node, clip);
        }
    }

    fn push(
        &mut self,
        kind: PageTextRegionKind,
        name: &str,
        anchor: PageTextAnchor,
        label: Option<String>,
        node: &RenderNode,
        clip: BoundingBox,
    ) {
        if clip_box(node.bbox, clip).is_none() {
            return;
        }
        // 한 개체를 여러 노드로 그려도 한 번만 읽는다.
        let key = format!(
            "{name}:{}:k{}",
            super::address_key(&anchor.position),
            anchor.control
        );
        self.append(key, kind, Some(anchor), label, node, clip, Vec::new());
    }

    #[allow(clippy::too_many_arguments)]
    fn append(
        &mut self,
        key: String,
        kind: PageTextRegionKind,
        anchor: Option<PageTextAnchor>,
        label: Option<String>,
        node: &RenderNode,
        clip: BoundingBox,
        items: Vec<PageTextRegionItem>,
    ) {
        let bounds = clip_box(node.bbox, clip).map(native_bounds);
        if let Some(&index) = self.by_key.get(&key) {
            let region = &mut self.items[index];
            region.page_bounds.extend(bounds);
            region.items.extend(items);
            if self.record {
                region.ink.push(node.id);
            }
            return;
        }
        if self.items.len() == self.cap(MAX_PAGE_TEXT_REGIONS) {
            self.limit(PageTextLimitation::TraversalLimit);
            return;
        }
        self.by_key.insert(key.clone(), self.items.len());
        self.keys.insert(key.clone());
        self.items.push(PageTextRegion {
            kind,
            key,
            node_index: 0,
            anchor,
            label,
            form: None,
            items,
            page_bounds: bounds.into_iter().collect(),
            ink: if self.record {
                vec![node.id]
            } else {
                Vec::new()
            },
        });
    }

    /// 묶음 안의 여러 글상자는 같은 컨트롤을 소유하므로 순번으로 구분한다.
    fn unique(&self, name: &str, anchor: Option<&PageTextAnchor>) -> String {
        let base = anchor.map_or_else(
            || name.to_owned(),
            |anchor| {
                format!(
                    "{name}:{}:k{}",
                    super::address_key(&anchor.position),
                    anchor.control
                )
            },
        );
        (0..)
            .map(|index| format!("{base}:{index}"))
            .find(|key| !self.keys.contains(key))
            .expect("영역 수에는 상한이 있다")
    }

    fn limit(&mut self, limitation: PageTextLimitation) {
        if !self.limits.contains(&limitation) {
            self.limits.push(limitation);
        }
    }

    /// 모델에 있는 문단과 컨트롤인지 확인하고 글 안의 위치를 정한다.
    fn anchor(&mut self, position: &NativeTextPosition, control: usize) -> Option<PageTextAnchor> {
        if position.cell_path.len() > self.max_depth {
            self.limit(PageTextLimitation::DepthLimit);
            return None;
        }
        let resolved = resolve(self.core, position)?;
        let inline = resolved
            .paragraph
            .controls
            .get(control)?
            .is_logical_inline();
        let mut position = position.clone();
        position.scalar_offset =
            u32::try_from(inline_position(resolved.paragraph, control)?).ok()?;
        Some(PageTextAnchor {
            position,
            control: u32::try_from(control).ok()?,
            inline,
            cell_layouts: resolved.cell_layouts,
        })
    }

    fn label(&self, anchor: &PageTextAnchor) -> Option<String> {
        let resolved = resolve(self.core, &anchor.position)?;
        let common = match resolved.paragraph.controls.get(anchor.control as usize)? {
            Control::Table(table) => &table.common,
            Control::Picture(picture) => &picture.common,
            Control::Shape(shape) => shape.common(),
            Control::Equation(equation) => &equation.common,
            Control::Form(form) => {
                return author_description(&form.common).or_else(|| {
                    [&form.caption, &form.name]
                        .into_iter()
                        .map(|name| name.trim())
                        .find(|name| !name.is_empty())
                        .map(str::to_owned)
                })
            }
            _ => return None,
        };
        author_description(common)
    }

    /// 머리말·꼬리말, 글상자나 셀 안에 든 그림의 설명.
    fn embedded_label(&self, image: &crate::renderer::render_tree::ImageNode) -> Option<String> {
        let paragraphs = &self
            .core
            .document()
            .sections
            .get(image.section_index?)?
            .paragraphs;
        let mut paragraph = match (&image.header_footer_ref, &image.cell_context) {
            (Some(owner), None) => {
                let host = paragraphs.get(owner.outer_para_index)?;
                match host.controls.get(owner.outer_control_index)? {
                    Control::Header(header) => &header.paragraphs,
                    Control::Footer(footer) => &footer.paragraphs,
                    _ => return None,
                }
                .get(image.para_index?)?
            }
            (None, Some(cell)) => paragraphs.get(cell.parent_para_index)?,
            _ => return None,
        };
        for step in image.cell_context.iter().flat_map(|cell| &cell.path) {
            let paragraphs = match paragraph.controls.get(step.control_index)? {
                Control::Table(table) => &table.cells.get(step.cell_index)?.paragraphs,
                Control::Shape(shape) => &get_textbox_from_shape(shape)?.paragraphs,
                _ => return None,
            };
            paragraph = paragraphs.get(step.cell_para_index)?;
        }
        match paragraph.controls.get(image.control_index?)? {
            Control::Picture(picture) => author_description(&picture.common),
            _ => None,
        }
    }

    fn line_host(
        &self,
        fallback: impl FnOnce() -> Option<NativeTextPosition>,
    ) -> Option<NativeTextPosition> {
        match &self.line {
            Some((_, position)) => Some(position.clone()),
            None => fallback(),
        }
    }

    /// 렌더 노드가 개체 순번을 갖지 않는 셀 안에서도 문서 순서로 짝을 찾는다.
    fn matching_control(
        &mut self,
        host: Option<NativeTextPosition>,
        matches: impl Fn(&Control) -> bool,
    ) -> Option<(NativeTextPosition, usize)> {
        let host = host?;
        let key = super::address_key(&host);
        let control = resolve(self.core, &host)?
            .paragraph
            .controls
            .iter()
            .enumerate()
            .find(|(index, control)| {
                matches(control) && !self.used_controls.contains(&(key.clone(), *index))
            })?
            .0;
        self.used_controls.insert((key, control));
        Some((host, control))
    }

    /// 각주 영역의 글줄·표·글상자가 속한 각주.
    fn note_of(&self, node: &RenderNode) -> Option<Host> {
        let index = match (&node.node_type, &node.textbox_source) {
            (RenderNodeType::TextLine(line), _) => line.section_index?,
            (RenderNodeType::Table(table), _) => table.section_index?,
            (_, Some((index, _))) => *index,
            _ => return None,
        };
        self.notes.get(index)?.clone()
    }

    /// 영역에 그린 글을 그린 순서의 문단으로 묶는다.
    fn flatten(&mut self, root: &RenderNode, clip: BoundingBox) -> Vec<PageTextRegionItem> {
        let mut flat = Flat::default();
        let (max_work, max_bytes) = (
            self.cap(MAX_PAGE_TEXT_WORK_ITEMS),
            self.cap(MAX_PAGE_TEXT_BYTES),
        );
        // 양식을 찾을 문단 목록들. 글상자나 머리말에서 시작해 표의 칸을 만날 때마다 늘어난다.
        let mut hosts: Vec<Host> = self.story.iter().cloned().collect();
        let start = (!hosts.is_empty()).then_some(0);
        // (자식, 클립, 감싼 글줄, 문단 목록, 감싼 표)
        let mut pending = vec![(root, clip, None::<NodeId>, start, None)];
        while let Some((node, clip, line, host, table)) = pending.pop() {
            if !node.visible || node.editor_only {
                continue;
            }
            if self.work == max_work || self.text_bytes >= max_bytes {
                self.limit(PageTextLimitation::TraversalLimit);
                break;
            }
            self.work += 1;
            let mut inner = clip;
            let mut inner_line = line;
            let (mut inner_host, mut inner_table) = (host, table);
            if let Some(note) = self.note_of(node).filter(|_| host.is_none()) {
                hosts.push(note);
                inner_host = Some(hosts.len() - 1);
            }
            let in_body = node.id == root.id && self.notes.is_empty();
            if inner_host.is_some() || (in_body && !self.record) {
                if let Some(caption) = self.caption_in(inner_host.map(|at| &hosts[at]), node) {
                    hosts.push(caption);
                    inner_host = Some(hosts.len() - 1);
                }
            }
            if let (Some((_, source)), Some(at)) = (&node.textbox_source, inner_host) {
                inner_host = self.textbox_in(&hosts[at], source).map(|own| {
                    hosts.push(own);
                    hosts.len() - 1
                });
            }
            match &node.node_type {
                RenderNodeType::Table(own) => {
                    inner_table = inner_host.and_then(|host| self.table_in(&hosts[host], own));
                    inner_host = None;
                }
                RenderNodeType::TableCell(cell) => {
                    let found = inner_table.take().zip(cell.model_cell_index);
                    inner_host = found.map(|((mut position, control), cell)| {
                        position.cell_path.push(NativeCellPathEntry {
                            control,
                            cell,
                            paragraph: 0,
                        });
                        hosts.push(position.into());
                        hosts.len() - 1
                    });
                }
                _ => {}
            }
            match &node.node_type {
                RenderNodeType::TextLine(_) => inner_line = Some(node.id),
                RenderNodeType::TableCell(cell) if cell.clip => {
                    let Some(cell) = clip_box(clip, node.bbox) else {
                        continue;
                    };
                    inner = cell;
                }
                RenderNodeType::TextRun(run) if !is_editor_marker(run) => {
                    if let Some(bounds) = clip_box(node.bbox, clip) {
                        self.text_bytes += flat.run(run, line.unwrap_or(node.id), bounds);
                        flat.ink(self.record, node.id, run.section_index);
                    }
                }
                RenderNodeType::FootnoteMarker(marker) => {
                    if let Some(bounds) = clip_box(node.bbox, clip) {
                        self.text_bytes += flat.inline(&marker.text, line, bounds);
                        flat.ink(self.record, node.id, None);
                    }
                }
                RenderNodeType::Equation(equation) => {
                    if let Some(bounds) = clip_box(node.bbox, clip) {
                        let script = format!(" {} ", readable_script(&equation.script));
                        self.text_bytes += flat.inline(&script, line, bounds);
                        flat.ink(self.record, node.id, None);
                    }
                }
                // 주소를 아는 양식은 글상자나 머리말 바로 뒤에 따로 읽는다.
                RenderNodeType::FormObject(form)
                    if host.is_some_and(|host| self.story_form(node, clip, form, &hosts[host])) => {
                }
                RenderNodeType::FormObject(form) => {
                    // 바탕쪽처럼 주소가 없는 곳의 양식은 글만 읽고, 조작할 수 없음을 알린다.
                    self.limit(PageTextLimitation::OtherControlSemantics);
                    if let Some(bounds) = clip_box(node.bbox, clip) {
                        let text = [form.caption.trim(), form.display_or_text().trim()]
                            .into_iter()
                            .find(|text| !text.is_empty())
                            .unwrap_or_default();
                        self.text_bytes += flat.inline(&format!(" {text} "), line, bounds);
                        flat.ink(self.record, node.id, None);
                    }
                }
                RenderNodeType::Image(image)
                    if image.fill_mode.is_none() && image.control_index.is_some() =>
                {
                    if let Some(bounds) = clip_box(node.bbox, clip) {
                        flat.picture(self.embedded_label(image), bounds);
                        flat.ink(self.record, node.id, None);
                    }
                }
                _ => {}
            }
            pending.extend(
                node.children
                    .iter()
                    .rev()
                    .map(|child| (child, inner, inner_line, inner_host, inner_table.clone())),
            );
        }
        flat.finish()
    }
}

/// 이 주소의 표가 화면의 표인지 확인한다. 펼친 래퍼면 안쪽 표의 주소를 준다.
fn unwrapped_table(
    core: &DocumentCore,
    mut position: NativeTextPosition,
    mut control: usize,
    table: &TableNode,
) -> Option<(NativeTextPosition, usize)> {
    let found = resolve(core, &position)?.paragraph;
    let Control::Table(found) = found.controls.get(control)? else {
        return None;
    };
    let mut found = found.as_ref();
    // 펼친 투명 래퍼는 래퍼의 주소로 안쪽 표를 그린다. 칸의 글은 안쪽 주소를 쓴다.
    while (found.row_count, found.col_count) != (table.row_count, table.col_count) {
        let (1, 1, [cell]) = (found.row_count, found.col_count, found.cells.as_slice()) else {
            return None;
        };
        position.cell_path.push(NativeCellPathEntry {
            control: control.try_into().ok()?,
            cell: 0,
            paragraph: 0,
        });
        (control, found) = cell
            .paragraphs
            .first()?
            .controls
            .iter()
            .enumerate()
            .find_map(|(index, control)| match control {
                Control::Table(nested) => Some((index, nested.as_ref())),
                _ => None,
            })?;
    }
    (position.cell_path.len() <= NATIVE_CELL_PATH_MAX_DEPTH).then_some((position, control))
}

/// 양식을 찾을 문단 목록. 주소의 마지막 단계의 문단은 정해지지 않았다.
#[derive(Clone)]
struct Host {
    position: NativeTextPosition,
    /// 화면에 그린 문단 순번과 이 목록에서의 순번. 둘이 다를 때만 있다.
    drawn: Option<(usize, usize)>,
}

impl From<NativeTextPosition> for Host {
    fn from(position: NativeTextPosition) -> Self {
        Self {
            position,
            drawn: None,
        }
    }
}

impl Host {
    /// `position`의 문단에 놓인 컨트롤의 `cell`번째 문단 목록.
    fn below(mut position: NativeTextPosition, control: usize, cell: usize) -> Option<Self> {
        position.cell_path.push(NativeCellPathEntry {
            control: u32::try_from(control).ok()?,
            cell: u32::try_from(cell).ok()?,
            paragraph: 0,
        });
        (position.cell_path.len() <= NATIVE_CELL_PATH_MAX_DEPTH).then(|| position.into())
    }

    /// 표의 칸이나 글상자를 `steps`(칸, 문단, 컨트롤)만큼 지나 놓인 각주·미주.
    fn note(
        mut position: NativeTextPosition,
        mut control: usize,
        steps: impl Iterator<Item = (usize, usize, usize)>,
    ) -> Option<Self> {
        for (cell, paragraph, next) in steps {
            position = Self::below(position, control, cell)?.at(paragraph)?;
            control = next;
        }
        Self::below(position, control, 0)
    }

    /// 화면의 문단 순번을 이 목록의 순번으로 바꾼다. 머리말·바탕쪽·각주의 글줄은 거꾸로 센 값이다.
    fn paragraph(&self, drawn: usize) -> usize {
        const NOTE: usize = usize::MAX - 2000;
        match self.drawn {
            Some((from, to)) if from == drawn => to,
            _ if drawn >= usize::MAX - 1024 => usize::MAX - drawn,
            _ if (NOTE - 1024..=NOTE).contains(&drawn) => NOTE - drawn,
            _ => drawn,
        }
    }

    fn at(&self, drawn: usize) -> Option<NativeTextPosition> {
        let mut position = self.position.clone();
        position.cell_path.last_mut()?.paragraph = u32::try_from(self.paragraph(drawn)).ok()?;
        Some(position)
    }
}

/// 경로의 마지막 단계와 그 컨트롤이 놓인 문단.
fn innermost(context: &CellContext) -> Option<(&CellPathEntry, usize)> {
    let (own, outer) = context.path.split_last()?;
    let paragraph = (outer.last()).map_or(context.parent_para_index, |step| step.cell_para_index);
    Some((own, paragraph))
}

/// 캡션 안의 양식이면 캡션을 단 개체의 순서와 캡션 안의 순서로 나눈다.
fn caption_split(anchor: &PageTextAnchor) -> (Vec<u32>, Option<Vec<u32>>) {
    let mut owner: Vec<u32> = order(&anchor.position).chain([anchor.control]).collect();
    let path = &anchor.position.cell_path;
    let caption = (path.iter()).position(|step| step.cell as usize == TABLE_CAPTION_CELL_SENTINEL);
    let inside = caption.map(|step| owner.split_off(3 + 3 * step));
    (owner, inside)
}

fn draws(form: &FormObjectNode, control: &Control) -> bool {
    matches!(control, Control::Form(own)
        if own.form_type == form.form_type && own.name == form.name)
}

/// 같은 문단의 줄은 잇고, 줄 끝에서 그리지 않은 공백은 되살린다.
#[derive(Default)]
struct Flat {
    items: Vec<PageTextRegionItem>,
    owner: Option<(Owner, NodeId, Option<usize>)>,
}

#[derive(PartialEq)]
enum Owner {
    Line(NodeId),
    Paragraph(Option<usize>, usize, Vec<(usize, usize, usize)>),
}

impl Flat {
    fn run(&mut self, run: &TextRunNode, line: NodeId, bounds: BoundingBox) -> usize {
        let text = run.display_or_text();
        let owner = match (run.para_index, &run.cell_context) {
            (_, Some(cell)) => Owner::Paragraph(
                run.section_index,
                cell.parent_para_index,
                cell.path
                    .iter()
                    .map(|step| (step.control_index, step.cell_index, step.cell_para_index))
                    .collect(),
            ),
            (Some(paragraph), None) => Owner::Paragraph(run.section_index, paragraph, Vec::new()),
            (None, None) => Owner::Line(line),
        };
        let end = run.char_start.map(|start| start + run.logical_char_count());
        let same = self
            .owner
            .as_ref()
            .is_some_and(|(current, at, _)| *current == owner || *at == line);
        if same {
            let (at, last_end) = self
                .owner
                .as_ref()
                .map_or((line, None), |(_, at, end)| (*at, *end));
            // 줄이 바뀌면서 비는 글자는 줄 끝에 그리지 않은 공백이다.
            if at != line
                && matches!((run.char_start, last_end), (Some(start), Some(end)) if start > end)
            {
                self.text().push(' ');
            }
            let last_end = end.or(last_end);
            self.owner = Some((owner, line, last_end));
        } else {
            self.start(PageTextRegionItemKind::Paragraph);
            self.owner = Some((owner, line, end));
        }
        self.text().push_str(text);
        self.bounds(bounds);
        text.len()
    }

    fn inline(&mut self, text: &str, line: Option<NodeId>, bounds: BoundingBox) -> usize {
        let joined =
            line.is_some_and(|line| self.owner.as_ref().is_some_and(|(_, at, _)| *at == line));
        if !joined {
            self.start(PageTextRegionItemKind::Paragraph);
            self.owner = line.map(|line| (Owner::Line(line), line, None));
        }
        self.text().push_str(text);
        self.bounds(bounds);
        text.len()
    }

    fn picture(&mut self, label: Option<String>, bounds: BoundingBox) {
        self.start(PageTextRegionItemKind::Picture);
        *self.text() = label.unwrap_or_default();
        self.bounds(bounds);
        self.owner = None;
    }

    fn start(&mut self, kind: PageTextRegionItemKind) {
        self.items.push(PageTextRegionItem {
            kind,
            text: String::new(),
            page_bounds: Vec::new(),
            ink: Vec::new(),
            note: None,
        });
    }

    fn ink(&mut self, record: bool, node: NodeId, note: Option<usize>) {
        if let (true, Some(item)) = (record, self.items.last_mut()) {
            item.ink.push(node);
            item.note = item.note.or(note);
        }
    }

    fn text(&mut self) -> &mut String {
        &mut self.items.last_mut().expect("시작한 문단이 있다").text
    }

    fn bounds(&mut self, bounds: BoundingBox) {
        if let Some(item) = self.items.last_mut() {
            item.page_bounds.push(native_bounds(bounds));
        }
    }

    fn finish(mut self) -> Vec<PageTextRegionItem> {
        for item in &mut self.items {
            let trimmed = item.text.trim();
            if trimmed.len() != item.text.len() {
                item.text = trimmed.to_owned();
            }
        }
        self.items
            .retain(|item| item.kind == PageTextRegionItemKind::Picture || !item.text.is_empty());
        self.items
    }
}

/// 수식 스크립트에서 간격만 뜻하는 `·~를 뺀다. 나머지는 작성자가 쓴 그대로다.
fn readable_script(script: &str) -> String {
    script
        .split(|character: char| character.is_whitespace() || matches!(character, '`' | '~'))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// 누름틀 경계와 조판부호는 편집 보조 표시다.
fn is_editor_marker(run: &TextRunNode) -> bool {
    run.char_start.is_none() && matches!(run.field_marker, FieldMarkerType::ShapeMarker(_))
}

fn contents(node: &RenderNode) -> (bool, bool) {
    let (mut picture, mut text) = (false, false);
    let mut pending = vec![node];
    while let Some(node) = pending.pop() {
        match &node.node_type {
            RenderNodeType::Image(image) => picture |= image.fill_mode.is_none(),
            RenderNodeType::TextBox => text = true,
            _ => {}
        }
        pending.extend(&node.children);
    }
    (picture, text)
}

/// 글줄이 속한 문단. 글자 주소가 있는 run으로만 정한다.
fn line_address(line: &RenderNode) -> Option<NativeTextPosition> {
    line.children.iter().find_map(|child| {
        let RenderNodeType::TextRun(run) = &child.node_type else {
            return None;
        };
        super::text_position(
            run.section_index?,
            run.para_index,
            run.cell_context.as_ref(),
        )
    })
}

/// 글줄의 글이 놓인 구역과 셀 경로.
fn line_context(line: &RenderNode) -> Option<(usize, &CellContext)> {
    line.children
        .iter()
        .find_map(|child| match &child.node_type {
            RenderNodeType::TextRun(run) => Some((run.section_index?, run.cell_context.as_ref()?)),
            _ => None,
        })
}

/// 캡션 줄이면 캡션을 소유한 문단과 컨트롤.
fn caption_owner(line: &RenderNode) -> Option<(NativeTextPosition, usize)> {
    let RenderNodeType::TextLine(node) = &line.node_type else {
        return None;
    };
    if let Some((section, cell)) = line_context(line) {
        let (last, host) = cell.path.split_last()?;
        if node.caption_owner.is_some() || last.cell_index == TABLE_CAPTION_CELL_SENTINEL {
            let position = address(section, cell.parent_para_index, host)?;
            return Some((position, last.control_index));
        }
        return None;
    }
    let owner = node.caption_owner?;
    Some((
        address(owner.sec_idx, owner.para_idx, &[])?,
        owner.control_idx,
    ))
}

fn address(section: usize, paragraph: usize, path: &[CellPathEntry]) -> Option<NativeTextPosition> {
    if path.len() > NATIVE_CELL_PATH_MAX_DEPTH {
        return None;
    }
    Some(NativeTextPosition {
        section: u32::try_from(section).ok()?,
        paragraph: u32::try_from(paragraph).ok()?,
        inline_affinity: 0,
        scalar_offset: 0,
        cell_path: path
            .iter()
            .map(|step| {
                Some(NativeCellPathEntry {
                    control: u32::try_from(step.control_index).ok()?,
                    cell: u32::try_from(step.cell_index).ok()?,
                    paragraph: u32::try_from(step.cell_para_index).ok()?,
                })
            })
            .collect::<Option<_>>()?,
    })
}

fn native_bounds(bounds: BoundingBox) -> NativeInteractionBounds {
    NativeInteractionBounds {
        x: bounds.x,
        y: bounds.y,
        width: bounds.width,
        height: bounds.height,
    }
}

/// 작성자가 쓴 설명만 남긴다. 한글은 개체를 만들 때 종류와 원본 파일 정보를 설명으로 채운다.
pub(crate) fn author_description(common: &CommonObjAttr) -> Option<String> {
    author_text(&common.description)
}

/// 저장된 설명에서 작성자가 쓴 부분.
pub(crate) fn author_text(description: &str) -> Option<String> {
    const GENERATED: [&str; 14] = [
        "그림입니다.",
        "수식입니다.",
        "표입니다.",
        "선입니다.",
        "사각형입니다.",
        "타원입니다.",
        "호입니다.",
        "다각형입니다.",
        "곡선입니다.",
        "글상자입니다.",
        "묶음 개체입니다.",
        "개체 연결선입니다.",
        "곡선 연결선입니다.",
        "Equation",
    ];
    const METADATA: [&str; 7] = [
        "원본 그림의 이름",
        "원본 그림의 크기",
        "그림의 이름",
        "그림의 크기",
        "프로그램 이름",
        "사진 찍은 날짜",
        "개체 형식은",
    ];
    if description.len() > 16_384 {
        return None;
    }
    let mut lines = Vec::new();
    for line in description.split(['\r', '\n']) {
        let line = line.trim();
        if METADATA.iter().any(|name| line.starts_with(name)) {
            // 파일 정보 뒤에는 카메라 이름 같은 자동 항목만 이어진다.
            break;
        }
        if is_file_path(line) {
            continue;
        }
        if !line.is_empty()
            && !GENERATED.contains(&line)
            && !is_generated_english(line)
            && line != "OLE 개체입니다."
        {
            lines.push(line);
        }
    }
    let text: String = lines
        .join(" ")
        .chars()
        .filter(|character| !character.is_control())
        .collect();
    (!text.is_empty()).then_some(text)
}

/// 영문판이 채우는 `This is Picture.` 꼴. 작성자가 쓴 문장은 낱말이 더 이어진다.
fn is_generated_english(line: &str) -> bool {
    let mut words = line.split_whitespace();
    words.next() == Some("This")
        && words.next() == Some("is")
        && words.next().is_some_and(|kind| kind.ends_with('.'))
        && words.next().is_none()
}

/// 원본 파일의 경로는 설명이 아니고, 작성자 컴퓨터의 폴더 이름을 드러낼 수 있다.
fn is_file_path(line: &str) -> bool {
    line.starts_with('/')
        || line.starts_with("\\\\")
        || line.contains(":\\")
        || line.to_ascii_lowercase().contains("file:")
}
