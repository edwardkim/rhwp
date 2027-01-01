//! 관계형·고정형. 문서 #348(친환경농어업법 시행규칙 신구조문 대비표)의 칸을 닫는 어울림 표, 쪽마다 두 칸이 이어 시작하는 글, 안쪽 표가 갈라진 조각의 닫는 선을 검사한다. 내용 소속은 관계형이고, 전체 쪽수와 닫는 선 좌표(±2px)는 한글 2020 인쇄본에서 잰 고정형이다.
//! 주석 갱신 2027-01-01 11:58 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #348 `organic-farming-rule-amendment.hwp` 78쪽: 전쪽 최저 Native 98.68%(4쪽)·fresh WASM 98.65%(4쪽); 29쪽 99.11·99.11, 30쪽 100.00·99.98, 37쪽 100.00·100.00, 39쪽 100.00·100.00, 41쪽 98.77·98.65, 44쪽 100.00·100.00, 57쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_1104_legacy_charts/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const ORGANIC: &str = "samples/docs348/organic-farming-rule-amendment.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn page(number: u32) -> RenderNode {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(ORGANIC);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 78);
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

/// 조건에 맞는 노드를 그려지는 순서대로 모은다.
fn all<'a>(root: &'a RenderNode, pick: impl Fn(&RenderNodeType) -> bool) -> Vec<&'a RenderNode> {
    let mut found = Vec::new();
    walk(root, &mut |node| {
        if pick(&node.node_type) {
            found.push(node);
        }
    });
    found
}

fn text(node: &RenderNode) -> String {
    let mut out = String::new();
    walk(node, &mut |node| {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            out.push_str(&run.text);
        }
    });
    out
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{what}: {actual} / {expected}"
    );
}

/// 칸을 닫는 어울림 표는 자기 글줄의 위끝에서 세로 오프셋 1832HU 와 바깥 위 여백 283HU 만큼 내려온다.
/// 줄 끝에서 다시 내리면 표가 한 줄만큼 내려앉아 칸 아래로 넘친다.
#[test]
fn docs_348_square_table_closing_a_cell_is_measured_from_its_line_top() {
    let root = page(28);
    let cells = all(&root, |kind| matches!(kind, RenderNodeType::TableCell(_)));
    let mut measured = 0;
    for cell in cells {
        let Some(host) = cell.children.iter().find(|node| {
            matches!(node.node_type, RenderNodeType::TextLine(_)) && text(node).trim() == "[별표 2]"
        }) else {
            continue;
        };
        let table = cell
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
            .expect("nested table");
        close(
            table.bbox.y - host.bbox.y,
            f64::from(1832 + 283) * HU,
            "nested table",
        );
        assert!(table.bbox.y + table.bbox.height <= cell.bbox.y + cell.bbox.height + 0.5);
        measured += 1;
    }
    assert_eq!(measured, 2, "현행 칸과 개정 칸");
}

/// 왼쪽·오른쪽 칸이 그 쪽에서 처음 그리는 글줄. 머리·꼬리말은 본문 밖이라 들어가지 않는다.
fn first_lines(root: &RenderNode) -> [String; 2] {
    let body = all(root, |kind| matches!(kind, RenderNodeType::Body { .. }));
    assert_eq!(body.len(), 1);
    let middle = body[0].bbox.x + body[0].bbox.width / 2.0;
    let mut first = [String::new(), String::new()];
    for line in all(body[0], |kind| matches!(kind, RenderNodeType::TextLine(_))) {
        let side = usize::from(line.bbox.x >= middle);
        let line = text(line);
        if first[side].is_empty() && !line.trim().is_empty() {
            first[side] = line.split_whitespace().collect::<Vec<_>>().join(" ");
        }
    }
    first
}

/// 나란한 두 칸은 원본이 저장한 쪽 되감김에서 함께 끝난다. 한 칸이 한 줄을 더 받거나 덜 받으면 다음
/// 쪽의 첫 글줄이 달라진다. 기대값은 한글 2020 인쇄본에서 읽었다.
#[test]
fn docs_348_paired_cells_resume_at_their_stored_page_restarts() {
    for (number, left, right) in [
        (38, "산란", "바."),
        (47, "농약농산물등으로 표시하여야 한다.", ""),
        (50, "기간의 2배를 지키지", "[별표 9의3]"),
        (51, "사항", "사항"),
        (58, "3. 서류심사", "3. 서류심사"),
    ] {
        assert_eq!(first_lines(&page(number)), [left, right], "{number}쪽");
    }
}

/// 다음 쪽으로 이어지는 바깥 표는 안쪽 행의 남은 높이까지 담아 닫힌다. 인쇄본에서 잰 닫는 선의 가운데는
/// 30·37·39·41·44쪽 1006.4px, 57쪽 1005.8px 이다.
#[test]
fn docs_348_continued_outer_table_closes_at_the_printed_line() {
    for (number, printed) in [
        (30, 1006.4),
        (37, 1006.4),
        (39, 1006.4),
        (41, 1006.4),
        (44, 1006.4),
        (57, 1005.8),
    ] {
        let root = page(number);
        let outer = all(&root, |kind| matches!(kind, RenderNodeType::Table(_)))
            .into_iter()
            .map(|table| table.bbox.y + table.bbox.height)
            .fold(0.0, f64::max);
        assert!(
            (outer - printed).abs() <= 2.0,
            "{number}쪽: {outer} / {printed}"
        );
    }
}

/// 안쪽 표까지 나뉜 조각은 바깥 닫는 선도 200HU 위로 올라가고, 안쪽 표는 그 선에서 칸 여백과 바깥 여백만큼
/// 위에서 닫힌다. 한글 2020 인쇄본(issue11078 2쪽)의 왼쪽 안쪽 표는 536.95px, 바깥 표는 540.9px 이다.
#[test]
fn docs_348_nested_table_and_its_outer_frame_close_together() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue11078/continued-saved.hwpx");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    let root = core.build_page_render_tree(1).expect("render tree").root;
    let bottoms: Vec<f64> = all(&root, |kind| matches!(kind, RenderNodeType::Table(_)))
        .into_iter()
        .map(|table| table.bbox.y + table.bbox.height)
        .collect();
    let [outer, left, _right] = bottoms[..] else {
        panic!("표 셋: {bottoms:?}");
    };
    assert!((outer - 540.9).abs() <= 1.0, "바깥 {outer}");
    assert!((left - 536.95).abs() <= 1.0, "안쪽 {left}");
    close(outer - left, 300.0 * HU, "칸 여백 150HU + 바깥 여백 150HU");
}
