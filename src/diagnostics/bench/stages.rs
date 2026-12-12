//! [#10231] 확장 벤치. 회차마다 화면, 인쇄, 편집 문서를 차례로 새로 연다.
//! 기존 SVG와 인쇄가 만든 쪽 캐시나 이전 회차의 편집 결과를 이어받지 않는다.

use std::time::Instant;

use crate::document_core::native_interaction::{
    NativeCaretRect, NativeInteractionError, NativeTextPosition,
};
use crate::document_core::DocumentCore;
use crate::paint::RenderProfile;

use super::{median, ms_since};

type BenchResult<T> = Result<T, Box<dyn std::error::Error>>;
type Timing = Result<f64, Unavailable>;

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(super) enum Unavailable {
    #[cfg(not(all(feature = "native-skia", not(target_arch = "wasm32"))))]
    NativeSkiaDisabled,
    NoBodyPosition,
    UnsupportedHit,
    #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
    DirectPdfPreflight {
        source_page: Option<u32>,
        reason: Option<crate::renderer::pdf::DirectPdfPreflightReason>,
    },
}

const NAMES: [&str; 6] = [
    "layerTree",
    "layerJson",
    "skiaRaster",
    "directPdf",
    "hitTest",
    "insertText",
];

pub(super) struct Stages {
    pub(super) position: Option<NativeTextPosition>,
    timings: [Timing; NAMES.len()],
}

impl Stages {
    pub(super) fn iter(&self) -> impl Iterator<Item = (&'static str, &Timing)> {
        NAMES.into_iter().zip(&self.timings)
    }
}

pub(super) fn measure(data: &[u8], iters: usize) -> BenchResult<Stages> {
    // 워밍업 결과에서 위치와 미측정 사유만 보존한다. 매번 같은 작업이
    // 성공해야 하며 일부 회차만 성공한 경우에는 중앙값을 내지 않는다.
    let mut report = round(data)?;
    let mut samples: [Vec<f64>; NAMES.len()] = std::array::from_fn(|_| Vec::new());
    for _ in 0..iters {
        let measured = round(data)?;
        if measured.position != report.position {
            return Err("반복 중 본문 위치가 달라졌습니다".into());
        }
        for (((name, expected), value), times) in
            report.iter().zip(measured.timings).zip(&mut samples)
        {
            match (expected, value) {
                (Ok(_), Ok(ms)) => times.push(ms),
                (Err(a), Err(b)) if *a == b => {}
                _ => {
                    return Err(
                        format!("반복 중 {name} 측정 가능 여부 또는 사유가 달라졌습니다").into(),
                    )
                }
            }
        }
    }
    for (timing, times) in report.timings.iter_mut().zip(samples) {
        if let Ok(ms) = timing {
            *ms = median(times);
        }
    }
    Ok(report)
}

fn round(data: &[u8]) -> BenchResult<Stages> {
    let (tree, json, raster) = screen(data)?;
    #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
    let pdf = direct_pdf(data)?;
    #[cfg(not(all(feature = "native-skia", not(target_arch = "wasm32"))))]
    let pdf = Err(Unavailable::NativeSkiaDisabled);
    let mut core = DocumentCore::from_bytes(data)?;
    let (position, hit, insert) = match first_body_caret(&core)? {
        Some((position, caret)) => {
            let hit = hit_test(&core, caret)?;
            let insert = insert_text(&mut core, &position)?;
            (Some(position), hit, Ok(insert))
        }
        None => (
            None,
            Err(Unavailable::NoBodyPosition),
            Err(Unavailable::NoBodyPosition),
        ),
    };
    Ok(Stages {
        position,
        timings: [Ok(tree), Ok(json), raster, pdf, hit, insert],
    })
}

