//! 관계형·고정형. 문서 #769: 쪽을 넘는 표 칸에서 저장 줄이 그대로 지나간 어울림 개체가 줄을 밀지 않고 칸의 아래끝에만 들어가는지, 음수 높이 칸의 나뉜 행이 내용에서 닫히는지 검사한다. 순서·포함은 관계형, 전체 쪽수와 인쇄본에서 잰 ±2px 좌표는 고정형이다.
//! 주석 갱신 2027-01-01T13:42:00+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! trade-rule-impact-report.hwp: 전체 108쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 82쪽 99.47 / 99.52, 86쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.64(38쪽), fresh WASM 98.68(38쪽).
//! 증거: mydocs/pr/assets/issue_594_floats_and_relocated_tables/trade/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs769/trade-rule-impact-report.hwp";
/// 한글 2020 인쇄본의 쪽수.
const PRINTED_PAGES: u32 = 108;
/// 둘째 조각이 있는 86쪽(0부터).
const PAGE: u32 = 85;
/// 칸 하나짜리 표를 가진 문단과, 그 칸에서 어울림 개체를 가진 문단.
const TABLE_PARA: usize = 1079;
const HOST: usize = 8;

fn open(edit: impl FnOnce(&mut Document)) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    let mut document = core.document().clone();
    edit(&mut document);
    core.set_document(document);
    core
}

struct Piece {
    table: BoundingBox,
    /// `(칸 문단, 줄 상자)`.
    lines: Vec<(usize, BoundingBox)>,
    group: BoundingBox,
    /// 표 뒤 본문 줄.
    body: Vec<(usize, BoundingBox)>,
}

fn collect(
    node: &RenderNode,
    lines: &mut Vec<(usize, BoundingBox)>,
    groups: &mut Vec<BoundingBox>,
) {
    match &node.node_type {
        RenderNodeType::TextLine(line) => {
            lines.extend(line.para_index.map(|para| (para, node.bbox)));
        }
        // 개체 안 글상자의 줄은 칸의 줄이 아니다.
        RenderNodeType::Group(_) => {
            groups.push(node.bbox);
            return;
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, lines, groups);
    }
}

fn piece(core: &DocumentCore) -> Piece {
    let tree = core.build_page_render_tree(PAGE).expect("page");
    let (mut table, mut lines, mut groups, mut body) = (None, Vec::new(), Vec::new(), Vec::new());
    let mut stack = vec![&tree.root];
    while let Some(node) = stack.pop() {
        match &node.node_type {
            RenderNodeType::Table(t) if t.para_index == Some(TABLE_PARA) => {
                table = Some(node.bbox);
                collect(node, &mut lines, &mut groups);
                continue;
            }
            RenderNodeType::TextLine(line) => {
                body.extend(line.para_index.map(|para| (para, node.bbox)));
            }
            _ => {}
        }
        stack.extend(node.children.iter().rev());
    }
    body.retain(|(para, _)| *para > TABLE_PARA);
    assert_eq!(groups.len(), 1, "{groups:?}");
    Piece {
        table: table.expect("table"),
        lines,
        group: groups[0],
        body,
    }
}

#[test]
fn docs_769_cell_lines_run_past_the_float_and_the_cell_keeps_its_bottom() {
    let core = open(|_| {});
    assert_eq!(core.page_count(), PRINTED_PAGES, "{SAMPLE}");
    let piece = piece(&core);
    assert_eq!(
        piece.lines.iter().map(|line| line.0).collect::<Vec<_>>(),
        [6, 6, 6, 7, 8, 8, 8, 9, 10, 11, 11, 11]
    );
    // 줄은 겹치지 않고 이어지며 모두 칸 안에 있다.
    for pair in piece.lines.windows(2) {
        assert!(
            pair[1].1.y >= pair[0].1.y + pair[0].1.height - 0.5,
            "{pair:?}"
        );
    }
    let table_bottom = piece.table.y + piece.table.height;
    for (para, line) in &piece.lines {
        assert!(
            line.y >= piece.table.y && line.y + line.height <= table_bottom,
            "{para}"
        );
    }
    // 개체는 매단 줄에서 재어 마지막 줄보다 아래에서 끝나고, 칸은 그 끝까지 담는다.
    let last = piece.lines.last().expect("line").1;
    let group_bottom = piece.group.y + piece.group.height;
    assert!(
        group_bottom <= table_bottom,
        "{group_bottom} / {table_bottom}"
    );
    assert!(table_bottom > last.y + last.height + 20.0, "{table_bottom}");
    // 표 다음 본문은 표와 겹치지 않는다.
    assert!(
        piece.body[0].1.y >= table_bottom - 0.5,
        "{:?}",
        piece.body[0]
    );

    // 인쇄본: 조각 첫 줄 180.444pt에서 개체를 지난 첫 줄 262.404pt까지.
    let first = piece.lines[0].1.y;
    let after = piece
        .lines
        .iter()
        .find(|line| line.0 == HOST + 1)
        .expect("9");
    let printed = (262.404 - 180.444) * 96.0 / 72.0;
    assert!((after.1.y - first - printed).abs() <= 2.0, "{after:?}");
    // 인쇄본: 표 뒤 셋째 문단 줄 401.052pt.
    let third = piece
        .body
        .iter()
        .find(|line| line.0 == TABLE_PARA + 3)
        .expect("1082");
    assert!(
        (third.1.y - 401.052 * 96.0 / 72.0).abs() <= 2.0,
        "{third:?}"
    );
}

