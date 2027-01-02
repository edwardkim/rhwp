//! 관계형·고정형. 문서 #907: 어울림 표를 매단 문단의 단 폭 전체 빈 줄이 자기 자리를 갖고, 줄 정보가 없는 칸 문단에 없는 줄이 더해지지 않는지 검사한다. 줄 수·순서·포함은 관계형, 전체 쪽수와 인쇄본에서 잰 ±2px 좌표는 고정형이다.
//! 주석 갱신 2027-01-01T13:42:00+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! masked-notice-approval.hwpx: 전체 7쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 2쪽 99.75 / 99.74, 4쪽 99.95 / 99.94, 5쪽 99.94 / 99.93.
//!   전쪽 최저: Native 99.75(2쪽), fresh WASM 99.74(2쪽).
//! 증거: mydocs/pr/assets/issue_594_floats_and_relocated_tables/notice/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::document::Document;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs907/masked-notice-approval.hwpx";
/// 한글 2020 인쇄본의 쪽수.
const PRINTED_PAGES: u32 = 7;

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

/// `(표를 매단 문단, 문단, 줄 상자)`. 본문 줄의 표 자리는 `None`.
type Line = (Option<usize>, usize, BoundingBox);

fn walk(
    node: &RenderNode,
    owner: Option<usize>,
    tables: &mut Vec<(usize, BoundingBox)>,
    lines: &mut Vec<Line>,
) {
    let mut owner = owner;
    match &node.node_type {
        RenderNodeType::Table(table) => {
            owner = table.para_index;
            tables.extend(owner.map(|para| (para, node.bbox)));
        }
        RenderNodeType::TextLine(line) => {
            lines.extend(line.para_index.map(|para| (owner, para, node.bbox)));
        }
        _ => {}
    }
    for child in &node.children {
        walk(child, owner, tables, lines);
    }
}

fn page(core: &DocumentCore, index: u32) -> (Vec<(usize, BoundingBox)>, Vec<Line>) {
    let tree = core.build_page_render_tree(index).expect("page");
    let (mut tables, mut lines) = (Vec::new(), Vec::new());
    walk(&tree.root, None, &mut tables, &mut lines);
    (tables, lines)
}

fn near(actual: f64, printed_pt: f64) {
    let printed = printed_pt * 96.0 / 72.0;
    assert!((actual - printed).abs() <= 2.0, "{actual} / {printed}");
}

#[test]
fn docs_907_full_width_empty_row_keeps_its_place_above_the_square_table() {
    let core = open(|_| {});
    assert_eq!(core.page_count(), PRINTED_PAGES, "{SAMPLE}");
    let (tables, lines) = page(&core, 1);
    let row = lines
        .iter()
        .find(|line| (line.0, line.1) == (None, 0))
        .expect("row")
        .2;
    let title = tables.iter().find(|table| table.0 == 0).expect("title").1;
    assert!(title.y >= row.y + row.height, "{title:?} / {row:?}");
    // 인쇄본: 제목 표의 글 83.956pt, 요약 상자의 첫 줄 157.478pt.
    let first_in = |para: usize| {
        lines
            .iter()
            .find(|line| line.0 == Some(para))
            .expect("line")
            .2
    };
    near(first_in(0).y, 83.956);
    near(first_in(1).y, 157.478);
    // 본문은 문단 2에서 16까지 빠짐없이 이 쪽에 있다.
    let mut body: Vec<usize> = lines
        .iter()
        .filter(|l| l.0.is_none())
        .map(|l| l.1)
        .collect();
    body.dedup();
    assert_eq!(
        body,
        [0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
    );
}

/// 반례: 빈 줄이 개체 옆 좁은 차선에 있으면 안내 줄이므로 자리를 갖지 않는다.
#[test]
fn docs_907_narrow_guide_row_takes_no_height() {
    let title = |core: &DocumentCore| {
        page(core, 1)
            .0
            .iter()
            .find(|table| table.0 == 0)
            .expect("title")
            .1
            .y
    };
    let full = title(&open(|_| {}));
    let mut step = 0.0;
    let narrow = title(&open(|document| {
        let host = &mut document.sections[0].paragraphs[0];
        let index = host
            .line_segs
            .windows(2)
            .position(|pair| {
                pair[0].vertical_pos == 0
                    && pair[1].vertical_pos == pair[0].line_height + pair[0].line_spacing
            })
            .expect("full row");
        let line = &mut host.line_segs[index];
        step = f64::from(line.line_height + line.line_spacing) / 75.0;
        line.segment_width /= 2;
    }));
    assert!(
        (full - narrow - step).abs() < 0.5,
        "{full} / {narrow} / {step}"
    );
}

#[test]
fn docs_907_cell_paragraphs_without_stored_lines_gain_no_extra_line() {
    let core = open(|_| {});
    let (tables, lines) = page(&core, 3);
    assert_eq!(tables.len(), 1);
    let table = tables[0].1;
    // 인쇄본에서 두 줄인 문단은 2와 26뿐이다.
    let printed: Vec<usize> = (0..=27)
        .flat_map(|para| std::iter::repeat_n(para, if matches!(para, 2 | 26) { 2 } else { 1 }))
        .collect();
    assert_eq!(lines.iter().map(|line| line.1).collect::<Vec<_>>(), printed);
    for line in &lines {
        assert!(line.2.y >= table.y && line.2.y + line.2.height <= table.y + table.height);
    }
    // 인쇄본: 첫 줄 120.520pt, 문단 11 324.880pt, 마지막 줄 662.320pt.
    for (para, printed) in [(0, 120.520), (11, 324.880), (27, 662.320)] {
        near(
            lines.iter().find(|line| line.1 == para).expect("line").2.y,
            printed,
        );
    }
}
