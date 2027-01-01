//! One disposable Worker request retains its import budget through first save.
//! #11307 R1: 본편 wasm_api 에서 이동했다 — `HwpDocument` 대신 `DocumentCore` 를
//! 직접 보유해, 편집기 API 없이 분리 변환 모듈(rhwp-pdf-wasm)에서도 컴파일된다.
use super::options as pdf_import;
use crate::parser::pdf::{PdfImportOptions, PdfImportPolicy, PdfImportProfile};
use crate::pdf_runtime::PdfTransferLimits;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

type PdfImportInput = JsValue;

/// 분리 변환 모듈에서 Worker 가 본편의 `HwpDocument.getPdfImportPolicyWithOptions`
/// 대신 호출하는 자유 함수. 같은 옵션 해석기를 공유한다.
#[wasm_bindgen(js_name = getPdfImportPolicyWithOptions)]
pub fn get_pdf_import_policy_with_options(options: JsValue) -> Result<String, JsValue> {
    let (_, policy, _) = pdf_import::options(options)?;
    Ok(serde_json::to_string(&policy).expect("PDF policy is serializable"))
}

#[wasm_bindgen]
pub struct PdfImportRequest {
    session: crate::PdfImportSession,
    document: Option<crate::document_core::DocumentCore>,
    options: Option<PdfImportOptions>,
    policy: PdfImportPolicy,
    reserved_input: Option<usize>,
    limits: PdfTransferLimits,
}

#[wasm_bindgen]
impl PdfImportRequest {
    #[wasm_bindgen(js_name = importPdf)]
    pub fn import_pdf(
        data: &PdfImportInput,
        options: JsValue,
    ) -> Result<PdfImportRequest, JsValue> {
        let mut request = Self::prepare(options)?;
        request.open(data)?;
        Ok(request)
    }

    /// Construct the request before its owner makes the private transfer copy.
    #[wasm_bindgen(js_name = prepare)]
    pub fn prepare(options: JsValue) -> Result<PdfImportRequest, JsValue> {
        let (options, policy, profile) = pdf_import::options(options)?;
        Ok(Self {
            session: crate::PdfImportSession::new(policy)?,
            document: None,
            options: Some(options),
            policy,
            reserved_input: None,
            limits: match profile {
                PdfImportProfile::Standard => PdfTransferLimits::standard(),
                PdfImportProfile::Constrained => PdfTransferLimits::constrained(),
            },
        })
    }

    #[wasm_bindgen(js_name = reserveInput)]
    pub fn reserve_input(&mut self, length: u32) -> Result<(), JsValue> {
        if self.options.is_none()
            || self.reserved_input.is_some()
            || length as usize > self.policy.max_input_bytes()
        {
            return Err(JsValue::from_str(
                "PDF_RESOURCE_POLICY: invalid input reservation",
            ));
        }
        self.session.reserve_transfer(length as usize)?;
        self.reserved_input = Some(length as usize);
        Ok(())
    }

    #[wasm_bindgen(js_name = open)]
    pub fn open(&mut self, data: &PdfImportInput) -> Result<(), JsValue> {
        self.open_with_progress(data, None)
    }

    /// Notify the Worker synchronously at actual page boundaries, without polling.
    #[wasm_bindgen(js_name = openWithProgress)]
    pub fn open_with_progress(
        &mut self,
        data: &PdfImportInput,
        progress: Option<js_sys::Function>,
    ) -> Result<(), JsValue> {
        let options = self
            .options
            .take()
            .ok_or_else(|| JsValue::from_str("PDF_IMPORT_SESSION: request already started"))?;
        if let Some(length) = self.reserved_input {
            if data
                .dyn_ref::<js_sys::Uint8Array>()
                .map(|v| v.length() as usize)
                != Some(length)
            {
                return Err(JsValue::from_str(
                    "PDF_INVALID_INPUT: reserved view length changed",
                ));
            }
        }
        let data = pdf_import::copy_input(data, &self.policy, &mut self.session)?;
        let core = self
            .session
            .open_with_progress(&data, &options, &mut |update| {
                if let Some(callback) = &progress {
                    callback
                        .call4(
                            &JsValue::NULL,
                            &JsValue::from_f64(update.source_page as f64),
                            &JsValue::from_f64(update.source_page_count as f64),
                            &JsValue::from_f64(update.completed_pages as f64),
                            &JsValue::from_f64(update.total_pages as f64),
                        )
                        .map_err(|_| crate::parser::pdf::PdfImportError {
                            code: "PDF_PROGRESS_FAILED",
                            message: "page progress callback failed",
                            diagnostics: None,
                        })?;
                }
                Ok(())
            })?;
        self.document = Some(core);
        Ok(())
    }

