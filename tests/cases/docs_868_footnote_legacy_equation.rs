//! 고정형·관계형. 문서 #868의 각주 속 옛 수식 개체와 묶음 없는 여러 줄 수식의 등호 맞춤을 검사한다.
//! 주석 갱신 2026-12-28T12:54:47+09:00 (새 파일).
//! 고정형은 전체 쪽수와 131쪽 등호의 한글 2020 인쇄본 원점(±2px)이고, 각주 수식의 소속과 순서는 관계형이다.
//! 측정 2026-12-28, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! red-crab-loss-survey.hwp: 전체 138쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 20쪽 99.64 / 99.64, 27쪽 99.88 / 99.88, 131쪽 98.64 / 98.61.
//!   전쪽 최저: Native 98.64(131쪽), fresh WASM 98.61(131쪽).
//! 증거: mydocs/pr/assets/issue_868_footnote_equation/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::equation::layout::LayoutKind;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs868/red-crab-loss-survey.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

/// 노드 아래의 글자를 (기준선 y, 원점 x, 글자)로 모은다.
fn glyphs(root: &RenderNode) -> Vec<(f64, f64, char)> {
    let (mut found, mut stack) = (Vec::new(), vec![root]);
    while let Some(node) = stack.pop() {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
            for (ch, x) in run.text.chars().zip(positions) {
                if !ch.is_whitespace() {
                    found.push((node.bbox.y + run.baseline, node.bbox.x + x, ch));
                }
            }
        }
        stack.extend(node.children.iter().rev());
    }
    found
}

/// `word` 가 처음 이어지는 글자들.
fn word<'a>(glyphs: &'a [(f64, f64, char)], word: &str) -> &'a [(f64, f64, char)] {
    let chars: Vec<char> = word.chars().collect();
    let at = glyphs
        .windows(chars.len())
        .position(|part| part.iter().map(|glyph| glyph.2).eq(chars.iter().copied()))
        .unwrap_or_else(|| panic!("{word} 없음"));
    &glyphs[at..at + chars.len()]
}

fn footnotes(root: &RenderNode) -> &RenderNode {
    root.children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::FootnoteArea))
        .expect("각주")
}

/// 각주 글줄의 글자처럼 취급 수식 개체도 그 자리에 그려지고 앞뒤 글 사이에 놓인다.
#[test]
fn docs_868_footnote_draws_its_inline_legacy_equations() {
    let core = open();
    assert_eq!(core.page_count(), 138);
    for (page, sides) in [
        (20, vec![("피해정도는", ",즉"), ("", "")]),
        (131, vec![("", "를의미함")]),
    ] {
        let tree = core.build_page_render_tree(page - 1).expect("render tree");
        let notes = footnotes(&tree.root);
        let boxes: Vec<BoundingBox> = notes
            .children
            .iter()
            .filter(|node| {
                matches!(node.node_type, RenderNodeType::Group(_))
                    && node
                        .children
                        .iter()
                        .any(|child| matches!(child.node_type, RenderNodeType::Equation(_)))
            })
            .map(|node| node.bbox)
            .collect();
        assert_eq!(boxes.len(), sides.len(), "{page}쪽 각주 수식");
        let text = glyphs(notes);
        if page == 20 {
            // 둘째 수식은 1) 각주의 마지막 글줄 아래, 2) 각주 줄에 있다.
            assert!(boxes[1].y > word(&text, "1995).")[0].0);
        }
        for (frame, (before, after)) in boxes.iter().zip(sides) {
            assert!(frame.y >= notes.bbox.y - 0.5);
            assert!(frame.y + frame.height <= notes.bbox.y + notes.bbox.height + 0.5);
            for (side, left) in [(before, true), (after, false)] {
                if side.is_empty() {
                    continue;
                }
                let part = word(&text, side);
                let (y, x, _) = part[if left { part.len() - 1 } else { 0 }];
                assert!(
                    y > frame.y && y < frame.y + frame.height,
                    "{page}쪽 {side} 가 수식과 같은 줄이다"
                );
                assert!(
                    if left {
                        x < frame.x
                    } else {
                        x >= frame.x + frame.width - 0.5
                    },
                    "{page}쪽 {side} {x:.1} 과 수식 {:.1}..{:.1}",
                    frame.x,
                    frame.x + frame.width
                );
            }
        }
    }
}

/// 묶음 명령 없이 `#`와 `&`로 쓴 다섯 줄은 등호의 왼쪽 끝을 공유하고 `&`는 자리를 차지하지 않는다.
#[test]
fn docs_868_ampersand_rows_share_the_equals_sign() {
    let tree = open().build_page_render_tree(130).expect("render tree");
    let mut stack = vec![&tree.root];
    let (left, rows) = loop {
        let node = stack.pop().expect("여러 줄 수식");
        if let RenderNodeType::Equation(equation) = &node.node_type {
            if let LayoutKind::EqAlign { rows } = &equation.layout_box.kind {
                break (node.bbox.x, rows);
            }
        }
        stack.extend(node.children.iter().rev());
    };
    let equals: Vec<f64> = rows
        .iter()
        .filter(|(_, right)| right.width > 0.0)
        .map(|(_, right)| left + right.x)
        .collect();
    assert_eq!(equals.len(), 5);
    for x in equals {
        assert!((x - 298.6).abs() <= 2.0, "등호 {x:.1}, 한글 298.6");
    }
}
