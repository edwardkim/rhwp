//! 관계형(줄 소속·순서·겹침과 그림 테두리) 및 고정형(쪽수·인쇄 원점과 기준선). 문서 이슈 #1180.
//! 주석 갱신 2026-12-22T13:35:16+09:00. 이전 변경 2026-12-22T10:09:53+09:00 (25c6b41b19f5b297629fa2a8cd65e904fac884c8).
//! 3쪽의 고정폭 빈칸 두 칸과 일반 측정의 전진을 비교한다. Native/fresh WASM 100.00%/99.85%.
//! 2026-12-22 samples/age-tech/156678302.hwp와 독립 한컴 Print pdf/age-tech/156678302-2024.pdf.
//! 2024 Print, 96dpi, 색상 경계 보정 전 2px 실루엣(silhouette_raw_match_percent), 인쇄 정보 print-job.json.
//! 원 제출 전 41쪽 Native/fresh WASM 최저 99.35%/98.81%. 메인터너 보정 검증 99.41%/99.40%. 검사 대상별 일치율(%, 순서 동일)은 다음과 같다.
//! 5쪽 99.44/99.41, 6쪽 99.79/99.44, 22쪽 99.81/99.82.
//! 24쪽 99.83/99.68, 25쪽 99.88/99.72, 26쪽 99.90/99.76.
//! 27쪽 99.92/99.55, 29쪽 99.85/99.81, 38쪽 99.35/98.81.
//! 22·27쪽은 독립 PDF의 글자 원점과 기준선을 ±2px로 확인한다.
//! mydocs/pr/assets/age-tech/{README.md,native.tsv,wasm.tsv,terms.png,wrap.png,manual.png} 참조.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::PrintJobContext;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};
use rhwp::DocumentCore;

fn document() -> DocumentCore {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/age-tech/156678302.hwp")).unwrap();
    doc.set_hangul2024_compat(true);
    assert_eq!(doc.page_count(), 41);
    doc
}

fn text(n: &RenderNode) -> String {
    if let Kind::TextRun(run) = &n.node_type {
        return run.text.split_whitespace().collect();
    }
    n.children.iter().map(text).collect()
}

struct Line {
    top: f64,
    bottom: f64,
    baseline: f64,
    text: String,
}

fn lines(doc: &DocumentCore, page: u32, paragraph: usize) -> Vec<Line> {
    fn visit(n: &RenderNode, para: usize, out: &mut Vec<Line>) {
        if let Kind::TextLine(line) = &n.node_type {
            if line.para_index == Some(para) {
                out.push(Line {
                    top: n.bbox.y,
                    bottom: n.bbox.y + n.bbox.height,
                    baseline: n.bbox.y + line.baseline,
                    text: text(n),
                });
            }
            return;
        }
        for c in &n.children {
            visit(c, para, out);
        }
    }
    let tree = doc.build_page_render_tree(page - 1).unwrap();
    let mut out = vec![];
    visit(&tree.root, paragraph, &mut out);
    assert!(out.windows(2).all(|p| p[0].bottom <= p[1].top));
    out
}

#[test]
fn circled_number_keeps_the_apec_note_after_two_lines() {
    let doc = document();
    let main = lines(&doc, 27, 479);
    let note = lines(&doc, 27, 481);
    assert_eq!(main.len(), 2);
    assert_eq!(note.len(), 2);
    assert_eq!(
        main[0].text,
        "➋(APEC활용)2025APEC의장국으로서저출생‧고령화(Age-Tech"
    );
    assert_eq!(
        main[1].text,
        "육성등)등인구변동대응에대한APEC내논의강화(외교부)"
    );
    assert!(main[1].bottom < note[0].top);
    assert!(note[0].text.starts_with("*2025년10월APEC"));
    assert!(note[1].text.ends_with("부속서채택추진"));
    for (line, y) in main
        .iter()
        .chain(&note)
        .zip([848.513, 881.597, 922.032, 948.404])
    {
        assert!(
            (line.baseline - y).abs() <= 2.0,
            "{} {}",
            line.text,
            line.baseline
        );
    }
}

