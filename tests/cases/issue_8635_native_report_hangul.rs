//! #8635: re-exported Hancom 2020 Print word bounds on the real 195-page HWP.
//! The probes contain only Hangul. Numbers, brackets, and table rules which
//! still painted in the original report cannot satisfy them.

#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::{paint::RenderProfile, DocumentCore};
use std::path::Path;

#[test]
fn body_hangul_is_visible_in_the_report_appendix() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Fontconfig initializes once per process. Isolate this Linux probe from the
    // suite and from installed fonts which would otherwise mask missing glyphs.
    #[cfg(target_os = "linux")]
    {
        let config = root.join("tests/fixtures/issue_8635/no-system-fonts.conf");
        if std::env::var_os("FONTCONFIG_FILE").as_deref() != Some(config.as_os_str()) {
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("body_hangul_is_visible_in_the_report_appendix")
                .env("FONTCONFIG_FILE", config)
                .status()
                .unwrap();
            assert!(status.success());
            return;
        }
    }
    let input = root.join("mydocs/pr/assets/planet6897_20261106/pr8642/report-628-original.hwp");
    let mut doc = DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap();
    doc.set_hangul2024_compat(false);
    assert_eq!(doc.page_count(), 195);

    // Hancom PDF 1.3.0.550, at 96 DPI: first matching word's tight glyph
    // bounds, with its count of pixels below gray 150. A broad lower bound
    // permits font substitution and antialiasing while detecting missing ink.
    let fonts = [root.join("ttfs/opensource")];
    for (page, word, [x0, y0, x1, y1], print_ink) in [
        (171, "보험계약자의", [384, 301, 461, 313], 220),
        (174, "납입최고기간까지의", [167, 261, 284, 273], 290),
        (193, "증액일시납보험료가", [153, 331, 272, 343], 328),
        (195, "해약환급금으로", [565, 365, 659, 377], 251),
    ] {
        let pixels = doc
            .render_page_pixels_native_at_width(page - 1, 794, RenderProfile::Print, &fonts)
            .unwrap();
        let mut dark = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let offset = y * pixels.stride + x * 4;
                let rgba = &pixels.bytes[offset..offset + 4];
                if rgba[3] > 200 && rgba[..3].iter().all(|channel| *channel < 150) {
                    dark += 1;
                }
            }
        }
        assert!(
            dark >= print_ink / 4,
            "page {page}, {word}: only {dark} dark pixels (Print {print_ink})"
        );
    }
}
