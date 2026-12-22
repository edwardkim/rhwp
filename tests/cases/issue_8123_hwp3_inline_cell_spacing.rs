//! 고정형 및 관계형: 원본 HWP3의 좁은 버튼 칸과 자리차지 표 뒤 공백 배분.
//! 독립 한컴 2020 11.0.0.9172 Hancom PDF Print `pdf/issue8123/N-README-2020.pdf`
//! 2쪽 좌표를 96 DPI에서 ±2px로 대조한다. 원본 공개 이슈 #8123 첨부 N-README.zip.
//! Native 99.94/99.45%, fresh WASM 99.94/99.45%. 분석은
//! `mydocs/pr/assets/issues-oldest-batch17-20261222/8123-hwp3-cell-frame.md`.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

#[test]
fn source_inline_table_spacing_matches_the_independent_print_origins() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue8123/N-README.hwp"),
    )
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(core.page_count(), 2);
    let svg = core.render_page_svg_native(1).unwrap();
    let doc = roxmltree::Document::parse(&svg).unwrap();
    for (ch, expected_x) in [
        ("여", 294.880),
        ("마", 362.720),
        ("보", 516.960),
        ("설", 699.361),
    ] {
        let actual = doc
            .descendants()
            .find_map(|n| {
                if !n.has_tag_name("text") || n.text() != Some(ch) {
                    return None;
                }
                let x: f64 = n.attribute("x")?.parse().ok()?;
                let y: f64 = n.attribute("y")?.parse().ok()?;
                ((y - 364.480).abs() <= 2.0).then_some(x)
            })
            .expect("표 뒤 글자의 가시 원점");
        assert!(
            (actual - expected_x).abs() <= 2.0,
            "{ch}: {actual} != {expected_x}"
        );
    }
    let original = rhwp::parser::hwp3::parse_hwp3(&bytes).unwrap();
    let narrow = original
        .sections
        .iter()
        .flat_map(|s| &s.paragraphs)
        .flat_map(|p| &p.controls)
        .filter_map(|c| match c {
            Control::Table(t) => Some(t),
            _ => None,
        })
        .flat_map(|t| &t.cells)
        .find(|c| c.width == 1804 && c.paragraphs.iter().any(|p| p.text == "ㄱ"))
        .unwrap();
    let line = &narrow.paragraphs[0].line_segs[0];
    assert_eq!((line.column_start, line.segment_width), (0, 1440));
    let glyphs = original
        .sections
        .iter()
        .flat_map(|s| &s.paragraphs)
        .map(|p| p.text.matches('☈').count())
        .sum::<usize>();
    assert_eq!(glyphs, 2, "원본 0x25D9의 두 기호를 보존한다");
}
