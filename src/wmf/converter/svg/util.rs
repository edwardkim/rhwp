use crate::wmf::{converter::svg::node::Node, imports::*, parser::*};

/// 빗금 타일 표식. `paint::metafile_print::device_brush`가 종이 크기로 옮긴다.
const HATCH_TILE: &str = "data-rhwp-wmf-hatch";

pub fn css_color_from_color_ref(c: &ColorRef) -> String {
    format!("#{:02X}{:02X}{:02X}", c.red, c.green, c.blue)
}

pub fn url_string(link: &str) -> String {
    format!("url({link})")
}

pub fn as_point_string(point: &PointS) -> String {
    format!("{},{}", point.x, point.y)
}

impl crate::wmf::converter::Bitmap {
    pub fn as_data_url(&self) -> String {
        use base64::{engine::general_purpose::STANDARD, Engine};
        // [Task #860] SVG renderer (rsvg-convert, 브라우저) 가 `data:image/bmp` URI 미지원.
        // BMP → PNG 재인코딩 후 data:image/png URI 로 embed.
        // BMP decode 실패 시 fallback 으로 BMP URI 유지 (graceful degradation).
        if let Some(png) = crate::renderer::svg::bmp_bytes_to_png_bytes(self.as_slice()) {
            format!("data:image/png;base64,{}", STANDARD.encode(&png))
        } else {
            format!("data:image/bmp;base64,{}", STANDARD.encode(self.as_slice()))
        }
    }
}

