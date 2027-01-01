//! 관계형 — 같은 글꼴 요청은 renderer마다 한 번만 풀고, 재사용해도 픽셀과 폴백 관측이 같은지 검사한다.
//! 주석 갱신: 2026-12-23 04:03 KST
//! 합성 쪽과 저장소의 공개 글꼴만 쓴다. 비교 대상은 같은 쪽을 처음 그리는 새 renderer다.
//! 한컴 PDF와의 실물 시각 측정은 비해당이다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use std::collections::BTreeSet;

use rhwp::diagnostics::perf_counters::{
    thread_skia_character_fallback_queries, thread_skia_typeface_chain_builds,
};
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, TextDecorationKind};
use rhwp::renderer::equation::hancom_glyphs::GlyphRun;
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::layer_renderer::RasterRenderOptions;
use rhwp::renderer::render_tree::{BoundingBox, EquationNode, TextRunNode};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::renderer::TextStyle;

const LATIN: &str = "RHWP Equation Contract";
const HANGUL: &str = "RHWP Public Batang";
const LATIN_FONT: &[u8] = include_bytes!("../fixtures/fonts/RHWPEquationLatinOnly.ttf");
const HANGUL_FONT: &[u8] = include_bytes!("../../ttfs/opensource/RHWPPublicBatang-Regular.ttf");
const HOST: &str = "RHWP Host Fixture";
const HOST_FONT: &[u8] = include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf");

/// 본문·수식 후보 목록의 어떤 family도 공급하지 않는 쐐기문자 숫자다.
/// 플랫폼이 대체 글꼴을 찾는지와 무관하게 조회 횟수를 센다.
const RARE: [char; 2] = ['\u{12400}', '\u{12401}'];

const WIDTH: f64 = 240.0;
const ROW: f64 = 40.0;

fn renderer() -> SkiaLayerRenderer {
    SkiaLayerRenderer::new()
        .try_with_font_data(&[LATIN_FONT.to_vec(), HANGUL_FONT.to_vec()])
        .unwrap()
}

fn style(family: &str) -> TextStyle {
    TextStyle {
        font_family: family.into(),
        font_size: 24.0,
        ..Default::default()
    }
}

/// 그림자·양각·채움으로 같은 글자를 여러 번 그린다.
fn layered(family: &str) -> TextStyle {
    TextStyle {
        shadow_type: 1,
        shadow_offset_x: 2.0,
        shadow_offset_y: 2.0,
        emboss: true,
        ..style(family)
    }
}

fn row(index: usize) -> BoundingBox {
    BoundingBox::new(4.0, index as f64 * ROW, WIDTH - 8.0, ROW)
}

fn run(text: &str, style: TextStyle) -> TextRunNode {
    TextRunNode {
        text: text.into(),
        style,
        char_shape_id: None,
        para_shape_id: None,
        section_index: None,
        para_index: None,
        char_start: None,
        cell_context: None,
        is_para_end: false,
        is_line_break_end: false,
        rotation: 0.0,
        is_vertical: false,
        char_overlap: None,
        border_fill_id: 0,
        baseline: 28.0,
        field_marker: Default::default(),
        layout_positions: None,
        display_text: None,
    }
}

fn text(index: usize, text: &str, style: TextStyle) -> PaintOp {
    PaintOp::text_run(row(index), run(text, style))
}

fn equation(index: usize, kinds: Vec<LayoutKind>) -> PaintOp {
    let piece = |x: f64, width: f64, kind| LayoutBox {
        font_size: 20.0,
        x,
        y: 0.0,
        width,
        height: ROW,
        baseline: 28.0,
        kind,
    };
    let pieces = kinds
        .into_iter()
        .enumerate()
        .map(|(index, kind)| piece(index as f64 * 30.0, 30.0, kind))
        .collect();
    PaintOp::equation(
        row(index),
        EquationNode {
            svg_content: "".into(),
            layout_box: std::sync::Arc::new(piece(0.0, WIDTH - 8.0, LayoutKind::Row(pieces))),
            color_str: "#000000".into(),
            color: 0,
            font_size: 20.0,
            script: String::new(),
            section_index: None,
            para_index: None,
            control_index: None,
            cell_index: None,
            cell_para_index: None,
            note_ref: None,
        },
    )
}

fn page(ops: Vec<PaintOp>) -> PageLayerTree {
    let height = ops.len() as f64 * ROW;
    let bounds = BoundingBox::new(0.0, 0.0, WIDTH, height);
    PageLayerTree::new(WIDTH, height, LayerNode::leaf(bounds, None, ops))
}