#[test]
fn preserve_breaks_and_neighbouring_words_in_the_printed_body() {
    let doc = document();
    // 인쇄본에서 확인한 경계 앞뒤의 단어와 마지막 줄을 함께 검사한다.
    for (page, para, count, idx, left, right, tail) in [
        (
            24,
            414,
            3,
            0,
            "제품·서비스와IT기",
            "술을융합하여",
            "예타신청추진(범부처)",
        ),
        (
            25,
            441,
            3,
            0,
            "지속적인업",
            "그레이드를위한",
            "개선사항확인,제공등)",
        ),
        (
            26,
            446,
            2,
            0,
            "6억원의기",
            "술사업화비용",
            "비용을지원(기본지원)",
        ),
        (
            26,
            458,
            3,
            1,
            "돌봄로봇산업",
            "등에대한지원",
            "육성기반강화(금융위)",
        ),
        (29, 517, 3, 1, "제출된계", "획내에서의변경", "보고로갈음"),
        (
            38,
            693,
            3,
            0,
            "체계적인분석과",
            "원활한지원을",
            "추진(복지부,통계청)",
        ),
    ] {
        let body = lines(&doc, page, para);
        assert_eq!(body.len(), count, "{page}쪽 {para}");
        assert!(body[idx].text.ends_with(left), "{para} {}", body[idx].text);
        assert!(
            body[idx + 1].text.starts_with(right),
            "{para} {}",
            body[idx + 1].text
        );
        assert!(body.last().unwrap().text.ends_with(tail));
    }
}

#[test]
fn original_advances_keep_the_diamond_and_hanja_in_the_heading() {
    fn collect(n: &RenderNode, out: &mut Vec<(String, f64)>) {
        if matches!(n.node_type, Kind::TextLine(_)) && text(n).starts_with("◈R&D-실증") {
            assert!(text(n).ends_with("수출등全주기지원체계구축"));
            for c in &n.children {
                if matches!(c.node_type, Kind::TextRun(_)) {
                    let s = text(c);
                    if s.starts_with("R&D") || s == "全" || s.starts_with("주기") {
                        out.push((s, c.bbox.x));
                    }
                }
            }
            return;
        }
        for c in &n.children {
            collect(c, out);
        }
    }
    let doc = document();
    let t = doc.build_page_render_tree(21).unwrap();
    let mut glyphs = vec![];
    collect(&t.root, &mut glyphs);
    assert_eq!(glyphs.len(), 3, "{glyphs:?}");
    for ((run, x), (prefix, origin)) in
        glyphs
            .iter()
            .zip([("R&D", 169.668), ("全", 496.691), ("주기", 516.360)])
    {
        assert!(run.starts_with(prefix));
        assert!((x - origin).abs() <= 2.0, "{run} {x}");
    }
}

#[test]
fn zero_width_picture_borders_only_use_fill_in_the_selected_print_job() {
    fn collect<'a>(node: &'a LayerNode, out: &mut Vec<&'a PaintOp>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                for n in children {
                    collect(n, out);
                }
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, out)
            }
            LayerNodeKind::Leaf { ops } => out.extend(ops),
        }
    }
    let mut doc = document();
    let screen = doc.get_page_layer_tree_native(5).unwrap();
    let print = |d: &DocumentCore, page| {
        d.get_page_layer_tree_with_profile_native(page, RenderProfile::Print)
            .unwrap()
    };
    let explicit = print(&doc, 4);
    let before = print(&doc, 5);
    assert_eq!(before.matches("printPicturePen").count(), 3);
    assert_eq!(explicit.matches("printPicturePen").count(), 2);
    let job = PrintJobContext::from_json(include_str!(
        "../../mydocs/pr/assets/age-tech/print-job.json"
    ))
    .unwrap();
    doc.set_print_job_context(Some(job));
    assert_eq!(doc.get_page_layer_tree_native(5).unwrap(), screen);
    assert_eq!(print(&doc, 4), explicit);
    let tree = doc
        .build_page_layer_tree_with_profile(5, RenderProfile::Print)
        .unwrap();
    let mut ops = vec![];
    collect(&tree.root, &mut ops);
    let mut images = vec![];
    let mut borders = vec![];
    for op in ops {
        match op {
            PaintOp::Image { bbox, .. } => images.push(bbox),
            PaintOp::Rectangle { bbox, rect } => {
                assert!(rect.print_picture_pen.is_none());
                if rect.picture_border
                    && rect.style.fill_color.is_some()
                    && rect.style.stroke_color.is_none()
                {
                    borders.push(bbox);
                }
            }
            _ => {}
        }
    }
    assert_eq!(images.len(), 3);
    // 그림마다 위·아래·왼쪽·오른쪽 띠가 그림의 변을 따라 놓이고 안쪽은 비워 둔다.
    assert_eq!(borders.len(), 3 * 4);
    for (image, bands) in images.into_iter().zip(borders.chunks(4)) {
        let left = bands.iter().map(|b| b.x).fold(f64::MAX, f64::min);
        let top = bands.iter().map(|b| b.y).fold(f64::MAX, f64::min);
        let right = bands.iter().map(|b| b.x + b.width).fold(0.0, f64::max);
        let bottom = bands.iter().map(|b| b.y + b.height).fold(0.0, f64::max);
        assert!(left <= image.x && top <= image.y);
        assert!(right >= image.x + image.width && bottom >= image.y + image.height);
        assert!(bands.iter().all(|b| b.width.min(b.height) < 0.2));
    }
    doc.set_print_job_context(None);
    assert_eq!(print(&doc, 5), before);
}

