//! 쪽별 읽기 순서를 PDF 구조 트리로 엮는다.
//!
//! 순서와 의미는 화면의 보조 기술이 읽는 것과 같은 수집기가 정한다. 연속한 쪽에 걸친 문단·표·칸은
//! 한 요소로 잇고, 다시 그린 제목행과 머리말·꼬리말은 꾸밈으로 표시해 한 번만 읽게 한다. 의미를
//! 정하지 못한 글과 그림은 꾸밈으로 숨기지 않고 표시 없이 둔다. 검사 도구가 찾을 수 있어야 한다.

use std::collections::{HashMap, HashSet};
use std::ffi::CString;

use super::regions::{
    PageTextAnchor, PageTextRegion, PageTextRegionItem, PageTextRegionItemKind, PageTextRegionKind,
    PageTextStructure,
};
use super::{address_key, resolve, PageParagraph, PageParagraphs};
use crate::document_core::native_interaction::{NativeTextPosition, NATIVE_CELL_PATH_MAX_DEPTH};
use crate::document_core::queries::form_control::{FormControlState, FormControlType};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::{control::Control, paragraph::Paragraph, style::HeadType};
use crate::paint::RenderProfile;
use crate::renderer::hyperlinks::{
    exported_destinations, missing_destination, PdfLink, PdfNamedDestination,
};
use crate::renderer::pdf_outline::structure::{
    artifact, element_id, PdfAttribute, PdfElement, PdfPageTags, PdfStructure, PdfTagOmissions,
};
use crate::renderer::pdf_outline::{select_outline, PdfOutlineEntry};
use crate::renderer::render_tree::{BoundingBox, NodeId, RenderNode, RenderNodeType};

const DOCUMENT: usize = 0;
/// `H7` 이상은 PDF 표준 요소가 아니다.
const MAX_HEADING_DEPTH: usize = 6;

struct List {
    level: u8,
    element: usize,
    body: usize,
}

struct TaggedInk {
    node: NodeId,
    element: usize,
    bounds: BoundingBox,
    text: String,
}

pub(crate) struct PdfStructureBuilder<'a> {
    core: &'a DocumentCore,
    profile: RenderProfile,
    elements: Vec<PdfElement>,
    /// 표의 행과 칸을 모델 순서로 세우는 값.
    order: Vec<u32>,
    drawn: Vec<bool>,
    pages: Vec<PdfPageTags>,
    links: Vec<Vec<PdfLink>>,
    /// 연속한 쪽에서 이어 쓰는 주소별 요소.
    open: HashMap<String, usize>,
    lists: HashMap<usize, Vec<List>>,
    /// 목록 문단의 `LBody`. 그 문단에 놓인 개체도 여기에 든다.
    bodies: HashMap<String, usize>,
    /// 앞쪽까지 내보낸 문단 글의 끝.
    emitted: HashMap<String, usize>,
    headings: Vec<(String, usize)>,
    /// 칸과 처음 그린 쪽, 그 가운데 위치.
    cells: Vec<(usize, usize, f32, f32)>,
    placed_cells: HashSet<usize>,
    last_page: Option<u32>,
    korean: bool,
    omissions: PdfTagOmissions,
}

impl<'a> PdfStructureBuilder<'a> {
    pub(crate) fn new(core: &'a DocumentCore, profile: RenderProfile) -> Self {
        let mut builder = Self {
            core,
            profile,
            elements: Vec::new(),
            order: Vec::new(),
            drawn: Vec::new(),
            pages: Vec::new(),
            links: Vec::new(),
            open: HashMap::new(),
            lists: HashMap::new(),
            bodies: HashMap::new(),
            emitted: HashMap::new(),
            headings: Vec::new(),
            cells: Vec::new(),
            placed_cells: HashSet::new(),
            last_page: None,
            korean: false,
            omissions: PdfTagOmissions::default(),
        };
        builder.create("Document");
        builder
    }

