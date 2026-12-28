//! 고정형·관계형. 문서 #888의 세로 오프셋이 있는 표가 쪽을 넘을 때의 수용과 첫 조각 위치를 검사한다.
//! 주석 갱신 2026-12-27T23:04:42+09:00 (새 파일).
//! 고정형은 전체 쪽수와 31·45쪽 표 윗변의 한글 2020 인쇄본 좌표(±2px)이고, 쪽 소속과 포함은 관계형이다.
//! 측정 2026-12-27, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! local-master-report.hwp: 전체 127쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 31쪽 100.00 / 100.00, 32쪽 100.00 / 100.00, 45쪽 100.00 / 100.00.
//!   전쪽 최저: Native 97.62(1쪽), fresh WASM 97.67(1쪽).
//! 증거: mydocs/pr/assets/issue_888_table_offset/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs888/local-master-report.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn text(node: &RenderNode) -> String {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        return run.text.split_whitespace().collect();
    }
    node.children.iter().map(text).collect()
}

/// 쪽의 표 상자와 그 글, 본문 상자.
fn tables(core: &DocumentCore, page: u32) -> (Vec<(BoundingBox, String)>, BoundingBox) {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let (mut found, mut body, mut stack) = (Vec::new(), None, vec![&tree.root]);
    while let Some(node) = stack.pop() {
        match node.node_type {
            RenderNodeType::Table(_) => found.push((node.bbox, text(node))),
            RenderNodeType::Body { .. } => body = Some(node.bbox),
            _ => {}
        }
        if !matches!(node.node_type, RenderNodeType::Table(_)) {
            stack.extend(node.children.iter().rev());
        }
    }
    (found, body.expect("본문"))
}

/// 앵커에서 표까지의 거리와 캡션을 더하면 쪽을 넘는 표는 마지막 행 안에서 나뉜다.
/// 표를 쪽 안으로 끌어올려 캡션을 덮지 않는다.
#[test]
fn docs_888_offset_table_splits_instead_of_covering_its_caption() {
    let core = open();
    assert_eq!(core.page_count(), 127);
    let (first, body) = tables(&core, 30);
    let [(table, rows)] = &first[..] else {
        panic!("31쪽 표 {}개", first.len());
    };
    assert!((table.y - 359.0).abs() <= 2.0, "31쪽 표 윗변 {}", table.y);
    assert!(table.y + table.height <= body.y + body.height + 0.5);
    let tail = "화산업활성화에기여";
    assert!(rows.contains("소득제고와생산유발") && !rows.contains(tail));

    let (next, _) = tables(&core, 31);
    let (carried, rows) = &next[0];
    assert!(rows.contains(tail) && !rows.contains("소득제고와생산유발"));
    assert!(next[1].1.contains("신정길"));
    assert!(carried.y + carried.height < next[1].0.y);
}

/// 문단 둘째 줄에 앵커한 표는 그 줄 윗변에서 오프셋을 잰다. 첫 줄의 앞 간격을 빼지 않는다.
#[test]
fn docs_888_table_anchored_to_the_second_line_ignores_space_before() {
    let (found, _) = tables(&open(), 44);
    let top = found[0].0.y;
    assert!((top - 483.0).abs() <= 2.0, "45쪽 표 윗변 {top}");
}
