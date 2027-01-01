//! 도형 생성/속성/그룹 native 명령 (object_ops 분할, #1904).

pub(super) mod group_geometry;
mod preserved_child;

use super::MIN_SHAPE_SIZE;
use crate::document_core::helpers::get_textbox_from_shape;
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::event::DocumentEvent;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{Caption, CaptionDirection, CaptionVertAlign, ShapeObject};

/// The placement of an object stacked with the others of the section: a drawing object or a
/// picture. Both draw in one order (plane, z order, path), so ordering one against the other
/// has to see both.
fn stacked_common(ctrl: &Control) -> Option<&crate::model::shape::CommonObjAttr> {
    match ctrl {
        Control::Shape(shape) => Some(shape.common()),
        Control::Picture(picture) => Some(&picture.common),
        _ => None,
    }
}

fn stacked_common_mut(ctrl: &mut Control) -> Option<&mut crate::model::shape::CommonObjAttr> {
    match ctrl {
        Control::Shape(shape) => Some(shape.common_mut()),
        Control::Picture(picture) => Some(&mut picture.common),
        _ => None,
    }
}

#[derive(Clone, Copy, Default, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum ZOrderControlKind {
    #[default]
    Shape,
    Equation,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum ZOrderPair {
    // Untagged struct variants accept maps, not positional arrays.
    Object {
        ppi: u32,
        ci: u32,
        z: i32,
        #[serde(default)]
        kind: ZOrderControlKind,
    },
}

impl ZOrderControlKind {
    fn matches(self, control: &Control) -> bool {
        match (self, control) {
            // a picture stacks with the drawing objects under the same kind
            (Self::Shape, Control::Shape(_) | Control::Picture(_)) => true,
            (Self::Equation, Control::Equation(equation)) => !equation.common.treat_as_char,
            _ => false,
        }
    }
}

#[derive(Clone, Copy)]
struct OrderedControl {
    rank: i32,
    para: usize,
    index: usize,
    kind: ZOrderControlKind,
}

impl OrderedControl {
    fn address(self) -> (usize, usize) {
        (self.para, self.index)
    }
}

fn z_order_plane(wrap: crate::model::shape::TextWrap) -> u8 {
    use crate::model::shape::TextWrap;
    match wrap {
        TextWrap::BehindText => 1,
        TextWrap::InFrontOfText => 3,
        _ => 2,
    }
}

impl DocumentCore {
    pub(crate) fn shape_caption_ref(shape: &ShapeObject) -> Option<&Caption> {
        match shape {
            ShapeObject::Line(s) => s.drawing.caption.as_ref(),
            ShapeObject::Rectangle(s) => s.drawing.caption.as_ref(),
            ShapeObject::Ellipse(s) => s.drawing.caption.as_ref(),
            ShapeObject::Arc(s) => s.drawing.caption.as_ref(),
            ShapeObject::Polygon(s) => s.drawing.caption.as_ref(),
            ShapeObject::Curve(s) => s.drawing.caption.as_ref(),
            ShapeObject::Group(s) => s.caption.as_ref(),
            ShapeObject::Picture(s) => s.caption.as_ref(),
            ShapeObject::Chart(s) => s.caption.as_ref(),
            ShapeObject::Ole(s) => s.caption.as_ref(),
        }
    }

    pub(crate) fn shape_caption_mut(shape: &mut ShapeObject) -> &mut Option<Caption> {
        match shape {
            ShapeObject::Line(s) => &mut s.drawing.caption,
            ShapeObject::Rectangle(s) => &mut s.drawing.caption,
            ShapeObject::Ellipse(s) => &mut s.drawing.caption,
            ShapeObject::Arc(s) => &mut s.drawing.caption,
            ShapeObject::Polygon(s) => &mut s.drawing.caption,
            ShapeObject::Curve(s) => &mut s.drawing.caption,
            ShapeObject::Group(s) => &mut s.caption,
            ShapeObject::Picture(s) => &mut s.caption,
            ShapeObject::Chart(s) => &mut s.caption,
            ShapeObject::Ole(s) => &mut s.caption,
        }
    }

    fn clear_shape_caption(shape: &mut ShapeObject) -> bool {
        let had_caption = Self::shape_caption_ref(shape).is_some()
            || shape
                .drawing()
                .is_some_and(|drawing| drawing.caption.is_some());
        match shape {
            ShapeObject::Line(s) => s.drawing.caption = None,
            ShapeObject::Rectangle(s) => s.drawing.caption = None,
            ShapeObject::Ellipse(s) => s.drawing.caption = None,
            ShapeObject::Arc(s) => s.drawing.caption = None,
            ShapeObject::Polygon(s) => s.drawing.caption = None,
            ShapeObject::Curve(s) => s.drawing.caption = None,
            ShapeObject::Group(s) => s.caption = None,
            ShapeObject::Picture(s) => s.caption = None,
            ShapeObject::Chart(s) => {
                s.caption = None;
                s.drawing.caption = None;
            }
            ShapeObject::Ole(s) => {
                s.caption = None;
                s.drawing.caption = None;
            }
        }
        if had_caption {
            shape.common_mut().attr &= !(1 << 29);
        }
        had_caption
    }

    fn format_shape_caption_props_json(shape: &ShapeObject) -> String {
        let caption = Self::shape_caption_ref(shape);
        format!(
            ",\"hasCaption\":{},\"captionDirection\":\"{}\",\"captionVertAlign\":\"{}\",\"captionWidth\":{},\"captionSpacing\":{},\"captionMaxWidth\":{},\"captionIncludeMargin\":{}",
            caption.is_some(),
            caption.map_or("Bottom", |cap| match cap.direction {
                CaptionDirection::Left => "Left",
                CaptionDirection::Right => "Right",
                CaptionDirection::Top => "Top",
                CaptionDirection::Bottom => "Bottom",
            }),
            caption.map_or("Top", |cap| match cap.vert_align {
                CaptionVertAlign::Top => "Top",
                CaptionVertAlign::Center => "Center",
                CaptionVertAlign::Bottom => "Bottom",
            }),
            caption.map_or(0u32, |cap| cap.width),
            caption.map_or(0i16, |cap| cap.spacing),
            caption.map_or(0u32, |cap| cap.max_width),
            caption.map_or(false, |cap| cap.include_margin),
        )
    }

    fn apply_shape_caption_props(shape: &mut ShapeObject, props_json: &str) -> bool {
        use crate::document_core::helpers::{json_bool, json_i16, json_str, json_u32};

        let Some(has_caption) = json_bool(props_json, "hasCaption") else {
            return false;
        };
        if !has_caption {
            return Self::clear_shape_caption(shape);
        }

        let default_max_width = shape.common().width;
        let ole = matches!(shape, ShapeObject::Ole(_));
        let mut created = false;
        {
            let caption_slot = Self::shape_caption_mut(shape);
            if caption_slot.is_none() {
                // 크기·간격을 주지 않으면 표 캡션처럼 30mm·3mm로 만든다.
                let mut caption = Caption {
                    max_width: default_max_width,
                    width: 8504,
                    spacing: 850,
                    ..Default::default()
                };
                // 한컴 12.30에서 그리기 개체 캡션은 그림 캡션처럼 번호 뒤에 마침표가 없다("그림 N").
                // OLE 개체는 HWP 그림 번호 뒤 마침표를 지킨다.
                let auto_number = crate::model::control::AutoNumber {
                    number_type: crate::model::control::AutoNumberType::Picture,
                    suffix_char: if ole { '.' } else { '\0' },
                    ..Default::default()
                };
                // 한컴 그림/OLE 캡션은 AutoNumber 앞에 "그림" 접두어를 함께 표시한다.
                let para = Paragraph::new_auto_number_caption("그림 ", auto_number);
                caption.paragraphs.push(para);
                *caption_slot = Some(caption);
                created = true;
            }

            if let Some(caption) = caption_slot.as_mut() {
                if let Some(v) = json_str(props_json, "captionDirection") {
                    caption.direction = match v.as_str() {
                        "Left" => CaptionDirection::Left,
                        "Right" => CaptionDirection::Right,
                        "Top" => CaptionDirection::Top,
                        _ => CaptionDirection::Bottom,
                    };
                }
                if let Some(v) = json_str(props_json, "captionVertAlign") {
                    caption.vert_align = match v.as_str() {
                        "Center" => CaptionVertAlign::Center,
                        "Bottom" => CaptionVertAlign::Bottom,
                        _ => CaptionVertAlign::Top,
                    };
                }
                if let Some(v) = json_u32(props_json, "captionWidth") {
                    caption.width = v;
                }
                if let Some(v) = json_i16(props_json, "captionSpacing") {
                    caption.spacing = v;
                }
                if let Some(v) = json_bool(props_json, "captionIncludeMargin") {
                    caption.include_margin = v;
                }
            }
        }

        if created {
            shape.common_mut().attr |= 1 << 29;
        }
        created
    }

    fn resolve_shape_control_ref(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<&ShapeObject, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;

        let body_len = section.paragraphs.len();
        let para = if parent_para_idx < body_len {
            section.paragraphs.get(parent_para_idx).ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?
        } else {
            let mut virtual_idx = parent_para_idx - body_len;
            let mut found = None;
            'outer: for body_para in &section.paragraphs {
                for ctrl in &body_para.controls {
                    if let Control::Endnote(en) = ctrl {
                        if virtual_idx < en.paragraphs.len() {
                            found = en.paragraphs.get(virtual_idx);
                            break 'outer;
                        }
                        virtual_idx -= en.paragraphs.len();
                    }
                }
            }
            found.ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?
        };

