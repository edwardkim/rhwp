//! PDF 가져오기 분리 변환 모듈 (#11307 R1).
//!
//! 본편 `rhwp_bg.wasm` 은 파서 export 표면(`pdf-import-wasm-surface`)을 끄고
//! 배포된다. 이 cdylib 이 그 표면 — `PdfImportRequest` 와
//! `getPdfImportPolicyWithOptions` (rhwp::pdf_wasm) — 을 단독으로 내보내며,
//! Worker(rhwp-shared/pdf/import-worker.js)가 PDF 가져오기 시점에만 lazy 로드한다.
//! 변환 결과는 HWPX 바이트로 본편 엔진의 일반 열기 경로에 중계된다.

// cdylib 링크가 rhwp 의 #[wasm_bindgen] export 를 보존하도록 명시적으로 끌어온다.
// native(workspace 전체 빌드·clippy)에서는 wasm 표면이 없으므로 빈 lib 로 컴파일된다.
#[cfg(target_arch = "wasm32")]
pub use rhwp::pdf_wasm::PdfImportRequest;
