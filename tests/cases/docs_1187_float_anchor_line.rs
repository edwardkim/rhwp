//! 관계형·고정형. 문서 #1187·#1135·#1150·#701에서 자리차지 표와 그림이 달린 줄의 위끝을 기준으로 놓이는지, 글머리 도형이 있는 쪽 첫 문단 뒤의 글줄이 저장 위치에 놓이는지, 쪽에 걸친 문단의 줄과 표가 한글 2020 인쇄본과 같은 쪽에 남는지를 검사한다. 전체 쪽수와 쪽에 남는 문단은 인쇄본의 고정형이고, 좌표는 원본의 저장 줄·오프셋·여백에서 계산한다.
//! 주석 갱신 2027-01-01T04:06:21+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #1187 regional-industry-ksic-codes.hwp: 전체 30쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 6쪽 100.00 / 99.99, 9쪽 100.00 / 100.00, 22쪽 100.00 / 99.98.
//!   전쪽 최저: Native 99.81(17쪽), fresh WASM 99.80(17쪽).
//! #1150 chuseok-119-dispatch-release.hwpx: 전체 4쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 2쪽 99.57 / 99.45, 3쪽 99.59 / 99.58.
//!   전쪽 최저: Native 99.57(2쪽), fresh WASM 99.45(2쪽).
//! #1135 covid-domestic-cases-release.hwp: 전체 25쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 16쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.82(9쪽), fresh WASM 98.82(9쪽).
//! #701 eco-friendly-aquaculture-agenda.hwp: 전체 33쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 9쪽 100.00 / 100.00, 19쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.72(29쪽), fresh WASM 98.73(29쪽).
//! 증거: mydocs/pr/assets/issue_1187_float_anchor_line/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const INDUSTRY: &str = "samples/docs1187/regional-industry-ksic-codes.hwp";
const COVID: &str = "samples/docs1135/covid-domestic-cases-release.hwp";
const CHUSEOK: &str = "samples/docs1150/chuseok-119-dispatch-release.hwpx";
const AQUACULTURE: &str = "samples/docs701/eco-friendly-aquaculture-agenda.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn page(name: &str, pages: u32, number: u32) -> RenderNode {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core.build_page_render_tree(number - 1)
        .expect("render tree")
        .root
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

fn body(root: &RenderNode) -> BoundingBox {
    let mut found = None;
    walk(root, &mut |node| {
        if matches!(node.node_type, RenderNodeType::Body { .. }) {
            found = Some(node.bbox);
        }
    });
    found.expect("body")
}

/// 본문 문단 `para` 의 `control` 번째 표.
fn table(root: &RenderNode, para: usize, control: usize) -> &RenderNode {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if let RenderNodeType::Table(table) = &node.node_type {
            if table.cell_context.is_none()
                && table.para_index == Some(para)
                && table.control_index == Some(control)
            {
                found.push(node);
            }
        }
    });
    assert_eq!(found.len(), 1, "table {para}/{control}");
    found[0]
}

/// 본문 문단 `para` 의 글줄 위끝. 표 안의 글줄은 세지 않는다.
fn lines(node: &RenderNode, para: usize, out: &mut Vec<f64>) {
    match &node.node_type {
        RenderNodeType::Table(_) => return,
        RenderNodeType::TextLine(line) if line.para_index == Some(para) => out.push(node.bbox.y),
        _ => {}
    }
    for child in &node.children {
        lines(child, para, out);
    }
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{what}: {actual} / {expected}"
    );
}

/// 첫 줄을 제목 표가 채우고 둘째 줄에 본문 표가 걸리면, 본문 표는 둘째 줄의 자연 위끝에서
/// 오프셋을 잰다. 저장 둘째 줄(45925)은 표에 밀려난 자리다.
#[test]
fn docs_1187_table_on_the_second_line_measures_from_that_line() {
    let root = page(INDUSTRY, 30, 6);
    let top = body(&root).y;
    let title = table(&root, 23, 0).bbox;
    let list = table(&root, 23, 1).bbox;
    close(title.y, top + 283.0 * HU, "title");
    close(list.y, top + f64::from(3214 + 1080 + 257) * HU, "list");
    assert!(list.y > title.y + title.height);
}

