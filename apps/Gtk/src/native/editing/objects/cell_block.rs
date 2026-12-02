use super::super::features::check_target;
use super::{EditReceipt, Page, Selection, Worker, appearance_color};
use crate::viewport::Rect;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GridRange {
    pub start_row: u16,
    pub start_column: u16,
    pub end_row: u16,
    pub end_column: u16,
}

impl GridRange {
    pub fn fits(self, rows: u16, columns: u16) -> bool {
        self.start_row <= self.end_row
            && self.end_row < rows
            && self.start_column <= self.end_column
            && self.end_column < columns
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellBlock {
    #[serde(flatten)]
    endpoints: Selection,
    pub bounds: Vec<Rect>,
    pub row_count: u16,
    pub column_count: u16,
    pub grid_range: GridRange,
    pub selected_cell_count: usize,
    #[serde(default)]
    cell_indices: Vec<u32>,
}

#[derive(Clone)]
pub struct CellBlockContext {
    pub page: Page,
    pub block: CellBlock,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellAppearance {
    pub editable: bool,
    pub values: Value,
    selected_cell_count: usize,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BorderScope {
    Each,
    Outer,
    Inner,
    AsOne,
}

#[derive(Clone)]
pub enum FillChange {
    None,
    Solid(String),
}

#[derive(Clone)]
pub struct BorderChange {
    pub scope: BorderScope,
    pub style: u8,
    pub width: u8,
    pub color: String,
}

#[derive(Clone)]
pub struct CellChange {
    pub fill: Option<FillChange>,
    pub border: Option<BorderChange>,
}

impl CellChange {
    pub fn properties(&self) -> Result<Value> {
        let mut properties = Map::new();
        if let Some(fill) = &self.fill {
            let kind = match fill {
                FillChange::None => "none",
                FillChange::Solid(color) => {
                    properties.insert("fillColor".into(), appearance_color(color)?);
                    "solid"
                }
            };
            properties.insert("fillType".into(), json!(kind));
        }
        if let Some(border) = &self.border {
            let stroke = if border.style == 0 {
                json!({"type":0})
            } else {
                ensure!(
                    border.style <= 17 && border.width <= 15,
                    "지원하지 않는 선입니다."
                );
                json!({"type":border.style,"width":border.width,"color":appearance_color(&border.color)?})
            };
            for edge in ["borderLeft", "borderRight", "borderTop", "borderBottom"] {
                properties.insert(edge.into(), stroke.clone());
            }
        }
        ensure!(
            !properties.is_empty(),
            "변경할 테두리나 배경을 선택해 주세요."
        );
        Ok(Value::Object(properties))
    }
}

impl Worker {
    pub fn cell_block(
        &mut self,
        page: Page,
        choice: Option<&(CellBlockContext, GridRange)>,
        stop: &AtomicBool,
    ) -> Result<CellBlockContext> {
        let info = self.feature_document(page, stop)?;
        let anchor = if let Some((original, range)) = choice {
            ensure!(
                original.page.same_document_revision(page)
                    && range.fits(original.block.row_count, original.block.column_count),
                "셀 범위가 바뀌었습니다. 다시 선택해 주세요."
            );
            &original.block.endpoints.anchor
        } else {
            &info
                .selection
                .as_ref()
                .context("표의 셀을 먼저 선택해 주세요.")?
                .focus
        };
        let mut request = json!({"op":"tableCellSelection","target":info.document.target,
            "page":page.index,"fontGeneration":info.document.font_generation,"anchor":anchor});
        if let Some((_, range)) = choice {
            request["gridRange"] = json!(range);
        } else {
            request["focus"] = json!(anchor);
        }
        let mut response = self.submit(request, stop)?;
        check_target(&response, "tableCellSelection", info.document.target)?;
        ensure!(
            response["fontGeneration"].as_u64() == Some(info.document.font_generation)
                && response["page"].as_u64() == Some(u64::from(page.index)),
            "셀 선택 위치가 변경되었습니다."
        );
        let block: CellBlock = serde_json::from_value(response["selection"].take())
            .context("이 위치에는 선택할 수 있는 표 셀이 없습니다.")?;
        ensure!(
            block.grid_range.fits(block.row_count, block.column_count)
                && block.selected_cell_count > 0,
            "셀 범위가 유효하지 않습니다."
        );
        Ok(CellBlockContext { page, block })
    }

    pub fn cell_appearance(
        &self,
        ctx: &CellBlockContext,
        stop: &AtomicBool,
    ) -> Result<CellAppearance> {
        let target = ctx.page.document.target;
        let mut response = self.submit(
            json!({"op":"tableCellAppearance","target":target,
            "selection":ctx.block.endpoints,"cells":ctx.block.cell_indices}),
            stop,
        )?;
        check_target(&response, "tableCellAppearance", target)?;
        let appearance: CellAppearance = serde_json::from_value(response["appearance"].take())?;
        ensure!(
            appearance.selected_cell_count == ctx.block.selected_cell_count,
            "서식을 적용할 셀 범위가 변경되었습니다."
        );
        Ok(appearance)
    }

    pub fn format_cells(
        &mut self,
        page: Page,
        ctx: &CellBlockContext,
        change: &CellChange,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        ensure!(
            ctx.page.same_document_revision(page),
            "문서가 바뀌었습니다. 셀 서식을 다시 열어 주세요."
        );
        self.feature_document(page, stop)?;
        self.edit_object_command(
            page,
            json!({"command":"formatTableCells",
            "selection":ctx.block.endpoints,"cells":ctx.block.cell_indices,"properties":change.properties()?,
            "borderScope":change.border.as_ref().map_or(BorderScope::Each,|border|border.scope)}),
            stop,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_patch_leaves_all_borders_untouched() {
        let change = CellChange {
            fill: Some(FillChange::Solid("#aabbcc".into())),
            border: None,
        };
        assert_eq!(
            change.properties().unwrap(),
            json!({"fillColor":"#aabbcc","fillType":"solid"})
        );
        assert!(
            CellChange {
                fill: None,
                border: None
            }
            .properties()
            .is_err()
        );
    }

    #[test]
    fn clearing_borders_preserves_fill_and_ignores_unused_color() {
        let change = CellChange {
            fill: None,
            border: Some(BorderChange {
                scope: BorderScope::Inner,
                style: 0,
                width: 0,
                color: String::new(),
            }),
        };
        let properties = change.properties().unwrap();
        assert_eq!(properties.as_object().unwrap().len(), 4);
        for edge in ["borderLeft", "borderRight", "borderTop", "borderBottom"] {
            assert_eq!(properties[edge], json!({"type":0}));
        }
    }
}
