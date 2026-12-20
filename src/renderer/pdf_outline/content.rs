//! Build structure in layer order before replay selects text variants.
//! A rejected table must not leave individual cell paragraphs at document level.
use super::PdfHeadingTags;
use crate::paint::{
    render_layer_replay_plane, GroupKind, LayerNode, LayerNodeKind, PaintOp, PaintReplayPlane,
};
use crate::renderer::pdf::DirectPdfFigureAlt;
use crate::renderer::render_tree::{NodeId, TableNode, TextLineNode, TextRunNode};
use skia_safe::pdf::StructureElementNode;
use std::collections::BTreeMap;

struct Paragraph {
    section: usize,
    paragraph: usize,
    end: usize,
    sources: Vec<u32>,
}

enum Block {
    Paragraph(Paragraph),
    Table {
        columns: usize,
        cells: Vec<Paragraph>,
    },
    Figure(NodeId, String),
}

#[derive(Clone, Copy)]
struct Cell {
    section: usize,
    parent: usize,
    control: usize,
    index: usize,
}

fn append_run(
    blocks: &mut Vec<Block>,
    line: &TextLineNode,
    cell: Option<Cell>,
    run: &TextRunNode,
    id: u32,
) -> Option<()> {
    let (section, paragraph, start) = (run.section_index?, run.para_index?, run.char_start?);
    if line.section_index != Some(section)
        || line.para_index != Some(paragraph)
        || run.rotation != 0.0
        || run.is_vertical
    {
        return None;
    }
    match (cell, &run.cell_context) {
        (None, None) => {}
        (Some(cell), Some(ctx)) if !ctx.in_textbox => {
            let [step] = ctx.path.as_slice() else {
                return None;
            };
            if section != cell.section
                || ctx.parent_para_index != cell.parent
                || step.control_index != cell.control
                || step.cell_index != cell.index
                || step.cell_para_index != paragraph
            {
                return None;
            }
        }
        _ => return None,
    }
    let end = start.checked_add(run.text.chars().count())?;
    if let Some(Block::Paragraph(previous)) = blocks.last_mut() {
        if (previous.section, previous.paragraph) == (section, paragraph) {
            if start < previous.end {
                return None;
            }
            previous.end = end;
            previous.sources.push(id);
            return Some(());
        }
    }
    blocks.push(Block::Paragraph(Paragraph {
        section,
        paragraph,
        end,
        sources: vec![id],
    }));
    Some(())
}

fn table(table: &TableNode, children: &[LayerNode]) -> Option<Block> {
    if table.cell_context.is_some() || table.row_count == 0 || table.col_count == 0 {
        return None;
    }
    // Allocate only for cells actually present. The declared dimensions are
    // untrusted and a page fragment can repeat a subset of the rows.
    let mut cells = BTreeMap::new();
    for mut child in children {
        while let LayerNodeKind::ClipRect { child: inner, .. } = &child.kind {
            child = inner;
        }
        let LayerNodeKind::Group {
            group_kind: GroupKind::TableCell(cell),
            children,
            ..
        } = &child.kind
        else {
            // Backgrounds and borders are siblings of the cell groups.
            if !matches!(&child.kind, LayerNodeKind::Leaf { .. }) {
                return None;
            }
            continue;
        };
        if cell.row >= table.row_count
            || cell.col >= table.col_count
            || cell.row_span != 1
            || cell.col_span != 1
            || cell.text_direction != 0
            || cell.page_fragment
            || cell.model_para_range.is_some()
        {
            return None;
        }
        let owner = Cell {
            section: table.section_index?,
            parent: table.para_index?,
            control: table.control_index?,
            index: cell.model_cell_index? as usize,
        };
        let mut blocks = Vec::new();
        for child in children {
            collect(child, None, Some(owner), None, &mut blocks)?;
        }
        // A single nonempty paragraph per cell. A blank or nested cell must
        // not be removed and shift the remaining column associations.
        let Block::Paragraph(p) = blocks.pop()? else {
            return None;
        };
        if !blocks.is_empty() || cells.insert((cell.row, cell.col), p).is_some() {
            return None;
        }
    }
    let columns = usize::from(table.col_count);
    (cells.len() == usize::from(table.row_count) * columns).then(|| Block::Table {
        columns,
        cells: cells.into_values().collect(),
    })
}

