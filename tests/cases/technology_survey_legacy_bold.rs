//! 관계형(본문과 셀의 줄 소속·순서·간격) 및 고정형(쪽수). 문서 이슈 #1185.
//! 주석 갱신 2026-12-21T14:46:36+09:00
//! 2026-12-21 한컴 2024 Print pdf/technology-survey/62982-2024.pdf 대조.
//! a819072ff30a0caf78ee844de66cc45529c5d0d3, visual_sweep.py --silhouette-only, 96 DPI.
//! 색상 경계 보정 전 2px 내용 실루엣 silhouette_raw_match_percent.
//! 4쪽 중 1·2쪽 Native Skia 99.95%, 99.70%, fresh WASM 99.92%, 99.68%.
//! 전쪽 최저 Native 99.70%, fresh WASM 99.68%.
//! 근거 mydocs/verification/technology-survey/native.tsv 및 mydocs/verification/technology-survey/wasm.tsv.
//! 저장본은 ‘장비 개발’의 마지막 글자와 반도체 장비 설명의 ‘으로 함’을 다음 줄로 넘긴다.
//! 독립 Print에서는 전자가 한 줄에 들어가고 후자의 설명은 두 줄이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn collect_lines(node: &RenderNode, lines: &mut Vec<(String, f64)>) {
    if let RenderNodeType::TextLine(_) = &node.node_type {
        let mut text = String::new();
        for child in &node.children {
            if let RenderNodeType::TextRun(run) = &child.node_type {
                text.push_str(&run.text);
            }
        }
        lines.push((text.trim().to_owned(), node.bbox.y));
        return;
    }
    for child in &node.children {
        collect_lines(child, lines);
    }
}

fn unique(lines: &[(String, f64)], needle: &str) -> usize {
    let mut indices = lines
        .iter()
        .enumerate()
        .filter(|(_, (s, _))| s.contains(needle));
    let i = indices.next().unwrap_or_else(|| panic!("누락 {needle}")).0;
    assert!(indices.next().is_none(), "중복 {needle}");
    i
}

fn document() -> DocumentCore {
    DocumentCore::from_bytes(include_bytes!("../../samples/technology-survey/62982.hwp")).unwrap()
}

#[test]
fn body_reclaims_the_last_syllable_and_moves_the_following_note() {
    let mut doc = document();
    let saved = &doc.document().sections[0].paragraphs[22].line_segs;
    assert_eq!(
        saved.iter().map(|l| l.text_start).collect::<Vec<_>>(),
        [0, 46]
    );
    for compat in [false, true, false] {
        doc.set_hangul2024_compat(compat);
        assert_eq!(doc.page_count(), 4);
        let mut lines = Vec::new();
        collect_lines(&doc.build_page_render_tree(0).unwrap().root, &mut lines);
        let i = unique(&lines, "(수요창출형)");
        if !compat {
            assert!(lines[i].0.ends_with("장비 개"));
            assert_eq!(lines[i + 1].0, "발");
            continue;
        }
        assert!(lines[i].0.ends_with("방송 분야 장비 개발"));
        let note = unique(&lines, "7대 장비상용화 기술개발은");
        let next = unique(&lines, "공통핵심기술개발 (개발기간");
        assert_eq!(i + 1, note);
        assert!(lines[i - 1].0.ends_with("그린수송 분야의 장비 개발"));
        let step = lines[i].1 - lines[i - 1].1;
        let gap = lines[note].1 - lines[i].1;
        // 인쇄본에서 주석은 바로 다음 줄이고, 다음 소제목 앞에만 빈 줄이 있다.
        assert!(gap > 0.0 && gap < 2.0 * step);
        assert!(next > note && lines[next].1 - lines[note].1 > gap);
    }
}

#[test]
fn adjacent_cell_descriptions_keep_printed_word_boundaries() {
    let mut doc = document();
    doc.set_hangul2024_compat(true);
    let mut lines = Vec::new();
    collect_lines(&doc.build_page_render_tree(1).unwrap().root, &mut lines);
    let a = unique(&lines, "반도체 제조공정");
    let b = unique(&lines, "TFT-LCD, OLED");
    assert!(lines[a].0.ends_with("조립/패키징"));
    assert_eq!(
        lines[a + 1].0,
        "장비, 검사(테스트) 장비, 측정분석(MI) 장비를 대상으로 함"
    );
    assert!(lines[a].1 < lines[a + 1].1 && lines[a + 1].1 < lines[b].1);
    assert!(lines[b].0.ends_with("디스플레이 패"));
    assert!(lines[b + 1].0.starts_with("널 및 모듈의 제작"));
    assert_eq!(lines[b + 3].0, "측정 장비");
}
