//! 출력에 실제 포함된 TextRun의 문자 경계와 clip을 사용한 링크 영역 질의 (#6963).
use std::borrow::Cow;

use crate::document_core::{hyperlink::HyperlinkTarget, DocumentCore};
use crate::error::HwpError;
use crate::model::{
    control::{Control, FieldType},
    hyperlink::{classify_destination, command_bookmark, command_uri},
};
use crate::paint::{GroupKind, LayerNode, LayerNodeKind, PageLayerTree, PaintOp, RenderProfile};
use crate::renderer::{
    hyperlinks::{clipped_rect, PdfLink, PdfNamedDestination},
    render_tree::BoundingBox,
};

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageHyperlink {
    pub target: HyperlinkTarget,
    pub field_id: u32,
    /// 이 사각형에 포함된 표시 문자 범위.
    pub start: usize,
    pub end: usize,
    pub uri: String,
    /// 문서 내부 책갈피 링크의 대상 이름. 종류 필드로 판정하므로 `?`로 시작하는 웹 주소는 `None`이다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmark: Option<String>,
    pub rect: BoundingBox,
}

impl PageHyperlink {
    pub fn pdf_link(&self) -> PdfLink {
        PdfLink {
            uri: pdf_target_uri(&self.uri, self.bookmark.as_deref()).into_owned(),
            rect: self.rect,
        }
    }
}

/// An in-document bookmark link targets the named destination of its bookmark.
fn pdf_target_uri<'a>(uri: &'a str, bookmark: Option<&str>) -> Cow<'a, str> {
    match bookmark {
        Some(name) => Cow::Owned(format!("#{name}")),
        None => Cow::Borrowed(uri),
    }
}

impl DocumentCore {
    /// 0-based 페이지의 실제 출력 링크 조각. 줄바꿈·서식 분할은 각각의 사각형으로 반환한다.
    pub fn page_hyperlinks_native(
        &self,
        page: u32,
        profile: RenderProfile,
    ) -> Result<Vec<PageHyperlink>, HwpError> {
        let tree = self.build_page_layer_tree_shared_with_profile(page, profile)?;
        self.hyperlinks_in_layer_tree(&tree)
    }

    /// 이미 생성한 출력 트리를 재사용한다. glyph sidecar와 fallback을 이중으로 세지 않는다.
    pub fn hyperlinks_in_layer_tree(
        &self,
        tree: &PageLayerTree,
    ) -> Result<Vec<PageHyperlink>, HwpError> {
        self.layer_tree_links(tree, true)
    }

