//! 관계형. 같은 입력의 커닝 측정값만 재사용하고, 패치와 접하는 사각 클립은 유지한다.
//! 합성 입력의 객체 동일성과 경계 조건을 검사하므로 인쇄본 좌표를 고정하지 않는다.

#[path = "../../src/renderer/kerning.rs"]
mod kerning;
#[path = "../../src/renderer/partial_replay.rs"]
mod partial_replay;

use kerning::{
    ExactFontSlot, ExactFontSourceRegistry, KerningMeasurementContext, KerningParagraphScalarStyle,
};
use partial_replay::outside_patch;
use render_tree::BoundingBox;
use rhwp::renderer::{render_tree, TextStyle};
use std::borrow::Cow;
use std::sync::Arc;

#[test]
fn borrowed_lookup_reuses_only_identical_measurements() {
    let context = KerningMeasurementContext::new(ExactFontSourceRegistry::default());
    let style = KerningParagraphScalarStyle {
        slot: ExactFontSlot::new(0, 0),
        requested: false,
        effective_font_size_px: 12.0,
        width_ratio: 1.0,
    };
    let query = |text: &str, start, s, boundary| {
        context.paragraph_measurement(text, Cow::Borrowed(&[start, 8.0]), &[s], &[true, boundary])
    };
    let original = query("가", 0.0, style, true);
    let again = context.paragraph_measurement("가", vec![0.0, 8.0].into(), &[style], &[true, true]);
    assert!(Arc::ptr_eq(&original, &again));
    assert!(!Arc::ptr_eq(&original, &query("나", 0.0, style, true)));
    assert!(!Arc::ptr_eq(&original, &query("가", -0.0, style, true)));
    assert!(!Arc::ptr_eq(&original, &query("가", 0.0, style, false)));
    for different in [
        KerningParagraphScalarStyle {
            requested: true,
            ..style
        },
        KerningParagraphScalarStyle {
            slot: ExactFontSlot::new(1, 0),
            ..style
        },
        KerningParagraphScalarStyle {
            width_ratio: 0.8,
            ..style
        },
        KerningParagraphScalarStyle {
            effective_font_size_px: 16.0,
            ..style
        },
    ] {
        assert!(!Arc::ptr_eq(&original, &query("가", 0.0, different, true)));
    }
}

#[test]
fn mixed_styles_and_nan_payloads_keep_their_identity() {
    let a = KerningParagraphScalarStyle {
        slot: ExactFontSlot::new(7, 0),
        requested: true,
        effective_font_size_px: 12.0,
        width_ratio: 0.9,
    };
    let b = KerningParagraphScalarStyle {
        slot: ExactFontSlot::new(7, 1),
        ..a
    };
    let context = KerningMeasurementContext::new(ExactFontSourceRegistry::default());
    let query = |styles: [KerningParagraphScalarStyle; 3], bits| {
        context.paragraph_measurement(
            "가A나",
            Cow::Borrowed(&[0.0, 7.0, f64::from_bits(bits), 22.0]),
            &styles,
            &[true, false, false, true],
        )
    };
    let nan = f64::NAN.to_bits();
    let mixed = query([a, b, a], nan);
    let uniform = query([a, a, a], nan);
    assert!(!Arc::ptr_eq(&mixed, &uniform));
    assert!(Arc::ptr_eq(&mixed, &query([a, b, a], nan)));
    assert!(Arc::ptr_eq(&uniform, &query([a, a, a], nan)));
    assert!(!Arc::ptr_eq(&mixed, &query([a, a, b], nan)));
    assert!(!Arc::ptr_eq(&mixed, &query([a, b, a], nan + 1)));
}

#[test]
fn borrowed_lookup_handles_full_blocks_and_tails() {
    let style = KerningParagraphScalarStyle {
        slot: ExactFontSlot::new(0, 0),
        requested: true,
        effective_font_size_px: 12.0,
        width_ratio: 1.0,
    };
    for n in [0, 1, 7, 8, 9, 15, 16, 30, 31, 32, 33, 4095, 4096] {
        let text = "가".repeat(n);
        let boundaries = vec![false; n + 1];
        for alternating in [false, true] {
            let mut positions = vec![0.0; n + 1];
            let mut styles = vec![style; n];
            if alternating {
                for item in styles.iter_mut().skip(1).step_by(2) {
                    item.slot = ExactFontSlot::new(1, 1);
                }
            }
            let context = KerningMeasurementContext::new(ExactFontSourceRegistry::default());
            let lookup = |p: &[f64], s: &[KerningParagraphScalarStyle]| {
                context.paragraph_measurement(&text, Cow::Borrowed(p), s, &boundaries)
            };
            let original = lookup(&positions, &styles);
            assert!(Arc::ptr_eq(&original, &lookup(&positions, &styles)));
            positions[n] = -0.0;
            assert!(!Arc::ptr_eq(&original, &lookup(&positions, &styles)));
            positions[n] = 0.0;
            if let Some(last) = styles.last_mut() {
                last.requested = false;
                assert!(!Arc::ptr_eq(&original, &lookup(&positions, &styles)));
            }
        }
    }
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
