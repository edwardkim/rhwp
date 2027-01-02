// 같은 layout 모듈에서 개체 소유와 최종 표시 원점을 처리한다.

/// 같은 쪽에 그린 첫 저장 줄의 위끝. 문단 원점에는 표를 배치할 때 소비한
/// 문단 앞 간격(#7203)이 없을 수 있다. 첫 줄을 혼자 차지한 표의 확정 좌표에서
/// 바깥 위 여백만 되짚어 후속 그림의 저장 줄 차이(#8441)를 적용한다.
fn placed_first_tac_table_line_y(
    tree: &PageLayoutContext,
    para: &Paragraph,
    section_index: usize,
    para_index: usize,
    picture_index: usize,
    dpi: f64,
) -> Option<f64> {
    let (ci, control) = para
        .controls
        .iter()
        .take(picture_index)
        .enumerate()
        .find(|(_, control)| control.is_treat_as_char_object())?;
    let Control::Table(table) = control else {
        return None;
    };
    if table.caption.is_some() {
        return None;
    }
    let (0, _) = crate::renderer::composer::stored_owned_tac_line(para, ci)? else {
        return None;
    };
    let (_, top) = tree.get_inline_shape_position(section_index, para_index, ci, None)?;
    Some(top - hwpunit_to_px(i32::from(table.outer_margin_top), dpi))
}

