//! Checks missing serif and sans faces through the Native CLI's public font supply.

#![cfg(not(target_arch = "wasm32"))]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use rhwp::renderer::native_webfonts::decode_font;
use rhwp::DocumentCore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const MISSING_SERIF: &str = "RHWP Missing 명조 9397";
const MISSING_SANS: &str = "RHWP Missing Face 9397";
const SERIF_POSTSCRIPT: &str = "NotoSerifKRExtraLight-Regular";
const SANS_POSTSCRIPT: &str = "NotoSansKR-Regular";
const SERIF_SOURCE: &[u8] = include_bytes!("../../assets/fonts/NotoSerifKR-Regular.woff2");
const SERIF_URL: &str = "https://cdn.jsdelivr.net/gh/edwardkim/rhwp@7d06d5c706f1d89f1662e739abf2b1b25d2a98e4/assets/fonts/NotoSerifKR-Regular.woff2";

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("rhwp-9397-{}-{timestamp}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn document(&self, name: &str, face: &str, substitute: Option<&str>) -> PathBuf {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        let mut document = core.document().clone();
        for font in document.doc_info.font_faces.iter_mut().flatten() {
            font.name = face.into();
            font.is_embedded = false;
            // HFT declarations skip the separate missing TrueType policy.
            font.alt_type = 2;
            font.subst_font = substitute.map(|face| rhwp::model::style::SubstFont {
                face: face.into(),
                font_type: 1,
                ..Default::default()
            });
        }
        core.set_document(document);
        core.insert_text_native(0, 0, 0, &"가나다 ABC 123 ".repeat(32))
            .unwrap();
        let path = self.0.join(format!("{name}.hwpx"));
        std::fs::write(&path, core.export_hwpx_native().unwrap()).unwrap();
        path
    }

    fn export(&self, format: &str, document: &Path, cache: &Path, args: &[&Path]) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_rhwp"))
            .current_dir(&self.0)
            .env_remove("RHWP_FONT_PATH")
            .env("RHWP_WEBFONT_OFFLINE", "1")
            .env("RHWP_WEBFONT_CACHE", cache)
            .arg(format!("export-{format}"))
            .arg("--json")
            .arg(document)
            .arg("-o")
            .arg(self.0.join(if format == "pdf" { "out.pdf" } else { "svg" }))
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// The layer SVG may emit one text element per positioned glyph. Reconstruct
// the visible lines to check the exported family and wrapping together.
fn svg_lines(report: &Value, expected_family: &str) -> Vec<String> {
    let path = report["pages"][0]["path"].as_str().unwrap();
    let xml = std::fs::read_to_string(path).unwrap();
    let svg = roxmltree::Document::parse(&xml).unwrap();
    let mut lines: Vec<String> = Vec::new();
    let mut last_y = None;
    for run in svg.descendants().filter(|node| node.has_tag_name("text")) {
        let text = run.text().unwrap_or_default();
        if text.is_empty() {
            continue;
        }
        let family = run.attribute("font-family").unwrap();
        assert_eq!(
            family.split(',').next().unwrap().trim_matches('\''),
            expected_family
        );
        let y = run.attribute("y").expect("positioned text baseline");
        if last_y != Some(y) {
            lines.push(String::new());
            last_y = Some(y);
        }
        lines.last_mut().unwrap().push_str(text);
    }
    assert!(lines.len() > 1, "expected a wrapped paragraph");
    lines
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn missing_serif_uses_a_pinned_serif_program_and_keeps_font_selection_precedence() {
    let work = Scratch::new();
    let cache = work.0.join("cache");
    let empty_cache = work.0.join("empty-cache");
    let folder = cache.join(sha256(SERIF_URL.as_bytes()));
    std::fs::create_dir_all(&folder).unwrap();
    let serif_bytes = decode_font(SERIF_SOURCE).unwrap();
    let serif_font = folder.join("font.otf");
    std::fs::write(&serif_font, &serif_bytes).unwrap();
    let receipt = json!({
        "url": SERIF_URL,
        "sourceSha256": sha256(SERIF_SOURCE),
        "nativeSha256": sha256(&serif_bytes),
        "nativeBytes": serif_bytes.len(),
    });
    std::fs::write(
        folder.join("resource.json"),
        serde_json::to_vec(&receipt).unwrap(),
    )
    .unwrap();

    let sans_font =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("ttfs/opensource/NotoSansKR-Regular.ttf");
    let font_path = Path::new("--font-path");
    let sans_dir = work.0.join("sans");
    std::fs::create_dir(&sans_dir).unwrap();
    std::fs::copy(&sans_font, sans_dir.join("NotoSansKR-Regular.ttf")).unwrap();
    let fonts = [font_path, &folder, font_path, &sans_dir];
    let serif = work.document("missing-serif", MISSING_SERIF, None);
    let report = work.export("svg", &serif, &empty_cache, &fonts);
    let supply = &report["nativeFontSupply"];
    assert_eq!(supply["mappings"][MISSING_SERIF], SERIF_POSTSCRIPT);
    assert_eq!(
        report["fontEnvironment"]["substitutions"][MISSING_SERIF],
        SERIF_POSTSCRIPT
    );
    assert_eq!(supply["genericFallbacks"], json!([MISSING_SERIF]));
    assert_eq!(supply["paths"], json!([]));

    let fallback_lines = svg_lines(&report, SERIF_POSTSCRIPT);
    // The SVG resolver accepts PostScript names, whereas PDF embedding queries
    // CSS family names. Verify that the PDF actually contains the selected font.
    let pdf_report = work.export("pdf", &serif, &empty_cache, &fonts);
    let pdf = std::fs::read(pdf_report["output"].as_str().unwrap()).unwrap();
    let base_font = format!("+{SERIF_POSTSCRIPT}");
    assert!(pdf.split(|byte| *byte == b'\n').any(|line| {
        let line = line.trim_ascii();
        line.starts_with(b"/BaseFont /") && line.ends_with(base_font.as_bytes())
    }));
    assert!(pdf
        .windows(b"/FontFile2 ".len())
        .any(|w| w == b"/FontFile2 "));

    let explicit_serif = work.0.join("explicit-serif.json");
    std::fs::write(
        &explicit_serif,
        json!({
            "id": "explicit-serif-9397",
            "preserveSourceMetrics": true,
            "substitutions": { (MISSING_SERIF): SERIF_POSTSCRIPT },
        })
        .to_string(),
    )
    .unwrap();
    let explicit_report = work.export(
        "svg",
        &serif,
        &empty_cache,
        &[
            font_path,
            &folder,
            Path::new("--font-environment"),
            &explicit_serif,
        ],
    );
    assert_eq!(
        fallback_lines,
        svg_lines(&explicit_report, SERIF_POSTSCRIPT)
    );

    let sans = work.document("missing-sans", MISSING_SANS, None);
    let supply = &work.export("svg", &sans, &empty_cache, &fonts)["nativeFontSupply"];
    assert_eq!(supply["mappings"][MISSING_SANS], SANS_POSTSCRIPT);
    assert_eq!(supply["genericFallbacks"], json!([MISSING_SANS]));

    let installed = work.document("installed", SERIF_POSTSCRIPT, None);
    let supply = &work.export("svg", &installed, &empty_cache, &fonts)["nativeFontSupply"];
    assert_eq!(supply["mappings"], json!({}));
    assert_eq!(supply["genericFallbacks"], json!([]));

    let declared = work.document("declared", MISSING_SERIF, Some(SANS_POSTSCRIPT));
    let supply = &work.export("svg", &declared, &empty_cache, &fonts)["nativeFontSupply"];
    assert_eq!(supply["mappings"], json!({}));
    assert_eq!(supply["genericFallbacks"], json!([]));

    let exact = work.document("registry", "HY신명조", None);
    let supply = &work.export("svg", &exact, &cache, &[])["nativeFontSupply"];
    assert_eq!(supply["genericFallbacks"], json!([]));
    // A licensed installation of the original still takes precedence.
    if !supply["mappings"]["HY신명조"].is_null() {
        assert_eq!(supply["mappings"]["HY신명조"], SERIF_POSTSCRIPT);
        assert_eq!(supply["webFonts"][SERIF_POSTSCRIPT], SERIF_URL);
        assert_eq!(supply["resources"][0], receipt);
    } else {
        assert_eq!(supply["unavailable"], json!([]));
    }

    let environment = work.0.join("font-environment.json");
    std::fs::write(
        &environment,
        json!({
            "id": "explicit-9397",
            "substitutions": { (MISSING_SERIF): SANS_POSTSCRIPT },
        })
        .to_string(),
    )
    .unwrap();
    let report = work.export(
        "svg",
        &serif,
        &empty_cache,
        &[
            font_path,
            &sans_dir,
            Path::new("--font-environment"),
            &environment,
        ],
    );
    assert!(report.get("nativeFontSupply").is_none());
    assert_eq!(
        report["fontEnvironment"]["substitutions"][MISSING_SERIF],
        SANS_POSTSCRIPT
    );
}
