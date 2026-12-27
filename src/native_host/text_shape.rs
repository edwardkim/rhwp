//! 글자 모양·문단 모양 창의 값을 읽고 바꾼다. 길이는 문서에 저장된 단위를 그대로 쓰고,
//! 모양이 다른 글에는 바뀐 값만 저마다의 모양에 덧씌운다.
use super::cell_appearance::{property_bytes, with_batch, CellBlock};
use super::{NativeEditOutcome, NativeEditor, NativeHostError};
use crate::document_core::native_interaction::{
    legacy_cell_path, same_container, NativeTextPosition, NativeTextSelection,
};
use crate::document_core::DocumentCore;
use crate::model::paragraph::{CharShapeRef, Paragraph};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::ops::Range;

pub(in crate::native_host) type Props = Map<String, Value>;

#[derive(Clone, Debug, Serialize)]
pub struct NativeTextShape {
    pub paragraph: Props,
    pub character: Props,
}

impl NativeTextShape {
    pub(crate) fn retained_bytes(&self) -> usize {
        property_bytes(&self.paragraph).saturating_add(property_bytes(&self.character))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Character,
    Paragraph,
}

const EDGES: [&str; 4] = ["borderLeft", "borderRight", "borderTop", "borderBottom"];

/// 한글·영문·한자·일어·외국어·기호·사용자의 일곱 언어마다 값이 하나씩 있는 글자 속성.
const SLOTS: [&str; 5] = [
    "fontFamilies",
    "ratios",
    "spacings",
    "relativeSizes",
    "charOffsets",
];

fn valid_slot(key: &str, value: &Value) -> bool {
    match key {
        "fontFamilies" => value.as_str().is_some_and(|name| {
            !name.trim().is_empty()
                && name.chars().count() <= 64
                && !name.chars().any(char::is_control)
        }),
        "ratios" => number(value, 50, 200),
        "spacings" => number(value, -50, 50),
        "relativeSizes" => number(value, 10, 250),
        _ => number(value, -100, 100),
    }
}

fn invalid(reason: impl Into<String>) -> NativeHostError {
    NativeHostError::InvalidArgument(reason.into())
}

fn allowed(key: &str, shape: Shape) -> bool {
    EDGES.contains(&key)
        || matches!(
            key,
            "fillType" | "fillColor" | "patternType" | "patternColor"
        )
        || match shape {
            Shape::Character => matches!(
                key,
                "bold"
                    | "italic"
                    | "fontSize"
                    | "fontFamilies"
                    | "ratios"
                    | "spacings"
                    | "relativeSizes"
                    | "charOffsets"
                    | "underline"
                    | "underlineType"
                    | "underlineShape"
                    | "underlineColor"
                    | "strikethrough"
                    | "emboss"
                    | "engrave"
                    | "strikeShape"
                    | "strikeColor"
                    | "superscript"
                    | "subscript"
                    | "textColor"
                    | "shadeColor"
                    | "outlineType"
                    | "shadowType"
                    | "shadowColor"
                    | "shadowOffsetX"
                    | "shadowOffsetY"
                    | "emphasisDot"
                    | "kerning"
            ),
            Shape::Paragraph => matches!(
                key,
                "alignment"
                    | "marginLeft"
                    | "marginRight"
                    | "indent"
                    | "spacingBefore"
                    | "spacingAfter"
                    | "lineSpacing"
                    | "lineSpacingType"
                    | "headType"
                    | "paraLevel"
                    | "widowOrphan"
                    | "keepWithNext"
                    | "keepLines"
                    | "pageBreakBefore"
                    | "fontLineHeight"
                    | "singleLine"
                    | "autoSpaceKrEn"
                    | "autoSpaceKrNum"
                    | "verticalAlign"
                    | "englishBreakUnit"
                    | "koreanBreakUnit"
                    | "tabAutoLeft"
                    | "tabAutoRight"
                    | "tabStops"
                    | "borderSpacing"
                    | "borderConnect"
                    | "borderIgnoreMargin"
            ),
        }
}

fn number(v: &Value, min: i64, max: i64) -> bool {
    v.as_i64().is_some_and(|n| (min..=max).contains(&n))
}

fn color(v: &Value) -> bool {
    v.as_str().is_some_and(|s| {
        s.len() == 7 && s.starts_with('#') && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
    })
}

fn validate(props: &mut Props, shape: Shape) -> Result<(), NativeHostError> {
    for (key, value) in props.iter_mut() {
        let one_of = |items: &[&str]| value.as_str().is_some_and(|s| items.contains(&s));
        let valid = allowed(key, shape)
            && match key.as_str() {
                k if k.ends_with("Color") => color(value),
                k if EDGES.contains(&k) => value.as_object().is_some_and(|obj| {
                    !obj.is_empty()
                        && obj.iter().all(|(k, v)| match k.as_str() {
                            "type" => number(v, 0, 16),
                            "width" => number(v, 0, 15),
                            "color" => color(v),
                            _ => false,
                        })
                }),
                "alignment" => {
                    one_of(&["justify", "left", "right", "center", "distribute", "split"])
                }
                "underlineType" => one_of(&["None", "Bottom", "Top"]),
                "lineSpacingType" => one_of(&["Percent", "Fixed", "SpaceOnly", "Minimum"]),
                "headType" => one_of(&["None", "Outline", "Number", "Bullet"]),
                "fillType" => one_of(&["none", "solid"]),
                "marginLeft" | "marginRight" | "indent" | "spacingBefore" | "spacingAfter" => {
                    number(value, -2_000_000, 2_000_000)
                }
                "lineSpacing" => number(value, 0, 2_000_000),
                k if SLOTS.contains(&k) => value.as_array().is_some_and(|slots| {
                    slots.len() == 7
                        && slots.iter().any(|slot| !slot.is_null())
                        && slots
                            .iter()
                            .all(|slot| slot.is_null() || valid_slot(k, slot))
                }),
                "fontSize" => number(value, 100, 409600),
                "patternType" => number(value, -1, 5),
                "paraLevel" | "outlineType" => number(value, 0, 7),
                "underlineShape" | "strikeShape" => number(value, 0, 15),
                "shadowOffsetX" | "shadowOffsetY" => number(value, -100, 100),
                "verticalAlign" => number(value, 0, 3),
                "shadowType" | "englishBreakUnit" => number(value, 0, 2),
                "koreanBreakUnit" => number(value, 0, 1),
                "emphasisDot" => number(value, 0, 15),
                "borderSpacing" => value.as_array().is_some_and(|a| {
                    a.len() == 4
                        && a.iter().any(|v| !v.is_null())
                        && a.iter()
                            .all(|v| v.is_null() || number(v, i16::MIN.into(), i16::MAX.into()))
                }),
                "tabStops" => value.as_array().is_some_and(|a| {
                    a.len() <= 256
                        && a.iter().all(|v| {
                            v.as_object().is_some_and(|o| {
                                o.len() == 3
                                    && o.get("position").is_some_and(|v| number(v, 0, 2_000_000))
                                    && o.get("type").is_some_and(|v| number(v, 0, 3))
                                    && o.get("fill").is_some_and(|v| number(v, 0, 16))
                            })
                        })
                        && a.windows(2)
                            .all(|pair| pair[0]["position"].as_i64() < pair[1]["position"].as_i64())
                }),
                _ => value.is_boolean(),
            };
        if !valid {
            return Err(invalid(format!("invalid text shape property {key}")));
        }
        if let Some(s) = value.as_str().filter(|_| key.ends_with("Color")) {
            *value = json!(s.to_ascii_lowercase());
        }
        if let Some(edge) = value.as_object_mut() {
            if let Some(s) = edge.get_mut("color") {
                *s = json!(s.as_str().unwrap_or_default().to_ascii_lowercase());
            }
        }
    }
    if props.get("emboss") == Some(&Value::Bool(true))
        && props.get("engrave") == Some(&Value::Bool(true))
    {
        return Err(invalid("emboss and engrave are mutually exclusive"));
    }
    if props.get("superscript") == Some(&Value::Bool(true))
        && props.get("subscript") == Some(&Value::Bool(true))
    {
        return Err(invalid("superscript and subscript are mutually exclusive"));
    }
    Ok(())
}

fn read(
    core: &DocumentCore,
    section: usize,
    id: u32,
    shape: Shape,
) -> Result<Props, NativeHostError> {
    let id = u16::try_from(id).map_err(|_| invalid("invalid text style identifier"))?;
    let source = match shape {
        Shape::Character
            if core
                .document()
                .doc_info
                .char_shapes
                .get(id as usize)
                .is_some() =>
        {
            core.build_char_properties_json_by_id(id)
        }
        Shape::Paragraph
            if core
                .document()
                .doc_info
                .para_shapes
                .get(id as usize)
                .is_some() =>
        {
            core.build_para_properties_json(id, section)
        }
        _ => return Err(invalid("unknown text shape in selection")),
    };
    let mut props: Props =
        serde_json::from_str(&source).map_err(|_| invalid("invalid core text shape"))?;
    props.retain(|key, _| {
        key == "borderFillId"
            || (shape == Shape::Paragraph && key == "numberingId")
            || allowed(key, shape)
    });
    if shape == Shape::Character {
        let info = &core.document().doc_info;
        let fonts = &info.char_shapes[id as usize].font_ids;
        let families: [Option<&str>; 7] = std::array::from_fn(|slot| {
            info.font_faces
                .get(slot)
                .and_then(|list| list.get(fonts[slot] as usize))
                .map(|face| face.name.as_str())
        });
        props.insert("fontFamilies".into(), json!(families));
    }
    if shape == Shape::Paragraph {
        let raw = &core.document().doc_info.para_shapes[id as usize];
        for (key, n) in [
            ("marginLeft", raw.margin_left),
            ("marginRight", raw.margin_right),
            ("indent", raw.indent),
            ("spacingBefore", raw.spacing_before),
            ("spacingAfter", raw.spacing_after),
            ("lineSpacing", raw.line_spacing),
        ] {
            props.insert(key.into(), json!(n));
        }
    }
    Ok(props)
}

/// 빈 자리(null)는 지금 값을 그대로 둔다는 뜻인 배열.
fn is_partial_array(key: &str) -> bool {
    key == "borderSpacing" || SLOTS.contains(&key)
}

/// 스타일처럼 글이 아닌 곳이 가리키는 모양을 모양 창과 같은 꼴로 읽는다.
pub(crate) fn read_shape(
    core: &DocumentCore,
    section: usize,
    id: u32,
    character: bool,
) -> Result<Props, NativeHostError> {
    read(core, section, id, shape_of(character))
}

/// 바꿀 값을 거르고 `base`에서 실제로 달라지는 값만 코어에 줄 꼴로 만든다.
pub(crate) fn prepare_shape(
    base: &Props,
    mut patch: Props,
    character: bool,
) -> Result<Option<String>, NativeHostError> {
    validate(&mut patch, shape_of(character))?;
    if character {
        normalized_character(&mut patch);
    }
    Ok(prepare(base, &patch))
}

fn shape_of(character: bool) -> Shape {
    if character {
        Shape::Character
    } else {
        Shape::Paragraph
    }
}

/// 읽은 모양에서 다시 쓸 수 있는 값만 남긴다. 그림 채우기처럼 모양 창이 다루지 않는
/// 값과 보이지 않는 선·채우기의 색은 옮기지 않는다.
fn keep_settable(props: &mut Props, shape: Shape) {
    drop_invisible(props);
    props.retain(|key, value| {
        let mut one = Props::from_iter([(key.clone(), value.clone())]);
        validate(&mut one, shape).is_ok()
    });
}

/// 없는 선의 굵기와 없는 채우기의 색은 뜻이 없으므로 지운다. 그대로 옮기면 채우기가
/// 새로 생긴다.
pub(super) fn drop_invisible(props: &mut Props) {
    for edge in EDGES {
        if props.get(edge).is_some_and(|line| line["type"] == 0) {
            props.insert(edge.into(), json!({ "type": 0 }));
        }
    }
    match props.get("fillType").and_then(Value::as_str) {
        Some("solid") => {}
        kind => {
            if kind != Some("none") {
                props.remove("fillType");
            }
            for key in ["fillColor", "patternColor", "patternType"] {
                props.remove(key);
            }
        }
    }
}

fn same(a: &Value, b: &Value) -> bool {
    match (a.as_str(), b.as_str()) {
        (Some(x), Some(y)) if x.starts_with('#') => x.eq_ignore_ascii_case(y),
        _ => a == b,
    }
}

fn mixed(a: &mut Value, b: &Value, individual_values: bool) {
    match (a, b) {
        (Value::Object(left), Value::Object(right)) => {
            for (key, v) in left {
                mixed(
                    v,
                    right.get(key).unwrap_or(&Value::Null),
                    is_partial_array(key),
                );
            }
        }
        (Value::Array(left), Value::Array(right))
            if individual_values && left.len() == right.len() =>
        {
            for (x, y) in left.iter_mut().zip(right) {
                mixed(x, y, false);
            }
        }
        (v, other) if !same(v, other) => *v = Value::Null,
        _ => {}
    }
}

fn include(aggregate: &mut Option<Value>, props: Props) {
    let value = Value::Object(props);
    if let Some(first) = aggregate {
        mixed(first, &value, false);
    } else {
        *aggregate = Some(value);
    }
}

fn merge_property(key: &str, current: &mut Value, value: &Value) {
    match (current, value) {
        (Value::Object(old), Value::Object(new)) => overlay(old, new),
        (Value::Array(old), Value::Array(new)) if is_partial_array(key) => {
            for (slot, change) in old.iter_mut().zip(new) {
                if !change.is_null() {
                    slot.clone_from(change);
                }
            }
        }
        (old, new) => old.clone_from(new),
    }
}

fn overlay(base: &mut Props, patch: &Props) {
    for (key, value) in patch {
        merge_property(key, base.entry(key.clone()).or_insert(Value::Null), value);
    }
}

// Complete only the changed border edge against this specific physical base.
// Supplying another run's borderFillId would copy unrelated lines/fills across it.
fn prepare(base: &Props, patch: &Props) -> Option<String> {
    if patch.is_empty() {
        return None;
    }
    let mut changes = Props::new();
    for (key, value) in patch {
        let before = base.get(key).unwrap_or(&Value::Null);
        let mut after = before.clone();
        merge_property(key, &mut after, value);
        if !same(before, &after) {
            changes.insert(key.clone(), after);
        }
    }
    // A dialog can include the last colour alongside an explicit "none".
    // That instruction still applies when this run was already unfilled.
    if patch.get("fillType").is_some_and(|kind| kind == "none") {
        for key in ["fillColor", "patternColor", "patternType"] {
            changes.remove(key);
        }
    } else if changes
        .keys()
        .any(|k| matches!(k.as_str(), "fillColor" | "patternColor" | "patternType"))
    {
        changes.insert("fillType".into(), json!("solid"));
    }
    if changes.is_empty() {
        return None;
    }
    if changes
        .keys()
        .any(|key| EDGES.contains(&key.as_str()) || key == "fillType")
    {
        changes.insert(
            "borderFillId".into(),
            base.get("borderFillId").cloned().unwrap_or(json!(0)),
        );
    }
    Some(Value::Object(changes).to_string())
}

pub(crate) struct Span {
    pub(crate) position: NativeTextPosition,
    range: Range<usize>,
}

fn spans(
    core: &DocumentCore,
    selection: &NativeTextSelection,
    cell_block: bool,
    cells: &[u32],
) -> Result<(Vec<Span>, bool), NativeHostError> {
    if !cell_block && !cells.is_empty() {
        return Err(invalid("explicit cells require a cell text-shape request"));
    }
    let mut spans = Vec::new();
    if cell_block {
        let block = CellBlock::resolve_cells(core, selection, false, cells)?;
        let mut editable = block.editable;
        for (index, cell) in block.cells() {
            editable &= !cell.cell_protect();
            for (i, para) in cell.paragraphs.iter().enumerate() {
                let mut position = selection.focus.clone();
                let leaf = position
                    .cell_path
                    .last_mut()
                    .ok_or_else(|| invalid("missing cell"))?;
                leaf.cell = index.try_into().map_err(|_| invalid("too many cells"))?;
                leaf.paragraph = i.try_into().map_err(|_| invalid("too many paragraphs"))?;
                position.scalar_offset = 0;
                position.inline_affinity = 0;
                spans.push(Span {
                    position,
                    range: 0..para.char_offsets.len(),
                });
            }
        }
        return Ok((spans, editable));
    }
    let spans = scalar_spans(core, selection)?;
    let editable = core
        .native_editable_text_paragraph(&selection.anchor)
        .is_ok();
    Ok((spans, editable))
}

pub(crate) fn scalar_spans(
    core: &DocumentCore,
    selection: &NativeTextSelection,
) -> Result<Vec<Span>, NativeHostError> {
    let (first, last) = selection.ordered();
    if !same_container(first, last) {
        return Err(invalid("text selection crosses a container"));
    }
    core.validate_native_text_position(first)?;
    core.validate_native_text_position(last)?;
    let mut spans = Vec::new();
    let paragraphs = core.native_text_container(first)?;
    for idx in first.leaf_paragraph()..=last.leaf_paragraph() {
        let para = &paragraphs[idx as usize];
        // A selection ending at offset zero excludes that next paragraph.
        if idx == last.leaf_paragraph() && idx != first.leaf_paragraph() && last.scalar_offset == 0
        {
            break;
        }
        let mut position = first.clone();
        position.set_leaf_paragraph(idx);
        position.scalar_offset = 0;
        let from = if idx == first.leaf_paragraph() {
            first.scalar_offset as usize
        } else {
            0
        };
        let to = if idx == last.leaf_paragraph() {
            last.scalar_offset as usize
        } else {
            para.char_offsets.len()
        };
        if to > para.char_offsets.len() || from > to {
            return Err(invalid("invalid text shape range"));
        }
        spans.push(Span {
            position,
            range: from..to,
        });
    }
    Ok(spans)
}

fn runs(para: &Paragraph, range: Range<usize>) -> Vec<(Range<usize>, u32)> {
    if range.is_empty() {
        return vec![(
            range.clone(),
            para.char_shape_id_at(range.start).unwrap_or(0),
        )];
    }
    para.char_shape_runs(range.start, range.end)
        .into_iter()
        .map(|r| (r.start_offset..r.end_offset, r.char_shape_id))
        .collect()
}

fn normalized_character(props: &mut Props) {
    if let Some(underline) = props.get("underlineType").and_then(Value::as_str) {
        props.insert("underline".into(), json!(underline != "None"));
    } else if let Some(active) = props.get("underline").and_then(Value::as_bool) {
        props.insert(
            "underlineType".into(),
            json!(if active { "Bottom" } else { "None" }),
        );
    }
    for (a, b) in [
        ("superscript", "subscript"),
        ("subscript", "superscript"),
        ("emboss", "engrave"),
        ("engrave", "emboss"),
    ] {
        if props.get(a) == Some(&Value::Bool(true)) {
            props.insert(b.into(), Value::Bool(false));
        }
    }
}

/// Apply only to text just inserted at the body caret. The caller owns
/// the document checkpoint, including newly registered fonts and shapes.
pub(in crate::native_host) fn format_insertion(
    core: &mut DocumentCore,
    position: &NativeTextPosition,
    text: &str,
    patch: &Props,
) -> Result<(), NativeHostError> {
    let start = position.scalar_offset as usize;
    let end = start + text.chars().count();
    let para = core.native_text_paragraph(position)?;
    for (range, id) in runs(para, start..end) {
        let base = read(core, position.section as usize, id, Shape::Character)?;
        if let Some(change) = prepare(&base, patch) {
            let props = with_font_ids(core, change)?;
            apply_run(core, position, range, &props)?;
        }
    }
    Ok(())
}

impl NativeEditor {
    pub(super) fn reserve_character(&mut self, mut patch: Props) {
        normalized_character(&mut patch);
        if !patch.contains_key("fillType")
            && patch
                .keys()
                .any(|k| matches!(k.as_str(), "fillColor" | "patternColor" | "patternType"))
        {
            patch.insert("fillType".into(), json!("solid"));
        }
        if !patch.is_empty() {
            overlay(
                self.pending_character.get_or_insert_with(Props::new),
                &patch,
            );
        }
    }

