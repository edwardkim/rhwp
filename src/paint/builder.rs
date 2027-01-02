use crate::model::style::UnderlineType;
use crate::paint::font_glyph::lower_font_native_glyph_sidecars_excluding;
use crate::paint::layer_tree::{
    CacheHint, ClipKind, GroupKind, LayerNode, LayerNodeKind, LayerOutputOptions, PageLayerTree,
};
use crate::paint::paint_op::{PaintOp, TextDecorationKind};
use crate::paint::paper_viewport::PagePaintContext;
use crate::paint::profile::RenderProfile;
use crate::paint::shaping_glyph::lower_horizontal_shaping_page_sidecars;
use crate::paint::shaping_glyph_vertical::lower_vertical_shaping_page_sidecars;
use crate::paint::EmbeddedFontFace;
use crate::renderer::render_tree::{
    BoundingBox, ControlCode, GroupNode, NodeId, PageRenderTree, RectangleNode, RenderNode,
    RenderNodeType, TextRunNode,
};
use std::borrow::Cow;
use std::collections::HashMap;

mod body_clip;
mod page_square_order;
mod print_gradient;

#[derive(Clone, Copy)]
struct ImagePaintFrame {
    source: BoundingBox,
    paint: BoundingBox,
    device_alpha_bands: bool,
}

impl ImagePaintFrame {
    fn border_frame(self, border: BoundingBox) -> BoundingBox {
        // 외곽선의 원본 여백은 선폭에서 결정된다. 그림의 인쇄 프레임을
        // 따라 이동하되, 바깥으로 확장된 테두리를 그림 크기로 덮어쓰지 않는다.
        BoundingBox::new(
            self.paint.x + (border.x - self.source.x),
            self.paint.y + (border.y - self.source.y),
            self.paint.width + (border.width - self.source.width),
            self.paint.height + (border.height - self.source.height),
        )
    }
}

/// semantic render tree를 visual layer tree로 내린다.
pub struct LayerBuilder {
    profile: RenderProfile,
    layout_dpi: f64,
    image_reference_origin: (f64, f64),
    image_page_size: (f64, f64),
    output_options: LayerOutputOptions,
    bin_data_epoch: u32,
    page_context: Option<PagePaintContext>,
    image_frames: HashMap<NodeId, ImagePaintFrame>,
    metafile_device_pixel_width: Option<f64>,
    hancom2024_print_bitmap: bool,
    print_png_rgb555: Option<bool>,
    print_bmp_full_color: bool,
    print_jpeg_full_color: bool,
    fill_only_hairline_picture_borders: bool,
    metafile_fonts: super::metafile_fonts::MetafileFonts,
    prior_print_solid_fill: bool,
    hangul2024_print: bool,
    print_2024_raster: Option<bool>,
    metafile_catalogue: Option<std::sync::Arc<super::metafile_print::Catalogue>>,
    shape_group_depth: usize,
    /// 짓고 있는 묶음의 도형 그림자. 묶음 밖이나 도형의 자식을 지을 때는 `None` 이다.
    group_shadows: Option<Vec<LayerNode>>,
    print_crop_marks: bool,
    pdf_pictures: bool,
    print_zoom: Option<(f64, f64)>,
    prior_print_alpha_order: u8,
    print_alpha_order: u8,
}

impl LayerBuilder {
    pub fn new(profile: RenderProfile) -> Self {
        Self {
            profile,
            layout_dpi: crate::renderer::DEFAULT_DPI,
            image_reference_origin: (0.0, 0.0),
            image_page_size: (0.0, 0.0),
            output_options: LayerOutputOptions::default(),
            bin_data_epoch: 0,
            page_context: None,
            image_frames: HashMap::new(),
            metafile_device_pixel_width: None,
            hancom2024_print_bitmap: false,
            print_png_rgb555: None,
            print_bmp_full_color: false,
            print_jpeg_full_color: false,
            fill_only_hairline_picture_borders: false,
            metafile_fonts: Default::default(),
            prior_print_solid_fill: false,
            hangul2024_print: false,
            print_2024_raster: None,
            metafile_catalogue: None,
            shape_group_depth: 0,
            group_shadows: None,
            print_crop_marks: false,
            pdf_pictures: false,
            print_zoom: None,
            prior_print_alpha_order: 0,
            print_alpha_order: 0,
        }
    }

    /// 인쇄 품질 계산에 사용할 실제 레이아웃 DPI다.
    pub(crate) fn with_layout_dpi(mut self, dpi: f64) -> Self {
        if dpi.is_finite() && dpi > 0.0 {
            self.layout_dpi = dpi;
        }
        self
    }

    /// 원본 형식과 분리된 출력 장치 픽셀의 레이아웃 단위 크기다.
    pub fn with_metafile_device_pixel_width(mut self, width: Option<f64>) -> Self {
        self.metafile_device_pixel_width = width.filter(|v| v.is_finite() && *v > 0.0);
        self
    }

    /// 그림 색의 출력 세대를 장치 픽셀 값과 독립적으로 전달한다.
    pub fn with_hancom2024_print_bitmap(mut self, enabled: bool) -> Self {
        self.hancom2024_print_bitmap = enabled && self.profile == RenderProfile::Print;
        self
    }

    pub(crate) fn with_print_png_rgb555(mut self, enabled: Option<bool>) -> Self {
        self.print_png_rgb555 = enabled;
        self
    }

    pub(crate) fn with_fill_only_hairline_picture_borders(mut self, enabled: bool) -> Self {
        self.fill_only_hairline_picture_borders = enabled && self.profile == RenderProfile::Print;
        self
    }

    pub(crate) fn with_print_bmp_full_color(mut self, enabled: bool) -> Self {
        self.print_bmp_full_color = enabled;
        self
    }

    pub(crate) fn with_print_jpeg_full_color(mut self, enabled: bool) -> Self {
        self.print_jpeg_full_color = enabled;
        self
    }

    pub fn with_output_options(mut self, output_options: LayerOutputOptions) -> Self {
        self.output_options = output_options;
        self
    }

    pub fn with_bin_data_epoch(mut self, bin_data_epoch: u32) -> Self {
        self.bin_data_epoch = bin_data_epoch;
        self
    }

    pub(crate) fn with_metafile_fonts(
        mut self,
        fonts: &super::metafile_fonts::MetafileFonts,
    ) -> Self {
        self.metafile_fonts = fonts.clone();
        self
    }

    pub(crate) fn with_prior_print_solid_fill(mut self, filled: bool) -> Self {
        self.prior_print_solid_fill = filled;
        self
    }

    pub(crate) fn with_prior_print_alpha_order(mut self, order: u8) -> Self {
        self.prior_print_alpha_order = order;
        self
    }

    pub(crate) fn page_print_alpha_count(tree: &PageRenderTree) -> (u8, bool) {
        fn visit(node: &RenderNode, count: &mut u8, found: &mut bool) {
            if !node.visible || node.editor_only {
                return;
            }
            if let RenderNodeType::Image(image) = &node.node_type {
                if !image.is_nonprinting_picture()
                    && crate::renderer::image_resolver::print_transparent_png(image)
                {
                    *count = count.wrapping_add(1);
                    *found = true;
                }
            }
            for child in crate::renderer::paint_order::children(node) {
                visit(child, count, found);
            }
        }
        let (mut count, mut found) = (0, false);
        visit(&tree.root, &mut count, &mut found);
        (count, found)
    }

    pub(crate) fn with_hangul2024_print(mut self, enabled: bool) -> Self {
        self.hangul2024_print = enabled;
        self.print_2024_raster = Some(enabled);
        self
    }

    /// 문서에 저장된 인쇄 배율. 인쇄 프로필에서만 쪽 원점을 기준으로 적용한다.
    pub(crate) fn with_print_zoom(mut self, zoom: Option<(f64, f64)>) -> Self {
        self.print_zoom = zoom.filter(|_| self.profile == RenderProfile::Print);
        self
    }

