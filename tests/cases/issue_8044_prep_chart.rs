//! 관계형과 고정형 검사 — PrEP 표본의 범례 위치·색상·쪽수.
//! 주석 갱신 2026-11-29T04:42:14+09:00.
//! 독립 한컴 Print PDF와 96 DPI·2px raw 실루엣을 비교했다.
//! 전 2쪽 Native 97.92% / fresh WASM 98.00%가 전쪽 최저값이다.
//! 대표 쪽의 Native/WASM 값은 1쪽 98.23%/98.00%, 2쪽 97.92%/98.53%다.
//! 전쪽 TSV와 대표 PNG는 mydocs/pr/assets/issue7445/subissue-completion/8044/에 보존한다.
//! 렌더링 소스 5e1a5bfb713306d2bbc0ff1a9d0ee167e5bd1ec9.

use rhwp::document_core::DocumentCore;
use rhwp::paint::profile::RenderProfile;

const INPUT: &[u8] =
    include_bytes!("../../mydocs/pr/assets/issue7445/prep-chart-20261019/legend-font-size.hwpx");

const CAPTIONS: &[&str] = &[
    "성생활 함",
    "흥미 없음",
    "파트너 없음",
    "경제적 이유",
    "시간적 이유",
    "신체적 이유",
];

fn label<'a>(svg: &'a roxmltree::Document<'a>, name: &str) -> roxmltree::Node<'a, 'a> {
    let mut matches = svg
        .descendants()
        .filter(|node| node.has_tag_name("text") && node.text() == Some(name));
    let label = matches.next().expect("정상 인쇄에 있는 차트 글자");
    assert!(matches.next().is_none(), "범례 글자가 중복됐다");
    label
}

fn coordinate(node: roxmltree::Node<'_, '_>, name: &str) -> f64 {
    node.attribute(name).unwrap().parse().unwrap()
}

fn keys<'a>(svg: &'a roxmltree::Document<'a>) -> Vec<roxmltree::Node<'a, 'a>> {
    CAPTIONS
        .iter()
        .map(|caption| {
            let label = label(svg, caption);
            let key = label
                .prev_siblings()
                .skip(1)
                .find(|node| node.is_element())
                .unwrap();
            assert_eq!(key.attribute("class"), Some("hwp-chart-legend-key"));
            assert!(coordinate(key, "x") + coordinate(key, "width") < coordinate(label, "x"));
            key
        })
        .collect()
}

#[test]
fn prep_legend_size_reserves_grid_below_plot_and_preserves_palette() {
    let mut core = DocumentCore::from_bytes(INPUT).unwrap();
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 2, "독립 한컴 Print 쪽수");
    let low = core
        .render_page_svg_layer_with_profile_native(0, RenderProfile::Print)
        .unwrap();
    let high = core
        .render_page_svg_layer_with_profile_native(1, RenderProfile::Print)
        .unwrap();
    let small = roxmltree::Document::parse(&low).unwrap();
    let large = roxmltree::Document::parse(&high).unwrap();
    let small_keys = keys(&small);
    let large_keys = keys(&large);

    let small_top = coordinate(small_keys[0], "y");
    let large_top = coordinate(large_keys[0], "y");
    assert!(small_keys
        .iter()
        .all(|key| coordinate(*key, "y") == small_top));
    let second_row = large_keys
        .iter()
        .position(|key| coordinate(*key, "y") > large_top)
        .expect("큰 범례의 다음 줄");
    assert_eq!(
        coordinate(large_keys[0], "x"),
        coordinate(large_keys[second_row], "x")
    );
    assert!(coordinate(small_keys[0], "height") < coordinate(large_keys[0], "height"));
    let small_plot_bottom = coordinate(label(&small, "0%"), "y");
    let large_plot_bottom = coordinate(label(&large, "0%"), "y");
    assert!(large_plot_bottom < small_plot_bottom);
    assert!(small_plot_bottom < small_top && large_plot_bottom < large_top);
    assert_eq!(
        coordinate(label(&small, "여성"), "y"),
        coordinate(label(&large, "여성"), "y")
    );

    for (small_key, large_key) in small_keys.iter().zip(&large_keys) {
        assert_eq!(small_key.attribute("fill"), large_key.attribute("fill"));
    }
    // 독립 PDF의 채워진 키 내부에서 두 색상은 색인과 RGB가 일치했다.
    assert_eq!(large_keys[0].attribute("fill"), Some("#a35cc2"));
    assert_eq!(large_keys[2].attribute("fill"), Some("#27a172"));
}
