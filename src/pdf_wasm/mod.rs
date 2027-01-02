//! PDF 가져오기의 wasm 표면 (#11307 R1).
//!
//! 본편 번들(`wasm-api`)과 분리 변환 모듈(`rhwp-pdf-wasm`)이 공유한다.
//! 파서 진입 export(`PdfImportRequest`)는 `pdf-import-wasm-surface` 에서만
//! 컴파일된다 — 이 export 가 링커 DCE 의 루트라서, 본편 번들은 이 기능을 꺼서
//! PDF 파서·코덱 본체를 산출물에서 들어낸다. 옵션·정책 해석(`options`)은
//! 본편의 정책 조회(`getPdfImportPolicyWithOptions`)도 쓰므로 양쪽에서 컴파일된다.

pub(crate) mod options;
#[cfg(feature = "pdf-import-wasm-surface")]
mod request;
#[cfg(feature = "pdf-import-wasm-surface")]
pub use request::PdfImportRequest;