    pub(crate) fn with_print_crop_marks(mut self, enabled: bool) -> Self {
        self.print_crop_marks = enabled && self.profile == RenderProfile::Print;
        self
    }

    /// PDF에 실을 그림은 인쇄 장치의 전송 단위로 나누지 않는다. 띠로 나눈 큰 그림은 뷰어가 띠마다
    /// 가장자리를 다듬어 경계에 바탕이 비치므로 한 장으로 싣고, 투명 PNG는 배치마다 다른 600dpi
    /// 이진 마스크 대신 원본 화소와 연속 알파를 쓴다. 래스터와 인쇄 출력의 트리는 바꾸지 않는다.
    pub(crate) fn with_pdf_pictures(mut self, enabled: bool) -> Self {
        self.pdf_pictures = enabled && self.profile == RenderProfile::Print;
        self
    }

    pub(crate) fn node_has_print_solid_fill(node: &RenderNode, hangul2024_print: bool) -> bool {
        PagePaintContext::node_has_print_solid_fill(node, hangul2024_print)
    }

    pub fn build(&mut self, tree: &PageRenderTree) -> PageLayerTree {
        self.build_with_embedded_fonts(tree, &[])
    }

    pub(crate) fn with_metafile_catalogue(
        mut self,
        catalogue: Option<std::sync::Arc<super::metafile_print::Catalogue>>,
    ) -> Self {
        self.metafile_catalogue = catalogue;
        self
    }