#[test]
fn resolved_fixed_spaces_use_print_units_and_plain_measurements_keep_quarter_em() {
    use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
    use rhwp::renderer::TextStyle;

    fn fixed_pair(node: &RenderNode) -> Option<(&TextStyle, f64)> {
        if let Kind::TextRun(run) = &node.node_type {
            if run.text == "\u{2007}\u{2007}" {
                return Some((&run.style, node.bbox.width));
            }
        }
        node.children.iter().find_map(fixed_pair)
    }

    let doc = document();
    let tree = doc.build_page_render_tree(2).unwrap();
    let (style, width) = fixed_pair(&tree.root).expect("3쪽의 첫 고정폭 빈칸 두 칸");
    assert!(style.resolved_font_size && !style.literal_figure_space);
    // 한컴 2024의 15pt 저장본은 한 칸 372 HU다. #7642의 독립 Print와
    // #6597의 한 쌍 실측을 대조하고, #7998의 원본 없는 측정은 별도로 보호한다.
    assert!((style.font_size - 20.0).abs() < 1e-6);
    let plain = TextStyle {
        font_size: style.font_size,
        ratio: 1.0,
        ..Default::default()
    };
    let pair =
        |s: &TextStyle| EmbeddedTextMeasurer.compute_char_positions("\u{2007}\u{2007}", s)[2];
    assert!((pair(&plain) / plain.font_size - 0.5).abs() < 1e-6);
    assert!((pair(style) / style.font_size - 2.0 * 372.0 / 1500.0).abs() < 1e-6);
    assert!(pair(style) < pair(&plain));
    assert!((width - pair(style)).abs() < 1e-6);
}

/// 독립 한컴 2024 Print의 21쪽은 원 프로그램에 없는 두 기호만 함초롬바탕으로 공급한다.
#[test]
fn missing_symbols_use_verified_batang_advances_without_changing_hanyang_leaders() {
    let doc = document();
    let trace: serde_json::Value = serde_json::from_str(
        &doc.get_font_decision_trace_native(20, r#"{"maxCharacters":4096}"#)
            .unwrap(),
    )
    .unwrap();
    let mut dashes = 0;
    let mut leaders = 0;
    let mut hanyang = 0;
    for record in trace["records"].as_array().unwrap() {
        let key = (
            record["document"]["face"].as_str(),
            record["source"]["codePoint"].as_u64(),
        );
        let expected = match key {
            (Some("HY헤드라인M"), Some(0x2013)) => {
                dashes += 1;
                0.625
            }
            (Some("한컴 윤고딕 240"), Some(0x2024)) => {
                leaders += 1;
                0.289
            }
            (Some("한양신명조"), Some(0x2024)) => {
                hanyang += 1;
                1.0
            }
            _ => continue,
        };
        let id = record["source"]["charShapeId"].as_u64().unwrap() as usize;
        let em = f64::from(doc.document().doc_info.char_shapes[id].base_size);
        let decision = &record["layoutMetric"];
        if expected != 1.0 {
            assert_eq!(decision["widthSource"], "metricGlyphFallback");
            assert_eq!(decision["aliasResolvedFace"], "HCR Batang");
        }
        let advance = decision["baseAdvanceHwpunit"].as_f64().unwrap();
        assert!((advance - em * expected).abs() <= 1.0);
    }
    assert_eq!((dashes, leaders, hanyang), (2, 1, 3));
}
