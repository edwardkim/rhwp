//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). KoPub 글꼴에 없는 U+2024의 공급 글꼴과 폭을 검사한다 (#11242).
//! 주석 갱신: 2026-12-31 18:06 KST (새 파일)
//! 측정: 2026-12-31, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `kopub-missing-leader.hwpx`(전체 1쪽) 전쪽 최저 100.00 / 100.00 (수정 전 Native 98.27)
//!
//! 증거: `mydocs/pr/assets/issue_11241/`
//!
//! 견본은 KoPub돋움체·바탕체의 Light/Medium/Bold 여섯 줄이다. 기준 PDF는 한/글 2020(11.0.0.9172)으로
//! Print했다. 인쇄본은 여섯 줄의 점 열두 개를 모두 Haansoft Batang으로 그리고, 15pt에서 3.51px 전진한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;

const LEADER: &str = "\u{2024}";

#[test]
fn issue_11242_kopub_leader_uses_the_printed_supplier_and_advance() {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11242/kopub-missing-leader.hwpx");
    let core = DocumentCore::from_bytes(&std::fs::read(input).expect("견본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), 1, "한/글 2020 Print 전체 쪽수");
    let svg = core.render_page_svg_native(0).expect("SVG");
    let doc = roxmltree::Document::parse(&svg).expect("XML");
    let glyphs: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| {
            let number = |name| node.attribute(name)?.parse::<f64>().ok();
            Some((
                node.text()?,
                number("x")?,
                number("y")?,
                node.attribute("font-family")?,
                number("font-size")?,
            ))
        })
        .collect();

    // 인쇄본의 점과 다음 글자의 원점: 돋움체 세 줄, 바탕체 세 줄.
    let dotum = [(339.3, 342.9), (457.4, 460.9)];
    let batang = [(349.6, 353.1), (475.3, 478.8)];
    let printed: Vec<_> = [dotum, dotum, dotum, batang, batang, batang].concat();
    let dots: Vec<_> = glyphs
        .windows(2)
        .filter(|pair| pair[0].0 == LEADER)
        .collect();
    assert_eq!(dots.len(), printed.len(), "점의 누락·중복");
    for (at, (pair, (dot_x, next_x))) in dots.into_iter().zip(printed).enumerate() {
        let (dot, next) = (&pair[0], &pair[1]);
        assert_eq!(next.0, if at % 2 == 0 { "신" } else { "개" });
        assert_eq!(dot.2, next.2, "같은 줄");
        assert!(
            next.3.contains("KoPub"),
            "다음 글자는 원래 글꼴: {}",
            next.3
        );
        assert!(
            dot.3
                .trim_start_matches(['\'', '"'])
                .starts_with("Haansoft Batang"),
            "{at}: 점을 그리는 글꼴 {}",
            dot.3
        );
        // Haansoft Batang의 점 폭은 0.176em, 수정 전에 고르던 함초롬바탕은 0.289em이다.
        let advance = (next.1 - dot.1) / dot.4;
        assert!(
            (0.15..0.20).contains(&advance),
            "{at}: 점의 전진 {advance}em"
        );
        for (actual, printed) in [(dot.1, dot_x), (next.1, next_x)] {
            assert!(
                (actual - printed).abs() <= 2.0,
                "{at}: {actual} (인쇄본 {printed})"
            );
        }
    }
}
