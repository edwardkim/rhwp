use crate::model::shape::TextWrap;
use crate::paint::layer_tree::{ClipKind, GroupKind, LayerNode, LayerNodeKind};
use crate::renderer::paint_order::{document_path_for_paint, sibling_keys};
use crate::renderer::render_tree::{BoundingBox, DocPath, NodeId, RenderNode};
use std::collections::HashMap;

fn is_square(node: &LayerNode) -> bool {
    node.layer
        .is_some_and(|layer| !layer.master_page && layer.text_wrap == Some(TextWrap::Square))
}

fn is_ordinary(node: &LayerNode) -> bool {
    node.layer.is_some_and(|layer| {
        !layer.master_page
            && layer
                .text_wrap
                .is_some_and(|wrap| wrap.paint_plane() == TextWrap::Square.paint_plane())
    })
}

fn ordinary_order<'a>(
    node: &LayerNode,
    paths: &'a HashMap<NodeId, DocPath>,
) -> Option<(i32, &'a [u32])> {
    if !is_ordinary(node) {
        return None;
    }
    let path = node.source_node_id.and_then(|id| paths.get(&id));
    Some((node.layer?.z_order, path.map_or(&[], Vec::as_slice)))
}

pub(super) fn page_object_paths(root: &RenderNode) -> HashMap<NodeId, DocPath> {
    fn collect(node: &RenderNode, paths: &mut HashMap<NodeId, DocPath>) {
        if node.children.iter().any(|child| {
            child.layer.is_some_and(|layer| {
                !layer.master_page
                    && layer
                        .text_wrap
                        .is_some_and(|wrap| wrap.paint_plane() == TextWrap::Square.paint_plane())
            })
        }) {
            paths.extend(
                sibling_keys(&node.children, document_path_for_paint)
                    .into_iter()
                    .filter_map(|(id, path)| path.map(|path| (id, path))),
            );
        }
        for child in &node.children {
            collect(child, paths);
        }
    }
    let mut paths = HashMap::new();
    collect(root, &mut paths);
    paths
}

fn body_columns(node: &mut LayerNode) -> Option<(Option<BoundingBox>, &mut Vec<LayerNode>)> {
    let (clip, body) = match &mut node.kind {
        LayerNodeKind::ClipRect {
            clip,
            child,
            clip_kind: ClipKind::Body,
        } => (Some(*clip), &mut child.kind),
        body => (None, body),
    };
    match body {
        LayerNodeKind::Group {
            children,
            group_kind: GroupKind::Body,
            ..
        } => Some((clip, children)),
        _ => None,
    }
}

/// Merge column and paper Square objects in the page paint pass. Editing and
/// layout queries still see the original column tree, and promoted objects
/// retain the clip resolved for their column's body.
pub(super) fn merge_square_page_order(
    children: &mut Vec<LayerNode>,
    read_paths: impl FnOnce() -> HashMap<NodeId, DocPath>,
) {
    if !children.iter().any(is_square) {
        return;
    }
    let Some(body_index) = children
        .iter_mut()
        .position(|node| body_columns(node).is_some())
    else {
        return;
    };
    let Some(last_absolute) = children.iter().rposition(is_ordinary) else {
        return;
    };
    if last_absolute <= body_index {
        return;
    }
    let Some((body_clip, columns)) = body_columns(&mut children[body_index]) else {
        return;
    };
    let mut promoted = Vec::new();
    for column in columns {
        let LayerNodeKind::Group {
            children,
            group_kind: GroupKind::Column(_),
            ..
        } = &mut column.kind
        else {
            continue;
        };
        promoted.extend(children.extract_if(.., |node| is_square(node)));
    }
    if promoted.is_empty() {
        return;
    }
    let paths = read_paths();
    promoted.sort_by_key(|node| ordinary_order(node, &paths));
    let mut pending = promoted
        .into_iter()
        .map(|object| {
            let key = ordinary_order(&object, &paths);
            let object = if let Some(clip) = body_clip {
                let layer = object.layer;
                LayerNode::clip_rect(object.bounds, None, clip, object, ClipKind::Body)
                    .with_layer(layer)
            } else {
                object
            };
            (key, object)
        })
        .peekable();

    let remainder = children.split_off(last_absolute + 1);
    let absolute = children.split_off(body_index + 1);
    for item in absolute {
        if let Some(key) = ordinary_order(&item, &paths) {
            while let Some((_, node)) =
                pending.next_if(|(order, _)| order.is_some_and(|order| order <= key))
            {
                children.push(node);
            }
        }
        children.push(item);
    }
    children.extend(pending.map(|(_, object)| object));
    children.extend(remainder);
}