    /// PDF recording can preserve the rest of the page when a link has no supported rectangle.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn pdf_links_in_layer_tree(&self, tree: &PageLayerTree) -> Result<Vec<PdfLink>, HwpError> {
        self.layer_tree_links(tree, false)
            .map(|links| links.iter().map(PageHyperlink::pdf_link).collect())
    }

    fn layer_tree_links(
        &self,
        tree: &PageLayerTree,
        strict: bool,
    ) -> Result<Vec<PageHyperlink>, HwpError> {
        let mut links = Vec::new();
        let mut unsupported = 0;
        let page = BoundingBox {
            x: 0.0,
            y: 0.0,
            width: tree.page_width,
            height: tree.page_height,
        };
        self.collect_layer_hyperlinks(&tree.root, page, &mut links, &mut unsupported, strict)?;
        if unsupported > 0 {
            eprintln!("경고: PDF 쪽에서 표시 위치를 확정할 수 없는 링크 영역 {unsupported}개를 제외했습니다.");
        }
        Ok(links)
    }

    /// Point and block bookmarks use the same text replay positions as link rectangles.
    /// Header, footer, master-page and note runs need a qualified source owner before
    /// their paragraph indices can be used as PDF destinations.
    pub fn bookmarks_in_layer_tree(
        &self,
        tree: &PageLayerTree,
    ) -> Result<Vec<PdfNamedDestination>, HwpError> {
        fn walk(
            core: &DocumentCore,
            node: &LayerNode,
            clip: BoundingBox,
            found: &mut std::collections::BTreeMap<String, PdfNamedDestination>,
        ) {
            match &node.kind {
                LayerNodeKind::Group {
                    children,
                    group_kind,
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
                        walk(core, child, clip, found);
                    }
                }
                LayerNodeKind::ClipPath { child, .. } => walk(core, child, clip, found),
                LayerNodeKind::ClipRect {
                    clip: child_clip,
                    child,
                    ..
                } => {
                    if let Some(clip) = clipped_rect(*child_clip, clip) {
                        walk(core, child, clip, found);
                    }
                }
                LayerNodeKind::Leaf { ops } => {
                    for op in ops {
                        let PaintOp::TextRun { bbox, run, .. } = op else {
                            continue;
                        };
                        let (Some(section), Some(para), Some(start)) =
                            (run.section_index, run.para_index, run.char_start)
                        else {
                            continue;
                        };
                        let target = if let Some(cell) = &run.cell_context {
                            if cell.path.is_empty() {
                                continue;
                            }
                            HyperlinkTarget {
                                section,
                                para: cell.parent_para_index,
                                cell_path: cell
                                    .path
                                    .iter()
                                    .map(|e| (e.control_index, e.cell_index, e.cell_para_index))
                                    .collect(),
                            }
                        } else {
                            HyperlinkTarget::body(section, para)
                        };
                        let Ok(paragraph) = core.hyperlink_paragraph(&target) else {
                            continue;
                        };
                        if !paragraph.controls.iter().any(|control| match control {
                            Control::Bookmark(_) => true,
                            Control::Field(field) => field.field_type == FieldType::Bookmark,
                            _ => false,
                        }) {
                            continue;
                        }
                        let positions = paragraph.control_text_positions();
                        let count = run.logical_char_count();
                        let replay = run.replay_positions_for(run.display_or_text());
                        for (index, control) in paragraph.controls.iter().enumerate() {
                            let Some(&control_position) = positions.get(index) else {
                                continue;
                            };
                            let (name, position) = match control {
                                Control::Bookmark(bookmark) => {
                                    (bookmark.name.as_str(), control_position)
                                }
                                Control::Field(field)
                                    if field.field_type == FieldType::Bookmark =>
                                {
                                    let Some(name) = field.ctrl_data_name.as_deref() else {
                                        continue;
                                    };
                                    let position = paragraph
                                        .field_ranges
                                        .iter()
                                        .find(|range| range.control_idx == index)
                                        .map_or(control_position, |range| range.start_char_idx);
                                    (name, position)
                                }
                                _ => continue,
                            };
                            if position < start
                                || position > start + count
                                || (position == start + count
                                    && position != paragraph.text.chars().count())
                            {
                                continue;
                            }
                            // A PDF destination navigates to the owning line.
                            // Complex runs use that line's actual paint bounds;
                            // ordinary horizontal runs retain the exact advance.
                            let x = if run.is_vertical
                                || run.rotation != 0.0
                                || run.char_overlap.is_some()
                                || run.display_or_text().chars().count() != count
                            {
                                bbox.x
                            } else if let Some(&offset) = replay.get(position - start) {
                                bbox.x + offset
                            } else {
                                continue;
                            };
                            if !(clip.x..=clip.x + clip.width).contains(&x)
                                || !(clip.y..=clip.y + clip.height).contains(&bbox.y)
                            {
                                continue;
                            }
                            found
                                .entry(name.to_owned())
                                .or_insert_with(|| PdfNamedDestination {
                                    name: name.to_owned(),
                                    x,
                                    y: bbox.y,
                                });
                        }
                    }
                }
            }
        }
        let mut found = std::collections::BTreeMap::new();
        let page = BoundingBox::new(0.0, 0.0, tree.page_width, tree.page_height);
        walk(self, &tree.root, page, &mut found);
        Ok(found.into_values().collect())
    }

    fn collect_layer_hyperlinks(
        &self,
        node: &LayerNode,
        clip: BoundingBox,
        links: &mut Vec<PageHyperlink>,
        unsupported: &mut usize,
        strict: bool,
    ) -> Result<(), HwpError> {
        match &node.kind {
            LayerNodeKind::Group {
                children,
                group_kind,
                ..
            } => {
                // 이 컨테이너들의 para_index는 본문과 다른 좌표계다. 본문 링크를 잘못 붙이지 않는다.
                if matches!(
                    group_kind,
                    GroupKind::Header
                        | GroupKind::Footer
                        | GroupKind::MasterPage
                        | GroupKind::FootnoteArea
                ) {
                    return Ok(());
                }
                for child in children {
                    self.collect_layer_hyperlinks(child, clip, links, unsupported, strict)?;
                }
            }
            LayerNodeKind::ClipPath { child, .. } => {
                self.collect_layer_hyperlinks(child, clip, links, unsupported, strict)?;
            }
            LayerNodeKind::ClipRect {
                clip: child_clip,
                child,
                ..
            } => {
                if let Some(intersection) = clipped_rect(*child_clip, clip) {
                    self.collect_layer_hyperlinks(child, intersection, links, unsupported, strict)?;
                }
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    let PaintOp::TextRun { bbox, run, .. } = op else {
                        continue;
                    };
                    let (Some(section), Some(para), Some(char_start)) =
                        (run.section_index, run.para_index, run.char_start)
                    else {
                        continue;
                    };
                    let target = if let Some(cell) = &run.cell_context {
                        if cell.path.is_empty() {
                            continue;
                        }
                        HyperlinkTarget {
                            section,
                            para: cell.parent_para_index,
                            cell_path: cell
                                .path
                                .iter()
                                .map(|e| (e.control_index, e.cell_index, e.cell_para_index))
                                .collect(),
                        }
                    } else {
                        HyperlinkTarget::body(section, para)
                    };
                    let Ok(paragraph) = self.hyperlink_paragraph(&target) else {
                        continue;
                    };
                    let count = run.text.chars().count();
                    let Some(run_end) = char_start.checked_add(count) else {
                        continue;
                    };
                    for range in &paragraph.field_ranges {
                        let Some(Control::Field(field)) = paragraph.controls.get(range.control_idx)
                        else {
                            continue;
                        };
                        if field.field_type != FieldType::Hyperlink {
                            continue;
                        }
                        let start = char_start.max(range.start_char_idx);
                        let end = run_end.min(range.end_char_idx);
                        if start >= end {
                            continue;
                        }
                        let uri = command_uri(&field.command);
                        let bookmark = command_bookmark(&field.command);
                        if bookmark.is_none() && classify_destination(&uri).is_none() {
                            continue;
                        }
                        // 보이지 않는 반복 셀 조각에는 클릭 영역을 만들지 않는다.
                        if clipped_rect(*bbox, clip).is_none() {
                            continue;
                        }
                        if run.is_vertical
                            || run.rotation != 0.0
                            || run.char_overlap.is_some()
                            || run.display_or_text().chars().count() != count
                        {
                            if strict {
                                return Err(HwpError::RenderError("회전·세로쓰기·표시값 치환 링크의 출력 영역은 아직 지원하지 않습니다".into()));
                            }
                            *unsupported += 1;
                            continue;
                        }
                        // K1은 layout owner의 실제 경계, K0은 SVG/Skia와 같은 replay 경계를 사용한다.
                        let positions = run.replay_positions_for(run.display_or_text());
                        let Some((&x1, &x2)) = positions
                            .get(start - char_start)
                            .zip(positions.get(end - char_start))
                        else {
                            continue;
                        };
                        let rect = BoundingBox {
                            x: bbox.x + x1,
                            y: bbox.y,
                            width: x2 - x1,
                            height: bbox.height,
                        };
                        if let Some(rect) = clipped_rect(rect, clip) {
                            links.push(PageHyperlink {
                                target: target.clone(),
                                field_id: field.field_id,
                                start,
                                end,
                                uri,
                                bookmark,
                                rect,
                            });
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