impl Brush {
    pub fn as_filter(&self) -> Node {
        match self {
            Brush::DIBPatternPT { brush_hatch, .. } => {
                let data = crate::wmf::converter::Bitmap::from(brush_hatch.clone()).as_data_url();
                Node::new("filter").add(Node::new("feImage").set("href", data))
            }
            Brush::Hatched {
                color_ref,
                brush_hatch,
            } => {
                let data = crate::wmf::converter::Bitmap::from((color_ref.clone(), *brush_hatch))
                    .as_data_url();
                Node::new("filter").add(Node::new("feImage").set("href", data))
            }
            Brush::Pattern { brush_hatch } => {
                let bitmap = crate::wmf::parser::DeviceIndependentBitmap::from(brush_hatch.clone());
                let data = crate::wmf::converter::Bitmap::from(bitmap).as_data_url();

                Node::new("filter").add(Node::new("feImage").set("href", data))
            }
            Brush::Solid { color_ref } => Node::new("filter")
                .set("x", "0")
                .set("y", "0")
                .set("width", "1")
                .set("height", "1")
                .add(
                    Node::new("feFlood")
                        .set("flood-color", css_color_from_color_ref(color_ref))
                        .set("result", "bg"),
                )
                .add(
                    Node::new("feMerge")
                        .add(Node::new("feMergeNode").set("in", "bg"))
                        .add(Node::new("feMergeNode").set("in", "SourceGraphic")),
                ),
            Brush::Null => Node::new("filter")
                .set("x", "0")
                .set("y", "0")
                .set("width", "0")
                .set("height", "0")
                .add(
                    Node::new("feFlood")
                        .set("flood-color", "#000")
                        .set("flood-opacity", "0"),
                ),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Fill {
    Pattern { pattern: Node },
    Value { value: String },
}

impl Fill {
    /// 빗금 브러시의 8×8 타일. 한/글 2020 Print 는 그림 배율과 관계없이 종이에서 8pt 간격,
    /// 1pt 두께로 그리므로 인쇄 재생이 [`HATCH_TILE`] 표식을 보고 크기를 맞춘다.
    pub(super) fn hatched(
        color: &ColorRef,
        style: HatchStyle,
        background: Option<&ColorRef>,
    ) -> Self {
        // 이웃 타일에서 넘어오는 모서리까지 그려야 대각선이 끊기지 않는다.
        let down = "M 0 0 L 8 8 M -8 0 L 0 8 M 8 0 L 16 8";
        let up = "M 0 8 L 8 0 M -8 8 L 0 0 M 8 8 L 16 0";
        let d = match style {
            HatchStyle::HS_HORIZONTAL => "M 0 4 L 8 4".to_owned(),
            HatchStyle::HS_VERTICAL => "M 4 0 L 4 8".to_owned(),
            HatchStyle::HS_FDIAGONAL => down.to_owned(),
            HatchStyle::HS_BDIAGONAL => up.to_owned(),
            HatchStyle::HS_CROSS => "M 0 4 L 8 4 M 4 0 L 4 8".to_owned(),
            HatchStyle::HS_DIAGCROSS => format!("{down} {up}"),
        };
        let mut pattern = Node::new("pattern")
            .set("patternUnits", "userSpaceOnUse")
            .set("patternContentUnits", "userSpaceOnUse")
            .set("x", "0")
            .set("y", "0")
            .set("width", "8")
            .set("height", "8")
            .set(HATCH_TILE, "1");
        if let Some(background) = background {
            pattern = pattern.add(
                Node::new("rect")
                    .set("width", "8")
                    .set("height", "8")
                    .set("fill", css_color_from_color_ref(background)),
            );
        }
        Fill::Pattern {
            pattern: pattern.add(
                Node::new("path")
                    .set("fill", "none")
                    .set("stroke", css_color_from_color_ref(color))
                    .set("stroke-width", "1")
                    .set("stroke-linecap", "round")
                    .set("d", d),
            ),
        }
    }
}

impl From<Brush> for Fill {
    fn from(v: Brush) -> Self {
        match v {
            Brush::DIBPatternPT { brush_hatch, .. } => {
                let data = crate::wmf::converter::Bitmap::from(brush_hatch.clone()).as_data_url();
                let image = Node::new("image")
                    .set("x", "0")
                    .set("y", "0")
                    .set("width", brush_hatch.dib_header_info.width())
                    .set("height", brush_hatch.dib_header_info.height())
                    .set("href", data);
                let pattern = Node::new("pattern")
                    .set("patternUnits", "userSpaceOnUse")
                    .set("patternContentUnits", "userSpaceOnUse")
                    .set("x", "0")
                    .set("y", "0")
                    .set("width", brush_hatch.dib_header_info.width())
                    .set("height", brush_hatch.dib_header_info.height())
                    .add(image);
                let pattern = if brush_hatch.dib_header_info.bit_count() == BitCount::BI_BITCOUNT_1
                    && brush_hatch.dib_header_info.width() == 8
                    && brush_hatch.dib_header_info.height() == 8
                {
                    pattern.set("data-rhwp-wmf-pattern-bpp", "1")
                } else {
                    pattern
                };

                Fill::Pattern { pattern }
            }
            Brush::Hatched {
                color_ref,
                brush_hatch,
            } => Fill::hatched(&color_ref, brush_hatch, None),
            Brush::Pattern { brush_hatch } => {
                let bitmap = crate::wmf::parser::DeviceIndependentBitmap::from(brush_hatch.clone());
                let data = crate::wmf::converter::Bitmap::from(bitmap).as_data_url();
                let image = Node::new("image")
                    .set("x", "0")
                    .set("y", "0")
                    .set("width", brush_hatch.width)
                    .set("height", brush_hatch.height)
                    .set("href", data);
                let pattern = Node::new("pattern")
                    .set("patternUnits", "userSpaceOnUse")
                    .set("patternContentUnits", "userSpaceOnUse")
                    .set("x", "0")
                    .set("y", "0")
                    .set("width", brush_hatch.width)
                    .set("height", brush_hatch.height)
                    .add(image);

                Fill::Pattern { pattern }
            }
            Brush::Solid { color_ref } => Fill::Value {
                value: css_color_from_color_ref(&color_ref),
            },
            Brush::Null => Fill::Value {
                value: "none".to_owned(),
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Stroke {
    /// set true if stroke should not be rendered
    none: bool,
    /// sets the color of the line around an element
    color: ColorRef,
    /// sets the width of the line around an element
    width: i16,
    /// sets the opacity of the line around an element
    opacity: f32,
    /// sets the shape of the end-lines for a line or open path
    line_cap: String,
    /// sets the line to show as a dashed line
    dash_array: String,
    /// sets the shape of the corners where two lines meet
    line_join: String,
}

impl Default for Stroke {
    fn default() -> Self {
        Self {
            none: false,
            color: ColorRef::black(),
            width: 1,
            opacity: 1_f32,
            line_cap: "butt".to_owned(),
            dash_array: "none".to_owned(),
            line_join: "miter".to_owned(),
        }
    }
}

impl From<Pen> for Stroke {
    fn from(v: Pen) -> Self {
        if v.style.style == PenStyle::PS_NULL {
            return Self {
                none: true,
                ..Default::default()
            };
        }

        let mut stroke = Self::default();

        match v.style.end_cap {
            PenStyle::PS_SOLID => {
                "round".clone_into(&mut stroke.line_cap);
            }
            PenStyle::PS_ENDCAP_SQUARE => {
                "square".clone_into(&mut stroke.line_cap);
            }
            _ => {
                "butt".clone_into(&mut stroke.line_cap);
            }
        }

        match v.style.line_join {
            PenStyle::PS_SOLID => {
                "round".clone_into(&mut stroke.line_join);
            }
            PenStyle::PS_JOIN_BEVEL => {
                "bevel".clone_into(&mut stroke.line_join);
            }
            _ => {
                "miter".clone_into(&mut stroke.line_join);
            }
        }

        // [fuzz] 펜 두께는 파일의 i16 이라 `* 10` 이 넘친다 — i32 로 올려 계산한다.
        match v.style.style {
            // 폭 0 펜은 폭 1로 그리므로 점선 길이도 0이 될 수 없다(0 0은 실선이 된다).
            PenStyle::PS_DASH => {
                stroke.dash_array = format!("{v} {v}", v = i32::from(v.width.x.max(1)) * 10);
            }
            // 한/글 인쇄본의 폭 0 점선 펜은 선 폭의 4배 길이와 간격이다(문서 이슈 #655 14쪽:
            // 폭 0.692pt, 점선 2.88pt·간격 2.88pt).
            PenStyle::PS_DOT if v.width.x == 0 => {
                "4 4".clone_into(&mut stroke.dash_array);
            }
            PenStyle::PS_ALTERNATE | PenStyle::PS_DOT => {
                stroke.dash_array = format!("{} {}", v.width.x, i32::from(v.width.x) * 10);
            }
            PenStyle::PS_DASHDOT => {
                stroke.dash_array = format!(
                    "{} {} {} {}",
                    i32::from(v.width.x) * 10,
                    i32::from(v.width.x) * 2,
                    v.width.x,
                    i32::from(v.width.x) * 2,
                );
            }
            PenStyle::PS_DASHDOTDOT => {
                stroke.dash_array = format!(
                    "{} {} {} {} {} {}",
                    i32::from(v.width.x) * 10,
                    i32::from(v.width.x) * 2,
                    v.width.x,
                    i32::from(v.width.x) * 2,
                    v.width.x,
                    i32::from(v.width.x) * 2,
                );
            }
            _ => {}
        }

        stroke.color = v.color_ref;
        stroke.width = if v.width.x == 0 { 1 } else { v.width.x };
        stroke
    }
}

impl From<Brush> for Stroke {
    fn from(v: Brush) -> Self {
        match v {
            Brush::DIBPatternPT { .. } => Self {
                none: true,
                ..Default::default()
            },
            Brush::Hatched { color_ref, .. } | Brush::Solid { color_ref } => Self {
                color: color_ref,
                ..Default::default()
            },
            Brush::Pattern { .. } => Self {
                ..Default::default()
            },
            Brush::Null => Self {
                none: true,
                width: 0,
                ..Default::default()
            },
        }
    }
}

impl Stroke {
    pub fn color(&self) -> String {
        css_color_from_color_ref(&self.color)
    }

    pub fn dash_array(&self) -> String {
        self.dash_array.clone()
    }

    pub fn line_cap(&self) -> String {
        self.line_cap.clone()
    }

    pub fn line_join(&self) -> String {
        self.line_join.clone()
    }

    pub fn opacity(&self) -> String {
        format!("{:.02}", self.opacity)
    }

    pub fn width(&self) -> i16 {
        self.width
    }

    /// 펜 폭을 장치 길이로 옮긴다. 폭 0(장치 1픽셀 cosmetic 펜)은 그대로 둔다.
    pub fn scale_width(mut self, factor: f32) -> Self {
        if factor != 1.0 && self.width > 0 {
            self.width = ((f32::from(self.width) * factor).round() as i16).max(1);
        }
        self
    }

    pub fn set_props(&self, elem: Node) -> Node {
        if self.none {
            return elem.set("stroke", "none");
        }

        elem.set("stroke", self.color())
            .set("stroke-dasharray", self.dash_array())
            .set("stroke-linecap", self.line_cap())
            .set("stroke-linejoin", self.line_join())
            .set("stroke-opacity", self.opacity())
            .set("stroke-width", self.width())
    }
}

impl Font {
    pub fn set_props(&self, mut elem: Node, point: &PointS) -> (Node, Vec<String>) {
        let mut styles = Vec::with_capacity(2);

        if self.italic {
            styles.push("font-style: italic;".to_owned());
        }

        {
            let mut v = Vec::with_capacity(2);

            if self.underline {
                v.push("underline");
            }

            if self.strike_out {
                v.push("line-through");
            }

            if !v.is_empty() {
                styles.push(format!("text-decoration: {};", v.join(" ")));
            }
        };

        if self.orientation != 0 {
            // [fuzz] 파일의 i16 끝값에서 뺄셈·부호 반전이 넘치지 않게 i32 로 계산한다.
            let ori = i32::from(self.orientation) - i32::from(self.escapement);

            if ori != 0 {
                elem = elem.set("rotate", -ori / 10);
            }
        }

        if self.escapement != 0 {
            elem = elem.set(
                "transform",
                format!(
                    "rotate({}, {} {})",
                    -i32::from(self.escapement) / 10,
                    point.x,
                    point.y
                ),
            );
        }

        let mut font_family: Vec<String> = vec![];

        // 본문과 같은 설치 별칭을 사용해 한국어 face가 영문 family로 설치된 경우도 찾는다.
        for face in std::iter::once(&self.facename).chain(&self.fallback_facename) {
            for name in std::iter::once(face.as_str()).chain(
                crate::renderer::installed_render_font_aliases(face)
                    .iter()
                    .copied(),
            ) {
                if !font_family.iter().any(|existing| existing == name) {
                    font_family.push(name.to_owned());
                }
            }
        }

        // 한컴 WMF 의 한국어 폰트 (예: "굴림체") 가 시스템에 미설치된 환경에서
        // SVG renderer 가 fallback 못 찾으면 글자가 깨져 보임. facename/fallback
        // 에 한글 char (U+AC00~U+D7A3) 있으면 시스템 한국어 폰트 chain 추가.
        let has_korean = font_family
            .iter()
            .any(|f| f.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c)));
        if has_korean {
            for fallback in [
                "Apple SD Gothic Neo",
                "Malgun Gothic",
                "Nanum Gothic",
                "Noto Sans CJK KR",
                "sans-serif",
            ] {
                font_family.push(fallback.to_string());
            }
        } else {
            // 영문 face(예: "Calibri")만 지정된 글자도 미설치 환경에서 renderer 기본 글꼴(명조)로
            // 떨어지지 않게 LOGFONT 계열로 대체 사슬을 단다. 한글은 Windows 글꼴 연결처럼
            // 맑은 고딕 계열로 간다(1790387 35쪽 차트: "Calibri" 의 "2018년" — 한/글 PDF 는 고딕).
            let chain: &[&str] = match self.pitch_and_family.family {
                // Times New Roman이 없으면 전진폭이 같은 글꼴이 먼저다. 바탕의 영문은 더 넓어
                // 수식 그림의 글자 자리가 달라진다(문서 이슈 #785 459쪽).
                FamilyFont::FF_ROMAN => &[
                    "Times New Roman",
                    "Liberation Serif",
                    "Tinos",
                    "Batang",
                    "바탕",
                    "Noto Serif CJK KR",
                    "serif",
                ],
                FamilyFont::FF_MODERN => &["Courier New", "monospace"],
                _ => &[
                    "Arial",
                    "Malgun Gothic",
                    "맑은 고딕",
                    "Apple SD Gothic Neo",
                    "Noto Sans CJK KR",
                    "sans-serif",
                ],
            };
            for fallback in chain {
                if !font_family.iter().any(|existing| existing == fallback) {
                    font_family.push((*fallback).to_string());
                }
            }
        }

        elem = elem
            .set("font-family", format!("'{}'", font_family.join("','")))
            .set("font-size", self.height.saturating_abs())
            .set("font-weight", self.weight);

        (elem, styles)
    }
}
