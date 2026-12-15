//! Per-render observations, kept separate from selection and cache authority.

use std::collections::{HashMap, HashSet};

use crate::paint::{PageLayerTree, RenderProfile, TextVariantKind};
use crate::renderer::layer_renderer::{
    LayerRenderDiagnostics, TextVariantRejectReport, TextVariantSelectionReport,
    VariantRejectReason, VariantSelectedReason, VariantSelectionBackend,
};

use super::cache::NativeSkiaCacheStats;
use super::image_cache::ImageReplayCounters;
use super::renderer::{
    NativeGlyphPreparationFailure, NativeGlyphReplayRejectReport, NativeGlyphRunReplayProofReason,
};

const MAX_NATIVE_REJECTIONS: usize = 256;
const MAX_NATIVE_IDENTIFIER_BYTES: usize = 256;

fn bounded_identifier(value: &str) -> String {
    let mut end = value.len().min(MAX_NATIVE_IDENTIFIER_BYTES);
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_owned()
}

fn shared_reject_reasons(failure: &NativeGlyphPreparationFailure) -> Vec<VariantRejectReason> {
    use NativeGlyphRunReplayProofReason as Native;
    use VariantRejectReason as Shared;
    let NativeGlyphPreparationFailure::GlyphRunRejected(proof) = failure else {
        return vec![match failure {
            NativeGlyphPreparationFailure::UnsupportedOutlinePayload => {
                Shared::UnsupportedOutlinePayload
            }
            NativeGlyphPreparationFailure::VariantPartsIncomplete => Shared::VariantPartsIncomplete,
            _ => Shared::BackendDoesNotSupportVariant,
        }];
    };
    let mut reasons = proof
        .reasons
        .iter()
        .map(|reason| match reason {
            Native::EmptyGlyphIds => Shared::EmptyGlyphRun,
            Native::GlyphPositionCountMismatch => Shared::GlyphPositionCountMismatch,
            Native::AdvanceCountMismatch => Shared::GlyphAdvanceCountMismatch,
            Native::GlyphTransformUnsupported => Shared::GlyphTransformAuthorityPending,
            Native::VerticalOrientationUnsupported | Native::VerticalAuthorityUnsupported => {
                Shared::VerticalGlyphOrientationAuthorityPending
            }
            Native::StrictVisualIneligible => Shared::StrictVisualIneligible,
            Native::MissingGlyph => Shared::MissingGlyph,
            Native::ClusterMismatch => Shared::ClusterMismatch,
            Native::PositionAdjustedResidualTooLarge => Shared::PositionAdjustedResidualTooLarge,
            Native::ReplayEligibilityNotPortable | Native::FontBlobNotPortable => {
                Shared::FontBlobNotPortable
            }
            Native::UnsupportedPaintEffect => Shared::UnsupportedPaintEffect,
            Native::GlyphIdOutOfRange => Shared::GlyphIdOutOfRange,
            Native::PlacementNotFinite => Shared::PlacementNotFinite,
            Native::PositionNotFinite => Shared::PositionNotFinite,
            Native::FontFaceMissing => Shared::FontFaceMissing,
            Native::FontBlobMissing => Shared::FontBlobMissing,
            Native::FontBlobBytesMissing => Shared::FontBlobBytesMissing,
            Native::FontBlobDataRefMismatch => Shared::FontBlobDataRefMismatch,
            Native::FontBlobDigestMismatch => Shared::FontBlobDigestMismatch,
            Native::FaceIndexUnsupported => Shared::FaceIndexUnsupported,
            Native::FontVariationUnsupported => Shared::VariationUnsupported,
            Native::FontInstanceInvalid => Shared::FontInstanceInvalid,
            Native::GlyphRunTooLarge => Shared::GlyphRunTooLarge,
            Native::FontResourceTooLarge => Shared::FontBlobTooLarge,
            Native::DirectionUnsupported => Shared::BidiDirectionAuthorityPending,
            _ => Shared::BackendDoesNotSupportVariant,
        })
        .collect::<Vec<_>>();
    reasons.sort();
    reasons.dedup();
    if reasons.is_empty() {
        reasons.push(Shared::BackendDoesNotSupportVariant);
    }
    reasons
}

pub(super) struct ReplayDiagnostics {
    pub output: LayerRenderDiagnostics,
    pub selection_updates: Vec<TextVariantSelectionReport>,
    // Keep first-observed output order without searching every prior text run.
    // The index is local to one render, including restored picture selections.
    selection_indices: HashMap<String, usize>,
}

impl ReplayDiagnostics {
    pub fn new(tree: &PageLayerTree) -> Self {
        Self {
            output: LayerRenderDiagnostics {
                backend: Some(VariantSelectionBackend::NativeSkia),
                render_profile: Some(
                    match tree.profile {
                        RenderProfile::FastPreview => "fastPreview",
                        RenderProfile::Screen => "screen",
                        RenderProfile::Print => "print",
                        RenderProfile::HighQuality => "highQuality",
                    }
                    .into(),
                ),
                ..Default::default()
            },
            selection_updates: Vec::new(),
            selection_indices: HashMap::new(),
        }
    }

    pub fn apply_selection(&mut self, report: TextVariantSelectionReport) {
        if let Some(&index) = self.selection_indices.get(&report.equivalence_group) {
            self.output.variant_selections[index] = report.clone();
        } else {
            self.selection_indices.insert(
                report.equivalence_group.clone(),
                self.output.variant_selections.len(),
            );
            self.output.variant_selections.push(report.clone());
        }
        self.selection_updates.push(report);
    }

