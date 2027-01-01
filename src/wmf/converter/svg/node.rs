use crate::wmf::imports::*;

mod joined_outlines;
mod joined_scanlines;
pub(super) use joined_outlines::join_repeated_outlines;
pub(super) use joined_scanlines::join_bitmap_scanlines;
mod shared_bitmaps;
pub(super) use shared_bitmaps::share_repeated_bitmaps;

#[derive(Clone, Debug)]
pub struct Node {
    typ: NodeType,
    inner: Vec<Node>,
    attrs: BTreeMap<String, String>,
}

#[derive(Clone, Debug)]
enum NodeType {
    Node(String),
    Text(String),
}

#[allow(clippy::needless_pass_by_value)]
impl Node {
    pub fn new(name: impl ToString) -> Self {
        Self {
            typ: NodeType::Node(name.to_string()),
            inner: vec![],
            attrs: BTreeMap::new(),
        }
    }

    pub fn new_text(value: impl ToString) -> Self {
        Self {
            typ: NodeType::Text(value.to_string()),
            inner: vec![],
            attrs: BTreeMap::new(),
        }
    }

    pub fn add(mut self, node: Node) -> Self {
        if matches!(self.typ, NodeType::Node(_)) {
            self.inner.push(node);
        }

        self
    }

    pub fn set(mut self, name: impl ToString, value: impl ToString) -> Self {
        if matches!(self.typ, NodeType::Node(_)) {
            self.attrs.insert(name.to_string(), value.to_string());
        }

        self
    }

    pub(super) fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }

    pub(super) fn without(mut self, name: &str) -> Self {
        self.attrs.remove(name);
        self
    }

    /// 레코드 번호로 붙인 id만 다르고 모양·칠이 같은 요소인지 확인한다.
    pub(super) fn paints_same_as(&self, other: &Self) -> bool {
        let paint = |node: &Self| {
            let mut attrs = node.attrs.clone();
            attrs.remove("id");
            attrs
        };
        matches!((&self.typ, &other.typ), (NodeType::Node(a), NodeType::Node(b)) if a == b)
            && self.inner.is_empty()
            && other.inner.is_empty()
            && paint(self) == paint(other)
    }

    /// The WMF's device coordinates are scaled to the OLE destination. Keep
    /// a thin pen visible at that size. Nested transforms use their own axes.
    pub(super) fn preserve_minimum_stroke_width(&mut self, minimum: f64) {
        if self.attr("transform").is_some() || self.has_name("svg") {
            return;
        }
        if self.attr("stroke").is_some_and(|stroke| stroke != "none") {
            if let Some(width) = self.attrs.get_mut("stroke-width") {
                if width
                    .parse::<f64>()
                    .is_ok_and(|value| value >= 0.0 && value < minimum)
                {
                    *width = minimum.to_string();
                }
            }
        }
        for child in &mut self.inner {
            child.preserve_minimum_stroke_width(minimum);
        }
    }

    /// 합성 ROP의 바깥 svg도 모든 자식이 공유하는 같은 장치 클립을 소비한다.
    pub(super) fn shared_clip_reference(&self) -> Option<&str> {
        if let Some(clip) = self.attr("clip-path") {
            return Some(clip);
        }
        let clip = self.inner.first()?.shared_clip_reference()?;
        self.inner
            .iter()
            .skip(1)
            .all(|child| child.shared_clip_reference() == Some(clip))
            .then_some(clip)
    }

    /// 클립만 거는 묶음이면 그 안의 요소, 아니면 자신이다.
    pub(super) fn clipped_element(&self) -> &Self {
        match self.inner.as_slice() {
            [element] if self.has_name("g") && self.attrs.keys().eq(["clip-path"]) => element,
            _ => self,
        }
    }

    pub(super) fn has_name(&self, name: &str) -> bool {
        matches!(&self.typ, NodeType::Node(value) if value == name)
    }

    fn escape_text(value: impl ToString) -> String {
        value
            .to_string()
            .chars()
            // XML 1.0 허용 문자만 남긴다: #x9 | #xA | #xD | [#x20-#xD7FF] | [#xE000-#xFFFD] |
            // [#x10000-#x10FFFF]. 제어문자를 그대로 흘리면 방출된 SVG 가 불법 XML 이 되어
            // 뷰어가 렌더를 중단한다 (#3382).
            .filter(|c| {
                matches!(
                    c,
                    '\u{09}'
                        | '\u{0A}'
                        | '\u{0D}'
                        | '\u{20}'..='\u{D7FF}'
                        | '\u{E000}'..='\u{FFFD}'
                        | '\u{10000}'..='\u{10FFFF}'
                )
            })
            .collect::<String>()
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    fn escape_attr(value: impl ToString) -> String {
        Self::escape_text(value)
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }
}

impl core::fmt::Display for Node {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.typ {
            NodeType::Node(name) => {
                write!(
                    f,
                    "<{name} {}>{}</{name}>",
                    self.attrs
                        .iter()
                        .map(|(k, v)| { format!(r#"{k}="{}""#, Self::escape_attr(v)) })
                        .collect::<Vec<_>>()
                        .join(" "),
                    self.inner
                        .iter()
                        .map(ToString::to_string)
                        .collect::<String>()
                )
            }
            NodeType::Text(value) => {
                write!(f, "{}", Self::escape_text(value))
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Data {
    commands: Vec<String>,
}

impl Data {
    pub fn new() -> Self {
        Self::default()
    }

    /// https://www.w3.org/TR/SVG/paths.html#PathDataClosePathCommand
    pub fn close(mut self) -> Self {
        self.commands.push("Z".to_string());
        self
    }

    /// https://www.w3.org/TR/SVG/paths.html#PathDataEllipticalArcCommands
    pub fn elliptical_arc_to(mut self, param: impl Into<Parameters>) -> Self {
        self.commands.push(format!("A {}", param.into().0));
        self
    }

    /// https://www.w3.org/TR/SVG/paths.html#PathDataLinetoCommands
    pub fn line_to(mut self, param: impl Into<Parameters>) -> Self {
        self.commands.push(format!("L {}", param.into().0));
        self
    }

    /// https://www.w3.org/TR/SVG/paths.html#PathDataMovetoCommands
    pub fn move_to(mut self, param: impl Into<Parameters>) -> Self {
        self.commands.push(format!("M {}", param.into().0));
        self
    }
}

impl core::fmt::Display for Data {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.commands.join(" "))
    }
}

#[derive(Clone, Debug)]
pub struct Parameters(String);

impl From<String> for Parameters {
    fn from(v: String) -> Self {
        Self(v)
    }
}

impl From<&str> for Parameters {
    fn from(v: &str) -> Self {
        Self(v.to_owned())
    }
}

impl From<Vec<String>> for Parameters {
    fn from(v: Vec<String>) -> Self {
        Self(v.join(" "))
    }
}
