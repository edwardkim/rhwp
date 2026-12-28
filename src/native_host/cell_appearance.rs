//! Table-cell formatting shares the native highlight rectangle and the core's HWP style edits.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeTextPosition, NativeTextSelection,
};
use crate::model::table::TableZone;
use crate::model::{
    control::Control,
    table::{Cell, Table},
};
use crate::native_host::table_cell_selection::{
    cell_index, resolve_table, same_table, CellRange, SelectedCells,
};
use crate::native_host::NativeDocumentSession;

use super::{shape_formatting, DocumentCore, NativeEditOutcome, NativeEditor, NativeHostError};

type Properties = Map<String, Value>;
const EDGES: [&str; 4] = ["borderLeft", "borderRight", "borderTop", "borderBottom"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeCellBorderScope {
    #[default]
    Each,
    Outer,
    Inner,
    AsOne,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeTableCellAppearance {
    pub selected_cell_count: usize,
    pub editable: bool,
    pub values: Properties,
    pub formatting: Value,
    pub style_id: Option<u8>,
    pub style_catalog: crate::native_host::paragraph_style::NativeParagraphStyles,
}

pub(crate) fn property_bytes(properties: &Properties) -> usize {
    properties.iter().fold(0usize, |bytes, (key, value)| {
        // Account for each owned map entry, including B-tree node allocator slack.
        bytes
            .saturating_add(128)
            .saturating_add(key.capacity())
            .saturating_add(value_bytes(value))
    })
}

fn value_bytes(value: &Value) -> usize {
    match value {
        Value::Object(properties) => property_bytes(properties),
        Value::Array(values) => values.iter().fold(
            values
                .capacity()
                .saturating_mul(std::mem::size_of::<Value>()),
            |size, member| size.saturating_add(value_bytes(member)),
        ),
        Value::String(value) => value.capacity(),
        _ => 0,
    }
}

impl NativeTableCellAppearance {
    pub(crate) fn retained_bytes(&self) -> usize {
        property_bytes(&self.values)
            .saturating_add(value_bytes(&self.formatting))
            .saturating_add(self.style_catalog.retained_bytes())
    }
}

fn invalid(message: impl Into<String>) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}

pub(super) struct CellBlock<'a> {
    table: &'a Table,
    selected: SelectedCells,
    pub(super) editable: bool,
    section: usize,
    paragraph: usize,
    path: Vec<(usize, usize, usize)>,
}

impl<'a> CellBlock<'a> {
    pub(super) fn resolve_cells(
        core: &'a DocumentCore,
        selection: &NativeTextSelection,
        all: bool,
        cells: &[u32],
    ) -> Result<Self, NativeHostError> {
        let focus = &selection.focus;
        if !same_table(&selection.anchor, focus) {
            return Err(invalid(
                "cell selection endpoints must belong to the same table",
            ));
        }
        core.validate_native_text_position(&selection.anchor)?;
        core.validate_native_text_position(focus)?;
        let table = resolve_table(core, focus)?;
        let selected = SelectedCells::new(
            table,
            cell_index(&selection.anchor)?,
            cell_index(focus)?,
            all,
            cells,
        )?;
        let section = focus.section as usize;
        let paragraph = focus.paragraph as usize;
        let path = legacy_cell_path(&focus.cell_path);
        let mut editable =
            !table.common.locked && selected.cells(table).all(|(_, cell)| !cell.cell_protect());
        let mut host = &core.document().sections[section].paragraphs[paragraph];
        for (depth, &(control, cell, _)) in path[..path.len() - 1].iter().enumerate() {
            match &host.controls[control] {
                Control::Table(parent) => {
                    editable &= !parent.common.locked
                        && parent
                            .cells
                            .get(cell)
                            .is_some_and(|cell| !cell.cell_protect());
                }
                Control::Shape(shape) => editable &= !shape.common().locked,
                _ => {}
            }
            host = core.resolve_paragraph_by_path(section, paragraph, &path[..=depth])?;
        }
        Ok(Self {
            table,
            selected,
            editable,
            section,
            paragraph,
            path,
        })
    }