    /// 출력 순서대로 한 쪽을 더한다. `links`는 그 쪽에 쓸 링크다.
    pub(crate) fn page(&mut self, page: u32, links: &[PdfLink]) -> Result<(), HwpError> {
        if self.last_page.and_then(|last| last.checked_add(1)) != Some(page) {
            self.open.clear();
            self.lists.clear();
            self.bodies.clear();
            self.emitted.clear();
        }
        self.last_page = Some(page);
        let core = self.core;
        core.with_profile_page_tree(page, self.profile, |tree| {
            let mut found =
                PageParagraphs::collect(core, tree, Some(NATIVE_CELL_PATH_MAX_DEPTH), None);
            self.omissions.limited_pages += usize::from(found.limited);
            let mut nodes: HashMap<NodeId, i32> = found
                .hidden
                .iter()
                .map(|node| (*node, artifact::LAYOUT))
                .collect();
            let mut inks = Vec::new();
            let regions = std::mem::take(&mut found.regions);
            let mut regions = regions.iter().peekable();
            for (index, item) in found.items.iter().enumerate() {
                while let Some(region) = regions.next_if(|region| region.node_index <= index) {
                    self.region(region, &mut nodes);
                }
                self.paragraph(item, &mut nodes, &mut inks);
            }
            for region in regions {
                self.region(region, &mut nodes);
            }
            let output = self.pages.len();
            for cell in &found.cells {
                self.cell(&cell.position, cell.bounds, output);
            }
            let links_on_page = self.link(links, &inks, &mut nodes);
            inherit(&tree.root, &mut nodes);
            self.pages.push(PdfPageTags {
                nodes,
                blanks: Vec::new(),
                links: links_on_page,
            });
            self.links.push(links.to_vec());
            Ok(())
        })
    }

    pub(crate) fn finish(
        mut self,
        outline: &[PdfOutlineEntry],
        destinations: &[Vec<PdfNamedDestination>],
    ) -> PdfStructure {
        // 여러 번 고른 쪽의 제목은 처음 한 번만 제목이다.
        let mut headings = HashMap::new();
        for (key, element) in self.headings.drain(..) {
            headings.entry(key).or_insert(element);
        }
        let selected = select_outline(outline, |entry| {
            entry.request_index?;
            Some((entry, *headings.get(&outline_key(entry))?))
        });
        let mut depths = vec![0];
        for (parent, (entry, element)) in &selected {
            let depth = depths[*parent] + 1;
            depths.push(depth);
            self.elements[*element].role =
                ["H1", "H2", "H3", "H4", "H5", "H6"][depth.min(MAX_HEADING_DEPTH) - 1];
            self.elements[*element].alt = Some(entry.title.clone());
        }

        for index in 0..self.elements.len() {
            if matches!(self.elements[index].role, "Table" | "TR") {
                let mut children: Vec<usize> = std::mem::take(&mut self.elements[index].children);
                children.sort_by_key(|child| self.order[*child]);
                self.elements[index].children = children;
            }
        }
        for &(cell, page, x, y) in &self.cells {
            if !self.has_content(cell) {
                self.pages[page].blanks.push((element_id(cell), x, y));
            }
        }

        // 목적지가 없는 링크는 기록기가 빼므로 글만 남긴다.
        let (_, names) = exported_destinations(destinations, 0..self.pages.len());
        for (page, links) in self.pages.iter().zip(&self.links) {
            for (id, link) in page.links.iter().zip(links) {
                if let (Some(id), Some(_)) = (id, missing_destination(link, &names)) {
                    self.elements[*id as usize - 1].role = "Span";
                } else if let Some(id) = id {
                    // 글이 없는 링크는 갈 곳을 알린다.
                    let contents = &mut self.elements[*id as usize - 1].contents;
                    let text = contents.take().unwrap_or_default();
                    let text = text.trim();
                    let target = link.uri.strip_prefix('#').unwrap_or(&link.uri);
                    *contents = Some(if text.is_empty() { target } else { text }.to_owned());
                }
            }
        }
        let title = self
            .core
            .document_summary()
            .title
            .filter(|title| !title.trim().is_empty())
            .or_else(|| selected.first().map(|(_, (entry, _))| entry.title.clone()));
        PdfStructure {
            headings: !selected.is_empty(),
            elements: self.elements,
            pages: self.pages,
            language: self.korean.then_some("ko-KR"),
            title,
            omissions: self.omissions,
        }
    }

