//! Proof of a non-painting Type3 font for editable import, ISO 32000-1 §9.6.5.
//! A font name, missing program, or empty FontBBox is never such a proof.
use crate::{
    content::Operator,
    document::PdfDocument,
    error::Result,
    object::{Object, ObjectRef},
};

/// Font-wide proof and the precise `/Differences` character codes whose
/// individual CharProc has no possible ink. A name or FontBBox is not evidence.
pub(super) fn proven_empty(
    dict: &Object,
    doc: &PdfDocument,
    differences: &std::collections::HashMap<u8, String>,
) -> Result<(bool, [bool; 256])> {
    let mut codes = [false; 256];
    let Some(budget) = doc.import_budget() else {
        return Ok((false, codes));
    };
    let Some(value) = dict.as_dict().and_then(|d| d.get("CharProcs")) else {
        return Ok((false, codes));
    };
    let value = resolve(doc, value, budget)?;
    let Some(procedures) = value.as_dict().filter(|p| !p.is_empty()) else {
        return Ok((false, codes));
    };
    budget.charge_font_entries(procedures.len())?;
    let mut all_empty = true;
    for (name, value) in procedures {
        budget.check()?;
        let object = resolve(doc, value, budget)?;
        let empty = if matches!(&*object, Object::Stream { .. }) {
            let bytes = doc.decode_stream_with_encryption(
                &object,
                value.as_reference().unwrap_or(ObjectRef::new(0, 0)),
            )?;
            non_painting_program(&bytes, budget)?
        } else {
            false
        };
        all_empty &= empty;
        if empty {
            for (code, glyph) in differences {
                if glyph == name {
                    codes[usize::from(*code)] = true;
                }
            }
        }
    }
    Ok((all_empty, codes))
}

// Geometry is conservative: it proves only collinear paths under a single
// affine transform or an empty clipping region. A stroke can paint even when
// its path has zero area; unknown operators/curves retain the original paint.
#[derive(Default)]
struct PathProof {
    first: Option<(f64, f64)>,
    direction: Option<(f64, f64)>,
    noncollinear: bool,
}
impl PathProof {
    fn point(&mut self, x: f64, y: f64) {
        if !x.is_finite() || !y.is_finite() {
            self.noncollinear = true;
            return;
        }
        let Some((fx, fy)) = self.first else {
            self.first = Some((x, y));
            return;
        };
        let delta = (x - fx, y - fy);
        if delta == (0.0, 0.0) {
            return;
        }
        if let Some((dx, dy)) = self.direction {
            self.noncollinear |= dx * delta.1 != dy * delta.0;
        } else {
            self.direction = Some(delta);
        }
    }
}
fn non_painting_program(
    bytes: &[u8],
    budget: &std::sync::Arc<crate::import_limits::ImportBudget>,
) -> Result<bool> {
    use crate::content::Matrix;
    let mut metrics = false;
    let mut safe = true;
    let mut path = PathProof::default();
    let mut zero_clip = false;
    let mut clipping = false;
    let mut matrix = Matrix::identity();
    let mut stack = Vec::new();
    crate::content::parser::execute_content_with_budget(bytes, budget, |op| {
        if !safe {
            return Ok(());
        }
        match op {
            Operator::Other { name, operands }
                if !metrics
                    && ((name == "d0" && operands.len() == 2)
                        || (name == "d1" && operands.len() == 6))
                    && operands.iter().all(|v| {
                        v.as_integer().is_some() || v.as_real().is_some_and(|v| v.is_finite())
                    }) =>
            {
                metrics = true;
            },
            _ if !metrics => {
                safe = false;
            },
            Operator::SaveState => {
                if stack.len() >= budget.limits.reference_depth {
                    safe = false;
                } else {
                    budget.charge_entries(1)?;
                    stack
                        .try_reserve(1)
                        .map_err(|_| budget.reject("Type3 graphics state"))?;
                    stack.push((matrix, zero_clip));
                }
            },
            Operator::RestoreState => {
                if let Some((saved, clip)) = stack.pop() {
                    if path.first.is_some() && matrix != saved {
                        safe = false;
                    }
                    matrix = saved;
                    zero_clip = clip;
                } else {
                    safe = false;
                }
            },
            Operator::Cm { a, b, c, d, e, f } => {
                // Changing CTM mid-path could mix independent line orientations.
                if path.first.is_some() {
                    safe = false;
                } else {
                    matrix = Matrix { a, b, c, d, e, f }.multiply(&matrix);
                    safe &= [matrix.a, matrix.b, matrix.c, matrix.d, matrix.e, matrix.f]
                        .iter()
                        .all(|v| v.is_finite());
                }
            },
            Operator::MoveTo { x, y } | Operator::LineTo { x, y } => {
                path.point(f64::from(x), f64::from(y))
            },
            Operator::Rectangle {
                x,
                y,
                width,
                height,
            } => {
                let (x, y, w, h) =
                    (f64::from(x), f64::from(y), f64::from(width), f64::from(height));
                for (x, y) in [(x, y), (x + w, y), (x + w, y + h), (x, y + h)] {
                    path.point(x, y);
                }
            },
            Operator::ClosePath => {},
            Operator::ClipNonZero | Operator::ClipEvenOdd => {
                clipping = true;
            },
            Operator::Fill | Operator::FillEvenOdd | Operator::EndPath => {
                let singular = f64::from(matrix.a) * f64::from(matrix.d)
                    == f64::from(matrix.b) * f64::from(matrix.c);
                let zero_area = !path.noncollinear || singular;
                if !matches!(op, Operator::EndPath) && !zero_clip && !zero_area {
                    safe = false;
                }
                if clipping {
                    zero_clip |= zero_area;
                    clipping = false;
                }
                path = PathProof::default();
            },
            _ => {
                safe = false;
            },
        }
        Ok(())
    })?;
    Ok(metrics && safe && stack.is_empty() && !clipping)
}

