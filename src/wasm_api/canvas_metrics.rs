use super::HwpDocument;
use crate::renderer::supplemental_metrics::{MetricBackend, MetricContext};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl HwpDocument {
    #[wasm_bindgen(js_name = collectCanvasMetricRequests)]
    pub fn collect_canvas_metric_requests_js(
        &mut self,
        document: u32,
        fonts: u32,
    ) -> Result<String, JsValue> {
        let batch = self
            .collect_canvas_metric_requests(MetricContext {
                document_generation: document.into(),
                font_generation: fonts.into(),
                backend: MetricBackend::Canvas2d,
            })
            .map_err(|e| JsValue::from_str(&format!("Canvas metrics: {e:?}")))?;
        serde_json::to_string(&batch).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = canvasMetricsCoverBodyParagraph)]
    pub fn canvas_metrics_cover_body_paragraph_js(
        &self,
        document: u32,
        fonts: u32,
        section: u32,
        paragraph: u32,
    ) -> bool {
        self.canvas_metrics_cover_body_paragraph(
            MetricContext {
                document_generation: document.into(),
                font_generation: fonts.into(),
                backend: MetricBackend::Canvas2d,
            },
            section as usize,
            paragraph as usize,
        )
    }

    #[wasm_bindgen(js_name = registerCanvasMetricReplies)]
    pub fn register_canvas_metric_replies_js(
        &mut self,
        document: u32,
        fonts: u32,
        revision: f64,
        json: &str,
    ) -> Result<bool, JsValue> {
        if !revision.is_finite()
            || revision < 0.0
            || revision > 9_007_199_254_740_991.0
            || revision.fract() != 0.0
            || json.len() > 8 * 1024 * 1024
        {
            return Err(JsValue::from_str("Invalid Canvas metric reply envelope"));
        }
        let replies = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("Canvas metrics: {e}")))?;
        self.register_canvas_metric_replies(
            MetricContext {
                document_generation: document.into(),
                font_generation: fonts.into(),
                backend: MetricBackend::Canvas2d,
            },
            revision as u64,
            replies,
        )
        .map_err(|e| JsValue::from_str(&format!("Canvas metrics: {e:?}")))
    }

    #[wasm_bindgen(js_name = selectCanvasMetrics)]
    pub fn select_canvas_metrics_js(&mut self, enabled: bool) -> Result<bool, JsValue> {
        self.select_canvas_metrics(enabled)
            .map_err(|e| JsValue::from_str(&format!("Canvas metrics: {e:?}")))
    }

    #[wasm_bindgen(js_name = canvasMetricsActive)]
    pub fn canvas_metrics_active_js(&self) -> bool {
        self.canvas_metrics_active()
    }

    /// A hit or control query depends on a complete layout and the current document.
    /// Never reuse its result across edits in a batch or partial pagination.
    #[wasm_bindgen(js_name = getScreenQueryRevision)]
    pub fn get_screen_query_revision_js(&self, page: u32) -> Option<String> {
        if self.batch_mode
            || self.viewport_layout.is_some()
            || self.deferred_pagination_descriptor.is_some()
            || self.page_tree_cache.borrow().get(page as usize).is_none()
        {
            return None;
        }
        Some(self.page_generation(page).to_string())
    }

    /// Opaque identity of the currently cached source-keyed Screen JSON, if any.
    /// A missing identity always requires a fresh read.
    #[wasm_bindgen(js_name = getScreenLayerTreeRevision)]
    pub fn get_screen_layer_tree_revision_js(
        &self,
        page: u32,
        omit_font_bytes: bool,
    ) -> Option<String> {
        self.screen_layer_tree_serial(page, omit_font_bytes)
            .map(|value| value.to_string())
    }

    /// Screen replay can recover exact source bytes by key. Other profiles
    /// and the existing getCanvasPageLayerTree keep the inline contract.
    #[wasm_bindgen(js_name = getCanvasScreenLayerTreeByKey)]
    pub fn get_canvas_screen_layer_tree_by_key_js(
        &self,
        page: u32,
        omit_font_bytes: bool,
    ) -> Result<String, JsValue> {
        self.get_canvas_page_layer_tree_with_options_native(
            page,
            crate::paint::RenderProfile::Screen,
            crate::paint::LayerJsonOptions {
                omit_image_bytes: true,
                omit_font_bytes,
            },
        )
        .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = getCanvasPageLayerTree)]
    pub fn get_canvas_page_layer_tree_js(
        &self,
        page: u32,
        profile: &str,
        omit_font_bytes: bool,
    ) -> Result<String, JsValue> {
        let profile = crate::paint::RenderProfile::parse(profile)
            .ok_or_else(|| JsValue::from_str("Invalid render profile"))?;
        self.get_canvas_page_layer_tree_with_options_native(
            page,
            profile,
            crate::paint::LayerJsonOptions {
                omit_image_bytes: false,
                omit_font_bytes,
            },
        )
        .map_err(JsValue::from)
    }
}

#[wasm_bindgen]
impl HwpDocument {
    /// 같은 문서의 화면 무효화를 0부터 시작하는 쪽 번호로 반환한다. 첫 조회나
    /// 변경 이력이 끊긴 경우 full이 참이다. 문서 교체·쪽 수·글꼴은 별도로 확인한다.
    #[wasm_bindgen(js_name = getScreenPageChanges)]
    pub fn get_screen_page_changes_js(&self, since: &str) -> String {
        // JS Number의 정밀도 손실 없이 부호 없는 십진 문자열로만 왕복한다.
        let since = if since.bytes().all(|b| b.is_ascii_digit()) {
            since.parse().ok()
        } else {
            None
        };
        serde_json::to_string(&self.screen_page_changes(since))
            .expect("screen page changes contain only a decimal string, integers and a boolean")
    }
}