/// 글자 없는 host 의 저장 줄에서 다음 문단까지의 저장 거리가 개체 점유 높이 이상이고,
/// 현재 커서가 이미 그만큼 내려왔는가. 저장 좌표로 확인되지 않으면 `false` 다.
/// 다음 문단의 저장 줄은 그 문단 앞 간격 아래에서 시작하므로, 앞 간격을 뺀 문단 원점까지
/// 내려온 커서도 같은 증거다.
fn stored_successor_clears_object_band(
    para: &Paragraph,
    successor: Option<&Paragraph>,
    successor_before: f64,
    consumed: f64,
    band: f64,
    dpi: f64,
) -> bool {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let (Some(next), [host]) = (successor, para.line_segs.as_slice()) else {
        return false;
    };
    let Some(first) = next.line_segs.first() else {
        return false;
    };
    if para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
        || para.controls.len() != 1
        || next.column_type != ColumnBreakType::None
        || [para, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        || (host.tag | first.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || first.vertical_pos <= host.vertical_pos
    {
        return false;
    }
    let unit = dpi / 7200.0;
    let stored = hwpunit_to_px(first.vertical_pos - host.vertical_pos, dpi);
    [stored, stored - successor_before.max(0.0)]
        .into_iter()
        .any(|origin| origin + unit >= band && (consumed - origin).abs() <= unit)
}

/// `first` 뒤에 방금 그린 그림을 같은 문단의 앞 자리차지 그림 아래로 내릴 거리(px).
///
/// 겹침을 허용하지 않는 문단 기준 자리차지 그림은 서로의 띠를 비켜 선다. 저장 오프셋이
/// 같은 자리를 가리켜도 한/글은 뒤 그림을 앞 그림 바로 아래에 놓는다. 문서 #806 47~64쪽
/// 문단 675: 그림 37장의 저장 오프셋이 모두 0 이하인데 인쇄본은 쪽마다 두 장을 본문 위끝과
/// 그 424.7px 아래에 놓는다. 앞 그림이 없는 쪽이거나 가로로 비켜 있으면 0 이다.
fn coanchored_picture_stack_shift(
    children: &[RenderNode],
    first: usize,
    para: &Paragraph,
    section_index: usize,
    para_index: usize,
    control_index: usize,
    dpi: f64,
) -> f64 {
    let stacks = |ci: usize| match para.controls.get(ci) {
        Some(Control::Picture(pic))
            if !pic.common.treat_as_char
                && !pic.common.allow_overlap
                && pic.caption.is_none()
                && pic.common.text_wrap == TextWrap::TopAndBottom
                && pic.common.vert_rel_to == VertRelTo::Para =>
        {
            Some(pic)
        }
        _ => None,
    };
    let owner = |node: &RenderNode| match &node.node_type {
        RenderNodeType::Image(image)
            if image.section_index == Some(section_index)
                && image.para_index == Some(para_index) =>
        {
            image.control_index
        }
        _ => None,
    };
    let Some(current) = stacks(control_index) else {
        return 0.0;
    };
    let Some(own) = children[first..]
        .iter()
        .find(|node| owner(node) == Some(control_index))
        .map(|node| &node.bbox)
    else {
        return 0.0;
    };
    let top = own.y - hwpunit_to_px(i32::from(current.common.margin.top), dpi);
    let bottom = own.y + own.height;
    // 컨트롤 순서는 세로 위치 순서와 다를 수 있다. 띄어 놓은 두 그림 사이의
    // 빈 공간은 점유하지 않는다. 한 그림을 피한 뒤 다음 그림과 겹치면 다시 내린다.
    let mut bands: Vec<_> = children[..first]
        .iter()
        .filter_map(|node| {
            let sibling = stacks(owner(node).filter(|ci| *ci < control_index)?)?;
            let overlaps = node.bbox.x < own.x + own.width - 0.5
                && own.x < node.bbox.x + node.bbox.width - 0.5;
            let end = node.bbox.y
                + node.bbox.height
                + hwpunit_to_px(i32::from(sibling.common.margin.bottom), dpi);
            overlaps.then_some((node.bbox.y, end))
        })
        .collect();
    bands.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut shift = 0.0;
    for (start, end) in bands {
        if start + 0.5 >= bottom + shift {
            break;
        }
        if top + shift + 0.5 < end {
            shift = end - top;
        }
    }
    shift
}

/// 글이 있는 host 줄을 덮고 시작한 차트의 끝에 다음 문단이 그대로 저장돼 있으면 그 끝을 준다.
/// 개체 띠는 host 줄 원점에서 재므로, 이미 전진한 host 줄을 띠 위에 다시 더하지 않는다
/// (문서 #655 27쪽: 다음 문단 30442 = host 11844 + 오프셋 1502 + 차트 17096).
fn stored_successor_at_object_end(
    para: &Paragraph,
    successor: Option<&Paragraph>,
    host_y: f64,
    occupied_bottom: f64,
    dpi: f64,
) -> Option<f64> {
    use crate::model::paragraph::{ColumnBreakType, LineSeg};
    let (next, [host]) = (successor?, para.line_segs.as_slice()) else {
        return None;
    };
    let first = next.line_segs.first()?;
    if para.controls.len() != 1
        || next.column_type != ColumnBreakType::None
        || [para, next]
            .iter()
            .any(|p| p.stored_text_partition_is_dirty() || p.cell_format_vpos_dirty)
        || (host.tag | first.tag) & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
        || first.vertical_pos <= host.vertical_pos
    {
        return None;
    }
    let end = host_y + hwpunit_to_px(first.vertical_pos - host.vertical_pos, dpi);
    ((end - occupied_bottom).abs() <= dpi / 7200.0).then_some(end)
}

impl LayoutEngine {
    /// Shape PageItem 레이아웃 (layout_column_item에서 분리)
    #[allow(clippy::too_many_arguments)]
    fn layout_shape_item(
        &self,
        tree: &mut PageLayoutContext,
        col_node: &mut RenderNode,
        paper_images: &mut Vec<RenderNode>,
        para_start_y: &mut std::collections::HashMap<usize, f64>,
        // [Task #1151 v9 결함 D] sibling TAC picture 가로 분배 cursor state.
        para_inline_state: &mut std::collections::HashMap<
            usize,
            super::layout::paragraph_layout::ParaInlineState,
        >,
        para_index: usize,
        control_index: usize,
        ctx: &ColumnItemCtx,
        y_offset: f64,
    ) -> f64 {
        if ctx.inline_flow_plans.get(&para_index).is_some_and(|plan| {
            plan.floating_shapes
                .iter()
                .any(|item| item.control == control_index)
        }) {
            return y_offset;
        }
        let ColumnItemCtx {
            page_content,
            paragraphs,
            composed,
            styles,
            bin_data_content,
            layout,
            col_area,
            wrap_anchors,
            ..
        } = ctx;
        // Task #402: 같은 paragraph 안에 TAC 컨트롤(표/그림/도형) 2개 이상이 서로 다른 line에
        // 배치된 경우, 두 번째 이후의 그림은 paragraph 시작 y가 아니라 진행된 y_offset
        // (선행 TAC 후속 위치)에 그려져야 표와 겹치지 않는다. control_index 이전에 같은
        // paragraph의 TAC 컨트롤이 있고 y_offset이 기존 등록값보다 진행됐으면 갱신한다.
        //
        // [Task #1151 v9 결함 D] sibling TAC picture 만 있는 경우 (= 가로 분배 시나리오) 는
        // para_start_y 갱신 X — picture 의 y 는 line_top_y 로 동일 유지. has_prior_tac 의
        // 종류를 Table/Shape vs Picture 로 분리하여 picture-only 시퀀스에서 y 진행을 차단.
        let has_prior_non_picture_tac = paragraphs
            .get(para_index)
            .map(|p| {
                p.controls.iter().take(control_index).any(|c| match c {
                    Control::Table(t) => t.common.treat_as_char,
                    Control::Shape(s) => s.common().treat_as_char,
                    _ => false,
                })
            })
            .unwrap_or(false);
        let has_prior_tac_picture = paragraphs
            .get(para_index)
            .map(|p| {
                p.controls.iter().take(control_index).any(|c| match c {
                    Control::Picture(p) => p.common.treat_as_char,
                    _ => false,
                })
            })
            .unwrap_or(false);
        let current_is_tac = paragraphs
            .get(para_index)
            .and_then(|para| para.controls.get(control_index))
            .is_some_and(|control| match control {
                Control::Table(table) => table.common.treat_as_char,
                Control::Picture(picture) => picture.common.treat_as_char,
                Control::Shape(shape) => shape.common().treat_as_char,
                _ => false,
            });
        // [#8441] 앞 TAC 항목이 이 쪽에 남긴 문단 원점과 자기 저장 줄 사다리로 그림 줄 위치를
        // 정한다. 아래 원점 갱신 뒤에는 그 원점이 이미 앞 줄을 지나 있어 쓸 수 없다.
        let stored_tac_picture_line_y = paragraphs
            .get(para_index)
            .filter(|para| {
                has_prior_non_picture_tac
                    && matches!(para.controls.get(control_index),
                        Some(Control::Picture(picture)) if picture.common.treat_as_char)
            })
            .and_then(|para| {
                let offset = stored_tac_picture_line_offset_hu(para, control_index)?;
                let origin = *para_start_y.get(&para_index)?;
                let first_line_y = placed_first_tac_table_line_y(
                    tree,
                    para,
                    page_content.section_index,
                    para_index,
                    control_index,
                    self.dpi,
                )
                .unwrap_or(origin);
                Some(first_line_y + hwpunit_to_px(offset, self.dpi))
            });
        if has_prior_non_picture_tac && current_is_tac {
            // 현재 개체와 선행 Table/Shape가 모두 TAC인 경우에만 진행된 흐름을 쓴다.
            // 떠 있는 후속 개체는 이 흐름을 소비하지 않는다. 문단 원점을 뒤 줄 끝으로
            // 덮으면 공유한 저장 앵커 delta를 올바르지 않은 기준에 더하게 된다.
            let needs_update = para_start_y
                .get(&para_index)
                .map(|&existing| y_offset > existing + 1.0)
                .unwrap_or(true);
            if needs_update {
                para_start_y.insert(para_index, y_offset);
            }
        } else if !has_prior_tac_picture {
            // 첫 picture (선행 TAC picture 도 Table/Shape 도 없음): paragraph 시작 y 등록.
            para_start_y.entry(para_index).or_insert(y_offset);
        }
        // 선행 picture 만 있는 경우 (has_prior_tac_picture && !has_prior_non_picture_tac):
        // para_start_y 의 기존 값 유지 — 가로 분배의 첫 picture y 와 동일.
        let accepted_shape_frame = ctx
            .paragraph_float_placements
            .get(&(para_index, control_index))
            .filter(|frame| {
                frame.flow == super::float_placement::ParagraphFloatFlow::NextLine
                    && paragraphs
                        .get(para_index)
                        .and_then(|para| para.controls.get(control_index))
                        .is_some_and(|control| matches!(control, Control::Shape(_)))
            });
        let y_offset = accepted_shape_frame
            .map(|frame| col_area.y + frame.anchor_y)
            .unwrap_or(y_offset);
        let mut result_y = y_offset;
        if let Some(para) = paragraphs.get(para_index) {
            if let Some(ctrl) = para.controls.get(control_index) {
                if let Control::Picture(pic) = ctrl {
                    if pic.common.treat_as_char {
                        result_y = self.layout_tac_picture_item(
                            tree,
                            col_node,
                            para_start_y,
                            para_inline_state,
                            para,
                            pic,
                            para_index,
                            control_index,
                            ctx,
                            y_offset,
                            stored_tac_picture_line_y,
                        );
                    } else {
                        let is_paper_based = (pic.common.vert_rel_to == VertRelTo::Paper
                            || pic.common.vert_rel_to == VertRelTo::Page)
                            && (pic.common.horz_rel_to == HorzRelTo::Paper
                                || pic.common.horz_rel_to == HorzRelTo::Page);
                        if is_paper_based {
                            let mut temp_parent = RenderNode::new(
                                tree.next_id(),
                                RenderNodeType::Column(0),
                                BoundingBox::new(0.0, 0.0, layout.page_width, layout.page_height),
                            );
                            let paper_area = LayoutRect {
                                x: 0.0,
                                y: 0.0,
                                width: layout.page_width,
                                height: layout.page_height,
                            };
                            let _ = self.layout_body_picture(
                                tree,
                                &mut temp_parent,
                                pic,
                                &paper_area,
                                col_area,
                                &layout.body_area,
                                &paper_area,
                                bin_data_content,
                                styles,
                                Alignment::Left,
                                0.0,
                                page_content.section_index,
                                para_index,
                                control_index,
                                None,
                            );
                            let layer = Self::render_layer_from_common(
                                &pic.common,
                                para_index,
                                control_index,
                            );
                            Self::push_layered_paper_children(
                                paper_images,
                                &mut temp_parent,
                                layer,
                            );
                        } else {
                            let comp = composed.get(para_index);
                            let para_style_id = comp
                                .map(|c| c.para_style_id as usize)
                                .unwrap_or(para.para_shape_id as usize);
                            let para_style = styles.para_styles.get(para_style_id);
                            let alignment =
                                para_style.map(|s| s.alignment).unwrap_or(Alignment::Left);
                            let deferred_page_start_square = wrap_anchors
                                .values()
                                .any(|anchor| anchor.anchor_para_index == para_index)
                                && page_content.column_contents.iter().any(|column| {
                                    matches!(
                                        column.items.first(),
                                        Some(PageItem::Shape {
                                            para_index: item_pi,
                                            control_index: item_ci,
                                        }) if *item_pi == para_index && *item_ci == control_index
                                    ) && deferred_page_start_square_picture_uses_body_top(
                                        column,
                                        0,
                                        paragraphs,
                                        para_index,
                                        control_index,
                                    )
                                });
                            // [#6704] 앵커 문단이 앞 쪽/단에서 이어진 조각이면
                            // `para_start_y` 는 그 문단의 시작이 아니라 이 쪽에서 흐름이
                            // 도달한 자리다. Para 기준 개체는 흐름에서 빠져 있으므로 그
                            // 자리를 쓰면 앞 항목이 흘린 만큼 그대로 내려간다 —
                            // hwp3-sample 7쪽 그림이 +85.6px. 한/글은 넘어온 쪽의 본문
                            // 맨 위를 기준으로 삼는다.
                            //
                            // 본문 흐름은 같은 규칙을 이미 지킨다(layout.rs 의
                            // `PartialParagraph { start_line > 0 }` 분기: "이어지는 partial
                            // paragraph 는 이전 쪽/단에서 시작한 문단의 나머지다"). 여기서는
                            // 그 규칙을 개체 앵커에 연결한다.
                            let page_start_line = ctx
                                .page_content
                                .column_contents
                                .iter()
                                .flat_map(|cc| cc.items.iter())
                                .find_map(|it| match it {
                                    PageItem::PartialParagraph {
                                        para_index: q,
                                        start_line,
                                        ..
                                    } if *q == para_index && *start_line > 0 => Some(*start_line),
                                    _ => None,
                                })
                                .unwrap_or(0);
                            let anchor_starts_on_earlier_page = page_start_line > 0;
                            let para_base_y = if anchor_starts_on_earlier_page {
                                ctx.col_area.y
                            } else {
                                para_start_y.get(&para_index).copied().unwrap_or(y_offset)
                            };
                            if std::env::var("RHWP_5715_DBG").is_ok() {
                                eprintln!(
                                    "[5715] pi={para_index} ci={control_index} base={para_base_y:.1} from_map={} y_off={y_offset:.1}",
                                    para_start_y.contains_key(&para_index)
                                );
                            }
                            let para_base_y = if deferred_page_start_square {
                                // next-page owner의 `vpos=0` narrow band는 새 physical
                                // page의 body top을 가리킨다. layout_body_picture가
                                // para-relative offset을 한 번 적용하므로 source offset을
                                // 여기서 상쇄한다 (#3820 p127 Figure 56).
                                para_base_y
                                    - hwpunit_to_px(pic.common.vertical_offset as i32, self.dpi)
                            } else {
                                para_base_y
                            };
                            // 첫 좁은 줄 대신 control의 실제 소유 줄을 측정과 공유한다.
                            // layout_body_picture는 이 앵커에서 원본 offset을 한 번 적용한다.
                            let pic_y = para_base_y
                                + crate::renderer::float_placement::stored_picture_anchor_delta(
                                    para,
                                    control_index,
                                    col_area.width,
                                    styles,
                                    self.dpi,
                                )
                                .or_else(|| {
                                    // [#9396] 마지막 줄 앵커 그림이 다음 문단을 민 저장 띠는
                                    // 앵커 줄 자리에서 오프셋을 잰다(typeset 쪽 소속과 같은 증거).
                                    crate::renderer::layout::stored_band_after_last_anchor_line_offset_hu(
                                        para,
                                        paragraphs.get(para_index + 1),
                                        &pic.common,
                                        self.dpi,
                                        control_index,
                                    )
                                    .map(|hu| hwpunit_to_px(hu, self.dpi))
                                })
                                .or_else(|| {
                                    // [#8435] 앵커 줄을 자기 아래로 밀어낸 그림은 앞 줄 끝에서
                                    // 오프셋을 잰다. 그림 상자는 위·아래 캡션까지 포함한다
                                    // (07612 52쪽 문단 242: 줄2 끝 31853 + 1200 + 960 = 34013,
                                    // 줄3 vpos 56334, 차이 22321 = 그림 18919 + 캡션 3402).
                                    let caption_hu = crate::renderer::layout::picture_vertical_caption_hu(
                                        pic, self.dpi,
                                    );
                                    crate::renderer::layout::stored_pushed_anchor_line_offset_hu(
                                        para,
                                        &pic.common,
                                        i64::from(pic.common.margin.top)
                                            + i64::from(pic.common.margin.bottom)
                                            + caption_hu,
                                        control_index,
                                    )
                                    .map(|hu| hwpunit_to_px(hu, self.dpi))
                                })
                                .or_else(|| {
                                    // 글 앞·뒤 그림도 달린 줄에서 오프셋을 잰다(문서 이슈 #827).
                                    crate::renderer::float_placement::overlay_anchor_line_offset_hu(
                                        para,
                                        &pic.common,
                                        control_index,
                                        page_start_line,
                                    )
                                    .map(|hu| hwpunit_to_px(hu, self.dpi))
                                })
                                .unwrap_or(0.0);
                            // 새 쪽 맨 위로 이월한 그림의 앵커 줄은 앞 쪽에 있다. 그 줄까지의 거리를 이 쪽에서
                            // 다시 더하면 그림이 앞 쪽의 줄 수만큼 내려간다.
                            let pic_y = if deferred_page_start_square { para_base_y } else { pic_y };
                            let saved_y_offset = y_offset;
                            // [Task #1079] 파일 vpos 가 이미 그림 공간을 반영(그림 para 줄 앞
                            // gap ≥ 그림 높이)하면 그림 높이 추가 진행 생략(typeset pushdown
                            // 게이트와 동일 조건). #409 계열(gap 작음)은 현행 유지.
                            // [편집 세션] 이 게이트의 근거(파일 vpos gap)는 저장
                            // 시점 형상이다 — 셀 편집으로 앞 문단(표 host)이 자라면
                            // gap 은 이미 소비된 공간이라, 그림을 gap 안(base 위)으로
                            // 올리면 커진 표 하단에 겹친다(셀 Enter 재현: 그림이
                            // 표 하단 위에 그려짐). 그래서 편집 중에는 배치한 글줄
                            // 위에 그림이 들어갈 자리가 실제로 비어 있을 때만 쓴다.
                            // 조판은 편집 중에도 그림 높이를 더하지 않으므로, 여기서
                            // 버리면 그림이 자기 글줄과 뒤 글을 덮는다.
                            let picture_height =
                                hwpunit_to_px(pic.common.height as i32, self.dpi);
                            let vpos_accounts_for_height =
                                crate::renderer::stored_gap_holds_own_topbottom_object(
                                    paragraphs,
                                    para_index,
                                    &pic.common,
                                    picture_height,
                                    self.dpi,
                                ) && (!self.profile.get().session_edited()
                                    || picture_footnote::has_room_above(
                                        &col_node.children,
                                        col_area.y,
                                        // 빈 문단은 글줄을 그리지 않으므로 문단 시작에서 잰다.
                                        picture_footnote::emitted_text_line_top(
                                            &col_node.children,
                                            page_content.section_index,
                                            para_index,
                                            0,
                                        )
                                        .unwrap_or_else(|| {
                                            pic_y + para_style.map_or(0.0, |s| s.spacing_before)
                                        }),
                                        picture_height,
                                    ));
                            // [#5715] #1079 gap 휴리스틱은 그 gap 이 **현재 쪽에 물리적으로
                            // 실재**할 때만 유효하다. 쪽 리셋 뒤 유령 사다리(앞 lineage 의
                            // vpos 65410 이 리셋 0-기저 쪽에 섞임)가 만든 가짜 gap 이면
                            // 바닥-정렬이 그림을 단 상단 위로 밀어 지면 밖 소실이 된다
                            // (베트남노동시장1125: 124쪽 중 8쪽의 차트가 본문 위/지면 밖).
                            // 바닥-정렬 목표가 단 상단을 넘으면 기각하고, 같은 문단의 선행
                            // float(표)이 이미 진행시킨 흐름(y_offset) 뒤로 배치한다.
                            // [#8831] 다만 저장 줄과 앞 흐름 끝 사이 gap 이 **이 그림 하나의 띠**
                            // (오프셋 + 높이 + 아래 여백)와 같으면 gap 은 이 문단 자신의 띠다
                            // (#409: 오프셋 0 그림 아래로 밀린 줄). 문단 배치가 이미 그 줄을 띠
                            // 아래로 옮겼으므로 그림은 문단 원점(앵커)에 두고 흐름은 되돌리지
                            // 않는다 — 1351000-201500141 pi695 줄 63939 = 문단 시작 27278 + 그림
                            // 36661. 같은 문단의 앞 개체(표)까지 gap 에 든 형상(1490000-200800034
                            // pi1090 표 뒤 그림)은 종전대로 앞 개체가 진행시킨 흐름 뒤에 둔다.
                            let own_line_below_band = vpos_accounts_for_height
                                && (super::composer::shifted_picture_top(paragraphs, para_index)
                                    .is_some()
                                || paragraphs[para_index]
                                    .line_segs
                                    .first()
                                    .map(|s| s.vertical_pos)
                                    .zip(crate::renderer::stored_previous_flow_end_hu(
                                        paragraphs, para_index,
                                    ))
                                    .is_some_and(|(line, prev_end)| {
                                        let band =
                                            crate::renderer::float_placement::signed_hwpunit(
                                                pic.common.vertical_offset,
                                            )
                                            .saturating_add(pic.common.height as i32)
                                            .saturating_add(pic.common.margin.bottom as i32);
                                        hwpunit_to_px((line - prev_end - band).abs(), self.dpi)
                                            <= 0.5
                                    }));
                            // 같은 문단의 앞 자리차지 표가 이 쪽에서 문단 원점을 열었으면 저장 gap 은
                            // 표 띠와 그림 띠를 함께 담는다. 문단 원점은 gap 의 윗변이므로 host 저장
                            // 줄 윗변은 원점 + (저장 줄 − 앞 흐름 끝)이다. 그림 상자 바닥은 그 줄
                            // 윗변이다(1490000-200800034 구역 1 문단 951: 앞 흐름 끝 25080 + 표 18459 +
                            // 그림 20621 = 저장 줄 64160, 문단 911: 31487 + 표 12032 + 그림 19560 = 63079).
                            let sibling_table_gap_line_y = (vpos_accounts_for_height
                                && page_content.column_contents.iter().any(|column| {
                                    column.items.iter().any(|item| {
                                        matches!(item, PageItem::Table {
                                            para_index: owner,
                                            control_index: sibling,
                                        } if *owner == para_index && *sibling < control_index)
                                    })
                                }))
                            .then(|| {
                                paragraphs[para_index]
                                    .line_segs
                                    .first()
                                    .map(|seg| seg.vertical_pos)
                                    .zip(crate::renderer::stored_previous_flow_end_hu(
                                        paragraphs, para_index,
                                    ))
                                    .map(|(line, prev_end)| {
                                        // 문단 원점은 앞 문단 끝 줄의 줄 뒤 간격까지 지난 자리다.
                                        let prev_line_advance = paragraphs[para_index - 1]
                                            .line_segs
                                            .last()
                                            .map_or(prev_end, |seg| {
                                                seg.vertical_pos
                                                    .saturating_add(seg.line_height)
                                                    .saturating_add(seg.line_spacing.max(0))
                                            });
                                        para_base_y
                                            + hwpunit_to_px(
                                                line - prev_end.max(prev_line_advance),
                                                self.dpi,
                                            )
                                    })
                            })
                            .flatten();
                            let rejects_gap_alignment = vpos_accounts_for_height
                                && sibling_table_gap_line_y.unwrap_or(pic_y)
                                    - hwpunit_to_px(pic.common.height as i32, self.dpi)
                                    < col_area.y - 0.5;
                            let own_line_below_band = rejects_gap_alignment && own_line_below_band;
                            let (vpos_accounts_for_height, pic_y) = if rejects_gap_alignment {
                                if own_line_below_band {
                                    (false, pic_y)
                                } else {
                                    (false, pic_y.max(y_offset))
                                }
                            } else {
                                (vpos_accounts_for_height, pic_y)
                            };
                            // [#8735] 저장 gap 이 그림 상자를 담으면 상자 바닥은 host 의 저장 줄
                            // 윗변이다. 문단 시작은 그 줄에서 문단 위 간격을 뺀 자리이므로 위
                            // 간격을 되돌려 줄 윗변을 구한다(오프셋은 줄 위 띠 안에 이미 들어 있다).
                            //
                            // 상자 바닥이 닿는 것은 실제로 배치한 host 첫 줄이다. 문단 원점이 띠
                            // 앞(앞 문단 끝)에 남고 줄만 저장 vpos 로 내려간 형상에서는 `문단 y +
                            // 위 간격` 이 그 줄이 아니다 — 426_20070622 7쪽 문단 92: 원점 610.8,
                            // 줄 756.2, 띠 = 오프셋 75 + 그림 9180HU 로 그림이 145px 위에 그려졌다.
                            // 배치된 줄이 아직 없으면 앞 자리차지 표가 연 저장 gap 의 줄 윗변
                            // (#8382), 그것도 없으면 종전 등식(문단 y = 줄 − 위 간격)을 쓴다.
                            let stored_gap_line_y = vpos_accounts_for_height.then(|| {
                                picture_footnote::emitted_text_line_top(
                                    &col_node.children,
                                    page_content.section_index,
                                    para_index,
                                    0,
                                )
                                    .or(sibling_table_gap_line_y)
                                    .unwrap_or_else(|| {
                                        pic_y + para_style.map_or(0.0, |s| s.spacing_before)
                                    })
                            });
                            // 함께 앵커된 더 큰 띠가 gap 을 열었으면 이 그림의 상자 바닥은 저장 줄
                            // 윗변이 아니라 `문단 원점 + 자기 띠` 다. 뒤 흐름은 그대로 저장 줄부터다.
                            let coanchored_excess = hwpunit_to_px(
                                crate::renderer::coanchored_topbottom_band_excess_hu(
                                    paragraphs,
                                    para_index,
                                    control_index,
                                    self.dpi,
                                ),
                                self.dpi,
                            );
                            // 조판이 확정한 저장 그림 프레임은 실제 배치에서도 같은 앵커를 쓴다.
                            // 뒤 호스트 줄의 원점이나 그림 높이로 이 앵커를 다시 추정하지 않는다.
                            let stored_picture = ctx.paragraph_float_placements
                                .get(&(para_index, control_index))
                                .filter(|placement| matches!(placement.flow,
                                    super::float_placement::ParagraphFloatFlow::StoredPicture { .. }
                                        | super::float_placement::ParagraphFloatFlow::StoredPictureGroup { .. }
                                        | super::float_placement::ParagraphFloatFlow::InlineHostPicture { .. })
                                    || (placement.flow == super::float_placement::ParagraphFloatFlow::Exclusion
                                        && placement.stored_host_origin.is_some()));
                            let (vpos_accounts_for_height, pic_y) = stored_picture
                                 .map(|placement| {
                                    let anchor = if placement.flow == super::float_placement::ParagraphFloatFlow::Exclusion
                                        && pic.common.text_wrap == TextWrap::TopAndBottom
                                    {
                                        picture_footnote::emitted_text_line_top(
                                            &col_node.children, page_content.section_index,
                                            para_index, para.line_segs.len() - 1,
                                        ).unwrap_or(col_area.y + placement.anchor_y)
                                    } else {
                                        col_area.y + placement.anchor_y
                                    };
                                    (false, anchor)
                                })
                                .unwrap_or((
                                    vpos_accounts_for_height,
                                    // [#8852] 저장 프레임이 없는 문단 기준 자리차지 그림은 '쪽 영역
                                    // 안으로 제한'이면 음수 오프셋을 0 으로 본다. 아래 배치가 저장
                                    // 오프셋을 더하므로 그 차이만큼 원점을 미리 옮긴다(저장 프레임은
                                    // 이미 최종 위치를 담는다).
                                    pic_y
                                        + hwpunit_to_px(
                                            crate::renderer::float_placement::body_para_topbottom_vertical_offset_hu(&pic.common)
                                                - crate::renderer::float_placement::signed_hwpunit(pic.common.vertical_offset),
                                            self.dpi,
                                        ),
                                ));
                            // typeset의 ObjectPlacementFrame과 같은 문단 좌우 여백을
                            // Para 기준 그림에도 준다. paint만 단 전체를 기준으로
                            // 두면 TIFF 그림과 캡션이 저장 1000HU만큼 왼쪽으로 간다
                            // (#7406 p61). 다른 상대 기준은 별도 column/body/paper다.
                            let para_margin_left = para_style.map_or(0.0, |s| s.margin_left);
                            let para_margin_right = para_style.map_or(0.0, |s| s.margin_right);
                            let pic_container = LayoutRect {
                                x: col_area.x + para_margin_left,
                                y: pic_y,
                                width: (col_area.width - para_margin_left - para_margin_right)
                                    .max(0.0),
                                height: col_area.height - (pic_y - col_area.y),
                            };
                            let first_picture_node = col_node.children.len();
                            let mut picture_placement = self.layout_body_picture(
                                tree,
                                col_node,
                                pic,
                                &pic_container,
                                col_area,
                                &layout.body_area,
                                &LayoutRect {
                                    x: 0.0,
                                    y: 0.0,
                                    width: layout.page_width,
                                    height: layout.page_height,
                                },
                                bin_data_content,
                                styles,
                                alignment,
                                pic_y,
                                page_content.section_index,
                                para_index,
                                control_index,
                                stored_gap_line_y
                                    .filter(|_| vpos_accounts_for_height)
                                    .map(|line_y| line_y - coanchored_excess),
                            );
                            // 같은 문단에 함께 걸린 자리차지 그림이 겹치면 뒤 그림은 앞 그림 아래에 선다.
                            // 쪽 나눔은 이미 두 그림의 높이를 더해 쪽을 채우므로 배치도 같은 스택을 쓴다.
                            if stored_picture.is_none() && !vpos_accounts_for_height {
                                let dy = coanchored_picture_stack_shift(
                                    &col_node.children,
                                    first_picture_node,
                                    para,
                                    page_content.section_index,
                                    para_index,
                                    control_index,
                                    self.dpi,
                                );
                                if dy > 0.0 {
                                    for node in &mut col_node.children[first_picture_node..] {
                                        Self::translate_subtree_y(node, dy);
                                    }
                                    picture_placement.flow_end += dy;
                                    picture_placement.content_bottom += dy;
                                }
                            }
                            result_y = picture_placement.flow_end;
                            if let Some(line_y) =
                                stored_gap_line_y.filter(|_| vpos_accounts_for_height)
                            {
                                result_y = result_y.max(line_y);
                            }
                            // 표 뒤 그림 띠는 host 저장 줄 윗변에서 끝난다. 뒤 흐름은 그 줄부터다.
                            if let Some(line_y) =
                                sibling_table_gap_line_y.filter(|_| vpos_accounts_for_height)
                            {
                                result_y = result_y.max(line_y);
                            }
                            if own_line_below_band {
                                result_y = result_y.max(saved_y_offset);
                            }
                            if matches!(pic.common.vert_rel_to, VertRelTo::Para)
                                && matches!(pic.common.text_wrap, TextWrap::TopAndBottom)
                            {
                                let previous = self.last_item_content_bottom.get();
                                self.last_item_content_bottom.set(if previous.is_finite() {
                                    previous.max(picture_placement.content_bottom)
                                } else {
                                    picture_placement.content_bottom
                                });
                            }
                            if let Some(placement) = stored_picture {
                                result_y = col_area.y
                                    + placement.paragraph_end(saved_y_offset - col_area.y, 0.0);
                            }
                            // layout_body_picture needs the host paragraph y for Para-relative
                            // positioning, but neither InFront nor Behind pictures take part in
                            // the text flow: they must not rewind the already-advanced cursor
                            // back to that paragraph y. Rewinding a BehindText logo host put the
                            // next paragraph on the host's own line and shifted every following
                            // line above its stored vpos (#10170).
                            if matches!(
                                pic.common.text_wrap,
                                crate::model::shape::TextWrap::InFrontOfText
                                    | crate::model::shape::TextWrap::BehindText
                            ) {
                                result_y = saved_y_offset;
                            }
                            // [Task #959] horz_rel_to=Column 의 picture 가 col_area 우측을
                            // 초과하는 위치에 emit 되면 한컴 viewer 는 column flow 에
                            // reservation 하지 않음. rhwp 는 cursor 를 picture height 만큼
                            // advance → 후속 paragraph 처짐.
                            // (3-11월_실전_통합_2022 page 1 우측 단 pi=69 picture
                            //  pic_emit_x=767 > col_right=759 → +274px advance → 문9 처짐)
                            // Picture 의 좌측 edge (x) 가 col_area 우측을 초과하면 advance skip.
                            let mut picture_outside_column = false;
                            if matches!(pic.common.horz_rel_to, HorzRelTo::Column) {
                                // [Issue #1230] emit 폭 판정은 layout_body_picture 와 동일한
                                // 프레임 크기를 사용해야 skip 판정이 실제 배치와 일치한다.
                                let (pic_width_hu, _) = picture_flow_frame_size_hu(pic);
                                let pic_width_px = hwpunit_to_px(pic_width_hu, self.dpi);
                                let h_offset_px =
                                    hwpunit_to_px(pic.common.horizontal_offset as i32, self.dpi);
                                let pic_emit_x = match pic.common.horz_align.on_page(self.current_page_number.get()) {
                                    crate::model::shape::HorzAlign::Left
                                    | crate::model::shape::HorzAlign::Inside => {
                                        col_area.x + h_offset_px
                                    }
                                    crate::model::shape::HorzAlign::Center => {
                                        col_area.x
                                            + (col_area.width - pic_width_px) / 2.0
                                            + h_offset_px
                                    }
                                    crate::model::shape::HorzAlign::Right
                                    | crate::model::shape::HorzAlign::Outside => {
                                        col_area.x + col_area.width - pic_width_px - h_offset_px
                                    }
                                };
                                if pic_emit_x >= col_area.x + col_area.width {
                                    picture_outside_column = true;
                                    result_y = saved_y_offset;
                                }
                            }
                            if !picture_outside_column && !vpos_accounts_for_height {
                                let host_line_advance = hwpunit_to_px(
                                    crate::renderer::hwp3_caption_host::line_advance_hwp(
                                        para,
                                        pic,
                                        self.profile.get(),
                                        paragraphs.get(para_index + 1),
                                    ),
                                    self.dpi,
                                );
                                if host_line_advance > 0.0 {
                                    // 뒤의 빈 호스트 줄은 흐름을 전진시키지만 그림·캡션의
                                    // 콘텐츠 하단은 아니다. 기존 초과 판정에 그 점유 끝을
                                    // 공급하고 조판과 공유하는 다음 흐름 원점은 유지한다.
                                    let content_bottom = self.last_item_content_bottom.get();
                                    self.last_item_content_bottom.set(
                                        if content_bottom.is_finite() {
                                            content_bottom.max(result_y)
                                        } else {
                                            result_y
                                        },
                                    );
                                    result_y =
                                        crate::renderer::hwp3_caption_host::stored_flow_end_px(
                                            para,
                                            pic,
                                            self.profile.get(),
                                            paragraphs.get(para_index + 1),
                                            pic_y,
                                            self.dpi,
                                        )
                                        .filter(|end| *end <= col_area.y + col_area.height)
                                        .unwrap_or(result_y + host_line_advance);
                                }
                            }
                            // [Task #683] 빈 paragraph (텍스트 없음) + Para-relative TopAndBottom
                            // 그림 (caption 없음) 의 layout 진행량 보정. 한컴 한글 2022 PDF 는
                            // 그림 다음에 paragraph 의 line baseline 1줄(line_height + line_spacing)
                            // 을 추가 진행하나 rhwp 기본 layout 은 image_height 만 진행하여
                            // cluster 거리가 1 line 부족 (pr-149.hwp 18864 HU vs 17280 HU 결함).
                            // 단 밖 그림은 물리 띠를 예약하지 않는다. 호스트가 이미
                            // 예약한 줄을 그림 높이의 뒤 간격으로 다시 더하지 않는다.
                            if !picture_outside_column && matches!(
                                pic.common.text_wrap,
                                crate::model::shape::TextWrap::TopAndBottom
                            ) && matches!(
                                pic.common.vert_rel_to,
                                crate::model::shape::VertRelTo::Para
                            ) && pic.caption.is_none()
                                // 확정된 뒤 줄 원점은 호스트 점유를 이미 포함한다.
                                && stored_picture
                                    .and_then(|placement| placement.stored_successor_line_origin)
                                    .is_none()
                                // 복수 그림의 합집합 계획은 빈 호스트 줄도 이미 소유한다.
                                && !stored_picture.is_some_and(|placement| matches!(placement.flow,
                                    super::float_placement::ParagraphFloatFlow::StoredPictureGroup { .. }))
                                // 공동 호스트는 다른 쪽에 남은 TAC 줄도 이미 소유한다.
                                // 이 그림 뒤에 같은 빈 줄을 다시 더하지 않는다.
                                && !stored_picture.is_some_and(|placement| matches!(placement.flow,
                                    super::float_placement::ParagraphFloatFlow::InlineHostPicture { .. }))
                            {
                                let has_visible_text =
                                    para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
                                // [#6574] 미주 문단은 같은 미주의 다음 문단 저장 vpos 가 한컴이 이
                                // 그림 뒤에 둔 자리다. 사다리가 그림 바닥까지만 진행하면 호스트
                                // 빈 줄을 따로 더하지 않는다(그림 바닥에 바로 이어진다).
                                let endnote_stored_successor_y = (para_index
                                    >= self.endnote_para_base.get()
                                    && self.endnote_para_has_same_endnote_successor(para_index))
                                .then(|| {
                                    let first = para.line_segs.first()?.vertical_pos;
                                    let next_first = paragraphs
                                        .get(para_index + 1)?
                                        .line_segs
                                        .first()?
                                        .vertical_pos;
                                    let stored_y = saved_y_offset
                                        + hwpunit_to_px(next_first - first, self.dpi);
                                    (next_first > first && stored_y + 0.5 >= result_y)
                                        .then_some(stored_y)
                                })
                                .flatten();
                                if let Some(stored_y) = endnote_stored_successor_y {
                                    result_y = stored_y;
                                } else if has_visible_text {
                                    // 글줄 아래 띠가 다음 문단의 앞 간격을 삼키면 다음 문단 위끝은 띠
                                    // 아래끝보다 그만큼 위다. 쪽 나눔과 같은 판정을 쓴다(문서 #714).
                                    if !self.profile.get().session_edited()
                                        && (self.profile.get().hwp5_stored_pagination_layout()
                                            || self.profile.get().hwpx_stored_layout())
                                    {
                                        let spacing = |owner: Option<&Paragraph>| {
                                            owner
                                                .and_then(|p| {
                                                    styles.para_styles.get(p.para_shape_id as usize)
                                                })
                                                .map_or(0.0, |style| style.spacing_before)
                                        };
                                        let next = paragraphs.get(para_index + 1);
                                        result_y -=
                                            crate::renderer::stored_text_host_line_above_topbottom_float(
                                                para,
                                                next,
                                                &pic.common,
                                                spacing(Some(para)),
                                                spacing(next),
                                                self.dpi,
                                            )
                                            .unwrap_or(0.0);
                                    }
                                } else if
                                    // 그림 아래에 이미 그린 글줄은 흐름에 들어 있다.
                                    !(own_line_below_band
                                        && picture_footnote::emitted_text_line_top(
                                            &col_node.children,
                                            page_content.section_index,
                                            para_index,
                                            0,
                                        )
                                        .is_some())
                                    // 표가 뒤 저장 줄에 놓이면 앞 줄의 전진은 표 배치가 저장 줄
                                    // 차이로 더한다. 앞 줄 상자에는 표 높이가 들어 있기도 하다.
                                    && !((self.profile.get().hwp5_stored_pagination_layout()
                                        || self.profile.get().hwpx_stored_layout())
                                        && super::float_placement::later_stored_line_holds_inline_table(
                                            para,
                                            control_index,
                                        ))
                                    // [#7470] host 줄이 그림 띠에 흡수된 빈 host(`sw=0`)는 더하지 않는다.
                                    && (self.column_is_endnote_flow.get()
                                        || !crate::renderer::empty_host_line_absorbed_by_topbottom_float(
                                            para,
                                            &pic.common,
                                        ))
                                {
                                    let line_advance = para
                                        .line_segs
                                        .first()
                                        .map(|ls| {
                                            hwpunit_to_px(
                                                ls.line_height + ls.line_spacing,
                                                self.dpi,
                                            )
                                        })
                                        .unwrap_or(0.0);
                                    // 띠가 줄 상자 아래에서 시작하면 줄은 띠 위에 따로 있고,
                                    // 다음 문단은 줄 끝과 띠 끝 중 아래에서 시작한다.
                                    if crate::renderer::textless_host_line_above_topbottom_float(
 paragraphs,
 para_index,
                                        &pic.common,
                                    ) {
                                        result_y = result_y.max(saved_y_offset + line_advance);
                                    } else {
                                        result_y += line_advance;
                                    }
                                }
                            }
                            // 캡션 달린 그림의 빈 호스트 줄이 저장 사다리에서 그림·캡션 띠 바로 아래
                            // 서 있으면 다음 문단은 그 줄 끝에서 시작한다. 문서 #884 18쪽 문단 280:
                            // 저장 줄 27638 = 띠 끝(위 캡션 3줄 + 그림), 문단 281 = 29842.
                            if !picture_outside_column
                                && pic.caption.is_some()
                                && matches!(pic.common.text_wrap, TextWrap::TopAndBottom)
                                && matches!(pic.common.vert_rel_to, VertRelTo::Para)
                                && !para.stored_text_partition_is_dirty()
                                && !para.cell_format_vpos_dirty
                                && !para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
                            {
                                let successor = paragraphs
                                    .get(para_index + 1)
                                    .and_then(|next| next.line_segs.first());
                                if let ([line], Some(next)) = (para.line_segs.as_slice(), successor) {
                                    let advance = line.line_height + line.line_spacing;
                                    let line_y =
                                        col_area.y + hwpunit_to_px(line.vertical_pos, self.dpi);
                                    if line.line_height > 0
                                        && next.vertical_pos - line.vertical_pos == advance
                                        && (line_y - result_y).abs() <= 1.0
                                    {
                                        result_y = line_y + hwpunit_to_px(advance, self.dpi);
                                    }
                                }
                            }
                            // Square wrap + Para-relative: 그림 높이로 column y를 밀지 않는다.
                            // 텍스트는 그림 옆에 segment_width로 제어되어 흐르므로
                            // 후속 문단은 앵커 단락 직후(shape item y_offset)부터 시작해야 한다.
                            // layout_body_picture의 y_offset은 pic_y(=단락 시작 y)이므로
                            // 반환값이 para_start_y로 거슬러 올라감 — 이를 shape item y로 복원.
                            if matches!(pic.common.text_wrap, crate::model::shape::TextWrap::Square)
                                && matches!(
                                    pic.common.vert_rel_to,
                                    crate::model::shape::VertRelTo::Para
                                )
                            {
                                result_y = y_offset;
                            }
                            // [Task #525] Picture Square wrap 의 호스트 paragraph 텍스트는
                            // 정상 PageItem::FullParagraph 경로 (layout_composed_paragraph 의
                            // has_picture_shape_square_wrap 분기, paragraph_layout.rs:822/973)
                            // 가 LINE_SEG.cs/sw 기반으로 그림 옆 (좁은) + 그림 아래 (넓은)
                            // 모두 처리. Task #604 Stage 2 의 wrap_anchors 메타데이터 채널
                            // 로 FullParagraph path 가 cs offset 을 정확히 적용하므로 별도 호출 불필요.
                        }
                    }
                } else if let Control::Shape(shape) = ctrl {
                    let common = shape.common();
                    if common.treat_as_char {
                        let has_real_text =
                            para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
                        let registered_inline_pos = tree.get_inline_shape_position(
                            page_content.section_index,
                            para_index,
                            control_index,
                            None,
                        );
                        let already_registered = registered_inline_pos.is_some();

                        if !has_real_text {
                            let shape_w = hwpunit_to_px(common.width as i32, self.dpi);
                            let shape_h = hwpunit_to_px(common.height as i32, self.dpi);
                            // [Task #990] 해당 문단에 PageItem::FullParagraph 가
                            // 발행되었으면(빈 문단이 호스트인 RFP 형) layout_paragraph
                            // 가 이미 LINE_SEG advance 를 마쳤으므로, Shape 항목은
                            // 글상자를 호스트 문단 시작(para_start)에 배치하고 재진행
                            // 하지 않는다 — 이중 가산 방지(Task #974 c3e32151 회귀).
                            // FullParagraph 항목이 없으면(선행 표 등에 이어 붙은
                            // Shape, 예: hy-001 pi=27) Task #974 동작을 유지한다.
                            let has_full_para_item =
                                page_content.column_contents.iter().any(|cc| {
                                    cc.items.iter().any(|it| {
                                        matches!(
                                            it,
                                            PageItem::FullParagraph { para_index: pi }
                                                if *pi == para_index
                                        )
                                    })
                                });
                            let para_start =
                                para_start_y.get(&para_index).copied().unwrap_or(y_offset);
                            let saved_line = stored_mixed_control_line(
                                para,
                                control_index,
                                self.profile.get(),
                            )
                            .and_then(|index| para.line_segs.get(index).map(|line| (index, line)));
                            let shape_y = if let Some((_, line)) = saved_line {
                                col_area.y + hwpunit_to_px(
                                    line.vertical_pos.saturating_add(i32::from(common.margin.top)),
                                    self.dpi,
                                )
                            } else if let Some((_, registered_y)) = registered_inline_pos {
                                registered_y
                            } else if has_full_para_item {
                                para_start
                            } else {
                                y_offset
                            };

                            if let Some((owner, line)) = saved_line {
                                // A row owns the outer widths of all its object slots.
                                // The next object starts after the preceding outer boxes.
                                let mut preceding_width = 0i64;
                                let mut row_width = 0i64;
                                for (index, control) in para.controls.iter().enumerate() {
                                    if control_line_seg_index(para, index) != Some(owner) {
                                        continue;
                                    }
                                    let width = match control {
                                        Control::Table(table) => i64::from(table.common.width)
                                            + i64::from(table.outer_margin_left)
                                            + i64::from(table.outer_margin_right),
                                        Control::Shape(shape) => i64::from(shape.common().width)
                                            + i64::from(shape.common().margin.left)
                                            + i64::from(shape.common().margin.right),
                                        _ => 0,
                                    };
                                    row_width += width;
                                    if index < control_index {
                                        preceding_width += width;
                                    }
                                }
                                let alignment = styles.para_styles.get(para.para_shape_id as usize)
                                    .map(|style| style.alignment)
                                    .unwrap_or(Alignment::Left);
                                let remaining = (i64::from(line.segment_width) - row_width).max(0);
                                let alignment_offset = match alignment {
                                    Alignment::Center | Alignment::Distribute => remaining / 2,
                                    Alignment::Right => remaining,
                                    _ => 0,
                                };
                                let x = col_area.x + (i64::from(line.column_start)
                                    + preceding_width + alignment_offset + i64::from(common.margin.left))
                                    as f64 * self.dpi / 7200.0;
                                tree.set_inline_shape_position(
                                    page_content.section_index,
                                    para_index,
                                    control_index,
                                    None,
                                    x,
                                    shape_y,
                                );
                            } else if !already_registered {
                                let comp = composed.get(para_index);
                                let para_style_id = comp
                                    .map(|c| c.para_style_id as usize)
                                    .unwrap_or(para.para_shape_id as usize);
                                let para_style_ref = styles.para_styles.get(para_style_id);
                                let para_alignment = para_style_ref
                                    .map(|s| s.alignment)
                                    .unwrap_or(Alignment::Left);
                                let para_margin_left =
                                    para_style_ref.map(|s| s.margin_left).unwrap_or(0.0);
                                let para_indent = para_style_ref.map(|s| s.indent).unwrap_or(0.0);
                                let para_margin_right =
                                    para_style_ref.map(|s| s.margin_right).unwrap_or(0.0);
                                let effective_margin_left = if para_indent > 0.0 {
                                    para_margin_left + para_indent
                                } else {
                                    para_margin_left
                                };
                                let avail_w =
                                    (col_area.width - effective_margin_left - para_margin_right)
                                        .max(shape_w);
                                let shape_x = match para_alignment {
                                    Alignment::Center | Alignment::Distribute => {
                                        col_area.x
                                            + effective_margin_left
                                            + (avail_w - shape_w).max(0.0) / 2.0
                                    }
                                    Alignment::Right => {
                                        col_area.x
                                            + effective_margin_left
                                            + (avail_w - shape_w).max(0.0)
                                    }
                                    _ => col_area.x + effective_margin_left,
                                };

                                tree.set_inline_shape_position(
                                    page_content.section_index,
                                    para_index,
                                    control_index,
                                    None,
                                    shape_x,
                                    shape_y,
                                );
                            }

                            // [Task #990] FullParagraph 항목이 없는 경우에만
                            // LINE_SEG 1회분을 진행한다. FullParagraph 가 있으면
                            // 이미 진행되었으므로 result_y(=y_offset)를 유지한다.
                            if !has_full_para_item {
                                // 텍스트 없는 호스트 문단에서 자리차지 개체는 하나가
                                // 한 줄을 차지한다. 그러니 진행분은 **이 개체의** 줄
                                // 이어야 하는데 first() 는 언제나 첫 줄이다. 같은
                                // 문단에 선행 자리차지 개체가 있으면(표+글상자 등)
                                // 앞 개체의 줄 높이로 전진해 그만큼 과전진한다
                                // (1351000 정책연구용역 중간보고서 pi=1920:
                                // ls[0] 표 449.9px 로 전진, 실제 도형 줄은 222.1px
                                // — 227.8px 과전진이 뒤따르는 문단 10개를 쪽 밖으로
                                // 밀어냈다). 선행 자리차지 개체 수를 줄 인덱스로 쓴다.
                                // 저장 줄의 글자 위치로 이 개체의 줄을 먼저 찾는다. 쪽 번호 등
                                // 비가시 제어가 앞 줄을 따로 차지하면 개체 수만으로는 한 줄
                                // 앞(앞 개체의 줄)을 골라 그 높이만큼 과전진한다(#10859).
                                let line_idx = control_line_seg_index(para, control_index)
                                    .unwrap_or_else(|| {
                                        para.controls
                                            .iter()
                                            .take(control_index)
                                            .filter(|c| match c {
                                                Control::Table(t) => t.common.treat_as_char,
                                                Control::Picture(p) => p.common.treat_as_char,
                                                Control::Shape(s) => s.common().treat_as_char,
                                                _ => false,
                                            })
                                            .count()
                                    });
                                let line_advance = para
                                    .line_segs
                                    .get(line_idx)
                                    .or_else(|| para.line_segs.first())
                                    .map(|ls| {
                                        hwpunit_to_px(ls.line_height + ls.line_spacing, self.dpi)
                                    })
                                    .unwrap_or(shape_h);
                                result_y = shape_y + line_advance.max(shape_h);
                            }
                            let prev_bottom = self.last_item_content_bottom.get();
                            let shape_bottom = shape_y + shape_h;
                            self.last_item_content_bottom
                                .set(if prev_bottom.is_finite() {
                                    prev_bottom.max(shape_bottom)
                                } else {
                                    shape_bottom
                                });
                        }
                    } else if !common.treat_as_char
                        && matches!(shape.as_ref(), ShapeObject::Ole(_))
                        && matches!(common.text_wrap, TextWrap::Square)
                        && matches!(common.vert_rel_to, VertRelTo::Para)
                    {
                        let has_visible_text =
                            para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}');
                        if !has_visible_text {
                            let line_advance = para
                                .line_segs
                                .first()
                                .map(|ls| hwpunit_to_px(ls.line_height + ls.line_spacing, self.dpi))
                                .unwrap_or(0.0);
                            // FullParagraph와 OLE는 같은 호스트 줄의 점유 끝을 소비한다.
                            // 이미 전진한 커서에 피치를 다시 더하면 Enter 줄이 두 줄 아래로 간다.
                            let host_y = para_start_y.get(&para_index).copied().unwrap_or(y_offset);
                            result_y = result_y.max(host_y + line_advance);
                        }
                    } else if !common.treat_as_char
                        && matches!(
                            common.text_wrap,
                            crate::model::shape::TextWrap::TopAndBottom
                        )
                        && matches!(common.vert_rel_to, crate::model::shape::VertRelTo::Para)
                        && !ctx
                            .paragraph_float_placements
                            .get(&(para_index, control_index))
                            .is_some_and(|placement| {
                                matches!(
                                    placement.flow,
                                    crate::renderer::float_placement::ParagraphFloatFlow::StoredPicture { .. }
                                )
                            })
                    {
                        // [Issue #1156] 비-TAC 자리차지(TopAndBottom) 객체(차트 OLE 등):
                        // 자리차지 객체는 본문 텍스트를 위/아래로 밀어내므로, 후속 콘텐츠
                        // 시작 y(result_y)를 객체 높이 + 위·아래 여백만큼 진행시켜 텍스트가
                        // 객체 영역과 겹치지 않게 한다. (typeset.rs Stage 2 의 current_height
                        // 가산과 layout 정합 — 단 이동 후 단 시작 y_offset 기준.)
                        let shape_h = super::composer::captioned_shape_height_px(
                            hwpunit_to_px(
                                shape.restricted_textbox_table_height_hu()
                                    .map_or(common.height as i32, |h| h.max(common.height as i32)),
                                self.dpi,
                            ),
                            &super::composer::shape_caption_for_layout(shape),
                            self.dpi,
                        );
                        let margin_top = hwpunit_to_px(
                            super::float_placement::topbottom_shape_top_margin_hu(common),
                            self.dpi,
                        );
                        let margin_bottom = hwpunit_to_px(common.margin.bottom as i32, self.dpi);
                        let occupied_bottom =
                            crate::renderer::float_placement::column_ole_placement(
                                shape, y_offset, self.dpi,
                            )
                            .map_or(y_offset + shape_h + margin_bottom, |placement| {
                                placement.occupied_bottom
                            });
                        // 글자 없는 host 줄의 커서가 다음 문단의 저장 원점까지 이미
                        // 내려왔고 그 원점이 개체 점유 끝 아래이면, 띠는 한 번 소비됐다.
                        // 쪽 나눔도 그 원점에서 다음 문단을 시작한다.
                        let band_already_consumed = !self.profile.get().session_edited()
                            && para_start_y.get(&para_index).is_some_and(|&host_y| {
                                stored_successor_clears_object_band(
                                    para,
                                    paragraphs.get(para_index + 1),
                                    paragraphs
                                        .get(para_index + 1)
                                        .and_then(|next| {
                                            styles.para_styles.get(next.para_shape_id as usize)
                                        })
                                        .map_or(0.0, |style| style.spacing_before),
                                    y_offset - host_y,
                                    margin_top + shape_h + margin_bottom,
                                    self.dpi,
                                )
                            });
                        // 저장 줄이 자기 개체 띠 아래에 이미 놓였으면 개체는 문단 원점에서 시작하고
                        // 띠를 다시 더하지 않는다(문서 #879 43쪽: 줄 20805 = 앞 문단 끝 1980 +
                        // 오프셋 150 + 차트 18675, 한/글 2020 Print 는 차트를 앞 줄 바로 아래에 그린다).
                        // 첫 줄이 앞 문단의 줄 높이 + 줄간격 + 문단 간격 바로 다음 자리이면 개체가
                        // 그 줄을 밀지 않았다. 이때 앞 글줄과의 틈은 줄간격이지 개체 띠가 아니므로
                        // 개체는 그 줄 위끝에 둔다(제2기 지역사회복지계획 3쪽: 앞 줄 0 + 3200 + 3200 =
                        // 앵커 줄 6400, 높이 300HU 가로 막대. 한/글 2020 은 막대를 6400 에 그린다).
                        let line_follows_previous = para_index
                            .checked_sub(1)
                            .and_then(|index| paragraphs.get(index))
                            .and_then(|previous| {
                                let last = previous.line_segs.last()?;
                                let first = para.line_segs.first()?;
                                let style = |p: &Paragraph| {
                                    styles.para_styles.get(p.para_shape_id as usize)
                                };
                                let spacing = style(previous).map_or(0.0, |s| s.spacing_after)
                                    + style(para).map_or(0.0, |s| s.spacing_before);
                                let advance = i64::from(first.vertical_pos)
                                    - i64::from(last.vertical_pos)
                                    - i64::from(last.line_height)
                                    - i64::from(last.line_spacing);
                                Some(
                                    (advance - i64::from(px_to_hwpunit(spacing, self.dpi))).abs()
                                        <= 1,
                                )
                            })
                            .unwrap_or(false);
                        let own_line_band = (!self.profile.get().session_edited()
                            && !line_follows_previous
                            && para.controls.len() == 1)
                            .then(|| {
                                let line = para.line_segs.first()?.vertical_pos;
                                let origin = stored_own_band_first_line_origin_hu(para)?;
                                let previous_end = crate::renderer::stored_previous_flow_end_hu(
                                    paragraphs, para_index,
                                )?;
                                // 앞 문단 마지막 줄의 줄 간격과 문단 간격만으로 닿는 줄은 개체가 민 줄이
                                // 아니다. 띠가 그 줄 간격 안에 들어갈 만큼 얇아도 개체는 문단 원점에서
                                // 오프셋만큼 내려간다(문서 #739 1쪽: 줄 10200 = 앞 줄 6600 + 1500 + 2100,
                                // 사각형 1014 + 460).
                                let previous = paragraphs.get(para_index.checked_sub(1)?)?;
                                let previous_line = previous.line_segs.last()?;
                                let paragraph_gap = styles
                                    .para_styles
                                    .get(previous.para_shape_id as usize)
                                    .map_or(0.0, |style| style.spacing_after)
                                    + styles
                                        .para_styles
                                        .get(para.para_shape_id as usize)
                                        .map_or(0.0, |style| style.spacing_before);
                                let undisplaced = hwpunit_to_px(
                                    previous_line.vertical_pos
                                        + previous_line.line_height
                                        + previous_line.line_spacing.max(0),
                                    self.dpi,
                                ) + paragraph_gap;
                                if (hwpunit_to_px(line, self.dpi) - undisplaced).abs() <= 0.5 {
                                    return None;
                                }
                                let host_y = para_start_y.get(&para_index)?;
                                let placed = col_area.y + hwpunit_to_px(line, self.dpi);
                                (origin >= previous_end && (host_y - placed).abs() <= 0.5)
                                    .then(|| hwpunit_to_px(line - origin, self.dpi))
                            })
                            .flatten();
                        let stored_object_end = (!self.profile.get().session_edited())
                            .then(|| {
                                let host_y = *para_start_y.get(&para_index)?;
                                let placement =
                                    crate::renderer::float_placement::column_ole_placement(
                                        shape, host_y, self.dpi,
                                    )?;
                                stored_successor_at_object_end(
                                    para,
                                    paragraphs.get(para_index + 1),
                                    host_y,
                                    placement.occupied_bottom,
                                    self.dpi,
                                )
                            })
                            .flatten();
                        if let Some(end) = stored_object_end {
                            result_y = result_y.max(end);
                        } else if let Some(band) = own_line_band {
                            if let Some(host_y) = para_start_y.get_mut(&para_index) {
                                *host_y -= band;
                            }
                        } else if let Some(&host_y) = para_start_y.get(&para_index).filter(|_| {
                            super::composer::shape_caption_for_layout(shape).is_none()
                                && crate::renderer::textless_host_line_above_topbottom_float(
                                    paragraphs, para_index, common,
                                )
                        }) {
                            // 줄 상자 아래에서 시작하는 띠는 그림과 같이 문단 위끝 + 오프셋에서
                            // 재고, 다음 문단은 줄 끝과 띠 끝 중 아래에서 시작한다(문서 이슈 #785
                            // 507쪽: 줄 4400 + 오프셋 1499 + 묶음 12394 = 다음 줄 18293).
                            let offset = crate::renderer::float_placement::signed_hwpunit(
                                common.vertical_offset,
                            );
                            result_y = result_y.max(
                                host_y + hwpunit_to_px(offset, self.dpi) + shape_h + margin_bottom,
                            );
                        } else if !band_already_consumed {
                            result_y = result_y.max(occupied_bottom);
                        }
                    }
                }
            }
        }
        accepted_shape_frame
            .map(|frame| col_area.y + frame.occupied_bottom)
            .unwrap_or(result_y)
    }
}