    pub(super) fn cells(&self) -> impl Iterator<Item = (usize, &Cell)> {
        self.selected.cells(self.table)
    }

    // A merged edge can touch several physical cells. Resolve the logical slots
    // once for both sparse selections and shared-edge protection.
    fn neighbor_indices(&self, cell: &Cell, side: usize) -> impl Iterator<Item = usize> + '_ {
        let (start, span, neighbor, horizontal) = match side {
            0 => (cell.row, cell.row_span, cell.col.checked_sub(1), false),
            1 => (
                cell.row,
                cell.row_span,
                cell.col.checked_add(cell.col_span),
                false,
            ),
            2 => (cell.col, cell.col_span, cell.row.checked_sub(1), true),
            _ => (
                cell.col,
                cell.col_span,
                cell.row.checked_add(cell.row_span),
                true,
            ),
        };
        (start..start.saturating_add(span)).filter_map(move |slot| {
            let at = neighbor?;
            let (row, col) = if horizontal { (at, slot) } else { (slot, at) };
            if row >= self.table.row_count || col >= self.table.col_count {
                return None;
            }
            self.table.cell_index_at(row, col)
        })
    }

    fn border_mask(
        &self,
        cell: &Cell,
        scope: NativeCellBorderScope,
    ) -> Result<[bool; 4], NativeHostError> {
        if self.selected.rectangular
            || !matches!(
                scope,
                NativeCellBorderScope::Inner | NativeCellBorderScope::Outer
            )
        {
            return Ok(edge_mask(cell, self.selected.range, scope));
        }
        let mut masks = [false; 4];
        for (side, mask) in masks.iter_mut().enumerate() {
            let span = if side >= 2 {
                cell.col_span
            } else {
                cell.row_span
            } as usize;
            let covered = self
                .neighbor_indices(cell, side)
                .filter(|&index| self.selected.contains(self.table, index))
                .count();
            if covered != 0 && covered != span {
                return Err(NativeHostError::Unsupported(
                    "a partially adjacent merged-cell edge requires per-cell borders".into(),
                ));
            }
            *mask = if scope == NativeCellBorderScope::Inner {
                covered != 0
            } else {
                covered == 0
            };
        }
        Ok(masks)
    }

    fn override_base(&self, cell: &Cell, visual: &Properties) -> Option<u16> {
        if !visual
            .keys()
            .any(|key| key != "centerLine" && !EDGES.contains(&key.as_str()))
        {
            return None;
        }
        // Only an existing override for this very cell owns its four sides.
        // A larger zone still paints its perimeter underneath.
        let mut base = None;
        for zone in &self.table.zones {
            if zone.border_fill_id > 0 && zone_bounds(self.table, zone).intersects(cell) {
                base = Some(0);
                if zone.start_row == cell.row
                    && zone.end_row == cell.row
                    && zone.start_col == cell.col
                    && zone.end_col == cell.col
                {
                    return Some(zone.border_fill_id);
                }
            }
        }
        base
    }

    fn properties(&self, core: &DocumentCore, index: usize) -> Result<Properties, NativeHostError> {
        let raw = core.cell_properties_json(self.table, index, false)?;
        let mut values: Properties =
            serde_json::from_str(&raw).map_err(|_| invalid("invalid core cell properties"))?;
        let cell = &self.table.cells[index];
        // Cellzone borders overlay only the perimeter. NONE leaves the underlying
        // line visible. Reading the complete zone style for every cell would hide
        // mixed interior widths/types whenever the user changes only the background.
        for zone in &self.table.zones {
            let bounds = zone_bounds(self.table, zone);
            if zone.border_fill_id == 0 || !bounds.intersects(cell) {
                continue;
            }
            let rendered = zone_properties(core, zone.border_fill_id)?;
            for (key, on_edge) in
                EDGES
                    .iter()
                    .zip(edge_mask(cell, bounds, NativeCellBorderScope::Outer))
            {
                if on_edge && rendered[*key]["type"].as_u64().unwrap_or(0) > 0 {
                    values.insert((*key).into(), rendered[*key].clone());
                }
            }
            if rendered["fillType"] != "none" {
                for key in ["fillType", "fillColor", "patternType", "patternColor"] {
                    values.insert(key.into(), rendered[key].clone());
                }
            }
            if rendered["diagonalSlash"].as_u64().unwrap_or(0) != 0
                || rendered["diagonalBackSlash"].as_u64().unwrap_or(0) != 0
            {
                for key in [
                    "diagonalLine",
                    "diagonalSlash",
                    "diagonalBackSlash",
                    "diagonalWidth",
                    "diagonalColor",
                ] {
                    values.insert(key.into(), rendered[key].clone());
                }
            }
        }
        Ok(values)
    }
}

