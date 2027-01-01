//! Issue #4969 W10-Q2-C: cluster-aware paragraph/line transaction is bounded and dormant.

#[path = "../../src/renderer/kerning.rs"]
mod kerning;
#[path = "../../src/renderer/shaping.rs"]
mod shaping;
#[path = "../../src/renderer/shaping_context.rs"]
mod shaping_context;
#[path = "../../src/renderer/shaping_paragraph.rs"]
mod shaping_paragraph;

// Product symbols stay crate-private. This source integration case includes
// kerning.rs directly, so mirror only the paint surface that module consumes.
mod paint {
    pub use rhwp::paint::*;

    pub(crate) const MAX_PORTABLE_FONT_BLOB_BYTES: usize = 32 * 1024 * 1024;
}

use kerning::{
    ExactFontSlot, ExactFontSource, ExactFontSourceRegistry, KerningMeasurementContext,
    KerningParagraphScalarStyle,
};
use shaping::TerminalShapingDisposition;
use shaping_context::HorizontalShapingContext;
use shaping_paragraph::{
    decide_horizontal_shaping_activation, prepare_horizontal_shaping_paragraph,
    run_horizontal_shaping_line_transaction, HorizontalShapingActivationDisposition,
    HorizontalShapingActivationReason, HorizontalShapingFallbackOwner,
    HorizontalShapingLineDisposition, HorizontalShapingLineRequest,
    HorizontalShapingParagraphRequest, HorizontalShapingParagraphScalarStyle,
    MAX_HORIZONTAL_SHAPING_LINE_ATTEMPTS, MAX_HORIZONTAL_SHAPING_LINE_CANDIDATES,
    MAX_HORIZONTAL_SHAPING_LINE_RETRIES, MAX_HORIZONTAL_SHAPING_PARAGRAPH_SEGMENTS,
};
use std::borrow::Cow;
use std::sync::Arc;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

const SOURCE_HAN: &[u8] = include_bytes!("../../ttfs/opensource/RHWPOldHangul-Regular.otf");

const SOURCE_HAN_SLOT: ExactFontSlot = ExactFontSlot {
    char_shape_id: 4969,
    language_index: 0,
};

fn registry() -> ExactFontSourceRegistry {
    let mut registry = ExactFontSourceRegistry::default();
    registry
        .register(
            SOURCE_HAN_SLOT,
            ExactFontSource {
                bytes: SOURCE_HAN,
                face_index: 0,
            },
        )
        .expect("register Source Han exact source");
    registry
}

fn style(slot: ExactFontSlot) -> HorizontalShapingParagraphScalarStyle {
    HorizontalShapingParagraphScalarStyle {
        slot,
        effective_font_size_px: 10.0,
        width_ratio: 0.8,
        letter_spacing_px: 0.0,
        kerning: true,
        bold: false,
        italic: false,
        superscript: false,
        subscript: false,
    }
}

fn request<'a>(
    attempt_id_base: u32,
    text: &'a str,
    fallback_positions: &'a [f64],
    scalar_styles: &'a [HorizontalShapingParagraphScalarStyle],
    hard_boundaries: &'a [bool],
) -> HorizontalShapingParagraphRequest<'a> {
    HorizontalShapingParagraphRequest {
        attempt_id_base,
        text,
        fallback_positions,
        scalar_styles,
        hard_boundaries,
        fallback_owner: HorizontalShapingFallbackOwner::W9K1,
        model_text_matches_shaping_text: true,
        horizontal_ltr_bidi0: true,
        condense_min_space: 0,
        has_inline_controls: false,
        has_tabs: false,
        has_rotation: false,
        has_char_overlap: false,
    }
}

