//! 관계형·고정형(쪽수) 회귀. 배경 표 아래의 보도 시점과 제목이 순서대로 놓인다.
//! 주석 갱신 2026-12-21T14:19:31+09:00 (새 파일).
//! 2026-12-21 한컴 2022 Print와 visual_sweep.py --silhouette-only --compat 2022, 96 DPI.
//! 색상 경계 보정 전 2px 실루엣 일치율(silhouette_raw_match_percent). 전체 1쪽.
//! 1쪽 및 전쪽 최저 Native 100.00%, fresh WASM 99.97%. 코드 dd79c61b61.
//! samples/docs123/airport.hwpx, pdf/docs123/airport-2022.pdf,
//! mydocs/verification/docs123/의 native.tsv, wasm.tsv 및 첫 쪽 비교 PNG.

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};
use rhwp::DocumentCore;

fn nodes<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        nodes(child, out);
    }
}

#[test]
fn reporting_time_clears_the_background_table_after_a_shortened_empty_line() {
    let doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs123/airport.hwpx")).unwrap();
    assert_eq!(doc.page_count(), 1);
    let page = doc.build_page_render_tree(0).unwrap();
    let mut all = Vec::new();
    nodes(&page.root, &mut all);

    let table = |owner| {
        let mut found = all.iter().copied().filter(|n| {
            matches!(&n.node_type, Kind::Table(t) if t.para_index == Some(owner) && t.cell_context.is_none())
        });
        let node = found.next().expect("본문 표 누락");
        assert!(found.next().is_none(), "문단 {owner}의 표 중복");
        node
    };
    let masthead = table(0);
    let timing = table(3);
    let title = table(5);
    let quote = table(8);
    let mut cell = Vec::new();
    nodes(timing, &mut cell);
    let mut text = String::new();
    for n in cell {
        if let Kind::TextRun(r) = &n.node_type {
            text.push_str(r.display_or_text());
            // 두 표의 바깥 상자는 겹칠 수 있지만 시점 글자는 배경 표 선 아래에 있다.
            assert!(
                n.bbox.y >= masthead.bbox.y + masthead.bbox.height,
                "보도 시점이 배경 표 선과 겹침"
            );
            assert!(n.bbox.y + n.bbox.height <= timing.bbox.y + timing.bbox.height);
        }
    }
    assert_eq!(text.matches("보도시점").count(), 1);
    assert!(timing.bbox.y + timing.bbox.height <= title.bbox.y);
    assert!(title.bbox.y + title.bbox.height <= quote.bbox.y);

    // 첫 문단의 lineSeg는 1500 HU 높이와 -600 HU 간격을 기록한다.
    // 배경 표가 차지하는 물리 높이와 독립적으로 다음 줄은 900 HU 전진한다.
    let column = all
        .iter()
        .find(|n| matches!(n.node_type, Kind::Column(0)))
        .unwrap();
    let next = column
        .children
        .iter()
        .find(|n| matches!(&n.node_type, Kind::TextLine(l) if l.para_index == Some(1)))
        .unwrap();
    let paragraphs = &doc.document().sections[0].paragraphs;
    let step = paragraphs[1].line_segs[0].vertical_pos - paragraphs[0].line_segs[0].vertical_pos;
    assert!((next.bbox.y - column.bbox.y - f64::from(step) * 96.0 / 7200.0).abs() < 0.1);
}
