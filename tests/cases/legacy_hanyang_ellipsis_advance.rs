//! 독립 한컴 2020 Print 8쪽의 두 말줄임표는 앞 한글 음절과 같은 폭을 쓴다.
//! `pdf/exam_kor-hwp-2020.pdf`의 Type3 T6에서 <26>은 U+2026이며
//! HFT821의 /Widths와 CharProc 전진은 1000/1000em이다.

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::{
    font_environment::FontEnvironment,
    layout::{EmbeddedTextMeasurer, TextMeasurer},
    TextStyle,
};
use serde_json::Value;

fn assert_fullwidth_ellipses_with_display_fallback(sample: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let environment = FontEnvironment::from_json(
        r#"{
            "id": "exam-hft-display-fallback",
            "preserveSourceMetrics": true,
            "substitutions": {"한양신명조": "NotoSansKR-Regular"},
            "trueTypeFaces": ["NotoSansKR-Regular"]
        }"#,
    )
    .unwrap();
    let mut document =
        DocumentCore::from_bytes(&std::fs::read(root.join(sample)).unwrap()).unwrap();
    document.set_hangul2024_compat(false);
    document.set_font_environment(Some(environment)).unwrap();
    assert_eq!(document.page_count(), 20, "{sample}");
    let layout: Value =
        serde_json::from_str(&document.get_page_text_layout_native(7).unwrap()).unwrap();

    let mut prefix = Vec::new();
    for run in layout["runs"].as_array().unwrap() {
        if run["secIdx"].as_u64() != Some(0)
            || run["paraIdx"].as_u64() != Some(291)
            || run.get("cellIdx").is_some()
        {
            continue;
        }
        let start = run["charStart"].as_u64().unwrap() as usize;
        let x = run["x"].as_f64().unwrap();
        let y = run["y"].as_f64().unwrap();
        let text = run["text"].as_str().unwrap();
        if start == 2 {
            assert_eq!(run["fontFamily"], "NotoSansKR-Regular", "{sample}");
        }
        for (i, ch) in text.chars().take(5_usize.saturating_sub(start)).enumerate() {
            let dx = run["charX"][i].as_f64().unwrap();
            prefix.push((start + i, ch, x + dx, y));
        }
    }
    prefix.sort_by_key(|entry| entry.0);
    let text: String = prefix.iter().map(|entry| entry.1).collect();
    assert_eq!(text, "당신……,", "{sample}");
    for (i, entry) in prefix.iter().enumerate() {
        assert_eq!(entry.0, i, "{sample}: {prefix:?}");
        assert!((entry.3 - prefix[0].3).abs() < 0.2, "{sample}: {prefix:?}");
    }

    let hangul_advance = prefix[1].2 - prefix[0].2;
    assert!(hangul_advance > 0.0, "{sample}: {prefix:?}");
    for pair in prefix[2..].windows(2) {
        let ellipsis_advance = pair[1].2 - pair[0].2;
        assert!(
            (ellipsis_advance / hangul_advance - 1.0).abs() <= 0.03,
            "{sample}: ellipsis advance {ellipsis_advance:.2}px / Hangul advance {hangul_advance:.2}px"
        );
    }
}

#[test]
fn hwp_hft_ellipses_keep_the_fullwidth_advance_with_display_fallback() {
    assert_fullwidth_ellipses_with_display_fallback("samples/exam_kor.hwp");
}

#[test]
fn hwpx_hft_ellipses_keep_the_fullwidth_advance_with_display_fallback() {
    assert_fullwidth_ellipses_with_display_fallback("samples/hwpx/exam_kor.hwpx");
}

#[test]
fn malgun_truetype_ellipsis_keeps_its_own_narrower_advance() {
    let style = TextStyle {
        font_family: "Malgun Gothic".into(),
        source_font_is_ttf: true,
        font_metric_trusted: true,
        font_size: 20.0,
        ratio: 1.0,
        ..TextStyle::default()
    };
    let width = EmbeddedTextMeasurer.estimate_text_width("…", &style);
    // #8315의 독립 한컴 2024 Print 기호 슬롯 대조군은 약 0.747em을 쓴다.
    assert!((width / style.font_size - 0.747).abs() <= 0.02, "{width}");
}
