//! 그림의 용지 기준 배치를 위한 실제 글자 경계 검색 (#10120).
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::Control;
use crate::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextAnchor {
    pub page: u32,
    pub bbox: BoundingBox,
    pub section: usize,
    pub paragraph: usize,
}

struct LineCharacter {
    ch: char,
    bounds: BoundingBox,
}

fn excluded(node: &RenderNode) -> bool {
    !node.visible
        || node.editor_only
        || matches!(
            node.node_type,
            RenderNodeType::MasterPage
                | RenderNodeType::Header
                | RenderNodeType::Footer
                | RenderNodeType::FootnoteArea
        )
}

/// 표시 PUA를 같은 물리 글리프 상자로 펼친다. 좌표가 불완전하거나 회전된 run은
/// 다음 run과 이어 붙이지 않는다.
fn line_characters(node: &RenderNode) -> Option<Vec<LineCharacter>> {
    let RenderNodeType::TextRun(run) = &node.node_type else {
        return None;
    };
    if excluded(node) || run.is_vertical || run.rotation != 0.0 || run.char_start.is_none() {
        return None;
    }
    let source = run.text.as_str();
    let positions = run.replay_positions_for(source);
    if positions.len() != source.chars().count() + 1 || positions.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let mut characters = Vec::new();
    for (index, ch) in source.chars().enumerate() {
        let left = positions[index].min(positions[index + 1]);
        let width = (positions[index + 1] - positions[index]).abs();
        let bounds = BoundingBox::new(node.bbox.x + left, node.bbox.y, width, node.bbox.height);
        if let Some(display) = crate::renderer::hancom_pua::verified_hancom_pua_display(ch) {
            characters.extend(display.chars().map(|ch| LineCharacter { ch, bounds }));
        } else {
            characters.push(LineCharacter { ch, bounds });
        }
    }
    Some(characters)
}

fn collect_matches(line: &[LineCharacter], needle: &[char], output: &mut Vec<BoundingBox>) {
    for window in line.windows(needle.len()) {
        if window.iter().map(|item| item.ch).eq(needle.iter().copied()) {
            let (left, top, right, bottom) = window.iter().fold(
                (
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                ),
                |(l, t, r, b), item| {
                    (
                        l.min(item.bounds.x),
                        t.min(item.bounds.y),
                        r.max(item.bounds.x + item.bounds.width),
                        b.max(item.bounds.y + item.bounds.height),
                    )
                },
            );
            if left < right && top < bottom {
                output.push(BoundingBox::new(left, top, right - left, bottom - top));
            }
        }
    }
}

fn visit_lines(
    node: &RenderNode,
    needle: &[char],
    doc: &DocumentCore,
    candidates: &mut Vec<BoundingBox>,
    plain_anchors: &mut Vec<(usize, usize, f64)>,
) {
    if excluded(node) {
        return;
    }
    if let RenderNodeType::TextLine(line) = &node.node_type {
        if line.caption_owner.is_none() {
            let mut characters = Vec::new();
            for child in &node.children {
                if let Some(mut run) = line_characters(child) {
                    characters.append(&mut run);
                } else if !matches!(
                    child.node_type,
                    RenderNodeType::Line(_) | RenderNodeType::Rectangle(_)
                ) {
                    collect_matches(&characters, needle, candidates);
                    characters.clear();
                }
            }
            collect_matches(&characters, needle, candidates);
            if let (Some(section), Some(para)) = (line.section_index, line.para_index) {
                let body_run = node.children.iter().any(|child| matches!(&child.node_type, RenderNodeType::TextRun(run) if run.cell_context.is_none() && run.para_index == Some(para)));
                if body_run
                    && doc
                        .document()
                        .sections
                        .get(section)
                        .and_then(|s| s.paragraphs.get(para))
                        .is_some_and(|p| {
                            !p.controls.iter().any(|c| {
                                matches!(
                                    c,
                                    Control::Table(_)
                                        | Control::Picture(_)
                                        | Control::Shape(_)
                                        | Control::Equation(_)
                                )
                            })
                        })
                {
                    plain_anchors.push((section, para, node.bbox.y));
                }
            }
        }
    }
    for child in &node.children {
        visit_lines(child, needle, doc, candidates, plain_anchors);
    }
}

impl DocumentCore {
    /// 본문·셀·글상자의 같은 줄에 그려진 문자열을 찾는다. 쪽 순서와 좌표 순서로 반환한다.
    pub fn find_text_anchors_native(&self, text: &str) -> Result<Vec<TextAnchor>, HwpError> {
        let needle: Vec<_> = text.chars().collect();
        if needle.is_empty() || needle.iter().any(|ch| matches!(ch, '\n' | '\r')) {
            return Err(HwpError::InvalidField(
                "한 줄 안의 비어 있지 않은 문자열이 필요합니다".into(),
            ));
        }
        let mut anchors = Vec::new();
        for page in 0..self.page_count() {
            let tree = self.build_page_render_tree(page)?;
            let mut boxes = Vec::new();
            let mut body = Vec::new();
            visit_lines(&tree.root, &needle, self, &mut boxes, &mut body);
            let page_info = self.dump_page_items_json(Some(page));
            let fallback = page_info
                .as_array()
                .and_then(|pages| pages.first())
                .and_then(|page| {
                    let section = page["section"].as_u64()? as usize;
                    let para = page["columns"]
                        .as_array()?
                        .iter()
                        .flat_map(|col| col["items"].as_array().into_iter().flatten())
                        .find_map(|item| {
                            (item["isEndnote"] != true)
                                .then(|| item["paraIndex"].as_u64())
                                .flatten()
                        })? as usize;
                    Some((section, para))
                });
            boxes.sort_by(|a, b| a.y.total_cmp(&b.y).then_with(|| a.x.total_cmp(&b.x)));
            for bbox in boxes {
                let anchor = body
                    .iter()
                    .min_by(|a, b| (a.2 - bbox.y).abs().total_cmp(&(b.2 - bbox.y).abs()))
                    .map(|&(s, p, _)| (s, p))
                    .or(fallback);
                if let Some((section, paragraph)) = anchor {
                    anchors.push(TextAnchor {
                        page,
                        bbox,
                        section,
                        paragraph,
                    });
                }
            }
        }
        Ok(anchors)
    }
}
