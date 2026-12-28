//! 관계형·고정형 회귀. 저장 줄이 없는 문단의 넓은 표 앞에서 줄을 차지하는 제어와 표 사이 간격을 보존한다.
//! 주석 갱신 2026-12-30 07:15 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 17669757 전체 2쪽 순서로 Native / fresh WASM 일치율(%)을 기록했다. 표 윗변은 독립 PDF 192dpi 확대 판독.
//! 99.50, 99.44 / 99.51, 99.44 (전쪽 최저 99.44 / 99.44).
//! 근거 mydocs/pr/assets/oldest3_20261230/11067/17669757/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest3_20261230/11067.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn table(node: &RenderNode, para: usize, control: usize) -> Option<BoundingBox> {
    if matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(para)
        && t.control_index == Some(control) && t.cell_context.is_none())
    {
        return Some(node.bbox);
    }
    node.children
        .iter()
        .find_map(|child| table(child, para, control))
}

#[test]
fn issue_11067_unstored_markers_and_following_inline_tables_keep_their_line_spacing() {
    let bytes = std::fs::read("samples/issue11067/17669757.hwp").unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(doc.page_count(), 2);
    let section = &doc.document().sections[0];
    let page = &section.section_def.page_def;
    let px = 96.0 / 7200.0;

    // 같은 줄의 두 표는 유지하고, 본문 누름틀이 큰 표와 함께 앞 줄로 붙지 않는다.
    assert!(matches!(
        &section.paragraphs[2].controls[2],
        Control::Field(_)
    ));
    let first = doc.build_page_render_tree(0).unwrap();
    let left = table(&first.root, 2, 0).unwrap();
    let right = table(&first.root, 2, 1).unwrap();
    let large = table(&first.root, 2, 3).unwrap();
    assert!(left.x + left.width < right.x && left.y < right.y + right.height);
    assert!((left.y - 240.2).abs() <= 2.0 && (right.y - 194.8).abs() <= 2.0);
    assert!((large.y - 395.6).abs() <= 2.0, "{large:?}");
    let gap = large.y - (right.y + right.height);
    // 11pt 한 줄과 두 표 사이의 바깥 여백.
    assert!((gap - (1100.0 + 140.0 + 140.0) * px).abs() < 1.0, "{gap}");

    // 쪽 기준 표는 앞 쪽에 남아도, 본문보다 1 HU 큰 다음 표는 제어 줄을 소비한다.
    let Control::Table(title) = &section.paragraphs[3].controls[1] else {
        panic!("산출기초조사서 제목 표 누락")
    };
    assert_eq!(
        title.common.width,
        page.width - page.margin_left - page.margin_right + 1
    );
    assert!(table(&first.root, 3, 0).is_some());
    let second = doc.build_page_render_tree(1).unwrap();
    let heading = table(&second.root, 3, 1).unwrap();
    let detail = table(&second.root, 3, 2).unwrap();
    let body = f64::from(page.margin_top + page.margin_header) * px;
    assert!((heading.y - body - 1760.0 * px).abs() < 1.0, "{heading:?}");
    let gap = detail.y - (heading.y + heading.height);
    assert!((gap - (660.0 + 140.0) * px).abs() < 1.0, "{gap}");
    assert!((detail.y - 217.0).abs() <= 2.0, "{detail:?}");
}