/// 뒤 빈 문단의 줄이 자기 표에 밀려 내려가도 제목 줄은 저장한 줄 간격 600HU 를 모두 쓴다.
#[test]
fn docs_1187_title_line_keeps_its_spacing_before_the_next_table() {
    let root = page(INDUSTRY, 30, 9);
    let list = table(&root, 25, 0).bbox;
    close(list.y, body(&root).y + f64::from(3214 + 600) * HU, "list");
}

/// 빈 줄 뒤의 자리차지 그림은 음수 오프셋으로 앞 줄을 되감지 않고, 행은 그만큼 커진다.
#[test]
fn docs_1135_picture_after_a_blank_line_does_not_rewind() {
    let root = page(COVID, 25, 16);
    let frame = table(&root, 165, 0);
    let row = |number: u16| {
        frame
            .children
            .iter()
            .find(|node| matches!(&node.node_type, RenderNodeType::TableCell(c) if c.row == number))
            .expect("cell")
    };
    let picture = |cell: &RenderNode| {
        let mut found = None;
        walk(cell, &mut |node| {
            if matches!(node.node_type, RenderNodeType::Image(_)) {
                found = Some(node.bbox);
            }
        });
        found.expect("picture")
    };
    // 행 높이 = 빈 줄 전진 1920 + 그림 27699 + 안 여백 282.
    let upper = row(1);
    close(upper.bbox.height, f64::from(1920 + 27699 + 282) * HU, "row");
    close(
        picture(upper).y,
        upper.bbox.y + f64::from(141 + 1920) * HU,
        "picture",
    );
    let lower = row(2);
    close(lower.bbox.y, upper.bbox.y + upper.bbox.height, "next row");
    let second = picture(lower);
    assert!(second.y >= lower.bbox.y);
    assert!(second.y + second.height <= lower.bbox.y + lower.bbox.height + 0.5);
}

/// 글줄이 쪽 경계에서 되감긴 문단의 표는 새 쪽 줄(7980)에서 오프셋 7060HU 를 잰다.
#[test]
fn docs_1150_table_follows_the_line_that_restarted_on_the_new_page() {
    let root = page(CHUSEOK, 4, 2);
    let top = body(&root).y;
    let mut host = Vec::new();
    lines(&root, 8, &mut host);
    host.sort_by(f64::total_cmp);
    // 앞 쪽에 두 줄이 남고 다섯 줄이 이 쪽에 온다.
    assert_eq!(host.len(), 5);
    close(host[0], top, "restarted line");
    let chart = table(&root, 8, 0).bbox;
    close(chart.y, top + f64::from(7980 + 7060 + 141) * HU, "table");
    assert!(chart.y > host[4]);
    let mut next = Vec::new();
    lines(&root, 9, &mut next);
    close(next[0], top + 33346.0 * HU, "next paragraph");
}

/// 앞 쪽에서 넘어온 표는 세로 오프셋 301HU 를 버리고 쪽 윗변에서 시작한다. 뒤 문단의 저장 줄은
/// 앞 간격 2000HU 를 뺀 쪽 원점에서 잰다.
#[test]
fn docs_1150_carried_table_drops_its_offset() {
    let root = page(CHUSEOK, 4, 3);
    let top = body(&root).y;
    close(table(&root, 14, 0).bbox.y, top + 141.0 * HU, "table");
    for (para, stored) in [(15, 18306), (16, 22826), (17, 27486), (18, 37466)] {
        let mut own = Vec::new();
        lines(&root, para, &mut own);
        close(own[0], top + f64::from(stored) * HU, "line");
    }
}

/// 쪽 첫 문단이 두 줄이어도 줄 안에 드는 글머리 도형은 쪽 원점을 옮기지 않는다. 첫 저장 줄 1500HU 는
/// 자기 앞 간격이고, 다음 문단은 저장 줄 7148HU 에 놓인다. 19쪽도 같다.
#[test]
fn docs_701_bullet_shape_in_a_two_line_paragraph_keeps_the_page_origin() {
    for (number, para, stored) in [
        (9, 29, [1500, 3824]),
        (9, 30, [7148, 9548]),
        (19, 181, [1000, 3552]),
        (19, 182, [7104, 9344]),
    ] {
        let root = page(AQUACULTURE, 33, number);
        let top = body(&root).y;
        let mut own = Vec::new();
        lines(&root, para, &mut own);
        assert_eq!(own.len(), 2, "p{number} {para}");
        for (actual, vpos) in own.iter().zip(stored) {
            close(*actual, top + f64::from(vpos) * HU, "line");
        }
    }
}