fn assert_reason(
    request: &HorizontalShapingParagraphRequest<'_>,
    disposition: HorizontalShapingActivationDisposition,
    reason: HorizontalShapingActivationReason,
) {
    let decision = decide_horizontal_shaping_activation(request);
    assert_eq!(decision.disposition, disposition);
    assert_eq!(decision.reason, Some(reason));
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c0_activation_is_feature_detected_and_fail_closed() {
    assert_eq!(MAX_HORIZONTAL_SHAPING_PARAGRAPH_SEGMENTS, 4_096);
    assert_eq!(MAX_HORIZONTAL_SHAPING_LINE_CANDIDATES, 4_097);
    assert_eq!(MAX_HORIZONTAL_SHAPING_LINE_ATTEMPTS, 4_096);
    assert_eq!(MAX_HORIZONTAL_SHAPING_LINE_RETRIES, 2);

    let text = "ᄒᆞᆫ글";
    let positions = [0.0, 4.0, 8.0, 12.0, 16.0];
    let styles = vec![style(SOURCE_HAN_SLOT); 4];
    let hard = [false; 5];
    let base = request(1, text, &positions, &styles, &hard);
    let decision = decide_horizontal_shaping_activation(&base);
    assert!(decision.is_eligible());
    assert_eq!(decision.target_scalar_count, 4);
    assert_eq!(decision.target_ranges[0].scalar_start, 0);
    assert_eq!(decision.target_ranges[0].scalar_end, 4);

    let latin_positions = [0.0, 4.0];
    let latin_styles = [style(SOURCE_HAN_SLOT)];
    let latin_hard = [false; 2];
    assert_reason(
        &request(2, "A", &latin_positions, &latin_styles, &latin_hard),
        HorizontalShapingActivationDisposition::NotTarget,
        HorizontalShapingActivationReason::NoComplexRequiredText,
    );

    let mut variant = base.clone();
    variant.horizontal_ltr_bidi0 = false;
    assert_reason(
        &variant,
        HorizontalShapingActivationDisposition::Unsupported,
        HorizontalShapingActivationReason::BidiAuthorityPending,
    );
    variant = base.clone();
    variant.model_text_matches_shaping_text = false;
    assert_reason(
        &variant,
        HorizontalShapingActivationDisposition::Unsupported,
        HorizontalShapingActivationReason::DisplayProjectionNotSupported,
    );
    variant = base.clone();
    variant.condense_min_space = 1;
    assert_reason(
        &variant,
        HorizontalShapingActivationDisposition::Unsupported,
        HorizontalShapingActivationReason::CondenseSemanticsPending,
    );
    for (set_flag, reason) in [
        (
            0,
            HorizontalShapingActivationReason::InlineControlNotSupported,
        ),
        (1, HorizontalShapingActivationReason::TabNotSupported),
        (2, HorizontalShapingActivationReason::RotationNotSupported),
        (
            3,
            HorizontalShapingActivationReason::CharOverlapNotSupported,
        ),
    ] {
        variant = base.clone();
        match set_flag {
            0 => variant.has_inline_controls = true,
            1 => variant.has_tabs = true,
            2 => variant.has_rotation = true,
            _ => variant.has_char_overlap = true,
        }
        assert_reason(
            &variant,
            HorizontalShapingActivationDisposition::Unsupported,
            reason,
        );
    }
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c0_style_and_paragraph_boundaries_cannot_be_crossed() {
    let text = "ᄒᆞᆫ글";
    let positions = [0.0, 4.0, 8.0, 12.0, 16.0];
    let base_styles = vec![style(SOURCE_HAN_SLOT); 4];
    let hard = [false; 5];

    let mut styled = base_styles.clone();
    styled[1].kerning = false;
    assert_reason(
        &request(10, text, &positions, &styled, &hard),
        HorizontalShapingActivationDisposition::Unsupported,
        HorizontalShapingActivationReason::StyleBoundaryCrossed,
    );

    let hard_inside = [false, true, false, false, false];
    assert_reason(
        &request(11, text, &positions, &base_styles, &hard_inside),
        HorizontalShapingActivationDisposition::Unsupported,
        HorizontalShapingActivationReason::HardBoundaryCrossed,
    );

    let mut bold = base_styles.clone();
    bold.iter_mut().for_each(|style| style.bold = true);
    assert_reason(
        &request(12, text, &positions, &bold, &hard),
        HorizontalShapingActivationDisposition::Unsupported,
        HorizontalShapingActivationReason::SyntheticStyleNotSupported,
    );

    let mut spaced = base_styles.clone();
    spaced
        .iter_mut()
        .for_each(|style| style.letter_spacing_px = 0.25);
    assert_reason(
        &request(13, text, &positions, &spaced, &hard),
        HorizontalShapingActivationDisposition::Unsupported,
        HorizontalShapingActivationReason::LetterSpacingSemanticsPending,
    );

    let malformed_positions = [0.0, 4.0, 3.0, 12.0, 16.0];
    assert_reason(
        &request(14, text, &malformed_positions, &base_styles, &hard),
        HorizontalShapingActivationDisposition::Malformed,
        HorizontalShapingActivationReason::FallbackPositionNonMonotonic,
    );
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c1_paragraph_width_has_one_cluster_owner() {
    let text = "ᄒᆞᆫ글";
    let positions = [0.0, 4.0, 8.0, 12.0, 16.0];
    let styles = vec![style(SOURCE_HAN_SLOT); 4];
    let hard = [false; 5];
    let context = HorizontalShapingContext::new(registry());
    let outcome = prepare_horizontal_shaping_paragraph(
        &mut context.transaction(),
        &request(20, text, &positions, &styles, &hard),
    );
    let paragraph = outcome.measurement.expect("qualified paragraph shadow");

    assert_eq!(outcome.attempts.len(), 1);
    assert_eq!(paragraph.targets.len(), 1);
    assert_eq!(
        paragraph.fallback_owner,
        HorizontalShapingFallbackOwner::W9K1
    );
    assert!((paragraph.fallback_total_width_px - 16.0).abs() < 1.0e-9);
    assert!((paragraph.total_width_px - 15.456).abs() < 1.0e-9);
    assert!((paragraph.range_width(0, 3).expect("old Jamo cluster") - 7.728).abs() < 1.0e-9);
    assert!(paragraph.range_width(1, 3).is_none());
    assert!((paragraph.range_width(3, 4).expect("modern syllable") - 7.728).abs() < 1.0e-9);
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c1_mixed_text_keeps_fallback_width_outside_target() {
    let text = "Aᄒᆞᆫ글B";
    let positions = [0.0, 5.0, 9.0, 13.0, 17.0, 21.0, 26.0];
    let styles = vec![style(SOURCE_HAN_SLOT); 6];
    let hard = [false; 7];
    let context = HorizontalShapingContext::new(registry());
    let outcome = prepare_horizontal_shaping_paragraph(
        &mut context.transaction(),
        &request(30, text, &positions, &styles, &hard),
    );
    let paragraph = outcome.measurement.expect("mixed paragraph shadow");

    assert_eq!(paragraph.activation.target_ranges[0].scalar_start, 1);
    assert_eq!(paragraph.activation.target_ranges[0].scalar_end, 5);
    assert!((paragraph.range_width(0, 1).expect("prefix fallback") - 5.0).abs() < 1.0e-9);
    assert!((paragraph.range_width(1, 5).expect("shaped target") - 15.456).abs() < 1.0e-9);
    assert!((paragraph.range_width(5, 6).expect("suffix fallback") - 5.0).abs() < 1.0e-9);
    assert!((paragraph.total_width_px - 25.456).abs() < 1.0e-9);
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c2_filters_fake_breaks_and_keeps_final_runs_dormant() {
    let text = "ᄒᆞᆫ글";
    let positions = [0.0, 4.0, 8.0, 12.0, 16.0];
    let styles = vec![style(SOURCE_HAN_SLOT); 4];
    let hard = [false; 5];
    let paragraph = request(40, text, &positions, &styles, &hard);
    let context = HorizontalShapingContext::new(registry());
    let outcome = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph,
            candidate_boundaries: &[0, 1, 2, 3, 4],
            available_widths_px: &[10.0],
        },
    );

    assert_eq!(
        outcome.trace.disposition,
        HorizontalShapingLineDisposition::DormantQualified
    );
    assert_eq!(
        outcome.trace.reason,
        Some(HorizontalShapingActivationReason::PublicationOwnerPending)
    );
    assert_eq!(outcome.trace.retry_count, 0);
    assert!(outcome.trace.retry_count <= MAX_HORIZONTAL_SHAPING_LINE_RETRIES);
    assert!(!outcome.trace.product_published);
    assert_eq!(outcome.lines.len(), 2);
    assert_eq!(outcome.lines[0].scalar_start, 0);
    assert_eq!(outcome.lines[0].scalar_end, 3);
    assert_eq!(outcome.lines[1].scalar_start, 3);
    assert_eq!(outcome.lines[1].scalar_end, 4);
    assert_eq!(outcome.lines[0].target_runs.len(), 1);
    assert_eq!(outcome.lines[1].target_runs.len(), 1);
    assert_eq!(outcome.lines[0].target_runs[0].scalar_start, 0);
    assert_eq!(outcome.lines[0].target_runs[0].scalar_end, 3);
    assert!((outcome.lines[0].target_runs[0].measurement.total_advance_px - 7.728).abs() < 1.0e-9);
    assert!((outcome.lines[0].width_px - 7.728).abs() < 1.0e-9);
    assert!((outcome.lines[1].width_px - 7.728).abs() < 1.0e-9);
    assert_eq!(outcome.trace.attempt_count, outcome.attempts.len());
    assert!(outcome.paragraph_measurement.is_some());
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c2_rolls_back_to_original_owner_on_rejection() {
    let text = "ᄒᆞᆫ글";
    let positions = [0.0, 4.0, 8.0, 12.0, 16.0];
    let styles = vec![style(SOURCE_HAN_SLOT); 4];
    let hard = [false; 5];
    let mut paragraph = request(50, text, &positions, &styles, &hard);
    paragraph.fallback_owner = HorizontalShapingFallbackOwner::ExistingK0;
    let context = HorizontalShapingContext::new(ExactFontSourceRegistry::default());
    let outcome = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph,
            candidate_boundaries: &[0, 1, 2, 3, 4],
            available_widths_px: &[10.0],
        },
    );

    assert_eq!(
        outcome.trace.disposition,
        HorizontalShapingLineDisposition::RolledBack
    );
    assert_eq!(
        outcome.trace.reason,
        Some(HorizontalShapingActivationReason::ExactSourceUnavailable)
    );
    assert_eq!(
        outcome.trace.fallback_owner,
        HorizontalShapingFallbackOwner::ExistingK0
    );
    assert!(!outcome.trace.product_published);
    assert_eq!(outcome.attempts.len(), 1);
    assert_eq!(
        outcome.attempts[0].disposition,
        TerminalShapingDisposition::Unsupported
    );
    assert!(outcome.lines.iter().all(|line| line.target_runs.is_empty()));
    assert_eq!(outcome.lines[0].scalar_start, 0);
    assert_eq!(outcome.lines[0].scalar_end, 2);
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c2_discards_earlier_success_when_a_later_segment_fails() {
    let text = "ᄒᆞᆫAᄒᆞᆫ";
    let positions = [0.0, 4.0, 8.0, 12.0, 17.0, 21.0, 25.0, 29.0];
    let missing_slot = ExactFontSlot {
        char_shape_id: 4969,
        language_index: 7,
    };
    let mut styles = vec![style(SOURCE_HAN_SLOT); 7];
    styles[4..].fill(style(missing_slot));
    let hard = [false; 8];
    let context = HorizontalShapingContext::new(registry());
    let outcome = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph: request(55, text, &positions, &styles, &hard),
            candidate_boundaries: &[0, 3, 4, 7],
            available_widths_px: &[20.0],
        },
    );

    assert_eq!(
        outcome.trace.disposition,
        HorizontalShapingLineDisposition::RolledBack
    );
    assert_eq!(
        outcome.trace.reason,
        Some(HorizontalShapingActivationReason::ExactSourceUnavailable)
    );
    assert_eq!(outcome.attempts.len(), 2);
    assert_eq!(
        outcome.attempts[0].disposition,
        TerminalShapingDisposition::Applied
    );
    assert_eq!(
        outcome.attempts[1].disposition,
        TerminalShapingDisposition::Unsupported
    );
    assert!(outcome.paragraph_measurement.is_none());
    assert!(outcome.lines.iter().all(|line| line.target_runs.is_empty()));
    assert!(!outcome.trace.product_published);
}

#[test]
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
fn issue_4969_q2_c2_limits_are_deterministic_and_do_not_publish() {
    let text = "ᄒᆞᆫ글";
    let positions = [0.0, 4.0, 8.0, 12.0, 16.0];
    let styles = vec![style(SOURCE_HAN_SLOT); 4];
    let hard = [false; 5];
    let context = HorizontalShapingContext::new(registry());

    let too_many_candidates = (0..=MAX_HORIZONTAL_SHAPING_LINE_CANDIDATES).collect::<Vec<_>>();
    let outcome = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph: request(60, text, &positions, &styles, &hard),
            candidate_boundaries: &too_many_candidates,
            available_widths_px: &[10.0],
        },
    );
    assert_eq!(
        outcome.trace.disposition,
        HorizontalShapingLineDisposition::RolledBack
    );
    assert_eq!(
        outcome.trace.reason,
        Some(HorizontalShapingActivationReason::CandidateLimitExceeded)
    );
    assert!(!outcome.trace.product_published);

    let malformed_candidates = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph: request(65, text, &positions, &styles, &hard),
            candidate_boundaries: &[0, 3, 2, 4],
            available_widths_px: &[10.0],
        },
    );
    assert_eq!(
        malformed_candidates.trace.disposition,
        HorizontalShapingLineDisposition::RolledBack
    );
    assert_eq!(
        malformed_candidates.trace.reason,
        Some(HorizontalShapingActivationReason::CandidateInputMalformed)
    );
    assert!(!malformed_candidates.trace.product_published);

    let attempt_overflow = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph: request(u32::MAX, text, &positions, &styles, &hard),
            candidate_boundaries: &[0, 3, 4],
            available_widths_px: &[10.0],
        },
    );
    assert_eq!(
        attempt_overflow.trace.disposition,
        HorizontalShapingLineDisposition::RolledBack
    );
    assert_eq!(
        attempt_overflow.trace.reason,
        Some(HorizontalShapingActivationReason::AttemptLimitExceeded)
    );
    assert_eq!(attempt_overflow.attempts.len(), 1);
    assert_eq!(attempt_overflow.attempts[0].attempt_id, u32::MAX);
    assert!(!attempt_overflow.trace.product_published);

    let malformed_width = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph: request(70, text, &positions, &styles, &hard),
            candidate_boundaries: &[0, 3, 4],
            available_widths_px: &[f64::NAN],
        },
    );
    assert_eq!(
        malformed_width.trace.disposition,
        HorizontalShapingLineDisposition::RolledBack
    );
    assert_eq!(
        malformed_width.trace.reason,
        Some(HorizontalShapingActivationReason::AvailableWidthMalformed)
    );
    assert!(malformed_width.attempts.is_empty());
    assert!(!malformed_width.trace.product_published);
}

