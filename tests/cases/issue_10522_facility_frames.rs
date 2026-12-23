//! 관계형: 중첩 그림 캡션, 분할 표 뒤 호스트 줄, 첫 조각 각주, 인용부호 칸을 보호한다.
//! 측정: 2026-12-23, 한컴 2020 Print, compat 2022, 96 DPI, Native/fresh WASM raw TSV.
//! 증거: mydocs/tech/investigations/issue10522/facility-frames.md.
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue8891/1480000-201900510_facility_pollution_study.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    core
}

fn collect<'a>(node: &'a RenderNode, output: &mut Vec<&'a RenderNode>) {
    output.push(node);
    for child in &node.children {
        collect(child, output);
    }
}

fn text(node: &RenderNode) -> String {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        return run.text.clone();
    }
    node.children.iter().map(text).collect()
}

fn table<'a>(nodes: &[&'a RenderNode], pi: usize) -> &'a RenderNode {
    nodes.iter().copied().find(|node| matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index==Some(pi))).unwrap()
}

fn line<'a>(nodes: &[&'a RenderNode], prefix: &str) -> &'a RenderNode {
    nodes
        .iter()
        .copied()
        .find(|node| {
            matches!(node.node_type, RenderNodeType::TextLine(_)) && text(node).starts_with(prefix)
        })
        .unwrap()
}

#[test]
fn nested_picture_caption_follows_its_own_picture() {
    let core = core();
    let page = core.build_page_render_tree(22).unwrap();
    let mut nodes = Vec::new();
    collect(&page.root, &mut nodes);
    let images: Vec<_> = nodes
        .iter()
        .copied()
        .filter(|n| matches!(n.node_type, RenderNodeType::Image(_)))
        .collect();
    assert_eq!(images.len(), 2);
    let captions: Vec<_> = nodes
        .iter()
        .copied()
        .filter(|n| {
            matches!(n.node_type, RenderNodeType::TextLine(_))
                && text(n).contains("투입물질에 대한 국내 법규 적용 파악")
        })
        .collect();
    assert_eq!(captions.len(), 1, "중첩 그림 캡션 누락·중복");
    assert!(captions[0].bbox.y > images[1].bbox.y + images[1].bbox.height);
    assert!(
        (captions[0].bbox.y - (images[1].bbox.y + images[1].bbox.height) - 850.0 / 75.0).abs()
            < 1.0
    );
}

#[test]
fn saved_host_lines_follow_the_table_frame() {
    let core = core();
    let page = core.build_page_render_tree(28).unwrap();
    let mut nodes = Vec::new();
    collect(&page.root, &mut nodes);
    let t = table(&nodes, 416);
    let l = line(&nodes, "제지산업은");
    assert!(
        l.bbox.y > t.bbox.y + t.bbox.height + 20.0,
        "빈 호스트 줄이 끝 조각 뒤에 남아야 한다"
    );
    assert!((l.bbox.y - (t.bbox.y + t.bbox.height) - 25.35).abs() < 1.0);
    let page = core.build_page_render_tree(79).unwrap();
    let mut nodes = Vec::new();
    collect(&page.root, &mut nodes);
    let t = table(&nodes, 725);
    let l = line(&nodes, "다.(시행규칙)");
    let later = table(&nodes, 726);
    assert!(l.bbox.y > t.bbox.y + t.bbox.height + 25.0 && l.bbox.y < later.bbox.y);
    assert!((later.bbox.y - 505.7).abs() <= 2.0);
}

#[test]
fn first_cellbreak_fragment_owns_complete_notes() {
    let core = core();
    for (start, end, first_note, last_note) in [
        (192, 195, "NESHAPS", "폐기물관리법상"),
        (196, 198, "2013, KONETIC", "기술현황조사 보고서"),
        (199, 201, "산업폐수의 발생과 처리", "KONETIC, 2013년 기준"),
    ] {
        let mut source_count = 0;
        for p in start..=end {
            let page = core.build_page_render_tree(p - 1).unwrap();
            let mut nodes = Vec::new();
            collect(&page.root, &mut nodes);
            let notes = nodes
                .iter()
                .filter(|n| matches!(n.node_type, RenderNodeType::FootnoteArea))
                .map(|n| text(n))
                .collect::<String>();
            if notes.contains(first_note) && notes.contains(last_note) {
                assert_eq!(p, start, "전체 각주가 첫 저장 조각에 속해야 한다");
                source_count += 1;
            }
        }
        assert_eq!(source_count, 1);
    }
}
