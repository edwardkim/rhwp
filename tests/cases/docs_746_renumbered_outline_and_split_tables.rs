//! 관계형·고정형. 문서 #746의 앞 구역을 잇는 개요 번호와 그 뒤 쪽 나눔, 문서 #616의 어울림 표 host 글줄, 문서 #619의 나뉜 표 뒤 형제 표, 문서 #557의 병합 칸 표 이어받기를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T15:09:42+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #746 smoke-free-sports-facility-study.hwp: 전체 419쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 252쪽 100.00 / 100.00, 253쪽 100.00 / 100.00, 270쪽 100.00 / 100.00, 304쪽 100.00 / 100.00, 355쪽 95.64 / 95.68.
//!   전쪽 최저: Native 95.64(355쪽), fresh WASM 95.68(355쪽).
//! #746 textbox-outline-numbering.hwpx: 전체 2쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 2쪽 100.00 / 100.00.
//!   전쪽 최저: Native 100.00(1쪽), fresh WASM 100.00(1쪽).
//! #616 education-research-report.hwp: 전체 150쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 19쪽 98.80 / 98.80, 64쪽 95.40 / 95.35, 71쪽 96.92 / 96.94, 96쪽 99.96 / 99.95, 102쪽 99.98 / 99.98.
//!   전쪽 최저: Native 95.40(64쪽), fresh WASM 95.35(64쪽).
//! #619 childcare-accreditation-study.hwp: 전체 207쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 147쪽 99.80 / 99.92, 186쪽 100.00 / 100.00, 187쪽 99.98 / 99.99.
//!   전쪽 최저: Native 99.19(198쪽), fresh WASM 99.22(190쪽).
//! #557 culture-arts-industry-interim-report.hwp: 전체 338쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 298쪽 100.00 / 100.00, 301쪽 100.00 / 100.00, 314쪽 100.00 / 100.00, 326쪽 99.65 / 99.64, 327쪽 99.99 / 99.98, 333쪽 99.56 / 99.60.
//!   전쪽 최저: Native 98.58(286쪽), fresh WASM 98.59(286쪽).
//! 증거: mydocs/pr/assets/issue_746_outline_flow/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SPORTS: &str = "samples/docs746/smoke-free-sports-facility-study.hwp";
const BOXES: &str = "samples/docs746/textbox-outline-numbering.hwpx";
const EDUCATION: &str = "samples/docs616/education-research-report.hwp";
const CHILDCARE: &str = "samples/docs619/childcare-accreditation-study.hwp";
const CULTURE: &str = "samples/docs557/culture-arts-industry-interim-report.hwp";
const HU: f64 = 1.0 / 75.0;

fn open(sample: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

fn tree(core: &DocumentCore, number: u32) -> RenderNode {
    core.build_page_render_tree(number - 1).expect("tree").root
}

fn table(root: &RenderNode, para: usize, control: usize) -> BoundingBox {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if matches!(&node.node_type, RenderNodeType::Table(table)
            if table.para_index == Some(para) && table.control_index == Some(control))
        {
            found.push(node.bbox);
        }
    });
    assert_eq!(found.len(), 1, "{para}/{control}");
    found[0]
}

/// 글줄 상자와 그 줄의 글.
fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            let mut text = String::new();
            walk(node, &mut |child| {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    text.push_str(&run.text);
                }
            });
            found.push((node.bbox, text));
        }
    });
    found
}

fn line(root: &RenderNode, part: &str) -> (BoundingBox, String) {
    lines(root)
        .into_iter()
        .find(|(_, text)| text.contains(part))
        .unwrap_or_else(|| panic!("{part}"))
}

/// 쪽 `number` 에서 문단 `para` 가 가진 조각의 필드.
fn item(core: &DocumentCore, number: u32, para: u64, kind: &str) -> serde_json::Value {
    let pages = core.dump_page_items_json(Some(number - 1));
    pages[0]["columns"]
        .as_array()
        .expect("columns")
        .iter()
        .flat_map(|column| column["items"].as_array().expect("items"))
        .find(|item| item["paraIndex"] == para && item["kind"] == kind)
        .unwrap_or_else(|| panic!("{number}쪽 {para} {kind}"))
        .clone()
}

fn rows(core: &DocumentCore, number: u32, para: u64) -> (u64, u64) {
    let item = item(core, number, para, "partialTable");
    (
        item["startRow"].as_u64().expect("start"),
        item["endRow"].as_u64().expect("end"),
    )
}

/// 시작 번호가 0인 개요는 앞 구역의 번호를 잇는다. 번호가 바뀐 제목부터는 저장 줄과 쪽 경계를
/// 다시 잡으므로 본문에 들어가는 다섯째 줄이 앞 쪽에 남고 제목 첫 줄은 "상관성"까지 담는다.
#[test]
fn docs_746_renumbered_outline_reflows_the_following_pages() {
    let core = open(SPORTS, 419);
    let first = item(&core, 252, 15, "partialParagraph");
    let next = item(&core, 253, 15, "partialParagraph");
    assert_eq!(
        (&first["startLine"], &first["endLine"]),
        (&0.into(), &5.into())
    );
    assert_eq!(next["startLine"], 5);
    let title = line(&tree(&core, 270), "시설 내 실내오염물질").1;
    assert!(title.trim_end().ends_with("상관성"), "{title}");
}

