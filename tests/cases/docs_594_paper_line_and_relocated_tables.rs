//! 관계형·고정형. 문서 #594: 나뉜 표 문단의 용지 기준 선은 표가 시작하는 쪽에 한 번만 그리고, 줄을 앞 쪽에 두고 넘어온 표 묶음은 한 문단의 표가 여럿이어도 새 쪽 위에서 이어 쌓는지 검사한다. 소속·개수·순서는 관계형, 전체 쪽수와 인쇄본에서 잰 ±2px 좌표는 고정형이다.
//! 주석 갱신 2027-01-01T13:42:00+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! performance-indicator-report.hwp: 전체 136쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 31쪽 99.95 / 99.96, 33쪽 99.96 / 99.99, 115쪽 98.32 / 98.41, 129쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.32(115쪽), fresh WASM 98.41(115쪽).
//! 증거: mydocs/pr/assets/issue_594_floats_and_relocated_tables/indicator/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs594/performance-indicator-report.hwp";
/// 한글 2020 인쇄본의 쪽수.
const PRINTED_PAGES: u32 = 136;

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), PRINTED_PAGES, "{SAMPLE}");
    core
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

/// 쪽에 있는 본문 표의 `(문단, 제어, 위끝, 아래끝)`.
fn tables(core: &DocumentCore, page: u32) -> Vec<(usize, usize, f64, f64)> {
    let tree = core.build_page_render_tree(page).expect("page");
    pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::Table(table) => Some((
            table.para_index?,
            table.control_index?,
            node.bbox.y,
            node.bbox.y + node.bbox.height,
        )),
        _ => None,
    })
}

/// 문단 2 가 나뉜 표와 함께 가진 용지 기준 선은 표의 첫 조각이 있는 31쪽 근호 위에만 있다.
#[test]
fn docs_594_paper_line_stays_on_the_page_where_its_split_table_opens() {
    let core = open();
    let drawn = |page: u32| {
        let tree = core.build_page_render_tree(page).expect("page");
        pick(&tree.root, |node| match &node.node_type {
            RenderNodeType::Line(line)
                if line.para_index == Some(2) && line.control_index == Some(1) =>
            {
                Some((line.x1, line.y1, line.x2, line.y2))
            }
            _ => None,
        })
    };
    // 표는 31~33쪽에 나뉜다.
    for page in 30..=32 {
        assert!(
            tables(&core, page).iter().any(|table| table.0 == 2),
            "{page}"
        );
    }
    let opening = drawn(30);
    assert_eq!(opening.len(), 1, "{opening:?}");
    let (x1, y1, x2, y2) = opening[0];
    for (actual, printed) in [(x1, 555.5), (y1, 513.5), (x2, 921.0), (y2, 513.5)] {
        assert!((actual - printed).abs() <= 2.0, "{opening:?} / {printed}");
    }
    for page in 31..=32 {
        assert!(drawn(page).is_empty(), "{page}");
    }
}

/// 두 문단이 가진 표 세 개는 줄만 128쪽에 남기고 129쪽 위에서 바깥 상자끼리 쌓인다.
#[test]
fn docs_594_relocated_tables_of_one_paragraph_stack_without_their_offsets() {
    let core = open();
    assert!(tables(&core, 127).iter().all(|table| table.0 < 6));
    let stack = tables(&core, 128);
    assert_eq!(
        stack.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>(),
        [(6, 0), (7, 0), (7, 1)]
    );
    for (table, printed) in stack.iter().zip([134.0, 314.0, 476.0]) {
        assert!((table.2 - printed).abs() <= 2.0, "{table:?} / {printed}");
    }
    // 이웃한 표 사이에는 두 표의 바깥 여백(141HU 씩)만 있다.
    for pair in stack.windows(2) {
        let gap = pair[1].2 - pair[0].3;
        assert!((gap - 282.0 / 75.0).abs() < 0.5, "{gap}: {pair:?}");
    }
}