    fn create(&mut self, role: &'static str) -> usize {
        self.elements.push(PdfElement {
            role,
            ..Default::default()
        });
        self.order.push(0);
        self.drawn.push(false);
        self.elements.len() - 1
    }

    fn append(&mut self, parent: usize, role: &'static str) -> usize {
        let element = self.create(role);
        self.elements[parent].children.push(element);
        element
    }

    /// 설명이 없는 개체는 도형으로 그렸어도 꾸밈이라고 하지 않는다.
    fn omit(&mut self, ink: &[NodeId], nodes: &mut HashMap<NodeId, i32>) {
        self.omissions.undescribed += 1;
        let page = self.last_page.unwrap_or(0).saturating_add(1);
        if !self.omissions.undescribed_pages.contains(&page) {
            self.omissions.undescribed_pages.push(page);
        }
        nodes.extend(ink.iter().map(|node| (*node, 0)));
    }

    fn see(&mut self, text: &str) {
        self.korean = self.korean || text.chars().any(|c| ('가'..='힣').contains(&c));
    }

    /// 참조하는 깊이는 셀 경로의 상한으로 제한된다.
    fn has_content(&self, element: usize) -> bool {
        self.drawn[element]
            || self.elements[element]
                .children
                .iter()
                .any(|child| self.has_content(*child))
    }

    fn mark(&mut self, nodes: &mut HashMap<NodeId, i32>, node: NodeId, element: usize) {
        nodes.insert(node, element_id(element));
        self.drawn[element] = true;
    }

    /// 주소의 셀을 담는 요소. 문단에 직접 놓인 개체는 문단의 목록 본문이나 바깥 요소에 든다.
    fn container(&mut self, position: &NativeTextPosition) -> usize {
        let mut host = position.clone();
        let steps = std::mem::take(&mut host.cell_path);
        let mut parent = DOCUMENT;
        for step in steps {
            let base = self.host(&host, parent);
            let table_key = control_key(&host, step.control);
            let table = match self.open.get(&table_key) {
                Some(table) => *table,
                None => {
                    let table = self.append(base, "Table");
                    self.open.insert(table_key.clone(), table);
                    table
                }
            };
            let cell_key = format!("{table_key}:c{}", step.cell);
            host.cell_path.push(step);
            parent = match self.open.get(&cell_key) {
                Some(cell) => *cell,
                None => {
                    let cell = self.table_cell(&host, table, &table_key);
                    self.open.insert(cell_key, cell);
                    cell
                }
            };
        }
        parent
    }

    fn host(&self, position: &NativeTextPosition, container: usize) -> usize {
        self.bodies
            .get(&address_key(position))
            .copied()
            .unwrap_or(container)
    }