/// Map exact proven character codes through the same decoder as extraction.
/// If a visible code can yield that Unicode character (including a multi-char
/// decode), preserve the paint because the flattened span is ambiguous.
pub(super) fn unambiguous_unicode(
    font: &super::FontInfo,
    codes: &[bool; 256],
    budget: &crate::import_limits::ImportBudget,
) -> Result<Vec<char>> {
    use super::unicode_decode::{decode_text_to_unicode, DecodePolicy};
    if !codes.iter().any(|v| *v) {
        return Ok(Vec::new());
    }
    budget.charge_font_entries(256)?;
    let mut mappings = Vec::new();
    mappings
        .try_reserve_exact(256)
        .map_err(|_| budget.reject("Type3 code mapping"))?;
    for byte in 0..=255u8 {
        budget.check()?;
        mappings.push(decode_text_to_unicode(
            &[byte],
            Some(font),
            DecodePolicy {
                preserve_unmapped: true,
                decompose_ligatures: false,
                question_mark_for_invalid: true,
            },
        ));
    }
    let mut result = Vec::new();
    result
        .try_reserve_exact(256)
        .map_err(|_| budget.reject("Type3 Unicode mapping"))?;
    for (code, text) in mappings.iter().enumerate() {
        let mut chars = text.chars();
        let Some(ch) = chars.next() else { continue };
        if codes[code]
            && chars.next().is_none()
            && ch != '\u{fffd}'
            && ch != '?'
            && !mappings
                .iter()
                .enumerate()
                .any(|(other, decoded)| !codes[other] && decoded.contains(ch))
        {
            result.push(ch);
        }
    }
    result.sort_unstable();
    result.dedup();
    Ok(result)
}

fn resolve<'a>(
    doc: &PdfDocument,
    value: &'a Object,
    budget: &crate::import_limits::ImportBudget,
) -> Result<std::borrow::Cow<'a, Object>> {
    let mut value = std::borrow::Cow::Borrowed(value);
    let mut depth = 0;
    while let Some(reference) = value.as_reference() {
        budget.check()?;
        if depth >= budget.limits.reference_depth {
            return Err(budget.reject("Type3 CharProcs reference depth"));
        }
        value = std::borrow::Cow::Owned(doc.load_object(reference)?);
        depth += 1;
    }
    Ok(value)
}
