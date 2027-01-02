//! EMF Player — 레코드 시퀀스를 순회하며 DC/ObjectTable을 갱신하고 SVG 노드를 발행한다.
//!
//! 단계 12 범위: 드로잉(선/사각형/타원/호/패스/폴리라인16). 텍스트·비트맵은 단계 13.

use std::fmt::Write;
use std::hash::{Hash, Hasher};

use crate::emf::parser::objects::{Header, LogBrush, LogPen, PenWidthKind, PointL, RectL, XForm};
use crate::emf::parser::records::{ExtTextOut, PatternBlt, Record, StretchDIBits};
use crate::emf::Error;

use super::device_context::{DcStack, DeviceContext, GraphicsObject, ObjectTable};
use super::source_rop_pair::PendingSourceRop;
use super::svg::{colorref_to_rgb, escape_xml, SvgBuilder};
use super::text_origin;

use base64::Engine;

/// SVG가 연속 공백을 합치거나 대체 글꼴의 공백 폭을 사용해도 뒤의 단어는
/// 저장된 셀에서 시작해야 한다. 단어 안의 글리프 조합과 커닝은 유지한다.
fn text_with_word_positions(
    t: &ExtTextOut,
    dc: &DeviceContext,
    start: i32,
    family: &str,
) -> Option<String> {
    if t.dx.is_empty()
        || !t.text.trim_end_matches(' ').contains(' ')
        || dc.text_align & text_origin::TA_RTLREADING != 0
    {
        return None;
    }
    let mut dx = t.dx.iter();
    let mut x = i64::from(start);
    let mut spans = String::new();
    for part in t.text.split_inclusive(' ') {
        if part == " " {
            spans.push(' ');
        } else {
            write!(
                spans,
                "<tspan x=\"{x}\">{}</tspan>",
                escape_xml(&text_origin::display_text(part, family))
            )
            .ok()?;
        }
        // OutputDx의 단위는 UTF-16 코드 단위다. 서로게이트 쌍은 두 칸을 소비한다.
        for _ in part.encode_utf16() {
            x += i64::from(*dx.next()?);
        }
    }
    dx.next().is_none().then_some(spans)
}

pub struct Player {
    pub dc_stack: DcStack,
    pub objects: ObjectTable,
    pub svg: SvgBuilder,
    pub render_rect: (f32, f32, f32, f32),
    pub header: Option<Header>,

    root_xform: super::device_stroke::Matrix,
    device_pixel_width: Option<f64>,
    reference_print_dpi: Option<f64>,
    /// 바깥 WMF 창 한 칸의 출력 길이. 인쇄는 EMF 주석이 아니라 이 창의 펜을 쓴다.
    reference_pen_unit: Option<f64>,

    // 패스 상태
    path_active: bool,
    path_d: String,
    /// 테두리 없이 채운 직전 사각형. 다음 사각형이 변을 맞대는지 본다.
    fill_band: Option<FillBand>,
    /// [#6577] 이미 방출한 `<clipPath>` 의 사각형 → id 사상.
    clip_ids: std::collections::BTreeMap<[u64; 4], String>,
    pattern_count: usize,
    /// 바로 앞 레코드가 남긴 OR·AND 마스크 전송.
    source_rop_pair: Option<PendingSourceRop>,
}

/// 테두리 없이 단색으로 채운 축 정렬 사각형 하나의 방출 기록.
struct FillBand {
    bounds: [i16; 4],
    transform: ([f32; 6], Option<[f32; 6]>),
    from: usize,
    node: String,
    crisp: bool,
}

const CRISP_EDGES: &str = " shape-rendering=\"crispEdges\"";

impl Player {
    #[must_use]
    pub fn new(render_rect: (f32, f32, f32, f32)) -> Self {
        Self {
            dc_stack: DcStack::new(),
            objects: ObjectTable::new(),
            svg: SvgBuilder::new(),
            render_rect,
            header: None,
            root_xform: super::device_stroke::IDENTITY,
            device_pixel_width: None,
            reference_print_dpi: None,
            reference_pen_unit: None,
            path_active: false,
            path_d: String::new(),
            fill_band: None,
            clip_ids: std::collections::BTreeMap::new(),
            pattern_count: 0,
            source_rop_pair: None,
        }
    }

    /// 재생할 장치 픽셀의 출력 단위 크기. 없으면 참조 장치 좌표를 보존한다.
    pub fn with_device_pixel_width(mut self, width: Option<f64>) -> Self {
        self.device_pixel_width = width.filter(|w| w.is_finite() && *w > 0.0);
        self
    }

    /// Excel의 벡터 차트는 펜 두께에 EMF 참조 장치를 사용한다.
    /// 점선의 주기는 차트 배율과 무관한 인쇄 길이다.
    pub(crate) fn print_reference_chart(
        source: &crate::emf::EmfReplaySource,
        layout_dpi: f64,
    ) -> Option<String> {
        let records = crate::emf::parse_emf(&source.data).ok()?;
        let mut player = Self::new(source.render_rect);
        player.reference_print_dpi = Some(layout_dpi);
        player.reference_pen_unit = source
            .wmf_window_width
            .map(|width| f64::from(source.render_rect.2) / width)
            .filter(|unit| unit.is_finite() && *unit > 0.0);
        player.play(&records).ok()?;
        Some(player.svg.into_string())
    }

    /// 레코드 시퀀스 전체 재생.
    pub fn play(&mut self, records: &[Record]) -> Result<(), Error> {
        // 먼저 헤더를 찾아 매핑 행렬을 세운다.
        if let Some(Record::Header(h)) = records.iter().find(|r| matches!(r, Record::Header(_))) {
            self.header = Some(h.clone());
        }
        self.open_root_group();

        for rec in records {
            // 두 전송 사이에 다른 레코드가 끼면 목적 픽셀이나 좌표계가 달라질 수 있다.
            if !matches!(rec, Record::StretchDIBits(_)) {
                self.source_rop_pair = None;
            }
            self.exec(rec);
        }

        self.svg.close_group();
        Ok(())
    }

