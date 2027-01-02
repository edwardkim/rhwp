mod clipping;
mod device_context;
mod enhanced_clip;
pub(crate) use enhanced_clip::{DrawRecord, EnhancedDraw};
mod enhanced_rotation;
pub(crate) use enhanced_rotation::EnhancedText;
mod node;
mod saved_device_context;
mod source_contract;
mod source_rop_pair;
pub(crate) use source_rop_pair::compose_png as compose_source_rop_png;
mod ternary_raster_operator;
mod text_advances;
mod util;
mod xor_mask;

use crate::wmf::{
    converter::{
        svg::{
            device_context::DeviceContext,
            node::{
                join_bitmap_scanlines, join_repeated_outlines, share_repeated_bitmaps, Data, Node,
            },
            ternary_raster_operator::{BrushOnlyRopSequence, TernaryRasterOperator},
            util::{as_point_string, url_string, Fill, Stroke},
        },
        GraphicsObject, PlayError, SelectedGraphicsObject,
    },
    imports::*,
    parser::*,
};

#[derive(Default)]
pub struct SVGPlayer {
    context_stack: Vec<saved_device_context::SavedDeviceContext>,
    context_current: DeviceContext,
    definitions: Vec<Node>,
    /// [#6469] 브러시 전용 ROP 근사의 짧은 PATINVERT → DPA → PATINVERT 상태.
    brush_only_rop_sequence: BrushOnlyRopSequence,
    /// PostScript 경로로 자르는 중인지. `CLIP_TO_PATH`의 교집합부터 복원까지다.
    postscript_path_clip: bool,
    source_rop_pair: Option<source_rop_pair::PendingSourcePair>,
    elements: Vec<Node>,
    /// SaveDC 안에서 명시한 창을 가득 채운 단일 비트맵의 출력 범위.
    bitmap_window: Option<device_context::Window>,
    /// 바깥 창을 복원한 단일 비트맵은 그 장치 경계에서 잘린다.
    nested_bitmap_extent: Option<(i16, i16)>,
    object_selected: SelectedGraphicsObject,
    current_clip: Option<std::rc::Rc<clipping::DeviceClip>>,
    /// 출력에 정의를 실은 클립만 담는다.
    clip_bounds: BTreeMap<String, std::rc::Rc<clipping::DeviceClip>>,
    clip_rect_count: usize,
    clip_work: usize,
    source_contract: Option<source_contract::SourceContract>,
    print_bitmap_clipping: bool,
    fixed_window: bool,
    destination_extent: Option<(f64, f64)>,
    /// ExtTextOut 순서에 대응하는 폭 없는 공백의 장치 좌표 [x, top, bottom].
    zero_width_spaces: VecDeque<Option<[i32; 3]>>,
    /// 내장 EMF의 그리기 순서와 그 앞의 클립 해제.
    enhanced_draws: VecDeque<EnhancedDraw>,
    /// 내장 EMF의 글자 순서와 좌표 변환이 돌린 각도.
    enhanced_texts: enhanced_rotation::EnhancedTexts,
}

impl SVGPlayer {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn with_zero_width_spaces(mut self, spaces: VecDeque<Option<[i32; 3]>>) -> Self {
        self.zero_width_spaces = spaces;
        self
    }

    pub(crate) fn with_enhanced_draws(mut self, draws: VecDeque<EnhancedDraw>) -> Self {
        self.enhanced_draws = draws;
        self
    }

    pub(crate) fn with_enhanced_texts(mut self, texts: VecDeque<EnhancedText>) -> Self {
        self.enhanced_texts = enhanced_rotation::EnhancedTexts::new(texts);
        self
    }

    /// Placeable OLE는 선언한 창을 목적 개체 크기에 독립 축으로 투영한다.
    pub(crate) fn with_fixed_window(mut self) -> Self {
        self.fixed_window = true;
        self
    }

    /// OLE 그림을 원래 목적 크기에 그릴 때의 최소 장치 펜 폭을 보존한다.
    pub(crate) fn with_destination_extent(mut self, width: f64, height: f64) -> Self {
        self.destination_extent = Some((width, height));
        self
    }

    /// 원본 창·LOGFONT·그리기 순서를 공통 출력 장치가 소비할 때만 보존한다.
    /// 기본 SVG의 모양과 속성에는 추가 메타데이터를 방출하지 않는다.
    pub fn with_source_contract(mut self) -> Self {
        self.source_contract = Some(Default::default());
        self
    }

    /// 인쇄 드라이버는 사각형 하나가 아닌 클립 영역을 비트맵 전송에 적용하지 않고 목적 사각형
    /// 전체를 출력한다. 화면용 변환은 메타파일의 클립을 그대로 따른다.
    pub(crate) fn with_print_bitmap_clipping(mut self) -> Self {
        self.print_bitmap_clipping = true;
        self
    }

    /// 원본 문자 셀의 기준점을 기록한다. 실제 글꼴을 준비한 인쇄 단계에서만 소비한다.
    fn with_text_reference(&self, text: Node, y: i16) -> Node {
        if self.source_contract.is_none() || self.context_current.text_align_update_cp {
            return text;
        }
        let edge = match self.context_current.text_align_vertical {
            VerticalTextAlignmentMode::VTA_TOP => "top",
            VerticalTextAlignmentMode::VTA_BOTTOM => "bottom",
            _ => return text,
        };
        text.set("data-rhwp-wmf-cell-edge", edge).set(
            "data-rhwp-wmf-reference-y",
            self.context_current.window.to_device(0.0, f32::from(y)).1,
        )
    }

    /// 기울인 글자는 레코드가 적은 기준점을 중심으로 돈다.
    ///
    /// 세로 정렬로 구한 기준선은 돌기 전 좌표의 값이므로 회전 중심으로 쓰지 않는다.
    /// `TA_UPDATECP`는 레코드의 좌표를 쓰지 않아 여기서 정하지 않는다.
    fn rotation_pivot(&self, y: i16) -> Option<i16> {
        (!self.context_current.text_align_update_cp).then(|| {
            self.context_current
                .point_s_to_absolute_point(&PointS { x: 0, y })
                .y
        })
    }

    #[inline]
    fn issue_definition_id(&self) -> String {
        format!("defs{}", self.definitions.len())
    }

    /// 같은 자리에 이어 찍는 OR·AND 그림 짝이면 투명 그림 하나로 바꾸고 참을 준다.
    /// `META_DIBSTRETCHBLT`와 `META_STRETCHDIB`는 레코드만 다르고 같은 연산을 한다.
    fn compose_source_pair(
        &mut self,
        record_number: usize,
        operation: TernaryRasterOperation,
        destination: device_context::BlitDestRect,
        source: [i16; 4],
        dib: &DeviceIndependentBitmap,
    ) -> bool {
        if !matches!(
            operation,
            TernaryRasterOperation::SRCPAINT | TernaryRasterOperation::SRCAND
        ) {
            self.source_rop_pair = None;
            return false;
        }
        let bitmap = crate::wmf::converter::Bitmap::from(dib.clone());
        let composed = source_rop_pair::PendingSourcePair::observe(
            &mut self.source_rop_pair,
            source_rop_pair::SourceBlit {
                record: record_number,
                element: self.elements.len(),
                operation,
                destination,
                source,
                bitmap: &bitmap,
            },
        );
        let Some(composed) = composed else {
            return false;
        };
        let Some(previous) = self.elements.get_mut(composed.previous_element) else {
            return false;
        };
        use base64::{engine::general_purpose::STANDARD, Engine};
        *previous = Node::new("g");
        let uri = format!("data:image/png;base64,{}", STANDARD.encode(composed.png));
        self.push_element(
            record_number,
            TernaryRasterOperator::image_node(destination, uri),
        );
        true
    }

    #[inline]
    fn push_element(&mut self, record_number: usize, mut element: Node) {
        if let Some(contract) = &mut self.source_contract {
            element = contract.element(element, &self.context_current, &self.object_selected.font);
        }
        if record_number > 0 {
            element = element.set("id", format!("elem{record_number}"));
        }

        let print_ignores_clip = self.print_bitmap_clipping
            && element.has_name("image")
            && self
                .current_clip
                .as_ref()
                .is_some_and(|clip| clip.is_complex());
        if !print_ignores_clip {
            if let Some(reference) = self.reference_current_clip() {
                // 클립은 장치 좌표의 영역이다. 요소 자신의 `transform`에 함께 돌거나 뒤집히지
                // 않게 바깥 묶음에 건다(문서 #668: 세로로 돌린 축 제목이 첫 글자만 남았다).
                element = if element.attr("transform").is_some() {
                    Node::new("g").set("clip-path", reference).add(element)
                } else {
                    element.set("clip-path", reference)
                };
            }
        }

        // RestoreDC는 이후 그리기의 좌표계를 복원한다. 이미 그린 비트맵의
        // 창을 EOF의 미지정 기본 창으로 키우면 그 내용이 왼쪽 위로 축소된다.
        let window = &self.context_current.window;
        // 일부 DIB는 창 범위에 화소 수 대신 마지막 화소 번호를 기록한다.
        let fills_axis = |name, extent: i16| {
            element
                .attr(name)
                .and_then(|value| value.parse::<i32>().ok())
                .is_some_and(|size| size == i32::from(extent) || size == i32::from(extent) + 1)
        };
        if self.elements.is_empty()
            && !self.context_stack.is_empty()
            && window.ext_explicitly_set
            && window.viewport.is_none()
            && window.x > 0
            && window.y > 0
            && element.has_name("image")
            && element.attr("clip-path").is_none()
            && element.attr("transform").is_none()
            && element.attr("x") == Some("0")
            && element.attr("y") == Some("0")
            && fills_axis("width", window.x)
            && fills_axis("height", window.y)
        {
            self.bitmap_window = Some(window.clone());
        }
        if self.elements.is_empty()
            && !self.context_stack.is_empty()
            && element.has_name("image")
            && element.attr("x") == Some("0")
            && element.attr("y") == Some("0")
            && element.attr("transform").is_none()
            && element.attr("clip-path").is_none()
        {
            self.nested_bitmap_extent = window.nested_device_extent();
        }
        self.elements.push(element);
    }

