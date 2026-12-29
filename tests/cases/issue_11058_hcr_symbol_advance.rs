//! 관계형·고정형 회귀. 함초롬 일반·굵은 글꼴의 hmtx와 위촉장 자간을 함께 검증한다.
//! 주석 갱신 2026-12-30 04:38 KST. 직전 파일 변경 2026-12-30 04:33:25 KST
//! `a6599237638768e629828903cf71d376d380ad98`.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! 21809989 1쪽 100.00 / 99.88 (최저 100.00 / 99.88).
//! 근거 mydocs/pr/assets/oldest_20261230/11058/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/11058.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::font_metrics_data::find_metric;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

#[test]
fn issue_11058_hcr_symbol_advances_are_not_all_full_width() {
    for family in ["HCR Batang", "HCR Dotum"] {
        for bold in [false, true] {
            let font = find_metric(family, bold, false).unwrap().metric;
            for ch in "○●□ⓐ→㎏".chars() {
                assert_eq!(font.get_width(ch), Some(970), "{family} bold={bold} {ch}");
            }
            // ㊞은 바탕 1000, 돋움 970이다. 바탕에서만 공통 폭 적용을 배제한다.
            if family == "HCR Batang" {
                assert_ne!(font.get_width('㊞'), Some(970), "bold={bold}");
            }
            for ch in "☜☞".chars() {
                assert_ne!(font.get_width(ch), Some(970), "{family} bold={bold} {ch}");
            }
        }
    }
}

#[test]
fn issue_11058_circles_fit_on_the_same_line() {
    fn collect(n: &RenderNode, lines: &mut Vec<f64>) {
        if let RenderNodeType::TextRun(run) = &n.node_type {
            for _ in run.text.matches('○') {
                lines.push(n.bbox.y);
            }
        }
        for child in &n.children {
            collect(child, lines);
        }
    }
    let bytes = std::fs::read("samples/issue11058/21809989.hwp").unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(doc.page_count(), 1);
    let mut lines = Vec::new();
    collect(&doc.build_page_render_tree(0).unwrap().root, &mut lines);
    assert_eq!(lines.len(), 3);
    assert!(lines.iter().all(|y| (y - lines[0]).abs() < 1.0));
}

#[test]
fn mapped_symbol_keeps_its_source_advance_when_display_glyph_is_available() {
    use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
    use rhwp::renderer::TextStyle;
    // 한컴의 비공백 전진은 4 HU 단위로 반올림한다. 편람의 10pt와
    // 반각이 정확히 두 장치 단위 사이에 놓이는 15pt를 함께 확인한다.
    for (pt, symbol_hu, literal_hu) in [(10.0, 500.0, 972.0), (15.0, 752.0, 1456.0)] {
        let style = TextStyle {
            font_family: "KoPub돋움체 Light, HCR Dotum".into(),
            font_size: pt * 96.0 / 72.0,
            hangul2024_layout: true,
            source_font_is_ttf: true,
            ..Default::default()
        };
        let width_hu = |s| EmbeddedTextMeasurer.compute_char_positions(s, &style)[1] * 75.0;
        // 편람 225쪽의 원문 기호는 한컴바탕 500/1000em, 직접 입력한 ►는 함초롬 970/1000em.
        for (text, expected) in [("\u{F02FC}", symbol_hu), ("►", literal_hu)] {
            let measured = width_hu(text);
            assert!(
                (measured - expected).abs() < 1e-6,
                "{pt}pt {text:?} {measured} HU"
            );
        }
    }
}