    fn open_root_group(&mut self) {
        // GDI는 물리 Frame을 render_rect에 대응시킨다. Frame을 해석할
        // 참조 장치 정보가 없는 입력만 기존 Bounds 폴백을 사용한다.
        let (rx, ry, rw, rh) = self.render_rect;
        let m = if let Some(h) = &self.header {
            // Bounds are attacker-controlled i32 coordinates; a naive
            // `right - left` overflows (DoS panic under debug overflow checks)
            // on crafted EMR_HEADER bounds. Saturate the extent computation.
            let (left, top, w, hh) = h.device_frame().unwrap_or((
                f64::from(h.bounds.left),
                f64::from(h.bounds.top),
                f64::from(h.bounds.right.saturating_sub(h.bounds.left)),
                f64::from(h.bounds.bottom.saturating_sub(h.bounds.top)),
            ));
            if w > 0.0 && hh > 0.0 {
                let sx = f64::from(rw) / w;
                let sy = f64::from(rh) / hh;
                let tx = f64::from(rx) - left * sx;
                let ty = f64::from(ry) - top * sy;
                [sx as f32, 0.0, 0.0, sy as f32, tx as f32, ty as f32]
            } else {
                [1.0, 0.0, 0.0, 1.0, rx, ry]
            }
        } else {
            [1.0, 0.0, 0.0, 1.0, rx, ry]
        };
        self.root_xform = m.map(f64::from);
        self.svg.open_group_matrix(m);
    }

    fn exec(&mut self, rec: &Record) {
        match rec {
            Record::Header(_) | Record::Eof => {}

            // 객체
            Record::CreatePen { handle, pen } => {
                self.objects.insert(*handle, GraphicsObject::Pen(*pen))
            }
            Record::CreateBrushIndirect { handle, brush } => {
                self.objects.insert(*handle, GraphicsObject::Brush(*brush))
            }
            Record::CreateDibPatternBrush { handle, brush } => {
                self.objects.remove(*handle);
                if let Some(pattern) = super::pattern_brush::decode(brush) {
                    self.objects
                        .insert(*handle, GraphicsObject::PatternBrush(pattern));
                }
            }
            Record::ExtCreateFontIndirectW { handle, font } => self
                .objects
                .insert(*handle, GraphicsObject::Font(font.clone())),
            Record::SelectObject { handle } => self.select_object(*handle),
            Record::DeleteObject { handle } => {
                self.objects.remove(*handle);
            }

            // 상태 — DC
            Record::SaveDC => self.dc_stack.save(),
            Record::RestoreDC { relative } => {
                self.dc_stack.restore(*relative);
            }
            Record::SetWorldTransform(x) => self.dc_stack.current_mut().world_xform = *x,
            Record::ModifyWorldTransform { xform, mode } => {
                let dc = self.dc_stack.current_mut();
                // MS-EMF 2.1.29 ModifyWorldTransformMode
                dc.world_xform = match mode {
                    1 => XForm::identity(),                 // MWT_IDENTITY
                    2 => mul_xform(xform, &dc.world_xform), // MWT_LEFTMULTIPLY
                    3 => mul_xform(&dc.world_xform, xform), // MWT_RIGHTMULTIPLY
                    _ => *xform,                            // MWT_SET
                };
            }

            // 좌표계/색상
            Record::SetMapMode(m) => self.dc_stack.current_mut().map_mode = *m,
            Record::SetWindowExtEx(s) => self.dc_stack.current_mut().window_ext = (s.cx, s.cy),
            Record::SetWindowOrgEx(p) => self.dc_stack.current_mut().window_org = (p.x, p.y),
            Record::SetViewportExtEx(s) => self.dc_stack.current_mut().viewport_ext = (s.cx, s.cy),
            Record::SetViewportOrgEx(p) => self.dc_stack.current_mut().viewport_org = (p.x, p.y),
            Record::SetBkMode(v) => self.dc_stack.current_mut().bk_mode = *v,
            Record::SetPolyFillMode(v) if matches!(v, 1 | 2) => {
                self.dc_stack.current_mut().poly_fill_mode = *v;
            }
            Record::SetPolyFillMode(_) => {}
            Record::SetBrushOrgEx(p) => self.dc_stack.current_mut().brush_origin = (p.x, p.y),
            Record::SetTextAlign(v) => self.dc_stack.current_mut().text_align = *v,
            Record::SetTextColor(v) => self.dc_stack.current_mut().text_color = *v,
            Record::SetBkColor(v) => self.dc_stack.current_mut().bk_color = *v,

            // 드로잉
            Record::MoveToEx(p) => {
                // [#6577] 패스 모드에서는 새 서브패스의 시작점이다. 종전에는
                // current_pos 만 갱신하고 `path_d` 를 비워 둬, 뒤이은 `FillPath` 가
                // 빈 패스를 채우고 도형이 통째로 사라졌다.
                if self.path_active {
                    let _ = write!(self.path_d, " M{} {}", p.x, p.y);
                }
                self.dc_stack.current_mut().current_pos = (p.x, p.y);
            }
            Record::LineTo(p) => self.emit_line_to(p),
            Record::Rectangle(r) => self.emit_rect(r, None),
            Record::RoundRect {
                rect,
                corner_w,
                corner_h,
            } => self.emit_rect(rect, Some((*corner_w, *corner_h))),
            Record::Ellipse(r) => self.emit_ellipse(r),
            Record::Arc { rect, start, end } => self.emit_arc_like(rect, start, end, ArcKind::Arc),
            Record::Chord { rect, start, end } => {
                self.emit_arc_like(rect, start, end, ArcKind::Chord)
            }
            Record::Pie { rect, start, end } => self.emit_arc_like(rect, start, end, ArcKind::Pie),
            Record::Polyline16 { points, .. } => self.emit_polyline16(points, false),
            Record::Polygon16 { points, .. } => self.emit_polyline16(points, true),
            Record::PolyPolyline16 { polylines, .. } => self.emit_poly_points16(polylines, false),
            Record::PolyPolygon16 { polygons, .. } => self.emit_poly_points16(polygons, true),
            Record::PolyBezier16 { points, .. } => self.emit_polybezier16(points),
            Record::PolylineTo16 { points, .. } => self.emit_polyline_to16(points),
            Record::PolyBezierTo16 { points, .. } => self.emit_polybezier_to16(points),

            // [#6577] 클리핑 — 현재 클립과 교차시킨다.
            Record::IntersectClipRect(r) => {
                let dc = self.dc_stack.current_mut();
                let (left, top, right, bottom) = device_clip_rect(dc, r);
                dc.clip_rect = Some(match dc.clip_rect {
                    Some((l, t, rr, b)) => (l.max(left), t.max(top), rr.min(right), b.min(bottom)),
                    None => (left, top, right, bottom),
                });
            }
            // `RGN_COPY`(5) + 영역 없음 = 클립 해제. 그 밖의 조합은 영역 연산이라
            // 사각형으로 표현할 수 없으니 건드리지 않는다.
            Record::ExtSelectClipRgn { mode, has_region } => {
                if *mode == 5 && !*has_region {
                    self.dc_stack.current_mut().clip_rect = None;
                }
            }

            // 패스
            Record::BeginPath => {
                self.path_active = true;
                self.path_d.clear();
            }
            Record::EndPath => {
                self.path_active = false;
            }
            Record::CloseFigure => {
                if !self.path_d.is_empty() {
                    self.path_d.push_str(" Z");
                }
            }
            Record::FillPath(_) => {
                let (fill, stroke) = (self.fill_spec(), None);
                self.emit_path(fill, stroke);
            }
            Record::StrokePath(_) => {
                self.emit_path(None, Some(self.stroke_spec()));
            }
            Record::StrokeAndFillPath(_) => {
                let fill = self.fill_spec();
                self.emit_path(fill, Some(self.stroke_spec()));
            }

            // 텍스트
            Record::ExtTextOutW(t) => self.emit_text(t),

            // 비트맵
            Record::StretchDIBits(bmp) => self.emit_bitmap(bmp),
            Record::PatternBlt(blt) => self.emit_pattern_blt(blt),

            Record::Unknown { .. } => {}
        }
    }