    pub fn actual_selection(
        &mut self,
        group: &str,
        selected: Option<(&str, TextVariantKind)>,
        fallback: bool,
        rejected: &[(String, TextVariantKind, NativeGlyphPreparationFailure)],
    ) {
        let mut report = self
            .selection_indices
            .get(group)
            .map(|&index| self.output.variant_selections[index].clone())
            .unwrap_or_else(|| TextVariantSelectionReport {
                backend: VariantSelectionBackend::NativeSkia,
                equivalence_group: group.into(),
                selected_variant_id: None,
                selected_variant_kind: None,
                selected_reason: VariantSelectedReason::NoSupportedVariant,
                fallback_required: true,
                rejected_variants: Vec::new(),
            });
        let selected =
            selected.or_else(|| fallback.then_some(("textRun", TextVariantKind::TextRun)));
        report.selected_variant_id = selected.map(|(id, _)| id.into());
        report.selected_variant_kind = selected.map(|(_, kind)| kind);
        report.selected_reason = match report.selected_variant_kind {
            Some(TextVariantKind::GlyphRun) => VariantSelectedReason::GlyphRunStrictEligible,
            Some(TextVariantKind::GlyphOutline) => VariantSelectedReason::GlyphOutlineStrictProfile,
            Some(TextVariantKind::TextRun) => VariantSelectedReason::DefaultTextRunFallback,
            _ => VariantSelectedReason::NoSupportedVariant,
        };
        report.fallback_required = !matches!(
            report.selected_variant_kind,
            Some(TextVariantKind::GlyphRun | TextVariantKind::GlyphOutline)
        );
        report
            .rejected_variants
            .retain(|candidate| Some(candidate.variant_id.as_str()) != selected.map(|(id, _)| id));
        let mut rejected_ids = report
            .rejected_variants
            .iter()
            .map(|candidate| candidate.variant_id.clone())
            .collect::<HashSet<_>>();
        for (id, kind, failure) in rejected {
            self.apply_native_rejection(NativeGlyphReplayRejectReport {
                equivalence_group: bounded_identifier(group),
                variant_id: bounded_identifier(id),
                variant_kind: *kind,
                failure: failure.clone(),
            });
            if rejected_ids.insert(id.clone()) {
                // Actual native preparation includes shared contract checks,
                // resource construction and budget checks. Do not report a
                // rejected resource as selected based on contract checks alone.
                report.rejected_variants.push(TextVariantRejectReport {
                    variant_id: id.clone(),
                    variant_kind: *kind,
                    reasons: shared_reject_reasons(failure),
                });
            }
        }
        self.apply_selection(report);
    }

    pub fn apply_native_rejection(&mut self, report: NativeGlyphReplayRejectReport) {
        if self.output.native_glyph_rejections.len() < MAX_NATIVE_REJECTIONS {
            self.output.native_glyph_rejections.push(report);
        } else {
            self.output.native_glyph_rejections_dropped = self
                .output
                .native_glyph_rejections_dropped
                .saturating_add(1);
        }
    }

    pub fn finish_caches(
        &mut self,
        before: NativeSkiaCacheStats,
        after: NativeSkiaCacheStats,
        image_before: ImageReplayCounters,
        image_after: ImageReplayCounters,
    ) {
        let delta = |after: u64, before: u64| -> usize {
            usize::try_from(after.saturating_sub(before)).unwrap_or(usize::MAX)
        };
        let output = &mut self.output;
        output.static_picture_cache_hits = delta(after.pictures.hits, before.pictures.hits);
        output.static_picture_cache_misses = delta(after.pictures.misses, before.pictures.misses);
        output.static_picture_cache_evictions =
            delta(after.pictures.evictions, before.pictures.evictions);
        output.static_picture_cache_skipped_oversized = delta(
            after.pictures.skipped_oversized,
            before.pictures.skipped_oversized,
        );
        output.static_picture_cache_approx_bytes = after.pictures.approximate_bytes;
        // Content fingerprints are part of the key, so replacement bytes are
        // cache misses rather than a separate post-lookup mismatch event.
        output.image_effect_cache_hits = delta(
            image_after.binary_cache.hits,
            image_before.binary_cache.hits,
        );
        output.image_effect_cache_misses = delta(
            image_after.binary_cache.misses,
            image_before.binary_cache.misses,
        );
        output.image_effect_cache_evictions = delta(
            image_after.binary_cache.evictions,
            image_before.binary_cache.evictions,
        );
        output.image_effect_cache_skipped_oversized = delta(
            image_after.binary_cache.skipped_oversized,
            image_before.binary_cache.skipped_oversized,
        );
        output.image_effect_cache_approx_bytes = image_after.binary_cache.approximate_bytes;
        output.image_effect_preprocessed_bytes = image_after
            .preprocessed_bytes
            .saturating_sub(image_before.preprocessed_bytes);
        output.image_effect_preprocess_failures = image_after
            .preprocessing_failures
            .saturating_sub(image_before.preprocessing_failures);
        output.image_effect_fallback_to_filter = image_after
            .fallback_to_filter
            .saturating_sub(image_before.fallback_to_filter);
        output.svg_vector_replays = image_after
            .svg_vector_replays
            .saturating_sub(image_before.svg_vector_replays);
        output.svg_raster_fallbacks = image_after
            .svg_raster_fallbacks
            .saturating_sub(image_before.svg_raster_fallbacks);
        output.tile_fallback_cap_hits = image_after
            .tile_cap_hits
            .saturating_sub(image_before.tile_cap_hits);
    }
}