    /// 펜과 브러시로 그리는 레코드는 현재 `META_SETROP2` 연산을 따른다.
    fn push_vector(&mut self, record_number: usize, element: Node) {
        let mode = self.context_current.draw_mode;
        if self.postscript_path_clip
            && mode == Some(BinaryRasterOperation::R2_MASKPEN)
            && BrushOnlyRopSequence::brush_is_monochrome_mask(Some(self.selected_brush()))
        {
            self.push_element(record_number, xor_mask::tag_path_mask(element));
        } else if !xor_mask::draws_nothing(mode) {
            self.push_element(record_number, xor_mask::tag(element, mode));
        }
    }

    /// 두 단색 XOR 사이에서 흑백 브러시로 그린 도형을 마스크로 알린다.
    /// 도형이 한 다각형인지 여러 다각형인지는 이 연산과 무관하다.
    fn observe_shape_mask(&mut self, shape: &Node, bounds: [i32; 4]) {
        self.brush_only_rop_sequence.observe_vector_mask(
            shape,
            &self.object_selected.brush,
            self.context_current.draw_mode,
            bounds,
            (
                self.current_clip.as_ref().map(|clip| clip.id()),
                self.context_current.clipping_region.as_ref(),
            ),
            self.elements.len(),
        );
    }

    fn selected_brush(&self) -> &Brush {
        &self.object_selected.brush
    }

    /// 선택한 브러시의 채움. 배경 방식이 `OPAQUE`이면 빗금 사이를 배경색으로 칠한다
    /// (MS-WMF 2.1.1.20).
    fn selected_fill(&self) -> Fill {
        match self.selected_brush() {
            Brush::Hatched {
                color_ref,
                brush_hatch,
            } if self.context_current.bk_mode == MixMode::OPAQUE => Fill::hatched(
                color_ref,
                *brush_hatch,
                Some(&self.context_current.text_bk_color),
            ),
            brush => Fill::from(brush.clone()),
        }
    }

    fn selected_pen(&self) -> &Pen {
        &self.object_selected.pen
    }

    /// 선택한 펜의 획. 뷰포트 안 하위 그림이면 펜 폭도 장치 길이로 옮긴다.
    fn selected_stroke(&self) -> Stroke {
        let (fx, _) = self.context_current.window.size_factor();
        Stroke::from(self.selected_pen().clone()).scale_width(fx)
    }

    /// 다각형 윤곽의 획. 면과 같은 색의 폭 1 이하 실선 펜은 면의 경계일 뿐이라 한/글 인쇄본에
    /// 획이 없다. 따로 그리면 가는 띠로 그린 차트 선이 획 폭만큼 굵어진다(문서 #1141 9쪽).
    fn polygon_stroke(&self) -> Stroke {
        let pen = self.selected_pen();
        if let Brush::Solid { color_ref } = self.selected_brush() {
            let same_color = (pen.color_ref.red, pen.color_ref.green, pen.color_ref.blue)
                == (color_ref.red, color_ref.green, color_ref.blue);
            if same_color && pen.style.style == PenStyle::PS_SOLID && matches!(pen.width.x, 0 | 1) {
                return Stroke::from(Brush::Null);
            }
        }
        self.selected_stroke()
    }

    /// 뷰포트 안 하위 그림의 글꼴 높이를 장치 길이로 다시 적는다.
    fn with_device_font_size(&self, text: Node) -> Node {
        let height = self.object_selected.font.height.saturating_abs();
        let scaled = self.device_len(height, true);
        if scaled == height {
            text
        } else {
            text.set("font-size", scaled)
        }
    }

    /// 뷰포트 안 하위 그림의 논리 길이를 장치 길이로 옮긴다(뷰포트가 없으면 그대로).
    fn device_len(&self, value: i16, vertical: bool) -> i16 {
        let (fx, fy) = self.context_current.window.size_factor();
        let f = if vertical { fy } else { fx };
        if f == 1.0 {
            value
        } else {
            (f32::from(value) * f).round() as i16
        }
    }
}

impl crate::wmf::converter::Player for SVGPlayer {
    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn generate(self) -> Result<Vec<u8>, PlayError> {
        let Self {
            mut context_current,
            bitmap_window,
            nested_bitmap_extent,
            definitions,
            brush_only_rop_sequence,
            elements,
            mut clip_bounds,
            clip_rect_count,
            source_contract,
            fixed_window,
            destination_extent,
            ..
        } = self;

        Self::check_emitted_clip_budget(clip_rect_count)?;
        // 목적 크기를 받은 재생은 OLE 표시 레코드를 출력 장치에 직접 그리는 경로다.
        let (definitions, elements) =
            brush_only_rop_sequence.finish(definitions, elements, destination_extent.is_some());
        let (definitions, elements) = xor_mask::finish(definitions, elements, &mut clip_bounds);

        // [Task #860] WMF binary 의 SetWindowExt 가 actual element 의 bbox 보다 작은 경우
        // (예: HWP3 sample14 의 WMF 가 1189 인데 image y+height=2304) viewBox 가 element
        // 를 cover 못 해 rsvg-convert 렌더 시 잘림. element 들의 max x+width / y+height
        // 까지 viewBox 확장 (한컴 SVG 변환의 자동 확장 시멘틱 정합).
        // [#6617] 창 앞쪽(음수 장치 좌표)으로 넘친 요소는 GDI 처럼 잘린다. 예전의
        // "min x/y 로 viewBox 앞쪽 확장"([Task #860 Stage D])은 viewBox 원점이 창 원점이던
        // 때의 보정이라 [Task #864] 이후 원점 상대 좌표에서는 걸릴 일이 없었고, y-up 창의
        // 음수 높이 DIB 를 논리 부호로 정규화해 생긴 가짜 음수 y 에만 걸려 viewBox 를 세로
        // 두 배로 만들었다(bitmap.hwp, 156462405). 장치 좌표에서는 그 음수가 생기지 않는다.
        // OLE 출력 크기는 재생 대상 크기다. 단일 비트맵의 원본 창은 바깥의
        // 명시적인 창·뷰포트나 고정 경계가 있을 때만 양보한다.
        let window_survives_to_eof = context_current.window.ext_explicitly_set;
        if !fixed_window
            && !window_survives_to_eof
            && context_current.window.viewport.is_none()
            && elements.len() == 1
        {
            // Print의 source contract와 일반 SVG가 같은 창을 소비한다.
            if let Some(window) = bitmap_window {
                context_current.window = window;
            }
        }
        let (raw_vb_x, raw_vb_y, vb_w, vb_h) = context_current.window.as_view_box();
        let vb_x = i32::from(raw_vb_x);
        let vb_y = i32::from(raw_vb_y);
        let mut vb_w_i32 = i32::from(vb_w);
        let mut vb_h_i32 = i32::from(vb_h);
        // [fuzz] 요소 좌표는 포화된 i32 끝값일 수 있다 — 합·차를 포화시킨다.
        let mut vb_right = vb_x.saturating_add(vb_w_i32);
        let mut vb_bottom = vb_y.saturating_add(vb_h_i32);
        let restored_bitmap = elements.len() == 1
            && elements[0].has_name("image")
            && context_current.window.ext_explicitly_set
            && nested_bitmap_extent == Some((vb_w, vb_h));
        // 창 끝에 마지막 화소 번호를 적은 비트맵 한 장은 창보다 한 칸 크다. 한/글은 창을 그림 틀에
        // 맞추고 넘친 한 칸을 자른다(문서 #593 115쪽: 창 522×228, 비트맵 523×229).
        // RestoreDC로 창이 사라진 뒤 비트맵에서 되살린 창은 비트맵 전체를 담는다(#11056).
        let last_pixel_extent = window_survives_to_eof
            && context_current.window.viewport.is_none()
            && elements.len() == 1
            && elements[0].has_name("image")
            && matches!(
                clipping::visible_element_maxima(&elements[0], &clip_bounds),
                (Some(right), Some(bottom)) if right == vb_right + 1 && bottom == vb_bottom + 1
            );
        for elem in elements
            .iter()
            .filter(|_| !fixed_window && !restored_bitmap && !last_pixel_extent)
        {
            // 출력에 적용한 같은 물리 클립만 표시 외곽에도 반영한다.
            // 큰 원본 비트맵의 잘린 부분으로 viewBox를 늘리면 남은 그림까지 축소된다.
            let (max_x, max_y) = clipping::visible_element_maxima(elem, &clip_bounds);
            if let Some(mx) = max_x {
                if mx > vb_right {
                    vb_right = mx;
                }
            }
            if let Some(my) = max_y {
                if my > vb_bottom {
                    vb_bottom = my;
                }
            }
        }
        vb_w_i32 = vb_right.saturating_sub(vb_x);
        vb_h_i32 = vb_bottom.saturating_sub(vb_y);

        let mut document = Node::new("svg")
            .set("xmlns", "http://www.w3.org/2000/svg")
            // 논리 크기를 내재 크기로 보존하여 브라우저의 300×150 기본값을 피한다.
            .set("width", vb_w_i32)
            .set("height", vb_h_i32)
            .set("viewBox", format!("{vb_x} {vb_y} {vb_w_i32} {vb_h_i32}"));

        if let Some(contract) = source_contract {
            document = contract.document(document, &context_current);
        }

        // 외곽 계산은 원래 image 좌표를 소비한 뒤 끝낸다. 반복 비트맵의
        // 바이트만 공유하고 실제 요소의 순서·좌표·클립은 그대로 유지한다.
        let elements = join_bitmap_scanlines(elements);
        let (definitions, elements) = share_repeated_bitmaps(definitions, elements);
        let elements = join_repeated_outlines(elements);

        if !definitions.is_empty() {
            let mut defs = Node::new("defs");
            for v in definitions {
                defs = defs.add(v);
            }

            document = document.add(defs);
        }

        // [#6617] y-up 창(SetWindowExt y < 0)의 축 뒤집기는 요소 좌표를 만들 때
        // `Window::to_device` 가 이미 끝냈다(장치 좌표 = viewBox 좌표). 예전의
        // `translate(0, vb_h) scale(1,-1)` 그룹은 창 바닥이 논리 0 일 때만 맞는 특수식이라,
        // 원점이 0 인 y-up 창(bitmap.hwp OLE 표현, 156462405)의 그림을 viewBox 밖으로 보냈다.
        let min_width = destination_extent
            .filter(|(width, height)| {
                width.is_finite() && height.is_finite() && *width > 0.0 && *height > 0.0
            })
            .map(|(width, height)| (f64::from(vb_w_i32) / width).max(f64::from(vb_h_i32) / height))
            .filter(|width| width.is_finite() && *width > 0.0);
        for mut v in elements {
            if let Some(min_width) = min_width {
                v.preserve_minimum_stroke_width(min_width);
            }
            document = document.add(v);
        }

        Ok(document.to_string().into_bytes())
    }

