//! Conservative geometry used to skip text work during partial Canvas replay.

use super::render_tree::BoundingBox;
use super::TextStyle;

/// Partial replay may use layout bounds only after adding an ink envelope.
///
/// Two line extents cover fixed line-height text whose glyph em is taller than
/// the layout box, ordinary font overhang, and decorations whose size is
/// derived from the font size. Effects with an independent ink extent opt out
/// of culling entirely at the call site.
const PARTIAL_TEXT_REPLAY_PAD_LINES: f64 = 2.0;

pub(crate) fn expanded_plain_text_replay_bounds(bbox: BoundingBox, font_size: f64) -> BoundingBox {
    let font_size = if font_size > 0.0 { font_size } else { 12.0 };
    let pad = bbox.height.max(font_size).max(1.0) * PARTIAL_TEXT_REPLAY_PAD_LINES;
    BoundingBox::new(
        bbox.x - pad,
        bbox.y - pad,
        bbox.width + pad * 2.0,
        bbox.height + pad * 2.0,
    )
}

pub(crate) fn expanded_text_replay_bounds(
    bbox: BoundingBox,
    style: &TextStyle,
    rotation: f64,
    is_vertical: bool,
    has_char_overlap: bool,
) -> Option<BoundingBox> {
    let has_independent_ink_extent = rotation.abs() > f64::EPSILON
        || is_vertical
        || has_char_overlap
        || style.italic
        || style.outline_type > 0
        || style.shadow_type > 0
        || style.emboss
        || style.engrave;
    if has_independent_ink_extent {
        return None;
    }

    Some(expanded_plain_text_replay_bounds(bbox, style.font_size))
}

/// 두 사각형은 같은 페이지 좌표계에 있어야 한다. 경계의 앤티앨리어싱을
/// 위해 장치 한 픽셀 이내의 간격은 기존 클립 경로에 맡긴다.
pub(crate) fn outside_patch(rect: BoundingBox, patch: BoundingBox, scale: f64) -> bool {
    let valid = |r: BoundingBox| {
        r.x.is_finite()
            && r.y.is_finite()
            && r.width > 0.0
            && r.height > 0.0
            && (r.x + r.width).is_finite()
            && (r.y + r.height).is_finite()
    };
    if !valid(rect) || !valid(patch) || !scale.is_finite() || scale <= 0.0 {
        return false;
    }
    let margin = scale.recip();
    rect.x + rect.width + margin < patch.x
        || patch.x + patch.width + margin < rect.x
        || rect.y + rect.height + margin < patch.y
        || patch.y + patch.height + margin < rect.y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_text_replay_uses_font_extent_when_line_box_is_smaller() {
        let style = TextStyle {
            font_size: 24.0,
            ..TextStyle::default()
        };
        let bounds = expanded_text_replay_bounds(
            BoundingBox::new(100.0, 200.0, 80.0, 8.0),
            &style,
            0.0,
            false,
            false,
        )
        .expect("plain text should have a finite conservative replay envelope");

        assert_eq!(bounds.x, 52.0);
        assert_eq!(bounds.y, 152.0);
        assert_eq!(bounds.width, 176.0);
        assert_eq!(bounds.height, 104.0);
    }

    #[test]
    fn partial_text_replay_never_culls_independent_ink_effects() {
        let bbox = BoundingBox::new(100.0, 200.0, 80.0, 16.0);
        for style in [
            TextStyle {
                italic: true,
                ..TextStyle::default()
            },
            TextStyle {
                outline_type: 1,
                ..TextStyle::default()
            },
            TextStyle {
                shadow_type: 1,
                shadow_offset_x: 80.0,
                shadow_offset_y: 40.0,
                ..TextStyle::default()
            },
            TextStyle {
                emboss: true,
                ..TextStyle::default()
            },
            TextStyle {
                engrave: true,
                ..TextStyle::default()
            },
        ] {
            assert!(expanded_text_replay_bounds(bbox, &style, 0.0, false, false).is_none());
        }
        assert!(
            expanded_text_replay_bounds(bbox, &TextStyle::default(), 30.0, false, false).is_none()
        );
        assert!(
            expanded_text_replay_bounds(bbox, &TextStyle::default(), 0.0, true, false).is_none()
        );
        assert!(
            expanded_text_replay_bounds(bbox, &TextStyle::default(), 0.0, false, true).is_none()
        );
    }

    #[test]
    fn partial_clip_preserves_touching_invalid_and_subpixel_cases() {
        let patch = BoundingBox::new(30.0, 30.0, 20.0, 20.0);
        for (x, y) in [(0.0, 30.0), (60.0, 30.0), (30.0, 0.0), (30.0, 60.0)] {
            assert!(outside_patch(
                BoundingBox::new(x, y, 10.0, 10.0),
                patch,
                1.0
            ));
        }
        for x in [20.0, 30.0, 49.0, 50.0, 50.5, 51.0, f64::NAN] {
            assert!(!outside_patch(
                BoundingBox::new(x, 35.0, 10.0, 5.0),
                patch,
                1.0
            ));
        }
        let rect = BoundingBox::new(51.0, 35.0, 10.0, 5.0);
        assert!(outside_patch(rect, patch, 2.0));
        for scale in [0.0, -1.0, 0.01, f64::NAN, f64::INFINITY] {
            assert!(!outside_patch(rect, patch, scale));
        }
        assert!(!outside_patch(BoundingBox::default(), patch, 1.0));
        assert!(!outside_patch(
            rect,
            BoundingBox::new(0.0, 0.0, -1.0, 1.0),
            1.0
        ));
    }
}