    fn table_cell(&mut self, position: &NativeTextPosition, table: usize, key: &str) -> usize {
        let mut at = position.clone();
        let model = at.cell_path.pop().and_then(|step| {
            let owner = resolve(self.core, &at)?.paragraph;
            let Control::Table(table) = owner.controls.get(step.control as usize)? else {
                return None;
            };
            let cell = table.cells.get(step.cell as usize)?;
            let header_row = table
                .cells
                .iter()
                .filter(|other| other.row == cell.row)
                .all(|other| other.is_header);
            Some((
                cell.row,
                cell.col,
                cell.row_span,
                cell.col_span,
                cell.is_header,
                header_row,
            ))
        });
        let (row, column, row_span, column_span, header, header_row) =
            model.unwrap_or((u16::MAX, u16::MAX, 1, 1, false, false));
        let row_key = format!("{key}:r{row}");
        let line = match self.open.get(&row_key) {
            Some(line) => *line,
            None => {
                let line = self.append(table, "TR");
                self.order[line] = u32::from(row) + 1;
                self.open.insert(row_key, line);
                line
            }
        };
        let cell = self.append(line, if header { "TH" } else { "TD" });
        self.order[cell] = u32::from(column);
        let attributes = &mut self.elements[cell].attributes;
        if header {
            let scope = if row == 0 || header_row {
                "Column"
            } else {
                "Row"
            };
            attributes.push(PdfAttribute::Name("Table", "Scope", scope));
        }
        if row_span > 1 {
            attributes.push(PdfAttribute::Int("Table", "RowSpan", row_span.into()));
        }
        if column_span > 1 {
            attributes.push(PdfAttribute::Int("Table", "ColSpan", column_span.into()));
        }
        cell
    }

    /// 글이 없어 수집기가 문단으로 세지 않은 칸도 자리를 지킨다.
    fn cell(&mut self, position: &NativeTextPosition, bounds: BoundingBox, page: usize) {
        let Some((step, host)) = position.cell_path.split_last() else {
            return;
        };
        let mut at = position.clone();
        at.cell_path = host.to_vec();
        let table_key = control_key(&at, step.control);
        // 읽을 것이 하나도 없는 표는 칸을 만들지 않는다.
        if !self.open.contains_key(&table_key) {
            return;
        }
        let cell = self.container(position);
        if self.placed_cells.insert(cell) {
            self.cells.push((
                cell,
                page,
                (bounds.x + bounds.width / 2.0) as f32,
                (bounds.y + bounds.height / 2.0) as f32,
            ));
        }
    }

    fn paragraph(
        &mut self,
        item: &PageParagraph,
        nodes: &mut HashMap<NodeId, i32>,
        inks: &mut Vec<TaggedInk>,
    ) {
        let core = self.core;
        let Some(resolved) = resolve(core, &item.position) else {
            return;
        };
        let key = address_key(&item.position);
        let blank = item.ink.iter().all(|ink| ink.blank);
        let continued = self.open.get(&key).copied();
        let mut label = None;
        let element = match continued {
            Some(element) => element,
            None => {
                let container = self.container(&item.position);
                if blank {
                    let element = self.append(container, "P");
                    self.open.insert(key.clone(), element);
                    element
                } else {
                    let structure = PageTextStructure::new(core, resolved.paragraph, None);
                    let element = if let Some(level) = structure.list_level {
                        let (element, own) =
                            self.list_item(container, level, resolved.paragraph, &key);
                        label = Some(own);
                        element
                    } else {
                        self.lists.remove(&container);
                        let element = self.append(container, "P");
                        if structure.heading_level.is_some() {
                            self.headings.push((key.clone(), element));
                        }
                        element
                    };
                    self.open.insert(key.clone(), element);
                    element
                }
            }
        };
        self.see(&resolved.paragraph.text);

        // 앞쪽에 이미 나온 글을 다시 그렸으면 반복한 제목행이다.
        let before = continued.and_then(|_| self.emitted.get(&key).copied());
        let repeated = |start: usize| before.is_some_and(|end| start < end);
        let again = before.is_some()
            && (item
                .ink
                .iter()
                .any(|ink| ink.span.is_some_and(|(start, _)| repeated(start)))
                || (label.is_none() && self.bodies.contains_key(&key)));
        let mut end = before.unwrap_or(0);
        for ink in &item.ink {
            let target = match ink.span {
                Some((start, stop)) => {
                    end = end.max(stop);
                    if repeated(start) {
                        None
                    } else {
                        Some(element)
                    }
                }
                None if again => None,
                // 글머리표 하나만 목록 표지다. 나머지는 주소를 잃은 본문이다.
                None => Some(label.take().unwrap_or(element)),
            };
            let Some(target) = target else {
                nodes.insert(ink.node, artifact::PAGINATION);
                continue;
            };
            nodes.insert(ink.node, element_id(target));
            if !ink.blank {
                self.drawn[target] = true;
                if let Some(bounds) = ink.bounds {
                    let (start, stop) = ink.span.unwrap_or_default();
                    let text = resolved.paragraph.text.chars();
                    let text = text.skip(start).take(stop.saturating_sub(start));
                    inks.push(TaggedInk {
                        text: text.collect(),
                        node: ink.node,
                        element: target,
                        bounds,
                    });
                }
            }
        }
        self.emitted.insert(key, end);
    }

