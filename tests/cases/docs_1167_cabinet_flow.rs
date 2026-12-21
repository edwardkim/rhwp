//! 관계형·고정형 회귀 — 제38회 국무회의 모두발언의 본문 줄 간격과 자동 쪽 경계
//! 주석 갱신 2026-12-21 10:50 KST(+09:00), 새 파일.
//! 2026-12-21 500776c965에서 samples/docs1167/cabinet.hwpx와 pdf/docs1167/cabinet-hwpx-{2024,2020}.pdf를
//! visual_sweep.py --silhouette-only, 96 DPI로 대조했다. 색상 경계 보정 전 2px 실루엣 일치율은
//! 각 3쪽이며 1~3쪽 순으로 다음과 같다.
//! 한글 2024(13.0.0.564) Print, compat 2024 — Native 99.99 / 100.00 / 100.00% (최저 99.99%),
//! fresh WASM 99.97 / 99.99 / 99.99% (최저 99.97%).
//! 한글 2020(11.0.0.9172) Print, compat 2022 — Native 99.99 / 100.00 / 99.99% (최저 99.99%),
//! fresh WASM 99.99 / 100.00 / 99.98% (최저 99.98%).
//! mydocs/pr/assets/issue_1167_cabinet/{native,wasm}/after-{2024,2020}.tsv와 같은 위치의
//! review·overlay PNG에 근거한다. 쪽수와 줄 끝은 각 인쇄본에서, 본문 순서는 원본에서 확인했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};

struct Line {
    paragraph: usize,
    text: String,
    y: f64,
    bottom: f64,
}

fn text(node: &RenderNode) -> String {
    if let Kind::TextRun(run) = &node.node_type {
        return run.display_or_text().to_owned();
    }
    node.children.iter().map(text).collect()
}

fn collect_lines(node: &RenderNode, lines: &mut Vec<Line>) {
    if let Kind::TextLine(line) = &node.node_type {
        if let Some(paragraph) = line.para_index {
            lines.push(Line {
                paragraph,
                text: text(node),
                y: node.bbox.y,
                bottom: node.bbox.y + node.bbox.height,
            });
        }
        return;
    }
    for child in &node.children {
        collect_lines(child, lines);
    }
}

fn render(compat_2024: bool) -> [Vec<Line>; 3] {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs1167/cabinet.hwpx")).unwrap();
    doc.set_hangul2024_compat(compat_2024);
    assert_eq!(doc.page_count(), 3);
    let pages = std::array::from_fn(|page| {
        let mut lines = Vec::new();
        collect_lines(
            &doc.build_page_render_tree(page as u32).unwrap().root,
            &mut lines,
        );
        lines
    });
    let paragraphs = &doc.document().sections[0].paragraphs;
    let mut content = vec![String::new(); paragraphs.len()];
    let mut previous = 0;
    for line in pages.iter().flatten() {
        assert!(previous <= line.paragraph, "문단 순서 역전");
        content[line.paragraph].push_str(&line.text);
        previous = line.paragraph;
    }
    for (index, paragraph) in paragraphs.iter().enumerate() {
        assert_eq!(
            content[index], paragraph.text,
            "문단 {index} 본문 누락 또는 중복"
        );
    }
    pages
}

#[test]
fn shortened_body_moves_the_next_paragraph_by_one_line() {
    let [first, _, _] = render(true);
    let lines: Vec<_> = first.iter().filter(|l| l.paragraph == 4).collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].text.ends_with("여야 합"));
    assert!(lines[3].text.ends_with("논의하게 됩니다."));
    let next = first.iter().find(|l| l.paragraph == 5).unwrap();
    assert!(next.text.trim_start().starts_with("특히, 전세 사기"));
    let step = lines[3].y - lines[2].y;
    assert!(lines[3].bottom <= next.y);
    assert!((next.y - lines[3].y - step).abs() < 0.01);
}

#[test]
fn automatic_page_breaks_preserve_the_blank_line_and_split_sentence() {
    let [first, second, third] = render(true);
    let end = first.last().unwrap();
    assert_eq!(end.paragraph, 9);
    assert_eq!(
        end.text.trim(),
        "인을 위한 43조원의 명절 자금도 공급됩니다."
    );
    assert_eq!(second[0].paragraph, 10);
    assert!(second[0].text.trim_start().starts_with("특히, 긴 추석"));
    let [.., body, blank, start] = second.as_slice() else {
        panic!("두 번째 쪽 끝의 본문과 공백 문단")
    };
    assert_eq!(
        (body.paragraph, blank.paragraph, start.paragraph),
        (16, 17, 18)
    );
    assert!(blank.text.trim().is_empty());
    assert!(body.bottom <= blank.y && blank.y < blank.bottom && blank.bottom <= start.y);
    assert!(start.text.ends_with("개최됩"));
    assert_eq!(third[0].paragraph, 18);
    assert!(third[0].text.starts_with("니다. ‘기후산업국제박람회’"));
    assert_eq!(third.last().unwrap().text.trim(), "다.");
}

#[test]
fn original_metrics_keep_the_stored_fifth_line_and_page_breaks() {
    let [first, second, third] = render(false);
    let lines: Vec<_> = first.iter().filter(|l| l.paragraph == 4).collect();
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[4].text, "됩니다.");
    assert_eq!(second[0].paragraph, 9);
    assert!(second[0].text.starts_with("상공인을 위한 43조원"));
    assert_eq!(second.last().unwrap().paragraph, 17);
    assert_eq!(third[0].paragraph, 18);
    assert!(third[0].text.ends_with("개최"));
}