impl NativeDocumentSession {
    pub fn table_cell_appearance(
        &self,
        revision: u64,
        selection: &NativeTextSelection,
        all: bool,
    ) -> Result<NativeTableCellAppearance, NativeHostError> {
        self.table_cell_appearance_for_cells(revision, selection, all, &[])
    }

    pub fn table_cell_appearance_for_cells(
        &self,
        revision: u64,
        selection: &NativeTextSelection,
        all: bool,
        cells: &[u32],
    ) -> Result<NativeTableCellAppearance, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        let block = CellBlock::resolve_cells(core, selection, all, cells)?;
        let info = &core.document().doc_info;
        let mut values: Properties = Map::new();
        let mut count = 0;
        let mut first = None;
        let mut mixed_style = false;
        let mut mixed_alignment = false;
        let mut shape_ids = BTreeSet::new();
        for (index, cell) in block.cells() {
            let mut current = block.properties(core, index)?;
            current.remove("borderFillId");
            if count == 0 {
                values = current;
            } else {
                for (key, value) in &mut values {
                    if let Some(edge) = value.as_object_mut() {
                        for (part, member) in edge {
                            if *member != current[key][part.as_str()] {
                                *member = Value::Null;
                            }
                        }
                    } else if *value != current[key] {
                        *value = Value::Null;
                    }
                }
            }
            count += 1;
            for para in &cell.paragraphs {
                let alignment = info
                    .para_shapes
                    .get(para.para_shape_id as usize)
                    .ok_or_else(|| invalid("unknown paragraph shape in selected cells"))?
                    .alignment;
                let (base, first_alignment) = first.get_or_insert((para, alignment));
                mixed_style |= base.style_id != para.style_id;
                mixed_alignment |= *first_alignment != alignment;
                if para.char_offsets.is_empty() {
                    shape_ids.insert(para.char_shape_id_at(0).unwrap_or(0));
                } else {
                    shape_ids.extend(para.char_shape_ids_in_range(0, para.char_offsets.len()));
                }
            }
        }
        let (formatting, style_id) = if let Some((base, _)) = first {
            let mut formatting = serde_json::to_value(shape_formatting(info, base, shape_ids)?)
                .map_err(|_| invalid("invalid core cell text formatting"))?;
            if mixed_style {
                formatting["paragraphStyleName"] = Value::Null;
            }
            if mixed_alignment {
                formatting["alignment"] = Value::Null;
            }
            (formatting, (!mixed_style).then_some(base.style_id))
        } else {
            (Value::Null, None)
        };
        Ok(NativeTableCellAppearance {
            selected_cell_count: count,
            editable: block.editable,
            values,
            formatting,
            style_id,
            style_catalog:
                crate::native_host::paragraph_style::NativeParagraphStyles::from_document(
                    info, style_id,
                ),
        })
    }
}

fn is_geometry(key: &str) -> bool {
    matches!(
        key,
        "width"
            | "height"
            | "paddingLeft"
            | "paddingRight"
            | "paddingTop"
            | "paddingBottom"
            | "applyInnerMargin"
            | "verticalAlign"
            | "textDirection"
            | "lineWrap"
            | "isHeader"
            | "cellProtect"
            | "editableInForm"
            | "fieldName"
    )
}

pub(crate) fn color(value: &mut Value) -> bool {
    let Some(s) = value.as_str() else {
        return false;
    };
    if s.len() != 7 || !s.starts_with('#') || !s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) {
        return false;
    }
    *value = Value::String(s.to_ascii_lowercase());
    true
}