/// 그리지 않는 앞 저장 줄 뒤의 글자처럼 취급 표는 저장 줄 차이만큼 아래에 놓인다.
/// 글상자 안 개요는 자기 번호를 보이고, 본문 개요는 그 번호를 이어받는다.
#[test]
fn docs_746_text_box_outlines_share_the_body_numbering() {
    let core = open(BOXES, 2);
    let shown: Vec<String> = (1..=2)
        .flat_map(|page| {
            let mut found = lines(&tree(&core, page));
            found.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
            found.into_iter().map(|(_, text)| text.replace(' ', ""))
        })
        .filter(|text| !text.is_empty())
        .collect();
    let printed = [
        "S0",
        "A1.s0L1",
        "B1.s0L2",
        "B2.s0L2",
        "S1",
        "B3.s1L2",
        "A2.s1BOX1",
        "B1.s1L2",
        "C1.s1BOX3",
        "B2.s1L2",
    ];
    assert_eq!(shown, printed);
}

#[test]
fn docs_746_inline_table_keeps_the_stored_line_distance() {
    let core = open(SPORTS, 419);
    let root = tree(&core, 304);
    let distance = table(&root, 6, 0).y - table(&root, 5, 0).y;
    assert!(
        (distance - (38090.0 - 23420.0) * HU).abs() < 0.5,
        "{distance}"
    );
}

/// 어울림 표 host 글줄은 문단 앞 간격을 한 번만 쓰고 글머리표를 단다.
#[test]
fn docs_616_square_host_text_uses_its_spacing_once() {
    let core = open(EDUCATION, 150);
    let root = tree(&core, 71);
    let heading = line(&root, "연구의 국제적 분포").0;
    let host = line(&root, "검색된 연구의 연구자는").0;
    let distance = host.y - heading.y;
    assert!((distance - 2520.0 * HU).abs() < 0.5, "{distance}");
    assert!(table(&root, 867, 0).y > host.y + host.height);
}

/// 나뉜 표의 끝 조각 뒤 같은 host 의 형제 표는 끝 조각 바로 아래에 붙고, 다음 문단의 표가 그 뒤다.
#[test]
fn docs_619_sibling_table_follows_the_closed_tail() {
    let core = open(CHILDCARE, 207);
    let root = tree(&core, 186);
    let tail = table(&root, 56, 0);
    let sibling = table(&root, 56, 1);
    let next = table(&root, 57, 0);
    let gap = sibling.y - (tail.y + tail.height);
    assert!((-0.5..8.0).contains(&gap), "{gap}");
    assert!(next.y >= sibling.y + sibling.height, "{next:?} {sibling:?}");
    assert_eq!(rows(&core, 186, 58), (0, 1));
    assert_eq!(rows(&core, 187, 58), (0, 5));
}

/// 병합 칸이 든 표의 이어받는 행은 앞 쪽이 끝낸 행 다음에서 시작하며, 한 줄도 못 담는 빈 꼬리는
/// 다음 쪽에 띠를 남기지 않는다.
#[test]
fn docs_557_continued_rows_start_where_the_previous_page_closed() {
    let core = open(CULTURE, 338);
    for (number, para, expected) in [
        (296, 7, (8, 11)),
        (297, 7, (11, 14)),
        (298, 7, (13, 17)),
        (303, 10, (11, 13)),
        (307, 14, (2, 6)),
        (313, 17, (1, 4)),
        (314, 17, (3, 5)),
    ] {
        assert_eq!(rows(&core, number, para), expected, "{number}");
    }

    // 93632HU 병합 칸이 두 쪽에서 쓰고 남긴 높이가 끝 행의 저장 높이 3065HU 보다 크다.
    // 다음 행은 병합 칸이 끝나는 자리에서 시작한다.
    let page = tree(&core, 301);
    let cell = |row, col| {
        let mut found = Vec::new();
        walk(&page, &mut |node| {
            if matches!(&node.node_type, RenderNodeType::TableCell(cell)
                if cell.row == row && cell.col == col)
            {
                found.push(node.bbox);
            }
        });
        assert_eq!(found.len(), 1, "{row}/{col}");
        found[0]
    };
    let merged = cell(2, 2);
    assert!(merged.height > 3065.0 / 75.0 + 5.0, "{merged:?}");
    assert!((cell(5, 2).y - (merged.y + merged.height)).abs() < 0.5);
}

/// 글줄로 시작해 뒤 줄마다 표를 둔 문단은 첫 표 줄만 되감겨도 앞 글줄을 앞 쪽 끝에 남긴다.
#[test]
fn docs_557_text_line_stays_before_the_rewound_table_line() {
    let core = open(CULTURE, 338);
    for (number, para, count, next_line) in [(326, 212, 2, 9213.0), (332, 420, 1, 9413.0)] {
        let prefix = item(&core, number, para, "partialParagraph");
        assert_eq!(
            (&prefix["startLine"], &prefix["endLine"]),
            (&0.into(), &count.into()),
            "{number}"
        );
        let next = tree(&core, number + 1);
        let first = table(&next, para as usize, 1);
        let second = table(&next, para as usize, 2);
        // 둘째 표는 저장한 자기 줄 위치에 놓인다.
        let distance = second.y - first.y;
        assert!((distance - next_line * HU).abs() < 0.5, "{distance}");
        assert!(lines(&next)
            .iter()
            .all(|(_, text)| !text.contains("응답해 주셔서")));
    }
}
