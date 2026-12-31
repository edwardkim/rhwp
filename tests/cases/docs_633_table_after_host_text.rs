//! 관계형. 문서 #633에서 글이 든 문단의 자리차지 표가 앞 글줄 아래, 제어문자 줄 위에 놓이는지와 쪽 첫 표 뒤의 흐름을 검사한다. 간격은 원본의 저장 줄에서 계산하고, 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T04:20:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #633 unit-operating-cost-report.hwp: 전체 194쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 82쪽 100.00 / 100.00, 168쪽 100.00 / 99.99, 189쪽 100.00 / 99.99.
//!   전쪽 최저: Native 98.66(151쪽), fresh WASM 98.63(151쪽).
//! 증거: mydocs/pr/assets/issue_727_page_number/cost/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs633/unit-operating-cost-report.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 194);
    core
}

struct Placed {
    lines: Vec<(usize, u32, BoundingBox)>,
    tables: Vec<(usize, BoundingBox)>,
}

/// 그 쪽의 본문 줄과 바깥 표를 소유 문단과 함께 모은다. 칸 안의 줄은 세지 않는다.
fn placed(core: &DocumentCore, number: u32) -> Placed {
    let tree = core
        .build_page_render_tree(number - 1)
        .expect("render tree");
    let mut found = Placed {
        lines: Vec::new(),
        tables: Vec::new(),
    };
    let mut stack = vec![&tree.root];
    while let Some(node) = stack.pop() {
        match &node.node_type {
            RenderNodeType::Table(table) => {
                if let Some(owner) = table.para_index {
                    found.tables.push((owner, node.bbox));
                }
                continue;
            }
            RenderNodeType::TextLine(line) => {
                if let (Some(owner), Some(index)) = (line.para_index, line.line_index) {
                    found.lines.push((owner, index, node.bbox));
                }
            }
            _ => {}
        }
        stack.extend(node.children.iter().rev());
    }
    found
}

impl Placed {
    fn table(&self, owner: usize) -> BoundingBox {
        let own: Vec<_> = self.tables.iter().filter(|t| t.0 == owner).collect();
        assert_eq!(own.len(), 1, "table {owner}");
        own[0].1
    }

    fn line(&self, owner: usize, index: u32) -> BoundingBox {
        let own: Vec<_> = self
            .lines
            .iter()
            .filter(|line| line.0 == owner && line.1 == index)
            .collect();
        assert_eq!(own.len(), 1, "line {owner}:{index}");
        own[0].2
    }
}

/// 앞 글줄은 표 위에 남고, 표 제어문자가 든 마지막 줄은 표의 바깥 상자 아래에 놓인다.
#[test]
fn docs_633_text_before_the_table_line_stays_above_the_table() {
    let core = open();
    for (page, owner, last) in [(168, 1054, 2), (189, 1242, 1)] {
        let found = placed(&core, page);
        let table = found.table(owner);
        for index in 0..last {
            let line = found.line(owner, index);
            assert!(line.y < table.y, "{page}: {index} {} {}", line.y, table.y);
        }
        let tail = found.line(owner, last);
        assert!(tail.y >= table.y + table.height, "{page}: {}", tail.y);
        // 저장 줄 간격: 앞 줄 위끝에서 글자 높이 900 과 줄간격 452, 바깥 위 여백 141 뒤가 표다.
        let gap = table.y - found.line(owner, last - 1).y;
        let expected = f64::from(900 + 452 + 141) * HU;
        assert!((gap - expected).abs() < 0.5, "{page}: {gap} {expected}");
    }
}

/// 쪽을 여는 표 아래에 저장된 빈 호스트 줄도 흐름을 차지해, 뒤 표가 앞 글줄과 저장 간격을 지킨다.
#[test]
fn docs_633_empty_line_below_the_opening_table_advances_the_flow() {
    let core = open();
    let found = placed(&core, 82);
    let opening = found.table(645);
    for (text, owner) in [(650, 651), (653, 654)] {
        let gap = found.table(owner).y - found.line(text, 2).y;
        // 마지막 글줄 1000 + 줄간격 600 뒤에서 표의 바깥 상자(위 여백 141)가 시작한다.
        let expected = f64::from(1000 + 600 + 141) * HU;
        assert!((gap - expected).abs() < 0.5, "{owner}: {gap} {expected}");
    }
    // 저장 좌표에서 문단 647 의 첫 줄은 쪽 위끝에서 10484, 첫 표는 720 + 141 이다.
    let distance = found.line(647, 0).y - opening.y;
    let expected = f64::from(10484 - 720 - 141) * HU;
    assert!((distance - expected).abs() < 0.5, "{distance} {expected}");
}