pub(crate) fn integer(value: &Value, min: i64, max: i64) -> bool {
    value.as_i64().is_some_and(|n| (min..=max).contains(&n))
}

pub(crate) fn border_edge(value: &mut Value) -> bool {
    value.as_object_mut().is_some_and(|parts| {
        !parts.is_empty()
            && parts.iter_mut().all(|(part, v)| match part.as_str() {
                "type" => integer(v, 0, 17),
                "width" => integer(v, 0, 15),
                "color" => color(v),
                _ => false,
            })
    })
}

fn validate_patch(
    properties: &mut Properties,
    scope: NativeCellBorderScope,
) -> Result<(), NativeHostError> {
    if properties.is_empty() {
        return Err(invalid(
            "formatTableCells requires one or more cell properties",
        ));
    }
    for (key, value) in properties.iter_mut() {
        let valid = match key.as_str() {
            "width" | "height" => integer(value, 1, i32::MAX.into()),
            "paddingLeft" | "paddingRight" | "paddingTop" | "paddingBottom" => {
                integer(value, 0, i16::MAX.into())
            }
            "verticalAlign" | "lineWrap" => integer(value, 0, 2),
            "textDirection" => integer(value, 0, 1),
            "applyInnerMargin" | "isHeader" | "cellProtect" | "editableInForm" => {
                value.is_boolean()
            }
            "fieldName" => value.as_str().is_some_and(|name| {
                name.encode_utf16().count() <= 255 && !name.chars().any(char::is_control)
            }),
            "fillType" => matches!(value.as_str(), Some("none" | "solid")),
            "fillColor" | "patternColor" | "diagonalColor" => color(value),
            "patternType" => integer(value, -1, 5),
            "diagonalLine" => integer(value, 0, 17),
            "diagonalWidth" => integer(value, 0, 15),
            "diagonalSlash" | "diagonalBackSlash" => integer(value, 0, 7),
            "centerLine" => {
                matches!(
                    value.as_str(),
                    Some("NONE" | "HORIZONTAL" | "VERTICAL" | "CROSS")
                ) && (scope != NativeCellBorderScope::AsOne || value == "NONE")
            }
            edge if EDGES.contains(&edge) => border_edge(value),
            _ => false,
        };
        if !valid {
            return Err(invalid(format!("invalid cell property {key}")));
        }
    }
    if properties.get("centerLine").is_some_and(|v| v != "NONE")
        && ["diagonalSlash", "diagonalBackSlash"]
            .iter()
            .any(|k| properties.get(*k).and_then(Value::as_u64).unwrap_or(0) != 0)
    {
        return Err(invalid(
            "cell center lines and diagonals are mutually exclusive",
        ));
    }
    if properties.get("fillType").is_none()
        && ["fillColor", "patternColor", "patternType"]
            .iter()
            .any(|k| properties.contains_key(*k))
    {
        properties.insert("fillType".into(), "solid".into());
    }
    if properties.get("fillType").is_some_and(|v| v == "none") {
        for key in ["fillColor", "patternColor", "patternType"] {
            properties.remove(key);
        }
    }
    Ok(())
}

/// Resolve sparse line components against each cell's own line. A color-only edit must
/// not copy the focused cell's width or type onto other rows or columns.
fn cell_patch(current: &Properties, changes: &Properties, edges: [bool; 4]) -> Properties {
    let mut result = Properties::new();
    for (key, value) in changes {
        if let Some(index) = EDGES.iter().position(|edge| *edge == key) {
            if !edges[index] {
                continue;
            }
            let mut line = current[key].clone();
            for (part, v) in value.as_object().expect("validated line") {
                line[part] = v.clone();
            }
            if line != current[key] {
                result.insert(key.clone(), line);
            }
        } else if current.get(key) != Some(value) {
            result.insert(key.clone(), value.clone());
        }
    }
    if result.contains_key("fillColor")
        || result.contains_key("patternType")
        || result.contains_key("patternColor")
    {
        result.insert("fillType".into(), "solid".into());
    }
    result
}