    /// 목록 문단의 글과 표지를 담을 요소.
    fn list_item(
        &mut self,
        container: usize,
        level: u8,
        paragraph: &Paragraph,
        key: &str,
    ) -> (usize, usize) {
        let mut stack = self.lists.remove(&container).unwrap_or_default();
        while stack.last().is_some_and(|list| list.level > level) {
            stack.pop();
        }
        if stack.last().is_none_or(|list| list.level < level) {
            let parent = stack.last().map_or(container, |list| list.body);
            let element = self.append(parent, "L");
            let shape = paragraph.para_shape_id as usize;
            let number = self
                .core
                .document()
                .doc_info
                .para_shapes
                .get(shape)
                .is_some_and(|shape| shape.head_type == HeadType::Number);
            let style = if number { "Decimal" } else { "Disc" };
            self.elements[element].attributes.push(PdfAttribute::Name(
                "List",
                "ListNumbering",
                style,
            ));
            stack.push(List {
                level,
                element,
                body: element,
            });
        }
        let list = stack.last_mut().expect("바로 위에서 넣었다");
        let item = self.append(list.element, "LI");
        let label = self.append(item, "Lbl");
        let body = self.append(item, "LBody");
        list.body = body;
        self.lists.insert(container, stack);
        self.bodies.insert(key.to_owned(), body);
        (self.append(body, "P"), label)
    }

