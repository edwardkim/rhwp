//! 관계형·고정형(쪽수) 회귀. 병합 셀의 그림과 폭 없는 앵커 줄이 같은 공간을 쓴다.
//! 주석 갱신 2026-12-21T20:41:19+09:00 (새 파일).
//! 2026-12-21 한컴 2022 Print, visual_sweep.py --silhouette-only --compat 2022, 96 DPI.
//! 색상 경계 보정 전 2px 실루엣 일치율(silhouette_raw_match_percent). 전체 1쪽.
//! 1쪽 및 전쪽 최저 Native 99.85%, fresh WASM 99.84%. 제품 코드 f1febb3d4f.
//! samples/docs103/notice.hwp, pdf/docs103/notice-2022.pdf,
//! mydocs/verification/docs103/의 native.tsv, wasm.tsv, header.png 및 title.png.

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
fn picture_in_merged_cell_shares_its_anchor_and_preserves_adjacent_rows() {
    let doc = DocumentCore::from_bytes(include_bytes!("../../samples/docs103/notice.hwp")).unwrap();
    assert_eq!(doc.page_count(), 1);
    let page = doc.build_page_render_tree(0).unwrap();
    let mut nodes = Vec::new();
    let mut text = String::new();
    collect(&page.root, &mut nodes, &mut text);
    let table = nodes
        .iter()
        .find(|n| matches!(&n.node_type, Kind::Table(t) if t.para_index == Some(1)))
        .unwrap();
    let cell = |row, col| {
        table
            .children
            .iter()
            .find(|n| matches!(&n.node_type, Kind::TableCell(c) if (c.row,c.col) == (row,col)))
            .unwrap()
    };
    let bottom = |n: &RenderNode| n.bbox.y + n.bbox.height;
    let logo = cell(1, 0);
    let date = cell(1, 3);
    let release = cell(2, 3);
    let contact = cell(3, 0);
    let title = cell(5, 0);

    // 오른쪽의 두 행은 한컴 인쇄본과 저장 셀 모두 날짜 행이 더 높다.
    // 왼쪽의 그림과 빈 줄을 연달아 놓으면 배포 문구 행이 더 커진다.
    assert!(date.bbox.height > release.bbox.height);
    assert!((date.bbox.y - logo.bbox.y).abs() < 0.01);
    assert!((bottom(date) - release.bbox.y).abs() < 0.01);
    assert!((bottom(release) - bottom(logo)).abs() < 0.01);
    assert!((bottom(logo) - contact.bbox.y).abs() < 0.01);
    assert!(bottom(contact) < title.bbox.y);

    let mut contents = Vec::new();
    collect(logo, &mut contents, &mut String::new());
    let images = contents
        .iter()
        .filter(|n| matches!(n.node_type, Kind::Image(_)))
        .collect::<Vec<_>>();
    let [image] = images.as_slice() else {
        panic!("병합 셀에 로고가 한 번만 나와야 한다")
    };
    let top_gap = image.bbox.y - logo.bbox.y;
    let bottom_gap = bottom(logo) - bottom(image);
    assert!(
        top_gap > 0.0 && (top_gap - bottom_gap).abs() < 0.01,
        "위 {top_gap}, 아래 {bottom_gap}"
    );
    assert_eq!(
        nodes
            .iter()
            .filter(|n| matches!(n.node_type, Kind::Image(_)))
            .count(),
        3
    );

    let following = nodes
        .iter()
        .find(|n| matches!(&n.node_type,Kind::TextRun(t) if t.display_or_text().contains("과장급")))
        .unwrap();
    assert!(bottom(title) <= following.bbox.y);
    let compact: String = text.split_whitespace().collect();
    let mut rest = compact.as_str();
    for token in [
        "배포즉시보도해주시기바랍니다.",
        "홍보담당관실",
        "국민권익위원회인사",
        "과장급전보",
        "국제교류담당관",
    ] {
        assert_eq!(compact.matches(token).count(), 1, "{token}");
        rest = rest.split_once(token).unwrap().1;
    }
}
