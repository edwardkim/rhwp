use crate::wmf::converter::{svg::util::css_color_from_color_ref, *};

#[derive(Clone, Debug)]
pub struct DeviceContext {
    // graphics object
    pub object_table: GraphicsObjects,

    // structures
    pub drawing_position: PointS,
    pub text_bk_color: ColorRef,
    pub text_color: ColorRef,
    pub window: Window,

    // graphics props
    pub bk_mode: MixMode,
    pub clipping_region: Option<Rect>,
    pub poly_fill_mode: PolyFillMode,
    pub text_align_horizontal: TextAlignmentMode,
    pub text_align_vertical: VerticalTextAlignmentMode,
    pub text_align_update_cp: bool,

    pub draw_mode: Option<BinaryRasterOperation>,
    pub map_mode: MapMode,
}

impl Default for DeviceContext {
    fn default() -> Self {
        Self {
            object_table: GraphicsObjects::new(0),
            bk_mode: MixMode::TRANSPARENT,
            clipping_region: None,
            drawing_position: PointS { x: 0, y: 0 },
            draw_mode: None,
            map_mode: MapMode::MM_TEXT,
            poly_fill_mode: PolyFillMode::ALTERNATE,
            text_align_horizontal: TextAlignmentMode::TA_LEFT,
            // [#6919] **재생 DC 의 기본 세로 정렬은 `TA_TOP` 이다.**
            //
            // [MS-WMF] 2.1.2.18 TextAlignmentMode 의 기본값은
            // `TA_LEFT | TA_TOP | TA_NOUPDATECP`(= 0x0000) 다 — `TA_BASELINE`(0x0018)이
            // 아니다. `META_SETTEXTALIGN` 이 하나도 없는 metafile 에서는 이 기본값이
            // 그대로 쓰이므로, `META_EXTTEXTOUT` 의 `y` 는 **글자 셀의 위끝**이고
            // baseline 은 `y + ascent` 다.
            //
            // 종전 기본값(`VTA_BASELINE`)은 `#965` 가 이미 구현해 둔 cell-top 보정
            // (`ext_text_out` 의 `+0.8em`)에 **도달하지 못하게** 만들어, 그런 metafile 의
            // 글자가 통째로 한 줄 위로 올라갔다(148726703 6~8쪽 차트 제목이 테두리에
            // 걸려 잘림 — GDI+ 정답지 y 9.5..20.0 vs rhwp 4.3..13.0).
            //
            // `SetTextAlign` 을 부르는 metafile 은 그 핸들러가 비트를 그대로 읽으므로
            // (`v_bits == 0x0018 → VTA_BASELINE`) 불변이다.
            text_align_vertical: VerticalTextAlignmentMode::VTA_TOP,
            text_align_update_cp: false,
            text_bk_color: ColorRef::white(),
            text_color: ColorRef::black(),
            window: Window::new(),
        }
    }
}

// mutations
impl DeviceContext {
    pub fn bk_mode(mut self, bk_mode: MixMode) -> Self {
        self.bk_mode = bk_mode;
        self
    }

    pub fn create_object_table(mut self, length: u16) -> Self {
        self.object_table = GraphicsObjects::new(length as usize);
        self
    }

    pub fn clipping_region(mut self, clipping_region: Rect) -> Self {
        let clipping_region = if let Some(ref existing) = self.clipping_region {
            if let Some(overlap_region) = existing.overlap(&clipping_region) {
                overlap_region
            } else {
                clipping_region
            }
        } else {
            clipping_region
        };

        self.clipping_region = clipping_region.into();
        self
    }

    pub fn drawing_position(mut self, drawing_position: PointS) -> Self {
        self.drawing_position = drawing_position;
        self
    }

    pub fn draw_mode(mut self, draw_mode: BinaryRasterOperation) -> Self {
        self.draw_mode = draw_mode.into();
        self
    }