/// 반례: 저장 줄 하나라도 칸 폭보다 좁으면 개체를 비켜 간 줄이므로 개체의 띠를 뺀다.
#[test]
fn docs_769_a_narrowed_line_still_yields_to_the_float() {
    let gap = |core: &DocumentCore| {
        let piece = piece(core);
        let end = piece
            .lines
            .iter()
            .rfind(|line| line.0 == HOST)
            .expect("8")
            .1;
        let next = piece
            .lines
            .iter()
            .find(|line| line.0 == HOST + 1)
            .expect("9")
            .1;
        next.y - end.y - end.height
    };
    let passed = gap(&open(|_| {}));
    let narrowed = gap(&open(|document| {
        let host = document
            .sections
            .iter_mut()
            .filter_map(|section| section.paragraphs.get_mut(TABLE_PARA))
            .flat_map(|para| para.controls.iter_mut())
            .find_map(|control| match control {
                Control::Table(table) => table.cells[0].paragraphs.get_mut(HOST),
                _ => None,
            })
            .expect("host");
        let line = host.line_segs.last_mut().expect("line");
        line.column_start = 9000;
        line.segment_width -= 9000;
    }));
    assert!(passed.abs() < 0.5, "{passed}");
    assert!(narrowed > 40.0, "{narrowed}");
}

/// 82쪽(0부터 81) 한 열 표의 끝 행 상자와 그 안의 줄. 끝 행 칸은 높이가 음수(−1482HU)로 저장됐다.
const SPLIT_PAGE: u32 = 81;
const SPLIT_TABLE: usize = 1058;

fn split_end_row(core: &DocumentCore) -> (BoundingBox, Vec<BoundingBox>) {
    let tree = core.build_page_render_tree(SPLIT_PAGE).expect("page");
    let mut stack = vec![(&tree.root, false)];
    while let Some((node, inside)) = stack.pop() {
        let inside = inside
            || matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(SPLIT_TABLE));
        if inside && matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == 2) {
            let mut lines = Vec::new();
            collect(node, &mut lines, &mut Vec::new());
            return (node.bbox, lines.into_iter().map(|line| line.1).collect());
        }
        stack.extend(node.children.iter().map(|child| (child, inside)));
    }
    panic!("row 2 of {SPLIT_TABLE}");
}

/// 음수로 저장된 칸 높이는 상자를 쪽 끝까지 늘릴 근거가 아니다. 큰 양수면 종전처럼 쪽 끝에서 닫는다.
#[test]
fn docs_769_a_negative_cell_height_closes_the_split_row_at_its_content() {
    let (row, lines) = split_end_row(&open(|_| {}));
    assert_eq!(lines.len(), 8);
    // 나뉜 칸의 위·아래에 남는 자리가 같다(칸 안 여백뿐이다).
    let above = lines[0].y - row.y;
    let last = lines[7];
    let below = row.y + row.height - last.y - last.height;
    assert!((above - below).abs() <= 0.5, "{above} / {below}");
    // 인쇄본: 끝 행 괘선 584.481pt, 692.842pt.
    let px = 96.0 / 72.0;
    assert!((row.y - 584.481 * px).abs() <= 2.0, "{row:?}");
    assert!((row.y + row.height - 692.842 * px).abs() <= 2.0, "{row:?}");

    let (tall, tall_lines) = split_end_row(&open(|document| {
        let cell = document
            .sections
            .iter_mut()
            .filter_map(|section| section.paragraphs.get_mut(SPLIT_TABLE))
            .flat_map(|para| para.controls.iter_mut())
            .find_map(|control| match control {
                Control::Table(table) => table.cells.iter_mut().find(|cell| cell.row == 2),
                _ => None,
            })
            .expect("cell");
        assert!(i32::try_from(cell.height).is_err(), "{}", cell.height);
        cell.height = 60_000;
    }));
    assert_eq!(tall_lines.len(), 8);
    assert!(
        tall.y + tall.height > row.y + row.height + 4.0,
        "{tall:?} / {row:?}"
    );
}
