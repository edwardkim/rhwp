//! 고정형·관계형. 문서 #695의 글꼴 이름 없는 옛 수식이 저장된 폭·높이에 맞춰 놓이는지 검사한다.
//! 주석 갱신 2027-01-01T12:42:31+09:00 (텍스트 등호와 두 획 경로를 같은 순서로 점검).
//! 고정형은 전체 쪽수와 8·10쪽(한글 2020 인쇄본)·45쪽(한글 2024 인쇄본) 글자 원점(±2px)이고, 저장 상자와의 관계·첨자 소속·내용 보존은 관계형이다.
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! import-price-demand-interim-report.hwp: 전체 13쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 8쪽 99.18 / 99.28, 10쪽 99.22 / 99.16.
//!   전쪽 최저: Native 99.18(8쪽), fresh WASM 99.16(10쪽).
//! text_footnote_tail_overpagination.hwp: 전체 242쪽(한글 2024 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 45쪽 99.22 / 99.21. 전쪽 최저: Native 99.13(155쪽), fresh WASM 99.15(155쪽).
//! 증거: mydocs/pr/assets/issue_695_legacy_equation_frame/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs695/import-price-demand-interim-report.hwp";
const RULES: &str = "samples/task1725/text_footnote_tail_overpagination.hwp";

#[derive(Debug, Clone)]
struct Glyph {
    text: String,
    x: f64,
    y: f64,
    size: f64,
}