    pub fn extend_window(self, p: &PointS) -> Self {
        // SetWindowExt 또는 Placeable 헤더로 명시적으로 설정된 경우 자동 확장하지 않음
        if self.window.ext_explicitly_set {
            return self;
        }

        let (mut x, mut y) = (0, 0);

        if self.window.x < p.x {
            x = p.x;
        }

        if self.window.y < p.y {
            y = p.y;
        }

        if x > 0 && y > 0 {
            self.window_ext(x, y)
        } else {
            self
        }
    }

    pub fn map_mode(mut self, map_mode: MapMode) -> Self {
        self.map_mode = map_mode;
        self
    }

    pub fn poly_fill_mode(mut self, poly_fill_mode: PolyFillMode) -> Self {
        self.poly_fill_mode = poly_fill_mode;
        self
    }

    pub fn text_align_horizontal(mut self, text_align_horizontal: TextAlignmentMode) -> Self {
        self.text_align_horizontal = text_align_horizontal;
        self
    }

    pub fn text_align_vertical(mut self, text_align_vertical: VerticalTextAlignmentMode) -> Self {
        self.text_align_vertical = text_align_vertical;
        self
    }

    pub fn text_align_update_cp(mut self, text_align_update_cp: bool) -> Self {
        self.text_align_update_cp = text_align_update_cp;
        self
    }

    pub fn text_bk_color(mut self, text_bk_color: ColorRef) -> Self {
        self.text_bk_color = text_bk_color;
        self
    }

    pub fn text_color(mut self, text_color: ColorRef) -> Self {
        self.text_color = text_color;
        self
    }

    pub fn window_ext(mut self, x: i16, y: i16) -> Self {
        self.window = self.window.ext(x, y);
        self
    }

    /// SaveDC 안에서 이미 정한 창을 다른 크기로 다시 정하는 META_SETWINDOWEXT.
    pub fn nested_window_ext(mut self, x: i16, y: i16) -> Self {
        self.window = self.window.nested_ext(x, y);
        self
    }

    pub fn window_origin(mut self, x: i16, y: i16) -> Self {
        self.window = self.window.origin(x, y);
        self
    }

    pub fn window_scale(mut self, x: f32, y: f32) -> Self {
        self.window = self.window.scale(x, y);
        self
    }

    pub fn viewport_scale(mut self, x_num: i16, x_denom: i16, y_num: i16, y_denom: i16) -> Self {
        self.window = self.window.scale_viewport(x_num, x_denom, y_num, y_denom);
        self
    }
}

impl DeviceContext {
    pub fn as_css_text_align(&self) -> String {
        match self.text_align_horizontal {
            TextAlignmentMode::TA_CENTER => "middle".to_owned(),
            TextAlignmentMode::TA_RIGHT => "end".to_owned(),
            _ => "start".to_owned(),
        }
    }

    pub fn as_css_text_align_vertical(&self) -> String {
        match self.text_align_vertical {
            VerticalTextAlignmentMode::VTA_BOTTOM => "text-bottom".to_owned(),
            // VTA_TOP: y 좌표에서 이미 ascent를 보정했으므로 기본 baseline 사용
            VerticalTextAlignmentMode::VTA_TOP => "auto".to_owned(),
            VerticalTextAlignmentMode::VTA_CENTER => "central".to_owned(),
            _ => "auto".to_owned(),
        }
    }

    pub fn point_s_to_absolute_point(&self, point: &PointS) -> PointS {
        let (x, y) = self
            .window
            .to_device(f32::from(point.x), f32::from(point.y));

        PointS {
            x: x as i16,
            y: y as i16,
        }
    }

    pub fn point_s_to_relative_point(&self, point: &PointS) -> PointS {
        let (x, y) = self
            .window
            .to_device(f32::from(point.x), f32::from(point.y));

        PointS {
            x: (x as i16).saturating_add(self.drawing_position.x),
            y: (y as i16).saturating_add(self.drawing_position.y),
        }
    }

