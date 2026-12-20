// Sequential screen replay. Usage: probe [--hints] [--rgba] DOCUMENT...
// --rgba uses an independent renderer with the same history, outside the measured call.
use rhwp::paint::{
    resource_digest_hex, CacheHint, GroupKind, LayerNode, LayerNodeKind, PageLayerTree, PaintOp,
    RenderProfile,
};
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::skia::{NativeSkiaCacheUsage, SkiaLayerRenderer};
use rhwp::DocumentCore;
use std::{env, fs, sync::Arc};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Only modify copies. No paragraph group exists; restrict the text experiment to a
// body paragraph whose first line also includes the last run of that paragraph.
fn mark(node: &mut LayerNode, table: bool, body: bool) -> usize {
    let (kind, children, hint) = match &mut node.kind {
        LayerNodeKind::ClipPath { child, .. } | LayerNodeKind::ClipRect { child, .. } => {
            return mark(child, table, body);
        }
        LayerNodeKind::Leaf { .. } => return 0,
        LayerNodeKind::Group {
            group_kind,
            children,
            cache_hint,
        } => (group_kind, children, cache_hint),
    };
    if *hint != CacheHint::None {
        return 0;
    }
    let eligible = match kind {
        GroupKind::Table(t) => table && t.cell_context.is_none(),
        GroupKind::TextLine(line) if !table => {
            line.caption_owner.is_none()
                && line.line_index == Some(0)
                && line.para_index.is_some()
                && children.iter().any(|child| {
                    matches!(&child.kind, LayerNodeKind::Leaf { ops } if ops.iter().any(|op|
                        matches!(op, PaintOp::TextRun { run, .. } if run.is_para_end
                            && run.cell_context.is_none() && run.para_index == line.para_index
                            && run.section_index == line.section_index)))
                })
        }
        GroupKind::Generic | GroupKind::Body | GroupKind::Column(_) => {
            let in_body = body || matches!(kind, GroupKind::Body);
            return children.iter_mut().map(|c| mark(c, table, in_body)).sum();
        }
        _ => false,
    };
    if body && eligible {
        *hint = CacheHint::StaticSubtree;
        1
    } else {
        0
    }
}

fn usage(after: NativeSkiaCacheUsage, before: NativeSkiaCacheUsage) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}",
        after.hits - before.hits,
        after.misses - before.misses,
        after.evictions - before.evictions,
        after.skipped_oversized - before.skipped_oversized,
        after.entries,
        after.approximate_bytes
    )
}

fn measure(
    label: &str,
    trees: &[Arc<PageLayerTree>],
    mib: usize,
    rgba: bool,
    reference: &mut Vec<String>,
) -> Result<bool> {
    let entries = if mib == 0 { 0 } else { 64 };
    let fresh = || SkiaLayerRenderer::new().with_cache_limits(entries, mib * 1024 * 1024);
    let renderer = fresh();
    let pixels = rgba.then(fresh);
    let opts = RasterRenderOptions {
        transparent: false,
        max_pixels: rhwp::native_host::MAX_FRAME_PIXELS,
        ..Default::default()
    };
    let mut first = Vec::new();
    let mut equal = true;
    for pass in ["cold", "warm"] {
        let before = renderer.cache_stats();
        let mut setup = 0u128;
        let mut replay = 0u128;
        let (mut nodes, mut culled, mut ops, mut recordings) = (0usize, 0usize, 0usize, 0usize);
        let mut digest = Vec::with_capacity(trees.len());
        for tree in trees {
            let out = renderer.render_raster_with_options(tree, opts)?;
            let d = out.diagnostics;
            setup += u128::from(d.raster_setup_time_ns);
            replay += u128::from(d.raster_replay_time_ns);
            nodes += d.layer_nodes_replayed;
            culled += d.layer_nodes_culled;
            ops += d.paint_ops_replayed;
            recordings += d.static_picture_cache_recordings;
            let hash = if let Some(other) = &pixels {
                let raw = other.render_pixels_with_options(tree, opts)?;
                assert_eq!((out.width, out.height), (raw.width, raw.height));
                resource_digest_hex(raw.bytes)
            } else {
                resource_digest_hex(out.bytes)
            };
            digest.push(format!("{}x{}:{hash}", out.width, out.height));
        }
        let after = renderer.cache_stats();
        if reference.is_empty() {
            assert_eq!(mib, 0);
            *reference = digest.clone();
        }
        let mismatches: Vec<_> = digest
            .iter()
            .zip(reference.iter())
            .enumerate()
            .filter_map(|(i, (value, expected))| (value != expected).then_some(i + 1))
            .collect();
        let repeat = if pass == "cold" {
            first = digest.clone();
            "-"
        } else if first == digest {
            "yes"
        } else {
            "no"
        };
        if !mismatches.is_empty() || repeat == "no" {
            eprintln!("{label} {mib}MiB {pass} differs from off/cold on pages {mismatches:?}, repeat {repeat}");
            equal = false;
        }
        println!("{label}\t{entries}\t{mib}\t{pass}\t{setup}\t{replay}\t{nodes}\t{culled}\t{ops}\t{recordings}\t{}\t{}\t{}\t{}\t{repeat}\t{}",
            usage(after.pictures, before.pictures), usage(after.images, before.images),
            if rgba { "rgba" } else { "png" }, mismatches.len(), resource_digest_hex(digest.join("\n")));
    }
    Ok(equal)
}

fn main() -> Result<()> {
    let mut docs = Vec::new();
    let (mut hints, mut rgba) = (false, false);
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--hints" => hints = true,
            "--rgba" => rgba = true,
            _ => docs.push(arg),
        }
    }
    if docs.is_empty() {
        return Err("usage: probe [--hints] [--rgba] DOCUMENT...".into());
    }
    println!(concat!(
        "file\tscope\tpages\thint\tchanged\tentries_limit\tMiB_each\tpass\tsetup_ns\treplay_ns",
        "\tnodes\tculled\tops\tpic_recordings\tpic_hits\tpic_misses\tpic_evictions\tpic_oversize\tpic_entries\tpic_bytes",
        "\timg_hits\timg_misses\timg_evictions\timg_oversize\timg_entries\timg_bytes",
        "\tcompare\tpages_differ_off_cold\trepeat_equal\tblake3"
    ));
    let mut equal = true;
    for path in docs {
        let core = DocumentCore::from_bytes(&fs::read(&path)?)?;
        if core.page_count() == 0 {
            return Err(format!("{path} has no pages").into());
        }
        for (scope, n) in [("first", 1), ("all", core.page_count())] {
            let trees = (0..n)
                .map(|p| core.build_page_layer_tree_shared_with_profile(p, RenderProfile::Screen))
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let mut reference = Vec::new();
            let label = format!("{path}\t{scope}\t{n}");
            for mib in [0, 8, 32] {
                equal &= measure(
                    &format!("{label}\tbase\t0"),
                    &trees,
                    mib,
                    rgba,
                    &mut reference,
                )?;
            }
            if hints {
                for kind in ["table", "single_line_paragraph"] {
                    let mut copies = trees.clone();
                    let changed: usize = copies
                        .iter_mut()
                        .map(|t| mark(&mut Arc::make_mut(t).root, kind == "table", false))
                        .sum();
                    if changed == 0 {
                        eprintln!("{label} {kind}: no eligible groups");
                        continue;
                    }
                    equal &= measure(
                        &format!("{label}\t{kind}\t{changed}"),
                        &copies,
                        8,
                        rgba,
                        &mut reference,
                    )?;
                }
            }
        }
    }
    if !equal {
        return Err("replay differences detected".into());
    }
    Ok(())
}
