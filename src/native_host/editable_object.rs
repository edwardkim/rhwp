//! Properties of equations and simple drawing controls in body paragraphs.
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::commands::{
    normalize_equation_script, validate_equation_font_size, NativeSimpleShape,
    MAX_EQUATION_SCRIPT_BYTES, MAX_SHAPE_SIZE, MIN_SHAPE_SIZE,
};
use super::editor::{NativeEditOutcome, NativeEditor};
use super::picture_object::{picture_address, NativeObjectPlacement, NativePictureObjectAddress};
use super::{NativeDocumentSession, NativeHostError};
use crate::document_core::native_interaction::NativeInteractionBounds;
use crate::model::control::Control;
use crate::model::shape::{CommonObjAttr, ShapeObject, SizeCriterion};
use crate::renderer::render_tree::{
    BoundingBox, ObjectControlRef, RenderNode, RenderNodeType, ShapeTransform,
};
use crate::DocumentCore;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeObjectAddress {
    pub section: u32,
    pub paragraph: u32,
    pub control: u32,
}

impl NativeObjectAddress {
    pub(super) fn resolve(self, core: &DocumentCore) -> Option<&Control> {
        core.document()
            .sections
            .get(self.section as usize)?
            .paragraphs
            .get(self.paragraph as usize)?
            .controls
            .get(self.control as usize)
    }

    pub(super) fn indices(self) -> (usize, usize, usize) {
        (
            self.section as usize,
            self.paragraph as usize,
            self.control as usize,
        )
    }

