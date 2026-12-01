//! PDF outline based on the document's real outline paragraphs.
use pdf_writer::{Pdf, Ref, TextStr};

pub(crate) struct PdfOutlineEntry {
    pub(crate) title: String,
    pub(crate) level: u8,
    pub(crate) request_index: usize,
    #[cfg(feature = "native-skia")]
    pub(crate) section: usize,
    #[cfg(feature = "native-skia")]
    pub(crate) paragraph: usize,
    #[cfg(feature = "native-skia")]
    pub(crate) cell_path: Option<Vec<(usize, usize, usize)>>,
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
    let included: Vec<_> = entries
        .iter()
        .filter_map(|entry| pages.get(&entry.request_index).map(|&page| (entry, page)))
        .collect();
    if included.is_empty() {
        return None;
    }

    // Index 0 is the outline root. Promote a heading when its parent page is absent.
    let refs: Vec<_> = (0..=included.len()).map(|_| alloc.bump()).collect();
    let mut parents = vec![0; refs.len()];
    let mut children = vec![Vec::new(); refs.len()];
    let mut ancestors = Vec::<(u8, usize)>::new();
    for (offset, (entry, _)) in included.iter().enumerate() {
        while ancestors
            .last()
            .is_some_and(|&(level, _)| level >= entry.level)
        {
            ancestors.pop();
        }
        let parent = ancestors.last().map_or(0, |&(_, index)| index);
        let id = offset + 1;
        children[parent].push(id);
        parents[id] = parent;
        ancestors.push((entry.level, id));
    }
    let mut descendants = vec![0_i32; refs.len()];
    for index in (1..refs.len()).rev() {
        let count = 1_i32.saturating_add(descendants[index]);
        descendants[parents[index]] = descendants[parents[index]].saturating_add(count);
    }
    pdf.outline(refs[0])
        .first(refs[children[0][0]])
        .last(refs[*children[0].last().unwrap()])
        .count(descendants[0]);

    for (parent, siblings) in children.iter().enumerate() {
        for (position, &id) in siblings.iter().enumerate() {
            let (entry, page) = included[id - 1];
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
pub(crate) type PdfHeadingTags = std::collections::HashMap<u32, i32>;

#[cfg(feature = "native-skia")]
pub(super) fn skia_outline(
    entries: &[PdfOutlineEntry],
    trees: &[impl std::borrow::Borrow<crate::paint::PageLayerTree>],
) -> (
    Option<skia_safe::pdf::StructureElementNode<'static>>,
    Vec<PdfHeadingTags>,
) {
    use skia_safe::pdf::StructureElementNode;

    if entries.is_empty() {
        return (None, Vec::new());
    }
    let mut root = StructureElementNode::new("Document");
    root.set_node_id(1);
    let mut tags = vec![PdfHeadingTags::new(); trees.len()];
    let mut levels = Vec::new();
    let mut next_id = 2_i32;
    for entry in entries {
        let Some(tree) = trees.get(entry.request_index) else {
            continue;
        };
        let mut sources = Vec::new();
        find_heading_sources(&tree.borrow().root, entry, &mut sources);
        if sources.is_empty() {
            continue;
        }
        while levels.last().is_some_and(|&level| level >= entry.level) {
            levels.pop();
        }
        levels.push(entry.level);
        // Skia builds its outline hierarchy from flat H<n> nodes in source order.
        let mut node = StructureElementNode::new(format!("H{}", levels.len()));
        node.set_node_id(next_id).set_alt(&entry.title);
        root.append_child(node);
        tags[entry.request_index].extend(sources.into_iter().map(|source| (source, next_id)));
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
