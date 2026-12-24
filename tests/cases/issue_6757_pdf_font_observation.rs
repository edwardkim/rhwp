//! #6757 관계형 검사. 실제 PDF에 연결한 관측과 일반 출력의 바이트 동일성,
//! 불완전한 결합이나 지원하지 않는 백엔드에서 출력이 생기지 않는지 확인한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;
use sha2::{Digest, Sha256};
use std::{fs, process::Command};

#[test]
fn compatibility_font_observation_is_bound_to_the_written_pdf() {
    let dir = std::env::temp_dir().join(format!("rhwp-6757-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("plain.hwpx");
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가나다라").unwrap();
    fs::write(&source, doc.export_hwpx_native().unwrap()).unwrap();
    let bin =
        std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").into());
    let run = |args: &[&str]| {
        Command::new(&bin)
            .current_dir(&dir)
            .args(["export-pdf", "plain.hwpx", "--json"])
            .args(args)
            .output()
            .unwrap()
    };
    let read = |args: &[&str]| {
        let result = run(args);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap()
    };
    let prepare = read(&["--font-observation", "prepare"]);
    assert_eq!(prepare["fontObservation"]["stage"], "prepare");
    assert!(prepare["fontObservation"]["pdfSha256"].is_null());
    assert!(prepare["output"].is_null());
    assert!(!dir.join("output").exists());
    let normal = read(&["-o", "normal.pdf"]);
    assert!(normal.get("fontObservation").is_none());
    let final_result = read(&["--font-observation", "final", "-o", "final.pdf"]);
    let observation = &final_result["fontObservation"];
    let pdf = fs::read(dir.join("final.pdf")).unwrap();
    assert_eq!(pdf, fs::read(dir.join("normal.pdf")).unwrap());
    let hash = Sha256::digest(&pdf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(observation["pdfSha256"], hash);
    assert_eq!(observation["pages"], prepare["fontObservation"]["pages"]);
    let records = observation["pages"][0]["records"].as_array().unwrap();
    assert_eq!(records.len(), 4);
    for (record, ch) in records.iter().zip("가나다라".chars()) {
        assert_eq!(record["source"]["codePoint"], ch as u32);
        assert!(record["layoutMetric"]["widthSource"].is_string());
        assert_eq!(record["paint"]["programSha256"].as_str().unwrap().len(), 64);
        assert!(record["paint"]["faceIndex"].is_u64());
        assert!(record["paint"]["glyphId"].as_u64().unwrap() > 0);
    }
    for args in [
        &[
            "--backend",
            "direct",
            "--font-observation",
            "final",
            "-o",
            "invalid.pdf",
        ][..],
        &["--font-observation", "prepare", "-o", "invalid.pdf"][..],
    ] {
        let result = run(args);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(!dir.join("invalid.pdf").exists());
    }
    doc.insert_text_native(0, 0, 0, &"가".repeat(4097)).unwrap();
    doc.apply_char_format_native(0, 0, 0, 4101, r#"{"fontSize":100}"#)
        .unwrap();
    fs::write(&source, doc.export_hwpx_native().unwrap()).unwrap();
    let result = run(&["--font-observation", "final", "-o", "invalid.pdf"]);
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(!dir.join("invalid.pdf").exists());
    fs::remove_dir_all(dir).unwrap();
}