    // .
    // .
    // Functions to handle Bitmap Record
    // .
    // .
    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn bit_blt(mut self, record_number: usize, record: META_BITBLT) -> Result<Self, PlayError> {
        let operator = match record {
            META_BITBLT::WithBitmap {
                raster_operation,
                height,
                width,
                y_dest,
                x_dest,
                target,
                ..
            } => {
                let rect = self
                    .context_current
                    .blit_dest_rect(x_dest, y_dest, width, height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                if raster_operation.use_source() {
                    operator = operator.source_bitmap16(target);
                }

                operator
            }
            META_BITBLT::WithoutBitmap {
                raster_operation,
                height,
                width,
                y_dest,
                x_dest,
                ..
            } => {
                let rect = self
                    .context_current
                    .blit_dest_rect(x_dest, y_dest, width, height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                operator
            }
        };

        let Some(elem) = operator
            .clip(
                self.current_clip.as_ref().map(|clip| clip.id()),
                self.context_current.clipping_region.as_ref(),
            )
            .run(
                &mut self.definitions,
                &mut self.brush_only_rop_sequence,
                self.elements.len(),
            )
            .map_err(|err| PlayError::InvalidRecord {
                cause: err.to_string(),
            })?
        else {
            return Ok(self);
        };

        self.push_element(record_number, elem);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn device_independent_bitmap_bit_blt(
        mut self,
        record_number: usize,
        record: META_DIBBITBLT,
    ) -> Result<Self, PlayError> {
        let operator = match record {
            META_DIBBITBLT::WithBitmap {
                raster_operation,
                height,
                width,
                y_dest,
                x_dest,
                target,
                ..
            } => {
                let rect = self
                    .context_current
                    .blit_dest_rect(x_dest, y_dest, width, height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                if raster_operation.use_source() {
                    operator = operator.source_bitmap(*target);
                }

                operator
            }
            META_DIBBITBLT::WithoutBitmap {
                raster_operation,
                height,
                width,
                y_dest,
                x_dest,
                ..
            } => {
                let rect = self
                    .context_current
                    .blit_dest_rect(x_dest, y_dest, width, height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                operator
            }
        };

        let Some(elem) = operator
            .clip(
                self.current_clip.as_ref().map(|clip| clip.id()),
                self.context_current.clipping_region.as_ref(),
            )
            .run(
                &mut self.definitions,
                &mut self.brush_only_rop_sequence,
                self.elements.len(),
            )
            .map_err(|err| PlayError::InvalidRecord {
                cause: err.to_string(),
            })?
        else {
            return Ok(self);
        };

        self.push_element(record_number, elem);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn device_independent_bitmap_stretch_blt(
        mut self,
        record_number: usize,
        record: META_DIBSTRETCHBLT,
    ) -> Result<Self, PlayError> {
        let operator = match record {
            META_DIBSTRETCHBLT::WithBitmap {
                raster_operation,
                src_height,
                src_width,
                y_src,
                x_src,
                dest_height,
                dest_width,
                y_dest,
                x_dest,
                target,
                ..
            } => {
                let rect =
                    self.context_current
                        .blit_dest_rect(x_dest, y_dest, dest_width, dest_height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if self.compose_source_pair(
                    record_number,
                    raster_operation,
                    rect,
                    [x_src, y_src, src_width, src_height],
                    &target,
                ) {
                    return Ok(self);
                }

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                if raster_operation.use_source() {
                    operator = operator
                        .source_bitmap(*target)
                        .source_rectangle(x_src, y_src, src_width, src_height);
                }

                operator
            }
            META_DIBSTRETCHBLT::WithoutBitmap {
                raster_operation,
                dest_height,
                dest_width,
                y_dest,
                x_dest,
                ..
            } => {
                let rect =
                    self.context_current
                        .blit_dest_rect(x_dest, y_dest, dest_width, dest_height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                operator
            }
        };

        let Some(elem) = operator
            .clip(
                self.current_clip.as_ref().map(|clip| clip.id()),
                self.context_current.clipping_region.as_ref(),
            )
            .run(
                &mut self.definitions,
                &mut self.brush_only_rop_sequence,
                self.elements.len(),
            )
            .map_err(|err| PlayError::InvalidRecord {
                cause: err.to_string(),
            })?
        else {
            return Ok(self);
        };

        self.push_element(record_number, elem);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_device_independent_bitmap_to_dev(
        self,
        record_number: usize,
        record: META_SETDIBTODEV,
    ) -> Result<Self, PlayError> {
        info!("META_SETDIBTODEV: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn stretch_blt(
        mut self,
        record_number: usize,
        record: META_STRETCHBLT,
    ) -> Result<Self, PlayError> {
        let operator = match record {
            META_STRETCHBLT::WithBitmap {
                raster_operation,
                dest_height,
                dest_width,
                y_dest,
                x_dest,
                target,
                ..
            } => {
                let rect =
                    self.context_current
                        .blit_dest_rect(x_dest, y_dest, dest_width, dest_height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                if raster_operation.use_source() {
                    operator = operator.source_bitmap16(target);
                }

                operator
            }
            META_STRETCHBLT::WithoutBitmap {
                raster_operation,
                dest_height,
                dest_width,
                y_dest,
                x_dest,
                ..
            } => {
                let rect =
                    self.context_current
                        .blit_dest_rect(x_dest, y_dest, dest_width, dest_height);
                let mut operator = TernaryRasterOperator::new(raster_operation, rect);

                if raster_operation.use_selected_brush() {
                    operator = operator.brush(self.selected_brush().clone());
                }

                operator
            }
        };

        let Some(elem) = operator
            .clip(
                self.current_clip.as_ref().map(|clip| clip.id()),
                self.context_current.clipping_region.as_ref(),
            )
            .run(
                &mut self.definitions,
                &mut self.brush_only_rop_sequence,
                self.elements.len(),
            )
            .map_err(|err| PlayError::InvalidRecord {
                cause: err.to_string(),
            })?
        else {
            return Ok(self);
        };

        self.push_element(record_number, elem);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn stretch_device_independent_bitmap(
        mut self,
        record_number: usize,
        record: META_STRETCHDIB,
    ) -> Result<Self, PlayError> {
        let META_STRETCHDIB {
            raster_operation,
            src_height,
            src_width,
            y_src,
            x_src,
            dest_height,
            dest_width,
            y_dst,
            x_dst,
            dib,
            ..
        } = record;

        let rect = self
            .context_current
            .blit_dest_rect(x_dst, y_dst, dest_width, dest_height);
        let mut operator = TernaryRasterOperator::new(raster_operation, rect);

        if self.compose_source_pair(
            record_number,
            raster_operation,
            rect,
            [x_src, y_src, src_width, src_height],
            &dib,
        ) {
            return Ok(self);
        }

        if raster_operation.use_selected_brush() {
            operator = operator.brush(self.selected_brush().clone());
        }

        if raster_operation.use_source() {
            // StretchDIBits의 원점은 상향식 DIB에서는 왼쪽 아래, 하향식에서는 왼쪽 위다.
            // 디코딩한 이미지는 왼쪽 위가 원점이므로 원래 행 방향을 함께 전달한다.
            let bottom_up = match &dib.dib_header_info {
                crate::wmf::parser::BitmapInfoHeader::Core(_) => true,
                crate::wmf::parser::BitmapInfoHeader::Info(header) => header.height > 0,
                crate::wmf::parser::BitmapInfoHeader::V4(header) => header.height > 0,
                crate::wmf::parser::BitmapInfoHeader::V5(header) => header.height > 0,
            };
            operator = operator
                .source_bitmap(dib)
                .source_rectangle(x_src, y_src, src_width, src_height);
            if bottom_up {
                operator = operator.bottom_up_source();
            }
        }

        let Some(elem) = operator
            .clip(
                self.current_clip.as_ref().map(|clip| clip.id()),
                self.context_current.clipping_region.as_ref(),
            )
            .run(
                &mut self.definitions,
                &mut self.brush_only_rop_sequence,
                self.elements.len(),
            )
            .map_err(|err| PlayError::InvalidRecord {
                cause: err.to_string(),
            })?
        else {
            return Ok(self);
        };

        self.push_element(record_number, elem);

        Ok(self)
    }

    // .
    // .
    // Functions to handle Control Record
    // .
    // .
    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn eof(self, record_number: usize, _: META_EOF) -> Result<Self, PlayError> {
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn header(mut self, record_number: usize, header: MetafileHeader) -> Result<Self, PlayError> {
        let (placeable, header) = match header {
            MetafileHeader::StartsWithHeader(header) => (None, header),
            MetafileHeader::StartsWithPlaceable(placeable, header) => (Some(placeable), header),
        };

        if let Some(placeable) = placeable {
            let Rect {
                left,
                top,
                right,
                bottom,
            } = placeable.bounding_box;

            // Placeable bounding-box coordinates are attacker-controlled i16
            // values; `right - left` overflows on crafted bounds (DoS panic
            // under debug overflow checks). Saturate the window extent.
            self.context_current = self
                .context_current
                .window_origin(left, top)
                .window_ext(right.saturating_sub(left), bottom.saturating_sub(top));
        }

        self.context_current = self
            .context_current
            .create_object_table(header.number_of_objects);

        Ok(self)
    }

    // .
    // .
    // Functions to handle Drawing Record
    // .
    // .

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn arc(mut self, record_number: usize, record: META_ARC) -> Result<Self, PlayError> {
        let stroke = self.selected_stroke();
        let start = {
            let point = self.context_current.point_s_to_absolute_point(&PointS {
                x: record.x_start_arc,
                y: record.y_start_arc,
            });

            self.context_current = self.context_current.extend_window(&point);
            point
        };
        let end = {
            let point = self.context_current.point_s_to_absolute_point(&PointS {
                x: record.x_end_arc,
                y: record.y_end_arc,
            });

            self.context_current = self.context_current.extend_window(&point);
            point
        };
        let (rx, ry) = (
            rect_half_extent(record.left_rect, record.right_rect),
            rect_half_extent(record.top_rect, record.bottom_rect),
        );
        let center = self.context_current.point_s_to_absolute_point(&PointS {
            x: record.left_rect.saturating_add(rx),
            y: record.top_rect.saturating_add(ry),
        });
        // Start and end vectors relative to the center of the ellipse
        // [fuzz] i16 뺄셈은 끝값에서 넘친다 — 부동소수로 옮긴 뒤 뺀다.
        let start_dx = f32::from(start.x) - f32::from(center.x);
        let start_dy = f32::from(start.y) - f32::from(center.y);
        let end_dx = f32::from(end.x) - f32::from(center.x);
        let end_dy = f32::from(end.y) - f32::from(center.y);

        // Calculate cross product to determine if the arc is larger than 180
        // degrees. Invert the sign because upper-left is origin.
        let cross = -(start_dx * end_dy - start_dy * end_dx);
        // If the arc is less than 180 degrees (equivalent to the cross product
        // is positive), it is not the larger arc.
        let large_arc = i16::from(cross < 0.0);

        // sweep is always 0 ( equivalent to "counter-clockwise" in SVG )
        let data = Data::new()
            .move_to(format!("{} {}", start.x, start.y))
            .elliptical_arc_to(format!(
                "{} {} {} {} {} {} {}",
                self.device_len(rx, false),
                self.device_len(ry, true),
                0,
                large_arc,
                0,
                end.x,
                end.y
            ));
        let path = Node::new("path").set("fill", "none").set("d", data);
        let path = stroke.set_props(path);

        self.context_current = self.context_current.drawing_position(end);
        self.push_vector(record_number, path);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn chord(mut self, record_number: usize, record: META_CHORD) -> Result<Self, PlayError> {
        // Calculate ellipse center and radii from bounding rectangle
        let rx = rect_half_extent(record.left_rect, record.right_rect);
        let ry = rect_half_extent(record.top_rect, record.bottom_rect);
        if rx == 0 || ry == 0 {
            info!("META_CHORD is skipped because rx or ry is zero.");
            return Ok(self);
        }
        let center = self.context_current.point_s_to_absolute_point(&PointS {
            x: record.left_rect.saturating_add(rx),
            y: record.top_rect.saturating_add(ry),
        });

        // Convert radial endpoints from WMF coordinates to SVG absolute
        // coordinates
        let p1 = self.context_current.point_s_to_absolute_point(&PointS {
            x: record.x_radial1,
            y: record.y_radial1,
        });
        let p2 = self.context_current.point_s_to_absolute_point(&PointS {
            x: record.x_radial2,
            y: record.y_radial2,
        });

        // Build SVG path for chord: move to first radial, draw arc, line to
        // center, close path
        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let fill_rule = self.context_current.poly_fill_rule();
        let stroke = self.selected_stroke();

        // SVG arc parameters:
        // - always small arc (large_arc=0)
        // - always clockwise (sweep=1)
        let large_arc = 0;
        let sweep = 1;
        let data = Data::new()
            .move_to(format!("{} {}", p1.x, p1.y))
            .elliptical_arc_to(format!(
                "{} {} 0 {} {} {} {}",
                self.device_len(rx, false),
                self.device_len(ry, true),
                large_arc,
                sweep,
                p2.x,
                p2.y
            ))
            .line_to(format!("{} {}", center.x, center.y))
            .close();
        let path = Node::new("path")
            .set("fill", fill.as_str())
            .set("fill-rule", fill_rule.as_str())
            .set("d", data);
        let path = stroke.set_props(path);

        self.push_vector(record_number, path);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn ellipse(mut self, record_number: usize, record: META_ELLIPSE) -> Result<Self, PlayError> {
        let (rx, ry) = (
            rect_half_extent(record.left_rect, record.right_rect),
            rect_half_extent(record.top_rect, record.bottom_rect),
        );

        if rx == 0 || ry == 0 {
            info!(
                %rx, %ry,
                "META_ELLIPSE is skipped because rx or ry is zero.",
            );

            return Ok(self);
        }

        let stroke = self.selected_stroke();
        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let fill_rule = self.context_current.poly_fill_rule();
        let point = {
            let point = self.context_current.point_s_to_absolute_point(&PointS {
                x: record.left_rect.saturating_add(rx),
                y: record.top_rect.saturating_add(ry),
            });

            self.context_current = self.context_current.extend_window(&point);
            point
        };

        let ellipse = Node::new("ellipse")
            .set("fill", fill.as_str())
            .set("fill-rule", fill_rule.as_str())
            .set("cx", point.x)
            .set("cy", point.y)
            .set("rx", self.device_len(rx, false))
            .set("ry", self.device_len(ry, true));
        let ellipse = stroke.set_props(ellipse);

        self.push_vector(record_number, ellipse);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn ext_flood_fill(
        self,
        record_number: usize,
        record: META_EXTFLOODFILL,
    ) -> Result<Self, PlayError> {
        info!("META_EXTFLOODFILL: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn ext_text_out(
        mut self,
        record_number: usize,
        record: META_EXTTEXTOUT,
    ) -> Result<Self, PlayError> {
        self.release_enhanced_clip(DrawRecord::Text);
        use unicode_segmentation::UnicodeSegmentation;
        use unicode_width::UnicodeWidthStr;

        let charset = self.object_selected.font.charset;
        // WMF 글꼴이 이미 각도를 가지면 그 값을 따른다.
        let rotated = self
            .enhanced_texts
            .take(&record.string, charset)
            .filter(|_| self.object_selected.font.escapement == 0);
        if let Some(piece) = &rotated {
            if piece.text.is_empty() {
                return Ok(self);
            }
            // 이 레코드를 그리는 동안만 원문의 각도를 글꼴에 둔다.
            self.object_selected.font.escapement = piece.escapement;
        }
        let font = &self.object_selected.font;
        let mut text_content =
            font.decode_text(&record.string)
                .map_err(|err| PlayError::InvalidRecord {
                    cause: err.to_string(),
                })?;
        if let Some(piece) = &rotated {
            if charset != crate::wmf::parser::CharacterSet::SYMBOL_CHARSET {
                text_content.clone_from(&piece.text);
            }
        }
        // WMF의 논리 좌표를 EMF가 기록한 장치 경계와 대조한다. TA_UPDATECP이면
        // 레코드에 적힌 좌표를 쓰지 않으므로 그 값으로 원문을 추정하지 않는다.
        let space_at_origin =
            self.zero_width_spaces
                .pop_front()
                .flatten()
                .is_some_and(|[x, top, bottom]| {
                    let (device_x, device_y) = self
                        .context_current
                        .window
                        .to_device(f32::from(record.x), f32::from(record.y));
                    !self.context_current.text_align_update_cp
                        && device_x == x as f32
                        && (top as f32..=bottom as f32).contains(&device_y)
                });
        let explicit =
            text_advances::explicit_advances(&record, font.charset, &text_content, space_at_origin);
        let point = {
            let point = PointS {
                x: if self.context_current.text_align_update_cp {
                    self.context_current.drawing_position.x
                } else {
                    record.x
                },
                y: if self.context_current.text_align_update_cp {
                    self.context_current.drawing_position.y
                } else {
                    record.y
                }
                // [fuzz] i16 기준점에 세로 정렬 보정을 더하면 끝값에서 넘친다 — 포화시킨다.
                .saturating_add(match self.context_current.text_align_vertical {
                    // [Task #965 / PR #918 Stage 33-A] WMF 의 ExtTextOut y 는
                    // text_align_vertical 에 따라 reference point 가 결정된다:
                    //   VTA_BASELINE (default): y 가 baseline — 그대로 사용
                    //   VTA_TOP: y 가 cell 의 top — baseline = y + ascent
                    //   VTA_BOTTOM: y 가 cell 의 bottom — baseline = y - descent
                    // font.height 의 부호는 magnitude 의 해석 (cell vs char) 만 바꾸며
                    // reference point 와 무관하다 (이전 구현이 font.height < 0 일 때
                    // -font.height 만큼 y 를 더했던 것은 잘못된 보정으로, 텍스트가 박스
                    // 하단으로 baseline shift 되는 원인).
                    VerticalTextAlignmentMode::VTA_TOP => cell_reference_to_baseline(font).0,
                    VerticalTextAlignmentMode::VTA_BOTTOM => -cell_reference_to_baseline(font).1,
                    VerticalTextAlignmentMode::VTA_BASELINE => 0,
                    // VTA_CENTER / VTA_LEFT: 드물게 사용; baseline 과 동일 처리
                    _ => 0,
                }),
            };

            let point = if self.context_current.text_align_update_cp {
                point
            } else {
                self.context_current.point_s_to_absolute_point(&point)
            };

            self.context_current = self.context_current.extend_window(&point);
            point
        };
        let text_align = self.context_current.as_css_text_align();
        let shape_inside = if let (true, Some(rect)) = (
            record.fw_opts.contains(&ExtTextOutOptions::ETO_CLIPPED),
            record.rectangle,
        ) {
            let tl = {
                let point = PointS {
                    x: rect.left,
                    y: rect.top,
                };
                let point = if self.context_current.text_align_update_cp {
                    self.context_current.point_s_to_relative_point(&point)
                } else {
                    self.context_current.point_s_to_absolute_point(&point)
                };

                self.context_current = self.context_current.extend_window(&point);
                point
            };
            let tr = {
                let point = PointS {
                    x: rect.right,
                    y: rect.top,
                };
                let point = if self.context_current.text_align_update_cp {
                    self.context_current.point_s_to_relative_point(&point)
                } else {
                    self.context_current.point_s_to_absolute_point(&point)
                };

                self.context_current = self.context_current.extend_window(&point);
                point
            };
            let bl = {
                let point = PointS {
                    x: rect.left,
                    y: rect.bottom,
                };
                let point = if self.context_current.text_align_update_cp {
                    self.context_current.point_s_to_relative_point(&point)
                } else {
                    self.context_current.point_s_to_absolute_point(&point)
                };

                self.context_current = self.context_current.extend_window(&point);
                point
            };
            let br = {
                let point = PointS {
                    x: rect.right,
                    y: rect.bottom,
                };
                let point = if self.context_current.text_align_update_cp {
                    self.context_current.point_s_to_relative_point(&point)
                } else {
                    self.context_current.point_s_to_absolute_point(&point)
                };

                self.context_current = self.context_current.extend_window(&point);
                point
            };

            Some(format!(
                "shape-inside: polygon({} {} {} {});",
                as_point_string(&tl),
                as_point_string(&bl),
                as_point_string(&br),
                as_point_string(&tr),
            ))
        } else {
            None
        };

        let mut text = Node::new("text")
            .set("x", point.x)
            .set("y", point.y)
            .set("text-anchor", text_align)
            .set(
                "dominant-baseline",
                self.context_current.as_css_text_align_vertical(),
            )
            .set("fill", self.context_current.text_color_as_css_color());

        if let Some(advances) = &explicit {
            // Dx는 font의 자연 폭에 더할 여백이 아니라 원점 사이의 논리 전진이다.
            // DBCS 바이트 셀을 연결한 결과를 전체 문자열의 정렬 기준에서 소비한다.
            let alignment = match self.context_current.text_align_horizontal {
                TextAlignmentMode::TA_CENTER => f64::from(advances.total) / 2.0,
                TextAlignmentMode::TA_RIGHT => f64::from(advances.total),
                _ => 0.0,
            };
            let window = &self.context_current.window;
            let reference = if self.context_current.text_align_update_cp {
                f64::from(point.x)
            } else {
                f64::from(window.to_device(f32::from(record.x), 0.0).0)
            };
            let zero = window.to_device(0.0, 0.0).0;
            text = text.set("text-anchor", "start");
            for (content, advance) in &advances.cells {
                let logical = (f64::from(*advance) - alignment) as f32;
                let x = reference + f64::from(window.to_device(logical, 0.0).0 - zero);
                text = text.add(Node::new("tspan").set("x", x).add(Node::new_text(content)));
            }
        } else if record.dx.len() <= 1 {
            text = text.add(Node::new_text(&text_content));
        } else {
            // https://cgit.freedesktop.org/libreoffice/core/tree/emfio/source/reader/wmfreader.cxx?id=c0b14ab9aa4d713a6b718ef07b9e0379b88e97d3#n693
            for (i, s) in text_content.graphemes(true).enumerate() {
                let dx = if i == 0 {
                    0
                } else {
                    *record.dx.get(i - 1).unwrap_or(&0)
                };

                let mut tspan = Node::new("tspan").add(Node::new_text(s));

                if dx != 0 {
                    let excess_dx = (font.height.saturating_abs() / 2)
                        .saturating_mul(i16::try_from(s.width()).unwrap_or(0));
                    let dx = core::cmp::max(dx.saturating_sub(excess_dx), 0);

                    tspan = tspan.set("dx", dx);
                }

                text = text.add(tspan);
            }
        }

        let pivot = PointS {
            x: point.x,
            y: self.rotation_pivot(record.y).unwrap_or(point.y),
        };
        let (mut text, mut styles) = self.object_selected.font.set_props(text, &pivot);
        text = self.with_device_font_size(text);

        if let Some(shape_inside) = shape_inside {
            styles.push(shape_inside);
        }

        if !styles.is_empty() {
            text = text.set("style", styles.join(""));
        }

        if self.context_current.text_align_update_cp {
            let dx = explicit.as_ref().map_or_else(
                || {
                    f64::from(
                        (font.height.saturating_abs() / 2)
                            .saturating_mul(i16::try_from(text_content.width()).unwrap_or(0)),
                    )
                },
                |advances| {
                    let window = &self.context_current.window;
                    f64::from(
                        window.to_device(advances.total as f32, 0.0).0
                            - window.to_device(0.0, 0.0).0,
                    )
                },
            );
            let point = PointS {
                x: (f64::from(point.x) + dx) as i16,
                y: point.y,
            };
            self.context_current = self.context_current.drawing_position(point);
        }

        // HACK: background color
        // https://stackoverflow.com/a/31013492
        if self.context_current.bk_mode == MixMode::OPAQUE {
            let id = self.issue_definition_id();
            let brush = if matches!(self.selected_brush(), Brush::Null) {
                Brush::Solid {
                    color_ref: self.context_current.text_bk_color.clone(),
                }
            } else {
                self.selected_brush().clone()
            };

            self.definitions
                .push(brush.as_filter().set("id", id.as_str()));

            text = text.set("filter", url_string(format!("#{id}").as_str()));
        }

        let text = self.with_text_reference(text, record.y);
        self.push_element(record_number, text);
        if rotated.is_some() {
            self.object_selected.font.escapement = 0;
        }

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn fill_region(self, record_number: usize, record: META_FILLREGION) -> Result<Self, PlayError> {
        info!("META_FILLREGION: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn flood_fill(self, record_number: usize, record: META_FLOODFILL) -> Result<Self, PlayError> {
        info!("META_FLOODFILL: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn frame_region(
        self,
        record_number: usize,
        record: META_FRAMEREGION,
    ) -> Result<Self, PlayError> {
        info!("META_FRAMEREGION: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn invert_region(
        self,
        record_number: usize,
        record: META_INVERTREGION,
    ) -> Result<Self, PlayError> {
        info!("META_INVERTREGION: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn line_to(mut self, record_number: usize, record: META_LINETO) -> Result<Self, PlayError> {
        self.release_enhanced_clip(DrawRecord::LineTo);
        let stroke = self.selected_stroke();
        let point = {
            let point = self.context_current.point_s_to_absolute_point(&PointS {
                x: record.x,
                y: record.y,
            });

            self.context_current = self.context_current.extend_window(&point);
            point
        };

        let data = Data::new()
            .move_to(format!(
                "{} {}",
                self.context_current.drawing_position.x, self.context_current.drawing_position.y
            ))
            .line_to(format!("{} {}", point.x, point.y));
        let path = Node::new("path").set("fill", "none").set("d", data);
        let path = stroke.set_props(path);

        self.context_current = self.context_current.drawing_position(point);
        self.push_vector(record_number, path);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn paint_region(
        self,
        record_number: usize,
        record: META_PAINTREGION,
    ) -> Result<Self, PlayError> {
        info!("META_PAINTREGION: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn pat_blt(mut self, record_number: usize, record: META_PATBLT) -> Result<Self, PlayError> {
        if record.width == 0 || record.height == 0 {
            info!(
                %record.width,
                %record.height,
                "META_PATBLT is skipped because width or height is zero.",
            );

            return Ok(self);
        }

        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let fill_rule = self.context_current.poly_fill_rule();

        let dest = self.context_current.blit_dest_rect(
            record.x_left,
            record.y_left,
            record.width,
            record.height,
        );
        let rect = Node::new("rect")
            .set("fill", fill.as_str())
            .set("fill-rule", fill_rule.as_str())
            .set("stroke", "none")
            .set("x", dest.x)
            .set("y", dest.y)
            .set("height", dest.height)
            .set("width", dest.width);

        self.push_element(record_number, rect);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn pie(mut self, record_number: usize, record: META_PIE) -> Result<Self, PlayError> {
        let (rx, ry) = (
            rect_half_extent(record.left_rect, record.right_rect),
            rect_half_extent(record.top_rect, record.bottom_rect),
        );
        if rx == 0 || ry == 0 {
            info!(%rx, %ry, "META_PIE is skipped because rx or ry is zero.");
            return Ok(self);
        }
        let center = PointS {
            x: record.left_rect.saturating_add(rx),
            y: record.top_rect.saturating_add(ry),
        };
        let [center, radial1, radial2] = [
            center,
            PointS {
                x: record.x_radial1,
                y: record.y_radial1,
            },
            PointS {
                x: record.x_radial2,
                y: record.y_radial2,
            },
        ]
        .map(|point| {
            let point = self.context_current.point_s_to_absolute_point(&point);
            self.context_current = self.context_current.clone().extend_window(&point);
            point
        });
        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let data = pie_outline(
            &center,
            (
                f64::from(self.device_len(rx, false)).abs(),
                f64::from(self.device_len(ry, true)).abs(),
            ),
            &radial1,
            &radial2,
        );
        let path = Node::new("path")
            .set("fill", fill.as_str())
            .set("fill-rule", self.context_current.poly_fill_rule().as_str())
            .set("d", data);
        let path = self.selected_stroke().set_props(path);
        self.push_vector(record_number, path);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn polyline(mut self, record_number: usize, record: META_POLYLINE) -> Result<Self, PlayError> {
        self.release_enhanced_clip(DrawRecord::Polyline);
        let stroke = self.selected_stroke();
        let Some(point) = record.a_points.first() else {
            return Err(PlayError::InvalidRecord {
                cause: "aPoints[0] is not defined".to_owned(),
            });
        };

        let mut coordinate = {
            let point = self.context_current.point_s_to_absolute_point(point);
            self.context_current = self.context_current.extend_window(&point);
            point
        };

        let mut data = Data::new().move_to(format!("{} {}", coordinate.x, coordinate.y));

        for i in 1..record.number_of_points {
            let Some(point) = record.a_points.get(i as usize) else {
                return Err(PlayError::InvalidRecord {
                    cause: format!("aPoints[{i}] is not defined"),
                });
            };

            coordinate = {
                let point = self.context_current.point_s_to_absolute_point(point);
                self.context_current = self.context_current.extend_window(&point);
                point
            };

            data = data.line_to(format!("{} {}", coordinate.x, coordinate.y));
        }

        let path = Node::new("path").set("fill", "none").set("d", data);
        let path = stroke.set_props(path);

        self.context_current = self.context_current.drawing_position(coordinate);
        self.push_vector(record_number, path);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn polygon(mut self, record_number: usize, record: META_POLYGON) -> Result<Self, PlayError> {
        self.release_enhanced_clip(DrawRecord::Polygon);
        if record.number_of_points == 0 {
            info!(%record.number_of_points, "polygon has no points");
            return Ok(self);
        }

        let stroke = self.polygon_stroke();
        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let fill_rule = self.context_current.poly_fill_rule();

        let mut points = Vec::with_capacity(record.number_of_points as usize);
        let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];

        for i in 0..record.number_of_points {
            let Some(point) = record.a_points.get(i as usize) else {
                return Err(PlayError::InvalidRecord {
                    cause: format!("aPoints[{i}] is not defined"),
                });
            };

            let point = {
                let point = self.context_current.point_s_to_absolute_point(point);
                self.context_current = self.context_current.extend_window(&point);
                point
            };

            points.push(as_point_string(&point));
            extend_bounds(&mut bounds, &point);
        }

        let polygon = Node::new("polygon")
            .set("fill", fill.as_str())
            .set("fill-rule", fill_rule.as_str())
            .set("points", points.join(" "));
        let mut polygon = stroke.set_props(polygon);
        // WMF 폭 0은 원본 그림 좌표의 한 칸이 아니라 출력 장치의 한 픽셀이다.
        // 실제 장치 배율은 인쇄 재생 시점에만 결정된다.
        if self.source_contract.is_some()
            && self.selected_pen().width.x == 0
            && polygon
                .attr("stroke")
                .is_some_and(|stroke| stroke != "none")
        {
            polygon = polygon.set("data-rhwp-wmf-cosmetic", "1");
        }

        self.observe_shape_mask(&polygon, bounds);
        self.push_vector(record_number, polygon);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn poly_polygon(
        mut self,
        record_number: usize,
        record: META_POLYPOLYGON,
    ) -> Result<Self, PlayError> {
        let stroke = self.polygon_stroke();
        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let fill_rule = self.context_current.poly_fill_rule();

        let mut a_point: VecDeque<_> = record.poly_polygon.a_points.into();
        let mut current_point_index = 0;

        // [#3363] MS-WMF 스펙상 META_POLYPOLYGON 은 전체 윤곽 집합을 현재 polyfill
        // 모드(ALTERNATE/WINDING)로 채우는 **하나의 도형**이다. 윤곽별 <polygon> 으로
        // 분리 방출하면 구멍 윤곽(글자 'ㅇ'·'ㅂ' 내부 등)이 독립 채움으로 덮여
        // 검게 칠해진다 — 서브패스를 하나의 <path> 로 합쳐 fill-rule 이 구멍을
        // 소거하게 한다 (한컴 글맵시 OLE WMF 실측: WINDING + 글꼴 관례의 반대 방향
        // 구멍 윤곽).
        let mut subpaths: Vec<String> = Vec::new();
        let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];

        for i in 0..record.poly_polygon.number_of_polygons {
            let Some(points_of_polygon) = record.poly_polygon.a_points_per_polygon.get(i as usize)
            else {
                return Err(PlayError::InvalidRecord {
                    cause: format!("aPointsPerPolygon[{i}] is not defined"),
                });
            };

            let mut points = Vec::with_capacity(*points_of_polygon as usize);

            for _ in 0..*points_of_polygon {
                let Some(point) = a_point.pop_front() else {
                    return Err(PlayError::InvalidRecord {
                        cause: format!("aPoints[{current_point_index}] is not defined"),
                    });
                };

                let point = {
                    let point = self.context_current.point_s_to_absolute_point(&point);
                    self.context_current = self.context_current.extend_window(&point);
                    point
                };

                points.push(as_point_string(&point));
                extend_bounds(&mut bounds, &point);
                current_point_index += 1;
            }

            if let Some((first, rest)) = points.split_first() {
                let mut d = format!("M {}", first);
                for p in rest {
                    d.push_str(&format!(" L {}", p));
                }
                d.push_str(" Z");
                subpaths.push(d);
            }
        }

        if !subpaths.is_empty() {
            let path = Node::new("path")
                .set("fill", fill.as_str())
                .set("fill-rule", fill_rule.as_str())
                .set("d", subpaths.join(" "));
            let path = stroke.set_props(path);

            self.observe_shape_mask(&path, bounds);

            self.push_vector(record_number, path);
        }

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn rectangle(
        mut self,
        record_number: usize,
        record: META_RECTANGLE,
    ) -> Result<Self, PlayError> {
        self.release_enhanced_clip(DrawRecord::Rectangle);
        let stroke = self.selected_stroke();
        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let fill_rule = self.context_current.poly_fill_rule();
        let tl = {
            let point = self.context_current.point_s_to_absolute_point(&PointS {
                x: record.left_rect,
                y: record.top_rect,
            });

            self.context_current = self.context_current.extend_window(&point);
            point
        };
        let br = {
            let point = self.context_current.point_s_to_absolute_point(&PointS {
                x: record.right_rect,
                y: record.bottom_rect,
            });

            self.context_current = self.context_current.extend_window(&point);
            point
        };

        let rect = Node::new("rect")
            .set("fill", fill.as_str())
            .set("fill-rule", fill_rule.as_str())
            .set("x", tl.x)
            .set("y", tl.y)
            .set("height", br.y.saturating_sub(tl.y))
            .set("width", br.x.saturating_sub(tl.x));
        let rect = stroke.set_props(rect);

        self.push_vector(record_number, rect);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn round_rect(
        mut self,
        record_number: usize,
        record: META_ROUNDRECT,
    ) -> Result<Self, PlayError> {
        let (width, height) = (
            record.right_rect.saturating_sub(record.left_rect),
            record.bottom_rect.saturating_sub(record.top_rect),
        );

        if width == 0 || height == 0 {
            info!(
                %width, %height,
                "META_ROUNDRECT is skipped because width or height is zero.",
            );

            return Ok(self);
        }

        let stroke = self.selected_stroke();
        let fill = match self.selected_fill() {
            Fill::Pattern { pattern } => {
                let id = self.issue_definition_id();
                self.definitions.push(pattern.set("id", id.as_str()));
                url_string(format!("#{id}").as_str())
            }
            Fill::Value { value } => value,
        };
        let fill_rule = self.context_current.poly_fill_rule();
        let point = {
            let point = self.context_current.point_s_to_absolute_point(&PointS {
                x: record.left_rect,
                y: record.top_rect,
            });

            self.context_current = self.context_current.extend_window(&point);
            point
        };

        let rect = Node::new("rect")
            .set("fill", fill.as_str())
            .set("fill-rule", fill_rule.as_str())
            .set("x", point.x)
            .set("y", point.y)
            .set("height", self.device_len(height, true))
            .set("width", self.device_len(width, false))
            // 기록의 폭·높이는 모서리 타원의 지름이고 SVG 의 rx·ry 는 반지름이다.
            .set("rx", f32::from(self.device_len(record.width, false)) / 2.0)
            .set("ry", f32::from(self.device_len(record.height, true)) / 2.0);
        let rect = stroke.set_props(rect);

        self.push_vector(record_number, rect);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_pixel(self, record_number: usize, record: META_SETPIXEL) -> Result<Self, PlayError> {
        info!("META_SETPIXEL: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn text_out(mut self, record_number: usize, record: META_TEXTOUT) -> Result<Self, PlayError> {
        self.release_enhanced_clip(DrawRecord::Text);
        self.enhanced_texts.forget();
        let font = &self.object_selected.font;
        let text_content =
            font.decode_text(&record.string)
                .map_err(|err| PlayError::InvalidRecord {
                    cause: err.to_string(),
                })?;
        let point = {
            let point = PointS {
                x: record.x_start,
                y: record
                    .y_start
                    .saturating_add(match self.context_current.text_align_vertical {
                        // [Task #965 / PR #918 Stage 33-A] META_TEXTOUT 의 y 도 동일.
                        // ext_text_out 의 baseline 보정과 일관성 유지.
                        VerticalTextAlignmentMode::VTA_TOP => cell_reference_to_baseline(font).0,
                        VerticalTextAlignmentMode::VTA_BOTTOM => {
                            -cell_reference_to_baseline(font).1
                        }
                        VerticalTextAlignmentMode::VTA_BASELINE => 0,
                        _ => 0,
                    }),
            };

            let point = if self.context_current.text_align_update_cp {
                self.context_current.point_s_to_relative_point(&point)
            } else {
                self.context_current.point_s_to_absolute_point(&point)
            };

            self.context_current = self.context_current.extend_window(&point);
            point
        };

        let text = Node::new("text")
            .set("x", point.x)
            .set("y", point.y)
            .set("fill", self.context_current.text_color_as_css_color())
            .add(Node::new_text(text_content));
        let pivot = PointS {
            x: point.x,
            y: self.rotation_pivot(record.y_start).unwrap_or(point.y),
        };
        let (text, styles) = self.object_selected.font.set_props(text, &pivot);
        let text = self.with_device_font_size(text);
        let text = text.set("style", styles.join(""));

        let text = self.with_text_reference(text, record.y_start);
        self.push_element(record_number, text);

        Ok(self)
    }

    // .
    // .
    // Functions to handle Object Record
    // .
    // .
    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn create_brush_indirect(
        mut self,
        record_number: usize,
        record: META_CREATEBRUSHINDIRECT,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .push(GraphicsObject::Brush(record.create_brush()));

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn create_font_indirect(
        mut self,
        record_number: usize,
        record: META_CREATEFONTINDIRECT,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .push(GraphicsObject::Font(record.font));

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn create_palette(
        mut self,
        record_number: usize,
        record: META_CREATEPALETTE,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .push(GraphicsObject::Palette(record.palette));

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn create_pattern_brush(
        mut self,
        record_number: usize,
        record: META_CREATEPATTERNBRUSH,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .push(GraphicsObject::Brush(record.create_brush()));

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn create_pen_indirect(
        mut self,
        record_number: usize,
        record: META_CREATEPENINDIRECT,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .push(GraphicsObject::Pen(record.pen));

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn create_region(
        mut self,
        record_number: usize,
        record: META_CREATEREGION,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .push(GraphicsObject::Region(record.region));

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn delete_object(
        mut self,
        record_number: usize,
        record: META_DELETEOBJECT,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .delete(record.object_index as usize);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn create_device_independent_bitmap_pattern_brush(
        mut self,
        record_number: usize,
        record: META_DIBCREATEPATTERNBRUSH,
    ) -> Result<Self, PlayError> {
        self.context_current
            .object_table
            .push(GraphicsObject::Brush(record.create_brush()));

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn select_clip_region(
        mut self,
        record_number: usize,
        record: META_SELECTCLIPREGION,
    ) -> Result<Self, PlayError> {
        let object = self
            .context_current
            .object_table
            .get(record.region as usize);

        let rectangle = match object {
            GraphicsObject::Region(region) => Some(region.bounding_rectangle.clone()),
            _ => None,
        };
        if let Some(rectangle) = rectangle {
            self.context_current.clipping_region = Some(rectangle.clone());
            self.install_device_clip(record_number, &rectangle, false)?;
        } else {
            self.current_clip = None;
            self.context_current.clipping_region = None;
        }

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn select_object(
        mut self,
        record_number: usize,
        record: META_SELECTOBJECT,
    ) -> Result<Self, PlayError> {
        let object = self
            .context_current
            .object_table
            .get(record.object_index as usize)
            .clone();
        let selected = self.object_selected.clone();

        self.object_selected = match object {
            GraphicsObject::Brush(v) => selected.brush(v),
            GraphicsObject::Font(v) => selected.font(v),
            GraphicsObject::Palette(v) => selected.palette(v),
            GraphicsObject::Pen(v) => selected.pen(v),
            GraphicsObject::Region(v) => selected.region(v),
            GraphicsObject::Null => {
                return Err(PlayError::UnexpectedGraphicsObject {
                    cause: "Graphics Object is null".to_owned(),
                })
            }
        };

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn select_palette(
        mut self,
        record_number: usize,
        record: META_SELECTPALETTE,
    ) -> Result<Self, PlayError> {
        let object = self
            .context_current
            .object_table
            .get(record.palette as usize);

        let GraphicsObject::Palette(palette) = object else {
            return Err(PlayError::UnexpectedGraphicsObject {
                cause: "Graphics Object is not palette object".to_owned(),
            });
        };

        self.object_selected = self.object_selected.palette(palette.clone());

        Ok(self)
    }

    // .
    // .
    // Functions to handle State Record
    // .
    // .
    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn animate_palette(
        self,
        record_number: usize,
        record: META_ANIMATEPALETTE,
    ) -> Result<Self, PlayError> {
        info!("META_ANIMATEPALETTE: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn exclude_clip_rect(
        mut self,
        record_number: usize,
        record: META_EXCLUDECLIPRECT,
    ) -> Result<Self, PlayError> {
        self.exclude_device_clip(
            record_number,
            &Rect {
                left: record.left,
                top: record.top,
                right: record.right,
                bottom: record.bottom,
            },
        )?;
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn intersect_clip_rect(
        mut self,
        record_number: usize,
        record: META_INTERSECTCLIPRECT,
    ) -> Result<Self, PlayError> {
        let META_INTERSECTCLIPRECT {
            bottom,
            right,
            top,
            left,
            ..
        } = record;

        let rectangle = Rect {
            left,
            top,
            right,
            bottom,
        };
        self.context_current = self.context_current.clipping_region(rectangle.clone());
        self.install_device_clip(record_number, &rectangle, true)?;

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn move_to(mut self, record_number: usize, record: META_MOVETO) -> Result<Self, PlayError> {
        self.release_enhanced_clip(DrawRecord::MoveTo);
        let point = self.context_current.point_s_to_absolute_point(&PointS {
            x: record.x,
            y: record.y,
        });
        self.context_current = self
            .context_current
            .extend_window(&point)
            .drawing_position(point);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn offset_clip_region(
        self,
        record_number: usize,
        record: META_OFFSETCLIPRGN,
    ) -> Result<Self, PlayError> {
        info!("META_OFFSETCLIPRGN: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn offset_viewport_origin(
        self,
        record_number: usize,
        record: META_OFFSETVIEWPORTORG,
    ) -> Result<Self, PlayError> {
        info!("META_OFFSETVIEWPORTORG: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn offset_window_origin(
        self,
        record_number: usize,
        record: META_OFFSETWINDOWORG,
    ) -> Result<Self, PlayError> {
        info!("META_OFFSETWINDOWORG: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn realize_palette(
        self,
        record_number: usize,
        record: META_REALIZEPALETTE,
    ) -> Result<Self, PlayError> {
        info!("META_REALIZEPALETTE: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn resize_palette(
        self,
        record_number: usize,
        record: META_RESIZEPALETTE,
    ) -> Result<Self, PlayError> {
        info!("META_RESIZEPALETTE: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn restore_device_context(
        mut self,
        record_number: usize,
        record: META_RESTOREDC,
    ) -> Result<Self, PlayError> {
        self.restore_playback_context(record.n_saved_dc);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn save_device_context(
        mut self,
        record_number: usize,
        record: META_SAVEDC,
    ) -> Result<Self, PlayError> {
        self.save_playback_context();

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn scale_viewport_ext(
        mut self,
        record_number: usize,
        record: META_SCALEVIEWPORTEXT,
    ) -> Result<Self, PlayError> {
        // 끼워 넣은 하위 메타파일이 자기 창을 바깥 그림의 한 영역에 놓는 방법이다.
        // 이를 무시하면 하위 그림이 창 단위 그대로 왼쪽 위에 작게 찌그러진다.
        self.context_current = self.context_current.viewport_scale(
            record.x_num,
            record.x_denom,
            record.y_num,
            record.y_denom,
        );
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn scale_window_ext(
        mut self,
        record_number: usize,
        record: META_SCALEWINDOWEXT,
    ) -> Result<Self, PlayError> {
        let scale_x = (self.context_current.window.scale_x * f32::from(record.x_num))
            / f32::from(record.x_denom);
        let scale_y = (self.context_current.window.scale_y * f32::from(record.y_num))
            / f32::from(record.y_denom);

        self.context_current = self.context_current.window_scale(scale_x, scale_y);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_bk_color(
        mut self,
        record_number: usize,
        record: META_SETBKCOLOR,
    ) -> Result<Self, PlayError> {
        self.context_current = self.context_current.text_bk_color(record.color_ref);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_bk_mode(
        mut self,
        record_number: usize,
        record: META_SETBKMODE,
    ) -> Result<Self, PlayError> {
        self.context_current = self.context_current.bk_mode(record.bk_mode);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_layout(self, record_number: usize, record: META_SETLAYOUT) -> Result<Self, PlayError> {
        info!("META_SETLAYOUT: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_map_mode(
        mut self,
        record_number: usize,
        record: META_SETMAPMODE,
    ) -> Result<Self, PlayError> {
        self.context_current = self.context_current.map_mode(record.map_mode);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_mapper_flags(
        self,
        record_number: usize,
        record: META_SETMAPPERFLAGS,
    ) -> Result<Self, PlayError> {
        info!("META_SETMAPPERFLAGS: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_pal_entries(
        self,
        record_number: usize,
        record: META_SETPALENTRIES,
    ) -> Result<Self, PlayError> {
        info!("META_SETPALENTRIES: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_polyfill_mode(
        mut self,
        record_number: usize,
        record: META_SETPOLYFILLMODE,
    ) -> Result<Self, PlayError> {
        self.context_current = self.context_current.poly_fill_mode(record.poly_fill_mode);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_relabs(self, record_number: usize, record: META_SETRELABS) -> Result<Self, PlayError> {
        info!("META_SETRELABS: reserved record and not supported");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_raster_operation(
        mut self,
        record_number: usize,
        record: META_SETROP2,
    ) -> Result<Self, PlayError> {
        self.context_current = self.context_current.draw_mode(record.draw_mode);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_stretch_blt_mode(
        self,
        record_number: usize,
        record: META_SETSTRETCHBLTMODE,
    ) -> Result<Self, PlayError> {
        info!("META_SETSTRETCHBLTMODE: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_text_align(
        mut self,
        record_number: usize,
        record: META_SETTEXTALIGN,
    ) -> Result<Self, PlayError> {
        let update_cp = record.text_alignment_mode & (TextAlignmentMode::TA_UPDATECP as u16)
            == TextAlignmentMode::TA_UPDATECP as u16;
        let align_horizontal = [TextAlignmentMode::TA_CENTER, TextAlignmentMode::TA_RIGHT]
            .into_iter()
            .find(|a| record.text_alignment_mode & (*a as u16) == *a as u16)
            .unwrap_or(TextAlignmentMode::TA_LEFT);
        // [Task #965 / PR #918 Stage 33-A] SetTextAlign vertical bits 정합.
        // WMF [MS-WMF] 2.1.2.18 TextAlignmentMode 의 vertical 부분:
        //   TA_TOP = 0x0000 (default)
        //   TA_BOTTOM = 0x0008
        //   TA_BASELINE = 0x0018 (TA_BOTTOM | extra bit)
        // 우리 enum 의 VTA_* 매핑:
        //   VTA_TOP = 0x0000, VTA_BOTTOM = 0x0002, VTA_LEFT = 0x0008, VTA_BASELINE = 0x0018.
        // 이전 구현은 `mode & VTA_TOP(=0)` 가 항상 true 라서 BASELINE/BOTTOM 인 mode 도
        // VTA_TOP 으로 매핑되어 baseline 이 cell-top 보정 (+ascent) 만큼 아래로 shift 되는
        // 박스 외부 표시 회귀의 원인. 우선순위: BASELINE → BOTTOM → TOP.
        let v_bits = record.text_alignment_mode & 0x0018;
        let align_vertical = if v_bits == 0x0018 {
            VerticalTextAlignmentMode::VTA_BASELINE
        } else if v_bits == 0x0008 {
            // TA_BOTTOM — 우리 enum 의 가장 가까운 대응은 VTA_LEFT (값 0x0008) 이지만
            // 의미상 BOTTOM 이므로 VTA_BOTTOM 으로 매핑 (ext_text_out 의 baseline
            // 계산 로직에서 동일 처리).
            VerticalTextAlignmentMode::VTA_BOTTOM
        } else {
            VerticalTextAlignmentMode::VTA_TOP
        };

        self.context_current = self
            .context_current
            .text_align_update_cp(update_cp)
            .text_align_horizontal(align_horizontal)
            .text_align_vertical(align_vertical);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_text_char_extra(
        self,
        record_number: usize,
        record: META_SETTEXTCHAREXTRA,
    ) -> Result<Self, PlayError> {
        info!("META_SETTEXTCHAREXTRA: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_text_color(
        mut self,
        record_number: usize,
        record: META_SETTEXTCOLOR,
    ) -> Result<Self, PlayError> {
        self.context_current = self.context_current.text_color(record.color_ref);

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_text_justification(
        self,
        record_number: usize,
        record: META_SETTEXTJUSTIFICATION,
    ) -> Result<Self, PlayError> {
        info!("META_SETTEXTJUSTIFICATION: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_viewport_ext(
        self,
        record_number: usize,
        record: META_SETVIEWPORTEXT,
    ) -> Result<Self, PlayError> {
        info!("META_SETVIEWPORTEXT: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_viewport_origin(
        self,
        record_number: usize,
        record: META_SETVIEWPORTORG,
    ) -> Result<Self, PlayError> {
        info!("META_SETVIEWPORTORG: not implemented");
        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_window_ext(
        mut self,
        record_number: usize,
        record: META_SETWINDOWEXT,
    ) -> Result<Self, PlayError> {
        self.context_current = if self.context_stack.is_empty() {
            self.context_current.window_ext(record.x, record.y)
        } else {
            self.context_current.nested_window_ext(record.x, record.y)
        };

        Ok(self)
    }

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn set_window_origin(
        mut self,
        record_number: usize,
        record: META_SETWINDOWORG,
    ) -> Result<Self, PlayError> {
        self.context_current = self.context_current.window_origin(record.x, record.y);

        Ok(self)
    }

    // .
    // .
    // Functions to handle Escape Record
    // .
    // .

    #[cfg_attr(feature = "tracing", tracing::instrument(
        level = tracing::Level::TRACE,
        skip(self),
        err(level = tracing::Level::ERROR, Display),
    ))]
    fn escape(mut self, record_number: usize, record: META_ESCAPE) -> Result<Self, PlayError> {
        if let META_ESCAPE::CLIP_TO_PATH { clip_function, .. } = record {
            self.postscript_path_clip = clip_function == PostScriptClipping::CLIP_INCLUSIVE;
        }
        Ok(self)
    }
}

/// [Task #860] Node 의 x+width attribute 합산 (viewBox 자동 확장용).
/// `<image>`, `<rect>`, `<polygon>` 등의 좌표 attribute 를 parse 하여
/// 최대 x+width 위치 반환. attribute 미존재 시 None.
fn element_max_x(elem: &Node) -> Option<i32> {
    let s = elem.to_string();
    let x = parse_attr_i32(&s, "x").unwrap_or(0);
    let w = parse_attr_i32(&s, "width").unwrap_or(0);
    if w > 0 {
        Some(x.saturating_add(w))
    } else {
        None
    }
}

/// 점을 포함하도록 [왼쪽, 위, 오른쪽, 아래] 범위를 넓힌다.
fn extend_bounds(bounds: &mut [i32; 4], point: &PointS) {
    let (x, y) = (i32::from(point.x), i32::from(point.y));
    *bounds = [
        bounds[0].min(x),
        bounds[1].min(y),
        bounds[2].max(x),
        bounds[3].max(y),
    ];
}

/// 글자 칸의 위끝과 아래끝에서 기준선까지의 거리.
///
/// 맑은 고딕처럼 칸이 em 보다 높은 글꼴은 그 글꼴의 Win 높이로 내린다. 문서 #800 147쪽 표 그림:
/// 15 단위 맑은 고딕의 기준선은 칸 위끝에서 16 단위 아래다(0.8em 이면 12). 높이를 확인하지 않은
/// 글꼴은 위 0.8em, 아래 0.2em 으로 본다. 양수 `height`는 칸 전체 높이다.
fn cell_reference_to_baseline(font: &crate::wmf::parser::Font) -> (i16, i16) {
    let height = f64::from(font.height.saturating_abs());
    let Some((above, below)) = crate::emf::converter::verified_cell_frame(&font.facename) else {
        return ((height * 0.8) as i16, (height * 0.2) as i16);
    };
    let em = if font.height > 0 {
        height / (above + below)
    } else {
        height
    };
    ((em * above).round() as i16, (em * below).round() as i16)
}

/// [Task #860] Node 의 y+height attribute 합산 (viewBox 자동 확장용).
/// [Task #864] text 는 height 미보유 → 기준선과 font-size 사용.
fn element_max_y(elem: &Node) -> Option<i32> {
    let s = elem.to_string();
    let y = parse_attr_i32(&s, "y").unwrap_or(0);
    let h = parse_attr_i32(&s, "height").unwrap_or(0);
    if h > 0 {
        return Some(y.saturating_add(h));
    }
    // `ext_text_out` 은 글자를 기준선(em 상자 위 0.8, 아래 0.2)으로 놓는다. 기준선 아래로는
    // 0.2em 만 내려가므로, em 전체를 더하면 창 안의 글도 넘친 것으로 보고 창을 늘려
    // 그림 전체를 줄인다(문서 #885 20쪽: 창 2318 을 2350 으로 늘려 그림이 1.4% 납작했다).
    if s.starts_with("<text ") {
        if let Some(fs) = parse_attr_i32(&s, "font-size") {
            let below = if s.contains(" dominant-baseline=\"central\"") {
                fs / 2
            } else {
                fs / 5
            };
            return Some(y.saturating_add(below));
        }
    }
    None
}

/// 단순 SVG attribute 값 parse (i32). 미존재 또는 parse 실패 시 None.
fn parse_attr_i32(s: &str, attr: &str) -> Option<i32> {
    let needle = format!(" {attr}=\"");
    let start = s.find(&needle)?;
    let val_start = start + needle.len();
    let val_end = s[val_start..].find('"')?;
    s[val_start..val_start + val_end].parse().ok()
}

/// 부채꼴의 윤곽. 두 방사점은 타원 위의 점이 아니라 중심에서 본 방향이고, 호는 첫 방향에서
/// 둘째 방향까지 반시계로 돈다. 두 방향이 같으면 타원 전체다.
fn pie_outline(center: &PointS, (rx, ry): (f64, f64), from: &PointS, to: &PointS) -> String {
    let (cx, cy) = (f64::from(center.x), f64::from(center.y));
    let angle =
        |point: &PointS| ((f64::from(point.y) - cy) / ry).atan2((f64::from(point.x) - cx) / rx);
    let on_ellipse =
        |angle: f64| format!("{:.2} {:.2}", cx + rx * angle.cos(), cy + ry * angle.sin());
    let (start, end) = (angle(from), angle(to));
    // 장치의 y축은 아래로 자라므로 화면의 반시계 방향은 각이 줄어드는 쪽이다.
    let sweep = (start - end).rem_euclid(core::f64::consts::TAU);
    if sweep < 1e-9 {
        let opposite = on_ellipse(start + core::f64::consts::PI);
        let start = on_ellipse(start);
        return format!("M {start} A {rx} {ry} 0 1 0 {opposite} A {rx} {ry} 0 1 0 {start} Z");
    }
    let large = u8::from(sweep > core::f64::consts::PI);
    format!(
        "M {cx} {cy} L {} A {rx} {ry} 0 {large} 0 {} Z",
        on_ellipse(start),
        on_ellipse(end)
    )
}

/// [fuzz] 사각형 두 변 사이 반지름 `(to - from) / 2`. 파일의 `i16` 끝값에서 뺄셈이 넘치지 않게
/// `i32` 로 계산하고 `i16` 범위로 포화시킨다.
fn rect_half_extent(from: i16, to: i16) -> i16 {
    let half = (i32::from(to) - i32::from(from)) / 2;
    i16::try_from(half).unwrap_or(if half < 0 { i16::MIN } else { i16::MAX })
}
