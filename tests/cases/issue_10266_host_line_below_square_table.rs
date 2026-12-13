//! 관계형·고정형 — host 줄이 표 아래에 저장된 어울림 머리 표 뒤 제목 표·본문의 겹침 없음과 순서(관계형), 전체 쪽수 = 한컴 2쪽(고정형).
//! 주석 갱신: 2026-12-13 22:56 KST (신규 파일).
//! 측정: 2026-12-13 KST, head 3565c3bec4(upstream/devel 4782f3f6ab 위), scripts/visual_sweep.py --silhouette-only
//!   (색상 경계 보정 전 2px 내용 실루엣 raw, silhouette_raw_match_percent), 96 DPI, --compat 2024,
//!   기준 pdf/issue10266/police_press_square_header_host_line_below-2024.pdf (Hancom PDF 1.3.0.404,
//!   Hwp 2024 13.0.0.564, 전체 2쪽 = rhwp 2쪽).
//!   대상 1쪽(머리 표·제목 표): Native 99.81%, fresh WASM 99.81% (수정 전 devel 4782f3f6ab Native 53.94%).
//!   전쪽 최저: Native 99.81%(1쪽), fresh WASM 99.81%(1쪽).
//!   증거: mydocs/pr/assets/issue_10266/native/police_silhouette.tsv,
//!   mydocs/pr/assets/issue_10266/wasm/police_silhouette.tsv, 대표 PNG 같은 폴더.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10266/police_press_square_header_host_line_below.hwp";

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

/// 쪽의 본문 최상위 표(문단 번호, 상자). 셀 안 중첩 표는 제외한다.
fn body_tables(core: &DocumentCore, page: u32) -> Vec<(usize, BoundingBox)> {
    let tree = core
        .build_page_render_tree(page)
        .unwrap_or_else(|e| panic!("{}쪽 렌더 트리: {e:?}", page + 1));
    fn collect(node: &RenderNode, in_table: bool, out: &mut Vec<(usize, BoundingBox)>) {
        let is_table = matches!(node.node_type, RenderNodeType::Table(_));
        if let RenderNodeType::Table(table) = &node.node_type {
            if !in_table {
                if let Some(pi) = table.para_index {
                    out.push((pi, node.bbox));
                }
            }
        }
        for child in &node.children {
            collect(child, in_table || is_table, out);
        }
    }
    let mut out = Vec::new();
    collect(&tree.root, false, &mut out);
    out
}

fn table(tables: &[(usize, BoundingBox)], pi: usize) -> BoundingBox {
    tables
        .iter()
        .find(|(owner, _)| *owner == pi)
        .map(|(_, bbox)| *bbox)
        .unwrap_or_else(|| panic!("1쪽에 pi={pi} 표가 없다: {tables:?}"))
}

fn first_run_top(nodes: &[&RenderNode], needle: &str) -> f64 {
    nodes
        .iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(needle)))
        .map(|node| node.bbox.y)
        .unwrap_or_else(|| panic!("1쪽에 \"{needle}\" 글줄이 없다"))
}

#[test]
fn title_table_and_body_follow_the_header_whose_host_line_is_below_it() {
    let core = core();
    assert_eq!(core.page_count(), 2, "한컴 2024 Print 와 같은 2쪽");

    // 문단 2 = 어울림 머리 표(host 저장 줄 14780 = 표 바깥 상자 아래끝),
    // 문단 7 = 글자처럼 취급 제목 표(저장 줄 15280).
    let tables = body_tables(&core, 0);
    let header = table(&tables, 2);
    let title = table(&tables, 7);
    assert!(
        title.y >= header.y + header.height - 0.5,
        "제목 표({:.1}~{:.1})는 머리 표({:.1}~{:.1}) 아래에서 시작한다",
        title.y,
        title.y + title.height,
        header.y,
        header.y + header.height
    );

    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let first = first_run_top(&nodes, "이후에는 전 세계적으로");
    let second = first_run_top(&nodes, "경찰청은 코로나");
    assert!(
        first >= title.y + title.height - 0.5,
        "첫 본문({first:.1})은 제목 표 아래({:.1})에 온다",
        title.y + title.height
    );
    assert!(
        second > first,
        "둘째 본문 문단({second:.1})은 첫 본문({first:.1}) 뒤에 온다"
    );
}