    pub fn text_shape(
        &self,
        revision: u64,
        selection: &NativeTextSelection,
        cell_block: bool,
    ) -> Result<(NativeTextShape, bool), NativeHostError> {
        self.text_shape_for_cells(revision, selection, cell_block, &[])
    }

    pub fn text_shape_for_cells(
        &self,
        revision: u64,
        selection: &NativeTextSelection,
        cell_block: bool,
        cells: &[u32],
    ) -> Result<(NativeTextShape, bool), NativeHostError> {
        self.check_edit_ready(revision)?;
        if !cell_block && selection != self.selection() {
            return Err(invalid("stale text selection"));
        }
        let core = self.session().document();
        let (spans, editable) = spans(core, selection, cell_block, cells)?;
        let caret = !cell_block && selection.anchor == selection.focus;
        let (mut para_seen, mut char_seen) = (BTreeSet::new(), BTreeSet::new());
        let (mut paragraphs, mut characters) = (None, None);
        for span in spans {
            let para = core.native_text_paragraph(&span.position)?;
            let section = span.position.section as usize;
            if para_seen.insert(para.para_shape_id) {
                include(
                    &mut paragraphs,
                    read(core, section, para.para_shape_id.into(), Shape::Paragraph)?,
                );
            }
            let ids = if span.range.is_empty() {
                let offset = if caret {
                    span.range.start.saturating_sub(1)
                } else {
                    span.range.start
                };
                vec![para.char_shape_id_at(offset).unwrap_or(0)]
            } else {
                para.char_shape_ids_in_range(span.range.start, span.range.end)
            };
            for id in ids {
                if char_seen.insert(id) {
                    include(&mut characters, read(core, section, id, Shape::Character)?);
                }
            }
        }
        let take = |v: Option<Value>| match v {
            Some(Value::Object(mut p)) => {
                p.remove("borderFillId");
                p
            }
            _ => Props::new(),
        };
        let mut character = take(characters);
        if let Some(patch) = self.pending_character.as_ref().filter(|_| caret) {
            overlay(&mut character, patch);
        }
        Ok((
            NativeTextShape {
                paragraph: take(paragraphs),
                character,
            },
            editable,
        ))
    }

