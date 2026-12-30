//! 관계형·고정형 회귀. 노외주차장표지의 비트맵과 OLE 미리보기 창을 대조한다.
//! 주석 갱신 2026-12-30 03:51 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! 21090905 1쪽 98.03 / 98.79 (최저 98.03 / 98.79).
//! 근거 mydocs/pr/assets/oldest_20261230/11056/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/11056.md.
#![cfg(not(target_arch = "wasm32"))]

use base64::Engine;
use rhwp::DocumentCore;

#[test]
fn issue_11056_restoring_the_dc_does_not_add_empty_space_below_the_sign() {
    let bytes = std::fs::read("samples/issue11056/21090905.hwp").unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(core.page_count(), 1);

    let page = core.render_page_svg_native(0).unwrap();
    let svg = roxmltree::Document::parse(&page).unwrap();
    let mut previews = svg.descendants().filter_map(|node| {
        if !node.has_tag_name("image") {
            return None;
        }
        node.attribute("href")?
            .strip_prefix("data:image/svg+xml;base64,")
    });
    let data = base64::engine::general_purpose::STANDARD
        .decode(previews.next().unwrap())
        .unwrap();
    assert!(previews.next().is_none());
    let inner = roxmltree::Document::parse(std::str::from_utf8(&data).unwrap()).unwrap();
    let mut images = inner
        .descendants()
        .filter(|node| node.has_tag_name("image"));
    let image = images.next().unwrap();
    assert!(images.next().is_none());
    assert_eq!(image.attribute("x"), Some("0"));
    assert_eq!(image.attribute("y"), Some("0"));
    // 1530×786은 원본 DIB의 화소 수다. WMF 창의 마지막 화소 번호와 구분한다.
    let width = image.attribute("width").unwrap();
    let height = image.attribute("height").unwrap();
    assert_eq!((width, height), ("1530", "786"));
    assert_eq!(
        inner.root_element().attribute("viewBox").unwrap(),
        format!("0 0 {width} {height}")
    );
}
