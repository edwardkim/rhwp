//! Record a whole static SVG or leave replay to the existing raster path.

use resvg::usvg::{self, tiny_skia_path::PathSegment};
use skia_safe::{
    gradient::{shaders, Colors, Gradient, Interpolation},
    paint, AutoCanvasRestore, Canvas, Color, Color4f, Matrix, Paint, Path, PathBuilder, PathEffect,
    PathFillType, Picture, PictureRecorder, Rect, Shader, TileMode,
};

/// Record in the SVG viewport. The caller owns destination placement and its CTM.
/// No commands reach the host canvas if a late sibling cannot be represented.
pub(super) fn record(svg: &str, options: &usvg::Options<'_>) -> Option<(Picture, f32, f32)> {
    let doc = crate::renderer::static_svg::static_vector_document(svg)?;
    let labels = doc
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .count();
    let tree = usvg::Tree::from_xmltree(&doc, options).ok()?;
    let (width, height) = (tree.size().width(), tree.size().height());
    let bounds = Rect::from_wh(width, height);
    if !bounds.is_finite() || bounds.is_empty() {
        return None;
    }

    let mut recorder = PictureRecorder::new();
    let canvas = recorder.begin_recording(bounds, false);
    // The recorder bounds are a culling hint, not a clip.
    canvas.clip_rect(bounds, None, false);
    let mut work = Work {
        remaining: 100_000,
        paths: 0,
        labels,
    };
    work.group(canvas, tree.root(), 0, false)?;
    // Missing fonts can cause usvg to drop a label before tree traversal.
    if work.paths == 0 || work.labels != 0 {
        return None;
    }
    Some((recorder.finish_recording_as_picture(None)?, width, height))
}

fn matrix(t: usvg::Transform) -> Option<Matrix> {
    let m = Matrix::new_all(t.sx, t.kx, t.tx, t.ky, t.sy, t.ty, 0.0, 0.0, 1.0);
    (m.is_finite() && m.invert()?.is_finite()).then_some(m)
}

/// Account for expanded geometry as well as source size. A single text run can
/// generate many outlines, and a gradient or clip can be referenced repeatedly.
struct Work {
    remaining: usize,
    paths: usize,
    labels: usize,
}

impl Work {
    fn group(
        &mut self,
        canvas: &Canvas,
        group: &usvg::Group,
        depth: usize,
        inside_layer: bool,
    ) -> Option<()> {
        if depth > 64
            || group.mask().is_some()
            || !group.filters().is_empty()
            || group.blend_mode() != usvg::BlendMode::Normal
            || group.isolate()
        {
            return None;
        }
        self.remaining = self.remaining.checked_sub(group.children().len())?;
        let _restore = AutoCanvasRestore::guard(canvas, true);
        canvas.concat(&matrix(group.transform())?);
        let ctm = canvas.local_to_device_as_3x3();
        if !ctm.is_finite() || !ctm.invert()?.is_finite() {
            return None;
        }
        if let Some(clip) = group.clip_path() {
            self.clip(canvas, clip)?;
        }
        // Group opacity applies once to the union of children. Limit the
        // transient surface to one level, including text outline subgroups.
        let translucent = group.opacity() != usvg::Opacity::ONE;
        if translucent {
            if inside_layer {
                return None;
            }
            canvas.save_layer_alpha_f(None, group.opacity().get());
        }
        let inside_layer = inside_layer || translucent;
        for child in group.children() {
            match child {
                usvg::Node::Group(child) => self.group(canvas, child, depth + 1, inside_layer)?,
                usvg::Node::Path(path) => {
                    if path.is_visible() {
                        self.draw_path(canvas, path)?;
                    }
                }
                usvg::Node::Text(text) => {
                    self.labels = self.labels.checked_sub(1)?;
                    let before = self.paths;
                    self.group(canvas, text.flattened(), depth + 1, inside_layer)?;
                    if self.paths == before {
                        return None;
                    }
                }
                usvg::Node::Image(_) => return None,
            }
        }
        Some(())
    }

    fn clip(&mut self, canvas: &Canvas, clip: &usvg::ClipPath) -> Option<()> {
        if clip.clip_path().is_some() {
            return None;
        }
        // SVG adds siblings to the clip by union. Multiple Canvas clips would
        // intersect them, so accept just one outline and its transform groups.
        let mut children = clip.root().children();
        let mut transform = clip.transform();
        while let [usvg::Node::Group(group)] = children {
            if group.should_isolate() {
                return None;
            }
            transform = transform.pre_concat(group.transform());
            children = group.children();
        }
        let [usvg::Node::Path(source)] = children else {
            return None;
        };
        if !source.is_visible() || source.fill().is_none() {
            return None;
        }
        let path = self
            .geometry(source)?
            .try_make_transform(&matrix(transform)?)?;
        canvas.clip_path(
            &path,
            None,
            source.rendering_mode().use_shape_antialiasing(),
        );
        Some(())
    }

    fn geometry(&mut self, source: &usvg::Path) -> Option<Path> {
        self.remaining = self.remaining.checked_sub(source.data().len())?;
        let mut builder = PathBuilder::new();
        if source
            .fill()
            .is_some_and(|fill| fill.rule() == usvg::FillRule::EvenOdd)
        {
            builder.set_fill_type(PathFillType::EvenOdd);
        }
        let point = |p: usvg::tiny_skia_path::Point| (p.x, p.y);
        for segment in source.data().segments() {
            match segment {
                PathSegment::MoveTo(p) => builder.move_to(point(p)),
                PathSegment::LineTo(p) => builder.line_to(point(p)),
                PathSegment::QuadTo(a, b) => builder.quad_to(point(a), point(b)),
                PathSegment::CubicTo(a, b, c) => builder.cubic_to(point(a), point(b), point(c)),
                PathSegment::Close => builder.close(),
            };
        }
        let path = builder.detach();
        (path.is_finite() && !path.is_empty()).then_some(path)
    }

