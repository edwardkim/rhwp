//! 관계형. 문서 #727의 쪽 번호 시작 쪽, 글머리표 문단 둘째 줄 표의 가로 자리, 그림자 붙은 네모 글머리표를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T04:20:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #727 upgrade-agency-interim-report.hwp: 전체 81쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 3쪽 100.00 / 100.00, 4쪽 100.00 / 99.58, 7쪽 100.00 / 99.76, 81쪽 100.00 / 100.00.
//!   전쪽 최저: Native 97.50(47쪽), fresh WASM 97.49(47쪽).
//! 증거: mydocs/pr/assets/issue_727_page_number/upgrade/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{PageRenderTree, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs727/upgrade-agency-interim-report.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 81);
    core
}

fn page(core: &DocumentCore, number: u32) -> PageRenderTree {
    core.build_page_render_tree(number - 1)
        .expect("render tree")
}

/// `keep` 이 고른 노드를 그리는 순서로 모은다.
fn pick<'a, T>(root: &'a RenderNode, keep: impl Fn(&'a RenderNode) -> Option<T>) -> Vec<T> {
    let (mut found, mut stack) = (Vec::new(), vec![root]);
    while let Some(node) = stack.pop() {
        found.extend(keep(node));
        stack.extend(node.children.iter().rev());
    }
    found
}

fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

/// 새 쪽 번호와 꼬리말을 가진 공백 줄은 표가 다음 쪽으로 넘어가도 3쪽에 남는다. 그래서 번호는 3쪽이 1이다.
#[test]
fn docs_727_the_new_page_number_starts_where_its_line_stays() {
    let core = open();
    for (number, label) in [(3, "79-1"), (4, "79-2"), (81, "79-79")] {
        let text: String = shown(&page(&core, number).root)
            .split_whitespace()
            .collect();
        assert!(text.ends_with(label), "{number}쪽 {text}");
    }
    let text = shown(&page(&core, 2).root);
    assert!(!text.contains("79-"), "{text}");
}

/// 글머리표 문단의 둘째 줄 표는 첫 줄 본문과 같은 자리에서 시작한다. 다른 문단을 편집해도 그대로다.
#[test]
fn docs_727_a_table_on_the_second_list_line_starts_under_the_text() {
    let mut core = open();
    let gap = |core: &DocumentCore| {
        let tree = page(core, 7);
        let table = pick(&tree.root, |node| match &node.node_type {
            RenderNodeType::Table(table) if table.para_index == Some(54) => Some(node.bbox.x),
            _ => None,
        })[0];
        let text = pick(&tree.root, |node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run.para_index == Some(54) && run.text.contains("연구수행방법") =>
            {
                Some(node.bbox.x)
            }
            _ => None,
        })[0];
        table - text
    };
    let saved = gap(&core);
    assert!(saved.abs() < 0.5, "{saved}");
    core.insert_text_native(0, 50, 0, "가").expect("insert");
    let edited = gap(&core);
    assert!((edited - saved).abs() < 0.5, "{saved} {edited}");
}

/// 글머리표 U+F071 은 가는 전각 네모가 아니라 오른쪽·아래에 그림자가 붙은 네모 틀이다.
#[test]
fn docs_727_the_shadowed_square_bullet_keeps_its_shape() {
    let svg = open().render_page_svg_native(3).expect("svg");
    assert_eq!(svg.matches("fill-rule=\"evenodd\"").count(), 2);
    // 도형 위에 겹친 투명 글자는 복사·검색용이며, 보이는 네모 글자는 남지 않는다.
    assert_eq!(
        svg.matches('□').count(),
        svg.matches("fill-opacity=\"0\">□<").count()
    );
    assert!(!svg.contains('\u{f071}'));
}

/// 폭이 A4와 같은 짧은 사용자 용지는 인쇄 장치의 세로 축을 그대로 쓴다.
/// 한글 2020 인쇄본의 47쪽 MediaBox가 595 × 425 pt이며, 원본 BMP를 그대로 담은
/// XObject의 표시 영역은 위에서 195.406~378.218 pt이다.
#[test]
fn short_paper_print_bitmap_retains_the_document_device_height() {
    use rhwp::paint::RenderProfile;

    fn find_frame(value: &serde_json::Value) -> Option<&serde_json::Value> {
        match value {
            serde_json::Value::Object(fields) => fields
                .get("imagePrintFrame")
                .or_else(|| fields.values().find_map(find_frame)),
            serde_json::Value::Array(items) => items.iter().find_map(find_frame),
            _ => None,
        }
    }

    let core = open();
    let page = page(&core, 47);
    let layer = |profile| {
        let tree = core
            .build_page_layer_tree_with_profile(46, profile)
            .unwrap();
        serde_json::from_str::<serde_json::Value>(&tree.to_json()).unwrap()
    };
    let print = layer(RenderProfile::Print);
    let frame = find_frame(&print).expect("47쪽 BMP 인쇄 프레임");
    let paper_hu = frame[1].as_f64().unwrap();
    assert_eq!(paper_hu, (page.root.bbox.height * 75.0).round());
    assert!(find_frame(&layer(RenderProfile::Screen)).is_none());
}
