//! PDF outline based on the document's real outline paragraphs.
use pdf_writer::{Pdf, Ref, TextStr};

pub(crate) struct PdfOutlineEntry {
    pub(crate) title: String,
    pub(crate) level: u8,
    pub(crate) request_index: Option<usize>,
    #[cfg(feature = "native-skia")]
    pub(crate) section: usize,
    #[cfg(feature = "native-skia")]
    pub(crate) paragraph: usize,
    #[cfg(feature = "native-skia")]
    pub(crate) cell_path: Option<Vec<(usize, usize, usize)>>,
}

/// Walk the original hierarchy even when a heading has no destination in the PDF.
/// A surviving heading keeps its nearest surviving ancestor, or moves to the root.
pub(crate) fn select_outline<'a, Destination>(
    entries: &'a [PdfOutlineEntry],
    mut resolve: impl FnMut(&'a PdfOutlineEntry) -> Option<Destination>,
) -> Vec<(usize, Destination)> {
    let mut selected = Vec::new();
    let mut ancestors: Vec<(u8, Option<usize>)> = Vec::new();
    for entry in entries {
        while ancestors
            .last()
            .is_some_and(|&(level, _)| level >= entry.level)
        {
            ancestors.pop();
        }
        let selected_index = resolve(entry).map(|destination| {
            let parent = ancestors
                .iter()
                .rev()
                .find_map(|&(_, index)| index)
                .unwrap_or(0);
            selected.push((parent, destination));
            selected.len()
        });
        ancestors.push((entry.level, selected_index));
    }
    selected
}

/// Register only headings whose requested pages reached the PDF writer.
pub(super) fn write_svg_outline(
    pdf: &mut Pdf,
    alloc: &mut Ref,
    entries: &[PdfOutlineEntry],
    output_pages: impl IntoIterator<Item = (usize, Ref)>,
) -> Option<Ref> {
    let pages = output_pages
        .into_iter()
        .collect::<std::collections::HashMap<_, _>>();
    let included = select_outline(entries, |entry| {
        let page = *pages.get(&entry.request_index?)?;
        Some((entry, page))
    });
    if included.is_empty() {
        return None;
    }

    // Index 0 is the outline root.
    let refs: Vec<_> = (0..=included.len()).map(|_| alloc.bump()).collect();
    let mut children = vec![Vec::new(); refs.len()];
    for (offset, &(parent, _)) in included.iter().enumerate() {
        children[parent].push(offset + 1);
    }
    let mut descendants = vec![0_i32; refs.len()];
    for index in (1..refs.len()).rev() {
        let count = 1_i32.saturating_add(descendants[index]);
        let parent = included[index - 1].0;
        descendants[parent] = descendants[parent].saturating_add(count);
    }
    pdf.outline(refs[0])
        .first(refs[children[0][0]])
        .last(refs[*children[0].last().unwrap()])
        .count(descendants[0]);

    for (parent, siblings) in children.iter().enumerate() {
        for (position, &id) in siblings.iter().enumerate() {
            let (_, (entry, page)) = included[id - 1];
            let mut item = pdf.outline_item(refs[id]);
            item.title(TextStr(&entry.title)).parent(refs[parent]);
            if position > 0 {
                item.prev(refs[siblings[position - 1]]);
            }
            if let Some(&next) = siblings.get(position + 1) {
                item.next(refs[next]);
            }
            if let (Some(&first), Some(&last)) = (children[id].first(), children[id].last()) {
                item.first(refs[first])
                    .last(refs[last])
                    .count(descendants[id]);
            }
            item.dest().page(page).fit();
        }
    }
    Some(refs[0])
}

#[cfg(feature = "native-skia")]
mod content;
#[cfg(feature = "native-skia")]
pub(crate) mod structure;

#[cfg(feature = "native-skia")]
#[derive(Clone, Default)]
pub(crate) struct PdfHeadingTags {
    // Both identifiers belong to the selected page. In particular, two
    // placements of the same BinData can have different figure descriptions.
    text: std::collections::HashMap<u32, i32>,
    nodes: std::collections::HashMap<crate::renderer::render_tree::NodeId, i32>,
    /// `nodes` covers the page. Content outside it stays unmarked so that a
    /// checker can find it, and everything else is a layout artifact.
    complete: bool,
}