fn edge_mask(cell: &Cell, range: CellRange, scope: NativeCellBorderScope) -> [bool; 4] {
    let outer = [
        cell.col == range.left,
        cell.col.saturating_add(cell.col_span) == range.right,
        cell.row == range.top,
        cell.row.saturating_add(cell.row_span) == range.bottom,
    ];
    match scope {
        NativeCellBorderScope::Outer => outer,
        NativeCellBorderScope::Inner => outer.map(|b| !b),
        _ => [true; 4],
    }
}

pub(in crate::native_host) fn with_batch(
    core: &mut DocumentCore,
    edit: impl FnOnce(&mut DocumentCore) -> Result<(), NativeHostError>,
) -> Result<(), NativeHostError> {
    if core.batch_mode {
        return edit(core);
    }
    core.batch_mode = true;
    let result = edit(core);
    core.batch_mode = false;
    if result.is_ok() {
        core.flush_cell_format_vpos();
        core.paginate();
    }
    result
}

fn zone_properties(core: &DocumentCore, id: u16) -> Result<Properties, NativeHostError> {
    serde_json::from_str(&format!("{{{}}}", core.build_border_fill_json_by_id(id)))
        .map_err(|_| invalid("invalid core cellzone properties"))
}

// The saved end address can designate the origin of a merged cell. Use the
// same exclusive grid boundary for querying, editing and painting the zone.
fn zone_bounds(table: &Table, zone: &TableZone) -> CellRange {
    let end = table
        .cell_index_at(zone.end_row, zone.end_col)
        .and_then(|i| table.cells.get(i))
        .filter(|c| c.row == zone.end_row && c.col == zone.end_col);
    CellRange {
        top: zone.start_row,
        left: zone.start_col,
        bottom: zone
            .end_row
            .saturating_add(end.map_or(1, |c| c.row_span.max(1)))
            .min(table.row_count),
        right: zone
            .end_col
            .saturating_add(end.map_or(1, |c| c.col_span.max(1)))
            .min(table.col_count),
    }
}

// Opposite sides of adjacent cells cover the same grid line.
type GridLine = (bool, u16);
fn edge_span(bounds: CellRange, side: usize) -> (GridLine, Range<u16>) {
    match side {
        0 => ((false, bounds.left), bounds.top..bounds.bottom),
        1 => ((false, bounds.right), bounds.top..bounds.bottom),
        2 => ((true, bounds.top), bounds.left..bounds.right),
        _ => ((true, bounds.bottom), bounds.left..bounds.right),
    }
}

// A new BorderFill defaults to four solid lines. A sparse overlay must
// explicitly leave every unspecified edge transparent.
fn transparent_edges(patch: &mut Properties) {
    for edge in EDGES {
        patch
            .entry(edge)
            .or_insert_with(|| serde_json::json!({"type": 0}));
    }
}

// Cuts may overlap when both cells share a selected edge. No overlap with
// this zone yields None. Some(empty) removes the whole edge.
fn remaining_runs(span: Range<u16>, cuts: &[Range<u16>]) -> Option<Vec<Range<u16>>> {
    let mut from = span.start;
    let mut kept = Vec::new();
    for cut in cuts {
        if cut.start >= span.end {
            break;
        }
        if cut.end <= from {
            continue;
        }
        if cut.start > from {
            kept.push(from..cut.start);
        }
        from = cut.end;
    }
    if from == span.start {
        return None;
    }
    if from < span.end {
        kept.push(from..span.end);
    }
    Some(kept)
}