    fn emit_text(&mut self, t: &ExtTextOut) {
        if t.text.is_empty() {
            return;
        }
        let dc = self.dc_stack.current();
        let color = colorref_to_rgb(dc.text_color);
        let (family, weight, italic) = match &dc.font {
            Some(f) => (
                if f.face_name.is_empty() {
                    "sans-serif"
                } else {
                    f.face_name.as_str()
                },
                if f.weight >= 700 { "bold" } else { "normal" },
                if f.italic != 0 { "italic" } else { "normal" },
            ),
            None => ("sans-serif", "normal", "normal"),
        };
        let origin = text_origin::resolve(t, dc, dc.font.as_ref());
        let (space, text) = match text_with_word_positions(t, dc, origin.x, family) {
            Some(spans) => (" xml:space=\"preserve\"", spans),
            None => ("", escape_xml(&text_origin::display_text(&t.text, family))),
        };
        let mut placement = String::new();
        if let Some(anchor) = origin.anchor {
            let _ = write!(placement, " text-anchor=\"{anchor}\"");
        }
        if let Some((degrees, x, y)) = origin.rotation {
            let _ = write!(placement, " transform=\"rotate({degrees} {x} {y})\"");
        }
        let node = format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{:.2}\" font-weight=\"{weight}\" font-style=\"{italic}\" fill=\"{color}\"{space}{placement}>{text}</text>",
            origin.x,
            origin.y,
            escape_xml(family),
            origin.size,
        );
        self.push_clipped(&node);
        if let Some(position) = origin.next_position {
            self.dc_stack.current_mut().current_pos = position;
        }
    }

    fn emit_pattern_blt(&mut self, blt: &PatternBlt) {
        if blt.width <= 0 || blt.height <= 0 {
            return;
        }
        let fill = match blt.raster_operation {
            0x00F00021 => self.fill_spec(),
            0x00000042 => Some("#000000".into()),
            0x00FF0062 => Some("#ffffff".into()),
            _ => None,
        };
        let Some(fill) = fill else {
            return;
        };
        let node = format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{fill}\"/>",
            blt.x, blt.y, blt.width, blt.height,
        );
        self.push_clipped(&node);
    }

    fn emit_bitmap(&mut self, bmp: &StretchDIBits) {
        let previous = self.source_rop_pair.take();
        let mut pending = PendingSourceRop::new(bmp);
        if let Some((first, second)) = previous.as_ref().zip(pending.as_ref()) {
            if let Some(png) = first.compose(second) {
                if first
                    .node
                    .as_ref()
                    .is_none_or(|(from, node)| self.svg.remove_after(*from, node))
                {
                    let encoded = base64::engine::general_purpose::STANDARD.encode(png);
                    self.push_bitmap(bmp, &format!("data:image/png;base64,{encoded}"));
                    return;
                }
            }
        }
        if bmp.preserves_destination() {
            self.source_rop_pair = pending;
            return;
        }
        let from = self.svg.len();
        // DIB(BMI+bits) → BMP 파일 포맷으로 래핑 → base64 data URL.
        let data_url = bmp
            .destination_keyed_rgba()
            .and_then(|(width, height, rgba)| rgba_to_png_data_url(width, height, rgba))
            .unwrap_or_else(|| dib_to_bmp_data_url(&bmp.bmi, &bmp.bits));
        let node = self.push_bitmap(bmp, &data_url);
        if let Some(pending) = &mut pending {
            pending.node = Some((from, node));
        }
        self.source_rop_pair = pending;
    }

    fn push_bitmap(&mut self, bmp: &StretchDIBits, data_url: &str) -> String {
        let node = format!(
            "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\" href=\"{data_url}\"/>",
            bmp.x_dest, bmp.y_dest, bmp.cx_dest, bmp.cy_dest,
        );
        self.push_clipped(&node);
        node
    }

    /// [#6577] 스톡 오브젝트(`0x8000_0000 | index`)를 DC 에 반영한다.
    ///
    /// `SelectObject` 의 상당수가 스톡 핸들이다 — 156627451 내장 EMF 는 338건 중
    /// **197건(58%)** 이 스톡인데, 종전에는 `objects` 에 없다고 **그냥 무시**해서
    /// 직전 펜/브러시가 그대로 남았다. `NULL_PEN`/`NULL_BRUSH` 가 안 먹히니 모든
    /// 도형이 같은 색·같은 굵기로 뭉친다.
    ///
    /// 인덱스는 MS-EMF 2.1.31 StockObject: 0 WHITE_BRUSH · 1 LTGRAY · 2 GRAY ·
    /// 3 DKGRAY · 4 BLACK_BRUSH · 5 NULL_BRUSH · 6 WHITE_PEN · 7 BLACK_PEN ·
    /// 8 NULL_PEN. 폰트류(10~13)는 이 단계에서 다루지 않는다.
    fn stock_object(index: u32) -> Option<GraphicsObject> {
        const BS_SOLID: u32 = 0;
        const BS_NULL: u32 = 1;
        const PS_SOLID: u32 = 0;
        const PS_NULL: u32 = 5;
        let brush = |color: u32, style: u32| {
            Some(GraphicsObject::Brush(LogBrush {
                style,
                color,
                hatch: 0,
            }))
        };
        let pen = |color: u32, style: u32| {
            Some(GraphicsObject::Pen(LogPen {
                style,
                width: 1,
                width_kind: PenWidthKind::DevicePixel,
                _reserved: 0,
                color,
            }))
        };
        match index {
            0 => brush(0x00FF_FFFF, BS_SOLID),
            1 => brush(0x00C0_C0C0, BS_SOLID),
            2 => brush(0x0080_8080, BS_SOLID),
            3 => brush(0x0040_4040, BS_SOLID),
            4 => brush(0x0000_0000, BS_SOLID),
            5 => brush(0x0000_0000, BS_NULL),
            6 => pen(0x00FF_FFFF, PS_SOLID),
            7 => pen(0x0000_0000, PS_SOLID),
            8 => pen(0x0000_0000, PS_NULL),
            _ => None,
        }
    }

    fn select_object(&mut self, handle: u32) {
        let object = if handle & 0x8000_0000 != 0 {
            Self::stock_object(handle & 0x7FFF_FFFF)
        } else {
            self.objects.get(handle).cloned()
        };
        let Some(obj) = object else {
            return;
        };
        let dc = self.dc_stack.current_mut();
        match obj {
            GraphicsObject::Pen(p) => dc.pen = Some(p),
            GraphicsObject::Brush(b) => {
                dc.brush = Some(b);
                dc.pattern_brush = None;
            }
            GraphicsObject::PatternBrush(pattern) => {
                dc.brush = None;
                dc.pattern_brush = Some(pattern);
            }
            GraphicsObject::Font(f) => dc.font = Some(f),
        }
    }

    fn stroke_spec(&self) -> StrokeSpec {
        if let Some(p) = self.dc_stack.current().pen {
            // PS_NULL(5) → 스트로크 없음
            let is_null = (p.style & 0x0F) == 5;
            if is_null {
                StrokeSpec {
                    color: None,
                    width: 0.0,
                    width_kind: p.width_kind,
                }
            } else {
                StrokeSpec {
                    color: Some(colorref_to_rgb(p.color)),
                    width: p.width.max(1) as f32,
                    width_kind: p.width_kind,
                }
            }
        } else {
            StrokeSpec {
                color: Some("black".into()),
                width: 1.0,
                width_kind: PenWidthKind::DevicePixel,
            }
        }
    }

    fn fill_spec(&mut self) -> Option<String> {
        if let Some(pattern) = self.dc_stack.current().pattern_brush.clone() {
            let dc = self.dc_stack.current();
            let page = page_xform(dc).map_or(super::device_stroke::IDENTITY, |m| m.map(f64::from));
            let w = dc.world_xform;
            let world = [w.m11, w.m12, w.m21, w.m22, w.dx, w.dy].map(f64::from);
            let matrix = super::device_stroke::compose(page, world);
            let inverse = super::device_stroke::inverse(matrix)?;
            let origin = [
                1.0,
                0.0,
                0.0,
                1.0,
                f64::from(dc.brush_origin.0),
                f64::from(dc.brush_origin.1),
            ];
            let transform = if let Some(dpi) = self.reference_print_dpi {
                // 인쇄 드라이버는 무늬 픽셀을 차트 배율과 무관한 0.5pt로, 쪽 원점부터 깐다.
                let pixel = dpi / 144.0;
                let output = super::device_stroke::compose(self.root_xform, matrix);
                super::device_stroke::compose(
                    super::device_stroke::inverse(output)?,
                    [pixel, 0.0, 0.0, pixel, 0.0, 0.0],
                )
            } else {
                super::device_stroke::compose(inverse, origin)
            };
            // 같은 SVG 안에 여러 OLE fragment가 있어도 다른 타일의 ID가 충돌하지 않는다.
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            pattern.hash(&mut hash);
            for value in transform {
                value.to_bits().hash(&mut hash);
            }
            let id = format!("emf-pattern-{:016x}-{}", hash.finish(), self.pattern_count);
            self.pattern_count += 1;
            self.svg
                .push(&super::pattern_brush::definition(&pattern, &id, transform));
            return Some(format!("url(#{id})"));
        }
        if let Some(b) = self.dc_stack.current().brush {
            if b.style == 1 {
                None
            }
            // BS_NULL
            else {
                Some(colorref_to_rgb(b.color))
            }
        } else {
            Some("none".into())
        }
    }

    fn polygon_fill_rule(&self) -> &'static str {
        if self.dc_stack.current().poly_fill_mode == 2 {
            "nonzero"
        } else {
            "evenodd"
        }
    }

    fn emit_line_to(&mut self, to: &PointL) {
        let (x1, y1) = self.dc_stack.current().current_pos;
        let s = self.stroke_spec();
        let color = s.color.as_deref().unwrap_or("none");
        let node = format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{color}\" stroke-width=\"{:.2}\" fill=\"none\"/>",
            x1, y1, to.x, to.y, s.width,
        );
        if self.path_active {
            if self.path_d.is_empty() {
                let _ = write!(self.path_d, "M{x1} {y1} ");
            }
            let _ = write!(self.path_d, "L{} {} ", to.x, to.y);
        } else {
            self.push_stroked(&node, &s);
        }
        self.dc_stack.current_mut().current_pos = (to.x, to.y);
    }

    fn emit_rect(&mut self, r: &RectL, corner: Option<(i32, i32)>) {
        let stroke = self.stroke_spec();
        let fill = self.fill_spec().unwrap_or_else(|| "none".into());
        let stroke_color = stroke.color.as_deref().unwrap_or("none");
        let (rx_attr, ry_attr) = match corner {
            Some((cw, ch)) => (format!(" rx=\"{}\"", cw / 2), format!(" ry=\"{}\"", ch / 2)),
            None => (String::new(), String::new()),
        };
        let node = format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{rx_attr}{ry_attr} fill=\"{fill}\" stroke=\"{stroke_color}\" stroke-width=\"{:.2}\"/>",
            r.left, r.top, r.width(), r.height(), stroke.width,
        );
        self.push_stroked(&node, &stroke);
    }

    fn emit_ellipse(&mut self, r: &RectL) {
        let stroke = self.stroke_spec();
        let fill = self.fill_spec().unwrap_or_else(|| "none".into());
        let cx = (r.left + r.right) / 2;
        let cy = (r.top + r.bottom) / 2;
        let rx = (r.right - r.left).abs() / 2;
        let ry = (r.bottom - r.top).abs() / 2;
        let stroke_color = stroke.color.as_deref().unwrap_or("none");
        let node = format!(
            "<ellipse cx=\"{cx}\" cy=\"{cy}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"{fill}\" stroke=\"{stroke_color}\" stroke-width=\"{:.2}\"/>",
            stroke.width,
        );
        self.push_stroked(&node, &stroke);
    }

    fn emit_arc_like(&mut self, r: &RectL, start: &PointL, end: &PointL, kind: ArcKind) {
        // 근사: arc은 시작점→끝점 단순 선, chord는 같음, pie는 중심까지 삼각형 폐곡선.
        // 단계 12는 SVG arc path로 표현.
        let cx = (r.left + r.right) as f32 / 2.0;
        let cy = (r.top + r.bottom) as f32 / 2.0;
        let rx = (r.right - r.left).abs() as f32 / 2.0;
        let ry = (r.bottom - r.top).abs() as f32 / 2.0;
        let (s, e) = (start, end);
        let stroke = self.stroke_spec();
        let fill = match kind {
            ArcKind::Arc => "none".to_string(),
            ArcKind::Chord | ArcKind::Pie => self.fill_spec().unwrap_or_else(|| "none".into()),
        };
        let d = match kind {
            ArcKind::Arc => format!("M {} {} A {} {} 0 0 1 {} {}", s.x, s.y, rx, ry, e.x, e.y),
            ArcKind::Chord => format!("M {} {} A {} {} 0 0 1 {} {} Z", s.x, s.y, rx, ry, e.x, e.y),
            ArcKind::Pie => format!(
                "M {cx} {cy} L {} {} A {} {} 0 0 1 {} {} Z",
                s.x, s.y, rx, ry, e.x, e.y
            ),
        };
        let stroke_color = stroke.color.as_deref().unwrap_or("none");
        let node = format!(
            "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{stroke_color}\" stroke-width=\"{:.2}\"/>",
            stroke.width,
        );
        self.push_stroked(&node, &stroke);
    }

    fn emit_polyline16(&mut self, points: &[(i16, i16)], close: bool) {
        if points.is_empty() {
            return;
        }
        let pts: String = points
            .iter()
            .map(|(x, y)| format!("{x},{y}"))
            .collect::<Vec<_>>()
            .join(" ");
        let stroke = self.stroke_spec();
        let fill = if close {
            self.fill_spec().unwrap_or_else(|| "none".into())
        } else {
            "none".into()
        };
        let tag = if close { "polygon" } else { "polyline" };
        let stroke_color = stroke.color.as_deref().unwrap_or("none");
        let node = format!(
            "<{tag} points=\"{pts}\" fill=\"{fill}\" fill-rule=\"{}\" stroke=\"{stroke_color}\" stroke-width=\"{:.2}\"/>",
            self.polygon_fill_rule(),
            stroke.width,
        );
        let bounds = (close && stroke.color.is_none() && fill.starts_with("rgb"))
            .then(|| axis_aligned_rect(points))
            .flatten();
        match bounds {
            Some(bounds) => self.push_fill_band(node, bounds),
            None => self.push_stroked(&node, &stroke),
        }
    }

    /// 변을 맞댄 채움 사각형은 경계를 흐리지 않고 내보낸다.
    ///
    /// GDI는 한 픽셀을 한 사각형에만 준다. 각각 경계를 흐리면 맞닿은 픽셀에서 둘 다
    /// 일부만 덮어, 색 띠를 이어 칠한 그러데이션 사이로 바탕이 비친다. 홀로 선
    /// 사각형은 얇은 막대가 사라지지 않게 그대로 둔다.
    fn push_fill_band(&mut self, mut node: String, bounds: [i16; 4]) {
        let dc = self.dc_stack.current();
        let w = dc.world_xform;
        let transform = ([w.m11, w.m12, w.m21, w.m22, w.dx, w.dy], page_xform(dc));
        let mut crisp = false;
        if let Some(previous) = self.fill_band.take() {
            if previous.transform == transform && share_full_edge(previous.bounds, bounds) {
                crisp = true;
                if !previous.crisp {
                    self.svg
                        .add_attribute_after(previous.from, &previous.node, CRISP_EDGES);
                }
            }
        }
        if crisp {
            node.insert_str(node.len() - "/>".len(), CRISP_EDGES);
        }
        let from = self.svg.len();
        self.push_clipped(&node);
        self.fill_band = Some(FillBand {
            bounds,
            transform,
            from,
            node,
            crisp,
        });
    }

    /// 중첩된 윤곽도 하나의 채움 영역으로 해석하므로 다각형을 따로 칠하지 않는다.
    /// 꺾은선 묶음은 닫지도 채우지도 않는다.
    fn emit_poly_points16(&mut self, polygons: &[Vec<(i16, i16)>], close: bool) {
        let mut d = String::new();
        for polygon in polygons {
            let Some((x, y)) = polygon.first() else {
                continue;
            };
            let _ = write!(d, "M{x} {y}");
            for (x, y) in &polygon[1..] {
                let _ = write!(d, " L{x} {y}");
            }
            d.push_str(if close { " Z " } else { " " });
        }
        if d.is_empty() {
            return;
        }
        if self.path_active {
            self.path_d.push_str(&d);
            return;
        }
        let fill = close
            .then(|| self.fill_spec())
            .flatten()
            .unwrap_or_else(|| "none".into());
        let stroke = self.stroke_spec();
        let color = stroke.color.as_deref().unwrap_or("none");
        let node = format!("<path d=\"{d}\" fill=\"{fill}\" fill-rule=\"{}\" stroke=\"{color}\" stroke-width=\"{}\"{}/>", self.polygon_fill_rule(), stroke.width, if close { String::new() } else { self.geometric_line_ends() });
        self.push_stroked(&node, &stroke);
    }

    /// 기하 펜(`PS_GEOMETRIC`)의 선 끝과 이음 모양(MS-EMF 2.1.25 PenStyle).
    fn geometric_line_ends(&self) -> String {
        let Some(style) = self
            .dc_stack
            .current()
            .pen
            .map(|pen| pen.style)
            .filter(|style| style & 0x0001_0000 != 0)
        else {
            return String::new();
        };
        let cap = match style & 0x0F00 {
            0x0000 => "round",
            0x0100 => "square",
            _ => "butt",
        };
        let join = match style & 0xF000 {
            0x0000 => "round",
            0x1000 => "bevel",
            _ => "miter",
        };
        format!(" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\"")
    }

    fn emit_polybezier16(&mut self, points: &[(i16, i16)]) {
        if points.is_empty() {
            return;
        }
        let mut d = format!("M{} {}", points[0].0, points[0].1);
        // EMF PolyBezier: 첫 점은 시작점, 이후 3점씩 제어1 제어2 끝점(C 커맨드).
        let mut i = 1;
        while i + 2 < points.len() + 1 && i + 2 <= points.len() {
            let (c1x, c1y) = points[i];
            let (c2x, c2y) = points[i + 1];
            let (ex, ey) = points[i + 2];
            let _ = write!(d, " C{c1x} {c1y} {c2x} {c2y} {ex} {ey}");
            i += 3;
        }
        if self.path_active {
            self.path_d.push(' ');
            self.path_d.push_str(&d);
            return;
        }
        let stroke = self.stroke_spec();
        let stroke_color = stroke.color.as_deref().unwrap_or("none");
        let node = format!(
            "<path d=\"{d}\" fill=\"none\" stroke=\"{stroke_color}\" stroke-width=\"{:.2}\"/>",
            stroke.width,
        );
        self.push_stroked(&node, &stroke);
    }

    /// [#6577] `EMR_POLYLINETO16` — 현재 위치에서 이어지는 선분열을 패스에 누적한다.
    ///
    /// 패스 기반 EMF(Office·Illustrator 내장본)는 도형을 거의 전부
    /// `BeginPath → MoveTo → {PolylineTo16 | PolyBezierTo16}* → CloseFigure → FillPath`
    /// 로 표현한다. 이 두 레코드가 없으면 패스가 비어 채움이 통째로 사라진다
    /// (156627451 내장 EMF: POLYBEZIERTO16 758건 · POLYLINETO16 644건).
    fn emit_polyline_to16(&mut self, points: &[(i16, i16)]) {
        if points.is_empty() {
            return;
        }
        if !self.path_active {
            // 패스 밖의 `…To` 는 현재 위치에서 시작하는 선분열로 그린다.
            let (cx, cy) = self.dc_stack.current().current_pos;
            let mut all = vec![(cx as i16, cy as i16)];
            all.extend_from_slice(points);
            self.emit_polyline16(&all, false);
        } else {
            for (x, y) in points {
                let _ = write!(self.path_d, " L{x} {y}");
            }
        }
        if let Some((x, y)) = points.last() {
            self.dc_stack.current_mut().current_pos = (i32::from(*x), i32::from(*y));
        }
    }

    /// [#6577] `EMR_POLYBEZIERTO16` — 현재 위치에서 이어지는 3차 베지에열.
    fn emit_polybezier_to16(&mut self, points: &[(i16, i16)]) {
        if points.len() < 3 {
            return;
        }
        let mut d = String::new();
        let mut i = 0;
        while i + 2 < points.len() {
            let (c1x, c1y) = points[i];
            let (c2x, c2y) = points[i + 1];
            let (ex, ey) = points[i + 2];
            let _ = write!(d, " C{c1x} {c1y} {c2x} {c2y} {ex} {ey}");
            i += 3;
        }
        if self.path_active {
            self.path_d.push_str(&d);
        } else {
            let (cx, cy) = self.dc_stack.current().current_pos;
            let stroke = self.stroke_spec();
            let stroke_color = stroke.color.as_deref().unwrap_or("none");
            let node = format!(
                "<path d=\"M{cx} {cy}{d}\" fill=\"none\" stroke=\"{stroke_color}\" stroke-width=\"{:.2}\"/>",
                stroke.width,
            );
            self.push_stroked(&node, &stroke);
        }
        if let Some((x, y)) = points.get(i.saturating_sub(1)).or_else(|| points.last()) {
            self.dc_stack.current_mut().current_pos = (i32::from(*x), i32::from(*y));
        }
    }

    /// 바깥 WMF는 같은 펜을 자기 창의 정수 폭으로 적는다. 한 칸보다 가는 펜은 한 칸이다.
    fn reference_pen_width(
        &self,
        stroke: &StrokeSpec,
        dc_matrix: super::device_stroke::Matrix,
    ) -> Option<f64> {
        let unit = self.reference_pen_unit?;
        if stroke.width_kind == PenWidthKind::DevicePixel {
            return Some(unit);
        }
        let output = super::device_stroke::compose(self.root_xform, dc_matrix);
        let width = f64::from(stroke.width) * output[0].hypot(output[1]);
        Some((width / unit).round().max(1.0) * unit)
    }

    /// 기하 선은 기존 변환을 사용하고 장치 선은 변환된 경로에 폭을 적용한다.
    fn push_stroked(&mut self, node: &str, stroke: &StrokeSpec) {
        let normalized = if stroke.color.is_some()
            && (stroke.width_kind == PenWidthKind::DevicePixel || self.reference_pen_unit.is_some())
        {
            let dc = self.dc_stack.current();
            let page = page_xform(dc)
                .map(|m| m.map(f64::from))
                .unwrap_or(super::device_stroke::IDENTITY);
            let w = dc.world_xform;
            let world = [w.m11, w.m12, w.m21, w.m22, w.dx, w.dy].map(f64::from);
            let dc_matrix = super::device_stroke::compose(page, world);
            let width = self
                .device_pixel_width
                .or_else(|| self.reference_pen_width(stroke, dc_matrix))
                .or_else(|| self.reference_print_dpi.map(|_| self.root_xform[0].abs()));
            let matrix = if width.is_some() {
                super::device_stroke::compose(self.root_xform, dc_matrix)
            } else {
                dc_matrix
            };
            // PS_DOT의 인쇄 선분과 공백은 각각 1/25인치(2.88pt)다.
            let dot = self
                .reference_print_dpi
                .filter(|_| dc.pen.is_some_and(|p| p.style & 0x0f == 2))
                .map(|dpi| dpi / 25.0);
            super::device_stroke::normalize(node, matrix, width.unwrap_or(1.0), dot)
        } else {
            None
        };
        self.push_clipped(normalized.as_deref().unwrap_or(node));
    }

    /// [#6577 ④] 도형 노드 하나를 현재 DC 의 월드 변환·클립을 반영해 방출한다.
    ///
    /// ⚠ **퇴화 사각형(`right <= left` 또는 `bottom <= top`)은 클립을 걸지 않는다.**
    /// 규약만 보면 빈 클립 영역은 "그리지 말라"로 읽히지만, 실측이 반대다.
    /// 156627451 내장 EMF 는 `(0,0,0,0)` 을 4건 쓰는데 **그 안에 아이콘 4개(QPU 칩·
    /// 알고리즘 노드·네트워크 구·센싱 호)가 들어 있다.** 한/글은 그 아이콘들을 그린다.
    /// 억제하도록 만들었더니 넷 다 사라졌다 — 작성기가 무의미한 사각형을 no-op 로
    /// 쓰는 것이다.
    ///
    /// 그 밖의 사각형은 `<g clip-path="url(#…)">` 로 감싼다. 같은 사각형은 id 를
    /// 재사용한다(이 파일은 12건이지만 서로 다른 사각형은 5개뿐).
    fn push_clipped(&mut self, node: &str) {
        // 클립은 `INTERSECTCLIPRECT` 시점에 장치 좌표로 굳는다. 뒤에 바뀐 월드·페이지
        // 변환은 도형에만 걸리므로 두 변환을 모두 클립 **안쪽**에 둔다.
        let node = self.page_wrap(&self.world_wrap(node));
        let Some((l, t, r, b)) = self.dc_stack.current().clip_rect else {
            self.svg.push(&node);
            return;
        };
        if r <= l || b <= t {
            self.svg.push(&node);
            return;
        }
        let key = [l, t, r, b].map(f64::to_bits);
        if !self.clip_ids.contains_key(&key) {
            // 한 쪽에 여러 EMF가 놓여도 다른 그림의 클립을 가리키지 않게 한다.
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            self.root_xform.map(f64::to_bits).hash(&mut hash);
            key.hash(&mut hash);
            let id = format!("emfclip-{:016x}", hash.finish());
            let def = format!(
                "<clipPath id=\"{id}\"><rect x=\"{l}\" y=\"{t}\" width=\"{}\" height=\"{}\"/></clipPath>",
                r - l,
                b - t,
            );
            self.svg.push(&def);
            self.clip_ids.insert(key, id);
        }
        let id = self.clip_ids.get(&key).cloned().unwrap_or_default();
        let clipped = format!("<g clip-path=\"url(#{id})\">{node}</g>");
        self.svg.push(&clipped);
    }

    /// [#7266] 페이지 변환(논리 → 장치)을 `<g transform="matrix(…)">` 로 감싼다.
    ///
    /// 종전에는 `SetMapMode`·`SetWindow*`·`SetViewport*` 를 DC 에 **담아만 두고 아무도
    /// 쓰지 않아서**, 논리 좌표로 적힌 도형이 장치 좌표인 양 그려졌다. 156564340 의
    /// 포스터 EMF 는 `MM_ANISOTROPIC` 에 window 37,094×52,391 / viewport 1,191×1,684 이라
    /// `EMR_STRETCHDIBITS` 의 dest 가 31배로 커진다 — 그림의 왼쪽 위 3%만 셀에 들어와
    /// 흰 여백만 보인다.
    ///
    /// 클립은 장치 좌표이므로 이 변환은 클립 안쪽이다(월드 → 페이지 → 클립).
    ///
    /// 고정 비율 map mode(`MM_LOMETRIC`..`MM_TWIPS`, 2..6)는 장치 해상도에서 비율을
    /// 유도해야 하는데 코퍼스에 표본이 없어 종전처럼 항등으로 둔다 — 미구현이다.
    fn page_wrap(&self, node: &str) -> String {
        let Some(m) = page_xform(self.dc_stack.current()) else {
            return node.to_string();
        };
        format!(
            "<g transform=\"matrix({} {} {} {} {} {})\">{node}</g>",
            fmt_f32(m[0]),
            fmt_f32(m[1]),
            fmt_f32(m[2]),
            fmt_f32(m[3]),
            fmt_f32(m[4]),
            fmt_f32(m[5]),
        )
    }

    /// [#6577 ④] 월드 변환이 걸려 있으면 도형을 `<g transform="matrix(…)">` 로 감싼다.
    ///
    /// 종전에는 `SetWorldTransform`·`ModifyWorldTransform` 을 **받고도 버렸다**. 이
    /// 파일군의 아이콘은 원본 기하를 `0.062` 로 축소해 그리는데, 변환을 버리면 16배로
    /// 그려져 화면 전체를 덮는 덩어리가 된다.
    fn world_wrap(&self, node: &str) -> String {
        let x = self.dc_stack.current().world_xform;
        if is_identity(&x) {
            return node.to_string();
        }
        format!(
            "<g transform=\"matrix({} {} {} {} {} {})\">{node}</g>",
            fmt_f32(x.m11),
            fmt_f32(x.m12),
            fmt_f32(x.m21),
            fmt_f32(x.m22),
            fmt_f32(x.dx),
            fmt_f32(x.dy),
        )
    }

    fn emit_path(&mut self, fill: Option<String>, stroke: Option<StrokeSpec>) {
        if self.path_d.is_empty() {
            return;
        }
        let fill_attr = fill.as_deref().unwrap_or("none");
        let (stroke_color, stroke_width) = stroke.as_ref().map_or(("none", 0.0_f32), |s| {
            (s.color.as_deref().unwrap_or("none"), s.width)
        });
        let node = format!(
            "<path d=\"{}\" fill=\"{fill_attr}\" fill-rule=\"{}\" stroke=\"{stroke_color}\" stroke-width=\"{:.2}\"/>",
            self.path_d.trim(),
            self.polygon_fill_rule(),
            stroke_width,
        );
        if let Some(stroke) = &stroke {
            self.push_stroked(&node, stroke);
        } else {
            self.push_clipped(&node);
        }
        self.path_d.clear();
    }
}

