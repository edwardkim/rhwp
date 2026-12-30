//! 관계형·고정형. 빈 버전 HYhwpEQ의 구형 문자 전진과 잉크를 분리해 검사한다.
//! 주석 갱신 2026-12-30T23:36:37+09:00. 직전 커밋 2026-12-30T19:27:15+09:00 38ea371b5c515cfbb38497c7ac68314c6de60637.
//! 한컴 2020 Print의 Type3 UPM 1000 기준.
//! 숫자는 반각 500이고 네 명령의 전진은 1000이다. 9pt·12pt 인쇄본에서 점열 중심은 기준선 위 350, CAP·CUP은 790×910이다.
//! 공개 입력 및 근거는 mydocs/pr/assets/issue_10077/legacy-hy/README.md에 있다.
//! 2026-12-30 bf06e7c1a52b35b734f8a9fb83b0252304d74188, sample16 HWPX와 HWP 2024.
//! 독립 한컴 2024 Print 96dpi raw 2px. 두 문서 6쪽은 Native·fresh WASM 각 99.97%.
//! 각 64쪽 최저 Native 99.43%, fresh WASM 99.97%.
//! 근거 mydocs/tech/investigations/integration_11148_11193_20261230/legacy-minus.md
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::{
    control::{Control, Equation},
    paragraph::Paragraph,
};
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;
use svgtypes::{PathParser, PathSegment};

const SOURCE: &str = "RHWP Hancom Legacy Equation";

fn document(script: &str, version_info: &str, width: u32, font_size: u32) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut doc = core.document().clone();
    let mut equation = Equation {
        script: script.into(),
        version_info: version_info.into(),
        font_name: "HYhwpEQ".into(),
        font_size,
        baseline: 66,
        ..Default::default()
    };
    equation.common.width = width;
    equation.common.height = 2070;
    equation.common.treat_as_char = true;
    equation.common.attr = 1;
    let mut paragraph = Paragraph::new_empty();
    paragraph.text = "\u{fffc}".into();
    paragraph.char_count = 2;
    paragraph.char_offsets = vec![0];
    paragraph.controls = vec![Control::Equation(Box::new(equation))];
    doc.sections[0].paragraphs = vec![paragraph];
    core.set_document(doc);
    core
}

fn equation(node: &RenderNode) -> Option<&LayoutBox> {
    if let RenderNodeType::Equation(eq) = &node.node_type {
        return Some(&eq.layout_box);
    }
    node.children.iter().find_map(equation)
}

fn origins(value: &LayoutBox, x: f64, out: &mut Vec<(char, f64)>) {
    let x = x + value.x;
    match &value.kind {
        LayoutKind::Row(items) => items.iter().for_each(|item| origins(item, x, out)),
        LayoutKind::HancomGlyphs(run) => {
            assert_eq!(run.font_family, SOURCE);
            out.extend(run.glyphs.chars().zip(run.positions.iter().map(|p| p + x)));
        }
        LayoutKind::MathSymbol(text) => out.push((text.chars().next().unwrap(), x)),
        _ => panic!("구형 문자 글줄의 예상 밖 구조: {:?}", value.kind),
    }
}

#[test]
fn legacy_symbols_own_one_em_in_the_declared_line() {
    for (command, symbol) in [("CDOTS", '⋯'), ("LDOTS", '…'), ("CAP", '∩'), ("CUP", '∪')] {
        for edge in [" ", "+"] {
            let script = format!("43{edge}{command}{edge}50");
            let core = document(&script, "", 15_629, 900);
            let tree = core.build_page_render_tree(0).unwrap();
            let line = equation(&tree.root).unwrap();
            let mut ink = Vec::new();
            origins(line, 0., &mut ink);
            let printed = ink.iter().map(|(ch, _)| ch).collect::<String>();
            assert_eq!(
                printed,
                script
                    .replace(command, &symbol.to_string())
                    .replace(' ', "")
            );
            let mid = ink.len() / 2;
            let digit = ink[1].1 - ink[0].1;
            // 전각 기호 뒤 + 경계에는 첫 여백의 절반이 추가된다.
            let gap = if edge == "+" { ink[0].1 / 2. } else { 0. };
            let advance = ink[mid + 1].1 - ink[mid].1 - gap;
            assert!((advance / digit - 2.).abs() < 0.02, "{script} {ink:?}");
            let end = ink.last().unwrap().1 + digit;
            assert!(
                (end / (15_629. / 75.) - 1.).abs() < 0.01,
                "{script} {ink:?}"
            );
        }
    }
}