    fn from_indices(
        section: Option<usize>,
        paragraph: Option<usize>,
        control: Option<usize>,
    ) -> Option<Self> {
        Some(Self {
            section: section?.try_into().ok()?,
            paragraph: paragraph?.try_into().ok()?,
            control: control?.try_into().ok()?,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct NativeEditableObject {
    address: NativeObjectAddress,
    bounds: NativeInteractionBounds,
    editable: bool,
    #[serde(flatten)]
    properties: ObjectProperties,
}

impl NativeEditableObject {
    pub(super) fn retained_bytes(&self) -> usize {
        match &self.properties {
            ObjectProperties::Equation {
                script: Some(script),
                ..
            } => script.capacity(),
            _ => 0,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "kind",
    content = "properties",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum ObjectProperties {
    Shape {
        shape_type: NativeSimpleShape,
        placement: NativeObjectPlacement,
        width: u32,
        height: u32,
    },
    Equation {
        script: Option<String>,
        font_size: u32,
        width: u32,
        height: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeShapeSizePatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    placement: Option<NativeObjectPlacement>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeEquationPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) script: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) font_size: Option<u32>,
}

fn simple_shape(shape: &ShapeObject) -> Option<NativeSimpleShape> {
    match shape {
        ShapeObject::Rectangle(_) => Some(NativeSimpleShape::Rectangle),
        ShapeObject::Ellipse(_) => Some(NativeSimpleShape::Ellipse),
        ShapeObject::Line(_) => Some(NativeSimpleShape::Line),
        _ => None,
    }
}

fn can_change_size(common: &CommonObjAttr) -> bool {
    !common.locked
        && !common.size_protect
        && common.width_criterion == SizeCriterion::Absolute
        && common.height_criterion == SizeCriterion::Absolute
}

#[derive(Default, Debug)]
pub struct NativePageObjectHit {
    pub object: Option<NativeEditableObject>,
    pub picture_address: Option<NativePictureObjectAddress>,
    /// The topmost body object of any kind, including a group or a chart.
    pub address: Option<NativeObjectAddress>,
}

impl NativePageObjectHit {
    fn picture(address: Option<NativePictureObjectAddress>) -> Self {
        // A control number in a cell is local to that cell's paragraph.
        // Treating it as a body control can select a different object.
        let body_address = address
            .as_ref()
            .filter(|a| a.cell_path.is_empty())
            .map(|a| NativeObjectAddress {
                section: a.section,
                paragraph: a.paragraph,
                control: a.control,
            });
        Self {
            object: None,
            picture_address: address,
            address: body_address,
        }
    }

    fn other(address: Option<NativeObjectAddress>) -> Self {
        Self {
            address,
            ..Self::default()
        }
    }
}

impl NativeDocumentSession {
    pub(super) fn editable_object_at(
        &self,
        revision: u64,
        page: u32,
        x: f64,
        y: f64,
        editor_active: bool,
    ) -> Result<NativePageObjectHit, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        if page >= core.page_count() || !x.is_finite() || !y.is_finite() {
            return Err(NativeHostError::InvalidArgument(
                "invalid object page or hit coordinates".into(),
            ));
        }
        let mut hit = core.with_page_tree_cached(page, |tree| {
            Ok(top_object(core, &tree.root, x, y).unwrap_or_default())
        })?;
        // Hosts entering editing from a viewer need a supported scalar caret.
        // Existing editors retain their valid selection, including in another section.
        if !editor_active {
            if let Some(object) = hit.object.as_mut().filter(|object| object.editable) {
                object.editable = self
                    .page_setup(revision, None, Some(object.address.section))?
                    .start_position
                    .is_some();
            }
        }
        Ok(hit)
    }
}

// An empty hit represents an occluding group, table or unsupported object.
// A miss continues the search through lower paint layers.
fn top_object(
    core: &DocumentCore,
    node: &RenderNode,
    x: f64,
    y: f64,
) -> Option<NativePageObjectHit> {
    use RenderNodeType as N;
    if !node.visible || node.node_type.is_page_area() {
        return None;
    }
    let bbox = node.bbox;
    let inside = bbox.contains(&BoundingBox::new(x, y, 0., 0.));
    macro_rules! shape_address {
        ($shape:expr) => {{
            let s = $shape;
            if s.cell_index.is_some()
                || s.cell_para_index.is_some()
                || s.outer_table_control_index.is_some()
            {
                None
            } else {
                NativeObjectAddress::from_indices(s.section_index, s.para_index, s.control_index)
            }
        }};
    }
    let (address, transform, shape_type) = match &node.node_type {
        N::Rectangle(s) if !s.picture_border && s.control_index.is_some() => (
            shape_address!(s),
            s.transform,
            Some(NativeSimpleShape::Rectangle),
        ),
        N::Ellipse(s) if s.control_index.is_some() => (
            shape_address!(s),
            s.transform,
            Some(NativeSimpleShape::Ellipse),
        ),
        N::Line(s) if s.control_index.is_some() => (
            shape_address!(s),
            s.transform,
            Some(NativeSimpleShape::Line),
        ),
        N::Equation(e) => {
            let address = if e.note_ref.is_none()
                && e.cell_index.is_none()
                && e.cell_para_index.is_none()
            {
                NativeObjectAddress::from_indices(e.section_index, e.para_index, e.control_index)
            } else {
                None
            };
            (address, ShapeTransform::default(), None)
        }
        N::Image(image) => {
            hit_bounds(node, image.transform, x, y)?;
            return Some(NativePageObjectHit::picture(picture_address(node)));
        }
        N::Placeholder(placeholder) => {
            return inside.then(|| match picture_address(node) {
                Some(address) => NativePageObjectHit::picture(Some(address)),
                None => NativePageObjectHit::other(control_address(
                    placeholder.control_ref.as_ref(),
                    placeholder.cell_context.is_none(),
                )),
            })
        }
        N::Group(g) if g.control_index.is_some() || g.paint_transform.is_some() => {
            let address = if g.cell_context.is_none() {
                NativeObjectAddress::from_indices(g.section_index, g.para_index, g.control_index)
            } else {
                None
            };
            return inside.then(|| NativePageObjectHit::other(address));
        }
        N::RawSvg(svg) => {
            return inside.then(|| {
                NativePageObjectHit::other(control_address(
                    svg.control_ref.as_ref(),
                    svg.cell_context.is_none(),
                ))
            })
        }
        N::Table(_) | N::FootnoteArea | N::TextBox | N::FormObject(_) => {
            return inside.then(NativePageObjectHit::default)
        }
        N::Path(s) if s.control_index.is_some() => {
            return inside.then(|| NativePageObjectHit::other(shape_address!(s)))
        }
        _ => {
            return crate::renderer::paint_order::children(node)
                .rev()
                .find_map(|child| top_object(core, child, x, y))
        }
    };
    let bounds = hit_bounds(node, transform, x, y)?;
    let object = address.and_then(|address| {
        let (common, properties, representable) = match (address.resolve(core)?, shape_type) {
            (Control::Shape(s), Some(kind)) if simple_shape(s) == Some(kind) => {
                let c = s.common();
                (
                    c,
                    ObjectProperties::Shape {
                        shape_type: kind,
                        placement: c.into(),
                        width: c.width,
                        height: c.height,
                    },
                    true,
                )
            }
            (Control::Equation(eq), None) => {
                let c = &eq.common;
                let fits = eq.script.len() <= MAX_EQUATION_SCRIPT_BYTES;
                (
                    c,
                    ObjectProperties::Equation {
                        width: c.width,
                        height: c.height,
                        script: fits.then(|| eq.script.clone()),
                        font_size: eq.font_size,
                    },
                    fits,
                )
            }
            _ => return None,
        };
        Some(NativeEditableObject {
            address,
            bounds,
            editable: representable && can_change_size(common),
            properties,
        })
    });
    Some(NativePageObjectHit {
        object,
        picture_address: None,
        address,
    })
}

fn control_address(
    reference: Option<&ObjectControlRef>,
    body: bool,
) -> Option<NativeObjectAddress> {
    let reference = reference.filter(|_| body)?;
    NativeObjectAddress::from_indices(
        Some(reference.section_index),
        Some(reference.para_index),
        Some(reference.control_index),
    )
}

fn hit_bounds(
    node: &RenderNode,
    transform: ShapeTransform,
    x: f64,
    y: f64,
) -> Option<NativeInteractionBounds> {
    let b = match &node.node_type {
        RenderNodeType::Image(_) => transform.effective_image_bbox(&node.bbox),
        _ => node.bbox,
    };
    let [a, b1, c, d, e, f] = transform.matrix_about(b);
    let det = a * d - b1 * c;
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    let (lx, ly) = (
        (d * (x - e) - c * (y - f)) / det,
        (a * (y - f) - b1 * (x - e)) / det,
    );
    let hit = match &node.node_type {
        RenderNodeType::Line(s) => {
            let (dx, dy) = (s.x2 - s.x1, s.y2 - s.y1);
            let len2 = dx * dx + dy * dy;
            let t = if len2 == 0. {
                0.
            } else {
                (((lx - s.x1) * dx + (ly - s.y1) * dy) / len2).clamp(0., 1.)
            };
            (lx - s.x1 - t * dx).hypot(ly - s.y1 - t * dy) <= 4.
        }
        RenderNodeType::Ellipse(_) if b.width > 0. && b.height > 0. => {
            ((lx - b.x) * 2. / b.width - 1.).hypot((ly - b.y) * 2. / b.height - 1.) <= 1.
        }
        _ => b.width > 0. && b.height > 0. && b.contains(&BoundingBox::new(lx, ly, 0., 0.)),
    };
    if !hit {
        return None;
    }
    let corners = [
        (b.x, b.y),
        (b.x + b.width, b.y),
        (b.x, b.y + b.height),
        (b.x + b.width, b.y + b.height),
    ]
    .map(|(x, y)| (a * x + c * y + e, b1 * x + d * y + f));
    let (mut left, mut top) = corners[0];
    let (mut right, mut bottom) = corners[0];
    for (x, y) in corners {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        left = left.min(x);
        right = right.max(x);
        top = top.min(y);
        bottom = bottom.max(y);
    }
    Some(NativeInteractionBounds {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

impl NativeEditor {
    pub(super) fn update_shape_object(
        &mut self,
        revision: u64,
        address: NativeObjectAddress,
        properties: NativeShapeSizePatch,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let Some(Control::Shape(shape)) = address.resolve(self.session().document()) else {
            return Err(NativeHostError::InvalidArgument(
                "shape address does not identify a body shape".into(),
            ));
        };
        let c = shape.common();
        if simple_shape(shape).is_none() || !can_change_size(c) {
            return Err(NativeHostError::Unsupported(
                "shape cannot be resized".into(),
            ));
        }
        if [properties.width, properties.height]
            .into_iter()
            .flatten()
            .any(|v| !(MIN_SHAPE_SIZE..=MAX_SHAPE_SIZE).contains(&v))
        {
            return Err(NativeHostError::InvalidArgument(
                "shape dimensions are outside the supported range".into(),
            ));
        }
        let mut fields = properties
            .placement
            .map(|p| p.changes(c))
            .transpose()?
            .unwrap_or_default();
        // The shape setter consumes raw u32 offsets, unlike the signed picture setter.
        for key in ["horzOffset", "vertOffset"] {
            if let Some(value) = fields.get_mut(key) {
                if let Some(offset) = value.as_i64() {
                    *value = (offset as u32).into();
                }
            }
        }
        if let Some(width) = properties.width.filter(|v| *v != c.width) {
            fields.insert("width".into(), width.into());
        }
        if let Some(height) = properties.height.filter(|v| *v != c.height) {
            fields.insert("height".into(), height.into());
        }
        if fields.is_empty() {
            return Ok(self.outcome(false, false));
        }
        let selection = self.selection().clone();
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.set_shape_properties_native(
                address.section as usize,
                address.paragraph as usize,
                address.control as usize,
                &serde_json::Value::Object(fields).to_string(),
            )?;
            Ok(selection)
        })
    }

    pub(super) fn update_equation_object(
        &mut self,
        revision: u64,
        address: NativeObjectAddress,
        mut properties: NativeEquationPatch,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let Some(Control::Equation(eq)) = address.resolve(self.session().document()) else {
            return Err(NativeHostError::InvalidArgument(
                "equation address does not identify a body equation".into(),
            ));
        };
        if !can_change_size(&eq.common) || eq.script.len() > MAX_EQUATION_SCRIPT_BYTES {
            return Err(NativeHostError::Unsupported(
                "equation properties cannot be changed".into(),
            ));
        }
        properties.script = properties
            .script
            .map(normalize_equation_script)
            .transpose()?;
        if let Some(size) = properties.font_size {
            validate_equation_font_size(size)?;
        }
        if properties.font_size.is_none_or(|v| v == eq.font_size)
            && properties.script.as_ref().is_none_or(|v| v == &eq.script)
        {
            return Ok(self.outcome(false, false));
        }
        let selection = self.selection().clone();
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.set_equation_properties_native(
                address.section as usize,
                address.paragraph as usize,
                address.control as usize,
                None,
                None,
                &json!(properties).to_string(),
            )?;
            Ok(selection)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{NativeObjectAddress, NativePageObjectHit, NativePictureObjectAddress};
    use crate::document_core::native_interaction::NativeCellPathEntry;

    #[test]
    fn picture_hit_only_exposes_a_body_address_for_a_body_picture() {
        let mut picture = NativePictureObjectAddress {
            section: 1,
            paragraph: 2,
            control: 3,
            cell_path: Vec::new(),
        };
        let body = NativePageObjectHit::picture(Some(picture.clone()));
        assert_eq!(
            body.address,
            Some(NativeObjectAddress {
                section: 1,
                paragraph: 2,
                control: 3
            })
        );
        assert_eq!(body.picture_address.as_ref(), Some(&picture));

        picture.cell_path.push(NativeCellPathEntry {
            control: 0,
            cell: 1,
            paragraph: 0,
        });
        let cell = NativePageObjectHit::picture(Some(picture.clone()));
        assert_eq!(cell.address, None);
        assert_eq!(cell.picture_address, Some(picture));
    }
}