/// 좌표축에 나란한 사각형이면 그 경계를 돌려준다.
fn axis_aligned_rect(points: &[(i16, i16)]) -> Option<[i16; 4]> {
    let corners = match points {
        [a, b, c, d] => [*a, *b, *c, *d],
        [a, b, c, d, end] if a == end => [*a, *b, *c, *d],
        _ => return None,
    };
    let [a, b, c, d] = corners;
    let aligned = (a.0 == b.0 && b.1 == c.1 && c.0 == d.0 && d.1 == a.1)
        || (a.1 == b.1 && b.0 == c.0 && c.1 == d.1 && d.0 == a.0);
    let rect = [a.0.min(c.0), a.1.min(c.1), a.0.max(c.0), a.1.max(c.1)];
    (aligned && rect[0] < rect[2] && rect[1] < rect[3]).then_some(rect)
}

/// 두 사각형이 한 변 전체를 맞대는지 본다.
fn share_full_edge(a: [i16; 4], b: [i16; 4]) -> bool {
    let side = (a[1], a[3]) == (b[1], b[3]) && (a[2] == b[0] || b[2] == a[0]);
    let stacked = (a[0], a[2]) == (b[0], b[2]) && (a[3] == b[1] || b[3] == a[1]);
    side || stacked
}

/// 논리 좌표 클립 사각형을 그 시점의 월드·페이지 변환으로 장치 좌표에 옮긴다.
///
/// MS-EMF 2.3.2.3: 사각형은 논리 단위이고, GDI 클립 영역은 장치 단위다. 기울인
/// 변환에서는 네 꼭짓점을 감싸는 사각형을 쓴다.
fn device_clip_rect(dc: &super::device_context::DeviceContext, r: &RectL) -> (f64, f64, f64, f64) {
    let w = dc.world_xform;
    let world = [w.m11, w.m12, w.m21, w.m22, w.dx, w.dy].map(f64::from);
    let page = page_xform(dc).map_or(super::device_stroke::IDENTITY, |m| m.map(f64::from));
    let m = super::device_stroke::compose(page, world);
    // 빈 사각형은 부호가 뒤집히지 않게 그대로 둔다.
    if r.right <= r.left || r.bottom <= r.top {
        return (
            f64::from(r.left),
            f64::from(r.top),
            f64::from(r.right),
            f64::from(r.bottom),
        );
    }
    let (xs, ys) = ([r.left, r.right], [r.top, r.bottom]);
    let mut out = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for x in xs.map(f64::from) {
        for y in ys.map(f64::from) {
            let px = m[0] * x + m[2] * y + m[4];
            let py = m[1] * x + m[3] * y + m[5];
            out = (out.0.min(px), out.1.min(py), out.2.max(px), out.3.max(py));
        }
    }
    out
}