fn pixels(renderer: &SkiaLayerRenderer, page: &PageLayerTree) -> Vec<u8> {
    let bytes = renderer
        .render_pixels_with_options(page, RasterRenderOptions::default())
        .unwrap()
        .bytes;
    assert!(
        bytes.chunks_exact(4).any(|pixel| pixel[3] != 0),
        "글자를 그리지 않은 쪽은 비교 대상이 아니다"
    );
    bytes
}

/// 새 renderer와 같은 픽셀인지 확인하고, 그리는 동안 만든 목록 수를 돌려준다.
fn chain_builds(renderer: &SkiaLayerRenderer, page: &PageLayerTree, fresh: &[u8]) -> u64 {
    let start = thread_skia_typeface_chain_builds();
    let actual = pixels(renderer, page);
    let builds = thread_skia_typeface_chain_builds() - start;
    assert!(
        actual == fresh,
        "재사용한 글꼴 선택이 새 renderer와 다르게 그린다"
    );
    builds
}

#[test]
fn alternating_runs_build_each_candidate_list_once_per_renderer() {
    let alternating = |latin: &str, hangul: &str| {
        page(
            (0..8)
                .map(|index| match index % 2 {
                    0 => text(index, latin, style(LATIN)),
                    _ => text(index, hangul, style(HANGUL)),
                })
                .collect(),
        )
    };
    let first = alternating("Alpha", "가나다");
    let second = alternating("Beta", "라마바");
    let expected = [&first, &second].map(|page| pixels(&renderer(), page));
    assert!(expected[0] != expected[1]);

    let shared = renderer();
    assert_eq!(chain_builds(&shared, &first, &expected[0]), 2);
    assert_eq!(chain_builds(&shared, &second, &expected[1]), 0);
    shared.clear_caches();
    assert_eq!(chain_builds(&shared, &first, &expected[0]), 2);
}

#[test]
fn glyph_suppliers_marks_symbols_and_equations_share_the_cache() {
    // 한컴 2024 조판에서 함초롬바탕이 공급하는 낫표다.
    let supplied = || TextStyle {
        source_font_is_ttf: true,
        hangul2024_layout: true,
        ..layered("한컴바탕,Haansoft Batang")
    };
    let emphasized = |index: usize, text: &str| {
        let run = run(
            text,
            TextStyle {
                emphasis_dot: 1,
                ..style(HANGUL)
            },
        );
        [
            PaintOp::text_run(row(index), run.clone()),
            PaintOp::text_decoration(row(index), run, TextDecorationKind::EmphasisDot),
        ]
    };
    let positioned = || {
        LayoutKind::HancomGlyphs(GlyphRun {
            font_family: "HyhwpEQ",
            glyphs: "12".into(),
            positions: vec![0.0, 12.0],
            shears: vec![0.0, 0.0],
            width: 24.0,
            baseline_shift: 0.0,
        })
    };
    let number = |value: &str| LayoutKind::Number(value.into());
    let words = |value: &str| LayoutKind::Text(value.into());
    let cases = [
        (
            "측정이 고른 글리프 공급자: 본문과 공급자",
            page(vec![
                text(0, "「가」나「", supplied()),
                text(1, "」다「라」", supplied()),
            ]),
            2,
        ),
        (
            "강조점: 본문과 강조점 글꼴",
            page([emphasized(0, "가나다"), emphasized(1, "라마바")].concat()),
            2,
        ),
        (
            "네모 숫자: 본문과 안쪽 숫자",
            page(vec![
                text(0, "\u{F02B1}\u{F02B2}\u{F02B1}", layered(LATIN)),
                text(1, "\u{F02B3}", layered(LATIN)),
            ]),
            2,
        ),
        (
            "수식 조각: 한글 유무에 따른 두 목록",
            page(vec![equation(
                0,
                vec![number("1"), words("가"), number("2"), words("나")],
            )]),
            2,
        ),
        (
            "위치를 정한 원 수식 글리프: 원 face 목록",
            page(vec![equation(0, vec![positioned(), positioned()])]),
            1,
        ),
    ];
    // 시스템 글꼴이 없는 환경에서도 모든 쪽에 잉크가 남도록 요청 family에 공개 글꼴을 잇는다.
    let renderer = || {
        [
            ("Haansoft Batang", HANGUL),
            ("HCR Batang", HANGUL),
            ("Latin Modern Math", LATIN),
            ("HyhwpEQ", LATIN),
        ]
        .into_iter()
        .fold(renderer(), |renderer, (requested, supplied)| {
            renderer
                .with_font_family_alias(requested, supplied)
                .unwrap()
        })
    };
    for (name, page, requests) in cases {
        let expected = pixels(&renderer(), &page);
        let shared = renderer();
        assert_eq!(chain_builds(&shared, &page, &expected), requests, "{name}");
        assert_eq!(chain_builds(&shared, &page, &expected), 0, "{name}");
    }
}

