//! 문서 모델에서 만든 PDF 구조 트리. 쓰레드를 옮길 수 있는 값만 담고, 기록할 때 Skia 노드로 바꾼다.
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::LazyLock;

use skia_safe::pdf::StructureElementNode;

use super::PdfHeadingTags;
use crate::renderer::render_tree::NodeId;

/// `SkPDF::NodeID`의 꾸밈 표시. 화면 낭독기는 이 내용을 읽지 않는다.
pub(crate) mod artifact {
    pub(crate) const PAGINATION: i32 = -2;
    pub(crate) const HEADER: i32 = -3;
    pub(crate) const FOOTER: i32 = -4;
    pub(crate) const LAYOUT: i32 = -6;
    pub(crate) const BACKGROUND: i32 = -8;
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PdfAttribute {
    Int(&'static str, &'static str, i32),
    Name(&'static str, &'static str, &'static str),
    Text(&'static str, &'static str, CString),
    /// 요소가 고유한 ID를 갖게 한다. `Note`에 필요하다.
    Identified,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PdfElement {
    pub(crate) role: &'static str,
    pub(crate) alt: Option<String>,
    /// 링크가 무엇인지 알리는 글. 링크 주석에 쓴다.
    pub(crate) contents: Option<String>,
    pub(crate) attributes: Vec<PdfAttribute>,
    pub(crate) children: Vec<usize>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct PdfPageTags {
    /// 렌더 노드가 그린 내용의 요소 ID, 또는 음수인 꾸밈 표시.
    pub(crate) nodes: HashMap<NodeId, i32>,
    /// 그린 글이 없는 표 칸의 ID와 위치(CSS px). 표시가 없으면 칸이 구조에서 빠져 열이 밀린다.
    pub(crate) blanks: Vec<(i32, f32, f32)>,
    /// 쪽 링크 목록의 순번마다 링크 요소의 ID.
    pub(crate) links: Vec<Option<i32>>,
}

/// 태그를 붙이지 못한 내용.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct PdfTagOmissions {
    /// 설명이 없는 그림·수식·개체의 수.
    pub(crate) undescribed: usize,
    /// 그런 개체가 있는 원본 쪽 번호(1부터).
    pub(crate) undescribed_pages: Vec<u32>,
    /// 노드가 너무 많아 끝까지 읽지 못한 쪽의 수.
    pub(crate) limited_pages: usize,
}

/// 요소 `index`의 ID는 `index + 1`이다. 0번은 문서 전체다.
#[derive(Debug, Clone, Default)]
pub(crate) struct PdfStructure {
    pub(crate) elements: Vec<PdfElement>,
    pub(crate) pages: Vec<PdfPageTags>,
    pub(crate) headings: bool,
    pub(crate) language: Option<&'static str>,
    pub(crate) title: Option<String>,
    pub(crate) omissions: PdfTagOmissions,
}

pub(crate) fn element_id(index: usize) -> i32 {
    i32::try_from(index + 1).unwrap_or(0)
}

/// Skia는 속성 이름의 포인터를 문서를 닫을 때까지 들고 있다.
static NAMES: LazyLock<HashMap<&'static str, CString>> = LazyLock::new(|| {
    [
        "Table",
        "RowSpan",
        "ColSpan",
        "Scope",
        "Row",
        "Column",
        "Summary",
        "List",
        "ListNumbering",
        "Decimal",
        "Disc",
        "PrintField",
        "Role",
        "pb",
        "cb",
        "rb",
        "tv",
        "checked",
        "on",
        "off",
        "neutral",
        "Desc",
        "RHWP",
        "Self",
    ]
    .into_iter()
    .filter_map(|name| Some((name, CString::new(name).ok()?)))
    .collect()
});

fn name(text: &str) -> &'static CString {
    &NAMES[text]
}

impl PdfStructure {
    /// 자료를 기록할 때까지 들고 있는 메모리의 어림값.
    pub(crate) fn estimated_bytes(&self) -> usize {
        use std::mem::size_of;
        let elements: usize = self
            .elements
            .iter()
            .map(|element| {
                size_of::<PdfElement>()
                    + element.alt.as_ref().map_or(0, String::capacity)
                    + element.contents.as_ref().map_or(0, String::capacity)
                    + element.children.capacity() * size_of::<usize>()
                    + element.attributes.capacity() * size_of::<PdfAttribute>()
            })
            .sum();
        let pages: usize = self
            .pages
            .iter()
            .map(|page| {
                page.nodes.capacity() * (size_of::<(NodeId, i32)>() + 1)
                    + page.blanks.capacity() * size_of::<(i32, f32, f32)>()
                    + page.links.capacity() * size_of::<Option<i32>>()
            })
            .sum();
        elements + pages
    }

    /// 링크 요소 `id`의 주석에 쓸 글.
    pub(crate) fn contents(&self, id: i32) -> Option<&str> {
        let index = usize::try_from(id).ok()?.checked_sub(1)?;
        self.elements.get(index)?.contents.as_deref()
    }

    pub(crate) fn tags(&self) -> Vec<PdfHeadingTags> {
        self.pages
            .iter()
            .map(|page| PdfHeadingTags {
                nodes: page.nodes.clone(),
                complete: true,
                ..Default::default()
            })
            .collect()
    }

    pub(crate) fn root(&self) -> StructureElementNode<'_> {
        self.node(0)
    }

    // 깊이는 셀 경로의 상한으로 제한된다.
    fn node(&self, index: usize) -> StructureElementNode<'_> {
        let element = &self.elements[index];
        let id = element_id(index);
        let mut node = StructureElementNode::new(element.role);
        node.set_node_id(id);
        if let Some(alt) = &element.alt {
            node.set_alt(alt);
        }
        for attribute in &element.attributes {
            let list = node.attributes_mut();
            match attribute {
                PdfAttribute::Int(owner, key, value) => {
                    list.append_int(name(owner), name(key), *value)
                }
                PdfAttribute::Name(owner, key, value) => {
                    list.append_name(name(owner), name(key), name(value))
                }
                PdfAttribute::Text(owner, key, value) => {
                    list.append_text_string(name(owner), name(key), value)
                }
                PdfAttribute::Identified => {
                    list.append_node_id_array(name("RHWP"), name("Self"), &[id])
                }
            };
        }
        for &child in &element.children {
            node.append_child(self.node(child));
        }
        node
    }
}