    /// [#6617] 블릿(BitBlt·StretchBlt·DIB 계열) 목적 사각형을 장치 좌표로 옮긴다.
    ///
    /// 두 모서리 `(x, y)`·`(x + width, y + height)` 를 각각 창 매핑으로 보내고 작은 쪽을
    /// 원점으로 삼는다. GDI 의 뒤집기는 논리 폭/높이 부호와 창 축 방향의 **곱**으로
    /// 정해지므로, 장치 좌표에서 두 번째 모서리가 첫 모서리보다 앞이면 그 축을 뒤집는다.
    /// y-up 창(SetWindowExt y<0)의 음수 높이 DIB 는 두 부호가 상쇄돼 바로 선 그림이다
    /// (bitmap.hwp OLE 표현, 156462405 7쪽 인물 사진).
    pub fn blit_dest_rect(&self, x: i16, y: i16, width: i16, height: i16) -> BlitDestRect {
        // #11056 마지막 화소 번호로 적힌 축은 장치 좌표로 확대하기 전에
        // 양쪽이 모두 닫히는지 검사한다. 부분 비트맵은 원래 배율을 유지한다.
        if x == 0
            && y == 0
            && (0..=1).contains(&(i32::from(width) - i32::from(self.window.x)))
            && (0..=1).contains(&(i32::from(height) - i32::from(self.window.y)))
        {
            if let Some((w, h)) = self.window.nested_device_extent() {
                return BlitDestRect {
                    x: 0,
                    y: 0,
                    width: i32::from(w),
                    height: i32::from(h),
                    flip_x: false,
                    flip_y: false,
                };
            }
        }
        let (x0, y0) = self.window.to_device(f32::from(x), f32::from(y));
        let (x1, y1) = self.window.to_device(
            f32::from(x) + f32::from(width),
            f32::from(y) + f32::from(height),
        );
        let (ix0, iy0, ix1, iy1) = (x0 as i32, y0 as i32, x1 as i32, y1 as i32);
        BlitDestRect {
            x: ix0.min(ix1),
            y: iy0.min(iy1),
            // [fuzz] f32→i32 변환은 극단 배율에서 i32 끝값으로 포화되어 차가 넘칠 수 있다.
            width: i32::try_from(ix1.abs_diff(ix0)).unwrap_or(i32::MAX),
            height: i32::try_from(iy1.abs_diff(iy0)).unwrap_or(i32::MAX),
            flip_x: ix1 < ix0,
            flip_y: iy1 < iy0,
        }
    }

    pub fn poly_fill_rule(&self) -> String {
        match self.poly_fill_mode {
            PolyFillMode::ALTERNATE => "evenodd",
            PolyFillMode::WINDING => "nonzero",
        }
        .to_owned()
    }

    pub fn text_color_as_css_color(&self) -> String {
        css_color_from_color_ref(&self.text_color)
    }
}

/// [#6617] 장치(viewBox) 좌표로 정규화한 블릿 목적 사각형. 폭·높이는 0 이상이고
/// 뒤집힘은 `flip_x`/`flip_y` 로 따로 든다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlitDestRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub flip_x: bool,
    pub flip_y: bool,
}

#[derive(Clone, Debug)]
pub struct Window {
    pub x: i16,
    pub y: i16,
    pub origin_x: i16,
    pub origin_y: i16,
    pub scale_x: f32,
    pub scale_y: f32,
    /// SetWindowExt가 명시적으로 호출되었는지 여부
    pub ext_explicitly_set: bool,
    /// SetWindowExt x < 0 — 논리 x 가 커질수록 장치에서는 왼쪽으로 간다.
    pub x_inverted: bool,
    /// SetWindowExt y < 0 (Cartesian, bottom-up) — 논리 y 가 커질수록 장치에서는 위로 간다.
    /// SVG 는 top-down 이라 `to_device` 가 y 축을 뒤집는다.
    pub y_inverted: bool,
    /// MM_ANISOTROPIC 뷰포트. `None` 이면 창 범위가 곧 장치(viewBox) 범위다.
    /// 그림 안에 끼워 넣은 하위 메타파일은 `ScaleViewportExt` 로 뷰포트를 줄이고
    /// 자기 창 원점·범위를 새로 둔다(MS-WMF META_SCALEVIEWPORTEXT).
    pub viewport: Option<Viewport>,
    /// 뷰포트가 유지하는 바깥 창의 크기. 안쪽 창을 복원하지 않고 끝난 그림도 이 범위로 그린다.
    pub device_ext: Option<(i16, i16)>,
}