/// 행벡터 규약(GDI)에서 `p` 를 먼저, `q` 를 나중에 적용하는 합성.
fn mul_xform(p: &XForm, q: &XForm) -> XForm {
    XForm {
        m11: p.m11 * q.m11 + p.m12 * q.m21,
        m12: p.m11 * q.m12 + p.m12 * q.m22,
        m21: p.m21 * q.m11 + p.m22 * q.m21,
        m22: p.m21 * q.m12 + p.m22 * q.m22,
        dx: p.dx * q.m11 + p.dy * q.m21 + q.dx,
        dy: p.dx * q.m12 + p.dy * q.m22 + q.dy,
    }
}

/// [#7266] DC 의 map mode + window/viewport 로 페이지 변환(논리 → 장치)을 만든다.
///
/// MS-EMF 2.1.21 MapMode: `MM_TEXT`(1) 은 1:1 이고, `MM_ISOTROPIC`(7)·
/// `MM_ANISOTROPIC`(8) 만 window/viewport extent 로 비율을 정한다. `MM_ISOTROPIC` 은
/// 두 축의 단위 크기가 같아야 하므로 절댓값이 작은 쪽 배율을 두 축에 쓰고 부호만 살린다.
///
/// 항등이면 `None` — 감싸는 `<g>` 를 만들지 않는다.
fn page_xform(dc: &super::device_context::DeviceContext) -> Option<[f32; 6]> {
    const MM_ISOTROPIC: u32 = 7;
    const MM_ANISOTROPIC: u32 = 8;

    let (mut sx, mut sy) = (1.0_f32, 1.0_f32);
    if matches!(dc.map_mode, MM_ISOTROPIC | MM_ANISOTROPIC) {
        if dc.window_ext.0 == 0 || dc.window_ext.1 == 0 {
            return None;
        }
        sx = dc.viewport_ext.0 as f32 / dc.window_ext.0 as f32;
        sy = dc.viewport_ext.1 as f32 / dc.window_ext.1 as f32;
        if !sx.is_finite() || !sy.is_finite() {
            return None;
        }
        if dc.map_mode == MM_ISOTROPIC {
            let unit = sx.abs().min(sy.abs());
            sx = unit.copysign(sx);
            sy = unit.copysign(sy);
        }
    }
    let tx = dc.viewport_org.0 as f32 - dc.window_org.0 as f32 * sx;
    let ty = dc.viewport_org.1 as f32 - dc.window_org.1 as f32 * sy;

    let identity =
        (sx - 1.0).abs() < 1e-6 && (sy - 1.0).abs() < 1e-6 && tx.abs() < 1e-6 && ty.abs() < 1e-6;
    if identity {
        return None;
    }
    Some([sx, 0.0, 0.0, sy, tx, ty])
}