    pub fn build_with_embedded_fonts(
        &mut self,
        tree: &PageRenderTree,
        fonts: &[EmbeddedFontFace<'_>],
    ) -> PageLayerTree {
        self.build_with_print_footer(tree, fonts, None, None)
    }

    pub(crate) fn build_with_print_footer(
        &mut self,
        tree: &PageRenderTree,
        fonts: &[EmbeddedFontFace<'_>],
        footer: Option<super::automatic_print_footer::AutomaticPrintFooter<'_>>,
        image_pool: Option<&super::resources::ImageResourcePool>,
    ) -> PageLayerTree {
        if self.profile == RenderProfile::Print
            && !fonts.is_empty()
            && (super::metafile::has_wmf(&tree.root)
                || super::text_shadow::needs_font_metrics(&tree.root)
                || super::dot_leader::needs_font_program(&tree.root))
        {
            for font in fonts {
                let _ = self
                    .metafile_fonts
                    .register(font.family, font.bytes, font.face_index);
                if let Some(alias) = font.alternate_family {
                    let _ = self
                        .metafile_fonts
                        .register(alias, font.bytes, font.face_index);
                }
            }
        }
        let (page_width, page_height) = match &tree.root.node_type {
            RenderNodeType::Page(page) => (page.width, page.height),
            _ => (tree.root.bbox.width, tree.root.bbox.height),
        };

        let context = PagePaintContext::new(self.profile, page_width, page_height)
            .with_hangul2024_print(self.hangul2024_print)
            .with_implicit_footer_number(tree.frame.implicit_print_footer_number);
        self.image_page_size = (page_width, page_height);
        fn first_column(node: &RenderNode) -> Option<(f64, f64)> {
            if matches!(node.node_type, RenderNodeType::Column(_)) {
                Some((node.bbox.x, node.bbox.y))
            } else {
                node.children.iter().find_map(first_column)
            }
        }
        self.image_reference_origin = first_column(&tree.root).unwrap_or((0.0, 0.0));
        let logical_width = page_width;
        let (page_width, page_height) = context.output_size();
        self.page_context = Some(context);
        self.print_alpha_order = self.prior_print_alpha_order;
        self.image_frames.clear();

        let mut children = self.build_children(&tree.root, &tree.root);
        page_square_order::merge_square_page_order(&mut children, || {
            page_square_order::page_object_paths(&tree.root)
        });
        if self.profile == RenderProfile::Print {
            if let Some(footer) =
                footer.and_then(|footer| footer.layer(logical_width, self.layout_dpi))
            {
                children.push(footer);
            }
        }
        if self.print_crop_marks {
            // 한컴 Print의 재단선은 종이 네 모서리를 중심으로 10mm씩 뻗는다.
            // 종이 바깥 부분은 출력 장치가 자르며 화면 조판에는 참여하지 않는다.
            let length = self.layout_dpi * 10.0 / 25.4;
            let style = crate::renderer::LineStyle {
                width: self.layout_dpi * 0.12 / 72.0,
                color: 0,
                ..Default::default()
            };
            let mut ops = Vec::with_capacity(8);
            for (x, y) in [
                (0.0, 0.0),
                (page_width, 0.0),
                (0.0, page_height),
                (page_width, page_height),
            ] {
                for (x1, y1, x2, y2) in [
                    (x - length, y, x + length, y),
                    (x, y - length, x, y + length),
                ] {
                    let line =
                        crate::renderer::render_tree::LineNode::new(x1, y1, x2, y2, style.clone());
                    ops.push(PaintOp::line(line.ink_bbox(), line));
                }
            }
            children.push(LayerNode::leaf(tree.root.bbox, None, ops));
        }
        let root = LayerNode::group(
            tree.root.bbox,
            Some(tree.root.id),
            children,
            self.cache_hint_for(&tree.root.node_type),
            GroupKind::Generic,
        )
        .with_layer(tree.root.layer);

        let mut layer_tree =
            PageLayerTree::with_profile(page_width, page_height, root, self.profile)
                .with_output_options(self.output_options)
                .with_bin_data_epoch(self.bin_data_epoch);
        layer_tree
            .resources
            .set_print_2024_raster(self.print_2024_raster);
        publish_line_decoration_trims(&mut layer_tree.root);
        // Vertical exact-source publication owns its leaf slots first. The
        // horizontal and nominal lowerers remain independent and only share
        // the final claim set used to suppress duplicate nominal GlyphRuns.
        let mut claimed_glyph_run_sources = lower_vertical_shaping_page_sidecars(
            &mut layer_tree.root,
            &tree.frame,
            &mut layer_tree.resources,
        );
        claimed_glyph_run_sources.extend(lower_horizontal_shaping_page_sidecars(
            &mut layer_tree.root,
            tree.frame.horizontal_shaping_sidecars(),
            &mut layer_tree.resources,
        ));
        if !self.hangul2024_print {
            context.publish_text_ink_em(&mut layer_tree.root, &claimed_glyph_run_sources);
        }
        lower_font_native_glyph_sidecars_excluding(
            &mut layer_tree.root,
            &mut layer_tree.resources,
            fonts,
            &claimed_glyph_run_sources,
            image_pool,
        );
        context.publish_table_border_geometry(&mut layer_tree.root);
        context.publish_decoration_geometry(&mut layer_tree.root);
        context.publish_glyph_geometry(
            &mut layer_tree.root,
            self.prior_print_solid_fill,
            self.hangul2024_print,
        );
        if let Some((zoom_x, zoom_y)) = self.print_zoom {
            // 한/글은 종이 크기를 그대로 두고 쪽 원점에서 내용 전체를 배율만큼 줄이거나 늘린다.
            // 괘선 굵기와 글자도 함께 바뀌므로 완성된 쪽 내용을 한 변환 묶음에 담는다.
            if let LayerNodeKind::Group { children, .. } = &mut layer_tree.root.kind {
                let content = LayerNode::group(
                    tree.root.bbox,
                    None,
                    std::mem::take(children),
                    CacheHint::None,
                    GroupKind::Group(crate::renderer::render_tree::GroupNode {
                        paint_transform: Some([zoom_x, 0.0, 0.0, zoom_y, 0.0, 0.0]),
                        section_index: None,
                        para_index: None,
                        control_index: None,
                        cell_context: None,
                    }),
                );
                // 배율과 관계없이 종이 전체는 흰 바탕이다.
                let paper = BoundingBox::new(0.0, 0.0, page_width, page_height);
                children.push(LayerNode::leaf(
                    paper,
                    None,
                    vec![PaintOp::page_background(
                        paper,
                        crate::renderer::render_tree::PageBackgroundNode {
                            background_color: Some(0x00FF_FFFF),
                            border_color: None,
                            border_width: 0.0,
                            gradient: None,
                            image: None,
                        },
                    )],
                ));
                children.push(content);
            }
        }
        crate::diagnostics::perf_counters::record_layer_tree_build();
        layer_tree
    }

    fn build_children(&mut self, node: &RenderNode, source: &RenderNode) -> Vec<LayerNode> {
        let previous_origin = self.image_reference_origin;
        if matches!(node.node_type, RenderNodeType::Column(_)) {
            self.image_reference_origin = (node.bbox.x, node.bbox.y);
        }
        let previous_context = self.page_context;
        let previous_group_depth = self.shape_group_depth;
        // 한/글은 묶음 안 도형의 그림자를 모두 그린 뒤 도형들을 그린다. 채운 도형이 뒤에 있으면
        // 그 앞 도형의 그림자를 덮는다(문서 #680 7쪽: 흰 바탕 사각형의 채우기만 없애 인쇄하면
        // 안쪽 사각형들의 그림자가 나타난다).
        let previous_shadows = std::mem::replace(
            &mut self.group_shadows,
            matches!(&node.node_type, RenderNodeType::Group(group) if group.control_index.is_some())
                .then(Vec::new),
        );
        if matches!(&node.node_type, RenderNodeType::Group(_)) {
            self.shape_group_depth += 1;
        }
        self.page_context = self.page_context.map(|context| context.for_children(node));
        if matches!(&node.node_type, RenderNodeType::Group(group) if group.paint_transform.is_some())
        {
            self.page_context = self
                .page_context
                .map(PagePaintContext::without_rectangle_mapping);
        }
        let mut previous_text = None;
        let mut children = crate::renderer::paint_order::children(source)
            .filter_map(|child| {
                let layer = self.build_node(child, previous_text);
                previous_text = match &child.node_type {
                    RenderNodeType::TextRun(run) => Some(run),
                    _ => None,
                };
                let layer = layer?;
                Some(match source.text_box_counter_transform(child, node.bbox) {
                    Some(matrix) => super::parallel_shadow::transformed(layer, matrix),
                    None => layer,
                })
            })
            .collect::<Vec<_>>();
        if let Some(mut shadows) = std::mem::replace(&mut self.group_shadows, previous_shadows) {
            if !shadows.is_empty() {
                shadows.append(&mut children);
                children = shadows;
            }
        }
        if self.profile == RenderProfile::Print
            && !self.hangul2024_print
            && matches!(source.node_type, RenderNodeType::Column(_))
        {
            if let Some(context) = self.page_context {
                print_gradient::insert_text_backdrops(source, context, &mut children);
            }
        }
        self.page_context = previous_context;
        self.shape_group_depth = previous_group_depth;
        if self.output_options.show_control_codes {
            let label = match &node.node_type {
                // 그림·수식은 전용 paint 하위화 경로에서 조판부호를 생성한다.
                RenderNodeType::Image(_) | RenderNodeType::Equation(_) => None,
                _ => node.control_code_label(),
            };
            if let Some(label) = label {
                children.push(
                    LayerNode::leaf(
                        node.bbox,
                        Some(node.id),
                        vec![PaintOp::control_label(node.bbox, label)],
                    )
                    .with_layer(node.layer),
                );
            }
        }
        self.image_reference_origin = previous_origin;
        children
    }

    fn build_node(
        &mut self,
        node: &RenderNode,
        previous_text: Option<&TextRunNode>,
    ) -> Option<LayerNode> {
        if !node.visible || (node.editor_only && !self.profile.shows_editor_visuals()) {
            return None;
        }
        if !self.profile.shows_editor_visuals()
            && match &node.node_type {
                RenderNodeType::Placeholder(placeholder) => {
                    placeholder.kind
                        == crate::renderer::render_tree::PlaceholderKind::MissingPicture
                }
                // 편집용 미지정·연결 그림 표시와 Print가 지원하지 않는 Picture 코덱.
                RenderNodeType::Image(image) => image.is_nonprinting_picture(),
                _ => false,
            }
        {
            return None;
        }

        let Some(paths) = &node.paint_clip else {
            return self.build_unclipped(node, node, previous_text);
        };
        // 자르기 경로는 그림자와 본체를 함께 감싼다.
        let group_shadows = self.group_shadows.take();
        let child = self.build_unclipped(node, node, previous_text);
        self.group_shadows = group_shadows;
        let child = child?;
        Some(LayerNode {
            bounds: node.bbox,
            source_node_id: Some(node.id),
            layer: node.layer,
            kind: LayerNodeKind::ClipPath {
                paths: paths.clone(),
                child: Box::new(child),
            },
        })
    }

    /// 변환하는 것은 현재 노드의 기하뿐이다. 자식은 원본에서 한 번만 순회한다.
    fn build_unclipped(
        &mut self,
        node: &RenderNode,
        source: &RenderNode,
        previous_text: Option<&TextRunNode>,
    ) -> Option<LayerNode> {
        // 인쇄 상자만 덮어쓰더라도 원본 그림 바이트는 그대로 빌린다.
        let kind = &node.node_type;
        let mut print_node;
        let node = if let Some(bbox) = node
            .print_bbox
            .filter(|_| !self.profile.shows_editor_visuals())
            .or_else(|| narrow_text_box(node, &source.children))
        {
            print_node = node.paint_header();
            print_node.bbox = bbox;
            &print_node
        } else {
            node
        };

        // 기울인 도형은 원래 크기로 그린 몸체·글을 한 변환 묶음으로 기울인다.
        if let Some(skew) = node_skew(node) {
            let mut local = node.paint_header();
            clear_skew(&mut local);
            // 한/글 12.30은 그림자를 기울인 외곽에서 다시 잰다: 기울인 실루엣을 기울인 외접 상자 기준 그림자 행렬로 옮긴다.
            let [x, y, w, h] = crate::model::shape::shadow::transformed_box(
                skew,
                [node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height],
            );
            if let Some(parts) =
                super::parallel_shadow::split_on(&local, BoundingBox::new(x, y, w, h))
            {
                let shadow =
                    self.build_unclipped(&parts.silhouette, &parts.silhouette, previous_text)?;
                let shadow = super::parallel_shadow::transformed(
                    super::parallel_shadow::transformed(shadow, skew),
                    parts.matrix,
                );
                let body = self.build_unclipped(&parts.body, source, previous_text)?;
                let body = super::parallel_shadow::transformed(body, skew);
                if let Some(shadows) = &mut self.group_shadows {
                    shadows.push(shadow);
                    return Some(body);
                }
                let mut group = LayerNode::group(
                    node.bbox,
                    Some(node.id),
                    vec![shadow, body],
                    CacheHint::None,
                    GroupKind::Generic,
                )
                .with_layer(node.layer);
                group.bounds = group.visual_bounds(true);
                return Some(group);
            }
            let child = self.build_unclipped(&local, source, previous_text)?;
            let mut group = LayerNode::group(
                node.bbox,
                Some(node.id),
                vec![child],
                CacheHint::None,
                GroupKind::Group(GroupNode {
                    paint_transform: Some(skew),
                    section_index: None,
                    para_index: None,
                    control_index: None,
                    cell_context: None,
                }),
            )
            .with_layer(node.layer);
            group.bounds = group.visual_bounds(true);
            return Some(group);
        }

        if let Some(parts) = super::parallel_shadow::split(node) {
            let shadow =
                self.build_unclipped(&parts.silhouette, &parts.silhouette, previous_text)?;
            let shadow = super::parallel_shadow::transformed(shadow, parts.matrix);
            let body = self.build_unclipped(&parts.body, source, previous_text)?;
            if let Some(shadows) = &mut self.group_shadows {
                shadows.push(shadow);
                return Some(body);
            }
            let mut group = LayerNode::group(
                node.bbox,
                Some(node.id),
                vec![shadow, body],
                CacheHint::None,
                GroupKind::Generic,
            )
            .with_layer(node.layer);
            group.bounds = group.visual_bounds(true);
            return Some(group);
        }

        // A rectangle transform owns its text/clip descendants too. Primitive
        // paint transforms affect only the outline, so move it to one common
        // subtree group and clear the primitive transform to avoid double use.
        if let RenderNodeType::Rectangle(rect) = &node.node_type {
            if rect.transform.has_transform() && !source.children.is_empty() {
                let matrix = rect.transform.matrix_about(node.bbox);
                let mut local = node.paint_header();
                if let RenderNodeType::Rectangle(rect) = &mut local.node_type {
                    rect.transform = Default::default();
                }
                let previous_context = self.page_context;
                self.page_context = self
                    .page_context
                    .map(PagePaintContext::without_rectangle_mapping);
                let child = self.build_unclipped(&local, source, previous_text);
                self.page_context = previous_context;
                let child = child?;
                let mut group = LayerNode::group(
                    node.bbox,
                    Some(node.id),
                    vec![child],
                    CacheHint::None,
                    GroupKind::Group(crate::renderer::render_tree::GroupNode {
                        paint_transform: Some(matrix),
                        section_index: rect.section_index,
                        para_index: rect.para_index,
                        control_index: rect.control_index,
                        cell_context: None,
                    }),
                )
                .with_layer(node.layer);
                group.bounds = group.visual_bounds(true);
                return Some(group);
            }
        }

        let mut image_fill_clip = None;
        let mut picture_shadow = None;
        let mut shadow_over_picture = false;
        let mut image_band_bounds = None;
        let own_ops = match kind {
            RenderNodeType::PageBackground(background) => Some(vec![PaintOp::page_background(
                node.bbox,
                background.clone(),
            )]),
            RenderNodeType::TextRun(run) => {
                let mut run = run.clone();
                let bbox = self.page_context.map_or(node.bbox, |context| {
                    context.place_implicit_footer_number(
                        node.id,
                        &mut run,
                        node.bbox,
                        self.layout_dpi,
                    )
                });
                if run
                    .char_overlap
                    .as_ref()
                    .is_some_and(|overlap| overlap.empty_ink)
                {
                    // 조판에 사용한 원문과 프레임은 유지하고, paint 복제본의 잉크만 비운다.
                    run.display_text = Some(String::new());
                }
                let mut leader_paths = Vec::new();
                // 연속 글자 그림자는 2020·2024 Print에서 같은 장치 계약이다.
                // 글꼴 기반 공통 계획을 특정 조판 세대에 한정하지 않는다.
                if self.profile == RenderProfile::Print && !run.is_vertical {
                    if run.style.shadow_type == 2 {
                        // 준비된 TextRun의 전송·재생은 원본 SFNT를 다시 요구하지 않는다.
                        // 이미 확정한 계획을 빈 재조회 결과로 지우지 않는다.
                        if run.style.continuous_shadow.is_none() {
                            run.style.continuous_shadow = super::text_shadow::prepare(
                                &self.metafile_fonts,
                                run.display_or_text(),
                                &run.style,
                                self.layout_dpi,
                            );
                        }
                        if let Some(plan) = &run.style.continuous_shadow {
                            [run.style.shadow_offset_x, run.style.shadow_offset_y] = plan.extent();
                        }
                    } else {
                        run.style.continuous_shadow = None;
                    }
                    if self.hangul2024_print {
                        leader_paths =
                            super::dot_leader::prepare(&self.metafile_fonts, node.bbox, &mut run);
                    }
                }
                let mut ops = text_run_ops(bbox, run, self.output_options, previous_text);
                ops.extend(
                    leader_paths
                        .into_iter()
                        .map(|path| PaintOp::path(node.bbox, path)),
                );
                Some(ops)
            }
            RenderNodeType::FootnoteMarker(marker) => {
                Some(vec![PaintOp::footnote_marker(node.bbox, marker.clone())])
            }
            RenderNodeType::Line(line) => Some(
                line.paint_strokes()
                    .map(|stroke| PaintOp::line(node.bbox, stroke))
                    .collect(),
            ),
            RenderNodeType::Rectangle(rect) => {
                let mut rect = rect.clone();
                let pixel = self
                    .metafile_device_pixel_width
                    .filter(|_| self.hancom2024_print_bitmap);
                let image_owner = rect
                    .image_frame_owner
                    .and_then(|owner| self.image_frames.get(&owner));
                if let Some(context) = self.page_context {
                    // 그림의 물리 띠·외곽 pen은 비트맵 색상 세대와 별개의
                    // Print 계약이다. 독립 2022·2024 Print가 같은 600dpi
                    // pen을 사용하며 일반 사각형의 세대별 좌표는 유지한다.
                    context.picture_border_pen(
                        &mut rect,
                        Some(self.layout_dpi / crate::renderer::print_picture_pen::DEVICE_DPI),
                        self.shape_group_depth > 0,
                        image_owner.is_some_and(|owner| {
                            owner.device_alpha_bands
                                || (self.fill_only_hairline_picture_borders
                                    && self.shape_group_depth == 0)
                        }),
                    );
                }
                let image_frame = image_owner.map(|frame| {
                    let source = if rect.picture_border_width_hu == Some(0) {
                        frame.source
                    } else {
                        node.bbox
                    };
                    self.page_context
                        .and_then(|context| context.picture_border_frame(source, &rect))
                        .unwrap_or_else(|| frame.border_frame(node.bbox))
                });
                let frame = image_frame.unwrap_or_else(|| {
                    self.page_context.map_or(node.bbox, |context| {
                        context.rectangle_frame(node, &mut rect, pixel)
                    })
                });
                let fill_frame = self
                    .page_context
                    .and_then(|context| context.rectangle_fill_frame(frame, &rect, pixel));
                // 이미 확정한 그림 테두리 frame은 다시 투영하지 않는다.
                let map_fill = |bounds, rect: &RectangleNode| {
                    if image_frame.is_some() {
                        bounds
                    } else {
                        self.page_context.map_or(bounds, |context| {
                            context.solid_fill_frame(bounds, rect, pixel, node)
                        })
                    }
                };
                if let Some(bands) = image_owner
                    .and_then(|owner| super::picture_border::cosmetic_ring(owner.paint, &rect))
                {
                    Some(bands)
                } else if let Some(fill_frame) = fill_frame {
                    let fill = super::rectangle_fill::take_fill(&mut rect);
                    Some(vec![
                        PaintOp::rectangle(map_fill(fill_frame, &fill), fill),
                        PaintOp::rectangle(frame, rect),
                    ])
                } else {
                    Some(vec![PaintOp::rectangle(map_fill(frame, &rect), rect)])
                }
            }
            RenderNodeType::Ellipse(ellipse) => {
                Some(vec![PaintOp::ellipse(node.bbox, ellipse.clone())])
            }
            RenderNodeType::Path(path) => Some(vec![PaintOp::path(node.bbox, path.clone())]),
            RenderNodeType::Image(image) => {
                let transparent_png = self.profile == RenderProfile::Print
                    && crate::renderer::image_resolver::print_transparent_png(image);
                if transparent_png {
                    self.print_alpha_order = self.print_alpha_order.wrapping_add(1);
                }
                let keeps_alpha = transparent_png && self.pdf_pictures;
                let pixel = self
                    .metafile_device_pixel_width
                    .filter(|_| self.hancom2024_print_bitmap);
                let fill = self
                    .page_context
                    .and_then(|context| context.bitmap_fill_frame(node, image, pixel));
                let centered_fill_frame = fill.is_some()
                    && image.fill_mode == Some(crate::model::style::ImageFillMode::Center);
                let mut frame = if let Some(fill) = fill {
                    image_fill_clip = Some(fill.clip);
                    fill.image
                } else {
                    self.page_context
                        .map_or(node.bbox, |context| context.image_frame(node, image, pixel))
                };
                shadow_over_picture = image.outer_shadow.is_some_and(|shadow| shadow.inside);
                picture_shadow = crate::renderer::image_resolver::prepare_picture_shadow(
                    image,
                    frame,
                    self.layout_dpi,
                );
                if image_fill_clip.is_none()
                    && !node.layer.as_ref().is_some_and(|layer| layer.master_page)
                    && (self.hancom2024_print_bitmap
                        // 폭 0 테두리를 채움만으로 쓰는 인쇄 작업은 테두리가 그림 틀을 되묻는다.
                        || self.fill_only_hairline_picture_borders
                        || frame.x != node.bbox.x
                        || frame.y != node.bbox.y
                        || frame.width != node.bbox.width
                        || frame.height != node.bbox.height)
                {
                    self.image_frames.insert(
                        node.id,
                        ImagePaintFrame {
                            source: node.bbox,
                            paint: frame,
                            device_alpha_bands: false,
                        },
                    );
                }
                // PDF samples already carry display-space colour and continuous alpha.
                // Ordinary HWP pictures retain the Hancom Print contract.
                let pdf_samples = image
                    .data
                    .as_deref()
                    .is_some_and(crate::renderer::image_resolver::png_sampling::pdf_source);
                let mut ops = if let Some(path) = crate::renderer::pdf_stroke::project(image, frame)
                {
                    vec![PaintOp::path(frame, path)]
                } else {
                    // 인쇄 장치의 색 깊이가 충분하면 2024 Print도 JPEG 원본 RGB를 유지한다.
                    let full_color_jpeg = self.print_jpeg_full_color
                        && image
                            .data
                            .as_deref()
                            .is_some_and(|data| data.starts_with(&[0xff, 0xd8]));
                    let print_bitmap =
                        self.hancom2024_print_bitmap && !pdf_samples && !full_color_jpeg;
                    let mut soft_edge_payload =
                        crate::renderer::image_resolver::prepare_picture_soft_edge(
                            image,
                            frame,
                            node.bbox,
                            self.layout_dpi,
                            self.shape_group_depth == 0 && print_bitmap,
                        );
                    let soft_edge_prepared = soft_edge_payload.is_some();
                    // 띠·잘린 BMP는 원본을 버리므로 실제로 보관할 때까지 복사를 미룬다.
                    let mut image = if let Some(payload) = &soft_edge_payload {
                        let mut effect = image.with_data(Some(payload.data.clone()));
                        effect.crop = None;
                        effect.original_size_hu = None;
                        Cow::Owned(effect)
                    } else {
                        Cow::Borrowed(image)
                    };
                    if image.hancom2024_print_bitmap != print_bitmap {
                        image.to_mut().hancom2024_print_bitmap = print_bitmap;
                    }
                    if centered_fill_frame {
                        // 원본의 가운데 채움 속성은 유지하고, 공통 프레임으로
                        // 투영한 paint 연산만 그 프레임 전체에 그림을 재생한다.
                        image.to_mut().fill_mode =
                            Some(crate::model::style::ImageFillMode::FitToSize);
                    }
                    let group_projection = (self.shape_group_depth > 0
                        && image_fill_clip.is_none())
                    .then(|| {
                        super::group_picture::project(
                            image.to_mut(),
                            frame,
                            self.layout_dpi,
                            self.print_png_rgb555,
                            self.print_bmp_full_color,
                        )
                    })
                    .flatten();
                    // #8480 한글 2020·2022에서 두 축이 모두 A4보다 작은 문서는
                    // A4 매체에 인쇄된다. A4 폭을 그대로 쓰는 짧은 용지(#727)는
                    // 자체 높이로 표본을 잡아야 한다. 논리 위치와 클립은 바꾸지 않는다.
                    use crate::renderer::print_raster::PrintRasterFrame;
                    let bitmap_sheet = if !self.hancom2024_print_bitmap
                        && self.image_page_size.0
                            < crate::renderer::hwpunit_to_px(59_528, self.layout_dpi)
                        && self.image_page_size.1
                            < crate::renderer::hwpunit_to_px(84_189, self.layout_dpi)
                    {
                        (
                            crate::renderer::hwpunit_to_px(59_528, self.layout_dpi),
                            crate::renderer::hwpunit_to_px(84_189, self.layout_dpi),
                        )
                    } else {
                        self.image_page_size
                    };
                    let print_frame = (self.profile == RenderProfile::Print
                        && self.shape_group_depth == 0
                        && !soft_edge_prepared
                        && image_fill_clip.is_none())
                    .then(|| {
                        PrintRasterFrame::new(
                            bitmap_sheet,
                            self.image_reference_origin,
                            node.bbox,
                            self.layout_dpi,
                        )
                    })
                    .flatten();
                    if let Some((full, payload)) = group_projection {
                        image_fill_clip = Some(frame);
                        vec![PaintOp::image(full, image.into_owned(), Some(payload))]
                    } else if let Some((draw, clip, payload)) =
                        print_frame.and_then(|device_frame| {
                            crate::renderer::image_resolver::print_bottom_cropped_bmp(
                                &image,
                                frame,
                                node.bbox,
                                self.layout_dpi,
                                device_frame,
                                self.print_bmp_full_color,
                            )
                        })
                    {
                        image_fill_clip = Some(clip);
                        let mut image = image.with_data(None);
                        crate::renderer::image_resolver::normalize_resolved_image_window(
                            &mut image, &payload,
                        );
                        vec![PaintOp::image(draw, image, Some(payload))]
                    } else if let Some((draw, payload)) = print_frame.and_then(|_| {
                        crate::renderer::image_resolver::print_metafile_band_tail(
                            &image,
                            frame,
                            self.layout_dpi,
                        )
                    }) {
                        let mut image = image.with_data(None);
                        crate::renderer::image_resolver::normalize_resolved_image_window(
                            &mut image, &payload,
                        );
                        vec![PaintOp::image(draw, image, Some(payload))]
                    } else if let Some(bands) = print_frame.and_then(|device_frame| {
                        crate::renderer::image_resolver::print_jpeg_bands(
                            &image,
                            frame,
                            self.layout_dpi,
                            self.print_png_rgb555,
                            device_frame,
                            node.layer.as_ref().is_some_and(|layer| layer.master_page),
                            self.pdf_pictures,
                        )
                    }) {
                        image_band_bounds = Some(frame);
                        if bands
                            .first()
                            .is_some_and(|(draw, _)| draw.width > frame.width)
                        {
                            image_fill_clip = Some(frame);
                        }
                        // 띠의 출력 바이트는 원본 BinData와 독립이다.
                        let image = image.with_data(None);
                        bands
                            .into_iter()
                            .map(|(bbox, payload)| {
                                PaintOp::image(bbox, image.clone(), Some(payload))
                            })
                            .collect()
                    } else {
                        let mut image = image.into_owned();
                        if print_frame.is_some() && !self.hancom2024_print_bitmap && !pdf_samples {
                            crate::renderer::image_resolver::intersect_print_bitmap_crop(
                                &mut image,
                            );
                        }
                        crate::renderer::image_resolver::publish_print_jpeg_crop(&mut image);
                        let device_effect = soft_edge_payload.as_ref().is_some_and(|p| {
                            p.kind == crate::paint::ResolvedImageKind::OutputDeviceWindow
                        });
                        let resolved_effect = if device_effect {
                            soft_edge_payload.take()
                        } else {
                            None
                        };
                        let device_alpha = (transparent_png
                            && !keeps_alpha
                            && self.shape_group_depth == 0
                            && !soft_edge_prepared)
                            .then(|| self.page_context?.alpha_device_frame(node, &image))
                            .flatten()
                            .and_then(|(device_frame, grid)| {
                                let payload = grid.payload(&image, self.print_alpha_order)?;
                                Some((device_frame, payload))
                            });
                        let has_device_alpha = device_alpha.is_some();
                        let mut resolved = device_alpha
                            .map(|(device_frame, payload)| {
                                frame = device_frame;
                                self.image_frames.insert(
                                    node.id,
                                    ImagePaintFrame {
                                        source: node.bbox,
                                        paint: frame,
                                        device_alpha_bands: true,
                                    },
                                );
                                payload
                            })
                            .or(resolved_effect)
                            .or_else(|| {
                                (self.profile == RenderProfile::Print)
                                    .then(|| {
                                        crate::renderer::image_resolver::print_jpeg_payload(
                                            &image,
                                            frame,
                                            self.layout_dpi,
                                            self.print_png_rgb555,
                                            self.print_bmp_full_color,
                                        )
                                    })
                                    .flatten()
                            })
                            .or_else(|| {
                                if self.profile != RenderProfile::Print
                                    || self.hancom2024_print_bitmap
                                    || keeps_alpha
                                    || self.shape_group_depth > 0
                                    || image_fill_clip.is_some()
                                    || image.source_rect.is_some()
                                {
                                    return None;
                                }
                                let width =
                                    self.page_context?.image_codec_width_points(&image, frame)?;
                                crate::renderer::image_resolver::print_resampled_bitmap_window(
                                    &image,
                                    width,
                                    self.print_png_rgb555,
                                )
                            })
                            .or_else(|| {
                                if self.profile != RenderProfile::Print
                                    || self.hancom2024_print_bitmap
                                {
                                    return None;
                                }
                                super::metafile_print::payload(
                                    &image,
                                    node.bbox,
                                    self.image_page_size,
                                    self.image_reference_origin,
                                    self.layout_dpi,
                                    &self.metafile_fonts,
                                    self.metafile_catalogue.as_deref()?,
                                )
                            })
                            .or_else(|| {
                                pixel
                                    .and_then(|_| {
                                        self.page_context?.image_codec_width_points(&image, frame)
                                    })
                                    .and_then(|width| {
                                        crate::renderer::image_resolver::print_device_image_payload(
                                            &image,
                                            width,
                                            (
                                                node.bbox.width * 72.0 / self.layout_dpi,
                                                node.bbox.height * 72.0 / self.layout_dpi,
                                            ),
                                            self.shape_group_depth > 0,
                                            self.print_png_rgb555,
                                        )
                                    })
                            })
                            .or_else(|| {
                                pixel.and_then(|pixel| {
                                    super::metafile_surface::picture_payload(
                                        &image,
                                        frame,
                                        pixel,
                                        &self.metafile_fonts,
                                    )
                                })
                            })
                            .or_else(|| {
                                crate::paint::metafile::image_payload(
                                    &image,
                                    node.bbox,
                                    self.metafile_device_pixel_width,
                                    &self.metafile_fonts,
                                    self.profile == RenderProfile::Print,
                                )
                            });
                        if self.profile == RenderProfile::Print && !self.hancom2024_print_bitmap {
                            if let Some(payload) = resolved.as_mut() {
                                super::metafile_print::place_device_strokes(
                                    &image,
                                    node.bbox,
                                    self.image_page_size,
                                    self.image_reference_origin,
                                    self.layout_dpi,
                                    payload,
                                );
                                super::metafile_print::place_vector_replay(
                                    &image,
                                    node.bbox,
                                    self.layout_dpi,
                                    self.metafile_catalogue.as_deref(),
                                    payload,
                                );
                                super::metafile_print::place_monochrome_tiles(
                                    &image,
                                    node.bbox,
                                    self.layout_dpi,
                                    payload,
                                );
                                super::metafile_print::gray_mask::prepare(
                                    &image,
                                    node.bbox,
                                    self.image_page_size,
                                    self.image_reference_origin,
                                    self.layout_dpi,
                                    payload,
                                );
                            }
                        }
                        if let Some(window) =
                            crate::renderer::image_resolver::resolve_print_jpeg_window(
                                &mut image,
                                resolved.as_ref(),
                            )
                        {
                            resolved = Some(window);
                        }
                        if let Some(payload) = resolved.as_mut().filter(|p| {
                            crate::renderer::image_resolver::png_sampling::print_jpeg_transfer(
                                &p.data,
                            ) && !image.transform.has_transform()
                        }) {
                            if let Some(frame) = PrintRasterFrame::new(
                                bitmap_sheet,
                                self.image_reference_origin,
                                // 원본 꼭짓점이 정한 내부 그림 창에 맞춘 장치 표본이다.
                                // 개체의 흐름 프레임을 쓰면 작은 그림의 가운데 내용이 clip 밖으로 밀린다.
                                // 안쪽 여백이 있는 그림도 여백을 뺀 자리에 놓는다(문서 이슈 #644 13쪽).
                                if image.source_rect.is_some() || image.content_inset.is_some() {
                                    image.transformed_paint_bbox(&frame)
                                } else {
                                    node.bbox
                                },
                                self.layout_dpi,
                            ) {
                                frame.attach(&mut payload.data);
                            }
                        }
                        if self.profile == RenderProfile::Print && !has_device_alpha {
                            let source = crate::renderer::print_raster::PrintRasterFrame::new(
                                self.image_page_size,
                                self.image_reference_origin,
                                node.bbox,
                                self.layout_dpi,
                            );
                            if keeps_alpha {
                                image_fill_clip = image_fill_clip.or_else(|| {
                                    crate::renderer::image_resolver::print_alpha_visible_frame(
                                        &image, source?, frame,
                                    )
                                });
                            } else if let Some((alpha_frame, payload)) = source.and_then(|source| {
                                crate::renderer::image_resolver::print_alpha_payload(
                                    &image,
                                    source,
                                    self.layout_dpi,
                                )
                            }) {
                                frame = alpha_frame;
                                resolved = Some(payload);
                            }
                        }
                        // 일반 WMF도 실제 출력 장치 PNG로 준비된 뒤에는 PNG와 같은
                        // 물리 프레임을 소비한다. 중간 WMFC·별도 색/마스크 전달은 각
                        // 소유 경로를 유지하고, 준비 전 자원의 크기·원본 bbox는 바꾸지 않는다.
                        if self.hancom2024_print_bitmap
                            && !image.transform.has_transform()
                            && image.content_inset.is_none()
                            && image.source_rect.is_none()
                            && image.fill_mode.is_none()
                            && resolved.as_ref().is_some_and(|payload| {
                                payload.kind == crate::paint::ResolvedImageKind::OutputDevice
                                    && !payload.suppress_effects
                                    && crate::renderer::image_resolver::png_sampling::metafile_surface(
                                        &payload.data,
                                    )
                            })
                        {
                            frame = self.page_context.map_or(frame, |context| {
                                context.raster_image_frame(node, &image)
                            });
                            if let Some(owned) = self.image_frames.get_mut(&node.id) {
                                owned.paint = frame;
                            }
                        }
                        if self.profile == RenderProfile::Print
                            && !image.transform.has_transform()
                            && image.content_inset.is_none()
                            && image.source_rect.is_none()
                        {
                            // WMFC의 중간 표면도 JPEG·알파 그림과 같은 Print 장치
                            // 원점/clip을 사용한다. 최종 표식은 다시 축소하지 않는다.
                            if let Some((surface_frame, payload)) =
                                resolved.as_ref().and_then(|p| {
                                    crate::renderer::print_raster::PrintRasterFrame::new(
                                        self.image_page_size,
                                        self.image_reference_origin,
                                        node.bbox,
                                        self.layout_dpi,
                                    )
                                    .and_then(|source| {
                                        super::metafile_surface::print_frame_payload(p, source)
                                    })
                                })
                            {
                                frame = surface_frame;
                                resolved = Some(payload);
                            }
                        }
                        // 효과 바이트는 원본 bin ID의 지연 재조회로 복원할 수 없다.
                        // 동일 BinData의 무효과/다른 반경과 resource cache를 공유하지 않는다.
                        if soft_edge_prepared {
                            if let Some(payload) = resolved.as_mut() {
                                if payload.kind == crate::paint::ResolvedImageKind::FormatConverted
                                {
                                    payload.kind = crate::paint::ResolvedImageKind::SourceWindow;
                                }
                            } else {
                                resolved = soft_edge_payload;
                            }
                        }
                        if let Some(transfer) = print_frame.and_then(|device| {
                            crate::renderer::image_resolver::single_pixel_transfer_frame(
                                &image,
                                device,
                                self.layout_dpi,
                            )
                            .or_else(|| {
                                crate::renderer::image_resolver::window_transfer_frame(
                                    &image,
                                    resolved.as_ref(),
                                    device,
                                    self.layout_dpi,
                                )
                            })
                        }) {
                            image_fill_clip = Some(frame);
                            frame = transfer;
                        }
                        if self.profile == RenderProfile::Screen {
                            if let Some(payload) = resolved.as_mut() {
                                super::screen_bitmap::prepare(&image, payload);
                            }
                        }
                        vec![PaintOp::image(frame, image, resolved)]
                    }
                };
                if self.output_options.show_control_codes {
                    ops.push(PaintOp::control_label(frame, "[그림]"));
                }
                Some(ops)
            }
            RenderNodeType::Equation(equation) => {
                let mut ops = vec![PaintOp::equation(node.bbox, equation.clone())];
                if self.output_options.show_control_codes {
                    ops.push(PaintOp::control_label(node.bbox, "[수식]"));
                }
                Some(ops)
            }
            RenderNodeType::FormObject(form) => {
                Some(vec![PaintOp::form_object(node.bbox, form.clone())])
            }
            RenderNodeType::Placeholder(placeholder) => {
                Some(vec![PaintOp::placeholder(node.bbox, placeholder.clone())])
            }
            RenderNodeType::RawSvg(raw) => Some(vec![PaintOp::raw_svg(
                node.bbox,
                crate::paint::metafile::raw_svg(
                    raw,
                    self.layout_dpi,
                    self.metafile_device_pixel_width,
                    self.profile == RenderProfile::Print,
                ),
            )]),
            _ => None,
        };

        if let Some(ops) = own_ops {
            let own_bounds =
                image_band_bounds.unwrap_or_else(|| ops.first().map_or(node.bbox, PaintOp::bounds));
            let mut own_leaf =
                LayerNode::leaf(own_bounds, Some(node.id), ops).with_layer(node.layer);
            own_leaf = super::metafile_picture::lower(own_leaf);
            if let Some(clip) = image_fill_clip {
                own_leaf = LayerNode::clip_rect(
                    clip,
                    Some(node.id),
                    clip,
                    own_leaf,
                    ClipKind::PrintBitmapFill,
                )
                .with_layer(node.layer);
            }
            if let Some(shadow) = picture_shadow {
                let shadow =
                    LayerNode::leaf(shadow.bounds(), None, vec![shadow]).with_layer(node.layer);
                let layers = if shadow_over_picture {
                    vec![own_leaf, shadow]
                } else {
                    vec![shadow, own_leaf]
                };
                let mut group = LayerNode::group(
                    node.bbox,
                    Some(node.id),
                    layers,
                    CacheHint::None,
                    GroupKind::Generic,
                )
                .with_layer(node.layer);
                group.bounds = group.visual_bounds(true);
                own_leaf = group;
            }
            // 내부 문단이 없는 사각형도 원본 컨트롤 부호를 출력해야 한다.
            let has_source_marker = self.output_options.show_control_codes
                && matches!(node.control_code, ControlCode::Rectangle(_));
            return if source.children.is_empty() && !has_source_marker {
                Some(own_leaf)
            } else {
                let mut children = Vec::with_capacity(source.children.len() + 1);
                children.push(own_leaf);
                children.extend(self.build_children(node, source));
                Some(
                    LayerNode::group(
                        node.bbox,
                        Some(node.id),
                        children,
                        self.cache_hint_for(&node.node_type),
                        self.group_kind_for(&node.node_type),
                    )
                    .with_layer(node.layer),
                )
            };
        }

        match &node.node_type {
            RenderNodeType::Body {
                clip_rect: Some(clip),
            } => {
                let effective_clip = crate::renderer::render_tree::body_clip_with_editor_marks(
                    *clip,
                    self.output_options.show_paragraph_marks
                        || self.output_options.show_control_codes,
                );
                let child = LayerNode::group(
                    node.bbox,
                    Some(node.id),
                    self.build_children(node, source),
                    self.cache_hint_for(&node.node_type),
                    GroupKind::Body,
                );
                let effective_clip = self.body_flow_clip(&child, effective_clip);
                Some(
                    LayerNode::clip_rect(
                        node.bbox,
                        Some(node.id),
                        effective_clip,
                        child,
                        ClipKind::Body,
                    )
                    .with_layer(node.layer),
                )
            }
            RenderNodeType::TableCell(cell) if cell.clip => {
                let children = self.build_children(node, source);
                Some(super::cell_clip::build(
                    node,
                    &source.children,
                    cell,
                    children,
                    self.cache_hint_for(&node.node_type),
                ))
            }
            RenderNodeType::TextBox => {
                let clip = node
                    .print_clip_bbox
                    .filter(|_| !self.profile.shows_editor_visuals())
                    .unwrap_or(node.bbox);
                let child = LayerNode::group(
                    node.bbox,
                    Some(node.id),
                    self.build_children(node, source),
                    self.cache_hint_for(&node.node_type),
                    GroupKind::TextBox,
                );
                Some(
                    LayerNode::clip_rect(node.bbox, Some(node.id), clip, child, ClipKind::TextBox)
                        .with_layer(node.layer),
                )
            }
            _ => Some(
                LayerNode::group(
                    node.bbox,
                    Some(node.id),
                    self.build_children(node, source),
                    self.cache_hint_for(&node.node_type),
                    self.group_kind_for(&node.node_type),
                )
                .with_layer(node.layer),
            ),
        }
    }

    fn cache_hint_for(&self, node_type: &RenderNodeType) -> CacheHint {
        match node_type {
            RenderNodeType::Header | RenderNodeType::Footer | RenderNodeType::MasterPage => {
                CacheHint::StaticSubtree
            }
            RenderNodeType::PageBackground(_)
                if matches!(self.profile, RenderProfile::FastPreview) =>
            {
                CacheHint::PreferRaster
            }
            _ => CacheHint::None,
        }
    }

    fn group_kind_for(&self, node_type: &RenderNodeType) -> GroupKind {
        match node_type {
            RenderNodeType::MasterPage => GroupKind::MasterPage,
            RenderNodeType::Header => GroupKind::Header,
            RenderNodeType::Footer => GroupKind::Footer,
            RenderNodeType::Body { .. } => GroupKind::Body,
            RenderNodeType::Column(index) => GroupKind::Column(*index),
            RenderNodeType::FootnoteArea => GroupKind::FootnoteArea,
            RenderNodeType::TextLine(line) => GroupKind::TextLine(line.clone()),
            RenderNodeType::Table(table) => GroupKind::Table(table.clone()),
            RenderNodeType::TableCell(cell) => GroupKind::TableCell(cell.clone()),
            RenderNodeType::TextBox => GroupKind::TextBox,
            RenderNodeType::Group(group) => GroupKind::Group(group.clone()),
            _ => GroupKind::Generic,
        }
    }
}

fn line_decoration_trim_targets(
    children: &[LayerNode],
) -> Vec<(crate::paint::TextSourceSpan, usize)> {
    fn scan(
        node: &LayerNode,
        targets: &mut Vec<(crate::paint::TextSourceSpan, usize)>,
        finished: &mut bool,
    ) {
        if *finished {
            return;
        }
        match &node.kind {
            LayerNodeKind::Leaf { ops } => {
                for op in ops.iter().rev() {
                    if let PaintOp::TextRun {
                        run,
                        source: Some(source),
                        ..
                    } = op
                    {
                        // 문단 끝·명시적 줄바꿈의 공백은 서명란 등 저자 콘텐츠다.
                        // 공백이 별도 run으로 나뉘어도 앞 run까지 함께 보존한다.
                        if run.is_para_end || run.is_line_break_end {
                            targets.clear();
                            *finished = true;
                            return;
                        }
                        let trailing = run.text.chars().rev().take_while(|ch| *ch == ' ').count();
                        if trailing > 0 {
                            targets.push((source.clone(), trailing));
                        }
                        if run.text.chars().any(|ch| ch != ' ') {
                            *finished = true;
                            return;
                        }
                    }
                }
            }
            LayerNodeKind::Group { children, .. } => {
                for child in children.iter().rev() {
                    scan(child, targets, finished);
                    if *finished {
                        return;
                    }
                }
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                scan(child, targets, finished)
            }
        }
    }
    let mut targets = Vec::new();
    let mut finished = false;
    for child in children.iter().rev() {
        scan(child, &mut targets, &mut finished);
        if finished {
            break;
        }
    }
    // 가시 본문이 없는 공백 전용 줄은 밑줄 입력란일 수 있으므로 유지한다.
    if !finished {
        targets.clear();
    }
    targets
}

fn publish_line_decoration_trims(node: &mut LayerNode) {
    if let LayerNodeKind::Group {
        children,
        group_kind: GroupKind::TextLine(_),
        ..
    } = &mut node.kind
    {
        for (source, trim) in line_decoration_trim_targets(children) {
            set_decoration_trim_for_source(children, &source, trim);
        }
    }
    match &mut node.kind {
        LayerNodeKind::Group { children, .. } => {
            for child in children {
                publish_line_decoration_trims(child);
            }
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            publish_line_decoration_trims(child)
        }
        LayerNodeKind::Leaf { .. } => {}
    }
}

fn set_decoration_trim_for_source(
    nodes: &mut [LayerNode],
    source: &crate::paint::TextSourceSpan,
    trim: usize,
) {
    for node in nodes {
        match &mut node.kind {
            LayerNodeKind::Group { children, .. } => {
                set_decoration_trim_for_source(children, source, trim);
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                set_decoration_trim_for_source(std::slice::from_mut(child), source, trim);
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    if let PaintOp::TextDecoration {
                        source: Some(candidate),
                        trim_trailing_spaces,
                        ..
                    } = op
                    {
                        if candidate == source {
                            *trim_trailing_spaces = trim;
                        }
                    }
                }
            }
        }
    }
}

fn text_run_ops(
    bbox: crate::renderer::render_tree::BoundingBox,
    run: crate::renderer::render_tree::TextRunNode,
    output_options: LayerOutputOptions,
    previous: Option<&TextRunNode>,
) -> Vec<PaintOp> {
    let has_char_overlap = run.char_overlap.is_some();
    let show_text_marks = output_options.show_paragraph_marks || output_options.show_control_codes;
    let has_control_mark = show_text_marks
        && (run.is_para_end
            || run.is_line_break_end
            || run.text.chars().any(|ch| matches!(ch, ' ' | '\t')));
    // Legacy renderers bypass normal text decoration/leader paint for overlap runs.
    let has_tab_leader = !has_char_overlap && !run.style.tab_leaders.is_empty();
    let has_underline = !has_char_overlap && run.style.underline != UnderlineType::None;
    let has_strikethrough = !has_char_overlap && run.style.strikethrough;
    let has_emphasis_dot = !has_char_overlap && run.style.emphasis_dot > 0;

    let mut ops = Vec::with_capacity(
        1 + has_char_overlap as usize
            + has_control_mark as usize
            + has_tab_leader as usize
            + has_underline as usize
            + has_strikethrough as usize
            + has_emphasis_dot as usize,
    );
    super::syloti_marks::push_text(&mut ops, bbox, &run, previous);
    if has_char_overlap {
        ops.push(PaintOp::char_overlap(bbox, run.clone()));
    }
    if has_control_mark {
        ops.push(PaintOp::text_control_mark(bbox, run.clone()));
    }
    if has_tab_leader {
        ops.push(PaintOp::tab_leader(bbox, run.clone()));
    }
    if has_underline {
        ops.push(PaintOp::text_decoration(
            bbox,
            run.clone(),
            TextDecorationKind::Underline,
        ));
    }
    if has_strikethrough {
        ops.push(PaintOp::text_decoration(
            bbox,
            run.clone(),
            TextDecorationKind::Strikethrough,
        ));
    }
    if has_emphasis_dot {
        ops.push(PaintOp::text_decoration(
            bbox,
            run,
            TextDecorationKind::EmphasisDot,
        ));
    }
    ops
}

/// 문단 좌우 여백보다 좁은 칸이나 단에서는 줄과 런에 남은 폭이 음수다. 조판이 계산한 값은
/// 그대로 두고 레이어에는 같은 원점의 폭 0 상자를 싣는다. 재생은 글자를 상자의 원점부터 놓고
/// 폭은 읽지 않으므로 보이는 런도 그대로 그려진다. 줄은 자식이 차지한 자리까지 감싼다.
/// 유한하지 않은 값은 출력 검사가 거부하도록 남긴다.
fn narrow_text_box(node: &RenderNode, children: &[RenderNode]) -> Option<BoundingBox> {
    let bbox = node.bbox;
    if !matches!(
        node.node_type,
        RenderNodeType::TextLine(_) | RenderNodeType::TextRun(_)
    ) || (bbox.width >= 0.0 && bbox.height >= 0.0)
        || ![bbox.x, bbox.y, bbox.width, bbox.height]
            .into_iter()
            .all(f64::is_finite)
    {
        return None;
    }
    let origin = BoundingBox::new(bbox.x, bbox.y, bbox.width.max(0.0), bbox.height.max(0.0));
    Some(
        children
            .iter()
            .map(|child| child.bbox)
            .fold(origin, super::paint_bounds::union),
    )
}

fn node_skew(node: &RenderNode) -> Option<[f64; 6]> {
    match &node.node_type {
        RenderNodeType::Rectangle(rect) => rect.transform.skew,
        RenderNodeType::Ellipse(ellipse) => ellipse.transform.skew,
        RenderNodeType::Path(path) => path.transform.skew,
        _ => None,
    }
}

fn clear_skew(node: &mut RenderNode) {
    match &mut node.node_type {
        RenderNodeType::Rectangle(rect) => rect.transform.skew = None,
        RenderNodeType::Ellipse(ellipse) => ellipse.transform.skew = None,
        RenderNodeType::Path(path) => path.transform.skew = None,
        _ => {}
    }
}

#[cfg(test)]
#[path = "builder/tests.rs"]
mod tests;