// #11260. 조합 문자의 중간 위치와 정상 경계를 모두 넣어 각 구간을 직접 합산한 폭과 비교한다.
#[test]
fn indexed_widths_respect_every_cluster_boundary() {
    let text = "ᄒᆞᆫ글".repeat(12);
    let count = text.chars().count();
    let positions: Vec<_> = (0..=count).map(|i| 4.0 * i as f64).collect();
    let styles = vec![style(SOURCE_HAN_SLOT); count];
    let hard = vec![false; count + 1];
    let context = HorizontalShapingContext::new(registry());
    let paragraph = prepare_horizontal_shaping_paragraph(
        &mut context.transaction(),
        &request(11260, &text, &positions, &styles, &hard),
    )
    .measurement
    .expect("old Hangul clusters");
    let clusters = &paragraph.targets[0].measurement.clusters;
    assert_eq!(clusters.len(), 24);
    let valid = |i| i <= count && matches!(i % 4, 0 | 3);
    for start in 0..=count + 1 {
        assert_eq!(paragraph.is_boundary(start), valid(start));
        for end in 0..=count + 1 {
            let expected = (start <= end && valid(start) && valid(end)).then(|| {
                clusters
                    .iter()
                    .filter(|c| c.scalar_start >= start && c.scalar_end <= end)
                    .fold(0.0, |sum, c| sum + c.advance_px)
            });
            assert_eq!(
                paragraph.range_width(start, end),
                expected,
                "{start}..{end}"
            );
        }
    }
}

#[test]
fn oversized_first_cluster_advances_without_splitting() {
    let text = "ᄒᆞᆫ글ᄒᆞᆫ글";
    let positions: Vec<_> = (0..=8).map(|i| 4.0 * f64::from(i)).collect();
    let styles = vec![style(SOURCE_HAN_SLOT); 8];
    let hard = [false; 9];
    let context = HorizontalShapingContext::new(registry());
    let result = run_horizontal_shaping_line_transaction(
        &mut context.transaction(),
        &HorizontalShapingLineRequest {
            paragraph: request(11261, text, &positions, &styles, &hard),
            candidate_boundaries: &[0, 1, 2, 3, 4, 5, 6, 7, 8],
            available_widths_px: &[1.0, 16.0],
        },
    );
    assert_eq!(
        result.trace.disposition,
        HorizontalShapingLineDisposition::DormantQualified
    );
    let ranges: Vec<_> = result
        .lines
        .iter()
        .map(|l| l.scalar_start..l.scalar_end)
        .collect();
    assert_eq!(ranges, [0..3, 3..7, 7..8]);
}

// #11260. 문단 조판이 재사용하는 측정값의 동일성을 검사한다.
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
