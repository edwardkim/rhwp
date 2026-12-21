//! 관계형: IR 동일성 검사와 그림 자산의 무결성은 따로 판정한다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use std::process::Command;

fn export_report(name: &str) -> serde_json::Value {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10323")
        .join(name);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "rhwp-picture-assets-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).expect("temporary directory");
    let output = dir.join("result.hwpx");
    let binary = std::env::var("CARGO_BIN_EXE_rhwp")
        .unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_owned());
    let result = Command::new(binary)
        .arg("export-hwpx")
        .arg(input)
        .arg(&output)
        .args(["--verify", "--json"])
        .output()
        .expect("export-hwpx");
    std::fs::remove_file(output).expect("remove exported fixture");
    std::fs::remove_dir(dir).expect("remove temporary directory");
    assert!(result.status.success(), "{:?}", result);
    serde_json::from_slice(&result.stdout).expect("JSON result")
}

#[test]
fn intact_picture_reference_resolves_to_zip_asset() {
    let report = export_report("intact.hwp");
    assert_eq!(report["verify"]["identical"], true);
    assert_eq!(report["imageAssets"]["embeddedReferences"], 1);
    assert_eq!(
        report["imageAssets"]["unresolvedReferences"],
        serde_json::json!([])
    );
}

#[test]
fn preexisting_missing_picture_is_reported_separately_from_ir_equality() {
    let report = export_report("missing.hwp");
    assert_eq!(report["verify"]["identical"], true);
    assert_eq!(report["imageAssets"]["embeddedReferences"], 0);
    assert_eq!(report["imageAssets"]["externalReferences"], 0);
    assert_eq!(
        report["imageAssets"]["unresolvedReferences"],
        serde_json::json!(["image1"])
    );
}

#[test]
fn linked_picture_is_not_an_embedded_asset_failure() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwp3-sample10.hwp");
    let bytes = std::fs::read(input).expect("linked HWP3 fixture");
    let core = rhwp::DocumentCore::from_bytes(&bytes).expect("open fixture");
    let hwpx = core.export_hwpx_native().expect("export fixture");
    let report = rhwp::serializer::hwpx::package_check::check_picture_assets(&hwpx)
        .expect("picture asset report");
    assert!(report.external_references > 0);
    assert!(report.unresolved_references.is_empty(), "{:?}", report);
}
