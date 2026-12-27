//! 고정형·관계형. 문서 #861의 쪽 끝 빈 행 소속, 오른쪽 탭 뒤 쪽 번호, 생략 글꼴 수식의 분수, 굵은 신명 신문명조 전진을 검사한다.
//! 주석 갱신 2026-12-28T07:41:50+09:00 (새 파일).
//! 고정형은 전체 쪽수와 2·21·83·112·113·117쪽 글자의 한글 2020 인쇄본 원점(±2px)이고, 행 소속과 순서는 관계형이다.
//! 측정 2026-12-28, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! resettled-housing-report.hwp: 전체 165쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 21쪽 100.00 / 100.00, 83쪽 99.55 / 99.35, 113쪽 100.00 / 100.00, 117쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.59(79쪽), fresh WASM 98.62(79쪽).
//! 증거: mydocs/pr/assets/issue_861_table_page_top/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::equation::layout::{LayoutBox, LayoutKind};
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs861/resettled-housing-report.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

/// 본문의 글자를 (기준선 y, 원점 x, 글자)로 모은다. 쪽 번호는 1부터.
fn glyphs(core: &DocumentCore, page: u32) -> Vec<(f64, f64, char)> {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let (mut found, mut stack) = (Vec::new(), vec![&tree.root]);
    while let Some(node) = stack.pop() {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
            for (ch, x) in run.text.chars().zip(positions) {
                if !ch.is_whitespace() {
                    found.push((node.bbox.y + run.baseline, node.bbox.x + x, ch));
                }
            }
        }
        if !matches!(
            node.node_type,
            RenderNodeType::Header | RenderNodeType::Footer
        ) {
            stack.extend(node.children.iter().rev());
        }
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

/// 글자가 없는 간격 행도 안 여백과 줄 상자를 차지하므로 쪽 끝에 들지 않으면 다음 쪽 첫머리로 간다.
/// 다음 쪽에서는 제목 행과 첫 글 행 사이에 그 빈 행이 놓인다.
#[test]
fn docs_861_blank_spacer_row_starts_the_next_page() {
    let core = open();
    assert_eq!(core.page_count(), 165);
    for (page, last, first, hancom) in [
        (112, "479298264245", "1,259", 192.3),
        (113, "19010914940", "2,181", 194.1),
        (117, "356,8127,28743,355389,744", "대덕구", 193.8),
    ] {
        let (before, after) = (glyphs(&core, page - 1), glyphs(&core, page));
        word(&before, last);
        let y = word(&after, first)[0].0;
        assert!(
            (y - hancom).abs() <= 2.0,
            "{page}쪽 {first} {y:.1}, 한글 {hancom}"
        );
        let mut lines: Vec<f64> = after.iter().map(|glyph| glyph.0).collect();
        lines.sort_by(f64::total_cmp);
        assert!(lines[0] < y - 10.0, "{page}쪽 제목 행이 {first} 위에 있다");
    }
}

/// 저장 오른쪽 탭 뒤 쪽 번호가 여백을 넘으면 글자 간격을 당겨 마지막 글자를 같은 자리에서 끝낸다.
#[test]
fn docs_861_right_tab_tail_ends_at_the_margin() {
    let page = glyphs(&open(), 21);
    let last = |text: &str, tail: &str| {
        let line = word(&page, text)[0].0;
        let row: Vec<_> = page
            .iter()
            .filter(|glyph| (glyph.0 - line).abs() < 1.0)
            .collect();
        let digits = &row[row.len() - tail.len()..];
        assert!(
            digits.iter().map(|glyph| glyph.2).eq(tail.chars()),
            "{text}"
        );
        digits.iter().map(|glyph| glyph.1).collect::<Vec<_>>()
    };
    for (text, tail) in [
        ("지역편입및주택의알선", "79"),
        ("위한지원체계", "84"),
        ("<참고문헌>", "87"),
        ("<부록1>", "89"),
        ("<부록3>", "103"),
    ] {
        let x = last(text, tail);
        let end = x[x.len() - 1];
        assert!(
            (end - 638.9).abs() <= 2.0,
            "{text} {tail} 끝 {end:.1}, 한글 638.9"
        );
    }
}

fn runs(value: &LayoutBox, x: f64, out: &mut Vec<(String, Vec<f64>)>) {
    let x = x + value.x;
    match &value.kind {
        LayoutKind::HancomGlyphs(run) => out.push((
            run.glyphs.clone(),
            run.positions.iter().map(|at| x + at).collect(),
        )),
        LayoutKind::Row(items) => items.iter().for_each(|item| runs(item, x, out)),
        LayoutKind::Fraction { numer, denom, .. } => {
            runs(numer, x, out);
            runs(denom, x, out);
        }
        _ => {}
    }
}

/// 글꼴 이름을 생략한 분수 수식도 구형 글자와 저장 폭의 비율을 쓴다. 관계 기호 하나뿐인 수식은
/// 저장 상자를 그대로 써서 뒤 본문을 밀지 않는다.
#[test]
fn docs_861_fraction_without_a_font_name_uses_the_stored_width() {
    let core = open();
    let tree = core.build_page_render_tree(82).expect("render tree");
    let (mut found, mut stack) = (Vec::new(), vec![&tree.root]);
    while let Some(node) = stack.pop() {
        if let RenderNodeType::Equation(equation) = &node.node_type {
            runs(&equation.layout_box, node.bbox.x, &mut found);
        }
        stack.extend(node.children.iter().rev());
    }
    for (text, hancom) in [("20", 355.2), ("200", 494.0)] {
        let (_, x) = found.iter().find(|run| run.0 == text).expect(text);
        assert!(
            (x[0] - hancom).abs() <= 2.0,
            "{text} {:.1}, 한글 {hancom}",
            x[0]
        );
    }
    let mut page = glyphs(&core, 11);
    page.retain(|glyph| glyph.0 > 550.0);
    let x = word(&page, "주택구입가격")[0].1;
    assert!((x - 411.8).abs() <= 2.0, "11쪽 ≥ 뒤 글 {x:.1}, 한글 411.8");
}

/// 글자 크기보다 한 픽셀 작게 저장한 `x` 상자는 줄을 높이지 않고, 떠 있는 표의 위 캡션은 저장 간격만큼
/// 표 본체 위에 붙는다.
#[test]
fn docs_861_one_letter_equation_keeps_the_line_and_the_caption_hugs_the_table() {
    let page = glyphs(&open(), 83);
    for (text, hancom) in [
        ("대출상한의", 186.6),
        ("첫해:", 560.0),
        ("상환금액=", 621.7),
    ] {
        let y = word(&page, text)[0].0;
        assert!((y - hancom).abs() <= 2.0, "{text} {y:.1}, 한글 {hancom}");
    }
}

/// 신명 신문명조의 굵은 한글은 원 HFT처럼 0.05em 을 더 전진한다.
#[test]
fn docs_861_bold_sinmyeong_newspaper_face_advances_further() {
    let page = glyphs(&open(), 2);
    let x = word(&page, "보고서를");
    let hancom = 19.05;
    let pitch = (x[3].1 - x[0].1) / 3.0;
    assert!(
        (pitch - hancom).abs() <= 0.3,
        "간격 {pitch:.2}, 한글 {hancom}"
    );
}
