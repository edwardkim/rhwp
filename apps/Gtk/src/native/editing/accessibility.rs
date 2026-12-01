use super::super::Target;
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageSnapshot {
    revision: u64,
    font_generation: u64,
    page: Option<u32>,
    complete: bool,
    nodes: Vec<TextNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextNode {
    start: Position,
    end: Position,
    text: String,
    cell_layout: Option<CellLayout>,
    geometry: Option<NodeGeometry>,
}

#[derive(Deserialize)]
struct CellLayout {
    row: u16,
    column: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NodeGeometry {
    start_caret: Option<Caret>,
    end_caret: Option<Caret>,
}

#[derive(Clone, Copy)]
pub enum Capabilities {
    Page { cell_layout: bool },
    Structural,
    Unavailable,
}

impl Capabilities {
    pub fn from_reply(reply: &Value) -> Self {
        if reply["accessibilityPageSnapshots"] == true {
            Self::Page {
                cell_layout: reply["accessibilityCellLayout"] == true,
            }
        } else if reply["accessibilitySnapshots"] == true {
            Self::Structural
        } else {
            Self::Unavailable
        }
    }
}

pub struct PageText {
    nodes: Vec<TextNode>,
    complete: bool,
}

impl TextNode {
    fn same_paragraph(&self, pos: &Position) -> bool {
        self.start.section == pos.section
            && self.start.paragraph == pos.paragraph
            && self.start.cell_path == pos.cell_path
    }

    fn contains(&self, pos: &Position) -> bool {
        self.same_paragraph(pos)
            && (self.start.scalar_offset..=self.end.scalar_offset).contains(&pos.scalar_offset)
    }

    fn position(&self, offset: i32) -> Option<Position> {
        let scalar_offset = self
            .start
            .scalar_offset
            .checked_add(u32::try_from(offset).ok()?)?;
        (scalar_offset <= self.end.scalar_offset).then(|| Position {
            scalar_offset,
            ..self.start.clone()
        })
    }
}

impl PageText {
    pub fn description(&self) -> String {
        let mut lines = Vec::new();
        for node in &self.nodes {
            let text = node.text.trim();
            if text.is_empty() {
                continue;
            }
            if let Some(cell) = &node.cell_layout {
                lines.push(format!(
                    "표 {}행 {}열. {text}",
                    u32::from(cell.row) + 1,
                    u32::from(cell.column) + 1
                ));
            } else {
                lines.push(text.to_owned());
            }
        }
        if !self.complete {
            lines.push("현재 쪽의 일부 내용을 화면 읽기로 제공하지 않습니다.".into());
        }
        lines.join("\n")
    }

    pub fn titles(&self) -> Vec<String> {
        self.nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let sample: String = node.text.trim().chars().take(28).collect();
                if let Some(cell) = &node.cell_layout {
                    format!(
                        "표 {}행 {}열 · {sample}",
                        u32::from(cell.row) + 1,
                        u32::from(cell.column) + 1
                    )
                } else {
                    format!("문단 {} · {sample}", index + 1)
                }
            })
            .collect()
    }

    pub fn text(&self, index: usize) -> Option<&str> {
        self.nodes.get(index).map(|n| n.text.as_str())
    }
    pub fn focused(&self, selection: &Selection) -> Option<usize> {
        self.nodes.iter().position(|n| n.contains(&selection.focus))
    }
    pub fn selection(&self, index: usize, anchor: i32, focus: i32) -> Option<Selection> {
        let node = self.nodes.get(index)?;
        Some(Selection {
            anchor: node.position(anchor)?,
            focus: node.position(focus)?,
        })
    }
    pub fn offsets(&self, index: usize, selection: &Selection) -> Option<(i32, i32)> {
        let node = self.nodes.get(index)?;
        let local = |pos: &Position| {
            if node.contains(pos) {
                return i32::try_from(pos.scalar_offset - node.start.scalar_offset).ok();
            }
            // A selection extending across body paragraphs covers the portion
            // of this paragraph between its two endpoints.
            if !node.start.cell_path.is_empty() || !pos.cell_path.is_empty() {
                return None;
            }
            match (pos.section, pos.paragraph).cmp(&(node.start.section, node.start.paragraph)) {
                std::cmp::Ordering::Less => Some(0),
                std::cmp::Ordering::Greater => {
                    i32::try_from(node.end.scalar_offset - node.start.scalar_offset).ok()
                }
                std::cmp::Ordering::Equal => None,
            }
        };
        Some((local(&selection.anchor)?, local(&selection.focus)?))
    }
}