    fn region(&mut self, region: &PageTextRegion, nodes: &mut HashMap<NodeId, i32>) {
        use PageTextRegionKind as Kind;
        let texts = region.items.iter().map(|item| item.text.as_str());
        for text in region.label.as_deref().into_iter().chain(texts) {
            self.see(text);
        }
        match region.kind {
            // 노드 종류만으로 꾸밈임을 안다. `inherit`가 표시한다.
            Kind::MasterPage | Kind::Header | Kind::Footer => return,
            Kind::Footnotes => return self.footnotes(&region.items, nodes),
            Kind::Endnotes => {
                let section = self.append(DOCUMENT, "Sect");
                return self.items(section, &region.items, nodes);
            }
            _ => {}
        }
        let Some(anchor) = &region.anchor else {
            // 주소를 모르는 글상자도 글은 읽는다.
            let group = self.append(DOCUMENT, "Div");
            return self.items(group, &region.items, nodes);
        };
        if let Some(element) = self.open.get(&region.key).copied() {
            if self.repeats(anchor) {
                let again = region.items.iter().flat_map(|item| &item.ink);
                nodes.extend(
                    region
                        .ink
                        .iter()
                        .chain(again)
                        .map(|node| (*node, artifact::PAGINATION)),
                );
            } else if region.items.is_empty() {
                for node in &region.ink {
                    self.mark(nodes, *node, element);
                }
            } else {
                self.items(element, &region.items, nodes);
            }
            return;
        }

        let label = region.label.as_deref().map(str::trim);
        let label = label.filter(|label| !label.is_empty()).map(str::to_owned);
        let role = match region.kind {
            Kind::Table => {
                self.describe_table(anchor, label);
                return;
            }
            Kind::NoteReference => "Reference",
            Kind::TextBox => "Div",
            Kind::Caption => "Caption",
            Kind::Equation => "Formula",
            Kind::Form => "Form",
            _ => "Figure",
        };
        if label.is_none() && matches!(role, "Figure" | "Formula") {
            self.omit(&region.ink, nodes);
            return;
        }
        let container = self.container(&anchor.position);
        let element = match role {
            "Caption" => {
                if resolve(self.core, &anchor.position).is_some_and(|found| {
                    matches!(
                        found.paragraph.controls.get(anchor.control as usize),
                        Some(Control::Table(_))
                    )
                }) {
                    self.describe_table(anchor, None);
                }
                let table = self
                    .open
                    .get(&control_key(&anchor.position, anchor.control));
                match table.copied() {
                    // 순서 값 0은 모든 행보다 앞이다.
                    Some(table) => self.append(table, role),
                    None => self.append(self.host(&anchor.position, container), role),
                }
            }
            "Div" => self.append(self.host(&anchor.position, container), role),
            _ => {
                let paragraph = self.open.get(&address_key(&anchor.position)).copied();
                let parent = paragraph
                    .filter(|_| anchor.inline || role == "Reference")
                    .unwrap_or_else(|| self.host(&anchor.position, container));
                self.append(parent, role)
            }
        };
        self.open.insert(region.key.clone(), element);
        if !region.items.is_empty() {
            return self.items(element, &region.items, nodes);
        }
        match role {
            "Figure" | "Formula" => self.elements[element].alt = label,
            "Form" => {
                self.elements[element].attributes = region
                    .form
                    .as_ref()
                    .map(|form| form_attributes(form, label))
                    .unwrap_or_default();
            }
            _ => {}
        }
        for node in &region.ink {
            self.mark(nodes, *node, element);
        }
    }

    /// 앞쪽에 이미 나온 제목행 칸에 든 개체인지.
    fn repeats(&self, anchor: &PageTextAnchor) -> bool {
        resolve(self.core, &anchor.position).is_some_and(|found| found.in_repeatable_header)
    }

    fn describe_table(&mut self, anchor: &PageTextAnchor, label: Option<String>) {
        let key = control_key(&anchor.position, anchor.control);
        if self.open.contains_key(&key) {
            return;
        }
        let container = self.container(&anchor.position);
        let parent = self.host(&anchor.position, container);
        let table = self.append(parent, "Table");
        self.open.insert(key, table);
        if let Some(summary) = label.and_then(|label| CString::new(label).ok()) {
            self.elements[table]
                .attributes
                .push(PdfAttribute::Text("Table", "Summary", summary));
        }
    }

    fn footnotes(&mut self, items: &[PageTextRegionItem], nodes: &mut HashMap<NodeId, i32>) {
        let mut rest = items;
        while let Some(first) = rest.first() {
            let count = rest
                .iter()
                .take_while(|item| item.note.is_none() || item.note == first.note)
                .count()
                .max(1);
            let (own, after) = rest.split_at(count);
            let note = self.append(DOCUMENT, "Note");
            self.elements[note]
                .attributes
                .push(PdfAttribute::Identified);
            self.items(note, own, nodes);
            rest = after;
        }
    }

    fn items(
        &mut self,
        parent: usize,
        items: &[PageTextRegionItem],
        nodes: &mut HashMap<NodeId, i32>,
    ) {
        for item in items {
            let element = match item.kind {
                PageTextRegionItemKind::Paragraph => self.append(parent, "P"),
                PageTextRegionItemKind::Picture if item.text.is_empty() => {
                    self.omit(&item.ink, nodes);
                    continue;
                }
                PageTextRegionItemKind::Picture => {
                    let figure = self.append(parent, "Figure");
                    self.elements[figure].alt = Some(item.text.clone());
                    figure
                }
            };
            for node in &item.ink {
                self.mark(nodes, *node, element);
            }
        }
    }