// A NONE edge cannot erase an earlier zone's line. Keep the fill, diagonals
// and other sides in the original zone, and retain just the untouched runs
// of the edited side in border-only strips at the same stacking position.
fn trim_zone_edges(
    core: &mut DocumentCore,
    section: usize,
    paragraph: usize,
    path: &[(usize, usize, usize)],
    mut edits: BTreeMap<GridLine, Vec<Range<u16>>>,
) -> Result<(), NativeHostError> {
    if edits.is_empty() {
        return Ok(());
    }
    for spans in edits.values_mut() {
        spans.sort_unstable_by_key(|span| span.start);
    }
    let table = core.resolve_table_mut_by_cell_path(section, paragraph, path)?;
    let zones: Vec<_> = table
        .zones
        .iter()
        .map(|z| (z.clone(), zone_bounds(table, z)))
        .collect();
    let mut result = Vec::with_capacity(zones.len());
    for (mut zone, bounds) in zones {
        let mut cleared = Properties::new();
        for (side, edge) in EDGES.iter().enumerate() {
            let (line, span) = edge_span(bounds, side);
            let Some(cuts) = edits.get(&line) else {
                continue;
            };
            let Some(kept) = remaining_runs(span, cuts) else {
                continue;
            };
            let original = zone_properties(core, zone.border_fill_id)?;
            if original[*edge]["type"] == 0 {
                continue;
            }
            cleared.insert((*edge).into(), serde_json::json!({"type": 0}));
            if kept.is_empty() {
                continue;
            }
            let mut only_edge = Properties::new();
            only_edge.insert((*edge).into(), original[*edge].clone());
            transparent_edges(&mut only_edge);
            let id = core.create_border_fill_from_json(&Value::Object(only_edge).to_string());
            for run in kept {
                let (horizontal, axis) = line;
                let inside = if matches!(side, 0 | 2) {
                    axis
                } else {
                    axis.saturating_sub(1)
                };
                let mut strip = TableZone {
                    start_row: inside,
                    end_row: inside,
                    start_col: run.start,
                    end_col: run.end - 1,
                    border_fill_id: id,
                };
                if !horizontal {
                    std::mem::swap(&mut strip.start_row, &mut strip.start_col);
                    std::mem::swap(&mut strip.end_row, &mut strip.end_col);
                }
                let table = core.resolve_table_mut_by_cell_path(section, paragraph, path)?;
                if edge_span(zone_bounds(table, &strip), side) != (line, run) {
                    return Err(NativeHostError::Unsupported(
                        "cannot split a border across a merged cell".into(),
                    ));
                }
                result.push(strip);
            }
        }
        if !cleared.is_empty() {
            cleared.insert("borderFillId".into(), zone.border_fill_id.into());
            zone.border_fill_id =
                core.create_border_fill_from_json(&Value::Object(cleared).to_string());
        }
        result.push(zone);
        if result.len() > usize::from(u16::MAX) {
            return Err(NativeHostError::LimitExceeded(
                "table cellzone limit exceeded".into(),
            ));
        }
    }
    core.resolve_table_mut_by_cell_path(section, paragraph, path)?
        .zones = result;
    Ok(())
}

struct PhysicalPatch {
    index: usize,
    geometry: Properties,
    appearance: Properties,
    // A covering cellzone paints above individual cells. A later one-cell zone keeps
    // the visual edit limited to this cell without changing any neighboring zone.
    zone: Option<(u16, u16, u16)>,
}

impl NativeEditor {
    /// 그 셀의 여백·정렬·선·채우기를 다른 셀에 그대로 입힐 수 있는 꼴로 읽는다. 셀 이름과
    /// 보호처럼 모양이 아닌 속성은 뺀다. 표의 셀이 아니면 없다.
    pub(in crate::native_host) fn copied_cell_shape(
        &self,
        position: &NativeTextPosition,
    ) -> Result<Option<Properties>, NativeHostError> {
        let core = self.session().document();
        if position.cell_path.is_empty() || resolve_table(core, position).is_err() {
            return Ok(None);
        }
        let selection = NativeTextSelection {
            anchor: position.clone(),
            focus: position.clone(),
        };
        let block = CellBlock::resolve_cells(core, &selection, false, &[])?;
        let mut values = block.properties(core, cell_index(position)?)?;
        super::text_shape::drop_invisible(&mut values);
        if ["diagonalSlash", "diagonalBackSlash"]
            .iter()
            .all(|key| values.get(*key).and_then(Value::as_u64).unwrap_or(0) == 0)
        {
            for key in ["diagonalLine", "diagonalWidth", "diagonalColor"] {
                values.remove(key);
            }
        }
        values.retain(|key, value| {
            let shape = match key.as_str() {
                "applyInnerMargin" | "verticalAlign" | "textDirection" => true,
                key => !is_geometry(key) || key.starts_with("padding"),
            };
            let mut one = Properties::from_iter([(key.clone(), value.clone())]);
            shape && validate_patch(&mut one, NativeCellBorderScope::Each).is_ok()
        });
        Ok(Some(values))
    }

