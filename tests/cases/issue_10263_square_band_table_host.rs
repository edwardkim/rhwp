//! 관계형·고정형 — 차선 없는 어울림 머리 표 뒤 자리차지 제목 표의 겹침 없음·본문 순서(관계형), 전체 쪽수 = 한컴 3쪽(고정형).
//! 주석 갱신: 2026-12-13 15:15 KST (신규 파일).
//! 측정: 2026-12-13 KST, head c9d684c6c9(upstream/devel 46e99245f7 위), scripts/visual_sweep.py --silhouette-only
//!   (색상 경계 보정 전 2px 내용 실루엣 raw, silhouette_raw_match_percent), 96 DPI, --compat 2024,
//!   기준 pdf/issue10263/press_release_square_header_title_table-2024.pdf (Hancom PDF 1.3.0.404,
//!   Hwp 2024 13.0.0.564, 전체 3쪽 = rhwp 3쪽).
//!   대상 1쪽(머리 표·제목 표): Native 99.35%, fresh WASM 99.36% (수정 전 Native 42.27%).
//!   전쪽 최저: Native 99.35%(1쪽), fresh WASM 99.36%(1쪽).
//!   증거: mydocs/pr/assets/issue_10263/native/press_silhouette.tsv,
//!   mydocs/pr/assets/issue_10263/wasm/press_silhouette.tsv, 대표 PNG 같은 폴더.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10263/press_release_square_header_title_table.hwp";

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

#[test]
fn title_table_starts_below_the_full_width_square_header() {
    let core = core();
    assert_eq!(core.page_count(), 3, "한컴 2024 Print 와 같은 3쪽");

    let tables = body_tables(&core, 0);
    let header = table(&tables, 0);
    let title = table(&tables, 1);
    assert!(
        title.y >= header.y + header.height - 0.5,
        "제목 표({:.1}~{:.1})는 차선 없는 어울림 머리 표({:.1}~{:.1}) 아래에서 시작한다",
        title.y,
        title.y + title.height,
        header.y,
        header.y + header.height
    );

    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let body_top = nodes
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains("국립축산과학원"))
        })
        .map(|node| node.bbox.y)
        .expect("1쪽 첫 본문 문단");
    assert!(
        body_top >= title.y + title.height - 0.5,
        "첫 본문({body_top:.1})은 제목 표 아래({:.1})에 온다",
        title.y + title.height
    );
}
