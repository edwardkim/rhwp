//! 관계형 검사. 2026-12-26에 CanvasKit 레이어와 SVG의 원형 화살표 수를 대조하도록 변경했다.
//! 재검증 2026-12-28T12:10:42+09:00. 직전 파일 커밋 0351444dd5 (2026-12-22T16:35:39+00:00).
//! 통합본 2649a20412d에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! nas-apiary-recovery-2025 5쪽 · Native 99.14983%, fresh WASM 99.11093%.
//! 4쪽에서 화살표 3개의 외곽선과 뒤 글자 위치 및 SVG의 검색 문자를 확인했다.
//! 원문 TSV와 비교 이미지:
//! https://github.com/seo-rii/rhwp/tree/d6aad909f8b3d2e5935a69e856153594f9c4df43/mydocs/pr/assets/issue_536/review-20261228/render
//! 신축 대괄호 보정 뒤의 인쇄 대조는 #10962 본문에서 별도로 추적한다.
//!
//! 직전 파일 커밋 abb3dee6241727b6b5e6383c5f602e8d2de2c0a1 (2026-12-19T22:21:41+09:00).
//! 관계형·고정형 검사. 원문 기호의 검색 문자와 장평별 전진폭 및 4쪽의 원형 화살표 3개.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T08:07:25+09:00 (bef3a435d524b12246943c23eac73ae6a90eb0cc).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `nas-apiary-recovery-2025.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 4쪽 Native 99.82657% / fresh WASM 99.93922%.
//! 전 5쪽 최저 Native 99.14971% / fresh WASM 99.33449%.
//! 당시 근거 `bef3a435d52:mydocs/pr/assets/institution-087/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/nas-apiary-recovery-2025/`.
//! 시각 수치는 원본의 결과다. 장평별 윤곽과 검색 문자는 별도 합성 문자열로도 검사한다.
//! 관계형 검사. 원문 기호의 개수와 검색용 문자, 별도 기호 프로그램의 전진폭을 대조한다.
//! 같은 원문 기호의 검색 문자가 Direct PDF에도 한 번씩 남는지 추출해 대조한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::{
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        svg::SvgRenderer,
        Renderer, TextStyle,
    },
    DocumentCore,
};

#[test]
fn apiary_table_paints_one_searchable_arrow_per_source_marker() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/nas-apiary-recovery-2025.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    // 원문 4쪽 벌통 관리 표의 세 항목은 모두 Wingdings 0xDC로 시작한다.
    let svg = core.render_page_svg_native(3).unwrap();
    let layer = core.get_page_layer_tree_native(3).unwrap();
    assert_eq!(
        layer.matches(r#""circledRightArrow""#).count(),
        svg.matches("fill-opacity=\"0\">⮊</text>").count(),
        "CanvasKit에 전달하는 원형 화살표의 윤곽 수"
    );
    assert_eq!(
        svg.matches("fill-opacity=\"0\">⮊</text>").count(),
        3,
        "원형 화살표 누락 또는 중복"
    );
}

#[test]
fn wingdings_advance_scales_with_width_without_claiming_literal_unicode() {
    for ratio in [1.0, 0.75] {
        let style = TextStyle {
            font_family: "함초롬돋움".into(),
            font_size: 16.0,
            ratio,
            bold: true,
            ..Default::default()
        };
        // 독립 한컴 인쇄에서 원 안 화살표와 Wingdings 굵은 고리는 폭이 같다.
        let width = |text| EmbeddedTextMeasurer.compute_char_positions(text, &style)[1];
        assert_eq!(width("\u{f0dc}"), width("\u{f0a1}"));
        assert!((width("\u{f0dc}") - style.font_size * ratio * 1825.0 / 2048.0).abs() < 0.06);

        let mut svg = SvgRenderer::new();
        svg.draw_text_positioned("\u{f0dc}⮊Ü\u{f0dc}", 0.0, 20.0, &style, None);
        let paths: Vec<_> = svg
            .output()
            .lines()
            .filter(|s| s.contains("<path "))
            .collect();
        assert_eq!(paths.len(), 2);
        assert!(
            paths.iter().all(|s| s.contains(" A") && s.contains(" L")),
            "원호와 화살촉"
        );
        assert_eq!(
            svg.output().matches("fill-opacity=\"0\">⮊</text>").count(),
            2
        );
    }
}

/// Direct PDF의 첫 쪽에서 추출한 문자열. 공백은 추출기가 정한 줄·낱말 구분이라 제외한다.
#[cfg(all(feature = "native-skia", feature = "pdf-import"))]
fn searchable_text(pdf: Vec<u8>) -> String {
    let pdf = pdf_oxide::PdfDocument::from_bytes_with_limits(pdf, Default::default()).unwrap();
    pdf.extract_text(0).unwrap().split_whitespace().collect()
}

#[cfg(all(feature = "native-skia", feature = "pdf-import"))]
#[test]
fn direct_pdf_table_keeps_one_searchable_arrow_per_source_marker() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/nas-apiary-recovery-2025.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    let svg = core.render_page_svg_native(3).unwrap();
    let text = searchable_text(core.render_page_pdf_direct_native(3).unwrap());
    // 같은 쪽의 SVG와 PDF는 검색 문자 수가 같다.
    assert_eq!(
        text.matches('⮊').count(),
        svg.matches("fill-opacity=\"0\">⮊</text>").count(),
        "{text}"
    );
}

#[cfg(all(feature = "native-skia", feature = "pdf-import"))]
#[test]
fn direct_pdf_publishes_the_arrow_once_between_adjacent_text() {
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
    use rhwp::renderer::pdf::{layer_trees_to_pdf_with_options, DirectPdfExportOptions};
    use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};

    let base = TextStyle {
        font_family: "Noto Sans KR".into(),
        font_size: 20.0,
        ..Default::default()
    };
    let styles = [
        ("plain", base.clone()),
        (
            "bold",
            TextStyle {
                bold: true,
                ..base.clone()
            },
        ),
        (
            "outline",
            TextStyle {
                outline_type: 1,
                ..base.clone()
            },
        ),
        (
            "emboss",
            TextStyle {
                emboss: true,
                ..base.clone()
            },
        ),
        (
            "shadow",
            TextStyle {
                shadow_type: 1,
                shadow_offset_x: 2.0,
                shadow_offset_y: 2.0,
                ..base
            },
        ),
    ];
    for (paint, style) in styles {
        let run = TextRunNode {
            text: "A\u{f0dc}한".into(),
            style,
            baseline: 24.0,
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: true,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            field_marker: Default::default(),
            layout_positions: None,
            display_text: None,
        };
        let bounds = BoundingBox::new(0.0, 0.0, 180.0, 48.0);
        let tree = PageLayerTree::with_profile(
            bounds.width,
            bounds.height,
            LayerNode::leaf(bounds, None, vec![PaintOp::text_run(bounds, run)]),
            RenderProfile::Print,
        );
        let options = DirectPdfExportOptions::default();
        let text = searchable_text(layer_trees_to_pdf_with_options(&[tree], &options).unwrap());
        if paint == "plain" {
            assert_eq!(text, "A⮊한");
        }
        // 장식 패스는 같은 윤곽을 다시 그리지만 원문은 한 번만 남긴다.
        assert_eq!(text.matches('⮊').count(), 1, "{paint} {text}");
    }
}