fn screen(data: &[u8]) -> BenchResult<(f64, f64, Timing)> {
    let core = DocumentCore::from_bytes(data)?;
    if core.page_count() == 0 {
        return Err("측정할 쪽이 없습니다".into());
    }
    let mut tree_ms = 0.0;
    let mut json_ms = 0.0;
    #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
    let (renderer, mut raster_ms) = (crate::renderer::skia::SkiaLayerRenderer::new(), 0.0);

    // 쪽별 시간의 합이 한 회차다. 같은 트리를 재사용하고 큰 산출물은 즉시 해제한다.
    for page in 0..core.page_count() {
        let start = Instant::now();
        let tree = core.build_page_layer_tree_shared_with_profile(page, RenderProfile::Screen)?;
        tree_ms += ms_since(start);

        let start = Instant::now();
        let json = tree.to_json();
        json_ms += ms_since(start);
        drop(json);

        #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
        {
            let start = Instant::now();
            let pixels = renderer.render_pixels_with_options(&tree, Default::default())?;
            raster_ms += ms_since(start);
            drop(pixels);
        }
    }
    #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
    let raster = Ok(raster_ms);
    #[cfg(not(all(feature = "native-skia", not(target_arch = "wasm32"))))]
    let raster = Err(Unavailable::NativeSkiaDisabled);
    Ok((tree_ms, json_ms, raster))
}

#[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
fn direct_pdf(data: &[u8]) -> BenchResult<Timing> {
    use crate::renderer::pdf::DirectPdfFailureStage;

    let core = DocumentCore::from_bytes(data)?;
    let pages: Vec<_> = (0..core.page_count()).collect();
    let start = Instant::now();
    match core.render_pages_pdf_direct_native_with_diagnostics(
        &pages,
        RenderProfile::Print,
        &Default::default(),
    ) {
        Ok(_pdf) => Ok(Ok(ms_since(start))),
        Err(error) if error.stage == DirectPdfFailureStage::Preflight => {
            Ok(Err(Unavailable::DirectPdfPreflight {
                source_page: error.source_page,
                reason: error.reason,
            }))
        }
        Err(error) => Err(error.into()),
    }
}

fn first_body_caret(
    core: &DocumentCore,
) -> BenchResult<Option<(NativeTextPosition, NativeCaretRect)>> {
    for (section, body) in core.document().sections.iter().enumerate() {
        for paragraph in 0..body.paragraphs.len() {
            let position = NativeTextPosition {
                section: section as u32,
                paragraph: paragraph as u32,
                scalar_offset: 0,
                cell_path: Vec::new(),
            };
            // native_caret_rect가 먼저 check_native_interaction_support를 호출한다.
            match core.native_caret_rect(&position) {
                Ok(caret) => return Ok(Some((position, caret))),
                Err(NativeInteractionError::Unsupported(_)) => continue,
                Err(error) => return Err(error.into()),
            }
        }
    }
    Ok(None)
}

fn hit_test(core: &DocumentCore, caret: NativeCaretRect) -> BenchResult<Timing> {
    let y = caret.y + caret.height / 2.0;
    let start = Instant::now();
    let result = core.native_hit_test(caret.page, caret.x, y);
    let ms = ms_since(start);
    match result {
        Ok(hit) => {
            core.validate_native_text_position(&hit.position)?;
            Ok(Ok(ms))
        }
        Err(NativeInteractionError::Unsupported(_)) => Ok(Err(Unavailable::UnsupportedHit)),
        Err(error) => Err(error.into()),
    }
}

fn insert_text(core: &mut DocumentCore, position: &NativeTextPosition) -> BenchResult<f64> {
    let section = position.section as usize;
    let paragraph = position.paragraph as usize;
    let before = core.document().sections[section].paragraphs[paragraph]
        .text
        .clone();
    let start = Instant::now();
    let _result = core.insert_text_native(section, paragraph, 0, "가")?;
    let ms = ms_since(start);
    let after = &core.document().sections[section].paragraphs[paragraph].text;
    if after.strip_prefix('가') != Some(before.as_str()) {
        return Err("본문 한 글자 삽입 결과가 일치하지 않습니다".into());
    }
    Ok(ms)
}