fn is_identity(x: &XForm) -> bool {
    (x.m11 - 1.0).abs() < 1e-6
        && x.m12.abs() < 1e-6
        && x.m21.abs() < 1e-6
        && (x.m22 - 1.0).abs() < 1e-6
        && x.dx.abs() < 1e-6
        && x.dy.abs() < 1e-6
}

fn fmt_f32(v: f32) -> String {
    format!("{v:.6}")
}

#[derive(Copy, Clone)]
enum ArcKind {
    Arc,
    Chord,
    Pie,
}

#[derive(Debug, Clone)]
pub struct StrokeSpec {
    pub color: Option<String>,
    pub width: f32,
    pub width_kind: PenWidthKind,
}

/// 목적 색을 남길 픽셀이 투명한 RGBA 그림을 PNG data URL로 옮긴다.
fn rgba_to_png_data_url(width: u32, height: u32, rgba: Vec<u8>) -> Option<String> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_raw(width, height, rgba)?
        .write_to(&mut png, image::ImageFormat::Png)
        .ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
    Some(format!("data:image/png;base64,{b64}"))
}

/// DIB(BITMAPINFO + bits)를 BMP 파일 포맷으로 래핑한 후 PNG 로 변환하여 base64 data URL로 반환.
///
/// BMP 파일 헤더(14B): `"BM"` + file_size(u32) + reserved(u32)=0 + data_offset(u32)
///
/// [Task #860] SVG renderer (rsvg-convert, 브라우저) 가 `data:image/bmp` URI 미지원 →
/// `data:image/png` 로 재인코딩 (svg.rs:1118 / shape_layout.rs:1063 과 동일 정책).
/// BMP decode 실패 시 fallback 으로 BMP URI 반환 (graceful degradation).
pub(super) fn dib_to_bmp_data_url(bmi: &[u8], bits: &[u8]) -> String {
    let bmp = dib_to_bmp(bmi, bits);

    if let Some(png) = crate::renderer::svg::bmp_bytes_to_png_bytes(&bmp) {
        let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
        format!("data:image/png;base64,{b64}")
    } else {
        // fallback: BMP (decode 실패 시)
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bmp);
        format!("data:image/bmp;base64,{b64}")
    }
}

/// DIB에 파일 머리글을 붙인다.
pub(super) fn dib_to_bmp(bmi: &[u8], bits: &[u8]) -> Vec<u8> {
    let bmi_size = bmi.len() as u32;
    let bits_size = bits.len() as u32;
    let file_size = 14 + bmi_size + bits_size;
    let data_offset = 14 + bmi_size;

    let mut bmp = Vec::with_capacity(file_size as usize);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&file_size.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&data_offset.to_le_bytes());
    bmp.extend_from_slice(bmi);
    bmp.extend_from_slice(bits);
    bmp
}