/// 장치(viewBox) 좌표의 뷰포트 원점·범위.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub origin_x: f32,
    pub origin_y: f32,
    pub ext_x: f32,
    pub ext_y: f32,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            x: 1024,
            y: 1024,
            origin_x: 0,
            origin_y: 0,
            scale_x: 1.0,
            scale_y: 1.0,
            ext_explicitly_set: false,
            x_inverted: false,
            y_inverted: false,
            viewport: None,
            device_ext: None,
        }
    }
}

impl Window {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ext(mut self, x: i16, y: i16) -> Self {
        // [fuzz] 파일 값 `i16::MIN` 의 `abs()` 는 넘친다 — 크기는 포화시키고 방향은 아래 플래그가 든다.
        self.x = x.saturating_abs();
        self.y = y.saturating_abs();
        self.ext_explicitly_set = true;
        self.x_inverted = x < 0;
        self.y_inverted = y < 0;
        self
    }

    /// 창을 다시 정해도 장치 뷰포트는 그대로다(MS-WMF META_SETWINDOWEXT). SaveDC 안에서
    /// 창을 줄이면 새 논리 범위가 바깥 창이 차지하던 장치 범위를 채운다. RestoreDC 뒤의
    /// viewBox는 바깥 창이므로 이 비율을 잃으면 그림이 왼쪽 위에 작게 남는다.
    /// 창을 키우는 경우는 장치 좌표가 정수라 정밀도를 잃으므로 viewBox 확장에 맡긴다.
    pub fn nested_ext(mut self, x: i16, y: i16) -> Self {
        if self.viewport.is_none()
            && self.ext_explicitly_set
            && x != 0
            && y != 0
            && (x.saturating_abs(), y.saturating_abs()) != (self.x, self.y)
            && x.saturating_abs() <= self.x
            && y.saturating_abs() <= self.y
        {
            self.viewport = Some(Viewport {
                origin_x: 0.0,
                origin_y: 0.0,
                ext_x: f32::from(self.x),
                ext_y: f32::from(self.y),
            });
            self.device_ext.get_or_insert((self.x, self.y));
        }
        self.ext(x, y)
    }

    /// [#6617] 논리 좌표를 창 원점 기준 장치(viewBox) 좌표로 옮긴다.
    ///
    /// viewBox 는 `(0, 0, |ext_x|, |ext_y|)` 이고(`as_view_box`), 창 범위 안의 논리 점은
    /// 여기서 `[0, |ext|]` 로 들어온다. 축이 뒤집힌 창(SetWindowExt 음수)은 그 축의 부호를
    /// 바꿔서 옮긴다 — y-up 창에서 논리 `origin_y` 가 장치 0(위), `origin_y + ext_y`
    /// (ext_y<0) 가 장치 `|ext_y|`(아래) 다. 창 밖의 점은 음수 또는 범위 밖 좌표가 되고,
    /// `generate` 의 viewBox 자동 확장이 그 점을 포함시킨다.
    pub fn to_device(&self, x: f32, y: f32) -> (f32, f32) {
        let dx = x - f32::from(self.origin_x);
        let dy = y - f32::from(self.origin_y);
        let dx = if self.x_inverted { -dx } else { dx };
        let dy = if self.y_inverted { -dy } else { dy };
        let (ux, uy) = (dx / self.scale_x, dy / self.scale_y);
        match self.viewport {
            // 장치 = (논리 − 창 원점) × 뷰포트 범위 / 창 범위 + 뷰포트 원점.
            // 뷰포트가 없을 때의 장치 단위는 창 범위(= 뷰포트 범위)와 같다.
            Some(v) => {
                let (fx, fy) = self.viewport_ratio(v);
                (ux * fx + v.origin_x, uy * fy + v.origin_y)
            }
            None => (ux, uy),
        }
    }

