//! PDF outline based on the document's real outline paragraphs.
use pdf_writer::{Pdf, Ref, TextStr};

pub(crate) struct PdfOutlineEntry {
    pub(crate) title: String,
    pub(crate) level: u8,
    pub(crate) request_index: usize,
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