// 이 도형은 각 4분원 끝과 기둥 끝에서 극값을 갖는다. 제어점이나 화면 px는 고정하지 않는다.
fn bounds(path: &str) -> (f64, f64, f64, f64) {
    let (mut left, mut top, mut right, mut bottom) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for segment in PathParser::from(path) {
        let (x, y) = match segment.unwrap() {
            PathSegment::MoveTo { abs: true, x, y }
            | PathSegment::LineTo { abs: true, x, y }
            | PathSegment::CurveTo {
                abs: true, x, y, ..
            } => (x, y),
            PathSegment::ClosePath { .. } => continue,
            other => panic!("예상 밖 도형: {other:?}"),
        };
        left = left.min(x);
        top = top.min(y);
        right = right.max(x);
        bottom = bottom.max(y);
    }
    (left, top, right, bottom)
}

#[test]
fn missing_source_glyphs_use_the_print_ink_at_natural_size() {
    let source = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("ttfs/opensource/RHWPPublicBatang-Regular.ttf"),
    )
    .unwrap();
    for (cmd, symbol, width_em, height_em) in [
        ("LDOTS", '…', 0.76, 0.12),
        ("CAP", '∩', 0.79, 0.91),
        ("CUP", '∪', 0.79, 0.91),
    ] {
        for (width, size) in [(15629, 900), (11600, 1200)] {
            let script = format!("43 {cmd} 50");
            let mut core = document(&script, "", width, size);
            let tree = core.build_page_render_tree(0).unwrap();
            let line = equation(&tree.root).unwrap();
            let mut ink = Vec::new();
            origins(line, 0., &mut ink);
            let svg = core.render_page_svg_native(0).unwrap();
            let xml = roxmltree::Document::parse(&svg).unwrap();
            let path = xml
                .descendants()
                .find(|n| n.has_tag_name("path"))
                .expect("구형 기호 도형");
            let (left, top, right, bottom) = bounds(path.attribute("d").unwrap());
            let origin: svgtypes::Transform = path.attribute("transform").unwrap().parse().unwrap();
            let em = line.font_size;
            assert!(((right - left) / em - width_em).abs() < 0.01, "{script}");
            assert!(((bottom - top) / em - height_em).abs() < 0.01, "{script}");
            assert!(
                ((origin.e + (left + right) / 2. - ink[2].1) / em - 0.5).abs() < 0.01,
                "{script}"
            );
            assert!(
                ((line.baseline - origin.f - (top + bottom) / 2.) / em - 0.35).abs() < 0.01,
                "{script}"
            );
            // 공개 글꼴로 세 유니코드 문자를 모두 가진 원 face를 모사한다.
            core.register_text_font_glyph_coverage_native(SOURCE, &source, 0)
                .unwrap();
            let supplied = core.render_page_svg_native(0).unwrap();
            assert!(supplied.contains(&format!(">{symbol}</text>")));
            assert!(!supplied.contains("<path "));
            let modern = document(&script, "Equation Version 60", width, size);
            assert!(!modern.render_page_svg_native(0).unwrap().contains(SOURCE));
        }
    }
}

#[test]
fn legacy_fraction_minus_preserves_its_print_stroke_only_without_source_coverage() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = std::fs::read(root.join("ttfs/opensource/RHWPPublicBatang-Regular.ttf")).unwrap();
    for input in ["hwp3-sample16-hwp5.hwpx", "hwp3-sample16-hwp5-2024.hwp"] {
        let bytes = std::fs::read(root.join("samples").join(input)).unwrap();
        let mut core = DocumentCore::from_bytes(&bytes).unwrap();
        core.set_hangul2024_compat(true);
        let missing = core.render_page_svg_native(5).unwrap();
        core.register_text_font_glyph_coverage_native(SOURCE, &source, 0)
            .unwrap();
        let supplied = core.render_page_svg_native(5).unwrap();
        let fallback = roxmltree::Document::parse(&missing).unwrap();
        let original = roxmltree::Document::parse(&supplied).unwrap();
        let hyphens = |xml: &roxmltree::Document<'_>| {
            xml.descendants()
                .filter(|n| {
                    n.has_tag_name("text")
                        && n.text() == Some("-")
                        && n.attribute("font-family")
                            .is_some_and(|s| s.starts_with(SOURCE))
                })
                .count()
        };
        assert_eq!(hyphens(&original), 2, "{input}");
        assert_eq!(hyphens(&fallback), 0, "{input}");
        // 한컴 2024 인쇄 6쪽 T8/09. 12pt, 96dpi. 원 글꼴을 공급하면 두 획이 모두 없어져야 한다.
        let strokes: Vec<_> = fallback
            .descendants()
            .filter(|node| node.has_tag_name("path"))
            .filter_map(|node| node.attribute("d"))
            .filter(|d| !supplied.contains(*d))
            .collect();
        assert_eq!(strokes.len(), 2, "{input}");
        let em = 12. * 96. / 72.;
        for stroke in strokes {
            let (left, top, right, bottom) = bounds(stroke);
            assert!((left / em - 0.149).abs() < 0.001, "{input}");
            assert!(((right - left) / em - 0.712).abs() < 0.001, "{input}");
            assert!(((bottom - top) / em - 0.048).abs() < 0.001, "{input}");
        }
    }
}