    /// SaveDC 안에서 논리 창만 줄여 바깥 장치 크기를 유지한 경우.
    pub(super) fn nested_device_extent(&self) -> Option<(i16, i16)> {
        let (w, h) = self.device_ext?;
        let v = self.viewport?;
        (self.origin_x == 0
            && self.origin_y == 0
            && !self.x_inverted
            && !self.y_inverted
            && self.scale_x == 1.0
            && self.scale_y == 1.0
            && self.x > 0
            && self.y > 0
            && self.x <= w
            && self.y <= h
            && (self.x, self.y) != (w, h)
            && v.origin_x == 0.0
            && v.origin_y == 0.0
            && v.ext_x == f32::from(w)
            && v.ext_y == f32::from(h))
        .then_some((w, h))
    }

    fn viewport_ratio(&self, v: Viewport) -> (f32, f32) {
        (
            v.ext_x / f32::from(self.x.max(1)),
            v.ext_y / f32::from(self.y.max(1)),
        )
    }

    /// 논리 길이(글꼴 높이·펜 폭·반지름)를 장치 길이로 옮기는 배율.
    /// 뷰포트가 없으면 1 이다 — 최상위 그림의 길이는 종전처럼 논리값을 그대로 쓴다.
    pub fn size_factor(&self) -> (f32, f32) {
        match self.viewport {
            Some(v) => {
                let (fx, fy) = self.viewport_ratio(v);
                (fx / self.scale_x, fy / self.scale_y)
            }
            None => (1.0, 1.0),
        }
    }

    /// META_SCALEVIEWPORTEXT. 처음 줄일 때의 뷰포트는 현재 창이 차지한 장치 범위다.
    pub fn scale_viewport(mut self, x_num: i16, x_denom: i16, y_num: i16, y_denom: i16) -> Self {
        if x_denom == 0 || y_denom == 0 {
            return self;
        }
        let mut v = self.viewport.unwrap_or(Viewport {
            origin_x: 0.0,
            origin_y: 0.0,
            ext_x: f32::from(self.x.max(1)),
            ext_y: f32::from(self.y.max(1)),
        });
        v.ext_x = v.ext_x * f32::from(x_num) / f32::from(x_denom);
        v.ext_y = v.ext_y * f32::from(y_num) / f32::from(y_denom);
        self.viewport = Some(v);
        self.device_ext.get_or_insert((self.x, self.y));
        self
    }

    pub fn origin(mut self, origin_x: i16, origin_y: i16) -> Self {
        self.origin_x = origin_x;
        self.origin_y = origin_y;
        self
    }

    pub fn scale(mut self, scale_x: f32, scale_y: f32) -> Self {
        self.scale_x = scale_x;
        self.scale_y = scale_y;
        self
    }

    pub fn as_view_box(&self) -> (i16, i16, i16, i16) {
        // [Task #864] element 좌표는 모두 `point_s_to_absolute_point` 로 origin-relative
        // (device coord) 변환됨. image (TernaryRasterOperator) 도 호출 측에서 동일하게
        // 변환 (Task #864). viewBox 도 이 device 공간 (0, 0, ext_x, ext_y) 으로 정합.
        // (Task #860 Stage D 의 (origin_x, origin_y, ...) 변경 revert — image 와 text
        // 의 좌표 공간이 mismatch 였던 본질을 정정.)
        let (x, y) = self.device_ext.unwrap_or((self.x, self.y));
        (0, 0, x.saturating_abs(), y.saturating_abs())
    }
}