fn open(relative: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn numbers(value: &str) -> Vec<f64> {
    value
        .split(|c: char| c == ' ' || c == ',')
        .filter_map(|part| part.parse().ok())
        .collect()
}

/// 구형 글꼴에 등호가 없으면 한컴 인쇄의 두 가로획이 한 path에 들어간다.
/// 획이 하나뿐이거나 길이·두께·간격이 다른 도형은 등호로 세지 않는다.
fn outlined_equals(node: roxmltree::Node<'_, '_>) -> Option<(f64, f64, f64)> {
    use svgtypes::PathSegment::{ClosePath, LineTo, MoveTo};
    let mut segments = svgtypes::PathParser::from(node.attribute("d")?);
    let mut bar = || {
        let MoveTo {
            abs: true,
            x: left,
            y: top,
        } = segments.next()?.ok()?
        else {
            return None;
        };
        let mut line = || match segments.next()?.ok()? {
            LineTo { abs: true, x, y } => Some((x, y)),
            _ => None,
        };
        let (right, y) = line()?;
        let (x, bottom) = line()?;
        if y != top
            || x != right
            || line()? != (left, bottom)
            || !matches!(segments.next()?, Ok(ClosePath { .. }))
        {
            return None;
        }
        Some((left, right, top, bottom))
    };
    let (left, right, top, bottom) = bar()?;
    let (l, r, t, b) = bar()?;
    let em = (right - left) / 0.75;
    let near = |a: f64, expected: f64| (a - expected * em).abs() < 0.001;
    (segments.next().is_none()
        && left == l
        && right == r
        && em > 0.0
        && near(bottom - top, 0.048)
        && near(b - t, 0.048)
        && near(t - top, 0.190))
    .then_some((left - 0.128 * em, top + 0.469 * em, em))
}

/// 한 쪽의 수식마다 실제로 그린 글자의 원점을 그린 순서대로 모은다.
fn equations(core: &DocumentCore, page: u32) -> Vec<Vec<Glyph>> {
    let svg = core.render_page_svg_native(page - 1).expect("svg");
    let document = roxmltree::Document::parse(&svg).expect("xml");
    let mut found = Vec::new();
    for group in document.descendants().filter(|n| n.has_tag_name("g")) {
        let Some(origin) = group
            .attribute("transform")
            .and_then(|t| t.strip_prefix("translate("))
            .and_then(|t| t.split(')').next())
            .map(numbers)
            .filter(|v| v.len() == 2)
        else {
            continue;
        };
        let glyphs: Vec<Glyph> = group
            .children()
            .filter(|n| n.has_tag_name("text") || n.has_tag_name("path"))
            .filter_map(|node| {
                let at = |name| {
                    node.attribute(name)
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or(0.0)
                };
                // 글자는 `matrix(a b c d x y)` 또는 `translate(x,y) scale(..)`로 놓인다.
                let shift = node.attribute("transform").and_then(|t| {
                    let (name, rest) = t.split_once('(')?;
                    let values = numbers(rest.split(')').next()?);
                    match (name, values.len()) {
                        ("matrix", 6) => Some((values[4], values[5])),
                        ("translate", 2) => Some((values[0], values[1])),
                        _ => None,
                    }
                });
                let (x, y) = shift.unwrap_or((at("x"), at("y")));
                if node.has_tag_name("path") {
                    let (dx, dy, size) = outlined_equals(node)?;
                    return Some(Glyph {
                        text: "=".into(),
                        x: origin[0] + x + dx,
                        y: origin[1] + y + dy,
                        size,
                    });
                }
                Some(Glyph {
                    text: node.text().unwrap_or_default().to_owned(),
                    x: origin[0] + x,
                    y: origin[1] + y,
                    size: at("font-size"),
                })
            })
            .collect();
        if glyphs.len() > 1 {
            found.push(glyphs);
        }
    }
    found
}

fn spelled(glyphs: &[Glyph]) -> String {
    glyphs.iter().map(|glyph| glyph.text.as_str()).collect()
}

fn boxes(core: &DocumentCore, page: u32) -> Vec<(f64, f64, f64, f64)> {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let (mut found, mut stack) = (Vec::new(), vec![&tree.root]);
    while let Some(node) = stack.pop() {
        let node: &RenderNode = node;
        if matches!(node.node_type, RenderNodeType::Equation(_)) {
            let b = node.bbox;
            found.push((b.x, b.y, b.width, b.height));
        }
        stack.extend(node.children.iter());
    }
    found
}

/// 첨자·분수·괄호·합 기호가 있어도 글자 전체가 저장된 폭 안에 놓이고 그 폭을 채운다.
#[test]
fn docs_695_compound_legacy_equations_fill_their_stored_width() {
    let core = open(REPORT);
    assert_eq!(core.page_count(), 13);
    let mut checked = 0;
    for page in [8, 9, 10] {
        let frames = boxes(&core, page);
        for glyphs in equations(&core, page) {
            let left = glyphs.iter().map(|g| g.x).fold(f64::MAX, f64::min);
            let right = glyphs.iter().map(|g| g.x).fold(f64::MIN, f64::max);
            let middle = glyphs[0].y;
            let Some(&(x, _, width, _)) = frames
                .iter()
                .filter(|(x, y, w, h)| {
                    left >= x - 4.0 && left < x + w && middle > y - 4.0 && middle < y + h + 4.0
                })
                .min_by(|a, b| (left - a.0).total_cmp(&(left - b.0)))
            else {
                continue;
            };
            if width < 60.0 {
                continue;
            }
            let word = spelled(&glyphs);
            assert!(
                right < x + width,
                "{page}쪽 {word}: {right:.1} / {:.1}",
                x + width
            );
            assert!(
                right > x + width - 20.0,
                "{page}쪽 {word}: 마지막 글자 {right:.1}, 저장 상자 끝 {:.1}",
                x + width
            );
            checked += 1;
        }
    }
    assert!(checked >= 10, "넓은 수식 {checked}개");
}

fn assert_origins(glyphs: &[Glyph], expected: &[(&str, f64, f64)]) {
    for (text, x, y) in expected {
        assert!(
            glyphs
                .iter()
                .any(|g| g.text == *text && (g.x - x).abs() <= 2.0 && (g.y - y).abs() <= 2.0),
            "{text} ({x:.1}, {y:.1}): {:?}",
            glyphs
                .iter()
                .filter(|g| g.text == *text)
                .collect::<Vec<_>>()
        );
    }
}

/// 분수·깊은 첨자가 있는 식의 글자는 한글 2020 인쇄본과 같은 자리에 놓인다.
#[test]
fn docs_695_compound_legacy_glyphs_match_the_print() {
    let core = open(REPORT);
    let all: Vec<Glyph> = equations(&core, 8).into_iter().flatten().collect();
    // 8쪽 `IQ = α + β(IP/DSP) + γ(Y/DSP) + ε`
    assert_origins(
        &all,
        &[
            ("α", 329.4, 318.2),
            ("+", 335.8, 317.6),
            ("β", 346.4, 318.2),
            ("I", 368.6, 301.6),
            ("D", 362.9, 326.6),
            ("S", 370.1, 326.6),
            ("+", 409.6, 317.6),
            ("γ", 420.2, 318.2),
            ("D", 435.8, 326.6),
            ("S", 443.0, 326.6),
        ],
    );
}

/// 가는 공백 뒤 첨자는 모자 기호 밖에 있어, 그 모자는 글자 하나만 덮는다.
#[test]
fn docs_695_spaced_script_stays_outside_the_hat() {
    let core = open(REPORT);
    let all = equations(&core, 10);
    let hats = |glyphs: &[Glyph]| -> Vec<Glyph> {
        glyphs
            .iter()
            .filter(|g| g.text == "\u{2C6}")
            .cloned()
            .collect()
    };
    // `hat{e _{t}} - hat{e} ` _{t-1}`
    let pair = all
        .iter()
        .find(|glyphs| hats(glyphs).len() == 2 && !spelled(glyphs).contains('='))
        .expect("모자 기호 두 개");
    let hat = hats(pair);
    assert!(
        hat[0].size > hat[1].size * 1.3,
        "첨자까지 덮는 모자 {:.1}, 글자만 덮는 모자 {:.1}",
        hat[0].size,
        hat[1].size
    );
    assert_origins(
        pair,
        &[("\u{2C6}", 531.2, 508.0), ("\u{2C6}", 556.2, 504.6)],
    );
}

/// 가는 공백 뒤 둘째 아래첨자와 그 뒤의 식이 사라지지 않고 첫 첨자와 같은 크기·기준선에 놓인다.
#[test]
fn docs_695_second_spaced_subscript_keeps_the_rest_of_the_equation() {
    let core = open(RULES);
    let all = equations(&core, 45);
    for (name, value) in [("max", "0.75"), ("min", "0.3")] {
        let glyphs = all
            .iter()
            .find(|glyphs| spelled(glyphs).contains(name))
            .unwrap_or_else(|| panic!("{name} 없음"));
        assert_eq!(spelled(glyphs), format!("CH{name}={value}"));
        let (first, base) = (&glyphs[1], &glyphs[0]);
        let equals = &glyphs[5];
        assert!(
            (equals.size - base.size).abs() < 0.1 && (equals.y - base.y).abs() < 0.1,
            "{equals:?} {base:?}"
        );
        assert!(first.y > base.y && first.size < base.size);
        for glyph in &glyphs[2..5] {
            assert!((glyph.y - first.y).abs() < 0.1 && (glyph.size - first.size).abs() < 0.1);
        }
        assert!(glyphs.windows(2).all(|pair| pair[0].x < pair[1].x));
    }
}

/// `rm`으로 시작하는 식의 첫 글자는 root 여백 하나만큼 더 들어간다(한글 2024 인쇄본 45쪽).
#[test]
fn docs_695_leading_font_switch_keeps_its_inset() {
    let core = open(RULES);
    let all: Vec<Glyph> = equations(&core, 45).into_iter().flatten().collect();
    assert_origins(
        &all,
        &[
            ("P", 152.6, 508.2),
            ("C", 190.1, 893.8),
            ("C", 329.1, 893.9),
            ("C", 452.3, 893.9),
            ("E", 190.1, 959.8),
        ],
    );
}
