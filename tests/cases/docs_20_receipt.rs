//! 관계형·고정형(쪽수) 회귀. 날짜 필드가 있는 셀에서 단 전환 간격과 뒤 서명란을 보존한다.
//! 주석 갱신 2026-12-21T22:38:55+09:00 (새 파일).
//! 2026-12-21 한컴 2022 Print, visual_sweep.py --silhouette-only --compat 2022, 96 DPI.
//! 색상 경계 보정 전 2px 실루엣 일치율(silhouette_raw_match_percent), 총 2쪽.
//! 1·2쪽 및 전쪽 최저 Native 100.00%, fresh WASM 100.00%. 제품 코드 73fd05d8b5.
//! samples/docs20/receipt.hwp, pdf/docs20/receipt-2022.pdf,
//! mydocs/verification/docs20/의 native.tsv, wasm.tsv, transition.png 및 signature.png.

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType as Kind};
use rhwp::DocumentCore;

fn collect<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>, text: &mut String) {
    nodes.push(node);
    if let Kind::TextRun(run) = &node.node_type {
        text.push_str(run.display_or_text());
    }
    for child in &node.children {
        collect(child, nodes, text);
    }
}

#[test]
fn date_field_keeps_the_section_gap_at_the_column_transition() {
    let doc = DocumentCore::from_bytes(include_bytes!("../../samples/docs20/receipt.hwp")).unwrap();
    assert_eq!(doc.page_count(), 2);
    let front = doc.build_page_render_tree(0).unwrap();
    let mut nodes = Vec::new();
    let mut text = String::new();
    collect(&front.root, &mut nodes, &mut text);
    let cell = |row| {
        nodes
            .iter()
            .copied()
            .find(|n| matches!(&n.node_type, Kind::TableCell(c) if c.row == row && c.col == 0))
            .unwrap()
    };
    let statement = cell(7);
    let line = |para| {
        statement.children.iter().find(|n| matches!(&n.node_type,Kind::TextLine(l) if l.para_index == Some(para) && l.line_index == Some(0))).unwrap()
    };
    let bottom = |n: &RenderNode| n.bbox.y + n.bbox.height;
    // 첫 단의 마지막 줄과 새 단의 첫 빈 줄 사이에는 구역 정의의 간격이 들어간다.
    // 같은 단에서 날짜 줄로 넘어갈 때는 일반 줄간격으로 돌아간다.
    let gap = f64::from(doc.document().sections[0].section_def.column_spacing) * 96.0 / 7200.0;
    let between = line(5).bbox.y - bottom(line(4));
    let ordinary = line(6).bbox.y - bottom(line(5));
    assert!(
        (between - gap).abs() < 0.01,
        "단 전환 {between}, 구역 간격 {gap}"
    );
    assert!(between < ordinary);
    assert!((line(7).bbox.y - bottom(line(6)) - ordinary).abs() < 0.01);

    let mut date = String::new();
    collect(line(6), &mut Vec::new(), &mut date);
    assert_eq!(date.trim(), "20    .    .   .");
    assert!(bottom(line(6)) < line(8).bbox.y);
    assert!(bottom(line(8)) <= bottom(statement));
    assert!(bottom(statement) < cell(10).bbox.y);

    let compact: String = text.split_whitespace().collect();
    let mut rest = compact.as_str();
    for token in [
        "참여하지않겠습니다.",
        "20...",
        "피압수자(제출자):",
        "위피압수자를",
        "군사법경찰관",
    ] {
        assert_eq!(compact.matches(token).count(), 1, "{token}");
        rest = rest.split_once(token).unwrap().1;
    }
    assert!(!compact.contains("복제본목록"));
    let back = doc.build_page_render_tree(1).unwrap();
    let mut back_text = String::new();
    collect(&back.root, &mut Vec::new(), &mut back_text);
    assert_eq!(back_text.matches("복제본 목록").count(), 1);
    assert!(!back_text.contains("군사법경찰관"));
}