    fn draw_path(&mut self, canvas: &Canvas, source: &usvg::Path) -> Option<()> {
        let path = self.geometry(source)?;
        if !canvas
            .local_to_device_as_3x3()
            .map_rect(path.bounds())
            .0
            .is_finite()
        {
            return None;
        }
        let aa = source.rendering_mode().use_shape_antialiasing();
        let fill = source.fill().filter(|_| !path.bounds().is_empty());
        let fill_first = source.paint_order() == usvg::PaintOrder::FillAndStroke;
        if let Some(fill) = fill.filter(|_| fill_first) {
            canvas.draw_path(&path, &self.paint(fill.paint(), fill.opacity(), aa)?);
        }
        if let Some(stroke) = source.stroke() {
            let mut paint = self.paint(stroke.paint(), stroke.opacity(), aa)?;
            paint.set_style(paint::Style::Stroke);
            paint.set_stroke_width(stroke.width().get());
            paint.set_stroke_miter(stroke.miterlimit().get());
            paint.set_stroke_cap(match stroke.linecap() {
                usvg::LineCap::Butt => paint::Cap::Butt,
                usvg::LineCap::Square => paint::Cap::Square,
                usvg::LineCap::Round => paint::Cap::Round,
            });
            paint.set_stroke_join(match stroke.linejoin() {
                usvg::LineJoin::Miter => paint::Join::Miter,
                usvg::LineJoin::Bevel => paint::Join::Bevel,
                usvg::LineJoin::Round => paint::Join::Round,
                usvg::LineJoin::MiterClip => return None,
            });
            if let Some(dashes) = stroke.dasharray() {
                // Bound the number of generated intervals, including very
                // short periods on otherwise inexpensive long straight lines.
                let period = dashes.iter().sum::<f32>();
                let length = source
                    .data()
                    .points()
                    .windows(2)
                    .map(|p| (p[1].x - p[0].x).abs() + (p[1].y - p[0].y).abs())
                    .sum::<f32>();
                let cycles = (length / period).ceil();
                if !cycles.is_finite() || cycles < 0.0 {
                    return None;
                }
                self.remaining = self
                    .remaining
                    .checked_sub(dashes.len().checked_mul((cycles as usize).max(1))?)?;
                paint.set_path_effect(PathEffect::dash(dashes, stroke.dashoffset())?);
            }
            canvas.draw_path(&path, &paint);
        }
        if let Some(fill) = fill.filter(|_| !fill_first) {
            canvas.draw_path(&path, &self.paint(fill.paint(), fill.opacity(), aa)?);
        }
        if fill.is_some() || source.stroke().is_some() {
            self.paths += 1;
        }
        Some(())
    }

    fn paint(&mut self, source: &usvg::Paint, opacity: usvg::Opacity, aa: bool) -> Option<Paint> {
        let mut paint = Paint::default();
        paint.set_anti_alias(aa);
        match source {
            usvg::Paint::Color(c) => paint.set_color(color(*c, opacity)),
            usvg::Paint::LinearGradient(_) | usvg::Paint::RadialGradient(_) => {
                paint.set_shader(self.gradient(source, opacity)?)
            }
            usvg::Paint::Pattern(_) => return None,
        };
        Some(paint)
    }

    fn gradient(&mut self, source: &usvg::Paint, opacity: usvg::Opacity) -> Option<Shader> {
        let base: &usvg::BaseGradient = match source {
            usvg::Paint::LinearGradient(g) => g,
            usvg::Paint::RadialGradient(g) => g,
            _ => return None,
        };
        if !(2..=4096).contains(&base.stops().len()) {
            return None;
        }
        self.remaining = self.remaining.checked_sub(base.stops().len())?;
        let transform = matrix(base.transform())?;
        let mode = match base.spread_method() {
            usvg::SpreadMethod::Pad => TileMode::Clamp,
            usvg::SpreadMethod::Reflect => TileMode::Mirror,
            usvg::SpreadMethod::Repeat => TileMode::Repeat,
        };
        let (colors, positions): (Vec<_>, Vec<_>) = base
            .stops()
            .iter()
            .map(|stop| {
                (
                    Color4f::from(color(stop.color(), stop.opacity() * opacity)),
                    stop.offset().get(),
                )
            })
            .unzip();
        let gradient = Gradient::new(
            Colors::new(&colors, Some(&positions), mode, None),
            Interpolation::default(),
        );
        match source {
            usvg::Paint::LinearGradient(g) => shaders::linear_gradient(
                ((g.x1(), g.y1()), (g.x2(), g.y2())),
                &gradient,
                Some(&transform),
            ),
            usvg::Paint::RadialGradient(g)
                if g.fx() == g.cx() && g.fy() == g.cy() && g.fr().get() == 0.0 =>
            {
                shaders::radial_gradient(
                    ((g.cx(), g.cy()), g.r().get()),
                    &gradient,
                    Some(&transform),
                )
            }
            _ => None,
        }
    }
}

fn color(c: usvg::Color, opacity: usvg::Opacity) -> Color {
    Color::from_argb(opacity.to_u8(), c.red, c.green, c.blue)
}