    #[wasm_bindgen(js_name = getTransferLimits)]
    pub fn get_transfer_limits(&self) -> String {
        serde_json::to_string(&self.limits).expect("fixed transfer limits")
    }

    #[wasm_bindgen(js_name = remainingDecodedBytes)]
    pub fn remaining_decoded_bytes(&self) -> f64 {
        self.policy
            .backend
            .decoded_bytes
            .saturating_sub(self.session.resource_usage().decoded_bytes)
            .min(9_007_199_254_740_991) as f64
    }

    /// Count and reserve response backing before allocation, using the same
    /// cumulative request as parsing, Core construction and first serialization.
    #[wasm_bindgen(js_name = reserveResponseCopy)]
    pub fn reserve_response_copy(&mut self, bytes: u32) -> Result<(), JsValue> {
        self.session
            .reserve_transfer(bytes as usize)
            .map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = inspect)]
    pub fn inspect(&mut self) -> Result<String, JsValue> {
        let document = self
            .document
            .as_ref()
            .ok_or_else(|| JsValue::from_str("PDF_NO_DOCUMENT"))?;
        let bytes = self
            .session
            .diagnostics_json(document, self.limits.diagnostics_bytes)?;
        let text = String::from_utf8(bytes)
            .map_err(|_| JsValue::from_str("PDF_WORKER_PROTOCOL: invalid response encoding"))?;
        self.session
            .reserve_transfer(text.encode_utf16().count().saturating_mul(2))?;
        Ok(text)
    }

    #[wasm_bindgen(js_name = pageCount)]
    pub fn page_count(&self) -> u32 {
        self.document.as_ref().map_or(0, crate::document_core::DocumentCore::page_count)
    }

    #[cfg(feature = "pdf-import-wasm-preview")]
    #[wasm_bindgen(js_name = renderPageSvg)]
    pub fn render_page_svg(&mut self, page: u32) -> Result<String, JsValue> {
        self.render_page_svg_limited(page, self.limits.output_bytes as u32)
    }

    #[cfg(feature = "pdf-import-wasm-preview")]
    #[wasm_bindgen(js_name = renderPageSvgLimited)]
    pub fn render_page_svg_limited(&mut self, page: u32, maximum: u32) -> Result<String, JsValue> {
        if maximum == 0 || maximum as usize > self.limits.output_bytes {
            return Err(JsValue::from_str(
                "PDF_RESOURCE_POLICY: invalid SVG byte limit",
            ));
        }
        let document = self
            .document
            .as_ref()
            .ok_or_else(|| JsValue::from_str("PDF_NO_DOCUMENT"))?;
        let text = self
            .session
            .render_page_svg(document, page, maximum as usize)?;
        self.session
            .reserve_transfer(text.encode_utf16().count().saturating_mul(2))?;
        Ok(text)
    }

    #[wasm_bindgen(js_name = exportDocument)]
    pub fn export_document(&mut self, format: &str, maximum: u32) -> Result<Vec<u8>, JsValue> {
        if maximum == 0 || maximum as usize > self.limits.output_bytes {
            return Err(JsValue::from_str(
                "PDF_RESOURCE_POLICY: invalid output byte limit",
            ));
        }
        let document = self
            .document
            .as_mut()
            .ok_or_else(|| JsValue::from_str("PDF_NO_DOCUMENT"))?;
        let result = match format {
            // 분리 변환 모듈은 hwpx 중계만 쓴다 — hwp(CFB) 직렬화기는 미리보기
            // 표면과 함께 본편 full 번들에만 링크된다(#11307 R1).
            #[cfg(feature = "pdf-import-wasm-preview")]
            "hwp" => self
                .session
                .export_hwp(document, maximum as usize),
            "hwpx" => self
                .session
                .export_hwpx(document, maximum as usize),
            _ => return Err(JsValue::from_str("PDF_EXPORT_FORMAT: expected hwp or hwpx")),
        };
        let bytes = result.map_err(JsValue::from)?;
        self.session.reserve_transfer(bytes.len())?;
        Ok(bytes)
    }
}
