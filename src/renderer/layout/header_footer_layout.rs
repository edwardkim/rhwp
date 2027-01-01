//! 머리말·꼬리말 문단과 혼합 컨트롤의 배치.

use super::*;
use crate::renderer::layout_frame::{FrameExclusion, FrameExclusionPolicy, LayoutFrame};

impl LayoutEngine {
    #[allow(clippy::too_many_arguments)]
    /// 글줄이 실제로 출력한 그림 원점에서 아래 캡션을 배치하고 편집 경로를 이어 준다.
    pub(super) fn layout_inline_picture_bottom_captions(
        &self,
        tree: &mut PageLayoutContext,
        area_node: &mut RenderNode,
        para: &Paragraph,
        emitted_para: usize,
        first_node: usize,
        parent_context: &CellContext,
        styles: &ResolvedStyleSet,
        area: &LayoutRect,
        bin_data_content: &[BinDataContent],
    ) -> f64 {
        fn image_box(
            node: &RenderNode,
            para: usize,
            control: usize,
            context: &CellContext,
        ) -> Option<BoundingBox> {
            if let RenderNodeType::Image(ref img) = node.node_type {
                if img.control_index == Some(control)
                    && (img.para_index == Some(para)
                        || img
                            .cell_context
                            .as_ref()
                            .is_some_and(|owner| owner == context))
                {
                    return Some(node.bbox);
                }
            }
            node.children
                .iter()
                .find_map(|child| image_box(child, para, control, context))
        }
        let mut bottom = f64::MIN;
        for (ci, ctrl) in para.controls.iter().enumerate() {
            let Control::Picture(pic) = ctrl else {
                continue;
            };
            let Some(caption) = pic.caption.as_ref() else {
                continue;
            };
            if !pic.common.treat_as_char
                || caption.direction != crate::model::shape::CaptionDirection::Bottom
            {
                continue;
            }
            let Some(image) = area_node.children[first_node..]
                .iter()
                .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
                .find_map(|node| image_box(node, emitted_para, ci, parent_context))
            else {
                continue;
            };
            let mut context = parent_context.clone();
            context.path.push(CellPathEntry {
                control_index: ci,
                cell_index: 0,
                cell_para_index: 0,
                text_direction: 0,
            });
            let (span_x, span_w) =
                utils::picture_caption_span(pic, caption, image.x, image.width, self.dpi);
            let cap_y = utils::picture_caption_base_y(pic, image.y, image.height)
                + hwpunit_to_px(caption.spacing as i32, self.dpi);
            self.layout_caption(
                tree,
                area_node,
                caption,
                styles,
                area,
                span_x,
                span_w,
                cap_y,
                bin_data_content,
                Some(context),
                None,
            );
            // 흐름은 저장 줄처럼 안쪽 여백을 포함한 틀 아래끝에서 캡션 띠를 예약한다.
            bottom = bottom.max(
                image.y
                    + image.height
                    + hwpunit_to_px(caption.spacing as i32, self.dpi)
                    + self.calculate_caption_height(&pic.caption, styles),
            );
        }
        bottom
    }

