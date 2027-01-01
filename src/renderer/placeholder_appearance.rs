//! 차트·OLE 대체 상자와 「그림 없음」 표시의 공통 외형.
//!
//! SVG와 native Skia가 같은 도형·라벨 목록을 그린다. Canvas2D는 같은 값을
//! `web_canvas.rs::render_placeholder`에 둔다. CanvasKit(`canvaskit-renderer.ts`)은 테두리
//! 점선(5/3)·아이콘 세로 위치·OLE의 실선 테두리와 왼쪽 라벨이 이 외형과 다르다.
use super::render_tree::{BoundingBox, PlaceholderKind, PlaceholderNode};
use super::{ShapeStyle, StrokeDash};
use crate::model::ColorRef;

// COLORREF(0x00BBGGRR)다. 회색은 RGB 표기와 값이 같다.
const MISSING_FRAME: ColorRef = 0x0099_9999;
const ICON_OUTLINE: ColorRef = 0x0088_8888;
const ICON_PLATE: ColorRef = 0x00FF_FFFF;
/// CSS `#cc4444`
const ICON_SLASH: ColorRef = 0x0044_44CC;

pub(crate) enum PlaceholderShape {
    Rect(BoundingBox),
    Polyline(Vec<[f64; 2]>),
    Circle { center: [f64; 2], radius: f64 },
    Line([f64; 2], [f64; 2]),
}

/// `center`는 글줄 전진 폭의 중앙이자 글꼴 상하 중앙이다.
pub(crate) struct PlaceholderLabel<'a> {
    pub text: &'a str,
    pub center: [f64; 2],
    pub font_family: &'static str,
    pub font_size: f64,
    pub color: ColorRef,
}

pub(crate) struct PlaceholderDrawing<'a> {
    /// 앞에서부터 차례로 그린다.
    pub shapes: Vec<(PlaceholderShape, ShapeStyle)>,
    pub label: Option<PlaceholderLabel<'a>>,
}

fn outline(color: ColorRef, width: f64) -> ShapeStyle {
    ShapeStyle {
        stroke_color: Some(color),
        stroke_width: width,
        ..Default::default()
    }
}

pub(crate) fn placeholder_drawing(
    node: &PlaceholderNode,
    bbox: BoundingBox,
) -> PlaceholderDrawing<'_> {
    match node.kind {
        PlaceholderKind::Ole => PlaceholderDrawing {
            shapes: vec![(
                PlaceholderShape::Rect(bbox),
                ShapeStyle {
                    fill_color: Some(node.fill_color),
                    stroke_dash: StrokeDash::Dash,
                    ..outline(node.stroke_color, 1.0)
                },
            )],
            label: Some(PlaceholderLabel {
                text: &node.label,
                center: [bbox.x + bbox.width / 2.0, bbox.y + bbox.height / 2.0],
                font_family: "sans-serif",
                font_size: (bbox.width.min(bbox.height) * 0.06).clamp(12.0, 28.0),
                color: node.stroke_color,
            }),
        },
        PlaceholderKind::MissingPicture => PlaceholderDrawing {
            shapes: missing_picture_shapes(bbox),
            label: None,
        },
    }
}

/// 한글 편집 화면의 「그림 없음」 표시 — 개체 영역의 잔 점선 테두리와 중앙의 사선 그은 그림 아이콘.
fn missing_picture_shapes(bbox: BoundingBox) -> Vec<(PlaceholderShape, ShapeStyle)> {
    let icon = (bbox.width.min(bbox.height) * 0.4).clamp(14.0, 36.0);
    let ix = bbox.x + (bbox.width - icon) / 2.0;
    let iy = bbox.y + (bbox.height - icon) / 2.0;
    let at = |x: f64, y: f64| [ix + icon * x, iy + icon * y];
    vec![
        (
            PlaceholderShape::Rect(bbox),
            ShapeStyle {
                stroke_dash: StrokeDash::Dot,
                ..outline(MISSING_FRAME, 1.0)
            },
        ),
        // 아이콘 판
        (
            PlaceholderShape::Rect(BoundingBox::new(ix, iy, icon, icon * 0.75)),
            ShapeStyle {
                fill_color: Some(ICON_PLATE),
                ..outline(ICON_OUTLINE, 1.0)
            },
        ),
        // 산 두 개
        (
            PlaceholderShape::Polyline(vec![
                at(0.08, 0.62),
                at(0.32, 0.30),
                at(0.52, 0.62),
                at(0.68, 0.42),
                at(0.92, 0.62),
            ]),
            outline(ICON_OUTLINE, 1.0),
        ),
        // 해
        (
            PlaceholderShape::Circle {
                center: at(0.72, 0.20),
                radius: icon * 0.07,
            },
            outline(ICON_OUTLINE, 1.0),
        ),
        // 그림 없음을 뜻하는 사선
        (
            PlaceholderShape::Line([ix, iy + icon * 0.75], [ix + icon, iy]),
            outline(ICON_SLASH, 1.5),
        ),
    ]
}
