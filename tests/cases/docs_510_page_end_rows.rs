//! 관계형·고정형. 문서 #510·#465에서 쪽 끝 행이 어느 쪽에 남는지, 이어받은 조각이 본문 위 여백을 한 번만 여는지, 표와 대각선이 같은 자리에서 시작하는지를 검사한다. 쪽에 남는 행 번호와 전체 쪽수는 한글 2020 인쇄본의 고정형이고, 좌표는 원본의 저장 높이와 여백에서 계산한다.
//! 주석 갱신 2027-01-01T04:06:18+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #510 education-office-duty-table.hwp: 전체 51쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 26쪽 100.00 / 100.00, 27쪽 100.00 / 100.00, 49쪽 99.99 / 100.00, 50쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.99(12쪽), fresh WASM 99.99(12쪽).
//! #465 personnel-rule-appendix-tables.hwp: 전체 73쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 6쪽 100.00 / 100.00, 37쪽 100.00 / 100.00, 40쪽 100.00 / 100.00, 41쪽 100.00 / 99.99, 71쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.02(5쪽), fresh WASM 99.03(4쪽).
//! 증거: mydocs/pr/assets/issue_510_page_end_rows/
#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::renderer::TextStyle;

const DUTIES: &str = "samples/docs510/education-office-duty-table.hwp";
const PERSONNEL: &str = "samples/docs465/personnel-rule-appendix-tables.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

struct Fragment {
    owner: usize,
    frame: BoundingBox,
    rows: BTreeSet<u16>,
}

#[derive(Default)]
struct Page {
    body: Option<BoundingBox>,
    fragments: Vec<Fragment>,
    drawings: Vec<(usize, BoundingBox)>,
    lines: Vec<(usize, BoundingBox)>,
}

fn page(core: &DocumentCore, number: u32) -> Page {
    let tree = core
        .build_page_render_tree(number - 1)
        .expect("render tree");
    let mut found = Page::default();
    let mut stack = vec![&tree.root];
    while let Some(node) = stack.pop() {
        match &node.node_type {
            RenderNodeType::Body { .. } => found.body = Some(node.bbox),
            RenderNodeType::Table(table) => {
                if let Some(owner) = table.para_index {
                    found.fragments.push(Fragment {
                        owner,
                        frame: node.bbox,
                        rows: node.children.iter().filter_map(row).collect(),
                    });
                }
                continue;
            }
            RenderNodeType::Path(path) => {
                if let Some(owner) = path.para_index {
                    found.drawings.push((owner, node.bbox));
                }
            }
            RenderNodeType::TextLine(line) => {
                if let Some(owner) = line.para_index {
                    found.lines.push((owner, node.bbox));
                }
            }
            _ => {}
        }
        stack.extend(node.children.iter().rev());
    }
    found
}

fn row(node: &RenderNode) -> Option<u16> {
    match &node.node_type {
        RenderNodeType::TableCell(cell) => Some(cell.row),
        _ => None,
    }
}

impl Page {
    fn table(&self, owner: usize) -> &Fragment {
        let own: Vec<_> = self.fragments.iter().filter(|f| f.owner == owner).collect();
        assert_eq!(own.len(), 1, "table {owner}");
        own[0]
    }
}

/// 저장 개체 높이가 앞 스물세 행의 합인 표는 스물넷째 행을 다음 쪽에서 연다.
#[test]
fn docs_510_first_fragment_height_leaves_the_last_row_to_the_next_page() {
    let core = open(DUTIES, 51);
    let first = page(&core, 26);
    let next = page(&core, 27);
    assert_eq!(first.table(57).rows, (0..23).collect());
    // 반복 머리행 0 뒤에 넘어온 행 하나만 있다.
    assert_eq!(next.table(57).rows, BTreeSet::from([0, 23]));
}

/// 글줄과 칸 여백이 조각의 닫는 선을 넘는 온전한 행은 다음 쪽 첫머리로 간다.
#[test]
fn docs_510_row_crossing_the_closing_line_opens_the_next_page() {
    let core = open(DUTIES, 51);
    let upper = page(&core, 49);
    let lower = page(&core, 50);
    let upper = &upper.table(73).rows;
    let lower = &lower.table(73).rows;
    assert_eq!(upper.last(), Some(&100));
    assert_eq!(lower.iter().find(|row| **row > 0), Some(&101));
}

/// 첫 조각은 저장된 개체 높이에서 닫히고, 이어받은 조각은 본문 위에서 바깥 위 여백을 한 번 연다.
#[test]
fn docs_465_continued_fragments_open_the_outer_margin_once() {
    let core = open(PERSONNEL, 73);
    let first = page(&core, 37);
    let height = first.table(3).frame.height;
    assert!((height - 63263.0 * HU).abs() < 0.5, "{height}");
    for number in 38..=43 {
        let found = page(&core, number);
        let top = found.table(3).frame.y - found.body.expect("body").y;
        assert!((top - 141.0 * HU).abs() < 0.1, "{number}: {top}");
    }
}

/// 행 안에서 갈린 조각은 닫는 선까지 이어지고, 닫는 선 안에 첫 줄 상자가 들지 않는 행은
/// 다음 쪽에서 연다(인쇄본 42쪽은 행 43 에서 끝나고 43쪽은 행 44 로 시작한다).
#[test]
fn docs_465_split_rows_respect_the_closing_line() {
    let core = open(PERSONNEL, 73);
    let split = page(&core, 41);
    let body = split.body.expect("body");
    let frame = split.table(3).frame;
    let closing = body.y + body.height - (141.0 + 100.0) * HU;
    let bottom = frame.y + frame.height;
    assert!((bottom - closing).abs() < 0.5, "{bottom} {closing}");
    let upper = page(&core, 42);
    let lower = page(&core, 43);
    assert_eq!(upper.table(3).rows.last(), Some(&43));
    let first = lower.table(3).rows.iter().find(|row| **row > 0);
    assert_eq!(first, Some(&44));
}

/// 표 위에 그린 대각선은 표 위끝에서 시작하고, 둘을 단 빈 문단의 줄은 표 아래에 남는다.
#[test]
fn docs_465_diagonal_starts_at_the_table_it_crosses() {
    let core = open(PERSONNEL, 73);
    let found = page(&core, 6);
    let table = found.table(27).frame;
    let drawing = found.drawings.iter().find(|d| d.0 == 27).expect("drawing");
    assert!(
        (drawing.1.y - table.y).abs() < 1.0,
        "{:?} {table:?}",
        drawing.1
    );
    let note = found.lines.iter().find(|l| l.0 == 28).expect("note");
    // 저장된 빈 호스트 줄 1920HU 가 표와 다음 문단 사이에 있다.
    let gap = note.1.y - (table.y + table.height);
    assert!((gap - 1920.0 * HU).abs() < 1.0, "{gap}");
}

/// 한컴 사용자 영역의 작은 고리점 U+F02ED 는 한글 글자와 같은 폭으로 나아간다.
#[test]
fn docs_465_private_use_dot_advances_a_full_em() {
    let style = TextStyle {
        font_family: "휴먼명조".into(),
        font_size: 20.0,
        ..Default::default()
    };
    let positions = EmbeddedTextMeasurer.compute_char_positions("\u{F02ED}", &style);
    assert!((positions[1] - positions[0] - 20.0).abs() < 0.1);
}