    /// 링크 사각형 안의 글을 그 문단의 `Link`로 옮긴다.
    fn link(
        &mut self,
        links: &[PdfLink],
        inks: &[TaggedInk],
        nodes: &mut HashMap<NodeId, i32>,
    ) -> Vec<Option<i32>> {
        const SLACK: f64 = 1.0;
        let mut found: Vec<Option<i32>> = Vec::with_capacity(links.len());
        let mut last: Option<(usize, usize)> = None;
        for (index, link) in links.iter().enumerate() {
            let r = link.rect;
            let inside: Vec<_> = inks
                .iter()
                .filter(|ink| {
                    let (b, middle) = (ink.bounds, ink.bounds.y + ink.bounds.height / 2.0);
                    b.x >= r.x - SLACK
                        && b.x + b.width <= r.x + r.width + SLACK
                        && (r.y..=r.y + r.height).contains(&middle)
                })
                .collect();
            let parent = inside.first().map_or(DOCUMENT, |ink| ink.element);
            // 줄이 바뀐 링크는 사각형이 여럿이어도 한 링크다.
            let element = match last {
                Some((owner, element))
                    if owner == parent
                        && parent != DOCUMENT
                        && links[index - 1].uri == link.uri =>
                {
                    element
                }
                _ => self.append(parent, "Link"),
            };
            last = Some((parent, element));
            for ink in inside.iter().filter(|ink| ink.element == parent) {
                self.mark(nodes, ink.node, element);
                self.elements[element]
                    .contents
                    .get_or_insert_default()
                    .push_str(&ink.text);
            }
            found.push(Some(element_id(element)));
        }
        found
    }
}

fn control_key(position: &NativeTextPosition, control: u32) -> String {
    format!("{}:t{control}", address_key(position))
}

fn outline_key(entry: &PdfOutlineEntry) -> String {
    use std::fmt::Write;
    let mut key = format!("s{}:p{}", entry.section, entry.paragraph);
    for (control, cell, paragraph) in entry.cell_path.iter().flatten() {
        let _ = write!(key, ":t{control}:c{cell}:p{paragraph}");
    }
    key
}

fn form_attributes(form: &FormControlState, label: Option<String>) -> Vec<PdfAttribute> {
    let role = match form.kind {
        FormControlType::PushButton => "pb",
        FormControlType::CheckBox => "cb",
        FormControlType::RadioButton => "rb",
        FormControlType::ComboBox | FormControlType::Edit => "tv",
    };
    let mut attributes = vec![PdfAttribute::Name("PrintField", "Role", role)];
    if matches!(role, "cb" | "rb") {
        let state = match form.value {
            Some(1) => "on",
            Some(2) => "neutral",
            _ => "off",
        };
        attributes.push(PdfAttribute::Name("PrintField", "checked", state));
    }
    if let Some(label) = label.and_then(|label| CString::new(label).ok()) {
        attributes.push(PdfAttribute::Text("PrintField", "Desc", label));
    }
    attributes
}

/// 노드에 정한 표시를 따로 정하지 않은 자식까지 넓힌다.
fn inherit(root: &RenderNode, nodes: &mut HashMap<NodeId, i32>) {
    let mut pending = vec![(root, None)];
    while let Some((node, outer)) = pending.pop() {
        let own = match &node.node_type {
            RenderNodeType::Header => Some(artifact::HEADER),
            RenderNodeType::Footer => Some(artifact::FOOTER),
            RenderNodeType::MasterPage => Some(artifact::PAGINATION),
            _ => nodes.get(&node.id).copied().or(outer),
        };
        if let Some(own) = own {
            nodes.insert(node.id, own);
        }
        pending.extend(node.children.iter().map(|child| (child, own)));
    }
}