fn collect(
    node: &LayerNode,
    line: Option<&TextLineNode>,
    cell: Option<Cell>,
    alt: Option<&DirectPdfFigureAlt<'_>>,
    blocks: &mut Vec<Block>,
) -> Option<()> {
    if render_layer_replay_plane(node.layer) != PaintReplayPlane::Flow {
        return None;
    }
    match &node.kind {
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            collect(child, line, cell, alt, blocks)?
        }
        LayerNodeKind::Group {
            group_kind,
            children,
            ..
        } => {
            let line = match group_kind {
                GroupKind::Generic | GroupKind::Body | GroupKind::Column(_) => line,
                GroupKind::TextLine(line) if line.caption_owner.is_none() => Some(line),
                GroupKind::Table(t) if cell.is_none() => {
                    blocks.push(table(t, children)?);
                    return Some(());
                }
                _ => return None,
            };
            for child in children {
                // Omit unsupported body blocks independently. Within a table,
                // require all the cells to have verifiable ownership.
                let result = collect(child, line, cell, alt, blocks);
                if cell.is_some() {
                    result?;
                }
            }
        }
        LayerNodeKind::Leaf { ops } => {
            for op in ops {
                match op {
                    PaintOp::TextRun { run, source, .. } if !run.text.trim().is_empty() => {
                        append_run(blocks, line?, cell, run, source.as_ref()?.id.0)?;
                    }
                    PaintOp::Image { image, .. } if image.fill_mode.is_none() => {
                        let id = node.source_node_id?;
                        let description = alt?(image)?;
                        if !description.trim().is_empty() && image.opacity > 0.0 {
                            blocks.push(Block::Figure(id, description));
                        }
                    }
                    PaintOp::RawSvg { .. }
                    | PaintOp::Equation { .. }
                    | PaintOp::FormObject { .. }
                    | PaintOp::Placeholder { .. } => return None,
                    _ => {}
                }
            }
        }
    }
    Some(())
}

type Element = StructureElementNode<'static>;

fn element(role: &str, next_id: &mut i32) -> Option<Element> {
    let mut node = Element::new(role);
    node.set_node_id(*next_id);
    *next_id = next_id.checked_add(1)?;
    Some(node)
}

fn paragraph(p: &Paragraph, next_id: &mut i32, tags: &mut PdfHeadingTags) -> Option<Element> {
    let node = element("P", next_id)?;
    for id in &p.sources {
        if tags.text.insert(*id, node.node_id()).is_some() {
            return None;
        }
    }
    Some(node)
}

pub(super) fn append_page(
    root: &mut Element,
    next_id: &mut i32,
    tags: &mut PdfHeadingTags,
    tree: &LayerNode,
    alt: Option<&DirectPdfFigureAlt<'_>>,
) -> Option<()> {
    let mut blocks = Vec::new();
    if collect(tree, None, None, alt, &mut blocks).is_none() {
        return Some(());
    }
    for block in blocks {
        let node = match block {
            Block::Paragraph(p) => paragraph(&p, next_id, tags)?,
            Block::Figure(source, description) => {
                let mut figure = element("Figure", next_id)?;
                figure.set_alt(description);
                if tags.figures.insert(source, figure.node_id()).is_some() {
                    return None;
                }
                figure
            }
            Block::Table { columns, cells } => {
                let mut table = element("Table", next_id)?;
                for row in cells.chunks_exact(columns) {
                    let mut tr = element("TR", next_id)?;
                    for cell in row {
                        let mut td = element("TD", next_id)?;
                        td.append_child(paragraph(cell, next_id, tags)?);
                        tr.append_child(td);
                    }
                    table.append_child(tr);
                }
                table
            }
        };
        root.append_child(node);
    }
    Some(())
}