    pub(super) fn format_text_shape(
        &mut self,
        revision: u64,
        selection: NativeTextSelection,
        cell_block: bool,
        paragraph: Props,
        character: Props,
        cells: &[u32],
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let shape = NativeTextShape {
            paragraph,
            character,
        };
        self.format_text_shape_with_list(revision, selection, cell_block, shape, None, cells)
    }

    /// 그 자리의 글자·문단 모양을 다른 글에 그대로 입힐 수 있는 꼴로 읽는다. 번호나
    /// 글머리표 문단이면 그 모양의 번호도 준다.
    pub(in crate::native_host) fn copied_text_shape(
        &self,
        position: &NativeTextPosition,
    ) -> Result<(NativeTextShape, Option<u16>), NativeHostError> {
        let core = self.session().document();
        core.validate_native_text_position(position)?;
        let para = core.native_text_paragraph(position)?;
        let section = position.section as usize;
        let at = (position.scalar_offset as usize).saturating_sub(1);
        let id = para.char_shape_id_at(at).unwrap_or(0);
        let mut character = read(core, section, id, Shape::Character)?;
        let mut paragraph = read(core, section, para.para_shape_id.into(), Shape::Paragraph)?;
        let list = paragraph
            .get("numberingId")
            .and_then(Value::as_u64)
            .and_then(|id| u16::try_from(id).ok());
        keep_settable(&mut character, Shape::Character);
        keep_settable(&mut paragraph, Shape::Paragraph);
        Ok((
            NativeTextShape {
                paragraph,
                character,
            },
            list,
        ))
    }

