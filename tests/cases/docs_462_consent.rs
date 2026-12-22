//! 관계형·고정형(쪽수) 회귀. 선행 공백 줄과 세로 위치가 같은 표도 자기 글줄 안에 놓인다.
//! 주석 갱신 2026-12-21T16:05:33+09:00 (새 파일).
//! 2026-12-21 한컴 2022 Print와 visual_sweep.py --silhouette-only --compat 2022, 96 DPI.
//! 색상 경계 보정 전 2px 실루엣 일치율(silhouette_raw_match_percent). 전체 1쪽.
//! 1쪽 및 전쪽 최저 Native 99.94%, fresh WASM 99.96%. 코드 ebd738dfd6.
//! samples/docs462/consent.hwp, pdf/docs462/consent-2022.pdf,
//! mydocs/verification/docs462/의 native.tsv, wasm.tsv 및 owner.png.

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
fn table_after_spaces_stays_inside_its_own_line() {
    let doc =
        DocumentCore::from_bytes(include_bytes!("../../samples/docs462/consent.hwp")).unwrap();
    assert_eq!(doc.page_count(), 1);
    let page = doc.build_page_render_tree(0).unwrap();
    let mut nodes = Vec::new();
    let mut text = String::new();
    collect(&page.root, &mut nodes, &mut text);

    let [outer, basic, privacy] = nodes
        .iter()
        .copied()
        .filter(|n| matches!(n.node_type, Kind::Table(_)))
        .collect::<Vec<_>>()[..]
    else {
        panic!("바깥 표와 두 중첩 표가 한 번씩 나와야 한다")
    };
    let body = outer
        .children
        .iter()
        .find(|cell| {
            matches!(cell.node_type, Kind::TableCell(_))
                && cell.children.iter().any(|n| std::ptr::eq(n, basic))
        })
        .expect("기본사항 표가 속한 본문 셀");
    let line = |para, index| {
        body.children.iter().find(|n| {
            matches!(&n.node_type, Kind::TextLine(l) if l.para_index == Some(para) && l.line_index == Some(index))
        }).expect("본문 셀의 저장 글줄")
    };
    let bottom = |n: &RenderNode| n.bbox.y + n.bbox.height;
    // 첫 공백 줄은 높이와 음수 간격이 상쇄된다. 둘째 줄의 표와 뒤쪽
    // 한 줄짜리 개인정보 표는 각각 위아래 바깥 여백을 자기 줄에 남긴다.
    let owner = line(2, 1);
    assert!((line(2, 0).bbox.y - owner.bbox.y).abs() < 0.01);
    for (table, para, host) in [(basic, 2, owner), (privacy, 7, line(7, 0))] {
        assert!(matches!(&table.node_type, Kind::Table(t) if t.para_index == Some(para)));
        assert!(
            host.bbox.y < table.bbox.y && bottom(table) < bottom(host),
            "문단 {para}의 표가 소유 줄을 벗어남"
        );
    }
    assert!(bottom(line(1, 0)) <= basic.bbox.y);
    assert!(bottom(basic) <= line(3, 0).bbox.y);
    assert!(bottom(line(3, 0)) <= privacy.bbox.y);
    assert!(bottom(privacy) <= line(9, 0).bbox.y);
    assert!(bottom(line(9, 0)) <= bottom(body));

    let mut rest = text.as_str();
    for label in [
        "기본사항",
        "생년월일",
        "사업자등록번호",
        "동의내용",
        "모두 동의하지 않음",
        "위 동의자",
    ] {
        assert_eq!(text.matches(label).count(), 1, "{label} 누락 또는 중복");
        rest = rest.split_once(label).expect("본문 순서").1;
    }
}
