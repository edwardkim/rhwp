//! [#10231] 확장 벤치. 회차마다 화면, 인쇄, 편집 문서를 차례로 새로 연다.
//! 기존 SVG와 인쇄가 만든 쪽 캐시나 이전 회차의 편집 결과를 이어받지 않는다.

use std::collections::BTreeMap;
use std::time::Instant;

use crate::diagnostics::perf_counters::WorkCounters;

use crate::document_core::native_interaction::{
    NativeCaretRect, NativeInteractionError, NativeTextPosition,
};
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::paint::RenderProfile;

use super::{median, ms_since};

type BenchResult<T> = Result<T, Box<dyn std::error::Error>>;
type Timing = Result<Measurement, Unavailable>;

#[derive(Default)]
struct Measurement {
    ms: f64,
    work: WorkCounters,
}

impl Measurement {
    // 타이머 밖에서 카운터를 읽는다. 전쪽 작업은 같은 측정값에 누적한다.
    fn record<T>(&mut self, operation: impl FnOnce() -> T) -> T {
        let before = WorkCounters::current();
        let start = Instant::now();
        let result = operation();
        self.ms += ms_since(start);
        self.work += WorkCounters::current().since(before);
        result
    }
}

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
    timings: [Result<f64, Unavailable>; NAMES.len()],
    pub(super) work: Vec<BTreeMap<&'static str, WorkCounters>>,
}

impl Stages {
    pub(super) fn iter(&self) -> impl Iterator<Item = (&'static str, &Result<f64, Unavailable>)> {
        NAMES.into_iter().zip(&self.timings)
    }
}

pub(super) fn measure(data: &[u8], iters: usize) -> BenchResult<Stages> {
    // 워밍업 결과에서 위치와 미측정 사유만 보존한다. 매번 같은 작업이
    // 성공해야 하며 일부 회차만 성공한 경우에는 중앙값을 내지 않는다.
    let (position, warmup) = round(data)?;
    let mut report = Stages {
        position,
        timings: warmup.map(|t| t.map(|measurement| measurement.ms)),
        work: Vec::new(),
    };
    let mut samples: [Vec<f64>; NAMES.len()] = std::array::from_fn(|_| Vec::new());
    for _ in 0..iters {
        let (position, measured) = round(data)?;
        let mut work = BTreeMap::new();
        if position != report.position {
            return Err("반복 중 본문 위치가 달라졌습니다".into());
        }
        for (((name, expected), value), times) in report.iter().zip(measured).zip(&mut samples) {
            match (expected, value) {
                (Ok(_), Ok(measurement)) => {
                    times.push(measurement.ms);
                    work.insert(name, measurement.work);
                }
                (Err(a), Err(b)) if *a == b => {}
                _ => {
                    return Err(
                        format!("반복 중 {name} 측정 가능 여부 또는 사유가 달라졌습니다").into(),
                    )
                }
            }
        }
        report.work.push(work);
    }
    for (timing, times) in report.timings.iter_mut().zip(samples) {
        if let Ok(ms) = timing {
            *ms = median(times);
        }
    }
    Ok(report)
}

fn round(data: &[u8]) -> BenchResult<(Option<NativeTextPosition>, [Timing; NAMES.len()])> {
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
    Ok((position, [Ok(tree), Ok(json), raster, pdf, hit, insert]))
}

fn screen(data: &[u8]) -> BenchResult<(Measurement, Measurement, Timing)> {
    let core = DocumentCore::from_bytes(data)?;
    if core.page_count() == 0 {
        return Err("측정할 쪽이 없습니다".into());
    }
    let mut trees = Measurement::default();
    let mut json = Measurement::default();
    #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
    let (renderer, mut raster) = (
        crate::renderer::skia::SkiaLayerRenderer::new(),
        Measurement::default(),
    );

    // 쪽별 시간의 합이 한 회차다. 같은 트리를 재사용하고 큰 산출물은 즉시 해제한다.
    for page in 0..core.page_count() {
        let tree = trees.record(|| {
            core.build_page_layer_tree_shared_with_profile(page, RenderProfile::Screen)
        })?;
        drop(json.record(|| tree.to_json()));
        #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
        drop(raster.record(|| renderer.render_pixels_with_options(&tree, Default::default()))?);
    }
    #[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
    let raster = Ok(raster);
    #[cfg(not(all(feature = "native-skia", not(target_arch = "wasm32"))))]
    let raster = Err(Unavailable::NativeSkiaDisabled);
    Ok((trees, json, raster))
}

#[cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]
fn direct_pdf(data: &[u8]) -> BenchResult<Timing> {
    use crate::renderer::pdf::DirectPdfFailureStage;

    let core = DocumentCore::from_bytes(data)?;
    let pages: Vec<_> = (0..core.page_count()).collect();
    let mut timing = Measurement::default();
    match timing.record(|| {
        core.render_pages_pdf_direct_native_with_diagnostics(
            &pages,
            RenderProfile::Print,
            &Default::default(),
        )
    }) {
        Ok(_pdf) => Ok(Ok(timing)),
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
        for (paragraph, para) in body.paragraphs.iter().enumerate() {
            // #10231은 글자 위치만으로 편집할 수 있는 문단을 측정한다.
            // 편집기가 인라인 개체 앞뒤를 구분해도 벤치의 비교 대상은 유지한다.
            if para.controls.iter().any(Control::is_logical_inline) {
                continue;
            }
            let position = NativeTextPosition {
                section: section as u32,
                paragraph: paragraph as u32,
                scalar_offset: 0,
                cell_path: Vec::new(),
                inline_affinity: 0,
            };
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
    let mut timing = Measurement::default();
    let result = timing.record(|| core.native_hit_test(caret.page, caret.x, y));
    match result {
        Ok(hit) => {
            core.validate_native_text_position(&hit.position)?;
            Ok(Ok(timing))
        }
        Err(NativeInteractionError::Unsupported(_)) => Ok(Err(Unavailable::UnsupportedHit)),
        Err(error) => Err(error.into()),
    }
}

fn insert_text(core: &mut DocumentCore, position: &NativeTextPosition) -> BenchResult<Measurement> {
    let section = position.section as usize;
    let paragraph = position.paragraph as usize;
    let before = core.document().sections[section].paragraphs[paragraph]
        .text
        .clone();
    let mut timing = Measurement::default();
    let _result = timing.record(|| core.insert_text_native(section, paragraph, 0, "가"))?;
    let after = &core.document().sections[section].paragraphs[paragraph].text;
    if after.strip_prefix('가') != Some(before.as_str()) {
        return Err("본문 한 글자 삽입 결과가 일치하지 않습니다".into());
    }
    Ok(timing)
}
