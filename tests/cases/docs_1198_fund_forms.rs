//! 관계형·고정형 회귀 — rhwp-issue-docs #1198 광주시 기금 서식의 강제 줄 나눔과 서명란 정렬
//! 주석 갱신 2026-12-18 04:31 KST(+09:00), 새 파일.
//! 2026-12-18 한글 2024 Print 원본 pdf/docs1198/fund-forms-2024.pdf와
//! visual_sweep.py --silhouette-only --dpi 96 --compat 2024로 대조했다.
//! 색상 경계 보정 전 2px silhouette_raw_match_percent, 세 출력 모두 6쪽.
//! 2쪽 Native 42.53% → 99.68%, fresh WASM 99.65%. 3쪽 Native 96.22% → 100.00%, fresh WASM 100.00%.
//! 전쪽 최저 Native 99.68%, fresh WASM 99.65%. mydocs/pr/assets/docs1198/에 TSV와 PNG를 보존한다.
//! 쪽수는 한컴 인쇄본에 고정하고 글줄과 표의 순서, 간격, 오른쪽 여백은 관계로 확인한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::style::Alignment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};

fn load() -> DocumentCore {
    let mut doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs1198/fund-forms.hwp")).unwrap();
    doc.set_hangul2024_compat(true);
    doc
}

fn column(n: &RenderNode) -> Option<&RenderNode> {
    if matches!(n.node_type, Kind::Column(0)) {
        return Some(n);
    }
    n.children.iter().find_map(column)
}

fn lines(c: &RenderNode, pi: usize) -> Vec<&RenderNode> {
    c.children
        .iter()
        .filter(|n| matches!(&n.node_type,Kind::TextLine(l) if l.para_index==Some(pi)))
        .collect()
}

fn table(c: &RenderNode, pi: usize) -> &RenderNode {
    let mut tables=c.children.iter().filter(|n|matches!(&n.node_type,Kind::Table(t) if t.para_index==Some(pi)&&t.cell_context.is_none()));
    let t = tables.next().expect("본문 표");
    assert!(tables.next().is_none(), "표 중복");
    t
}

fn text(n: &RenderNode) -> String {
    if let Kind::TextRun(r) = &n.node_type {
        return r.display_or_text().to_owned();
    }
    n.children.iter().map(text).collect()
}

#[test]
fn forced_blank_lines_keep_loan_table_between_clauses() {
    let doc = load();
    assert_eq!(doc.page_count(), 6);
    let p = &doc.document().sections[1].paragraphs[2];
    assert_eq!(p.text, "\n");
    let page = doc.build_page_render_tree(1).unwrap();
    let c = column(&page.root).unwrap();
    assert_eq!(lines(c, 1).len(), 1);
    let blank = lines(c, 2);
    assert_eq!(blank.len(), 2, "강제 줄 나눔 양쪽의 빈 줄");
    let title = lines(c, 3);
    for (a, b) in [(blank[0], blank[1]), (blank[1], title[0])] {
        assert!(a.bbox.y + a.bbox.height <= b.bbox.y);
    }
    let before = lines(c, 9);
    let after = lines(c, 11);
    assert_eq!((before.len(), after.len()), (1, 1));
    let t = table(c, 10);
    assert!(text(before[0]).contains("융자금액"));
    assert!(text(t).contains("신청부서"));
    assert!(text(after[0]).contains("실제"));
    assert!(before[0].bbox.y + before[0].bbox.height <= t.bbox.y);
    assert!(t.bbox.y + t.bbox.height <= after[0].bbox.y);
}

#[test]
fn right_aligned_signatures_keep_spaces_outside_alignment_width() {
    let doc = load();
    let page = doc.build_page_render_tree(2).unwrap();
    let c = column(&page.root).unwrap();
    let model = doc.document();
    for (pi, count, label) in [(36, 2, "직인"), (37, 6, "융자기관")] {
        let p = &model.sections[1].paragraphs[pi];
        assert_eq!(
            model.doc_info.para_shapes[p.para_shape_id as usize].alignment,
            Alignment::Right
        );
        assert_eq!(p.text, " ".repeat(count));
        let (index, source) = p
            .controls
            .iter()
            .enumerate()
            .find_map(|(i, v)| match v {
                Control::Table(t) if t.common.treat_as_char => Some((i, t)),
                _ => None,
            })
            .unwrap();
        assert_eq!(p.control_text_positions()[index], 0);
        let t = table(c, pi);
        assert!(text(t).contains(label));
        let row = lines(c, pi);
        assert_eq!(row.len(), 1);
        assert_eq!(text(row[0]), p.text);
        let margin = f64::from(source.outer_margin_right) * 96.0 / 7200.0;
        let gap = c.bbox.x + c.bbox.width - (t.bbox.x + t.bbox.width + margin);
        assert!(gap.abs() < 0.1, "서명란 {pi}의 남는 폭 {gap}");
    }
    let upper = table(c, 36);
    assert!(upper.bbox.y + upper.bbox.height <= table(c, 37).bbox.y);
}