    /// `list`는 이미 있는 번호나 글머리표 모양의 번호다. 없으면 기본 모양을 쓴다.
    pub(in crate::native_host) fn format_text_shape_with_list(
        &mut self,
        revision: u64,
        selection: NativeTextSelection,
        cell_block: bool,
        shape: NativeTextShape,
        list: Option<u16>,
        cells: &[u32],
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let NativeTextShape {
            mut paragraph,
            mut character,
        } = shape;
        self.check_edit_ready(revision)?;
        if !cell_block && selection != *self.selection() {
            return Err(invalid("stale text selection"));
        }
        validate(&mut paragraph, Shape::Paragraph)?;
        validate(&mut character, Shape::Character)?;
        if paragraph.is_empty() && character.is_empty() {
            return Err(invalid("no text shape properties"));
        }
        normalized_character(&mut character);
        let core = self.session().document();
        let (spans, editable) = spans(core, &selection, cell_block, cells)?;
        if !editable {
            return Err(NativeHostError::Unsupported(
                "the selected text is protected".into(),
            ));
        }
        // A heading type alone has no visible list marker without a 1-based DocInfo
        // definition. Resolve its ID before comparing patches and create it only upon commit.
        let heading = paragraph.get("headType").and_then(Value::as_str);
        let numbering = match heading {
            Some("None") => Some(0),
            Some(_) if list.is_some() => list,
            Some("Number") => Some(1),
            Some("Bullet") => Some(
                core.default_bullet_id('●')
                    .ok_or_else(|| invalid("too many bullet definitions"))?,
            ),
            _ => None,
        };
        let default_bullet = heading == Some("Bullet") && list.is_none();
        let default_number = heading == Some("Number") && list.is_none();
        if let Some(id) = numbering {
            paragraph.insert("numberingId".into(), json!(id));
        }
        let caret = !cell_block && selection.anchor == selection.focus;
        // Reserve after the paragraph transaction succeeds, including on a
        // blank line. Changing an insertion point must not rewrite the file.
        let pending = if caret && selection.focus.cell_path.is_empty() {
            std::mem::take(&mut character)
        } else {
            Props::new()
        };
        if caret
            && !character.is_empty()
            && !(core.native_text_paragraph(&selection.focus)?.text).is_empty()
        {
            return Err(invalid("select the text to format first"));
        }
        let mut edits = Vec::new();
        for span in spans {
            let para = core.native_text_paragraph(&span.position)?;
            let section = span.position.section as usize;
            let p = if paragraph.is_empty() {
                None
            } else {
                prepare(
                    &read(core, section, para.para_shape_id.into(), Shape::Paragraph)?,
                    &paragraph,
                )
            };
            let mut chars = Vec::new();
            if !character.is_empty() && (!span.range.is_empty() || para.text.is_empty()) {
                for (range, id) in runs(para, span.range) {
                    if let Some(props) =
                        prepare(&read(core, section, id, Shape::Character)?, &character)
                    {
                        chars.push((range, props));
                    }
                }
            }
            if p.is_some() || !chars.is_empty() {
                edits.push((span.position, p, chars));
            }
        }
        if edits.is_empty() {
            self.reserve_character(pending);
            return Ok(self.outcome(false, false));
        }
        let retained = self.selection().clone();
        let result = self.edit_explicit_ranges_transaction(revision, move |core| {
            with_batch(core, |core| {
                if default_bullet {
                    core.ensure_default_bullet_native('●')
                        .ok_or_else(|| invalid("too many bullet definitions"))?;
                } else if default_number {
                    core.ensure_default_numbering_native();
                }
                for (position, p, chars) in edits {
                    let (sec, index) = (position.section as usize, position.paragraph as usize);
                    if let Some(p) = p {
                        if position.cell_path.is_empty() {
                            core.apply_para_format_native(sec, index, &p)?;
                        } else {
                            core.apply_para_format_in_cell_by_path(
                                sec,
                                index,
                                &legacy_cell_path(&position.cell_path),
                                &p,
                            )?;
                        }
                    }
                    for (range, props) in chars {
                        let props = with_font_ids(core, props)?;
                        apply_run(core, &position, range, &props)?;
                    }
                }
                Ok(())
            })?;
            Ok(retained)
        })?;
        self.reserve_character(pending);
        Ok(result)
    }
}

/// 언어마다 이름으로 고른 글꼴을 문서에 등록하고 코어가 받는 번호로 바꾼다.
pub(crate) fn with_font_ids(
    core: &mut DocumentCore,
    props: String,
) -> Result<String, NativeHostError> {
    let mut patch: Props =
        serde_json::from_str(&props).map_err(|_| invalid("invalid character shape"))?;
    let Some(Value::Array(names)) = patch.remove("fontFamilies") else {
        return Ok(props);
    };
    let mut ids = [None; 7];
    for (slot, name) in names.iter().enumerate().take(7) {
        // 글꼴 목록에 없는 번호를 쓰던 언어는 그대로 둔다.
        let Some(name) = name.as_str() else {
            continue;
        };
        let registered = core
            .find_or_register_font_ids(name.trim())
            .ok_or_else(|| invalid("the font could not be registered"))?;
        ids[slot] = Some(registered[slot]);
    }
    core.document.doc_info.raw_stream_dirty = true;
    patch.insert("fontSlotIds".into(), json!(ids));
    Ok(Value::Object(patch).to_string())
}

fn apply_run(
    core: &mut DocumentCore,
    position: &NativeTextPosition,
    range: Range<usize>,
    props: &str,
) -> Result<(), NativeHostError> {
    let (section, index) = (position.section as usize, position.paragraph as usize);
    let path = legacy_cell_path(&position.cell_path);
    if range.is_empty() {
        let para = core.native_text_paragraph(position)?;
        if !para.text.is_empty() {
            return Ok(());
        }
        let base = para.char_shape_id_at(0).unwrap_or(0);
        let mut mods = crate::document_core::parse_char_shape_mods(props);
        if crate::document_core::json_has_border_keys(props) {
            mods.border_fill_id = Some(core.create_border_fill_from_json(props));
        }
        let id = core.document.find_or_create_char_shape(base, &mods);
        let para = if path.is_empty() {
            &mut core.document.sections[section].paragraphs[index]
        } else {
            core.get_cell_paragraph_mut_by_path(section, index, &path)?
        };
        if let Some(reference) = para.char_shapes.iter_mut().find(|r| r.start_pos == 0) {
            reference.char_shape_id = id;
        } else {
            para.char_shapes.insert(
                0,
                CharShapeRef {
                    start_pos: 0,
                    char_shape_id: id,
                },
            );
        }
        // Route through the regular setter as well, for reflow, event delivery and
        // the body/cell raw-stream invalidations that a direct shape ID lacks.
    }
    if path.is_empty() {
        core.apply_char_format_native(section, index, range.start, range.end, props)?;
    } else {
        core.apply_char_format_in_cell_by_path(
            section,
            index,
            &path,
            range.start,
            range.end,
            props,
        )?;
    }
    Ok(())
}
