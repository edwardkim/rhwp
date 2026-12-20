//! Whole sections outside the requested page range cannot survive extraction.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::DocumentCore;
use std::{path::Path, process::Command};

#[test]
fn extract_page_three_preserves_hwpx_and_drops_unselected_sections() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue2083_hide_fill_page.hwpx");
    let extracted =
        std::env::temp_dir().join(format!("rhwp-8342-{}-page3.hwpx", std::process::id()));
    let result = Command::new(env!("CARGO_BIN_EXE_rhwp"))
        .arg("extract-pages")
        .arg(input)
        .arg(&extracted)
        .args(["--from", "3", "--to", "3", "--json"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["sectionsBefore"], 3);
    assert_eq!(report["sectionsAfter"], 1);
    assert_eq!(report["pagesAfter"], 1);
    assert_eq!(report["outputFormat"], "hwpx");
    let bytes = std::fs::read(&extracted).unwrap();
    std::fs::remove_file(&extracted).unwrap();
    assert_eq!(
        rhwp::parser::detect_format(&bytes),
        rhwp::parser::FileFormat::Hwpx
    );
    let reopened = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(reopened.document().sections.len(), 1);
    assert_eq!(reopened.page_count(), 1);
}
