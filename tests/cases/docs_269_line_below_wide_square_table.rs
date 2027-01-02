//! 관계형·고정형. 문서 #269의 단 폭을 채운 어울림 표 아래로 밀린 글자처럼 취급 표, 칸 안 어울림 차트의 높이와 원점, 어울림 그림 옆 빈 글줄의 전진을 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2027-01-01T04:06:19+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #269 industrial-activity-trends.hwp: 전체 87쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.93 / 99.92, 6쪽 99.92 / 99.54, 11쪽 96.36 / 96.37, 23쪽 99.77 / 99.72, 32쪽 99.80 / 99.80, 33쪽 99.95 / 99.86.
//!   전쪽 최저: Native 96.36(11쪽), fresh WASM 96.37(11쪽).
//! 증거: mydocs/pr/assets/issue_269_square_line/industry/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs269/industrial-activity-trends.hwp";
const HU: f64 = 1.0 / 75.0;

fn tree(number: u32) -> RenderNode {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 87);
    core.build_page_render_tree(number - 1).expect("tree").root
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

fn table(root: &RenderNode, para: usize, control: usize) -> &RenderNode {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if matches!(&node.node_type, RenderNodeType::Table(table)
            if table.para_index == Some(para) && table.control_index == Some(control))
        {
            found.push(node);
        }
    });
    assert_eq!(found.len(), 1, "{para}/{control}");
    found[0]
}

fn runs(node: &RenderNode) -> Vec<(BoundingBox, String)> {
    let mut found = Vec::new();
    walk(node, &mut |node| {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            found.push((node.bbox, run.text.clone()));
        }
    });
    found
}

/// 어울림 표가 단 폭을 거의 채우면 같은 문단의 글자처럼 취급 표 줄은 그 표 아래에서 시작한다.
#[test]
fn docs_269_inline_table_line_starts_below_the_wide_square_table() {
    let root = tree(32);
    let above = table(&root, 256, 0).bbox;
    let square = table(&root, 257, 0).bbox;
    let inline = table(&root, 257, 1).bbox;
    let next = table(&root, 258, 0).bbox;
    // 앞 표 줄은 줄 간격이 음수라 다음 문단이 그만큼 올라붙는다. 겹치는 것은 테두리 없는 첫 행의
    // 빈 자리뿐이다.
    let first_row = 1280.0 * HU;
    assert!(
        square.y + first_row >= above.y + above.height,
        "{square:?} {above:?}"
    );
    assert!(
        inline.y >= square.y + square.height,
        "{inline:?} {square:?}"
    );
    // 표 줄의 저장 줄 간격이 -652HU 라 다음 문단이 그만큼 올라붙는다.
    assert!(
        next.y >= inline.y + inline.height - 652.0 * HU,
        "{next:?} {inline:?}"
    );
}

/// 어울림 차트가 글줄을 자기 아래로 밀면 저장한 줄 위치에 차트 높이가 이미 들어 있다.
/// 칸 높이에 차트를 다시 더하지 않으므로 표는 저장한 높이(HU)보다 커지지 않는다.
#[test]
fn docs_269_chart_cell_height_counts_the_chart_once() {
    for (number, para, declared) in [(6, 53, 17907.0), (7, 60, 17006.0), (7, 64, 18049.0)] {
        let root = tree(number);
        let height = table(&root, para, 0).bbox.height;
        assert!(
            height < declared * HU + 1.0 && height > declared * HU * 0.95,
            "{para}: {height} != {}",
            declared * HU
        );
    }
}

/// 칸 안 어울림 차트의 왼쪽 정렬 위치는 바깥 여백 상자의 왼쪽 끝이다.
#[test]
fn docs_269_chart_starts_after_its_outer_margin() {
    let root = tree(7);
    let owner = table(&root, 64, 0);
    let mut cells = Vec::new();
    walk(owner, &mut |node| {
        if matches!(node.node_type, RenderNodeType::TableCell(_)) {
            cells.push(node);
        }
    });
    let cell = cells[1];
    let chart = cell
        .children
        .iter()
        .find(|node| {
            !matches!(node.node_type, RenderNodeType::TextLine(_)) && node.bbox.height > 200.0
        })
        .unwrap_or_else(|| panic!("{:?}", cell.children.len()));
    // 칸 안 여백 141 + 개체 오프셋 -1024 + 왼쪽 바깥 여백 1417
    let left = cell.bbox.x + (141.0 - 1024.0 + 1417.0) * HU;
    assert!((chart.bbox.x - left).abs() < 0.5, "{} {left}", chart.bbox.x);
}

/// 그림 옆 빈 글줄 둘도 한 줄씩 차지한다. 주소 줄은 첫 줄에서 저장 줄 간격 둘(4160HU) 아래다.
#[test]
fn docs_269_blank_lines_beside_the_logo_keep_their_rows() {
    let root = tree(1);
    let rows = runs(&root);
    let address = rows
        .iter()
        .find(|(_, text)| text.contains("kostat.go.kr"))
        .expect("address")
        .0;
    let first = rows.iter().map(|(bbox, _)| bbox.y).fold(f64::MAX, f64::min);
    assert!(
        (address.y - first - 4160.0 * HU).abs() < 0.5,
        "{} {first}",
        address.y
    );
}
