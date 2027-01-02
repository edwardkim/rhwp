//! 편집 산출물 재열기(PdfEditorReopen) — 본편 번들 전용 게이트.
//! 파서 요청 표면(PdfImportRequest)은 #11307 R1 에서 crate::pdf_wasm 으로 이동했다.
use super::{pdf_import, HwpDocument, PdfImportInput};
use crate::parser::pdf::{PdfImportOptions, PdfImportPolicy, PdfImportProfile};
use crate::pdf_runtime::PdfTransferLimits;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

/// A generated editor handoff has its own finite remaining-credit scope. Once
/// taken, the ordinary document and lazy assets own an independent lifetime.
#[wasm_bindgen]
pub struct PdfEditorReopen {
    document: Option<HwpDocument>,
    usage: pdf_oxide::import_limits::ImportBudgetSnapshot,
}

#[wasm_bindgen]
impl PdfEditorReopen {
    #[wasm_bindgen(js_name = open)]
    pub fn open(
        data: &PdfImportInput,
        options: JsValue,
        maximum: u32,
        remaining: f64,
        timeout_ms: f64,
    ) -> Result<PdfEditorReopen, JsValue> {
        let (_, mut policy, profile) = pdf_import::options(options)?;
        let limit = match profile {
            PdfImportProfile::Standard => PdfTransferLimits::standard(),
            PdfImportProfile::Constrained => PdfTransferLimits::constrained(),
        };
        if maximum == 0
            || maximum as usize > limit.output_bytes
            || !remaining.is_finite()
            || remaining.fract() != 0.0
            || remaining <= 0.0
            || remaining > 9_007_199_254_740_991.0
            || remaining as u64 > policy.backend.decoded_bytes
        {
            return Err(JsValue::from_str(
                "PDF_RESOURCE_POLICY: invalid editor reopen allowance",
            ));
        }
        if !timeout_ms.is_finite() || timeout_ms <= 0.0 || timeout_ms > 2_147_483_647.0 {
            return Err(JsValue::from_str(
                "PDF_IMPORT_TIMEOUT: editor reopen deadline expired",
            ));
        }
        policy.backend.decoded_bytes = remaining as u64;
        let performance =
            js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("performance"))?;
        let now: js_sys::Function =
            js_sys::Reflect::get(&performance, &JsValue::from_str("now"))?.dyn_into()?;
        // The closure captures only a timestamp; each check reads the current
        // realm's monotonic clock. Native import requests retain no JS callback.
        let start = now
            .call0(&performance)?
            .as_f64()
            .ok_or_else(|| JsValue::from_str("PDF_WORKER_PROTOCOL: no monotonic clock"))?;
        let deadline = start + timeout_ms;
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let mut session = crate::PdfImportSession::new_with_work_guard(policy, move || {
            if calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed) & 127 != 0 {
                return true;
            }
            let Ok(performance) =
                js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("performance"))
            else {
                return false;
            };
            let Ok(now) = js_sys::Reflect::get(&performance, &JsValue::from_str("now")) else {
                return false;
            };
            let Ok(now) = now.dyn_into::<js_sys::Function>() else {
                return false;
            };
            now.call0(&performance)
                .ok()
                .and_then(|v| v.as_f64())
                .is_some_and(|v| v < deadline)
        })?;
        let result = (|| -> Result<HwpDocument, JsValue> {
            let bytes = pdf_import::copy_input_limited(data, maximum as usize, &mut session)?;
            let core = session.reopen_hwpx_export(&bytes, maximum as usize)?;
            Ok(HwpDocument { core })
        })();
        if now
            .call0(&performance)?
            .as_f64()
            .is_none_or(|time| time >= deadline)
        {
            return Err(JsValue::from_str(
                "PDF_IMPORT_TIMEOUT: editor reopen deadline exceeded",
            ));
        }
        let document = result?;
        let usage = session.resource_usage();
        Ok(Self {
            document: Some(document),
            usage,
        })
    }

    #[wasm_bindgen(js_name = resourceUsage)]
    pub fn resource_usage(&self) -> String {
        serde_json::to_string(&self.usage).expect("fixed resource usage")
    }

    #[wasm_bindgen(js_name = takeDocument)]
    pub fn take_document(&mut self) -> Result<HwpDocument, JsValue> {
        self.document
            .take()
            .ok_or_else(|| JsValue::from_str("PDF_EDITOR_REOPEN: document already taken"))
    }
}
