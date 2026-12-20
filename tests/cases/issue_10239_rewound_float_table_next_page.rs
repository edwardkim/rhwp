//! 관계형·고정형 — 되감긴 빈 host 그림 표의 쪽 소속·표 사이 겹침 없음·뒤 문단 순서(관계형), 전체 쪽수 = 한컴 4쪽(고정형).
//! 주석 갱신: 2026-12-12 21:45 KST (신규 파일).
//! 측정: 2026-12-12 KST, head bc0b894ccb(upstream/devel d2ea017ee5 위), scripts/visual_sweep.py --silhouette-only
//!   (색상 경계 보정 전 2px 내용 실루엣 raw, silhouette_raw_match_percent), 96 DPI, --compat 2024,
//!   기준 pdf/issue10239/press_release_rewound_float_table-2024.pdf (Hancom PDF 1.3.0.404, Hwp 2024 13.0.0.564,
//!   전체 4쪽 = rhwp 4쪽).
//!   대상 3쪽(포스터 표): Native 100.00%, fresh WASM 100.00% (수정 전 Native 70.75%).
//!   대상 4쪽(프로그램 표): Native 99.48%, fresh WASM 99.48% (수정 전 Native 1.25%).
//!   전쪽 최저: Native 98.81%(1쪽), fresh WASM 98.83%(1쪽).
//!   증거: mydocs/pr/assets/issue_10239/native/press_silhouette.tsv, mydocs/pr/assets/issue_10239/wasm/press_silhouette.tsv,
//!   대표 PNG 같은 폴더.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10239/press_release_rewound_float_table.hwpx";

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

#[test]
fn rewound_picture_table_moves_to_the_next_page_like_hancom() {
    let core = core();
    assert_eq!(core.page_count(), 4, "한컴 2024 Print 와 같은 4쪽");

    let page3: Vec<usize> = body_tables(&core, 2).iter().map(|(pi, _)| *pi).collect();
    let page4: Vec<usize> = body_tables(&core, 3).iter().map(|(pi, _)| *pi).collect();
    assert!(
        page3.contains(&35) && page3.contains(&36),
        "3쪽은 '붙임' 제목 표와 포스터 표를 담는다: {page3:?}"
    );
    assert!(
        !page3.contains(&37),
        "저장 vpos 가 되감긴 프로그램 표는 3쪽에 놓이지 않는다: {page3:?}"
    );
    assert!(page4.contains(&37), "프로그램 표는 4쪽에 놓인다: {page4:?}");
}

#[test]
fn body_tables_on_each_page_do_not_overlap() {
    let core = core();
    for page in 0..core.page_count() {
        let tables = body_tables(&core, page);
        for (i, (pa, a)) in tables.iter().enumerate() {
            for (pb, b) in &tables[i + 1..] {
                let overlap = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
                assert!(
                    overlap <= 0.5,
                    "{}쪽 표 pi={pa} ({:.1}~{:.1}) 와 pi={pb} ({:.1}~{:.1}) 가 {overlap:.1}px 겹친다",
                    page + 1,
                    a.y,
                    a.y + a.height,
                    b.y,
                    b.y + b.height
                );
            }
        }
    }
}

#[test]
fn closing_note_follows_the_program_table_on_page_four() {
    let core = core();
    let tree = core.build_page_render_tree(3).expect("4쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let table_bottom = body_tables(&core, 3)
        .into_iter()
        .find(|(pi, _)| *pi == 37)
        .map(|(_, bbox)| bbox.y + bbox.height)
        .expect("4쪽의 프로그램 표");
    let note_top = nodes
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains("상기 일정"))
        })
        .map(|node| node.bbox.y)
        .expect("4쪽의 안내 문단");
    assert!(
        note_top >= table_bottom - 0.5,
        "안내 문단({note_top:.1})은 프로그램 표 아래({table_bottom:.1})에 온다"
    );
}