    pub(super) fn layout_header_footer_paragraphs(
        &self,
        tree: &mut PageLayoutContext,
        area_node: &mut RenderNode,
        hf_paragraphs: &[Paragraph],
        _composed: &[ComposedParagraph],
        styles: &ResolvedStyleSet,
        area: &LayoutRect,
        table_area: Option<&LayoutRect>,
        page_index: u32,
        page_number: u32,
        bin_data_content: &[BinDataContent],
        outer_section_index: Option<usize>,
        outer_hf_ref: Option<crate::renderer::render_tree::HeaderFooterImageRef>,
        is_header: bool,
        list_attr: u32,
        band_height_hu: u32,
    ) -> f64 {
        // 머리말·꼬리말의 문단 장식은 본문/부모 셀의 수집 큐와 다른 소유다.
        let parent_border_ranges = std::mem::take(&mut *self.para_border_ranges.borrow_mut());
        let parent_border_override = self.border_box_override.replace(None);
        let paragraph_background_index = area_node.children.len();
        // [#6186] 머리말/꼬리말 subList 의 `vertAlign`(HWPX) = LIST_HEADER list_attr
        // 비트 21~22 (0=TOP, 1=CENTER, 2=BOTTOM). 파서는 이미 값을 싣는데
        // 레이아웃이 읽지 않아 늘 밴드 맨 위에 놓였다 — 156755659 는 BOTTOM 이라
        // 쪽번호가 21.8px 위에 붙어, 같은 자리에 겹쳐 놓인 글상자와 두 줄로 갈렸다.
        // 내용 높이를 **줄 높이 합으로 정확히 알 수 있을 때만** 정렬한다 — 표·도형·
        // 그림이 든 꼬리말은 이 합이 과소평가라 과잉 이동한다(exam_kor: 꼬리말에
        // 상자가 들어 있어 17.97px 더 내려가 한글과 멀어졌다 — 한글 A4 실측 쪽 하단
        // 82.1px 위 = A3 환산 116.2, 종전 118.5 가 맞고 변경값 100.6 은 틀림).
        // 쪽번호 같은 인라인 필드는 줄 안에서 자리를 차지하므로 줄 높이에 이미 들어
        // 있다 — 배제 대상은 **자기 높이를 갖는 개체**(표·도형·그림)뿐이다.
        let text_only_footer = !hf_paragraphs.is_empty()
            && hf_paragraphs.iter().all(|para| {
                !para.line_segs.is_empty()
                    && !para.controls.iter().any(|c| {
                        matches!(
                            c,
                            Control::Table(_) | Control::Shape(_) | Control::Picture(_)
                        )
                    })
            });
        let vert_align = if text_only_footer {
            (list_attr >> 21) & 0b11
        } else {
            0
        };
        let content_h: f64 = hf_paragraphs
            .iter()
            .filter_map(|para| para.line_segs.iter().map(|seg| seg.line_height).max())
            .map(|lh| hwpunit_to_px(lh, self.dpi))
            .sum();
        // 정렬 기준은 **문서가 선언한 밴드 높이**(HWPX subList `textHeight`)다.
        // 공유 `layout.footer_area` 는 아래 여백까지 품고 있고(그 rect 는 쪽 계산에도
        // 쓰여 건드리면 쪽수가 흔들린다 — issue_1733 등 8핀 실측), 한글의 세로 정렬은
        // 꼬리말 밴드 안에서만 일어난다. 선언값이 없으면(HWP5 등) 종전대로 area 전체.
        //
        // **선언값이 없으면(HWP5 등) 정렬을 적용하지 않는다.** `area.height` 로 물러서면
        // 밴드가 아래 여백까지 품고 있어 과잉 이동한다 — exam_kor(HWP5, A3 렌더)에서
        // 꼬리말 상자가 17.97px 더 내려가 한글과 멀어졌다(한글 A4 기준 쪽 하단에서
        // 82.1px 위 = A3 환산 116.2px; 종전 118.5px 가 맞고 변경 후 100.6px 는 틀림).
        // HWPX subList 가 `textHeight` 로 밴드를 명시할 때만 그 안에서 정렬한다.
        let slack = if band_height_hu > 0 {
            let band_h = hwpunit_to_px(band_height_hu as i32, self.dpi).min(area.height);
            (band_h - content_h).max(0.0)
        } else {
            0.0
        };
        // HWP5의 그림 혼합 footer는 저장 LINE_SEG가 footer 안 줄 grid를 완전히
        // 표현한다. `BOTTOM` subList에서 첫 줄의 vpos는 0이지만, 한컴은 첫 줄의
        // line_spacing을 footer 원점 뒤의 선행 여백으로 쓴다. 그림을 포함했다는
        // 이유만으로 text-only 정렬을 피하던 기존 경로는 이 1회 선행 여백도 버려
        // rule·로고·AutoNumber를 함께 위로 올렸다(#7333, 452 HU = 6.03px).
        //
        // 임의의 stale vpos를 원점으로 삼지 않는다. 각 문단이 정확히 한 저장 줄을
        // 가지고 vpos가 직전 줄의 height+spacing만큼 진행하며, 전체 grid가 선언한
        // subList 높이 안에 닫힐 때만 적용한다.
        let stored_mixed_footer_leading = if !text_only_footer {
            self.bottom_aligned_footer_grid_leading_px(hf_paragraphs, list_attr, band_height_hu)
        } else {
            0.0
        };
        // [#7840] 저장 줄(LINE_SEG)이 없는 머리말/꼬리말 문단도 본문·칸과 같은 줄 나눔으로
        // 줄 상자를 세운다. 줄 높이는 글자처럼 취급한 개체까지 포함한 점유 높이다 —
        // composer 의 저장 줄 부재 폴백은 글자 크기만으로 줄을 만들어, 156465345 꼬리말의
        // 49.1px 로고 셋이 12px 줄에 실렸고 BOTTOM 정렬이 그 12px 를 내용 높이로 읽어
        // 로고를 33.3px 아래로 밀었다(한/글은 밴드 위끝에 그린다). 문서 IR 은 바꾸지 않는다.
        // 위의 세로 정렬 판정은 계속 **저장** 줄만 읽는다 — 합성 줄 높이는 추정이라 그
        // 계약(줄 높이 합을 정확히 알 때만)을 채우지 못한다.
        let source_paragraphs = hf_paragraphs;
        let reflowed_hf_paragraphs: Vec<Paragraph>;
        let hf_paragraphs = if hf_paragraphs.iter().any(|para| para.line_segs.is_empty()) {
            reflowed_hf_paragraphs = hf_paragraphs
                .iter()
                .map(|para| {
                    let mut para = para.clone();
                    if para.line_segs.is_empty() {
                        let paragraph_box =
                            crate::renderer::layout_frame::ParagraphBox::content_for_style(
                                area.width,
                                styles.para_styles.get(para.para_shape_id as usize),
                                self.dpi,
                            );
                        crate::renderer::composer::reflow_line_segs(
                            &mut para,
                            paragraph_box,
                            styles,
                            self.dpi,
                        );
                    }
                    para
                })
                .collect();
            reflowed_hf_paragraphs.as_slice()
        } else {
            hf_paragraphs
        };
        let mut y_offset = area.y
            + match vert_align {
                1 => slack / 2.0,
                2 => slack,
                _ => 0.0,
            }
            + stored_mixed_footer_leading;
        let list_origin_y = y_offset;
        let frame = self.header_footer_frame(area, is_header);
        // 저장 줄이 차지하는 아래끝. 공백뿐인 줄은 그릴 글리프가 없어도 줄 상자를 가지므로
        // 그린 개체의 bbox 만으로는 꼬리말 내용 높이를 알 수 없다(세로 정렬 기준).
        let mut occupied_bottom = f64::MIN;
        for (i, para) in hf_paragraphs.iter().enumerate() {
            let paragraph_origin_y = y_offset;
            if let (Some(first), Some(last)) = (para.line_segs.first(), para.line_segs.last()) {
                occupied_bottom = occupied_bottom.max(
                    paragraph_origin_y
                        + hwpunit_to_px(
                            last.vertical_pos - first.vertical_pos + last.line_height,
                            self.dpi,
                        ),
                );
            }
            // 테이블 컨트롤이 있으면 테이블 렌더링
            let has_table = para.controls.iter().any(|c| matches!(c, Control::Table(_)));
            let has_shape = para.controls.iter().any(|c| matches!(c, Control::Shape(_)));
            let has_picture = para
                .controls
                .iter()
                .any(|c| matches!(c, Control::Picture(_)));
            let mut reflowed_with_bands =
                if crate::renderer::para_has_no_stored_line_segs(&source_paragraphs[i])
                    && para_has_visible_text(para)
                    && para.controls.iter().any(header_footer_topbottom_band)
                    && para.controls.iter().all(|control| match control {
                        Control::Picture(pic) => {
                            !pic.common.treat_as_char
                                && matches!(
                                    pic.common.text_wrap,
                                    TextWrap::BehindText | TextWrap::InFrontOfText
                                )
                        }
                        Control::Shape(shape) => {
                            !shape.common().treat_as_char
                                && (header_footer_topbottom_band(control)
                                    || matches!(
                                        shape.common().text_wrap,
                                        TextWrap::BehindText | TextWrap::InFrontOfText
                                    ))
                        }
                        _ => crate::renderer::composer::control_is_width_neutral_marker(control),
                    })
                {
                    Some(self.reflow_header_footer_bands(
                        tree,
                        area_node,
                        hf_paragraphs,
                        i,
                        styles,
                        area,
                        &frame,
                        paragraph_origin_y,
                        bin_data_content,
                        is_header,
                    ))
                } else {
                    None
                };
            let (para, mut placed_shapes) = match reflowed_with_bands.as_mut() {
                Some((paragraph, shapes)) => (&*paragraph, Some(shapes)),
                None => (para, None),
            };
            if has_table
                && para.controls.iter().all(|control| {
                    !matches!(control, Control::Table(table) if !table.common.treat_as_char)
                })
            {
                // 글줄에 참여하는 표는 본문·각주와 같은 줄 배치 결과를 소비한다.
                // 표만 따로 배치하면 바깥여백과 같은 줄의 앞뒤 글을 잃는다.
                if let Some((plan, measured)) =
                    self.header_footer_inline_table_plan(para, i, styles, area, y_offset)
                {
                    self.layout_inline_flow_plan(
                        tree,
                        area_node,
                        para,
                        styles,
                        area,
                        outer_section_index.unwrap_or(0),
                        i,
                        bin_data_content,
                        &measured,
                        &plan,
                    );
                    y_offset = area.y + plan.end;
                } else {
                    let comp = self.compose_header_footer_paragraph(para, page_number, styles);
                    y_offset = self
                        .layout_inline_table_paragraph(
                            tree,
                            area_node,
                            para,
                            Some(&comp),
                            styles,
                            area,
                            y_offset,
                            outer_section_index.unwrap_or(0),
                            i,
                            bin_data_content,
                            &[],
                        )
                        .flow_bottom;
                }
            } else if has_table {
                for (ci, ctrl) in para.controls.iter().enumerate() {
                    if let Control::Table(t) = ctrl {
                        let alignment = styles
                            .para_styles
                            .get(para.para_shape_id as usize)
                            .map(|s| s.alignment)
                            .unwrap_or(Alignment::Left);
                        // Task #445: 꼬리말 영역의 wrap=TopAndBottom + vert=Para 표는
                        // 첫 라인의 line_height/2 만큼 아래로 anchor 됨 (HWP 가 line center
                        // 기준으로 표를 배치하는 동작과 일치). 이 보정이 없으면 페이지 번호
                        // 박스가 본문 바닥과 붙어 보이는 문제(Task #445) 발생.
                        // [Issue #924] 머릿말에서는 적용하지 않음 — 표가 header_area 안에 정확히 위치해야 함.
                        // 꼬리말은 Task #445에서 필요하므로 유지.
                        let line_anchor_offset = if !is_header
                            && matches!(
                                t.common.text_wrap,
                                crate::model::shape::TextWrap::TopAndBottom
                            )
                            && matches!(t.common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                            && i == 0
                        {
                            let lh_hu = para
                                .line_segs
                                .first()
                                .map(|ls| ls.line_height as i32)
                                .unwrap_or(0);
                            hwpunit_to_px(lh_hu, self.dpi) / 2.0
                        } else {
                            0.0
                        };
                        let table_y = y_offset + line_anchor_offset;
                        let table_area = table_area.unwrap_or(area);
                        let frame_origin = self.header_footer_table_frame_origin(
                            t.as_ref(),
                            &frame,
                            paragraph_origin_y,
                        );
                        let first_new_child = area_node.children.len();
                        y_offset = self.layout_table(
                            tree,
                            area_node,
                            t.as_ref(),
                            0,
                            styles,
                            0,
                            table_area,
                            table_y,
                            bin_data_content,
                            None,
                            0,
                            Some((i, ci)),
                            alignment,
                            None,
                            0.0,
                            0.0,
                            None,
                            None,
                            None,
                            None,
                            false,
                            is_header,
                            0.0,
                            frame_origin,
                            Self::standalone_table_char_border_fill(Some(para), t.as_ref(), styles),
                        );
                        // 문단에 놓인 부동 표는 아래 바깥여백까지 꼬리말 내용이다. 표 테두리의
                        // 아래끝만 재면 아래 정렬한 꼬리말이 그 여백만큼 내려간다.
                        if !is_header
                            && !t.common.treat_as_char
                            && t.common.vert_rel_to == VertRelTo::Para
                        {
                            if let Some(node) = area_node
                                .children
                                .get(first_new_child..)
                                .and_then(|nodes| nodes.last())
                            {
                                occupied_bottom = occupied_bottom.max(
                                    node.bbox.y
                                        + node.bbox.height
                                        + hwpunit_to_px(i32::from(t.outer_margin_bottom), self.dpi),
                                );
                            }
                        }
                    }
                }
                // 부동 표는 원래 문단의 글줄을 대체하지 않는다. 표의 끝은 다음 문단의
                // 진행에만 반영하고, 같은 문단의 글은 저장된 줄 원점에서 그린다.
                if para_has_visible_text(para)
                    && para.controls.iter().all(|control| {
                        !matches!(control, Control::Table(table) if table.common.treat_as_char)
                    })
                {
                    let comp = self.compose_header_footer_paragraph(para, page_number, styles);
                    let text_end = self.layout_paragraph(
                        tree,
                        area_node,
                        para,
                        Some(&comp),
                        styles,
                        area,
                        paragraph_origin_y,
                        0,
                        usize::MAX - i,
                        None,
                        None,
                    );
                    y_offset = y_offset.max(text_end);
                }
                // 표를 가진 글줄도 저장된 줄 상자를 차지한다. 다음 문단이 저장한 자리가 표 띠보다
                // 아래면 그 자리에서 시작한다(문서 #538 꼬리말: 표 띠 713HU, 다음 문단 1600HU).
                if let Some(next) = stored_successor_top_hu(source_paragraphs, i, styles, self.dpi) {
                    y_offset = y_offset.max(list_origin_y + hwpunit_to_px(next, self.dpi));
                }
            } else if has_picture {
                // Picture 컨트롤이 있는 문단
                let comp = self.compose_header_footer_paragraph(para, page_number, styles);
                if comp.tac_controls.is_empty() {
                    // 부동 그림과 일반 글자·쪽번호가 같은 머리말/꼬리말 문단에
                    // 공존할 수 있다. 그림 출력이 해당 줄의 글자 출력을 대신하지 않는다.
                    // 그림의 y 누적은 다음 그림 배치용이므로, 인라인 필드는 원래
                    // 문단 기준선(text_y)에서 따로 레이아웃한다.
                    let mut text_y = y_offset;
                    // 저장 줄이 그림 띠만큼 밀려 있으면 한/글은 그림을 문단 원점에 두고
                    // 그 줄을 띠 아래에 놓았다. 음수 세로 오프셋은 원점 위로 올리지 않는다.
                    let stored_band = stored_picture_band_line(source_paragraphs, i);
                    // 머리말/꼬리말 내 Picture: header/footer area 기준 배치
                    for (ci, ctrl) in para.controls.iter().enumerate() {
                        if let Control::Picture(pic) = ctrl {
                            if pic.common.treat_as_char {
                                let pic_container = LayoutRect {
                                    x: area.x,
                                    y: y_offset,
                                    width: area.width,
                                    height: area.height - (y_offset - area.y),
                                };
                                // [Task #825] inner para_index = i (hf_paragraphs 안 인덱스),
                                // inner control_index = ci. outer 위치는 outer_hf_ref 보존.
                                self.layout_picture_full(
                                    tree,
                                    area_node,
                                    pic,
                                    &pic_container,
                                    bin_data_content,
                                    Alignment::Left,
                                    outer_section_index,
                                    Some(i),
                                    Some(ci),
                                    outer_hf_ref.clone(),
                                    None, // [Task #1151 v4] cell_ctx: 머리말/꼬리말 path
                                    styles,
                                );
                            } else {
                                // `Paper`/`Page` 기준은 header/footer 틀을 원점으로
                                // 다시 해석하므로 para_y의 저장 grid 선행을 읽지 않는다.
                                // 완전한 BOTTOM HWP5 grid로 확인한 경우에만 그 틀 원점도
                                // 첫 줄 leading만큼 이동한다. `Para`/`Column` 그림은 이미
                                // y_offset을 쓰므로 여기서 area를 움직이면 두 번 더해진다.
                                let picture_area = if !is_header
                                    && stored_mixed_footer_leading > 0.0
                                    && matches!(
                                        pic.common.vert_rel_to,
                                        VertRelTo::Paper | VertRelTo::Page
                                    ) {
                                    LayoutRect {
                                        y: area.y + stored_mixed_footer_leading,
                                        ..*area
                                    }
                                } else {
                                    *area
                                };
                                let band_picture;
                                let (pic, picture_y) = match stored_band {
                                    Some(_) => {
                                        let mut at_origin = pic.clone();
                                        at_origin.common.vertical_offset = 0;
                                        band_picture = at_origin;
                                        (
                                            &band_picture,
                                            y_offset
                                                + hwpunit_to_px(
                                                    i32::from(pic.common.margin.top),
                                                    self.dpi,
                                                ),
                                        )
                                    }
                                    None => (pic, y_offset),
                                };
                                self.layout_header_footer_picture(
                                    tree,
                                    area_node,
                                    pic,
                                    &picture_area,
                                    picture_y,
                                    bin_data_content,
                                    outer_section_index,
                                    i,
                                    ci,
                                    outer_hf_ref.clone(),
                                    styles,
                                );
                            }
                            // 글 뒤로·글 앞으로 그림은 흐름을 차지하지 않는다(#10878). 문단은
                            // 아래에서 자기 저장 줄만큼만 전진한다.
                            if pic.common.treat_as_char
                                || !matches!(
                                    pic.common.text_wrap,
                                    TextWrap::BehindText | TextWrap::InFrontOfText
                                )
                            {
                                y_offset += hwpunit_to_px(pic.common.height as i32, self.dpi);
                            }
                        }
                    }
                    if let (Some(first), Some(last)) =
                        (para.line_segs.first(), para.line_segs.last())
                    {
                        let advance = last
                            .vertical_pos
                            .saturating_sub(first.vertical_pos)
                            .saturating_add(last.line_height)
                            .saturating_add(last.line_spacing);
                        y_offset = y_offset.max(text_y + hwpunit_to_px(advance, self.dpi));
                    }
                    if let Some((band_hu, line_advance_hu)) = stored_band {
                        // 줄 상자는 글자가 없어도 띠 아래에서 저장 높이와 줄 간격을 차지한다.
                        text_y += hwpunit_to_px(band_hu, self.dpi);
                        y_offset = text_y + hwpunit_to_px(line_advance_hu, self.dpi);
                    } else if !is_header && i == 0 && (list_attr >> 21) & 3 == 2 {
                        if let Some(advance) =
                            stored_footer_overlay_advance_hu(source_paragraphs, band_height_hu)
                        {
                            y_offset = text_y + hwpunit_to_px(advance, self.dpi);
                        }
                    }
                    let has_page_auto_number = para.controls.iter().any(|ctrl| {
                        matches!(
                            ctrl,
                            Control::AutoNumber(number)
                                if matches!(
                                    number.number_type,
                                    crate::model::control::AutoNumberType::Page
                                        | crate::model::control::AutoNumberType::TotalPage
                                )
                        )
                    });
                    if has_page_auto_number || para_has_visible_text(para) {
                        let text_end = self.layout_paragraph(
                            tree,
                            area_node,
                            para,
                            Some(&comp),
                            styles,
                            area,
                            text_y,
                            0,
                            usize::MAX - i,
                            None,
                            None,
                        );
                        y_offset = y_offset.max(text_end);
                    }
                } else {
                    // 그림과 같은 줄의 인라인 도형도 도형 전용 분기와 같은 키로 찾는다.
                    let mixed = para.controls.iter().any(|c| matches!(c, Control::Shape(s) if s.common().treat_as_char));
                    let (section, paragraph) = if mixed { (usize::MAX, i) } else { (0, usize::MAX - i) };
                    y_offset = self.layout_paragraph(
                        tree,
                        area_node,
                        para,
                        Some(&comp),
                        styles,
                        area,
                        y_offset,
                        section,
                        paragraph,
                        Some(bin_data_content),
                        None, // 머리말/꼬리말 컨텍스트 — wrap zone 무관
                    );
                    y_offset = y_offset.max(self.layout_inline_picture_bottom_captions(
                        tree,
                        area_node,
                        para,
                        paragraph,
                        section,
                        &CellContext { parent_para_index: i, path: Vec::new(), in_textbox: false },
                        styles,
                        area,
                        bin_data_content,
                    ));
                }
            } else if has_shape {
                // [#5802] 글자처럼 취급(TAC) 도형은 paragraph_layout 이 inline 좌표를
                // 등록해야 layout_shape 가 그린다 — 미등록 TAC 는 #476 가드가 조용히
                // 스킵한다. 머리말/꼬리말 문단은 종전에 layout_shape 만 불러, 쪽번호
                // 묶음처럼 TAC 도형으로 저장된 내용이 통째로 소실됐다(611쪽 보고서
                // 꼬리말 전량). 본문 등록 키와 충돌하지 않게 구역 인덱스는 HF 전용
                // 센티널(usize::MAX)을 등록·조회 양쪽에 쓴다.
                let has_tac_shape = para
                    .controls
                    .iter()
                    .any(|c| matches!(c, Control::Shape(s) if s.common().treat_as_char));
                let hf_shape_section = usize::MAX;
                if has_tac_shape {
                    let comp = self.compose_header_footer_paragraph(para, page_number, styles);
                    // 인라인 도형이 든 줄도 다음 문단의 시작 위치를 결정한다.
                    // 같은 문단의 부동 도형은 아래에서 원래 문단 시작점에 배치한다.
                    y_offset = self.layout_paragraph(
                        tree,
                        area_node,
                        para,
                        Some(&comp),
                        styles,
                        area,
                        y_offset,
                        hf_shape_section,
                        i,
                        Some(bin_data_content),
                        None,
                    );
                }
                // Shape 컨트롤 렌더링 (머리말/꼬리말 내 글상자 등)
                // 머리말·꼬리말의 Paper/Page 개체도 이 틀 안에서 오프셋을 잰다.
                // 그림의 배치 계약과 같으며, 본문의 물리 용지 원점을 전달하면
                // Paper-Left/Right 글상자가 본문 여백 밖으로 이동한다.
                // 꼬리말 틀의 높이는 꼬리말 여백이다(`header_footer_frame`) — `area` 는
                // 아래 여백까지 품어 아래 정렬 글상자가 쪽 맨 아래로 내려갔다.
                if let Some(shapes) = placed_shapes.as_mut() {
                    area_node.children.append(shapes);
                } else {
                    for (ci, ctrl) in para.controls.iter().enumerate() {
                        if let Control::Shape(shape) = ctrl {
                            self.layout_shape(
                                tree,
                                area_node,
                                hf_paragraphs,
                                i,
                                ci,
                                if has_tac_shape { hf_shape_section } else { 0 },
                                styles,
                                area,
                                &frame,
                                &frame,
                                paragraph_origin_y,
                                Alignment::Left,
                                bin_data_content,
                                &std::collections::HashMap::new(),
                                is_header || topbottom_offset_stops_at_origin(shape.common()),
                                None,
                            );
                        }
                    }
                }
                // 텍스트도 함께 렌더링 (TAC 도형 경로는 위에서 이미 문단을 레이아웃함)
                if !has_tac_shape && !para.text.is_empty() {
                    let comp = self.compose_header_footer_paragraph(para, page_number, styles);
                    y_offset = self.layout_paragraph(
                        tree,
                        area_node,
                        para,
                        Some(&comp),
                        styles,
                        area,
                        y_offset,
                        0,
                        usize::MAX - i,
                        None,
                        None, // 머리말/꼬리말 컨텍스트 — wrap zone 무관
                    );
                } else if !has_tac_shape {
                    // 떠 있는 도형만 든 빈 문단도 자기 줄을 차지한다.
                    y_offset += stored_line_step_before_next(hf_paragraphs, i)
                        .map_or(0.0, |step| hwpunit_to_px(step, self.dpi));
                }
            } else {
                // 일반 텍스트 문단 레이아웃 (필드 마커 치환 포함)
                let comp = self.compose_header_footer_paragraph(para, page_number, styles);
                y_offset = self.layout_paragraph(
                    tree,
                    area_node,
                    para,
                    Some(&comp),
                    styles,
                    area,
                    y_offset,
                    0,
                    usize::MAX - i,
                    None,
                    None, // 머리말/꼬리말 컨텍스트 — wrap zone 무관
                );
            }
            // 표/그림과 함께 있는 부동 도형도 같은 머리말·꼬리말 문단의 컨트롤이다.
            // 표 전진 뒤의 커서를 새 앵커로 쓰지 않고 원래 문단 원점을 소비한다.
            if has_shape && (has_table || has_picture) {
                if let Some(shapes) = placed_shapes {
                    area_node.children.append(shapes);
                    continue;
                }
                // 종이 기준 개체와 같은 칠 순서(배치 평면, z-order, 문서 순서)로 그린다.
                // 청주시 택시총량제 보고서 머리말: 장 번호 글상자(z 232)가 `chapter`
                // 글상자(z 231) 위에 칠해진다.
                let mut shape_indices: Vec<usize> = para
                    .controls
                    .iter()
                    .enumerate()
                    .filter_map(|(ci, control)| match control {
                        Control::Shape(shape)
                            if !shape.common().treat_as_char || (has_picture && !has_table) =>
                        {
                            Some(ci)
                        }
                        _ => None,
                    })
                    .collect();
                shape_indices.sort_by_key(|&ci| match &para.controls[ci] {
                    Control::Shape(shape) => (
                        Self::render_layer_plane(Some(shape.common().text_wrap)),
                        shape.common().z_order,
                    ),
                    _ => (0, 0),
                });
                for ci in shape_indices {
                    if let Control::Shape(shape) = &para.controls[ci] {
                        // 문단 기준 세로 오프셋은 앵커 줄이 놓인 자리에서 잰다(#8435·#9396).
                        // 자리차지 표가 그 줄을 밀었으면 그 거리를 오프셋에 접어 문단 원점에서
                        // 잰다. '쪽 영역 안으로 제한'인 개체의 음수 클램프는 접은 값에 걸려
                        // 문단 위끝 아래에 머문다(exam_science 짝수 머리말 −3685 + 줄 3685 = 0).
                        let common = shape.common();
                        // 쪽·종이 기준과 아래 정렬은 별도 기준 원점 및 오프셋 부호를 쓴다.
                        let folded = (common.vert_rel_to == VertRelTo::Para
                            && matches!(common.vert_align, VertAlign::Top | VertAlign::Inside))
                        .then(|| header_footer_anchor_line_offset_hu(para, ci))
                        .flatten()
                        .filter(|hu| *hu != 0)
                        .and_then(|hu| signed_hwpunit(common.vertical_offset).checked_add(hu))
                        .map(|offset| {
                            let mut paragraphs = hf_paragraphs.to_vec();
                            if let Some(Control::Shape(shape)) = paragraphs[i].controls.get_mut(ci)
                            {
                                shape.common_mut().vertical_offset = offset as u32;
                            }
                            paragraphs
                        });
                        self.layout_shape(
                            tree,
                            area_node,
                            folded.as_deref().unwrap_or(hf_paragraphs),
                            i,
                            ci,
                            if common.treat_as_char { usize::MAX } else { 0 },
                            styles,
                            area,
                            &frame,
                            &frame,
                            paragraph_origin_y,
                            Alignment::Left,
                            bin_data_content,
                            &std::collections::HashMap::new(),
                            // '쪽 영역 안으로 제한'이 꺼진 개체는 음수 오프셋대로 올라간다.
                            is_header && shape.common().flow_with_text
                                || topbottom_offset_stops_at_origin(shape.common()),
                            None,
                        );
                    }
                }
            }
            // 한컴은 머리말·꼬리말 틀을 넘친 문단도 본문 위에 겹쳐 그린다. 넘친 문단을 버리지 않는다.
        }
        let local_composed: Vec<_> = hf_paragraphs
            .iter()
            .map(|para| self.compose_header_footer_paragraph(para, page_number, styles))
            .collect();
        // 이미지 편집 주소의 센티널은 유지하고 장식 연결의 문단 번호만 로컬화한다.
        for range in self.para_border_ranges.borrow_mut().iter_mut() {
            if let Some(index) = usize::MAX
                .checked_sub(range.9)
                .filter(|index| *index < hf_paragraphs.len())
            {
                range.9 = index;
            }
        }
        self.render_para_border_groups(
            tree,
            &local_composed,
            area_node,
            styles,
            area,
            bin_data_content,
            paragraph_background_index,
        );
        *self.para_border_ranges.borrow_mut() = parent_border_ranges;
        self.border_box_override.set(parent_border_override);
        occupied_bottom
    }

    /// 자리차지 도형을 원래 문단 원점에 한 번 배치한다. 그 바깥 상자를 재조판
    /// 줄의 배제 띠로 쓰고, 같은 노드를 기존 그리기 순서에 돌려준다.
    #[allow(clippy::too_many_arguments)]
    fn reflow_header_footer_bands(
        &self,
        tree: &mut PageLayoutContext,
        parent: &mut RenderNode,
        paragraphs: &[Paragraph],
        index: usize,
        styles: &ResolvedStyleSet,
        area: &LayoutRect,
        frame: &LayoutRect,
        y: f64,
        bin_data_content: &[BinDataContent],
        is_header: bool,
    ) -> (Paragraph, Vec<RenderNode>) {
        let mut para = paragraphs[index].clone();
        let first_node = parent.children.len();
        let hu = |px| px_to_hwpunit(px, self.dpi);
        let px = |hu| hwpunit_to_px(hu, self.dpi);
        let horizontal = hu(area.x)..hu(area.x + area.width);
        let mut exclusions = Vec::new();
        for (ci, control) in para.controls.iter().enumerate() {
            let Control::Shape(shape) = control else {
                continue;
            };
            let first_shape_node = parent.children.len();
            self.layout_shape(
                tree,
                parent,
                paragraphs,
                index,
                ci,
                0,
                styles,
                area,
                frame,
                frame,
                y,
                Alignment::Left,
                bin_data_content,
                &std::collections::HashMap::new(),
                is_header,
                None,
            );
            if header_footer_topbottom_band(control) {
                let margin = &shape.common().margin;
                for node in &parent.children[first_shape_node..] {
                    let bbox = node.bbox;
                    if bbox.width <= 0.0
                        || bbox.height <= 0.0
                        || bbox.x - px(i32::from(margin.left)) >= area.x + area.width
                        || bbox.x + bbox.width + px(i32::from(margin.right)) <= area.x
                    {
                        continue;
                    }
                    exclusions.push(FrameExclusion {
                        horizontal: horizontal.clone(),
                        vertical: hu(bbox.y - area.y - px(i32::from(margin.top)))
                            ..hu(bbox.y + bbox.height - area.y + px(i32::from(margin.bottom))),
                        policy: FrameExclusionPolicy::BothSides,
                    });
                }
            }
        }
        if !exclusions.is_empty() {
            let origin = hu(y - area.y);
            let mut text_frame = LayoutFrame::new(horizontal, origin, exclusions);
            let mut carry = 0_i32;
            for line in &mut para.line_segs {
                let original_top = origin
                    .saturating_add(line.vertical_pos)
                    .saturating_add(carry);
                text_frame.top = original_top;
                text_frame.carve(line.line_height);
                line.vertical_pos = text_frame.top;
                carry = carry.saturating_add(text_frame.top.saturating_sub(original_top));
            }
        }
        (para, parent.children.split_off(first_node))
    }

    /// 줄을 다시 나눠야 하는 TAC 표는 본문과 같은 상자·줄 소속·점유 결과를 사용한다.
    /// 누름틀 경계는 폭을 차지하지 않고 입력된 글자는 본문 폭을 쓴다. 쪽 번호 치환과
    /// 그림·도형의 머리말 전용 주소는 각자의 기존 소비 경로에 남긴다.
    fn header_footer_inline_table_plan(
        &self,
        para: &Paragraph,
        para_index: usize,
        styles: &ResolvedStyleSet,
        area: &LayoutRect,
        y: f64,
    ) -> Option<(
        crate::renderer::inline_flow::InlineFlowPlan,
        Vec<MeasuredTable>,
    )> {
        let reflow = crate::renderer::para_has_no_stored_line_segs(para)
            || para.stored_text_partition_is_dirty()
            || para.stored_rows_include_hidden_guide();
        if !reflow
            || para
                .text
                .chars()
                .any(|ch| matches!(ch, '\u{0015}' | '\u{0016}' | '\u{0017}'))
            || !para.controls.iter().all(|control| {
                matches!(control, Control::Table(table) if table.common.treat_as_char)
                    || matches!(control, Control::Field(field) if field.field_type == crate::model::control::FieldType::ClickHere)
                    || matches!(
                        control,
                        Control::SectionDef(_)
                            | Control::ColumnDef(_)
                            | Control::PageNumberPos(_)
                            | Control::PageNumCtrl(_)
                    )
            })
        {
            return None;
        }
        let style = styles.para_styles.get(para.para_shape_id as usize)?;
        let profile = self.profile.get();
        let measurer = crate::renderer::height_measurer::HeightMeasurer::new(self.dpi)
            .with_stored_geometry_policy(profile.stored_geometry_policy())
            .with_native_hwp5(profile.hwp5_stored_pagination_layout())
            .with_hwpx_stored_layout(profile.hwpx_stored_layout())
            .with_session_edited(profile.session_edited());
        let measured: Vec<_> = para
            .controls
            .iter()
            .enumerate()
            .filter_map(|(index, control)| match control {
                Control::Table(table) => {
                    Some(measurer.measure_table(table, para_index, index, styles))
                }
                _ => None,
            })
            .collect();
        let container = LayoutRect {
            x: area.x + style.margin_left,
            width: area.width - style.margin_left - style.margin_right,
            ..*area
        };
        let (body_x, body_y, body_width, body_height) = self.current_body_area.get();
        let body = LayoutRect {
            x: body_x,
            y: body_y,
            width: body_width,
            height: body_height,
        };
        let paper = LayoutRect {
            x: 0.0,
            y: 0.0,
            width: self.current_paper_width.get(),
            height: self.current_page_height.get(),
        };
        let frame = crate::renderer::float_placement::ObjectPlacementFrame {
            container: &container,
            column: area,
            body: &body,
            paper: &paper,
            paragraph_y: y,
            alignment: style.alignment,
            dpi: self.dpi,
            page_number: self.current_page_number.get(),
        };
        let mut plan =
            crate::renderer::inline_flow::plan(para, para_index, styles, &measured, &frame, &[])?;
        plan.relative_to(area.x, area.y);
        Some((plan, measured))
    }

    /// 머리말·꼬리말 안 용지·쪽 기준 개체를 재는 틀.
    ///
    /// 한/글은 머리말·꼬리말에 놓인 개체의 용지·쪽 기준 오프셋을 물리 용지나 본문
    /// 영역이 아니라 그 머리말·꼬리말 틀에서 잰다(그림은 #6608). 틀은 본문 왼쪽 끝·
    /// 본문 폭, 세로는 머리말이면 위 여백에서 머리말 여백까지, 꼬리말이면 본문
    /// 아래끝에서 꼬리말 여백까지다.
    ///
    /// `footer_area` 는 본문 아래끝부터 아래 여백까지 품는다(쪽 계산이 쓰는 rect 라
    /// 그대로 둔다). 꼬리말 틀의 높이는 `build_footer` 의 `margin_footer` 와 같은
    /// 관용구로 되찾는다 — 아래 정렬 개체가 아래 여백 끝까지 내려가지 않게.
    pub(super) fn header_footer_frame(&self, area: &LayoutRect, is_header: bool) -> LayoutRect {
        if is_header {
            return *area;
        }
        let page_height = self.current_page_height.get();
        if page_height <= 0.0 {
            return *area;
        }
        LayoutRect {
            height: (page_height - (area.y + area.height)).max(0.0),
            ..*area
        }
    }

    /// 머리말·꼬리말에 직접 놓인 용지·쪽 기준 부동 표의 원점 `(x, 위끝)`.
    ///
    /// `layout_table` 은 이 표를 본문 표처럼 용지 원점에서 재어, 위 여백만큼 위로
    /// 올린 머리말 표(용지 기준 세로 −위 여백)를 쪽 위로 내보내 잘랐고, 꼬리말 표는
    /// 쪽 맨 위(용지)·본문 위끝(쪽)·용지 오른쪽 아래 구석(아래·오른쪽 정렬)에 그렸다.
    /// 한/글 2024 PDF 실측: 글앞으로·자리차지·글뒤로·어울림 넷 모두 틀 원점이다.
    /// 정렬과 바깥 여백은 본문의 쪽·종이 기준 표와 같은 식이고(가로
    /// `compute_table_x_position`, 세로 `absolute_table_vertical_geometry`) 기준만
    /// `header_footer_frame` 이다. 문단·단 기준 가로는 종전 경로가 이미 머리말·꼬리말
    /// 영역(`table_area`) 안에서 풀므로 `None` 으로 남긴다.
    pub(super) fn header_footer_table_frame_origin(
        &self,
        table: &crate::model::table::Table,
        frame: &LayoutRect,
        paragraph_y: f64,
    ) -> Option<(Option<f64>, f64)> {
        if !table.common.treat_as_char
            && table.common.vert_rel_to == VertRelTo::Para
            && table.common.vert_align == VertAlign::Top
            && table.common.text_wrap == TextWrap::TopAndBottom
        {
            // 본문 수용 계획이 없는 머리말·꼬리말도 문단 원점에서 바깥 상자를 연다.
            // 가로 여백은 compute_table_x_position이 소비하므로 다시 더하지 않는다.
            // '쪽 영역 안으로 제한'이 꺼진 표는 음수 오프셋도 그대로 쓴다 — 머리말 틀
            // 위로 올라간다(청주시 택시총량제 보고서 머리말 표 −1002 HU).
            let lead = if table.common.flow_with_text {
                crate::renderer::float_placement::topbottom_flow_vertical_offset_hu(&table.common)
            } else {
                signed_hwpunit(table.common.vertical_offset)
            };
            return Some((
                None,
                paragraph_y + hwpunit_to_px(lead + i32::from(table.outer_margin_top), self.dpi),
            ));
        }
        if table.common.treat_as_char
            || !matches!(table.common.vert_rel_to, VertRelTo::Paper | VertRelTo::Page)
        {
            return None;
        }
        let width = hwpunit_to_px(signed_hwpunit(table.common.width).max(0), self.dpi);
        let height = hwpunit_to_px(signed_hwpunit(table.common.height).max(0), self.dpi);
        let x = match table.common.horz_rel_to {
            HorzRelTo::Paper | HorzRelTo::Page => {
                let h_offset =
                    hwpunit_to_px(signed_hwpunit(table.common.horizontal_offset), self.dpi);
                let slack = (frame.width - width).max(0.0);
                Some(
                    match table
                        .common
                        .horz_align
                        .on_page(self.current_page_number.get())
                    {
                        HorzAlign::Left | HorzAlign::Inside => frame.x + h_offset,
                        HorzAlign::Center => frame.x + slack / 2.0 + h_offset,
                        HorzAlign::Right | HorzAlign::Outside => frame.x + slack - h_offset,
                    },
                )
            }
            HorzRelTo::Column | HorzRelTo::Para => None,
        };
        let (top, _) = crate::renderer::float_placement::absolute_table_vertical_geometry(
            table,
            frame.y,
            frame.height,
            height,
            self.dpi,
        );
        Some((x, top))
    }
}

/// 문단 기준 자리차지 그림 하나가 저장 줄을 자기 바깥 상자만큼 밀어낸 문단이면
/// `(띠 높이, 줄 높이 + 줄 간격)`(HU)을 돌려준다.
///
/// 머리말·꼬리말의 저장 줄 `vpos` 는 틀 원점부터 누적된다. 앞 문단의 끝 줄이 닫힌
/// 자리에서 이 문단의 줄이 정확히 그림 바깥 상자 높이만큼 더 내려가 있으면, 한/글은
/// 그림을 문단 원점에 놓고 줄을 그 아래에 둔 것이다(HACCP 보고서 꼬리말: 그림 1410HU,
/// 세로 오프셋 -1146HU, 줄 vpos 1410).
fn stored_picture_band_line(paragraphs: &[Paragraph], index: usize) -> Option<(i32, i32)> {
    let para = paragraphs.get(index)?;
    let [line] = para.line_segs.as_slice() else {
        return None;
    };
    let mut pictures = para.controls.iter().filter_map(|control| match control {
        Control::Picture(picture) => Some(Some(picture)),
        Control::Table(_) | Control::Shape(_) => Some(None),
        _ => None,
    });
    let picture = pictures.next()??;
    if pictures.next().is_some() {
        return None;
    }
    let common = &picture.common;
    if common.treat_as_char
        || !common.flow_with_text
        || common.text_wrap != TextWrap::TopAndBottom
        || common.vert_rel_to != VertRelTo::Para
        || common.vert_align != VertAlign::Top
    {
        return None;
    }
    let expected_vpos = match index.checked_sub(1) {
        Some(previous) => {
            let last = paragraphs.get(previous)?.line_segs.last()?;
            last.vertical_pos
                .checked_add(last.line_height)?
                .checked_add(last.line_spacing)?
        }
        None => 0,
    };
    let band = signed_hwpunit(common.height)
        .checked_add(i32::from(common.margin.top))?
        .checked_add(i32::from(common.margin.bottom))?;
    let advance = line.line_height.checked_add(line.line_spacing)?;
    (band > 0 && line.vertical_pos.checked_sub(expected_vpos)? == band).then_some((band, advance))
}

/// 아래 정렬 꼬리말의 첫 그림이 글 뒤에 있고 뒤따르는 공백 줄이 연속된 저장 줄
/// 사다리를 이룬다면 줄 진행은 그림 높이와 무관하다. 그림까지 줄 상자 안에 닫히는
/// 경우만 사용한다. 그림 원점의 부호 있는 오프셋과 꼬리말 아래 정렬은 그대로 둔다.
fn stored_footer_overlay_advance_hu(paragraphs: &[Paragraph], band_height_hu: u32) -> Option<i32> {
    let host = paragraphs.first()?;
    let [Control::Picture(pic)] = host.controls.as_slice() else {
        return None;
    };
    let c = &pic.common;
    if paragraphs.len() < 2
        || c.treat_as_char
        || c.text_wrap != TextWrap::BehindText
        || c.vert_rel_to != VertRelTo::Paper
        || c.vert_align != VertAlign::Top
        || pic.caption.is_some()
        || paragraphs.iter().skip(1).any(|p| !p.controls.is_empty())
    {
        return None;
    }
    let mut expected = 0;
    let mut bottom = 0;
    for p in paragraphs {
        let [line] = p.line_segs.as_slice() else {
            return None;
        };
        if para_has_visible_text(p)
            || line.vertical_pos != expected
            || line.line_height <= 0
            || line.line_spacing < 0
        {
            return None;
        }
        bottom = expected.checked_add(line.line_height)?;
        expected = bottom.checked_add(line.line_spacing)?;
    }
    let offset = signed_hwpunit(c.vertical_offset);
    let picture_bottom = offset.checked_add(i32::try_from(c.height).ok()?)?;
    (picture_bottom > 0 && picture_bottom <= bottom && bottom as u32 <= band_height_hu)
        .then_some(paragraphs[1].line_segs[0].vertical_pos)
}

/// 한 줄짜리 빈 문단 바로 뒤에서 다음 문단의 저장 줄이 시작하면 그 전진량(HU)을 돌려준다
/// (문서 #592 꼬리말: 선만 든 첫 문단 0 + 900 − 92 = 둘째 문단 808).
fn stored_line_step_before_next(paragraphs: &[Paragraph], index: usize) -> Option<i32> {
    let [line] = paragraphs.get(index)?.line_segs.as_slice() else {
        return None;
    };
    let next = paragraphs.get(index + 1)?.line_segs.first()?;
    let step = line.line_height.checked_add(line.line_spacing)?;
    (step > 0 && line.vertical_pos.checked_add(step)? == next.vertical_pos).then_some(step)
}

/// '쪽 영역 안으로 제한'인 자리차지 도형의 음수 세로 오프셋은 꼬리말에서도 문단 원점 위로
/// 올라가지 않는다. 본문·셀과 같은 규칙이다(문서 #862 꼬리말 굵은 선 −850: 한/글 2020 Print 는
/// 문단 원점에 두고, 저장 줄도 그 선 아래 300에서 시작한다. 질병관리청 보도자료 꼬리말: 오프셋 −5198,
/// 첫 줄 vpos 5198).
fn topbottom_offset_stops_at_origin(common: &crate::model::shape::CommonObjAttr) -> bool {
    crate::renderer::float_placement::body_para_topbottom_vertical_offset_hu(common)
        != signed_hwpunit(common.vertical_offset)
}

/// 저장 줄을 다시 만드는 문단에서 자리차지 사각형의 바깥 상자가 차지하는 띠.
fn header_footer_topbottom_band(control: &Control) -> bool {
    let Control::Shape(shape) = control else {
        return false;
    };
    let common = shape.common();
    !common.treat_as_char
        && common.text_wrap == TextWrap::TopAndBottom
        && common.vert_rel_to == VertRelTo::Para
        && matches!(common.vert_align, VertAlign::Top | VertAlign::Inside)
        && matches!(shape.as_ref(), ShapeObject::Rectangle(_))
        && shape
            .drawing()
            .is_some_and(|drawing| drawing.text_box.is_none())
        && crate::renderer::composer::shape_caption_for_layout(shape).is_none()
}

/// 머리말·꼬리말 문단 안 앵커 줄의 위끝(문단 원점 기준 HWPUNIT). 첫 줄에 앵커된 문단 기준
/// 위쪽 정렬 자리차지 표·그림·도형이 첫 줄을 자기 띠 아래로 민 저장 사다리에서, 문단 원점은
/// `첫 줄 vpos − 띠` 이고 앵커 줄은 그 아래에 있다. 청주시 택시총량제 보고서 머리말:
/// 표 오프셋 −1736 + 바깥 위 141 + 높이 3788 + 바깥 아래 141 = 첫 줄 vpos 2334.
/// 같은 줄의 글 앞 글상자(오프셋 −3248)는 한/글 2020 Print 에서 원점 + 2334 − 3248 에 놓인다.
/// 저장 줄이 없거나 띠가 저장 사다리와 맞지 않거나, 개체 자신이 띠를 이루면 `None` 이다
/// (문단 원점을 쓴다. #7910 꼬리말 자리차지 사각형).
fn header_footer_anchor_line_offset_hu(para: &Paragraph, control_index: usize) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    let first = para.line_segs.first()?;
    if para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para
            .line_segs
            .iter()
            .any(|ls| ls.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let mut band: Option<i64> = None;
    for (index, control) in para.controls.iter().enumerate() {
        let (common, top, bottom) = match control {
            Control::Table(table) => (
                &table.common,
                i64::from(table.outer_margin_top),
                i64::from(table.outer_margin_bottom),
            ),
            Control::Picture(picture) if picture.caption.is_none() => (
                &picture.common,
                i64::from(picture.common.margin.top),
                i64::from(picture.common.margin.bottom),
            ),
            Control::Shape(shape)
                if crate::renderer::composer::shape_caption_for_layout(shape).is_none() =>
            {
                let common = shape.common();
                (
                    common,
                    i64::from(common.margin.top),
                    i64::from(common.margin.bottom),
                )
            }
            _ => continue,
        };
        if common.treat_as_char
            || common.text_wrap != TextWrap::TopAndBottom
            || common.vert_rel_to != VertRelTo::Para
            || common.vert_align != VertAlign::Top
            || crate::renderer::layout::control_line_seg_index(para, index) != Some(0)
        {
            continue;
        }
        let offset = if common.flow_with_text {
            crate::renderer::float_placement::topbottom_flow_vertical_offset_hu(common)
        } else {
            signed_hwpunit(common.vertical_offset)
        };
        if index == control_index {
            // 띠를 이루는 개체 자신은 문단 원점에서 잰다 — 앵커 줄은 그 띠가 민 결과다.
            return None;
        }
        let frame = i64::from(offset) + top + bottom + i64::from(common.height);
        band = Some(band.map_or(frame, |b| b.max(frame)));
    }
    let band = band.filter(|b| *b > 0)?;
    let origin = i64::from(first.vertical_pos) - band;
    if origin < 0 {
        return None;
    }
    let line = crate::renderer::layout::control_line_seg_index(para, control_index)
        .and_then(|index| para.line_segs.get(index))
        .unwrap_or(first);
    i32::try_from(i64::from(line.vertical_pos) - origin).ok()
}

/// 머리말·꼬리말 문단 `index` 의 다음 문단이 저장한 문단 상단(위 간격 제외, 목록 원점 기준).
/// 첫 문단부터 다음 문단까지 저장 줄이 이어지고 위치가 앞으로만 갈 때만 읽는다.
fn stored_successor_top_hu(
    paragraphs: &[Paragraph],
    index: usize,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i32> {
    let run = paragraphs.get(..=index + 1)?;
    let mut end = 0i32;
    for para in run {
        let (first, last) = (para.line_segs.first()?, para.line_segs.last()?);
        if first.vertical_pos < end || last.vertical_pos < first.vertical_pos {
            return None;
        }
        end = last.vertical_pos.saturating_add(last.line_height);
    }
    let next = run.last()?;
    let before = styles
        .para_styles
        .get(next.para_shape_id as usize)
        .map_or(0, |style| {
            crate::renderer::px_to_hwpunit(style.spacing_before, dpi)
        });
    Some(next.line_segs.first()?.vertical_pos.saturating_sub(before))
}
