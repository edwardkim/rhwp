use super::super::Target;
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageSnapshot {
    revision: u64,
    font_generation: u64,
    page: u32,
    complete: bool,
    nodes: Vec<TextNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextNode {
    text: String,
    cell_layout: Option<CellLayout>,
}

#[derive(Deserialize)]
struct CellLayout {
    row: u16,
    column: u16,
}

impl Worker {
    pub fn accessibility_page(&mut self, page: Page, stop: &AtomicBool) -> Result<String> {
        const MAX_NODES: usize = 128;
        const MAX_TEXT_BYTES: usize = 32 * 1024;
        let document = self.feature_document(page, stop)?.document;
        let mut response = self.current(
            json!({
                "op": "accessibility",
                "request": {
                    "page": page.index,
                    "includeCellLayout": true,
                    "maxNodes": MAX_NODES,
                    "maxTextBytes": MAX_TEXT_BYTES,
                    "maxDepth": 8,
                },
            }),
            stop,
        )?;
        ensure!(
            response["kind"] == "accessibility"
                && serde_json::from_value::<Target>(response["target"].take())? == document.target,
            "화면 읽기 응답이 문서 버전과 일치하지 않습니다."
        );
        let snapshot: PageSnapshot = serde_json::from_value(response["snapshot"].take())?;
        ensure!(
            snapshot.page == page.index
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
        let mut lines = Vec::new();
        for node in snapshot.nodes {
            let text = node.text.trim();
            if text.is_empty() {
                continue;
            }
            if let Some(cell) = node.cell_layout {
                lines.push(format!(
                    "표 {}행 {}열. {text}",
                    u32::from(cell.row) + 1,
                    u32::from(cell.column) + 1
                ));
            } else {
                lines.push(text.to_owned());
            }
        }
        if !snapshot.complete {
            lines.push("현재 쪽의 일부 내용을 화면 읽기로 제공하지 않습니다.".to_owned());
        }
        Ok(lines.join("\n"))
    }
}
