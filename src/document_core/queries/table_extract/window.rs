//! 응답 범위에 들어온 표와 셀 텍스트만 조립한다.

use super::{anchor_cells, visit_paragraph_tables, TableContainerRef, MAX_NEST_DEPTH};
use crate::model::{document::Document, paragraph::Paragraph, table::Table};
use serde::Serialize;

pub const MAX_TABLE_WINDOW: usize = 20;
const CAPTION_CHARS: usize = 160;
const PREVIEW_CELLS: usize = 3;
const PREVIEW_CHARS: usize = 40;
const CELL_CHARS: usize = 256;

/// `table`이 없는 목록의 offset은 평탄화한 표의 순번, 있는 경우는 유효 앵커의 순번이다.
pub struct TableWindowQuery {
    pub table: Option<usize>,
    pub offset: usize,
    pub limit: usize,
    pub char_offset: usize,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TableWindow {
    total_tables: usize,
    tables: Vec<WindowTable>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_char_offset: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WindowTable {
    index: usize,
    section: usize,
    paragraph: usize,
    control: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    container_path: Vec<TableContainerRef>,
    rows: u16,
    cols: u16,
    cell_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    preview: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cells: Option<Vec<WindowCell>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WindowCell {
    row: u16,
    col: u16,
    row_span: u16,
    col_span: u16,
    is_header: bool,
    source_index: usize,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    continued: Option<bool>,
}

/// Compare with `paragraphs_text`: trim only the outside of the joined text and
/// retain newlines even for empty paragraphs in the middle. Never join or copy
/// the paragraphs outside the requested Unicode scalar window.
fn text_window(paragraphs: &[Paragraph], start: usize, limit: usize) -> (String, bool) {
    let Some(first) = paragraphs.iter().position(|p| !p.text.trim().is_empty()) else {
        return (String::new(), false);
    };
    let paragraphs = &paragraphs[first..];
    let last = paragraphs
        .iter()
        .rposition(|p| !p.text.trim().is_empty())
        .unwrap_or(0);
    let mut chars = paragraphs[..=last]
        .iter()
        .enumerate()
        .flat_map(|(i, p)| {
            let text = if i == 0 { p.text.trim_start() } else { &p.text };
            let text = if i == last { text.trim_end() } else { text };
            (i > 0).then_some('\n').into_iter().chain(text.chars())
        })
        .skip(start);
    let value = chars.by_ref().take(limit).collect();
    (value, chars.next().is_some())
}

struct Extractor {
    query: TableWindowQuery,
    result: TableWindow,
}

impl Extractor {
    fn paragraph(
        &mut self,
        para: &Paragraph,
        section: usize,
        root: usize,
        path: &[TableContainerRef],
        depth: usize,
    ) {
        visit_paragraph_tables(para, path, depth, &mut |table, control, path, depth| {
            let index = self.result.total_tables;
            self.result.total_tables += 1;
            let selected = match self.query.table {
                Some(table) => index == table,
                None => index >= self.query.offset && self.result.tables.len() < self.query.limit,
            };
            if selected {
                let grid = self.project(table, index, section, root, control, path);
                self.result.tables.push(grid);
            }
            if depth + 1 >= MAX_NEST_DEPTH {
                return;
            }
            for (cell_index, cell) in anchor_cells(table) {
                for (paragraph, child) in cell.paragraphs.iter().enumerate() {
                    if child.controls.is_empty() {
                        continue;
                    }
                    let mut path = path.to_vec();
                    path.push(TableContainerRef {
                        kind: "tableCell",
                        control,
                        paragraph,
                        cell: Some(cell_index),
                    });
                    self.paragraph(child, section, root, &path, depth + 1);
                }
            }
        });
    }

    fn project(
        &mut self,
        table: &Table,
        index: usize,
        section: usize,
        paragraph: usize,
        control: usize,
        path: &[TableContainerRef],
    ) -> WindowTable {
        let cell_count = anchor_cells(table).count();
        let caption = table
            .caption
            .as_ref()
            .map(|cap| text_window(&cap.paragraphs, 0, CAPTION_CHARS).0)
            .filter(|s| !s.is_empty());
        let (preview, cells) = if self.query.table.is_some() {
            (None, Some(self.project_cells(table, cell_count)))
        } else {
            let preview = anchor_cells(table)
                .take(PREVIEW_CELLS)
                .map(|(_, cell)| text_window(&cell.paragraphs, 0, PREVIEW_CHARS).0)
                .filter(|s| !s.is_empty())
                .collect();
            (Some(preview), None)
        };
        WindowTable {
            index,
            section,
            paragraph,
            control,
            container_path: path.to_vec(),
            rows: table.row_count,
            cols: table.col_count,
            cell_count,
            caption,
            preview,
            cells,
        }
    }

    fn project_cells(&mut self, table: &Table, cell_count: usize) -> Vec<WindowCell> {
        let query = &self.query;
        let mut cells = Vec::new();
        for (source_index, cell) in anchor_cells(table).skip(query.offset).take(query.limit) {
            let char_offset = if cells.is_empty() {
                query.char_offset
            } else {
                0
            };
            let (text, continued) = text_window(&cell.paragraphs, char_offset, CELL_CHARS);
            cells.push(WindowCell {
                row: cell.row,
                col: cell.col,
                row_span: cell.row_span.max(1),
                col_span: cell.col_span.max(1),
                is_header: cell.is_header,
                source_index,
                text,
                continued: continued.then_some(true),
            });
            if continued {
                self.result.next_offset = Some(query.offset + cells.len() - 1);
                self.result.next_char_offset = Some(char_offset + CELL_CHARS);
                return cells;
            }
        }
        let next = query.offset.saturating_add(cells.len());
        self.result.next_offset = (next < cell_count).then_some(next);
        cells
    }
}

/// 기존 격자를 평탄화한 순서로 표를 방문하되 모든 셀 본문을 조립하지 않는다.
pub fn extract_table_window(doc: &Document, mut query: TableWindowQuery) -> TableWindow {
    query.limit = query.limit.clamp(1, MAX_TABLE_WINDOW);
    let mut extractor = Extractor {
        query,
        result: TableWindow::default(),
    };
    for (section, data) in doc.sections.iter().enumerate() {
        for (root, para) in data.paragraphs.iter().enumerate() {
            extractor.paragraph(para, section, root, &[], 0);
        }
    }
    if extractor.query.table.is_none() {
        let next = extractor
            .query
            .offset
            .saturating_add(extractor.result.tables.len());
        extractor.result.next_offset = (next < extractor.result.total_tables).then_some(next);
    }
    extractor.result
}