#[test]
fn every_style_field_that_changes_the_list_keeps_its_own_selection() {
    let family = format!("{LATIN},{HANGUL}");
    let variants = [
        style(&family),
        TextStyle {
            bold: true,
            ..style(&family)
        },
        TextStyle {
            italic: true,
            ..style(&family)
        },
        TextStyle {
            source_font_is_ttf: true,
            ..style(&family)
        },
        TextStyle {
            fixed_glyph_advances: true,
            ..style(&family)
        },
        TextStyle {
            glyph_fallback_advance_explicit: true,
            ..style(&family)
        },
    ];
    let pages: Vec<_> = variants
        .into_iter()
        .map(|style| page(vec![text(0, "Ab가나", style)]))
        .collect();
    let expected: Vec<_> = pages.iter().map(|page| pixels(&renderer(), page)).collect();
    let shared = renderer();
    for (page, expected) in pages.iter().zip(&expected) {
        assert_eq!(chain_builds(&shared, page, expected), 1);
    }
    for (page, expected) in pages.iter().zip(&expected).rev() {
        assert_eq!(chain_builds(&shared, page, expected), 0);
    }
}

/// 보통과 굵은 줄에 공급하지 않은 두 글자를 되풀이한다.
fn rare_page(family: &str) -> PageLayerTree {
    let line: String = [RARE[0], RARE[1], RARE[0], RARE[0]].iter().collect();
    page(vec![
        text(0, &format!("A{line}"), layered(family)),
        text(
            1,
            &format!("B{line}"),
            TextStyle {
                bold: true,
                ..layered(family)
            },
        ),
    ])
}

#[test]
fn missing_characters_are_queried_once_per_style_and_still_reported() {
    let pages = [LATIN, HANGUL].map(rare_page);
    let reporting = || renderer().with_font_fallback_reporting(true);
    let mut records = BTreeSet::new();
    let mut missing = BTreeSet::new();
    let expected = pages.each_ref().map(|page| {
        let fresh = reporting();
        let bytes = pixels(&fresh, page);
        let report = fresh.font_fallback_report().unwrap();
        records.extend(report.records);
        missing.extend(report.missing_requests);
        bytes
    });
    assert!(!records.is_empty() || !missing.is_empty());

    let shared = reporting();
    let start = thread_skia_character_fallback_queries();
    assert!(pixels(&shared, &pages[0]) == expected[0]);
    // 글자 둘과 스타일 둘. 반복한 글자와 그림자·양각·채움은 다시 묻지 않는다.
    assert_eq!(thread_skia_character_fallback_queries() - start, 4);
    // 대체 글자는 요청 family와 무관하지만 관측은 family마다 남는다.
    assert!(pixels(&shared, &pages[1]) == expected[1]);
    assert_eq!(thread_skia_character_fallback_queries() - start, 4);
    let report = shared.font_fallback_report().unwrap();
    assert_eq!(report.records, Vec::from_iter(records));
    assert_eq!(report.missing_requests, Vec::from_iter(missing));

    shared.clear_caches();
    assert!(pixels(&shared, &pages[0]) == expected[0]);
    assert_eq!(thread_skia_character_fallback_queries() - start, 8);
}

#[test]
fn supplying_fonts_after_use_replaces_every_selection() {
    let page = page(vec![
        text(0, "가가", style(HOST)),
        text(1, &format!("A{}", RARE[0]), style(LATIN)),
    ]);
    let sources = [LATIN_FONT.to_vec(), HOST_FONT.to_vec()];
    let expected = pixels(
        &SkiaLayerRenderer::new()
            .try_with_font_data(&sources)
            .unwrap(),
        &page,
    );

    let used = renderer();
    let before = pixels(&used, &page);
    let used = used.try_with_font_data(&sources).unwrap();
    let queries = thread_skia_character_fallback_queries();
    assert_eq!(chain_builds(&used, &page, &expected), 2);
    assert_eq!(thread_skia_character_fallback_queries() - queries, 1);
    assert!(before != expected, "새로 공급한 글꼴로 그려야 한다");

    let alias =
        |renderer: SkiaLayerRenderer| renderer.with_font_family_alias(HOST, HANGUL).unwrap();
    let expected = pixels(&alias(renderer()), &page);
    let used = renderer();
    pixels(&used, &page);
    assert_eq!(chain_builds(&alias(used), &page, &expected), 2);
}