        let ctrl = para.controls.get(control_idx).ok_or_else(|| {
            HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
        })?;
        match ctrl {
            Control::Shape(s) => Ok(s.as_ref()),
            _ => Err(HwpError::RenderError(
                "지정된 컨트롤이 Shape이 아닙니다".to_string(),
            )),
        }
    }
    fn resolve_shape_control_mut(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<&mut ShapeObject, HwpError> {
        let section = self.document.sections.get_mut(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;

        let body_len = section.paragraphs.len();
        let para = if parent_para_idx < body_len {
            section.paragraphs.get_mut(parent_para_idx).ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?
        } else {
            let mut virtual_idx = parent_para_idx - body_len;
            let mut found = None;
            'outer: for body_para in &mut section.paragraphs {
                for ctrl in &mut body_para.controls {
                    if let Control::Endnote(en) = ctrl {
                        if virtual_idx < en.paragraphs.len() {
                            found = en.paragraphs.get_mut(virtual_idx);
                            break 'outer;
                        }
                        virtual_idx -= en.paragraphs.len();
                    }
                }
            }
            found.ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?
        };

        let ctrl = para.controls.get_mut(control_idx).ok_or_else(|| {
            HwpError::RenderError(format!("컨트롤 인덱스 {} 범위 초과", control_idx))
        })?;
        match ctrl {
            Control::Shape(s) => Ok(s.as_mut()),
            _ => Err(HwpError::RenderError(
                "지정된 컨트롤이 Shape이 아닙니다".to_string(),
            )),
        }
    }
    /// 글상자(Shape) 속성 조회 (네이티브).
    pub fn get_shape_properties_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        let shape = self.resolve_shape_control_ref(section_idx, parent_para_idx, control_idx)?;

        let c = shape.common();
        let common_json = Self::common_obj_attr_to_json(c);

        // TextBox 속성
        let tb_json = if let Some(tb) = get_textbox_from_shape(shape) {
            let va = match tb.vertical_align {
                crate::model::table::VerticalAlign::Top => "Top",
                crate::model::table::VerticalAlign::Center => "Center",
                crate::model::table::VerticalAlign::Bottom => "Bottom",
            };
            format!(
                ",\"tbMarginLeft\":{},\"tbMarginRight\":{},\"tbMarginTop\":{},\"tbMarginBottom\":{},\"tbVerticalAlign\":\"{}\"",
                tb.margin_left, tb.margin_right, tb.margin_top, tb.margin_bottom, va
            )
        } else {
            String::new()
        };

        // 테두리 / 회전 / 채우기 정보
        let drawing = shape.drawing();
        let extra_json = if let Some(d) = drawing {
            let sa = &d.shape_attr;
            let fill = &d.fill;
            let fill_type = match fill.fill_type {
                crate::model::style::FillType::None => "none",
                crate::model::style::FillType::Solid => "solid",
                crate::model::style::FillType::Gradient => "gradient",
                crate::model::style::FillType::Image => "image",
            };
            // borderAttr 비트필드 분해
            let bl = &d.border_line;
            let line_type = bl.attr & 0x3F; // bits 0-5: 선 종류 (0~17)
            let line_end_shape = (bl.attr >> 6) & 0x0F; // bits 6-9: 끝 모양
            let arrow_start = (bl.attr >> 10) & 0x3F; // bits 10-15: 화살표 시작 모양
            let arrow_end = (bl.attr >> 16) & 0x3F; // bits 16-21: 화살표 끝 모양
            let arrow_start_size = (bl.attr >> 22) & 0x0F; // bits 22-25: 화살표 시작 크기
            let arrow_end_size = (bl.attr >> 26) & 0x0F; // bits 26-29: 화살표 끝 크기

            let mut extra = format!(
                ",\"borderColor\":{},\"borderWidth\":{},\"borderAttr\":{},\"borderOutlineStyle\":{},\"lineAlpha\":{}\
                ,\"lineType\":{},\"lineEndShape\":{}\
                ,\"arrowStart\":{},\"arrowEnd\":{},\"arrowStartSize\":{},\"arrowEndSize\":{}\
                ,\"arrowStartFill\":{},\"arrowEndFill\":{}\
                ,\"rotationAngle\":{},\"horzFlip\":{},\"vertFlip\":{}\
                ,\"skewX\":{},\"skewY\":{}\
                ,\"fillType\":\"{}\"",
                bl.color, bl.width, bl.attr, bl.outline_style, bl.alpha,
                line_type, line_end_shape,
                arrow_start, arrow_end, arrow_start_size, arrow_end_size,
                bl.attr & 0x4000_0000 != 0, bl.attr & 0x8000_0000 != 0,
                sa.rotation_angle, sa.horz_flip, sa.vert_flip,
                skew_degrees(sa).0, skew_degrees(sa).1,
                fill_type
            );
            // 단색 채우기
            if let Some(ref s) = fill.solid {
                extra.push_str(&format!(
                    ",\"fillBgColor\":{},\"fillPatColor\":{},\"fillPatType\":{}",
                    s.background_color, s.pattern_color, s.pattern_type
                ));
            }
            // 그러데이션 채우기
            if let Some(ref g) = fill.gradient {
                extra.push_str(&format!(
                    ",\"gradientType\":{},\"gradientAngle\":{},\"gradientCenterX\":{},\"gradientCenterY\":{},\"gradientBlur\":{}",
                    g.gradient_type, g.angle, g.center_x, g.center_y, g.blur
                ));
            }
            if let Some(ref image) = fill.image {
                extra.push_str(&crate::document_core::helpers::image_fill_json(image));
            }
            extra.push_str(&format!(",\"fillAlpha\":{}", fill.alpha));
            // 그림자
            extra.push_str(&format!(",\"shadowType\":{},\"shadowColor\":{},\"shadowOffsetX\":{},\"shadowOffsetY\":{},\"shadowAlpha\":{}",
                d.shadow_type, d.shadow_color, d.shadow_offset_x, d.shadow_offset_y, d.shadow_alpha));
            extra.push_str(&format!(",\"scInstId\":{}", d.inst_id));
            extra
        } else {
            String::new()
        };

        // Rectangle 전용: 모서리 곡률
        let round_json = if let crate::model::shape::ShapeObject::Rectangle(ref rect) = shape {
            format!(",\"roundRate\":{}", rect.round_rate)
        } else if let crate::model::shape::ShapeObject::Arc(ref arc) = shape {
            // 호 테두리: 0 호·1 부채꼴·2 활(한컴 개체 속성 > 호 테두리)
            format!(",\"arcType\":{}", arc.arc_type)
        } else {
            String::new()
        };

        // 연결선 종류·가운데 점 좌표와 그 점을 옮기는 축
        // 직선은 돌리기 전 틀 크기(current)도 준다. 한/글 12.30 배치 탭은 돌린 직선의 크기 칸에 이 원래 크기를 보인다.
        let connector_json = if let crate::model::shape::ShapeObject::Line(ref line) = shape {
            let sa = &line.drawing.shape_attr;
            format!(
                ",\"frameWidth\":{},\"frameHeight\":{}{}",
                sa.current_width,
                sa.current_height,
                super::connector::connector_props_json(line)
            )
        } else {
            String::new()
        };

        let caption_json = Self::format_shape_caption_props_json(shape);
        Ok(format!(
            "{{{}{}{}{}{}{}}}",
            common_json, tb_json, extra_json, round_json, connector_json, caption_json
        ))
    }
    pub(super) fn validate_image_fill_reference(&self, props: &str) -> Result<(), HwpError> {
        if let Some(id) = crate::document_core::helpers::json_u32(props, "imageBinDataId") {
            let valid = id
                .checked_sub(1)
                .and_then(|index| self.document.doc_info.bin_data_list.get(index as usize))
                .is_some_and(|entry| {
                    entry.data_type != crate::model::bin_data::BinDataType::Storage
                });
            if !valid {
                return Err(HwpError::InvalidField(format!(
                    "문서에 없는 그림 자원: {id}"
                )));
            }
        }
        Ok(())
    }

    /// 글상자(Shape) 속성 변경 (네이티브).
    pub fn set_shape_properties_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        use crate::document_core::helpers::{json_bool, json_i16, json_i32, json_str, json_u8};

        let caption_styles = self.resolve_render_styles();
        let (dpi, hwp3_layout) = (self.dpi, self.document.layout_profile().hwp3_layout());
        self.validate_image_fill_reference(props_json)?;
        // 글자처럼 취급 전환·글자처럼 취급한 도형의 크기 편집은 문단 저장 줄을 다시 새긴다.
        let stored_end_before = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(parent_para_idx))
            .and_then(crate::renderer::composer::paragraph_flow_end);
        let inline_size_before =
            self.inline_object_size(section_idx, parent_para_idx, &[], control_idx);
        let shape = self.resolve_shape_control_mut(section_idx, parent_para_idx, control_idx)?;
        let skew = validated_skew(shape, props_json)?;
        let caption_width_before = shape_caption_text_width(shape);

        // [#8399] 어울림 배제 밴드 지문 — 그림 속성 편집(#6204)과 같은 재투영 판정.
        // 자리차지 도형은 캡션도 띠에 든다.
        let band_height = |shape: &crate::model::shape::ShapeObject| {
            crate::renderer::float_placement::is_para_topbottom_float(shape.common())
                .then(|| crate::renderer::float_placement::topbottom_shape_height_hu(shape))
        };
        let band_height_before = band_height(shape);
        let band_geometry_before = super::picture::picture_band_geometry(shape.common());
        // [#6740] 변환 파생 상태 무효화 판정용 — 어떤 대입보다 먼저 잰다.
        let transform_before =
            super::common::shape_transform_fingerprint(shape.common(), shape.shape_attr());

        // CommonObjAttr 업데이트
        // 리사이즈 핸들을 반대편으로 끌어당길 때 studio가 width/height=0 을 보내
        // 도형이 렌더러상 사라지는 버그 방어: 최소 크기 clamp.
        let c = shape.common_mut();
        // [#6806] 클램프는 퇴화값 0(리사이즈 핸들을 반대편으로 넘긴 경우)에만 건다.
        // 한컴 문서의 가로선은 높이 3·4 로 저장되어 있어(corpus 도형 894 중 95건이 200 미만)
        // `max(200)` 은 되먹임·undo 봉지의 정당한 값을 200 으로 부풀렸다.
        let width_before = c.width;
        let height_before = c.height;
        let restore_stored_zero = json_bool(props_json, "restoreStoredZero") == Some(true);
        let new_w = crate::document_core::helpers::json_u32(props_json, "width")
            .map(|w| super::clamp_degenerate_size(w, width_before, restore_stored_zero));
        let new_h = crate::document_core::helpers::json_u32(props_json, "height")
            .map(|h| super::clamp_degenerate_size(h, height_before, restore_stored_zero));
        Self::apply_common_obj_attr_from_json(c, props_json);

        // ShapeComponentAttr 크기/회전/채우기 동기화
        if let Some(d) = shape.drawing_mut() {
            // [#6806] 값이 실제로 바뀔 때만 `current_*` 를 따라가게 한다.
            // 게터가 내보내는 `width` 는 `common.width` 라, 종전에는 같은 봉지를 되먹여도
            // 크기가 다시 대입됐다.
            //
            // `original_*` 는 **생성 시 크기**(HWP5 SHAPE_COMPONENT offset 20/24)이고
            // 도형의 로컬 좌표계 크기다 — 렌더러는 끝점·꼭짓점을 `current/original` 로
            // 스케일한다(`layout/shape_layout.rs` Line 1388·Arc 1684·Rectangle 1156,
            // 글상자 글꼴 비 2691). 리사이즈는 상자만 바꾸고 로컬 좌표는 그대로 두므로
            // 여기서 `original_*` 를 다시 쓰면 분모가 분자를 따라가 스케일이 1 로 무너진다.
            // 묶음(아래)과 Polygon·Curve 는 이미 이 규칙을 지키고 있었고, 같은 렌더러
            // 의존을 가진 Line·Arc·Rectangle 만 빠져 있었다.
            if let Some(w) = new_w.filter(|&w| w != width_before) {
                d.shape_attr.current_width = w;
            }
            if let Some(h) = new_h.filter(|&h| h != height_before) {
                d.shape_attr.current_height = h;
            }

            // 회전/기울임
            if let Some(v) = json_i16(props_json, "rotationAngle") {
                d.shape_attr.rotation_angle = v;
            }
            // 대칭(flip)
            if let Some(v) = json_bool(props_json, "horzFlip") {
                d.shape_attr.horz_flip = v;
                if v {
                    d.shape_attr.flip |= 1;
                } else {
                    d.shape_attr.flip &= !1;
                }
            }
            if let Some(v) = json_bool(props_json, "vertFlip") {
                d.shape_attr.vert_flip = v;
                if v {
                    d.shape_attr.flip |= 2;
                } else {
                    d.shape_attr.flip &= !2;
                }
            }

            // 테두리 선 — 색상/굵기
            if let Some(v) = json_i32(props_json, "borderColor") {
                d.border_line.color = v as u32;
            }
            if let Some(v) = json_i32(props_json, "borderWidth") {
                d.border_line.width = v;
            }
            if let Some(v) = json_i32(props_json, "lineAlpha") {
                d.border_line.alpha = v.clamp(0, 255) as u8;
            }

            // 테두리 선 — attr 비트필드 개별 필드 업데이트
            {
                let mut attr = d.border_line.attr;
                if let Some(v) = json_i32(props_json, "lineType") {
                    attr = (attr & !0x3F) | ((v as u32) & 0x3F);
                }
                if let Some(v) = json_i32(props_json, "lineEndShape") {
                    attr = (attr & !(0x0F << 6)) | (((v as u32) & 0x0F) << 6);
                }
                if let Some(v) = json_i32(props_json, "arrowStart") {
                    attr = (attr & !(0x3F << 10)) | (((v as u32) & 0x3F) << 10);
                }
                if let Some(v) = json_i32(props_json, "arrowEnd") {
                    attr = (attr & !(0x3F << 16)) | (((v as u32) & 0x3F) << 16);
                }
                if let Some(v) = json_i32(props_json, "arrowStartSize") {
                    attr = (attr & !(0x0F << 22)) | (((v as u32) & 0x0F) << 22);
                }
                if let Some(v) = json_i32(props_json, "arrowEndSize") {
                    attr = (attr & !(0x0F << 26)) | (((v as u32) & 0x0F) << 26);
                }
                // 화살표 채움: 시작 bit 30, 끝 bit 31(HWPX headfill·tailfill)
                if let Some(fill) = json_bool(props_json, "arrowStartFill") {
                    attr = if fill {
                        attr | 0x4000_0000
                    } else {
                        attr & !0x4000_0000
                    };
                }
                if let Some(fill) = json_bool(props_json, "arrowEndFill") {
                    attr = if fill {
                        attr | 0x8000_0000
                    } else {
                        attr & !0x8000_0000
                    };
                }
                d.border_line.attr = attr;
            }

            // 채우기 (단색)
            if let Some(v) = json_str(props_json, "fillType") {
                d.fill.fill_type = match v.as_str() {
                    "solid" => crate::model::style::FillType::Solid,
                    "gradient" => crate::model::style::FillType::Gradient,
                    "image" => crate::model::style::FillType::Image,
                    _ => crate::model::style::FillType::None,
                };
            }
            if let Some(v) = json_i32(props_json, "fillBgColor") {
                let solid = d.fill.solid.get_or_insert_with(|| {
                    crate::model::style::SolidFill {
                        pattern_type: -1, // -1 = 단색 채우기 (0은 채우기 없음)
                        ..Default::default()
                    }
                });
                solid.background_color = v as u32;
            }
            if let Some(v) = json_i32(props_json, "fillPatColor") {
                let solid = d
                    .fill
                    .solid
                    .get_or_insert_with(|| crate::model::style::SolidFill {
                        pattern_type: -1,
                        ..Default::default()
                    });
                solid.pattern_color = v as u32;
            }
            if let Some(v) = json_i32(props_json, "fillPatType") {
                let solid = d
                    .fill
                    .solid
                    .get_or_insert_with(|| crate::model::style::SolidFill {
                        pattern_type: -1,
                        ..Default::default()
                    });
                solid.pattern_type = v;
            }
            if let Some(v) = json_u8(props_json, "fillAlpha") {
                d.fill.alpha = v;
            }

            // 채우기 (그라디언트)
            if let Some(v) = json_i16(props_json, "gradientType") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.gradient_type = v;
            }
            if let Some(v) = json_i16(props_json, "gradientAngle") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.angle = v;
            }
            if let Some(v) = json_i16(props_json, "gradientCenterX") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.center_x = v;
            }
            if let Some(v) = json_i16(props_json, "gradientCenterY") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.center_y = v;
            }
            if let Some(v) = json_i16(props_json, "gradientBlur") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.blur = v;
            }
            // 채우기 (그림) — 같은 문서의 그림 번호만 받는다.
            if let Some(image) = crate::document_core::helpers::image_fill_from_json(props_json) {
                d.fill.image = Some(image);
            }

            // 그림자
            if let Some(v) = crate::document_core::helpers::json_u32(props_json, "shadowType") {
                d.shadow_type = v;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowColor") {
                d.shadow_color = v as u32;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowOffsetX") {
                d.shadow_offset_x = v;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowOffsetY") {
                d.shadow_offset_y = v;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowAlpha") {
                d.shadow_alpha = v.clamp(0, 255) as u8;
            }

            // TextBox 속성 업데이트
            if let Some(ref mut tb) = d.text_box {
                if let Some(v) = json_i16(props_json, "tbMarginLeft") {
                    tb.margin_left = v;
                }
                if let Some(v) = json_i16(props_json, "tbMarginRight") {
                    tb.margin_right = v;
                }
                if let Some(v) = json_i16(props_json, "tbMarginTop") {
                    tb.margin_top = v;
                }
                if let Some(v) = json_i16(props_json, "tbMarginBottom") {
                    tb.margin_bottom = v;
                }
                if let Some(v) = json_str(props_json, "tbVerticalAlign") {
                    tb.vertical_align = match v.as_str() {
                        "Top" => crate::model::table::VerticalAlign::Top,
                        "Center" => crate::model::table::VerticalAlign::Center,
                        "Bottom" => crate::model::table::VerticalAlign::Bottom,
                        _ => tb.vertical_align,
                    };
                }
            }
        }

        // Rectangle 곡률
        if let crate::model::shape::ShapeObject::Rectangle(ref mut rect) = shape {
            if let Some(v) = crate::document_core::helpers::json_u8(props_json, "roundRate") {
                rect.round_rate = v;
            }
        }
        // 호 테두리(0 호·1 부채꼴·2 활)
        if let crate::model::shape::ShapeObject::Arc(ref mut arc) = shape {
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "arcType") {
                arc.arc_type = v.clamp(0, 2) as u8;
            }
        }

        // 꼭짓점은 original 좌표계로 보존한다. current/common 크기로 덮으면
        // 저장 시 current/original 배율이 두 번 적용된다.
        group_geometry::finish_top_level_edit(shape, transform_before);

        let caption_changed = Self::apply_shape_caption_props(shape, props_json);
        reflow_shape_caption_if_width_changed(
            shape,
            caption_width_before,
            &caption_styles,
            dpi,
            hwp3_layout,
        );

        // 묶음 크기 바꾸기: original은 두고 current와 자손 행렬에 배율을 합성한다(한컴 12.30).
        if let crate::model::shape::ShapeObject::Group(ref mut group) = shape {
            group_geometry::finish_group_edit(group, transform_before, new_w, new_h);
        }

        super::common::update_changed_polygon_geometry(shape, transform_before);
        apply_skew(shape, skew);

        if caption_changed {
            crate::parser::assign_auto_numbers(&mut self.document);
        }

        // 리플로우 + 렌더 트리 캐시 무효화
        let section = &mut self.document.sections[section_idx];
        section.raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();
        // [#8399] 어울림 도형의 밴드 기하가 바뀌면 그 밴드에 되감긴 문단의 저장 줄을 새로
        // 새긴다. 밴드를 만들 수 없는 형상이면 종전 경로가 그대로 남는다.
        let band_geometry_after = self
            .resolve_shape_control_mut(section_idx, parent_para_idx, control_idx)
            .ok()
            .map(|shape| super::picture::picture_band_geometry(shape.common()));
        // 글자처럼 취급 도형은 캡션을 달거나 지워도 줄에서 차지하는 높이가 바뀐다.
        let inline_size_changed = inline_size_before.is_some()
            && self.inline_object_size(section_idx, parent_para_idx, &[], control_idx)
                != inline_size_before;
        let band_height_after = self
            .resolve_shape_control_mut(section_idx, parent_para_idx, control_idx)
            .ok()
            .and_then(|shape| band_height(shape));
        if band_geometry_after.as_ref() != Some(&band_geometry_before)
            || band_height_after != band_height_before
            || inline_size_changed
        {
            let _ = self.apply_body_edit_through_picture_band(section_idx, parent_para_idx, |_| {});
            // 글자처럼 취급을 켜거나 끄면(또는 그런 도형의 크기를 바꾸면) 줄 높이가 개체를 따라야
            // 한/글처럼 개체가 줄 위에 선다. 저장 줄을 다시 새기지 않으면 이전 줄 높이로 그리고 저장한다.
            if band_geometry_before.treat_as_char
                || band_geometry_after
                    .as_ref()
                    .is_some_and(|band| band.treat_as_char)
            {
                self.reflow_body_inline_object_change(
                    section_idx,
                    parent_para_idx,
                    stored_end_before,
                );
                self.recompose_section(section_idx);
                self.paginate_if_needed();
                self.invalidate_page_tree_cache();
            }
        }

        self.event_log.push(DocumentEvent::PictureResized {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }
    /// [Task #1138] Shape 속성 → JSON. get_shape_properties_native +
    /// get_cell_shape_properties_by_path_native 공유.
    pub(crate) fn format_shape_props_inner(
        shape: &crate::model::shape::ShapeObject,
    ) -> Result<String, HwpError> {
        let c = shape.common();
        let common_json = Self::common_obj_attr_to_json(c);

        // TextBox 속성
        let tb_json = if let Some(tb) = get_textbox_from_shape(shape) {
            let va = match tb.vertical_align {
                crate::model::table::VerticalAlign::Top => "Top",
                crate::model::table::VerticalAlign::Center => "Center",
                crate::model::table::VerticalAlign::Bottom => "Bottom",
            };
            format!(
                ",\"tbMarginLeft\":{},\"tbMarginRight\":{},\"tbMarginTop\":{},\"tbMarginBottom\":{},\"tbVerticalAlign\":\"{}\"",
                tb.margin_left, tb.margin_right, tb.margin_top, tb.margin_bottom, va
            )
        } else {
            String::new()
        };

        // 테두리 / 회전 / 채우기 정보
        let drawing = shape.drawing();
        let extra_json = if let Some(d) = drawing {
            let sa = &d.shape_attr;
            let fill = &d.fill;
            let fill_type = match fill.fill_type {
                crate::model::style::FillType::None => "none",
                crate::model::style::FillType::Solid => "solid",
                crate::model::style::FillType::Gradient => "gradient",
                crate::model::style::FillType::Image => "image",
            };
            let bl = &d.border_line;
            let line_type = bl.attr & 0x3F;
            let line_end_shape = (bl.attr >> 6) & 0x0F;
            let arrow_start = (bl.attr >> 10) & 0x3F;
            let arrow_end = (bl.attr >> 16) & 0x3F;
            let arrow_start_size = (bl.attr >> 22) & 0x0F;
            let arrow_end_size = (bl.attr >> 26) & 0x0F;

            let mut extra = format!(
                ",\"borderColor\":{},\"borderWidth\":{},\"borderAttr\":{},\"borderOutlineStyle\":{},\"lineAlpha\":{}\
                ,\"lineType\":{},\"lineEndShape\":{}\
                ,\"arrowStart\":{},\"arrowEnd\":{},\"arrowStartSize\":{},\"arrowEndSize\":{}\
                ,\"arrowStartFill\":{},\"arrowEndFill\":{}\
                ,\"rotationAngle\":{},\"horzFlip\":{},\"vertFlip\":{}\
                ,\"skewX\":{},\"skewY\":{}\
                ,\"fillType\":\"{}\"",
                bl.color, bl.width, bl.attr, bl.outline_style, bl.alpha,
                line_type, line_end_shape,
                arrow_start, arrow_end, arrow_start_size, arrow_end_size,
                bl.attr & 0x4000_0000 != 0, bl.attr & 0x8000_0000 != 0,
                sa.rotation_angle, sa.horz_flip, sa.vert_flip,
                skew_degrees(sa).0, skew_degrees(sa).1,
                fill_type
            );
            if let Some(ref s) = fill.solid {
                extra.push_str(&format!(
                    ",\"fillBgColor\":{},\"fillPatColor\":{},\"fillPatType\":{}",
                    s.background_color, s.pattern_color, s.pattern_type
                ));
            }
            if let Some(ref g) = fill.gradient {
                extra.push_str(&format!(
                    ",\"gradientType\":{},\"gradientAngle\":{},\"gradientCenterX\":{},\"gradientCenterY\":{},\"gradientBlur\":{}",
                    g.gradient_type, g.angle, g.center_x, g.center_y, g.blur
                ));
            }
            if let Some(ref image) = fill.image {
                extra.push_str(&crate::document_core::helpers::image_fill_json(image));
            }
            extra.push_str(&format!(",\"fillAlpha\":{}", fill.alpha));
            extra.push_str(&format!(",\"shadowType\":{},\"shadowColor\":{},\"shadowOffsetX\":{},\"shadowOffsetY\":{},\"shadowAlpha\":{}",
                d.shadow_type, d.shadow_color, d.shadow_offset_x, d.shadow_offset_y, d.shadow_alpha));
            extra.push_str(&format!(",\"scInstId\":{}", d.inst_id));
            extra
        } else {
            String::new()
        };

        let round_json = if let crate::model::shape::ShapeObject::Rectangle(ref rect) = shape {
            format!(",\"roundRate\":{}", rect.round_rate)
        } else if let crate::model::shape::ShapeObject::Arc(ref arc) = shape {
            format!(",\"arcType\":{}", arc.arc_type)
        } else {
            String::new()
        };

        // 연결선 종류·가운데 점 좌표와 그 점을 옮기는 축
        // 직선은 돌리기 전 틀 크기(current)도 준다. 한/글 12.30 배치 탭은 돌린 직선의 크기 칸에 이 원래 크기를 보인다.
        let connector_json = if let crate::model::shape::ShapeObject::Line(ref line) = shape {
            let sa = &line.drawing.shape_attr;
            format!(
                ",\"frameWidth\":{},\"frameHeight\":{}{}",
                sa.current_width,
                sa.current_height,
                super::connector::connector_props_json(line)
            )
        } else {
            String::new()
        };

        let caption_json = Self::format_shape_caption_props_json(shape);
        Ok(format!(
            "{{{}{}{}{}{}{}}}",
            common_json, tb_json, extra_json, round_json, connector_json, caption_json
        ))
    }
    /// [Task #1138] Shape 속성 JSON 적용 (mutation only). 후처리 (recompose /
    /// paginate / cache invalidate / event log) 는 호출자 책임.
    /// set_shape_properties_native + set_cell_shape_properties_by_path_native 공유.
    /// 반환: caption_changed (true면 호출자가 AutoNumber 후처리 필요).
    pub(crate) fn apply_shape_props_inner(
        shape: &mut crate::model::shape::ShapeObject,
        props_json: &str,
    ) -> Result<bool, HwpError> {
        use crate::document_core::helpers::{json_bool, json_i16, json_i32, json_str, json_u8};

        let skew = validated_skew(shape, props_json)?;
        // [#6740] 변환 파생 상태 무효화 판정용 — 어떤 대입보다 먼저 잰다.
        let transform_before =
            super::common::shape_transform_fingerprint(shape.common(), shape.shape_attr());

        let c = shape.common_mut();
        // [#6806] 클램프는 퇴화값 0(리사이즈 핸들을 반대편으로 넘긴 경우)에만 건다.
        // 한컴 문서의 가로선은 높이 3·4 로 저장되어 있어(corpus 도형 894 중 95건이 200 미만)
        // `max(200)` 은 되먹임·undo 봉지의 정당한 값을 200 으로 부풀렸다.
        let width_before = c.width;
        let height_before = c.height;
        let restore_stored_zero = json_bool(props_json, "restoreStoredZero") == Some(true);
        let new_w = crate::document_core::helpers::json_u32(props_json, "width")
            .map(|w| super::clamp_degenerate_size(w, width_before, restore_stored_zero));
        let new_h = crate::document_core::helpers::json_u32(props_json, "height")
            .map(|h| super::clamp_degenerate_size(h, height_before, restore_stored_zero));
        Self::apply_common_obj_attr_from_json(c, props_json);

        if let Some(d) = shape.drawing_mut() {
            // [#6806] 본문 경로와 동형 — 값이 바뀔 때만 `current_*` 만 따라간다.
            // `original_*`(생성 시 크기)는 렌더 스케일 분모라 리사이즈가 다시 쓰지 않는다.
            if let Some(w) = new_w.filter(|&w| w != width_before) {
                d.shape_attr.current_width = w;
            }
            if let Some(h) = new_h.filter(|&h| h != height_before) {
                d.shape_attr.current_height = h;
            }
            if let Some(v) = json_i16(props_json, "rotationAngle") {
                d.shape_attr.rotation_angle = v;
            }
            if let Some(v) = json_bool(props_json, "horzFlip") {
                d.shape_attr.horz_flip = v;
                if v {
                    d.shape_attr.flip |= 1;
                } else {
                    d.shape_attr.flip &= !1;
                }
            }
            if let Some(v) = json_bool(props_json, "vertFlip") {
                d.shape_attr.vert_flip = v;
                if v {
                    d.shape_attr.flip |= 2;
                } else {
                    d.shape_attr.flip &= !2;
                }
            }
            if let Some(v) = json_i32(props_json, "borderColor") {
                d.border_line.color = v as u32;
            }
            if let Some(v) = json_i32(props_json, "borderWidth") {
                d.border_line.width = v;
            }
            if let Some(v) = json_i32(props_json, "lineAlpha") {
                d.border_line.alpha = v.clamp(0, 255) as u8;
            }
            {
                let mut attr = d.border_line.attr;
                if let Some(v) = json_i32(props_json, "lineType") {
                    attr = (attr & !0x3F) | ((v as u32) & 0x3F);
                }
                if let Some(v) = json_i32(props_json, "lineEndShape") {
                    attr = (attr & !(0x0F << 6)) | (((v as u32) & 0x0F) << 6);
                }
                if let Some(v) = json_i32(props_json, "arrowStart") {
                    attr = (attr & !(0x3F << 10)) | (((v as u32) & 0x3F) << 10);
                }
                if let Some(v) = json_i32(props_json, "arrowEnd") {
                    attr = (attr & !(0x3F << 16)) | (((v as u32) & 0x3F) << 16);
                }
                if let Some(v) = json_i32(props_json, "arrowStartSize") {
                    attr = (attr & !(0x0F << 22)) | (((v as u32) & 0x0F) << 22);
                }
                if let Some(v) = json_i32(props_json, "arrowEndSize") {
                    attr = (attr & !(0x0F << 26)) | (((v as u32) & 0x0F) << 26);
                }
                // 화살표 채움: 시작 bit 30, 끝 bit 31(HWPX headfill·tailfill)
                if let Some(fill) = json_bool(props_json, "arrowStartFill") {
                    attr = if fill {
                        attr | 0x4000_0000
                    } else {
                        attr & !0x4000_0000
                    };
                }
                if let Some(fill) = json_bool(props_json, "arrowEndFill") {
                    attr = if fill {
                        attr | 0x8000_0000
                    } else {
                        attr & !0x8000_0000
                    };
                }
                d.border_line.attr = attr;
            }
            if let Some(v) = json_str(props_json, "fillType") {
                d.fill.fill_type = match v.as_str() {
                    "solid" => crate::model::style::FillType::Solid,
                    "gradient" => crate::model::style::FillType::Gradient,
                    "image" => crate::model::style::FillType::Image,
                    _ => crate::model::style::FillType::None,
                };
            }
            if let Some(v) = json_i32(props_json, "fillBgColor") {
                let solid = d
                    .fill
                    .solid
                    .get_or_insert_with(|| crate::model::style::SolidFill {
                        pattern_type: -1,
                        ..Default::default()
                    });
                solid.background_color = v as u32;
            }
            if let Some(v) = json_i32(props_json, "fillPatColor") {
                let solid = d
                    .fill
                    .solid
                    .get_or_insert_with(|| crate::model::style::SolidFill {
                        pattern_type: -1,
                        ..Default::default()
                    });
                solid.pattern_color = v as u32;
            }
            if let Some(v) = json_i32(props_json, "fillPatType") {
                let solid = d
                    .fill
                    .solid
                    .get_or_insert_with(|| crate::model::style::SolidFill {
                        pattern_type: -1,
                        ..Default::default()
                    });
                solid.pattern_type = v;
            }
            if let Some(v) = json_u8(props_json, "fillAlpha") {
                d.fill.alpha = v;
            }
            if let Some(v) = json_i16(props_json, "gradientType") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.gradient_type = v;
            }
            if let Some(v) = json_i16(props_json, "gradientAngle") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.angle = v;
            }
            if let Some(v) = json_i16(props_json, "gradientCenterX") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.center_x = v;
            }
            if let Some(v) = json_i16(props_json, "gradientCenterY") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.center_y = v;
            }
            if let Some(v) = json_i16(props_json, "gradientBlur") {
                let grad = d.fill.gradient.get_or_insert_with(Default::default);
                grad.blur = v;
            }
            // 채우기 (그림) — 같은 문서의 그림 번호만 받는다.
            if let Some(image) = crate::document_core::helpers::image_fill_from_json(props_json) {
                d.fill.image = Some(image);
            }
            if let Some(v) = crate::document_core::helpers::json_u32(props_json, "shadowType") {
                d.shadow_type = v;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowColor") {
                d.shadow_color = v as u32;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowOffsetX") {
                d.shadow_offset_x = v;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowOffsetY") {
                d.shadow_offset_y = v;
            }
            if let Some(v) = crate::document_core::helpers::json_i32(props_json, "shadowAlpha") {
                d.shadow_alpha = v.clamp(0, 255) as u8;
            }
            if let Some(ref mut tb) = d.text_box {
                if let Some(v) = json_i16(props_json, "tbMarginLeft") {
                    tb.margin_left = v;
                }
                if let Some(v) = json_i16(props_json, "tbMarginRight") {
                    tb.margin_right = v;
                }
                if let Some(v) = json_i16(props_json, "tbMarginTop") {
                    tb.margin_top = v;
                }
                if let Some(v) = json_i16(props_json, "tbMarginBottom") {
                    tb.margin_bottom = v;
                }
                if let Some(v) = json_str(props_json, "tbVerticalAlign") {
                    tb.vertical_align = match v.as_str() {
                        "Top" => crate::model::table::VerticalAlign::Top,
                        "Center" => crate::model::table::VerticalAlign::Center,
                        "Bottom" => crate::model::table::VerticalAlign::Bottom,
                        _ => tb.vertical_align,
                    };
                }
            }
        }

        if let crate::model::shape::ShapeObject::Rectangle(ref mut rect) = shape {
            if let Some(v) = crate::document_core::helpers::json_u8(props_json, "roundRate") {
                rect.round_rate = v;
            }
        }

        group_geometry::finish_top_level_edit(shape, transform_before);

        let caption_changed = Self::apply_shape_caption_props(shape, props_json);

        if let crate::model::shape::ShapeObject::Group(ref mut group) = shape {
            group_geometry::finish_group_edit(group, transform_before, new_w, new_h);
        }
        super::common::update_changed_polygon_geometry(shape, transform_before);
        apply_skew(shape, skew);
        Ok(caption_changed)
    }
    /// 글상자(Shape) 삭제 (네이티브).
    ///
    /// delete_picture_control_native()와 동일한 패턴.
    pub fn delete_shape_control_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        let section = &mut self.document.sections[section_idx];
        if parent_para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과",
                parent_para_idx
            )));
        }
        let para = &mut section.paragraphs[parent_para_idx];
        if control_idx >= para.controls.len() {
            return Err(HwpError::RenderError(format!(
                "컨트롤 인덱스 {} 범위 초과",
                control_idx
            )));
        }
        if !matches!(&para.controls[control_idx], Control::Shape(_)) {
            return Err(HwpError::RenderError(
                "지정된 컨트롤이 Shape이 아닙니다".to_string(),
            ));
        }

        para.remove_control(control_idx);
        // 활성 필드 자신 또는 셀의 본문 소유자 번호를 같은 제거 결과로 갱신한다.
        Self::remap_active_field_root_control(
            &mut self.active_field,
            section_idx,
            parent_para_idx,
            |index| match index.cmp(&control_idx) {
                std::cmp::Ordering::Less => Some(index),
                std::cmp::Ordering::Equal => None,
                std::cmp::Ordering::Greater => Some(index - 1),
            },
        );

        // line_segs 재계산: 도형 높이가 반영된 line_segs를 텍스트 기반으로 리셋
        Self::reflow_paragraph_line_segs_after_control_delete(para, &self.styles, self.dpi);

        section.raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::PictureDeleted {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }
    /// 커서 위치에 글상자(Rectangle + TextBox)를 삽입한다 (네이티브).
    pub fn create_shape_control_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
        width: u32,
        height: u32,
        horz_offset: u32,
        vert_offset: u32,
        treat_as_char: bool,
        text_wrap_str: &str,
        shape_type: &str,
        line_flip_x: bool,
        line_flip_y: bool,
        polygon_points: &[crate::model::Point],
    ) -> Result<String, HwpError> {
        use crate::model::paragraph::{CharShapeRef, LineSeg};
        use crate::model::shape::*;
        use crate::model::style::{Fill, ShapeBorderLine};

        // 유효성 검사
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        if para_idx >= self.document.sections[section_idx].paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과",
                para_idx
            )));
        }
        if width == 0 && height == 0 {
            return Err(HwpError::RenderError(
                "폭과 높이가 모두 0입니다".to_string(),
            ));
        }

        let text_wrap = match text_wrap_str {
            "Square" => TextWrap::Square,
            "Tight" => TextWrap::Tight,
            "Through" => TextWrap::Through,
            "TopAndBottom" => TextWrap::TopAndBottom,
            "BehindText" => TextWrap::BehindText,
            "InFrontOfText" => TextWrap::InFrontOfText,
            _ => TextWrap::InFrontOfText,
        };

        // 커서 위치 문단의 속성 상속 — 혼합 글자모양 문단에서는 커서 offset 의 글자모양이 기준.
        let current_para = &self.document.sections[section_idx].paragraphs[para_idx];
        let default_char_shape_id: u32 = current_para.char_shape_id_at(char_offset).unwrap_or(0);
        let default_para_shape_id: u16 = current_para.para_shape_id;

        // 편집 영역 폭
        let pd = &self.document.sections[section_idx].section_def.page_def;
        let content_width =
            (pd.width as i32 - pd.margin_left as i32 - pd.margin_right as i32).max(7200) as u32;

        // attr 비트 계산
        // 도형(line/ellipse/rectangle) 및 floating 글상자: 한컴 기본값 0x046A4000
        //   Paper/Top/Paper/Left/InFrontOfText + 절대크기 + allow_overlap + bit26
        // inline 글상자(treat_as_char=true): Para/Top/Column/Left/Square = 0x0A0210
        // [Task #1280 v2] 삽입 글상자는 한컴 정답값 floating(treat_as_char=false)+글앞으로(InFrontOfText).
        //   권위 샘플 samples/textbox-under-image.hwp 실측: 글상자 배치=글앞으로/Paper/Paper/false.
        //   serializer(control.rs:1768)는 common.attr!=0 이면 그대로 직렬화하므로 attr 와 enum 필드를
        //   함께 정합시킨다. treat_as_char=true 인 inline 글상자는 #1280 본편 동작을 그대로 보존.
        let inline_textbox = shape_type == "textbox" && treat_as_char;
        let mut attr: u32 = if inline_textbox { 0x0A0210 } else { 0x046A4000 };
        if treat_as_char {
            attr |= 0x01;
        }

        // --- 빈 문단 (글상자 내부용) ---
        let tb_inner_width = width.saturating_sub(1020); // 양쪽 여백 510+510
        let mut inner_raw_header_extra = vec![0u8; 10];
        inner_raw_header_extra[0..2].copy_from_slice(&1u16.to_le_bytes());
        inner_raw_header_extra[4..6].copy_from_slice(&1u16.to_le_bytes());
        let inner_para = Paragraph {
            text: String::new(),
            char_count: 1,
            char_count_msb: true,
            control_mask: 0,
            para_shape_id: default_para_shape_id,
            style_id: 0,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: default_char_shape_id,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                line_height: 1000,
                text_height: 1000,
                baseline_distance: 850,
                line_spacing: 600,
                segment_width: tb_inner_width as i32,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
                ..Default::default()
            }],
            has_para_text: false,
            raw_header_extra: inner_raw_header_extra,
            ..Default::default()
        };

        // --- 도형 구조 조립 ---
        let w_i = width as i32;
        let h_i = height as i32;
        let new_z_order = self.max_shape_z_order_in_section(section_idx) + 1;

        // ctrl_id 결정
        let is_connector = shape_type.starts_with("connector-");
        // 한컴은 원본·현재·공통 크기의 0축을 가진 선을 인쇄에서 누락할 수 있다.
        // 선 끝점은 요청된 0축 그대로 유지하고 저장 프레임만 최소 1HU로 둔다.
        let (stored_width, stored_height) = if shape_type == "line" || is_connector {
            (width.max(1), height.max(1))
        } else {
            (width, height)
        };
        let ctrl_id: u32 = match shape_type {
            "line"
            | "connector-straight"
            | "connector-stroke"
            | "connector-arc"
            | "connector-straight-arrow"
            | "connector-stroke-arrow"
            | "connector-arc-arrow" => {
                if is_connector {
                    0x24636f6c
                } else {
                    0x246c696e
                }
            } // '$col' or '$lin'
            "ellipse" => 0x24656c6c, // '$ell'
            "polygon" => 0x24706f6c, // '$pol'
            "arc" => 0x24617263,     // '$arc'
            _ => 0x24726563,         // '$rec' (rectangle, textbox)
        };

        // instance_id 생성: 고유 해시 (z_order 기반 + 위치/크기)
        let instance_id: u32 = {
            let mut h: u32 = 0x7de30000;
            h = h.wrapping_add(new_z_order as u32 * 0x100);
            h = h.wrapping_add(horz_offset.wrapping_mul(3));
            h = h.wrapping_add(vert_offset.wrapping_mul(7));
            h = h.wrapping_add(width);
            h = h.wrapping_add(height.wrapping_mul(0x1b));
            h |= 0x40000000; // bit30 설정 (한컴 호환)
            if h == 0 {
                h = 0x7de34b69;
            }
            h
        };

        let common = CommonObjAttr {
            ctrl_id,
            attr,
            vertical_offset: vert_offset,
            horizontal_offset: horz_offset,
            width: stored_width,
            height: stored_height,
            z_order: new_z_order,
            instance_id,
            margin: if shape_type == "textbox" {
                crate::model::Padding {
                    left: 283,
                    right: 283,
                    top: 283,
                    bottom: 283,
                }
            } else {
                crate::model::Padding {
                    left: 0,
                    right: 0,
                    top: 0,
                    bottom: 0,
                }
            },
            treat_as_char,
            // [Task #1280 v2] inline 글상자만 Para/Column(본문 기준), floating 글상자·도형은 Paper.
            vert_rel_to: if inline_textbox {
                VertRelTo::Para
            } else {
                VertRelTo::Paper
            },
            vert_align: VertAlign::Top,
            horz_rel_to: if inline_textbox {
                HorzRelTo::Column
            } else {
                HorzRelTo::Paper
            },
            horz_align: HorzAlign::Left,
            text_wrap,
            description: match shape_type {
                "line" => "선입니다.".to_string(),
                "ellipse" => "타원입니다.".to_string(),
                "rectangle" => "사각형입니다.".to_string(),
                "textbox" => "글상자입니다.".to_string(),
                "polygon" => "다각형입니다.".to_string(),
                "arc" => "호입니다.".to_string(),
                "connector-straight" => "직선 연결선입니다.".to_string(),
                "connector-stroke" => "꺾인 연결선입니다.".to_string(),
                "connector-arc" => "곡선 연결선입니다.".to_string(),
                _ => "그리기 개체.".to_string(),
            },
            ..Default::default()
        };

        let has_textbox = shape_type == "textbox";
        let has_fill = shape_type != "line" && !is_connector;

        let mut drawing = DrawingObjAttr {
            shape_attr: ShapeComponentAttr {
                ctrl_id,
                is_two_ctrl_id: true,
                original_width: stored_width,
                original_height: stored_height,
                current_width: stored_width,
                current_height: stored_height,
                local_file_version: 1,
                flip: 0x00080000, // 한컴 기본값
                rotation_center: crate::model::Point {
                    x: (width / 2) as i32,
                    y: (height / 2) as i32,
                },
                ..Default::default()
            },
            border_line: ShapeBorderLine {
                color: 0,
                width: 33,
                attr: 0xD1000041,
                outline_style: 0,
                alpha: 0,
            },
            fill: if has_fill {
                Fill {
                    fill_type: crate::model::style::FillType::Solid,
                    solid: Some(crate::model::style::SolidFill {
                        background_color: 0x00FFFFFF,
                        pattern_color: 0,
                        pattern_type: -1,
                    }),
                    gradient: None,
                    image: None,
                    alpha: 0,
                }
            } else {
                Fill::default()
            },
            text_box: if has_textbox {
                Some(TextBox {
                    font_line_heights_refreshed: false,
                    paint_clip: None,
                    list_attr: 0,
                    vertical_all: false,
                    editable: false,
                    text_margin_explicit: false,
                    vertical_align: crate::model::table::VerticalAlign::Top,
                    margin_left: 283,
                    margin_right: 283,
                    margin_top: 283,
                    margin_bottom: 283,
                    max_width: width,
                    raw_list_header_extra: vec![0u8; 13],
                    paragraphs: vec![inner_para],
                })
            } else {
                None
            },
            // inst_id: 한컴 SubjectID 기준 = (CTRL_HEADER instance_id & 0x3FFFFFFF) + 1
            inst_id: (instance_id & 0x3FFFFFFF) + 1,
            ..Default::default()
        };
        drawing.sync_text_box_storage_bit();

        let shape_obj = match shape_type {
            "line"
            | "connector-straight"
            | "connector-stroke"
            | "connector-arc"
            | "connector-straight-arrow"
            | "connector-stroke-arrow"
            | "connector-arc-arrow" => {
                // 드래그 방향에 따라 시작/끝점 결정
                let (sx, sy, ex, ey) = match (line_flip_x, line_flip_y) {
                    (false, false) => (0, 0, w_i, h_i), // 좌상→우하
                    (false, true) => (0, h_i, w_i, 0),  // 좌하→우상
                    (true, false) => (w_i, 0, 0, h_i),  // 우상→좌하
                    (true, true) => (w_i, h_i, 0, 0),   // 우하→좌상
                };
                let connector = if is_connector {
                    use crate::model::shape::{ConnectorControlPoint, ConnectorData, LinkLineType};
                    let link_type = match shape_type {
                        "connector-straight" => LinkLineType::StraightNoArrow,
                        "connector-straight-arrow" => LinkLineType::StraightOneWay,
                        "connector-stroke" => LinkLineType::StrokeNoArrow,
                        "connector-stroke-arrow" => LinkLineType::StrokeOneWay,
                        "connector-arc" => LinkLineType::ArcNoArrow,
                        "connector-arc-arrow" => LinkLineType::ArcOneWay,
                        _ => LinkLineType::StraightNoArrow,
                    };
                    // 꺽인/곡선 연결선: 한컴 호환 제어점 생성
                    // 구조: 시작앵커(type=3) + 중간점(type=2) + 끝앵커(type=26)
                    let control_points = match link_type {
                        LinkLineType::StrokeNoArrow
                        | LinkLineType::StrokeOneWay
                        | LinkLineType::StrokeBoth
                        | LinkLineType::ArcNoArrow
                        | LinkLineType::ArcOneWay
                        | LinkLineType::ArcBoth => {
                            vec![
                                ConnectorControlPoint {
                                    x: sx,
                                    y: sy,
                                    point_type: 3,
                                }, // 시작 앵커
                                ConnectorControlPoint {
                                    x: ex,
                                    y: sy,
                                    point_type: 2,
                                }, // 중간 (직각 꺾임)
                                ConnectorControlPoint {
                                    x: ex,
                                    y: ey,
                                    point_type: 26,
                                }, // 끝 앵커
                            ]
                        }
                        _ => Vec::new(),
                    };
                    Some(ConnectorData {
                        link_type,
                        start_subject_id: 0,
                        start_subject_index: 0,
                        end_subject_id: 0,
                        end_subject_index: 0,
                        control_points,
                        raw_trailing: vec![0x1a, 0, 0, 0, 0, 0], // 한컴 호환 패딩
                    })
                } else {
                    None
                };
                ShapeObject::Line(LineShape {
                    common,
                    drawing,
                    start: crate::model::Point { x: sx, y: sy },
                    end: crate::model::Point { x: ex, y: ey },
                    // 끌기 방향은 위 끝점 좌표에 이미 담겼다. 방향 반전 플래그까지 켜면
                    // 시작과 끝을 한 번 더 바꿔 그린다(`line_direction`, #8153).
                    started_right_or_bottom: false,
                    connector,
                })
            }
            "ellipse" => ShapeObject::Ellipse(EllipseShape {
                common,
                drawing,
                attr: 0,
                center: crate::model::Point {
                    x: w_i / 2,
                    y: h_i / 2,
                },
                axis1: crate::model::Point { x: w_i, y: h_i / 2 },
                axis2: crate::model::Point { x: w_i / 2, y: h_i },
                start1: crate::model::Point { x: w_i, y: h_i / 2 },
                end1: crate::model::Point { x: w_i, y: h_i / 2 },
                start2: crate::model::Point { x: w_i, y: h_i / 2 },
                end2: crate::model::Point { x: w_i, y: h_i / 2 },
            }),
            "polygon" => {
                let points = if !polygon_points.is_empty() {
                    polygon_points.to_vec()
                } else {
                    // 기본 삼각형 (bbox 내접)
                    vec![
                        crate::model::Point { x: w_i / 2, y: 0 },
                        crate::model::Point { x: w_i, y: h_i },
                        crate::model::Point { x: 0, y: h_i },
                    ]
                };
                ShapeObject::Polygon(PolygonShape {
                    common,
                    drawing,
                    points,
                    affine_edit_reference: None,
                    raw_trailing: Vec::new(),
                })
            }
            "arc" => {
                // 사각형에 내접하는 타원의 1/4 호 (우상 사분면)
                // center: bbox 중심, axis1: 우측 중앙, axis2: 상단 중앙
                ShapeObject::Arc(ArcShape {
                    common,
                    drawing,
                    arc_type: 0, // 0=Arc
                    center: crate::model::Point {
                        x: w_i / 2,
                        y: h_i / 2,
                    },
                    axis1: crate::model::Point { x: w_i, y: h_i / 2 },
                    axis2: crate::model::Point { x: w_i / 2, y: 0 },
                })
            }
            _ => ShapeObject::Rectangle(RectangleShape {
                common,
                drawing,
                round_rate: 0,
                x_coords: [0, w_i, w_i, 0],
                y_coords: [0, 0, h_i, h_i],
                text_art_record: None,
            }),
        };

        let stored_end_before = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[para_idx],
        );
        // --- 기존 문단에 인라인 컨트롤로 삽입 ---
        self.document.sections[section_idx].raw_stream = None;

        let insert_para_idx = para_idx;
        let insert_ctrl_idx;
        {
            let paragraph = &mut self.document.sections[section_idx].paragraphs[para_idx];

            // 컨트롤 삽입 위치 결정 (char_offset 기준)
            let insert_idx = {
                let positions = paragraph.control_edit_positions();
                let mut idx = paragraph.controls.len();
                for (i, &pos) in positions.iter().enumerate() {
                    if pos > char_offset {
                        idx = i;
                        break;
                    }
                }
                idx
            };

            // 컨트롤 추가
            // [#3214] controls 기준 인덱스를 ctrl_data_records 에 그대로 쓰기 전에 정렬한다.
            paragraph.align_ctrl_data_records();
            paragraph
                .controls
                .insert(insert_idx, Control::Shape(Box::new(shape_obj)));
            paragraph.ctrl_data_records.insert(insert_idx, None);

            // 컨트롤은 char_offsets 에 원소로 들어가지 않고 8 code unit 갭으로 표현된다.
            // 각주·수식·그림 경로와 같은 공용 시프트로 갭을 내고 뒤 누름틀 번호도 민다.
            paragraph.shift_for_inline_control_insert(insert_idx, char_offset);

            // char_count 갱신 (확장 컨트롤 = 8 code units)
            paragraph.char_count += 8;

            // control_mask에 GSO 비트 설정
            paragraph.control_mask |= 0x00000800;
            // has_para_text 보장
            paragraph.has_para_text = true;
            insert_ctrl_idx = insert_idx;
        }
        self.shift_active_field_for_control_insert(section_idx, para_idx, insert_ctrl_idx);

        if treat_as_char {
            self.reflow_body_inline_object_change(section_idx, para_idx, stored_end_before);
        }

        // 리플로우 + 페이지네이션
        self.recompose_section(section_idx);
        self.paginate_if_needed();
        // [#8399] 어울림 도형은 host 와 뒤 문단의 줄을 깎는다 — 그림 밴드와 같은 소유자가
        // 저장 줄을 발행한다. 밴드를 만들 수 없으면 종전 전폭 줄이 남는다.
        if !treat_as_char {
            let _ = self.apply_body_edit_through_picture_band(section_idx, insert_para_idx, |_| {});
        }

        self.event_log.push(DocumentEvent::PictureInserted {
            section: section_idx,
            para: insert_para_idx,
        });
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"controlIdx\":{}",
            insert_para_idx, insert_ctrl_idx
        )))
    }
    /// 실제 편집 쪽에서 같은 표시 층의 부동 수식과 도형을 찾는다.
    fn floating_equation_order_group(
        &self,
        section_idx: usize,
        target: (usize, usize),
    ) -> Result<Option<Vec<OrderedControl>>, HwpError> {
        let section = &self.document.sections[section_idx];
        let Some(target_common) = section
            .paragraphs
            .get(target.0)
            .and_then(|para| para.controls.get(target.1))
            .and_then(stacked_common)
        else {
            return Ok(None);
        };
        if target_common.treat_as_char {
            return Ok(None);
        }
        let plane = z_order_plane(target_common.text_wrap);
        let same_plane = |common: &crate::model::shape::CommonObjAttr| {
            !common.treat_as_char && z_order_plane(common.text_wrap) == plane
        };
        if !section
            .paragraphs
            .iter()
            .flat_map(|p| &p.controls)
            .any(|c| matches!(c, Control::Equation(eq) if same_plane(&eq.common)))
        {
            return Ok(None);
        }

        let page_count = self
            .pagination
            .get(section_idx)
            .map_or(0, |r| r.pages.len());
        let start = self.pagination[..section_idx.min(self.pagination.len())]
            .iter()
            .map(|result| result.pages.len() as u32)
            .sum::<u32>();
        let hints = self
            .find_pages_for_paragraph(section_idx, target.0)
            .unwrap_or_default();
        let fallback_pages =
            (start..start + page_count as u32).filter(|page| hints.binary_search(page).is_err());
        for page in hints.iter().copied().chain(fallback_pages) {
            let layout: serde_json::Value =
                serde_json::from_str(&self.get_page_control_layout_native(page)?).map_err(
                    |err| HwpError::RenderError(format!("쪽 개체 배치를 읽지 못했습니다: {err}")),
                )?;
            let mut controls = Vec::new();
            for row in layout["controls"].as_array().into_iter().flatten() {
                if row["secIdx"].as_u64() != Some(section_idx as u64)
                    || ["cellIdx", "cellPath", "headerFooter", "noteRef"]
                        .iter()
                        .any(|key| row.get(key).is_some())
                {
                    continue;
                }
                let (Some(para), Some(index)) =
                    (row["paraIdx"].as_u64(), row["controlIdx"].as_u64())
                else {
                    continue;
                };
                let (para, index) = (para as usize, index as usize);
                let Some(control) = section
                    .paragraphs
                    .get(para)
                    .and_then(|p| p.controls.get(index))
                else {
                    continue;
                };
                let (kind, common) = match control {
                    Control::Equation(eq) => (ZOrderControlKind::Equation, &eq.common),
                    other => match stacked_common(other) {
                        Some(common) => (ZOrderControlKind::Shape, common),
                        None => continue,
                    },
                };
                if same_plane(common) {
                    controls.push(OrderedControl {
                        rank: common.z_order,
                        para,
                        index,
                        kind,
                    });
                }
            }
            if controls.iter().any(|entry| entry.address() == target) {
                if !controls
                    .iter()
                    .any(|entry| matches!(entry.kind, ZOrderControlKind::Equation))
                {
                    return Ok(None);
                }
                controls.sort_unstable_by_key(|entry| (entry.rank, entry.address()));
                controls.dedup_by_key(|entry| entry.address());
                return Ok(Some(controls));
            }
        }
        Ok(None)
    }

    fn change_floating_equation_group_order(
        &mut self,
        section_idx: usize,
        target: (usize, usize),
        operation: &str,
        mut controls: Vec<OrderedControl>,
    ) -> Result<String, HwpError> {
        let current = controls
            .iter()
            .position(|entry| entry.address() == target)
            .expect("쪽의 이동 대상 확인됨");
        let last = controls.len() - 1;
        let next = match operation {
            "front" => last,
            "back" => 0,
            "forward" => (current + 1).min(last),
            "backward" => current.saturating_sub(1),
            _ => {
                return Err(HwpError::RenderError(format!(
                    "알 수 없는 operation: {operation}"
                )))
            }
        };
        if next == current {
            return Ok(
                serde_json::json!({"ok":true, "zOrder":controls[current].rank, "moves":[]})
                    .to_string(),
            );
        }

        // 기존 순위에 틈이 있으면 그대로 재사용한다. 동률은 문서 순서로
        // 다시 돌아가지 않도록 같은 쪽·같은 층 안에서만 해소한다.
        let mut ranks: Vec<i32> = controls.iter().map(|entry| entry.rank).collect();
        let moved = controls.remove(current);
        controls.insert(next, moved);
        let step = |i: usize| i32::from(controls[i].address() > controls[i + 1].address());
        let mut upper = i32::MAX;
        for i in (0..last).rev() {
            upper -= step(i);
            ranks[i] = ranks[i].min(upper);
        }
        for i in 1..=last {
            ranks[i] = ranks[i].max(ranks[i - 1] + step(i - 1));
        }
        let mut pairs = Vec::new();
        let mut moves = Vec::new();
        for (entry, rank) in controls.into_iter().zip(ranks.iter().copied()) {
            if rank == entry.rank {
                continue;
            }
            let (Ok(ppi), Ok(ci)) = (u32::try_from(entry.para), u32::try_from(entry.index)) else {
                return Err(HwpError::RenderError(format!(
                    "순위 변경 개체 주소 범위 초과 (ppi={}, ci={})",
                    entry.para, entry.index
                )));
            };
            let mut movement = serde_json::json!({
                "ppi":ppi, "ci":ci, "before":entry.rank, "after":rank,
            });
            if matches!(entry.kind, ZOrderControlKind::Equation) {
                movement["kind"] = "equation".into();
            }
            moves.push(movement);
            pairs.push(ZOrderPair::Object {
                ppi,
                ci,
                z: rank,
                kind: entry.kind,
            });
        }
        self.write_shape_z_order_pairs(section_idx, &pairs)?;
        Ok(serde_json::json!({"ok":true, "zOrder":ranks[next], "moves":moves}).to_string())
    }

    /// 글상자(Shape) z-order 변경 (네이티브).
    /// operation: "front" | "back" | "forward" | "backward"
    pub fn change_shape_z_order_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        operation: &str,
    ) -> Result<String, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;

        let target = (para_idx, control_idx);
        if let Some(controls) = self.floating_equation_order_group(section_idx, target)? {
            return self.change_floating_equation_group_order(
                section_idx,
                target,
                operation,
                controls,
            );
        }

        // 구역 내 모든 Shape·그림의 (z_order, para_idx, ctrl_idx) 수집 — 그림도 도형과 같은
        // z 순서로 겹쳐 그려지므로(plane·z_order·경로) 한 줄에 세운다.
        let mut shape_infos: Vec<(i32, usize, usize)> = Vec::new();
        for (pi, para) in section.paragraphs.iter().enumerate() {
            for (ci, ctrl) in para.controls.iter().enumerate() {
                if let Some(common) = stacked_common(ctrl) {
                    shape_infos.push((common.z_order, pi, ci));
                }
            }
        }

        // (z_order, para_idx, ctrl_idx) 기준 정렬 — 렌더링 순서와 동일
        shape_infos.sort();

        let target_pos = shape_infos
            .iter()
            .position(|&(_, pi, ci)| pi == para_idx && ci == control_idx)
            .ok_or_else(|| HwpError::RenderError("대상 Shape를 찾을 수 없습니다".to_string()))?;
        let current_z = shape_infos[target_pos].0;
        let last_pos = shape_infos.len() - 1;

        // (대상 새 z_order, 이웃 변경 정보 Option<(para_idx, ctrl_idx, 새 z_order)>)
        let changes: Option<(i32, Option<(usize, usize, i32)>)> = match operation {
            "front" => {
                if target_pos == last_pos {
                    None // 이미 맨 앞
                } else {
                    let max_z = shape_infos[last_pos].0;
                    let Some(rank) = max_z.checked_add(1) else {
                        return self.reorder_shapes_at_rank_limit(
                            section_idx,
                            shape_infos,
                            target_pos,
                            last_pos,
                        );
                    };
                    Some((rank, None))
                }
            }
            "back" => {
                if target_pos == 0 {
                    None // 이미 맨 뒤
                } else {
                    let min_z = shape_infos[0].0;
                    let Some(rank) = min_z.checked_sub(1) else {
                        return self.reorder_shapes_at_rank_limit(
                            section_idx,
                            shape_infos,
                            target_pos,
                            0,
                        );
                    };
                    Some((rank, None))
                }
            }
            "forward" => {
                if target_pos >= last_pos {
                    None // 이미 맨 앞
                } else {
                    let neighbor = shape_infos[target_pos + 1];
                    if current_z == neighbor.0 {
                        // 같은 z_order — 대상만 +1하여 이웃 위로 이동
                        let Some(rank) = current_z.checked_add(1) else {
                            return self.reorder_shapes_at_rank_limit(
                                section_idx,
                                shape_infos,
                                target_pos,
                                target_pos + 1,
                            );
                        };
                        Some((rank, None))
                    } else {
                        // 다른 z_order — 이웃과 z_order 교환
                        Some((neighbor.0, Some((neighbor.1, neighbor.2, current_z))))
                    }
                }
            }
            "backward" => {
                if target_pos == 0 {
                    None // 이미 맨 뒤
                } else {
                    let neighbor = shape_infos[target_pos - 1];
                    if current_z == neighbor.0 {
                        // 같은 z_order — 대상만 -1하여 이웃 아래로 이동
                        let Some(rank) = current_z.checked_sub(1) else {
                            return self.reorder_shapes_at_rank_limit(
                                section_idx,
                                shape_infos,
                                target_pos,
                                target_pos - 1,
                            );
                        };
                        Some((rank, None))
                    } else {
                        // 다른 z_order — 이웃과 z_order 교환
                        Some((neighbor.0, Some((neighbor.1, neighbor.2, current_z))))
                    }
                }
            }
            _ => {
                return Err(HwpError::RenderError(format!(
                    "알 수 없는 operation: {}",
                    operation
                )))
            }
        };

        let (new_z, neighbor_change) = match changes {
            Some(c) => c,
            None => {
                return Ok(crate::document_core::helpers::json_ok_with(&format!(
                    "\"zOrder\":{}",
                    current_z
                )))
            }
        };

        // [#5769 후속] 자기기술 변경 레코드 — SetZOrderCommand 가 이대로 소비해 undo/redo
        // 의 절대 대입 쌍으로 쓴다. 교환인 경우 이웃의 이전 값은 new_z 와 같다(둘의 z 를
        // 맞바꾼 것). 기존 소비자는 zOrder 키만 읽으므로 추가 필드는 안전하다.
        let mut moves_json = format!(
            "{{\"ppi\":{},\"ci\":{},\"before\":{},\"after\":{}}}",
            para_idx, control_idx, current_z, new_z
        );
        if let Some((n_pi, n_ci, n_z)) = neighbor_change {
            moves_json.push_str(&format!(
                ",{{\"ppi\":{},\"ci\":{},\"before\":{},\"after\":{}}}",
                n_pi, n_ci, new_z, n_z
            ));
        }

        // z_order 변경: 대상 + 이웃
        {
            let section = &mut self.document.sections[section_idx];
            if let Some(common) =
                stacked_common_mut(&mut section.paragraphs[para_idx].controls[control_idx])
            {
                common.z_order = new_z;
            }
            if let Some((n_pi, n_ci, n_z)) = neighbor_change {
                if let Some(common) =
                    stacked_common_mut(&mut section.paragraphs[n_pi].controls[n_ci])
                {
                    common.z_order = n_z;
                }
            }
        }

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"zOrder\":{},\"moves\":[{}]",
            new_z, moves_json
        )))
    }

    fn reorder_shapes_at_rank_limit(
        &mut self,
        section_idx: usize,
        shapes: Vec<ShapeRank>,
        target: usize,
        destination: usize,
    ) -> Result<String, HwpError> {
        let (previous_rank, paragraph, control) = shapes[target];
        let changes = plan_shape_ranks_at_limit(shapes, target, destination).ok_or_else(|| {
            HwpError::RenderError("도형의 상대 순위를 32비트 범위에 배정할 수 없습니다".to_owned())
        })?;
        let moves: Vec<_> = changes.iter().map(|entry| serde_json::json!({
            "ppi": entry.paragraph, "ci": entry.control, "before": entry.before, "after": entry.after,
        })).collect();
        let pairs: Vec<_> = changes
            .iter()
            .map(|entry| {
                serde_json::json!({
                    "ppi": entry.paragraph, "ci": entry.control, "z": entry.after,
                })
            })
            .collect();
        let rank = changes
            .iter()
            .find(|entry| entry.paragraph == paragraph && entry.control == control)
            .map_or(previous_rank, |entry| entry.after);
        self.apply_shape_z_order_pairs_native(
            section_idx,
            &serde_json::to_string(&pairs).unwrap(),
        )?;
        Ok(serde_json::json!({"ok": true, "zOrder": rank, "moves": moves}).to_string())
    }

    /// [#5769 후속] z 순서 절대 대입 — `SetZOrderCommand` 의 undo/redo 가 쓴다.
    ///
    /// pairs_json: `[{"ppi":N,"ci":N,"z":N},...]`. 부동 수식에는 `"kind":"equation"`을 명시한다.
    /// 상대 연산(front/forward/…)과 달리 값
    /// 자체를 복원하므로 [`Self::change_shape_z_order_native`] 이 남긴 `moves` 를 뒤집어
    /// 넣으면 정확한 역연산이다 — Shape z 대입에는 대입 외 부작용이 없다(#5769 선결 규약).
    /// 적용 후 passthrough 무효화·파생 상태 재구성 후처리는 상대 연산과 동일하다. 하나라도
    /// 검증에 어긋나면 아무것도 적용하지 않고 거절한다 — 부분 적용은 undo 도중의 문서 오염이다.
    pub fn apply_shape_z_order_pairs_native(
        &mut self,
        section_idx: usize,
        pairs_json: &str,
    ) -> Result<String, HwpError> {
        let pairs: Vec<ZOrderPair> = serde_json::from_str(pairs_json)
            .map_err(|e| HwpError::RenderError(format!("pairs JSON 파싱 실패: {}", e)))?;
        if pairs.is_empty() {
            return Ok(crate::document_core::helpers::json_ok_with("\"applied\":0"));
        }

        self.write_shape_z_order_pairs(section_idx, &pairs)?;
        Ok(serde_json::json!({"ok":true, "applied":pairs.len()}).to_string())
    }

    fn write_shape_z_order_pairs(
        &mut self,
        section_idx: usize,
        pairs: &[ZOrderPair],
    ) -> Result<(), HwpError> {
        let section = self.document.sections.get_mut(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        for &ZOrderPair::Object { ppi, ci, kind, .. } in pairs {
            let control = section
                .paragraphs
                .get(ppi as usize)
                .and_then(|para| para.controls.get(ci as usize));
            if !control.is_some_and(|control| kind.matches(control)) {
                return Err(HwpError::RenderError(format!(
                    "지목 (ppi={}, ci={})의 Shape 또는 부동 수식 종류가 기록과 다릅니다",
                    ppi, ci
                )));
            }
        }

        for &ZOrderPair::Object { ppi, ci, z, .. } in pairs {
            let control = &mut section.paragraphs[ppi as usize].controls[ci as usize];
            let common = match control {
                Control::Equation(equation) => &mut equation.common,
                other => stacked_common_mut(other).expect("개체 주소와 종류를 먼저 검증함"),
            };
            common.z_order = z;
        }

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok(())
    }
    /// 그룹 자식 개체들을 비례 스케일 (크기/위치/도형좌표 포함)
    fn scale_group_children(children: &mut [crate::model::shape::ShapeObject], sx: f64, sy: f64) {
        use crate::model::shape::ShapeObject as SO;
        fn sp(v: i32, s: f64) -> i32 {
            (v as f64 * s).round() as i32
        }

        for child in children.iter_mut() {
            // CommonObjAttr 스케일
            let c = child.common_mut();
            c.horizontal_offset = (c.horizontal_offset as f64 * sx) as u32;
            c.vertical_offset = (c.vertical_offset as f64 * sy) as u32;
            c.width = ((c.width as f64 * sx).round().max(1.0)) as u32;
            c.height = ((c.height as f64 * sy).round().max(1.0)) as u32;
            let new_horz = c.horizontal_offset;
            let new_vert = c.vertical_offset;
            let new_cw = c.width;
            let new_ch = c.height;

            // 도형별 좌표 스케일
            match child {
                SO::Line(ref mut s) => {
                    s.start.x = sp(s.start.x, sx);
                    s.start.y = sp(s.start.y, sy);
                    s.end.x = sp(s.end.x, sx);
                    s.end.y = sp(s.end.y, sy);
                }
                SO::Rectangle(ref mut s) => {
                    let w = new_cw as i32;
                    let h = new_ch as i32;
                    s.x_coords = [0, w, w, 0];
                    s.y_coords = [0, 0, h, h];
                }
                SO::Ellipse(ref mut s) => {
                    s.center.x = sp(s.center.x, sx);
                    s.center.y = sp(s.center.y, sy);
                    s.axis1.x = sp(s.axis1.x, sx);
                    s.axis1.y = sp(s.axis1.y, sy);
                    s.axis2.x = sp(s.axis2.x, sx);
                    s.axis2.y = sp(s.axis2.y, sy);
                    s.start1.x = sp(s.start1.x, sx);
                    s.start1.y = sp(s.start1.y, sy);
                    s.end1.x = sp(s.end1.x, sx);
                    s.end1.y = sp(s.end1.y, sy);
                    s.start2.x = sp(s.start2.x, sx);
                    s.start2.y = sp(s.start2.y, sy);
                    s.end2.x = sp(s.end2.x, sx);
                    s.end2.y = sp(s.end2.y, sy);
                }
                SO::Arc(ref mut s) => {
                    s.center.x = sp(s.center.x, sx);
                    s.center.y = sp(s.center.y, sy);
                    s.axis1.x = sp(s.axis1.x, sx);
                    s.axis1.y = sp(s.axis1.y, sy);
                    s.axis2.x = sp(s.axis2.x, sx);
                    s.axis2.y = sp(s.axis2.y, sy);
                }
                SO::Polygon(ref mut s) => {
                    for p in &mut s.points {
                        p.x = sp(p.x, sx);
                        p.y = sp(p.y, sy);
                    }
                }
                SO::Curve(ref mut s) => {
                    for p in &mut s.points {
                        p.x = sp(p.x, sx);
                        p.y = sp(p.y, sy);
                    }
                }
                SO::Group(ref mut g) => {
                    g.shape_attr.current_width = new_cw;
                    g.shape_attr.original_width = new_cw;
                    g.shape_attr.current_height = new_ch;
                    g.shape_attr.original_height = new_ch;
                    Self::scale_group_children(&mut g.children, sx, sy);
                }
                SO::Picture(_) => {} // 그림은 크기만 변경
                SO::Chart(_) => {}   // 차트: 크기만 변경, 내부 좌표 스케일 없음 (Task #195 단계 2)
                SO::Ole(_) => {}     // OLE: 크기만 변경
            }

            // shape_attr 동기화
            let sa = match child {
                SO::Line(s) => &mut s.drawing.shape_attr,
                SO::Rectangle(s) => &mut s.drawing.shape_attr,
                SO::Ellipse(s) => &mut s.drawing.shape_attr,
                SO::Arc(s) => &mut s.drawing.shape_attr,
                SO::Polygon(s) => &mut s.drawing.shape_attr,
                SO::Curve(s) => &mut s.drawing.shape_attr,
                SO::Group(g) => &mut g.shape_attr,
                SO::Picture(p) => &mut p.shape_attr,
                SO::Chart(c) => &mut c.drawing.shape_attr,
                SO::Ole(o) => &mut o.drawing.shape_attr,
            };
            sa.offset_x = new_horz as i32;
            sa.offset_y = new_vert as i32;
            sa.current_width = new_cw;
            sa.original_width = new_cw;
            sa.current_height = new_ch;
            sa.original_height = new_ch;
            sa.render_tx = new_horz as f64;
            sa.render_ty = new_vert as f64;
            sa.raw_rendering = Vec::new();
        }
    }
    /// 구역 내 모든 Shape의 z_order 최대값을 반환 (새 Shape 생성 시 사용)
    fn max_shape_z_order_in_section(&self, section_idx: usize) -> i32 {
        self.document
            .sections
            .get(section_idx)
            .map(|section| {
                section
                    .paragraphs
                    .iter()
                    .flat_map(|p| p.controls.iter())
                    .filter_map(|ctrl| {
                        if let Control::Shape(shape) = ctrl {
                            Some(shape.z_order())
                        } else {
                            None
                        }
                    })
                    .max()
                    .unwrap_or(-1)
            })
            .unwrap_or(-1)
    }

    /// 개체가 실제로 그려진 쪽 번호와 개체 틀의 왼쪽 위 꼭짓점 (쪽 절대 좌표, HWPUNIT).
    /// 회전·대칭된 도형은 현재 크기 상자를 틀 중심에 그리므로 노드 중심에서 틀 크기의 반을 뺀다.
    fn rendered_object_origin_hu(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
        common: &crate::model::shape::CommonObjAttr,
    ) -> Option<(u32, (i32, i32))> {
        use crate::renderer::render_tree::{doc_path_for_node, RenderNode, RenderNodeType};

        fn find(node: &RenderNode, key: [usize; 3]) -> Option<&RenderNode> {
            if node.node_type.is_page_area()
                || node.header_footer_source.is_some()
                || node.cell_frame_paint
            {
                return None;
            }
            let referenced_in_body = |source: &crate::renderer::render_tree::ObjectControlRef| {
                [
                    source.section_index,
                    source.para_index,
                    source.control_index,
                ] == key
            };
            let owns_target = match &node.node_type {
                RenderNodeType::Placeholder(placeholder) => {
                    placeholder.cell_context.is_none()
                        && placeholder.control_ref.as_ref().is_some_and(|source| {
                            source.kind == "picture" && referenced_in_body(source)
                        })
                }
                RenderNodeType::Rectangle(_)
                | RenderNodeType::Ellipse(_)
                | RenderNodeType::Path(_)
                | RenderNodeType::Line(_)
                | RenderNodeType::Image(_)
                | RenderNodeType::Group(_) => doc_path_for_node(node)
                    .is_some_and(|path| path.as_slice() == key.map(|i| i as u32)),
                _ => false,
            };
            if owns_target {
                return Some(node);
            }
            // 본문 주소는 표 셀·글상자·묶음 자식의 로컬 주소와 겹칠 수 있다.
            if matches!(
                node.node_type,
                RenderNodeType::Table(_)
                    | RenderNodeType::Group(_)
                    | RenderNodeType::TextBox
                    | RenderNodeType::FootnoteArea
            ) {
                return None;
            }
            node.children.iter().find_map(|child| find(child, key))
        }

        let pages = self.find_pages_for_paragraph(section_idx, para_idx).ok()?;
        let key = [section_idx, para_idx, control_idx];
        let mut placement = None;
        for page in pages {
            let Some(bbox) = self
                .with_page_tree_cached(page, |tree| Ok(find(&tree.root, key).map(|node| node.bbox)))
                .ok()?
            else {
                continue;
            };
            // 명령에는 쪽 번호가 없으므로 여러 쪽에 배치된 주소를 특정할 수 없다.
            if placement.is_some() {
                return None;
            }
            let cx = bbox.x + bbox.width / 2.0;
            let cy = bbox.y + bbox.height / 2.0;
            let origin = (
                crate::renderer::px_to_hwpunit(cx, self.dpi) - common.width as i32 / 2,
                crate::renderer::px_to_hwpunit(cy, self.dpi) - common.height as i32 / 2,
            );
            placement = Some((page, origin));
        }
        placement
    }

    /// 렌더링 행렬을 그룹 깊이에 맞는 원본 바이트(이동 + 그룹 단계별 (크기, 회전) 쌍)와
    /// 합성값으로 함께 기록한다. 바깥 단계 쌍은 단위행렬이고 마지막 쌍이 개체 자신의 것이다.
    /// 파서와 같은 합성(이동 × 회전 × 크기)이라 HWP/HWPX 저장 후 다시 열어도 같은 행렬이 된다.
    fn store_group_rendering(
        sa: &mut crate::model::shape::ShapeComponentAttr,
        (tx, ty): (f64, f64),
        sca: [f64; 6],
        rot: [f64; 6],
    ) {
        const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let trans = [1.0, 0.0, tx, 0.0, 1.0, ty];
        let mut raw = Vec::with_capacity(2 + 48 + (sa.group_level as usize + 1) * 96);
        raw.extend_from_slice(&(sa.group_level + 1).to_le_bytes());
        let pairs = std::iter::repeat((IDENTITY, IDENTITY))
            .take(sa.group_level as usize)
            .chain(std::iter::once((sca, rot)));
        for m in std::iter::once(trans).chain(pairs.flat_map(|(s, r)| [s, r])) {
            for v in m {
                raw.extend_from_slice(&v.to_le_bytes());
            }
        }
        sa.raw_rendering = raw;
        // 회전·크기 행렬은 이동 성분이 없으므로 합성 = [rot × sca | (tx, ty)]
        sa.render_sx = rot[0] * sca[0] + rot[1] * sca[3];
        sa.render_b = rot[0] * sca[1] + rot[1] * sca[4];
        sa.render_c = rot[3] * sca[0] + rot[4] * sca[3];
        sa.render_sy = rot[3] * sca[1] + rot[4] * sca[4];
        sa.render_tx = tx;
        sa.render_ty = ty;
    }

    /// 최상위 개체를 묶음 로컬 상자 (x, y)로 옮긴다. 최상위에서는 틀 중심에 현재 크기로
    /// 대칭 후 회전해 그리므로, 같은 모습이 되도록 원래 크기 → 현재 크기 배율, 대칭,
    /// 회전을 렌더링 행렬에 합성한다. 묶음을 묶으면 손자 행렬(최상위 묶음 좌표계)도 함께 민다.
    fn place_group_child(child: &mut ShapeObject, x: i32, y: i32) {
        if let ShapeObject::Group(g) = child {
            fn shift_rendering(sa: &mut crate::model::shape::ShapeComponentAttr, x: f64, y: f64) {
                sa.group_level += 1;
                let lin = [
                    sa.render_sx,
                    sa.render_b,
                    0.0,
                    sa.render_c,
                    sa.render_sy,
                    0.0,
                ];
                let t = (sa.render_tx + x, sa.render_ty + y);
                DocumentCore::store_group_rendering(sa, t, lin, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
            }
            fn shift(group: &mut crate::model::shape::GroupShape, x: f64, y: f64) {
                preserved_child::nest(group, |sa| shift_rendering(sa, x, y));
                for c in &mut group.children {
                    shift_rendering(c.shape_attr_mut(), x, y);
                    if let ShapeObject::Group(g) = c {
                        shift(g, x, y);
                    }
                }
            }
            shift(g, x as f64, y as f64);
        }
        let placement = group_geometry::placement(child, x as f64, y as f64);
        let sa = child.shape_attr_mut();
        sa.offset_x = x;
        sa.offset_y = y;
        sa.group_level = 1;
        sa.is_two_ctrl_id = false; // 그룹 자식은 ctrl_id 1번만
        Self::store_group_rendering(
            sa,
            placement.translation,
            placement.scale,
            placement.rotation,
        );
    }

    // ─── 개체 묶기/풀기 API ──────────────────────────────
    /// 선택된 개체들을 GroupShape로 묶는다.
    /// targets: [(para_idx, control_idx), ...] — 같은 구역과 쪽의 Shape 또는 Picture
    /// 반환: JSON `{"ok":true, "paraIdx":N, "controlIdx":N}`
    pub fn group_shapes_native(
        &mut self,
        section_idx: usize,
        targets: &[(usize, usize)],
    ) -> Result<String, HwpError> {
        use crate::model::control::Control;
        use crate::model::shape::*;

        if targets.len() < 2 {
            return Err(HwpError::RenderError(
                "묶기 위해서는 2개 이상의 개체가 필요합니다".to_string(),
            ));
        }
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }

        // 같은 인덱스를 두 번 지우면 첫 삭제 뒤에 밀린 이웃 개체까지 지운다.
        let mut sorted_targets = targets.to_vec();
        sorted_targets.sort_unstable_by(|a, b| b.cmp(a));
        if sorted_targets.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(HwpError::RenderError(
                "묶기 대상에 중복 개체가 있습니다".to_string(),
            ));
        }

        // 1) 대상 개체들을 ShapeObject로 수집 (인덱스 유효성 검사 포함)
        let section = &self.document.sections[section_idx];
        let mut items: Vec<(usize, usize, ShapeObject)> = Vec::new();
        for &(pi, ci) in targets {
            if pi >= section.paragraphs.len() {
                return Err(HwpError::RenderError(format!(
                    "문단 인덱스 {} 범위 초과",
                    pi
                )));
            }
            if ci >= section.paragraphs[pi].controls.len() {
                return Err(HwpError::RenderError(format!(
                    "컨트롤 인덱스 {} 범위 초과 (문단 {})",
                    ci, pi
                )));
            }
            let shape_obj = match &section.paragraphs[pi].controls[ci] {
                Control::Shape(s) => (**s).clone(),
                Control::Picture(p) => ShapeObject::Picture(p.clone()),
                _ => {
                    return Err(HwpError::RenderError(format!(
                        "컨트롤 ({},{})은 Shape/Picture가 아닙니다",
                        pi, ci
                    )))
                }
            };
            items.push((pi, ci, shape_obj));
        }
        // 묶음 안 자식 순서가 곧 그리기 순서다. 선택 순서가 아니라 원래 z-order(같으면
        // 문서 순서)로 정렬해야 겹친 개체의 앞뒤가 묶은 뒤에도 그대로다.
        items.sort_by_key(|(pi, ci, s)| (s.common().z_order, *pi, *ci));

        // 첫 번째 삽입 위치 (원래 개체 중 가장 앞에 있는 것). 묶음은 이 문단에 놓이므로
        // 위치 기준·배치 속성도 이 개체의 것을 물려받는다(문단 기준이면 기준 문단이 같다).
        let insert_target = *targets.iter().min().unwrap();
        let anchor = items
            .iter()
            .position(|(pi, ci, _)| (*pi, *ci) == insert_target)
            .unwrap();
        let fc = items[anchor].2.common().clone();

        // 쪽 절대 좌표는 모든 대상이 같은 쪽에 있을 때만 함께 사용할 수 있다.
        // 배치를 확인할 수 없는 대상도 문서를 수정하기 전에 거절한다.
        let mut on_page = None;
        let mut origins = Vec::with_capacity(items.len());
        for (pi, ci, shape) in &items {
            let (page, origin) = self
                .rendered_object_origin_hu(section_idx, *pi, *ci, shape.common())
                .ok_or_else(|| {
                    HwpError::RenderError(format!(
                        "개체 ({pi},{ci})가 배치된 쪽을 확인할 수 없습니다"
                    ))
                })?;
            if on_page.is_some_and(|first| first != page) {
                return Err(HwpError::RenderError(
                    "같은 쪽에 놓인 개체만 묶을 수 있습니다".to_string(),
                ));
            }
            on_page = Some(page);
            origins.push(origin);
        }
        let mut group_min_x = i32::MAX;
        let mut group_min_y = i32::MAX;
        let mut group_max_x = i32::MIN;
        let mut group_max_y = i32::MIN;
        for ((_, _, s), &(x, y)) in items.iter().zip(&origins) {
            // 저장 행렬과 같은 변환을 사용한다. 회전 전 프레임만 합치면 자식이
            // 부모 경계를 벗어나 한컴에서 그룹 전체가 다시 축소된다.
            let (left, top, right, bottom) =
                group_geometry::placement(s, x as f64, y as f64).bounds();
            group_min_x = group_min_x.min(left.floor() as i32);
            group_min_y = group_min_y.min(top.floor() as i32);
            group_max_x = group_max_x.max(right.ceil() as i32);
            group_max_y = group_max_y.max(bottom.ceil() as i32);
        }
        let group_w = (group_max_x - group_min_x).max(1) as u32;
        let group_h = (group_max_y - group_min_y).max(1) as u32;

        // 묶음 상자를 기준 개체와 같은 기준·정렬에 놓는 오프셋. 같은 기준이면 그려진 자리
        // 차이가 곧 오프셋 차이고, 가운데/오른쪽 정렬은 폭 차이만큼 더 보정한다.
        let (anchor_x, anchor_y) = origins[anchor];
        let (anchor_w, anchor_h) = (fc.width as i32, fc.height as i32);
        let (dx, dy) = (group_min_x - anchor_x, group_min_y - anchor_y);
        let (dw, dh) = (group_w as i32 - anchor_w, group_h as i32 - anchor_h);
        let h_off = fc.horizontal_offset as i32;
        let v_off = fc.vertical_offset as i32;
        let group_h_off = match fc.horz_align {
            HorzAlign::Left | HorzAlign::Inside => h_off + dx,
            HorzAlign::Center => h_off + dx + dw / 2,
            HorzAlign::Right | HorzAlign::Outside => h_off - dx - dw,
        };
        let group_v_off = match fc.vert_align {
            VertAlign::Top | VertAlign::Inside => v_off + dy,
            VertAlign::Center => v_off + dy + dh / 2,
            VertAlign::Bottom | VertAlign::Outside => v_off - dy - dh,
        };

        // 2) 자식을 그룹 로컬 좌표로 옮기되, 그려지던 모습(크기·회전·대칭)은 렌더링 행렬로 보존
        let new_z_order = items
            .iter()
            .map(|(_, _, s)| s.common().z_order)
            .max()
            .unwrap();
        let mut children: Vec<ShapeObject> = Vec::with_capacity(items.len());
        for ((_, _, mut child), &(x, y)) in items.into_iter().zip(&origins) {
            let new_horz = x - group_min_x;
            let new_vert = y - group_min_y;
            child.common_mut().horizontal_offset = new_horz as u32;
            child.common_mut().vertical_offset = new_vert as u32;
            Self::place_group_child(&mut child, new_horz, new_vert);
            children.push(child);
        }

        // 3) GroupShape 조립
        let group = GroupShape {
            common: CommonObjAttr {
                ctrl_id: 0x24636f6e, // '$con' — 그룹 컨테이너
                attr: fc.attr,
                vertical_offset: group_v_off as u32,
                horizontal_offset: group_h_off as u32,
                width: group_w,
                height: group_h,
                z_order: new_z_order,
                margin: fc.margin.clone(),
                treat_as_char: fc.treat_as_char,
                vert_rel_to: fc.vert_rel_to,
                vert_align: fc.vert_align,
                horz_rel_to: fc.horz_rel_to,
                horz_align: fc.horz_align,
                text_wrap: fc.text_wrap,
                description: "묶음 개체입니다.".to_string(),
                ..Default::default()
            },
            shape_attr: ShapeComponentAttr {
                ctrl_id: 0x24636f6e, // '$con'
                is_two_ctrl_id: true,
                original_width: group_w,
                original_height: group_h,
                current_width: group_w,
                current_height: group_h,
                local_file_version: 1,
                flip: 0x00080000,
                rotation_center: crate::model::Point {
                    x: (group_w / 2) as i32,
                    y: (group_h / 2) as i32,
                },
                ..Default::default()
            },
            children,
            caption: None,
            preserved_children: Vec::new(),
        };

        let group_obj = ShapeObject::Group(group);

        // 글자처럼 취급하던 개체가 빠지거나 묶음으로 바뀐 문단은 줄 높이가 달라진다.
        // 뒤 문단부터 다시 구성해야 앞 문단이 옮길 저장 흐름의 끝을 그대로 쓴다.
        let mut inline_flow: Vec<(usize, Option<i32>)> = Vec::new();
        for &(pi, ci) in &sorted_targets {
            let para = &self.document.sections[section_idx].paragraphs[pi];
            let inline = match &para.controls[ci] {
                Control::Shape(shape) => shape.common().treat_as_char,
                Control::Picture(picture) => picture.common.treat_as_char,
                _ => false,
            };
            if inline && inline_flow.last().is_none_or(|&(last, _)| last != pi) {
                inline_flow.push((pi, crate::renderer::composer::paragraph_flow_end(para)));
            }
        }

        // 첫 대상의 8유닛 슬롯은 그룹이 그대로 사용한다. 다른 대상만 뒤에서
        // 제거하면 앵커 좌표와 남은 컨트롤 인덱스가 그 자리를 유지한다.
        for &(pi, ci) in &sorted_targets {
            if (pi, ci) == insert_target {
                continue;
            }
            self.document.sections[section_idx].paragraphs[pi].remove_control(ci);
            Self::remap_active_field_root_control(
                &mut self.active_field,
                section_idx,
                pi,
                |index| match index.cmp(&ci) {
                    std::cmp::Ordering::Less => Some(index),
                    std::cmp::Ordering::Equal => None,
                    std::cmp::Ordering::Greater => Some(index - 1),
                },
            );
        }

        let (insert_pi, insert_ci) = insert_target;
        let para = &mut self.document.sections[section_idx].paragraphs[insert_pi];
        para.controls[insert_ci] = Control::Shape(Box::new(group_obj));
        if let Some(record) = para.ctrl_data_records.get_mut(insert_ci) {
            *record = None;
        }
        para.invalidate_layout_inputs();
        Self::remap_active_field_root_control(
            &mut self.active_field,
            section_idx,
            insert_pi,
            |index| (index != insert_ci).then_some(index),
        );
        for (pi, stored_end_before) in inline_flow {
            self.reflow_body_inline_object_change(section_idx, pi, stored_end_before);
        }

        // 7) 리플로우 + 페이지네이션
        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::PictureInserted {
            section: section_idx,
            para: insert_pi,
        });
        Ok(crate::document_core::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"controlIdx\":{}",
            insert_pi, insert_ci
        )))
    }
    /// GroupShape를 풀어 자식 개체들을 개별 Shape/Picture로 복원한다.
    /// 스펙: 한 단계만 풀기 (중첩 그룹은 유지), 자식 cnt 1 감소
    pub fn ungroup_shape_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        use crate::model::control::Control;
        use crate::model::shape::*;

        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        let section = &mut self.document.sections[section_idx];
        if para_idx >= section.paragraphs.len() {
            return Err(HwpError::RenderError(format!(
                "문단 인덱스 {} 범위 초과",
                para_idx
            )));
        }
        let para = &mut section.paragraphs[para_idx];
        if control_idx >= para.controls.len() {
            return Err(HwpError::RenderError(format!(
                "컨트롤 인덱스 {} 범위 초과",
                control_idx
            )));
        }

        // GroupShape 추출
        match &para.controls[control_idx] {
            Control::Shape(s) => match s.as_ref() {
                // 글맵시처럼 원문으로만 보관한 자식은 단독 개체로 옮길 수 없다. 풀면 사라지므로
                // 문서를 고치기 전에 거절한다.
                ShapeObject::Group(g) if g.has_preserved_children() => {
                    return Err(HwpError::RenderError(
                        "글맵시처럼 아직 편집할 수 없는 개체가 든 묶음은 풀 수 없습니다"
                            .to_string(),
                    ))
                }
                ShapeObject::Group(_) => {}
                _ => {
                    return Err(HwpError::RenderError(
                        "지정된 컨트롤이 GroupShape이 아닙니다".to_string(),
                    ))
                }
            },
            _ => {
                return Err(HwpError::RenderError(
                    "지정된 컨트롤이 Shape이 아닙니다".to_string(),
                ))
            }
        };
        let stored_end_before = crate::renderer::composer::paragraph_flow_end(para);
        // GroupShape를 꺼냄
        let group_ctrl = para.controls.remove(control_idx);
        if control_idx < para.ctrl_data_records.len() {
            para.ctrl_data_records.remove(control_idx);
        }
        if para.char_count >= 8 {
            para.char_count -= 8;
        }

        let group_shape = match group_ctrl {
            Control::Shape(s) => match *s {
                ShapeObject::Group(g) => g,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };

        // 묶음 상자 (기준·정렬 좌표계의 오프셋과 크기)
        let gc = &group_shape.common;
        let inline = gc.treat_as_char;
        let group_x = gc.horizontal_offset as i32;
        let group_y = gc.vertical_offset as i32;
        let (group_w, group_h) = (gc.width as f64, gc.height as f64);

        // 자식들을 개별 컨트롤로 복원
        let mut insert_idx = control_idx;
        for mut child in group_shape.children {
            // 자식이 그려진 자리의 권위는 렌더링 행렬(최상위 묶음 좌표계)이다. offset_x/y 와
            // 크기 필드는 저장 경로에 따라 행렬과 어긋날 수 있어(회전 행렬 보정 등) 쓰지 않는다.
            // 행렬이 원래 상자를 옮긴 실제 크기·중심으로 최상위 틀을 만든다. 최상위 도형은 틀
            // 중심에 현재 크기로 회전·대칭해 그리므로 같은 모습이 된다.
            {
                let frame = (child.common().width as f64, child.common().height as f64);
                let sa = child.shape_attr_mut();
                let positive = |v: u32, fallback: f64| if v > 0 { v as f64 } else { fallback };
                let ow = positive(sa.original_width, positive(sa.current_width, frame.0));
                let oh = positive(sa.original_height, positive(sa.current_height, frame.1));
                let w = (ow * sa.render_sx.hypot(sa.render_c)).round().max(1.0);
                let h = (oh * sa.render_b.hypot(sa.render_sy)).round().max(1.0);
                let cx = sa.render_sx * ow / 2.0 + sa.render_b * oh / 2.0 + sa.render_tx;
                let cy = sa.render_c * ow / 2.0 + sa.render_sy * oh / 2.0 + sa.render_ty;
                let (lx, ly) = ((cx - w / 2.0).round(), (cy - h / 2.0).round());
                if sa.group_level > 0 {
                    sa.group_level -= 1;
                }
                sa.offset_x = 0;
                sa.offset_y = 0;
                sa.current_width = w as u32;
                sa.current_height = h as u32;
                sa.original_width = ow as u32;
                sa.original_height = oh as u32;
                sa.is_two_ctrl_id = true;
                // 최상위 개체의 회전·크기는 rotation_angle·current/original 로 표현한다.
                // 행렬을 비워야 저장 시 그 값들로 다시 만든다.
                sa.raw_rendering = Vec::new();
                sa.render_tx = 0.0;
                sa.render_ty = 0.0;
                sa.render_sx = 1.0;
                sa.render_sy = 1.0;
                sa.render_b = 0.0;
                sa.render_c = 0.0;

                // 묶음과 같은 기준·정렬에서 묶음 상자 안 (lx, ly) 에 오도록 오프셋을 정한다.
                // 가운데/오른쪽 정렬은 자식과 묶음의 크기 차이만큼 보정해야 같은 자리다.
                let c = child.common_mut();
                let (lx, ly, w, h) = (lx as i32, ly as i32, w, h);
                c.horizontal_offset = match gc.horz_align {
                    HorzAlign::Left | HorzAlign::Inside => group_x + lx,
                    HorzAlign::Center => group_x + lx + ((w - group_w) / 2.0).round() as i32,
                    HorzAlign::Right | HorzAlign::Outside => {
                        group_x - lx + (group_w - w).round() as i32
                    }
                } as u32;
                c.vertical_offset = match gc.vert_align {
                    VertAlign::Top | VertAlign::Inside => group_y + ly,
                    VertAlign::Center => group_y + ly + ((h - group_h) / 2.0).round() as i32,
                    VertAlign::Bottom | VertAlign::Outside => {
                        group_y - ly + (group_h - h).round() as i32
                    }
                } as u32;
                c.width = w as u32;
                c.height = h as u32;
                c.vert_rel_to = gc.vert_rel_to;
                c.vert_align = gc.vert_align;
                c.horz_rel_to = gc.horz_rel_to;
                c.horz_align = gc.horz_align;
                c.text_wrap = gc.text_wrap;
                c.attr = gc.attr;
                c.treat_as_char = gc.treat_as_char;
            }
            group_geometry::refresh_top_level_frame(&mut child);

            // 문단에 삽입
            // [#3214] controls 기준 인덱스를 ctrl_data_records 에 그대로 쓰기 전에 정렬한다.
            para.align_ctrl_data_records();
            para.controls
                .insert(insert_idx, Control::Shape(Box::new(child)));
            para.ctrl_data_records.insert(insert_idx, None);
            para.char_count += 8;
            para.control_mask |= 0x00000800;
            para.has_para_text = true;
            insert_idx += 1;
        }

        // char_offsets: 그룹 1개 → 자식 N개, net 변화 = (N-1) * 8
        //
        // [Issue #2912] group_shapes_native 의 반대 방향 연산이다. #2905/#2910 에서 확립한
        // 규약(create_shape_control_native/insert_equation_native 와 동일)대로, 언그룹
        // 지점(find_control_text_positions 기준) *이전* char_offsets 는 그대로 두고, 그
        // 지점 이후 항목에만 net_delta 를 적용해야 한다. 기존 코드는 이 계산 없이
        // para.char_offsets 전체에 무조건 += 했기 때문에, 언그룹 대상보다 앞서 문단에
        // 남아있는 텍스트/컨트롤의 char_offsets 까지 밀려 텍스트-컨트롤 오프셋 매핑이
        // 깨졌다.
        let children_count = insert_idx - control_idx;
        if children_count > 1 && !para.char_offsets.is_empty() {
            let net_delta = ((children_count - 1) * 8) as u32;
            let text_positions = crate::document_core::helpers::find_control_text_positions(para);
            let text_len = para.text.chars().count();
            let safe_offset = text_positions.get(control_idx).copied().unwrap_or(text_len);
            let shift_from = safe_offset.min(para.char_offsets.len());
            for co in para.char_offsets[shift_from..].iter_mut() {
                *co += net_delta;
            }
        }

        // 묶음 하나가 자식 N개가 되면 뒤 컨트롤 번호가 N-1 만큼 밀린다. 누름틀 범위가 옛
        // 번호에 남으면 자식 도형을 가리켜, 누름틀이 조회와 저장에서 사라진다.
        let remap = |idx: usize| {
            if idx > control_idx {
                idx + children_count - 1
            } else {
                idx
            }
        };
        for range in &mut para.field_ranges {
            range.control_idx = remap(range.control_idx);
        }
        Self::remap_active_field_root_control(
            &mut self.active_field,
            section_idx,
            para_idx,
            |index| Some(remap(index)),
        );
        // 글자처럼 취급하던 묶음을 풀면 자식들이 줄에 놓이므로 줄 나눔과 높이를 다시 구성한다.
        if inline {
            self.reflow_body_inline_object_change(section_idx, para_idx, stored_end_before);
        }

        // 리플로우 + 페이지네이션
        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::PictureDeleted {
            section: section_idx,
            para: para_idx,
            ctrl: control_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    // ─── 수식 속성 API ──────────────────────────────────
    pub(crate) fn footnote_shape_number_format_code(
        format: crate::model::footnote::NumberFormat,
    ) -> u8 {
        crate::model::footnote::FootnoteShape::number_format_attr_code(format) as u8
    }
    fn footnote_shape_number_format_from_str(
        value: &str,
        fallback: crate::model::footnote::NumberFormat,
    ) -> crate::model::footnote::NumberFormat {
        crate::model::footnote::FootnoteShape::number_format_from_name(value, fallback)
    }
    pub(crate) fn footnote_shape_number_format_name(
        format: crate::model::footnote::NumberFormat,
    ) -> &'static str {
        use crate::model::footnote::NumberFormat;
        match format {
            NumberFormat::Digit => "digit",
            NumberFormat::CircledDigit => "circledDigit",
            NumberFormat::UpperRoman => "upperRoman",
            NumberFormat::LowerRoman => "lowerRoman",
            NumberFormat::UpperAlpha => "upperAlpha",
            NumberFormat::LowerAlpha => "lowerAlpha",
            NumberFormat::CircledUpperAlpha => "circledUpperAlpha",
            NumberFormat::CircledLowerAlpha => "circledLowerAlpha",
            NumberFormat::HangulSyllable => "hangulSyllable",
            NumberFormat::CircledHangulSyllable => "circledHangulSyllable",
            NumberFormat::HangulJamo => "hangulJamo",
            NumberFormat::CircledHangulJamo => "circledHangulJamo",
            NumberFormat::HangulDigit => "hangulDigit",
            NumberFormat::HanjaDigit => "hanjaDigit",
            NumberFormat::CircledHanjaDigit => "circledHanjaDigit",
            NumberFormat::HanjaGapEul => "hanjaGapEul",
            NumberFormat::HanjaGapEulHanja => "hanjaGapEulHanja",
            NumberFormat::FourSymbol => "fourSymbol",
            NumberFormat::UserChar => "userChar",
        }
    }
    fn encode_footnote_shape_attr(shape: &crate::model::footnote::FootnoteShape) -> u32 {
        shape.encode_attr()
    }
    fn sync_endnote_control_with_shape(
        endnote: &mut crate::model::footnote::Endnote,
        number_format_code: u8,
        prefix_char: char,
        suffix_char: char,
        user_symbol: char,
    ) {
        use crate::model::control::{AutoNumberType, Control};

        endnote.before_decoration_letter = if prefix_char == '\0' {
            0
        } else {
            prefix_char as u16
        };
        endnote.after_decoration_letter = if suffix_char == '\0' {
            0
        } else {
            suffix_char as u16
        };
        endnote.number_shape = number_format_code as u32;

        for para in &mut endnote.paragraphs {
            for ctrl in &mut para.controls {
                if let Control::AutoNumber(auto_num) = ctrl {
                    if auto_num.number_type == AutoNumberType::Endnote {
                        auto_num.format = number_format_code;
                        auto_num.prefix_char = prefix_char;
                        auto_num.suffix_char = suffix_char;
                        auto_num.user_symbol = user_symbol;
                        auto_num.number = endnote.number;
                        auto_num.assigned_number = endnote.number;
                    }
                }
            }
        }
    }
    /// 문단들의 미주 번호 모양·장식 문자를 구역의 미주 모양과 맞춘다.
    /// 번호는 `refresh_endnote_numbers`가 매긴다.
    pub(crate) fn sync_paragraph_endnotes_with_shape(
        paragraphs: &mut [crate::model::paragraph::Paragraph],
        number_format_code: u8,
        prefix_char: char,
        suffix_char: char,
        user_symbol: char,
    ) {
        for para in paragraphs {
            for ctrl in &mut para.controls {
                match ctrl {
                    Control::Endnote(endnote) => {
                        Self::sync_endnote_control_with_shape(
                            endnote,
                            number_format_code,
                            prefix_char,
                            suffix_char,
                            user_symbol,
                        );
                    }
                    Control::Table(table) => {
                        for cell in &mut table.cells {
                            Self::sync_paragraph_endnotes_with_shape(
                                &mut cell.paragraphs,
                                number_format_code,
                                prefix_char,
                                suffix_char,
                                user_symbol,
                            );
                        }
                    }
                    Control::Shape(shape) => {
                        if let Some(text_box) =
                            shape.drawing_mut().and_then(|d| d.text_box.as_mut())
                        {
                            Self::sync_paragraph_endnotes_with_shape(
                                &mut text_box.paragraphs,
                                number_format_code,
                                prefix_char,
                                suffix_char,
                                user_symbol,
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    /// 문단들의 미주에 문서 순서대로 `counter` 다음 번호를 매긴다. 미주 번호의 "새 번호로
    /// 시작"은 다음 미주 번호를 그 값으로 정한다. 번호가 바뀐 미주가 있으면 true.
    fn number_paragraph_endnotes(paragraphs: &mut [Paragraph], counter: &mut u16) -> bool {
        use crate::model::control::AutoNumberType;

        let mut changed = false;
        for para in paragraphs {
            for ctrl in &mut para.controls {
                match ctrl {
                    Control::NewNumber(new_number)
                        if new_number.number_type == AutoNumberType::Endnote =>
                    {
                        *counter = new_number.number.saturating_sub(1);
                    }
                    Control::Endnote(endnote) => {
                        *counter = counter.saturating_add(1);
                        if endnote.number == *counter {
                            continue;
                        }
                        endnote.number = *counter;
                        for note_para in &mut endnote.paragraphs {
                            for note_ctrl in &mut note_para.controls {
                                if let Control::AutoNumber(auto_num) = note_ctrl {
                                    if auto_num.number_type == AutoNumberType::Endnote {
                                        auto_num.number = *counter;
                                        auto_num.assigned_number = *counter;
                                    }
                                }
                            }
                        }
                        changed = true;
                    }
                    Control::Table(table) => {
                        for cell in &mut table.cells {
                            changed |=
                                Self::number_paragraph_endnotes(&mut cell.paragraphs, counter);
                        }
                    }
                    Control::Shape(shape) => {
                        if let Some(text_box) =
                            shape.drawing_mut().and_then(|d| d.text_box.as_mut())
                        {
                            changed |=
                                Self::number_paragraph_endnotes(&mut text_box.paragraphs, counter);
                        }
                    }
                    _ => {}
                }
            }
        }
        changed
    }
    /// 문서의 미주 번호를 구역마다 미주 모양의 번호 매기기대로 다시 매긴다. 한/글처럼 "앞 구역에
    /// 이어서"는 앞 구역의 번호를 잇고, "현재 구역부터 새로 시작"은 미주가 없는 구역이라도 그
    /// 구역의 시작 번호에서 다시 센다. 번호가 바뀐 구역은 다시 조판한다. `edited` 구역은 호출자가
    /// 이어서 다시 조판하므로 건너뛴다.
    pub(crate) fn refresh_endnote_numbers(&mut self, edited: usize) {
        use crate::model::footnote::{FootnoteNumbering, FootnotePlacement};

        let mut counter = self.document.doc_properties.endnote_start_num.max(1) - 1;
        let mut document_end_changed = false;
        for index in 0..self.document.sections.len() {
            let section = &mut self.document.sections[index];
            let shape = &section.section_def.endnote_shape;
            if shape.numbering != FootnoteNumbering::Continue {
                counter = shape.start_number.max(1) - 1;
            }
            let document_end = matches!(shape.placement, FootnotePlacement::EachColumn);
            if Self::number_paragraph_endnotes(&mut section.paragraphs, &mut counter) {
                section.raw_stream = None;
                document_end_changed |= document_end;
                if index != edited {
                    self.recompose_note_hosts(index, None);
                }
            }
        }
        if document_end_changed {
            // 문서 끝 미주는 마지막 구역이 모아 그린다.
            self.mark_section_dirty(self.document.sections.len() - 1);
        }
    }
    /// HWP 직렬화가 읽는 문단 control stream의 구역 정의를 section 메타와 맞춘다.
    pub(crate) fn sync_section_def_controls_from_section(&mut self, section_idx: usize) {
        let Some(section) = self.document.sections.get_mut(section_idx) else {
            return;
        };
        let section_def = section.section_def.clone();
        for paragraph in &mut section.paragraphs {
            for control in &mut paragraph.controls {
                if let Control::SectionDef(control_section_def) = control {
                    **control_section_def = section_def.clone();
                }
            }
        }
    }

    /// 현재 구역의 미주 모양을 조회한다.
    pub fn get_endnote_shape_native(&self, section_idx: usize) -> Result<String, HwpError> {
        let section = self.document.sections.get(section_idx).ok_or_else(|| {
            HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
        })?;
        let shape = &section.section_def.endnote_shape;
        let separator_enabled = shape.separator_length != 0
            || shape.separator_line_type != 0
            || shape.separator_line_width != 0;
        let separator_color =
            crate::document_core::helpers::clipboard_color_to_css(shape.separator_color);

        Ok(format!(
            concat!(
                "{{\"ok\":true,",
                "\"numberFormat\":\"{}\",",
                "\"userChar\":\"{}\",",
                "\"prefixChar\":\"{}\",",
                "\"suffixChar\":\"{}\",",
                "\"startNumber\":{},",
                "\"separatorEnabled\":{},",
                "\"separatorLength\":{},",
                "\"separatorMarginTop\":{},",
                "\"separatorMarginBottom\":{},",
                "\"noteSpacing\":{},",
                "\"separatorLineType\":{},",
                "\"separatorLineWidth\":{},",
                "\"separatorColor\":\"{}\",",
                "\"numberCodeSuperscript\":{},",
                "\"printInlineAfterText\":{},",
                "\"numbering\":\"{}\",",
                "\"placement\":\"{}\"",
                "}}"
            ),
            Self::footnote_shape_number_format_name(shape.number_format),
            Self::json_escape_note_char(shape.user_char),
            Self::json_escape_note_char(shape.prefix_char),
            Self::json_escape_note_char(shape.suffix_char),
            shape.start_number,
            if separator_enabled { "true" } else { "false" },
            shape.separator_length,
            shape.separator_above_margin_hu(),
            shape.separator_below_margin_hu(),
            shape.between_notes_margin_hu(),
            shape.separator_line_type,
            shape.separator_line_width,
            separator_color,
            if shape.number_code_superscript {
                "true"
            } else {
                "false"
            },
            if shape.print_inline_after_text {
                "true"
            } else {
                "false"
            },
            Self::footnote_numbering_name(shape.numbering),
            Self::footnote_placement_name(shape.placement),
        ))
    }
    /// 현재 구역의 미주 모양을 적용한다.
    pub fn apply_endnote_shape_native(
        &mut self,
        section_idx: usize,
        props_json: &str,
    ) -> Result<String, HwpError> {
        {
            let section = self.document.sections.get_mut(section_idx).ok_or_else(|| {
                HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx))
            })?;
            let shape = &mut section.section_def.endnote_shape;

            if let Some(v) = crate::document_core::helpers::json_str(props_json, "numberFormat") {
                shape.number_format =
                    Self::footnote_shape_number_format_from_str(&v, shape.number_format);
            }
            if let Some(v) = crate::document_core::helpers::json_str(props_json, "userChar") {
                shape.user_char = Self::first_char_or_nul(&v);
            }
            if let Some(v) = crate::document_core::helpers::json_str(props_json, "prefixChar") {
                shape.prefix_char = Self::first_char_or_nul(&v);
            }
            if let Some(v) = crate::document_core::helpers::json_str(props_json, "suffixChar") {
                shape.suffix_char = Self::first_char_or_nul(&v);
            }
            if let Some(v) = crate::document_core::helpers::json_u16(props_json, "startNumber") {
                shape.start_number = v.max(1);
                // 한/글은 시작 번호를 "현재 구역부터 새로 시작"에서만 쓴다. 번호 매기기 없이 시작
                // 번호만 주면 그 선택으로 본다(아래 numbering이 있으면 그것을 따른다).
                shape.numbering = crate::model::footnote::FootnoteNumbering::RestartSection;
            }
            if let Some(v) = Self::hwpunit16_from_json(props_json, "separatorLength") {
                shape.separator_length = i32::from(v.max(0));
            }
            if let Some(v) = Self::hwpunit16_from_json(props_json, "separatorMarginTop") {
                let above = v.max(0);
                // HWP5 저장본은 구분선 위 값을 fallback 슬롯에 보관하는 경우가 있어 함께 갱신한다.
                shape.separator_margin_top = above;
                shape.separator_margin_bottom = above;
            }
            if let Some(v) = Self::hwpunit16_from_json(props_json, "separatorMarginBottom") {
                shape.note_spacing = v.max(0);
            }
            if let Some(v) = Self::hwpunit16_from_json(props_json, "noteSpacing") {
                shape.raw_unknown = v.max(0) as u16;
            }
            if let Some(v) = crate::document_core::helpers::json_u8(props_json, "separatorLineType")
            {
                shape.separator_line_type = v;
            }
            if let Some(v) =
                crate::document_core::helpers::json_u8(props_json, "separatorLineWidth")
            {
                shape.separator_line_width = v;
            }
            if let Some(v) = crate::document_core::helpers::json_color(props_json, "separatorColor")
            {
                shape.separator_color = v;
            }
            if let Some(v) = crate::document_core::helpers::json_str(props_json, "numbering") {
                shape.numbering = Self::footnote_numbering_from_str(&v, shape.numbering);
            }
            if let Some(v) = crate::document_core::helpers::json_str(props_json, "placement") {
                shape.placement = Self::footnote_placement_from_str(&v, shape.placement);
            }
            if let Some(v) =
                crate::document_core::helpers::json_bool(props_json, "numberCodeSuperscript")
            {
                shape.number_code_superscript = v;
            }
            if let Some(v) =
                crate::document_core::helpers::json_bool(props_json, "printInlineAfterText")
            {
                shape.print_inline_after_text = v;
            }
            if let Some(false) =
                crate::document_core::helpers::json_bool(props_json, "separatorEnabled")
            {
                shape.separator_length = 0;
                shape.separator_line_type = 0;
                shape.separator_line_width = 0;
            }
            shape.attr = Self::encode_footnote_shape_attr(shape);
            let number_format_code = Self::footnote_shape_number_format_code(shape.number_format);
            let prefix_char = shape.prefix_char;
            let suffix_char = shape.suffix_char;
            let user_symbol = shape.user_char;
            Self::sync_paragraph_endnotes_with_shape(
                &mut section.paragraphs,
                number_format_code,
                prefix_char,
                suffix_char,
                user_symbol,
            );
            section.raw_stream = None;
        }
        self.sync_section_def_controls_from_section(section_idx);
        self.refresh_endnote_numbers(section_idx);

        self.recompose_section(section_idx);
        self.paginate_if_needed();
        self.invalidate_page_tree_cache();

        Ok(crate::document_core::helpers::json_ok())
    }
}

/// 도형 캡션 글 폭. 캡션이 없으면 None이다.
pub(crate) fn shape_caption_text_width(shape: &ShapeObject) -> Option<u32> {
    let common = shape.common();
    DocumentCore::shape_caption_ref(shape)
        .map(|caption| caption.text_width(common.width, &common.margin))
}

/// 속성 변경으로 도형 캡션 글 폭이 바뀌었으면(새 캡션 포함) 캡션 글을 새 폭으로 다시 줄 나눈다.
/// 한/글 개체 속성의 가로·세로 기울이기 각도 한계(도).
pub(crate) const MAX_SKEW_DEGREES: i32 = 89;

/// 저장 행렬에서 읽은 가로·세로 기울이기(도). 회전·대칭이 있거나 행렬이 없으면 0이다.
pub(crate) fn skew_degrees(sa: &crate::model::shape::ShapeComponentAttr) -> (f64, f64) {
    if sa.rotation_angle.rem_euclid(360) != 0
        || sa.horz_flip
        || sa.vert_flip
        || sa.raw_rendering.is_empty()
        || sa.render_sx <= 0.0
        || sa.render_sy <= 0.0
    {
        return (0.0, 0.0);
    }
    let degrees = |shear: f64| ((-shear).atan().to_degrees() * 100.0).round() / 100.0 + 0.0;
    (
        degrees(sa.render_b / sa.render_sy),
        degrees(sa.render_c / sa.render_sx),
    )
}

/// 다른 속성을 쓰기 전에 요청 전체에서 최종 회전·대칭과 기울이기가 양립하는지 확인한다.
fn validated_skew(
    shape: &ShapeObject,
    props: &str,
) -> Result<(Option<i32>, Option<i32>), HwpError> {
    use crate::document_core::helpers::{json_bool, json_i16, json_i32};

    let axes = (json_i32(props, "skewX"), json_i32(props, "skewY"));
    if axes == (None, None) {
        return Ok(axes);
    }
    let sa = shape.shape_attr();
    let old = skew_degrees(sa);
    let requested = (
        axes.0.map_or(old.0, f64::from),
        axes.1.map_or(old.1, f64::from),
    );
    if requested == (0.0, 0.0) && old == requested {
        return Ok(axes);
    }
    if !matches!(
        shape,
        ShapeObject::Rectangle(_)
            | ShapeObject::Ellipse(_)
            | ShapeObject::Arc(_)
            | ShapeObject::Polygon(_)
            | ShapeObject::Curve(_)
    ) {
        return Err(HwpError::RenderError("이 개체는 기울일 수 없습니다".into()));
    }
    let limit = f64::from(MAX_SKEW_DEGREES);
    if requested.0.abs() > limit || requested.1.abs() > limit {
        return Err(HwpError::RenderError(format!(
            "기울이기는 -{MAX_SKEW_DEGREES}~{MAX_SKEW_DEGREES}도까지입니다"
        )));
    }
    let rotation = json_i16(props, "rotationAngle").unwrap_or(sa.rotation_angle);
    if requested != (0.0, 0.0)
        && (rotation.rem_euclid(360) != 0
            || json_bool(props, "horzFlip").unwrap_or(sa.horz_flip)
            || json_bool(props, "vertFlip").unwrap_or(sa.vert_flip))
    {
        return Err(HwpError::RenderError(
            "회전하거나 뒤집은 개체는 기울일 수 없습니다".into(),
        ));
    }
    Ok(axes)
}

/// `skewX`·`skewY`(도)를 한/글 12.30처럼 저장 행렬에 넣는다. 배율 행렬에 -tan 전단을 두고,
/// 이동 행렬과 개체 offset을 기울인 모양의 외접 상자 왼쪽 위로, 개체 크기를 외접 상자로 맞춘다.
/// 개체 위치(가로·세로 offset)는 그대로 둔다. 회전·대칭한 도형은 기울이지 않는다.
/// 조회 결과를 그대로 되먹인 같은 값(직선·묶음의 0 포함)은 아무것도 바꾸지 않는다.
fn apply_skew(shape: &mut ShapeObject, axes: (Option<i32>, Option<i32>)) {
    if axes == (None, None) {
        return;
    }
    let sa = shape.shape_attr();
    let (old_x, old_y) = skew_degrees(sa);
    let x = axes.0.map_or(old_x, f64::from);
    let y = axes.1.map_or(old_y, f64::from);
    if x == old_x && y == old_y {
        return;
    }
    let original = (f64::from(sa.original_width), f64::from(sa.original_height));
    let current = (
        f64::from(if sa.current_width > 0 {
            sa.current_width
        } else {
            sa.original_width
        }),
        f64::from(if sa.current_height > 0 {
            sa.current_height
        } else {
            sa.original_height
        }),
    );
    if original.0 <= 0.0 || original.1 <= 0.0 {
        return;
    }
    let (sx, sy) = (current.0 / original.0, current.1 / original.1);
    let (tan_x, tan_y) = (x.to_radians().tan(), y.to_radians().tan());
    // 원래 좌표 → 기울인 좌표: x' = sx·x − tanX·sy·y, y' = −tanY·sx·x + sy·y
    let (b, c) = (-tan_x * sy, -tan_y * sx);
    let corners = [(0.0, 0.0), (original.0, 0.0), (0.0, original.1), original]
        .map(|(px, py)| (sx * px + b * py, c * px + sy * py));
    let min_x = corners.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let min_y = corners.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_x = corners
        .iter()
        .map(|p| p.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let max_y = corners
        .iter()
        .map(|p| p.1)
        .fold(f64::NEG_INFINITY, f64::max);
    let (width, height) = ((max_x - min_x).round(), (max_y - min_y).round());
    let sa = shape.shape_attr_mut();
    sa.render_sx = sx;
    sa.render_b = b;
    sa.render_c = c;
    sa.render_sy = sy;
    sa.render_tx = -min_x;
    sa.render_ty = -min_y;
    sa.offset_x = (-min_x).round() as i32;
    sa.offset_y = (-min_y).round() as i32;
    sa.rotation_center = crate::model::Point {
        x: (width / 2.0) as i32,
        y: (height / 2.0) as i32,
    };
    sa.raw_rendering = crate::serializer::control::serialize_affine_rendering(sa);
    let common = shape.common_mut();
    common.width = width as u32;
    common.height = height as u32;
}

pub(crate) fn reflow_shape_caption_if_width_changed(
    shape: &mut ShapeObject,
    before: Option<u32>,
    styles: &crate::renderer::style_resolver::ResolvedStyleSet,
    dpi: f64,
    is_hwp3_variant: bool,
) {
    let after = shape_caption_text_width(shape);
    if let (Some(width), Some(caption)) = (
        after.filter(|_| after != before),
        DocumentCore::shape_caption_mut(shape).as_mut(),
    ) {
        super::super::text_editing::reflow_caption_to_width(
            caption,
            width,
            styles,
            dpi,
            is_hwp3_variant,
        );
    }
}

type ShapeRank = (i32, usize, usize);

#[derive(Debug, PartialEq, Eq)]
struct ShapeRankChange {
    paragraph: usize,
    control: usize,
    before: i32,
    after: i32,
}

/// Reuse existing rank values where possible. Equal ranks keep document order,
/// so reserve a gap only where the desired order reverses the two addresses.
fn plan_shape_ranks_at_limit(
    mut order: Vec<ShapeRank>,
    target: usize,
    destination: usize,
) -> Option<Vec<ShapeRankChange>> {
    let boundary_rank = order[destination].0;
    let moved = order.remove(target);
    order.insert(destination, moved);

    let strict_increase =
        |left: ShapeRank, right: ShapeRank| i64::from((left.1, left.2) > (right.1, right.2));
    let mut upper = vec![i64::from(i32::MAX); order.len()];
    for index in (0..order.len() - 1).rev() {
        upper[index] = upper[index + 1] - strict_increase(order[index], order[index + 1]);
    }

    let mut changes = Vec::new();
    let mut lower = i64::from(i32::MIN);
    for (index, &(before, paragraph, control)) in order.iter().enumerate() {
        if lower > upper[index] {
            return None;
        }
        let preferred = if index == destination {
            boundary_rank
        } else {
            before
        };
        let rank = i64::from(preferred).clamp(lower, upper[index]);
        let after = i32::try_from(rank).ok()?;
        if before != after {
            changes.push(ShapeRankChange {
                paragraph,
                control,
                before,
                after,
            });
        }
        if let Some(next) = order.get(index + 1) {
            lower = rank + strict_increase(order[index], *next);
        }
    }
    Some(changes)
}

#[cfg(test)]
mod resize_clamp_tests {
    use super::*;
    use crate::model::document::{Document, Section, SectionDef};
    use crate::model::page::PageDef;

    fn make_test_core() -> DocumentCore {
        let mut doc = Document::default();
        doc.sections.push(Section {
            section_def: SectionDef {
                page_def: PageDef {
                    width: 59528,
                    height: 84188,
                    margin_left: 8504,
                    margin_right: 8504,
                    margin_top: 5668,
                    margin_bottom: 4252,
                    margin_header: 4252,
                    margin_footer: 4252,
                    ..Default::default()
                },
                ..Default::default()
            },
            paragraphs: vec![Paragraph::default()],
            trailing_lists: None,
            raw_stream: None,
            raw_provenance: None,
        });
        let mut core = DocumentCore::new_empty();
        // set_document이 composed/styles/pagination 벡터를 일관되게 초기화한다.
        core.set_document(doc);
        core
    }

    fn create_rectangle(core: &mut DocumentCore) -> (usize, usize) {
        let res = core
            .create_shape_control_native(
                0,
                0,
                0,
                9000,
                6750,
                0,
                0,
                false,
                "InFrontOfText",
                "rectangle",
                false,
                false,
                &[],
            )
            .expect("create rectangle");
        let para_idx = res
            .split("\"paraIdx\":")
            .nth(1)
            .and_then(|s| s.split(',').next())
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let ctrl_idx = res
            .split("\"controlIdx\":")
            .nth(1)
            .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        (para_idx, ctrl_idx)
    }

    fn shape_common<'a>(
        core: &'a DocumentCore,
        para: usize,
        ctrl: usize,
    ) -> &'a crate::model::shape::CommonObjAttr {
        let c = &core.document.sections[0].paragraphs[para].controls[ctrl];
        match c {
            Control::Shape(s) => s.common(),
            _ => panic!("expected shape"),
        }
    }

    /// 리사이즈 핸들을 반대편 너머로 잡아끌 때 studio가 width=0 을 보내도
    /// 도형 공통 크기는 MIN_SHAPE_SIZE 이상을 유지해야 한다.
    #[test]
    fn resize_to_zero_width_clamps_to_min() {
        let mut core = make_test_core();
        let (para, ctrl) = create_rectangle(&mut core);

        core.set_shape_properties_native(0, para, ctrl, r#"{"width":0,"height":0}"#)
            .expect("resize to 0");

        let common = shape_common(&core, para, ctrl);
        assert!(
            common.width >= MIN_SHAPE_SIZE,
            "width clamped: {}",
            common.width
        );
        assert!(
            common.height >= MIN_SHAPE_SIZE,
            "height clamped: {}",
            common.height
        );
    }

    /// Rectangle은 common.width/height 를 기반으로 x_coords/y_coords 를 재계산한다.
    /// 0으로 내려가면 [0,0,0,0]이 되어 화면에서 사라졌던 버그 방어.
    #[test]
    fn rectangle_coords_nonzero_after_shrink_to_zero() {
        let mut core = make_test_core();
        let (para, ctrl) = create_rectangle(&mut core);

        core.set_shape_properties_native(0, para, ctrl, r#"{"width":0,"height":0}"#)
            .expect("resize to 0");

        let ctrl_ref = &core.document.sections[0].paragraphs[para].controls[ctrl];
        if let Control::Shape(shape) = ctrl_ref {
            if let ShapeObject::Rectangle(rect) = shape.as_ref() {
                assert_ne!(rect.x_coords, [0, 0, 0, 0], "Rectangle x_coords collapsed");
                assert_ne!(rect.y_coords, [0, 0, 0, 0], "Rectangle y_coords collapsed");
            } else {
                panic!("expected Rectangle variant");
            }
        }
    }

    /// 반복된 0-resize 후에도 원상 복구 가능한 양의 크기로 리사이즈할 수 있어야 한다.
    /// (사용자 보고 시나리오: 핸들 여러 번 클릭 → 도형 소실 → 되돌리기 불가)
    #[test]
    fn repeated_zero_resize_does_not_corrupt_state() {
        let mut core = make_test_core();
        let (para, ctrl) = create_rectangle(&mut core);

        for _ in 0..5 {
            core.set_shape_properties_native(0, para, ctrl, r#"{"width":0,"height":0}"#)
                .expect("repeated resize");
        }
        core.set_shape_properties_native(0, para, ctrl, r#"{"width":12000,"height":8000}"#)
            .expect("restore");

        let common = shape_common(&core, para, ctrl);
        assert_eq!(common.width, 12000);
        assert_eq!(common.height, 8000);
    }

    /// group_shapes_native 는 그룹으로 묶이는 컨트롤보다 앞서 문단에 남아있는 텍스트의
    /// char_offsets 를 건드리면 안 된다. 삽입 지점(safe_offset) 이전 항목은 그대로 두고
    /// 그 이후만 +8 시프트해야 한다(create_shape_control_native 와 동일 규약, shape.rs:1519).
    /// 회귀 전에는 para.char_offsets 전체를 무조건 +8 해서, 그룹 대상보다 앞에 있는
    /// 텍스트/컨트롤의 오프셋까지 밀렸다.
    #[test]
    fn group_shapes_only_shifts_char_offsets_after_insertion_point() {
        let mut core = make_test_core();
        {
            // 문단에 실제 텍스트 "A"를 미리 채워 char_offsets=[0] 상태를 만든다.
            let para = &mut core.document.sections[0].paragraphs[0];
            para.text = "A".to_string();
            para.char_offsets = vec![0];
            para.char_count = 1;
        }

        // 텍스트 뒤(char_offset=1)에 사각형 3개를 순서대로 삽입한다.
        let mut ctrl_indices = Vec::new();
        for _ in 0..3 {
            let res = core
                .create_shape_control_native(
                    0,
                    0,
                    1,
                    900,
                    900,
                    0,
                    0,
                    false,
                    "InFrontOfText",
                    "rectangle",
                    false,
                    false,
                    &[],
                )
                .expect("create rectangle");
            let ctrl_idx = res
                .split("\"controlIdx\":")
                .nth(1)
                .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next())
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap();
            ctrl_indices.push(ctrl_idx);
        }
        assert_eq!(
            core.document.sections[0].paragraphs[0].char_offsets,
            vec![0],
            "사전 조건: 삽입 후에도 'A' 오프셋은 0 이어야 한다"
        );

        // 뒤의 두 도형만 묶는다 — 첫 도형은 문단에 그대로 남아 있다.
        core.group_shapes_native(0, &[(0, ctrl_indices[1]), (0, ctrl_indices[2])])
            .expect("group shapes");

        assert_eq!(
            core.document.sections[0].paragraphs[0].char_offsets,
            vec![0],
            "그룹 묶기가 삽입 지점 이전 텍스트(char 'A')의 char_offsets 를 밀면 안 된다"
        );
    }

    /// [Issue #2912] ungroup_shape_native 는 언그룹 지점 이전 char_offsets 를 건드리면 안
    /// 된다. group_shapes_native(#2905/#2910) 와 반대 방향(1개 → N개)의 연산이지만 동일한
    /// 규약을 지켜야 한다: 삽입/시프트 지점(find_control_text_positions 기준) 이전 항목은
    /// 그대로 두고 그 이후만 시프트한다.
    ///
    /// 회귀 전에는 para.char_offsets 전체에 무조건 net_delta 를 더해서, 언그룹 대상보다
    /// 앞서 문단에 남아있는 텍스트("A")의 char_offsets 항목까지 밀렸다.
    #[test]
    fn ungroup_shape_only_shifts_char_offsets_after_insertion_point() {
        let mut core = make_test_core();
        {
            // 문단에 실제 텍스트 "A"를 미리 채워 char_offsets=[0] 상태를 만든다.
            let para = &mut core.document.sections[0].paragraphs[0];
            para.text = "A".to_string();
            para.char_offsets = vec![0];
            para.char_count = 1;
        }

        // 텍스트 뒤(char_offset=1)에 사각형 3개를 순서대로 삽입한다.
        let mut ctrl_indices = Vec::new();
        for _ in 0..3 {
            let res = core
                .create_shape_control_native(
                    0,
                    0,
                    1,
                    900,
                    900,
                    0,
                    0,
                    false,
                    "InFrontOfText",
                    "rectangle",
                    false,
                    false,
                    &[],
                )
                .expect("create rectangle");
            let ctrl_idx = res
                .split("\"controlIdx\":")
                .nth(1)
                .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next())
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap();
            ctrl_indices.push(ctrl_idx);
        }
        assert_eq!(
            core.document.sections[0].paragraphs[0].char_offsets,
            vec![0],
            "사전 조건: 사각형 삽입 후에도 'A' 오프셋은 0 이어야 한다"
        );

        // 뒤의 두 도형을 GroupShape 로 직접 감싸 넣는다 (group_shapes_native 는 별도 결함
        // #2905 계열이 있어 이 테스트의 관심사인 ungroup_shape_native 만 독립적으로
        // 검증하기 위해 그룹 생성은 우회한다). ctrl_indices[1], [2] 는 char_offsets
        // 배열 길이(1) 를 넘어서는 위치에 있으므로 그룹으로 합쳐도 char_offsets 는
        // 여전히 [0] 이어야 한다 — 이는 group_shapes_native 가 올바르게 구현되었을 때와
        // 동일한 사전 조건이다.
        let group_ctrl_idx;
        {
            use crate::model::control::Control;
            use crate::model::shape::{GroupShape, ShapeObject};
            let para = &mut core.document.sections[0].paragraphs[0];
            let removed_third = para.controls.remove(ctrl_indices[2]);
            para.ctrl_data_records.remove(ctrl_indices[2]);
            let removed_second = para.controls.remove(ctrl_indices[1]);
            para.ctrl_data_records.remove(ctrl_indices[1]);
            let shape_of = |c: Control| -> ShapeObject {
                match c {
                    Control::Shape(s) => *s,
                    _ => panic!("expected shape control"),
                }
            };
            let child_a = shape_of(removed_second);
            let child_b = shape_of(removed_third);
            let group = GroupShape {
                common: child_a.common().clone(),
                shape_attr: child_a.shape_attr().clone(),
                children: vec![child_a, child_b],
                caption: None,
                preserved_children: Vec::new(),
            };
            group_ctrl_idx = ctrl_indices[1];
            para.controls.insert(
                group_ctrl_idx,
                Control::Shape(Box::new(ShapeObject::Group(group))),
            );
            para.ctrl_data_records.insert(group_ctrl_idx, None);
        }
        assert_eq!(
            core.document.sections[0].paragraphs[0].char_offsets,
            vec![0],
            "사전 조건: 그룹 삽입 후에도 'A' 오프셋은 0 이어야 한다"
        );

        // 방금 만든 그룹을 다시 풀어낸다 (1개 → 2개, net_delta = 8).
        core.ungroup_shape_native(0, 0, group_ctrl_idx)
            .expect("ungroup shapes");

        assert_eq!(
            core.document.sections[0].paragraphs[0].char_offsets,
            vec![0],
            "언그룹이 삽입 지점 이전 텍스트(char 'A')의 char_offsets 를 밀면 안 된다"
        );
    }
}

#[cfg(test)]
mod char_shape_inherit_tests {
    use super::*;
    use crate::model::control::Control;
    use crate::model::paragraph::CharShapeRef;

    /// 혼합 글자모양 문단: 텍스트 20자, 글자 인덱스 0~9 는 34, 10~ 는 37.
    /// 커서 offset 10 의 글자모양(37)은 첫 엔트리(34)와 다르다.
    fn core_with_mixed_shape_paragraph() -> DocumentCore {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "0123456789abcdefghij")
            .unwrap();
        let para = &mut core.document.sections[0].paragraphs[0];
        // 컨트롤(SectionDef 등)이 UTF-16 앞자리를 차지하므로 경계는 char_offsets 로 계산.
        let boundary = para.char_offsets[10];
        para.char_shapes = vec![
            CharShapeRef {
                start_pos: 0,
                char_shape_id: 34,
            },
            CharShapeRef {
                start_pos: boundary,
                char_shape_id: 37,
            },
        ];
        core
    }

    /// [index-axis 회귀] 도형 삽입이 char_offsets(텍스트축, 길이=글자수)에 controls축 인덱스로
    /// 원소를 끼워넣어 char_offsets.len() 이 text.chars().count() 와 어긋나던 결함.
    #[test]
    fn create_shape_preserves_char_offsets_length_invariant() {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "AB").unwrap();
        core.create_shape_control_native(
            0,
            0,
            1,
            9000,
            6750,
            0,
            0,
            false,
            "InFrontOfText",
            "textbox",
            false,
            false,
            &[],
        )
        .unwrap();
        let para = &core.document.sections[0].paragraphs[0];
        assert_eq!(
            para.char_offsets.len(),
            para.text.chars().count(),
            "도형 삽입 후 char_offsets 길이가 텍스트 글자 수와 일치해야 함(컨트롤은 갭으로 표현)"
        );
    }

    #[test]
    fn create_textbox_inherits_char_shape_at_cursor_offset() {
        let mut core = core_with_mixed_shape_paragraph();
        core.create_shape_control_native(
            0,
            0,
            10,
            9000,
            6750,
            0,
            0,
            false,
            "InFrontOfText",
            "textbox",
            false,
            false,
            &[],
        )
        .unwrap();

        let tb_para = core.document.sections[0]
            .paragraphs
            .iter()
            .find_map(|p| {
                p.controls.iter().find_map(|c| match c {
                    Control::Shape(s) => crate::document_core::helpers::get_textbox_from_shape(s)
                        .map(|tb| &tb.paragraphs[0]),
                    _ => None,
                })
            })
            .expect("글상자 내부 문단");
        assert_eq!(
            tb_para.char_shapes.first().map(|cs| cs.char_shape_id),
            Some(37),
            "글상자 내부 문단이 커서 offset 글자모양(37)이 아닌 값을 상속"
        );
    }
}