#[cfg(feature = "native-skia")]
impl PdfHeadingTags {
    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty() && self.nodes.is_empty() && !self.complete
    }

    /// Identifier for the page color painted before the page content.
    pub(crate) fn background_id(&self) -> i32 {
        if self.complete {
            structure::artifact::BACKGROUND
        } else {
            0
        }
    }

    pub(crate) fn node_id(
        &self,
        node: &crate::paint::LayerNode,
        op: &crate::paint::PaintOp,
    ) -> i32 {
        use crate::paint::PaintOp;

        if self.complete {
            if let Some(id) = node.source_node_id.and_then(|id| self.nodes.get(&id)) {
                return *id;
            }
            return match op {
                PaintOp::TextRun { run, .. } if run.text.trim().is_empty() => {
                    structure::artifact::LAYOUT
                }
                PaintOp::Image { image, .. } if image.fill_mode.is_some() => {
                    structure::artifact::LAYOUT
                }
                PaintOp::TextRun { .. }
                | PaintOp::GlyphRun { .. }
                | PaintOp::GlyphOutline { .. }
                | PaintOp::CharOverlap { .. }
                | PaintOp::FootnoteMarker { .. }
                | PaintOp::Image { .. }
                | PaintOp::Equation { .. }
                | PaintOp::FormObject { .. }
                | PaintOp::Placeholder { .. }
                | PaintOp::RawSvg { .. } => 0,
                _ => structure::artifact::LAYOUT,
            };
        }
        match op {
            PaintOp::TextRun {
                source: Some(source),
                ..
            } => self.text.get(&source.id.0),
            PaintOp::GlyphRun { run, .. } => self.text.get(&run.source.id.0),
            PaintOp::GlyphOutline { outline, .. } => self.text.get(&outline.source.id.0),
            _ => None,
        }
        .copied()
        .unwrap_or(0)
    }
}

#[cfg(feature = "native-skia")]
pub(super) fn skia_outline(
    entries: &[PdfOutlineEntry],
    trees: &[impl std::borrow::Borrow<crate::paint::PageLayerTree>],
    tagged: bool,
) -> (
    Option<skia_safe::pdf::StructureElementNode<'static>>,
    Vec<PdfHeadingTags>,
) {
    use skia_safe::pdf::StructureElementNode;

    // Heading order determines Skia's bookmarks, including reparenting after
    // page selection. Never reorder that structure to follow paint order.
    if entries.is_empty() && !tagged {
        return (None, Vec::new());
    }
    let mut root = StructureElementNode::new("Document");
    root.set_node_id(1);
    let mut tags = vec![PdfHeadingTags::default(); trees.len()];
    if entries.is_empty() {
        let mut next_id = 2;
        for (tree, page) in trees.iter().zip(&mut tags) {
            if content::append_page(&mut root, &mut next_id, page, &tree.borrow().root).is_none() {
                // Never publish a partial mapping after a duplicate ID or overflow.
                return (None, Vec::new());
            }
        }
        return ((next_id > 2).then_some(root), tags);
    }
    let included = select_outline(entries, |entry| {
        let request_index = entry.request_index?;
        let tree = trees.get(request_index)?;
        let mut sources = Vec::new();
        find_heading_sources(&tree.borrow().root, entry, &mut sources);
        (!sources.is_empty()).then_some((entry, request_index, sources))
    });
    let mut depths = vec![0];
    let mut next_id = 2_i32;
    for (parent, (entry, request_index, sources)) in included {
        let depth = depths[parent] + 1;
        depths.push(depth);
        // Skia builds its outline hierarchy from flat H<n> nodes in source order.
        let mut node = StructureElementNode::new(format!("H{depth}"));
        node.set_node_id(next_id).set_alt(&entry.title);
        root.append_child(node);
        tags[request_index]
            .text
            .extend(sources.into_iter().map(|source| (source, next_id)));
        next_id = next_id.saturating_add(1);
    }
    ((next_id > 2).then_some(root), tags)
}

#[cfg(feature = "native-skia")]
fn find_heading_sources(
    node: &crate::paint::LayerNode,
    entry: &PdfOutlineEntry,
    sources: &mut Vec<u32>,
) {
    use crate::paint::{GroupKind, LayerNodeKind, PaintOp};

    match &node.kind {
        LayerNodeKind::Group {
            group_kind,
            children,
            ..
        } => {
            if matches!(
                group_kind,
                GroupKind::Header
                    | GroupKind::Footer
                    | GroupKind::MasterPage
                    | GroupKind::FootnoteArea
            ) {
                return;
            }
            for child in children {
                find_heading_sources(child, entry, sources);
            }
        }
        LayerNodeKind::ClipPath { child, .. } | LayerNodeKind::ClipRect { child, .. } => {
            find_heading_sources(child, entry, sources);
        }
        LayerNodeKind::Leaf { ops } => {
            for op in ops {
                let PaintOp::TextRun {
                    run,
                    source: Some(source),
                    ..
                } = op
                else {
                    continue;
                };
                if run.section_index != Some(entry.section) || run.text.trim().is_empty() {
                    continue;
                }
                let matches = match (&entry.cell_path, &run.cell_context) {
                    (None, None) => run.para_index == Some(entry.paragraph),
                    (Some(path), Some(cell)) => {
                        cell.parent_para_index == entry.paragraph
                            && cell
                                .path
                                .iter()
                                .map(|step| {
                                    (step.control_index, step.cell_index, step.cell_para_index)
                                })
                                .eq(path.iter().copied())
                    }
                    _ => false,
                };
                if matches {
                    sources.push(source.id.0);
                }
            }
        }
    }
}