impl Worker {
    pub fn accessibility_page(&mut self, page: Page, stop: &AtomicBool) -> Result<PageText> {
        const MAX_NODES: usize = 128;
        const MAX_TEXT_BYTES: usize = 32 * 1024;
        let document = self.feature_document(page, stop)?.document;
        let mut request =
            json!({"maxNodes": MAX_NODES,"maxTextBytes": MAX_TEXT_BYTES,"maxDepth":8});
        let structural = matches!(self.accessibility, Capabilities::Structural);
        match self.accessibility {
            Capabilities::Unavailable => bail!("이 문서 엔진은 화면 읽기를 지원하지 않습니다."),
            Capabilities::Page { cell_layout } => {
                request["page"] = json!(page.index);
                if cell_layout {
                    request["includeCellLayout"] = json!(true);
                }
            }
            Capabilities::Structural => {
                // Older libraries provide structural ranges and page-numbered
                // carets. Restrict work to the hit-tested body paragraphs and
                // only expose nodes whose geometry actually intersects this page.
                let hit = |worker: &mut Self, x, y| -> Option<Position> {
                    let r = worker
                        .current(json!({"op":"hitTest","page":page.index,"x":x,"y":y}), stop)
                        .ok()?;
                    serde_json::from_value(r["hit"]["position"].clone()).ok()
                };
                let first = hit(self, 0., 0.);
                let last = hit(self, page.size.width, page.size.height);
                if let (Some(first), Some(last)) = (first, last)
                    && first.section == last.section
                {
                    request["range"] = json!({"section":first.section,"startParagraph":first.paragraph.min(last.paragraph),
                        "endParagraph":first.paragraph.max(last.paragraph).saturating_add(1)});
                }
                request["geometry"] = json!(true);
            }
        }
        let mut response = self.current(json!({"op":"accessibility","request":request}), stop)?;
        ensure!(
            response["kind"] == "accessibility"
                && serde_json::from_value::<Target>(response["target"].take())? == document.target,
            "화면 읽기 응답이 문서 버전과 일치하지 않습니다."
        );
        let mut snapshot: PageSnapshot = serde_json::from_value(response["snapshot"].take())?;
        ensure!(
            snapshot.page == if structural { None } else { Some(page.index) }
                && snapshot.revision == document.target.revision
                && snapshot.font_generation == document.font_generation
                && snapshot.nodes.len() <= MAX_NODES
                && snapshot
                    .nodes
                    .iter()
                    .map(|node| node.text.len())
                    .sum::<usize>()
                    <= MAX_TEXT_BYTES,
            "화면 읽기 응답의 범위가 올바르지 않습니다."
        );
        for node in &snapshot.nodes {
            ensure!(
                node.same_paragraph(&node.end)
                    && node.end.scalar_offset.checked_sub(node.start.scalar_offset)
                        == Some(node.text.chars().count() as u32),
                "화면 읽기 문단의 문자 범위가 올바르지 않습니다."
            );
        }
        if structural {
            snapshot.nodes.retain(|node| {
                let Some(geometry) = &node.geometry else {
                    return false;
                };
                let (Some(first), Some(last)) = (geometry.start_caret, geometry.end_caret) else {
                    return false;
                };
                (first.page..=last.page).contains(&page.index)
            });
            // Geometry and structural bounds are a partial page description.
            snapshot.complete = false;
        }
        Ok(PageText {
            nodes: snapshot.nodes,
            complete: snapshot.complete,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gtk_offsets_preserve_unicode_and_nested_cell_identity() {
        let position = json!({"section":1,"paragraph":2,"scalarOffset":4,
            "cellPath":[{"control":1,"cell":3,"paragraph":0},{"control":2,"cell":1,"paragraph":1}]});
        let mut end = position.clone();
        end["scalarOffset"] = json!(9);
        let node: TextNode = serde_json::from_value(
            json!({"text":" 한😀글 ","start":position,"end":end,"cellLayout":{"row":2,"column":1}}),
        )
        .unwrap();
        let page = PageText {
            nodes: vec![node],
            complete: true,
        };
        let selection = page.selection(0, 4, 1).unwrap();
        assert_eq!(selection.anchor.scalar_offset, 8);
        assert_eq!(selection.focus.scalar_offset, 5);
        assert_eq!(selection.focus.cell_path.len(), 2);
        assert_eq!(page.focused(&selection), Some(0));
        assert_eq!(page.offsets(0, &selection), Some((4, 1)));
        assert!(page.selection(0, 0, 6).is_none());
        assert!(page.selection(0, -1, 2).is_none());
        let mut unrelated = selection;
        unrelated.focus.cell_path[1].cell = 0;
        assert!(page.focused(&unrelated).is_none());
        assert!(page.offsets(0, &unrelated).is_none());
    }
}