    pub(in crate::native_host) fn format_table_cells(
        &mut self,
        revision: u64,
        selection: NativeTextSelection,
        all: bool,
        scope: NativeCellBorderScope,
        mut changes: Properties,
        cells: &[u32],
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        validate_patch(&mut changes, scope)?;
        let core = self.session().document();
        let block = CellBlock::resolve_cells(core, &selection, all, cells)?;
        if scope == NativeCellBorderScope::AsOne && !block.selected.rectangular {
            return Err(NativeHostError::Unsupported(
                "one border zone requires a rectangular cell selection".into(),
            ));
        }
        if !block.editable {
            return Err(NativeHostError::Unsupported(
                "the table or its container is locked".into(),
            ));
        }
        let range = block.selected.range;
        let geometry: Properties = changes
            .iter()
            .filter(|(k, _)| is_geometry(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let appearance: Properties = changes
            .into_iter()
            .filter(|(k, _)| !is_geometry(k))
            .collect();
        let mut patches = Vec::new();
        let mut zone = None;
        let mut any_visual_difference = false;
        let mut zone_edges: [Option<Value>; 4] = Default::default();
        for (index, cell) in block.cells() {
            let current = block.properties(core, index)?;
            let mask = block.border_mask(
                cell,
                if scope == NativeCellBorderScope::AsOne {
                    NativeCellBorderScope::Outer
                } else {
                    scope
                },
            )?;
            let mut visual = cell_patch(&current, &appearance, mask);
            for (side, key) in EDGES.iter().enumerate() {
                if visual.contains_key(*key)
                    && block
                        .neighbor_indices(cell, side)
                        .any(|index| block.table.cells.get(index).is_some_and(Cell::cell_protect))
                {
                    return Err(NativeHostError::Unsupported(
                        "shared border belongs to a protected neighbor".into(),
                    ));
                }
            }
            any_visual_difference |= !visual.is_empty();
            let cell_zone = if visual.is_empty() || scope == NativeCellBorderScope::AsOne {
                None
            } else {
                block
                    .override_base(cell, &visual)
                    .map(|id| (cell.row, cell.col, id))
            };
            if cell_zone.is_some()
                && visual.get("fillType").is_some_and(|v| v == "solid")
                && current["fillType"] == "solid"
            {
                for key in ["fillColor", "patternColor", "patternType"] {
                    visual.entry(key).or_insert_with(|| current[key].clone());
                }
            }
            if scope == NativeCellBorderScope::AsOne {
                // One HWP zone can hold one style per side. If the selected side's
                // existing widths/types differ, leave that zone edge transparent
                // and keep the individually patched perimeter segments instead.
                for (i, edge) in EDGES.iter().enumerate() {
                    if mask[i] && appearance.contains_key(*edge) {
                        let desired = visual.get(*edge).unwrap_or(&current[*edge]);
                        let merged = zone_edges[i].get_or_insert_with(|| desired.clone());
                        if *merged != *desired {
                            *merged = Value::Null;
                        }
                    }
                }
                // Physical fills are painted above the zone. Match them as well
                // so an already-colored cell shows the newly selected zone fill.
                visual.retain(|key, _| {
                    EDGES.contains(&key.as_str())
                        || matches!(
                            key.as_str(),
                            "fillType" | "fillColor" | "patternType" | "patternColor"
                        )
                });
            }
            let layout = cell_patch(&current, &geometry, [false; 4]);
            if !layout.is_empty() || !visual.is_empty() {
                patches.push(PhysicalPatch {
                    index,
                    geometry: layout,
                    appearance: visual,
                    zone: cell_zone,
                });
            }
        }
        if scope == NativeCellBorderScope::AsOne && !appearance.is_empty() {
            let existing = block.table.zones.iter().rev().find(|zone| {
                zone.start_row == range.top
                    && zone.start_col == range.left
                    && zone.end_row.saturating_add(1) == range.bottom
                    && zone.end_col.saturating_add(1) == range.right
            });
            // A new zone is an independent layer. Missing border/fill definitions
            // remain transparent so the original physical cell styles keep painting.
            let id = existing.map_or(0, |z| z.border_fill_id);
            let baseline = zone_properties(core, id)?;
            let mut patch = cell_patch(&baseline, &appearance, [false; 4]);
            for (edge, desired) in EDGES.iter().zip(zone_edges.into_iter()) {
                if let Some(desired) = desired {
                    if desired.is_null() {
                        if baseline[*edge]["type"] != 0 {
                            let mut empty = baseline[*edge].clone();
                            empty["type"] = 0.into();
                            patch.insert((*edge).into(), empty);
                        }
                    } else if desired != baseline[*edge] {
                        patch.insert((*edge).into(), desired);
                    }
                }
            }
            let diagonal = appearance.contains_key("diagonalSlash")
                || appearance.contains_key("diagonalBackSlash");
            if !patch.is_empty() && (existing.is_some() || any_visual_difference || diagonal) {
                if id == 0 {
                    transparent_edges(&mut patch);
                }
                patch.insert("borderFillId".into(), id.into());
                zone = Some(patch);
            }
        }
        if patches.is_empty() && zone.is_none() {
            return Ok(self.outcome(false, false));
        }
        let mut edits = BTreeMap::<GridLine, Vec<Range<u16>>>::new();
        if !block.table.zones.is_empty() {
            for patch in &patches {
                let cell = &block.table.cells[patch.index];
                let bounds = CellRange {
                    top: cell.row,
                    left: cell.col,
                    bottom: cell.row.saturating_add(cell.row_span),
                    right: cell.col.saturating_add(cell.col_span),
                };
                for (side, edge) in EDGES.iter().enumerate() {
                    if let Some(value) = patch.appearance.get(*edge) {
                        if scope != NativeCellBorderScope::AsOne || value["type"] == 0 {
                            let (line, span) = edge_span(bounds, side);
                            edits.entry(line).or_default().push(span);
                        }
                    }
                }
            }
        }
        let CellBlock {
            section,
            paragraph,
            path,
            ..
        } = block;
        let caret = self.selection().clone();
        self.edit_explicit_ranges_transaction(revision, move |core| {
            with_batch(core, |core| {
                for patch in patches {
                    if !patch.geometry.is_empty() {
                        core.set_cell_properties_at_path_native(
                            section,
                            paragraph,
                            &path,
                            patch.index,
                            &Value::Object(patch.geometry).to_string(),
                            false,
                        )?;
                    }
                    if !patch.appearance.is_empty() {
                        // The core also updates the opposite edge of adjacent cells.
                        // Read its live base ID inside the transaction after those edits.
                        core.set_cell_properties_at_path_native(
                            section,
                            paragraph,
                            &path,
                            patch.index,
                            &Value::Object(patch.appearance.clone()).to_string(),
                            false,
                        )?;
                        if let Some((row, col, base)) = patch.zone {
                            let mut visual = patch.appearance;
                            // Edges are now owned by the edited physical cells.
                            visual.retain(|key, _| {
                                key != "centerLine" && !EDGES.contains(&key.as_str())
                            });
                            if base == 0 {
                                transparent_edges(&mut visual);
                            }
                            visual.insert("borderFillId".into(), base.into());
                            core.set_cell_zone_properties_at_path_native(
                                section,
                                paragraph,
                                &path,
                                row,
                                col,
                                row,
                                col,
                                &Value::Object(visual).to_string(),
                            )?;
                        }
                    }
                }
                if let Some(patch) = zone {
                    core.set_cell_zone_properties_at_path_native(
                        section,
                        paragraph,
                        &path,
                        range.top,
                        range.left,
                        range.bottom - 1,
                        range.right - 1,
                        &Value::Object(patch).to_string(),
                    )?;
                }
                trim_zone_edges(core, section, paragraph, &path, edits)?;
                if core.document().doc_info.border_fills.len() > u16::MAX as usize {
                    return Err(NativeHostError::LimitExceeded(
                        "cell border-fill ID limit exceeded".into(),
                    ));
                }
                Ok(())
            })?;
            Ok(caret)
        })
    }
}
