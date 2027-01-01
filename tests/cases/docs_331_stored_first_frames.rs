//! 관계형·고정형. 문서 #331의 저장된 첫 조각 상자에서 나뉜 행, 부모 행보다 큰 자식 한 칸 표의 조각 상자, 인쇄에서 숨는 안내문이 든 표 높이를 검사한다. 고정형은 한글 2020 인쇄본의 전체 쪽수와 가로 괘선(±2px)이다.
//! 주석 갱신 2027-01-01T04:06:23+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #331 laboratory-safety-manager-regulatory-analysis.hwp: 전체 34쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 2쪽 99.94 / 99.94, 3쪽 99.92 / 99.91, 21쪽 99.99 / 99.99, 22쪽 99.99 / 99.99, 31쪽 99.98 / 99.98.
//!   전쪽 최저: Native 98.82(25쪽), fresh WASM 98.85(7쪽).
//! 증거: mydocs/pr/assets/issue_331_stored_first_frames/safety/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAFETY: &str = "samples/docs331/laboratory-safety-manager-regulatory-analysis.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAFETY);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 34);
    core
}

fn ops<'a>(node: &'a LayerNode, found: &mut Vec<&'a PaintOp>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            children.iter().for_each(|child| ops(child, found))
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            ops(child, found)
        }
        LayerNodeKind::Leaf { ops } => found.extend(ops),
    }
}

/// 인쇄 출력에서 `x` 를 지나는 가로 괘선의 y 와, 글줄 조각의 위끝·글.
fn printed(core: &DocumentCore, number: u32, x: f64) -> (Vec<f64>, Vec<(f64, String)>) {
    let layer = core
        .build_page_layer_tree_with_profile(number - 1, RenderProfile::Print)
        .expect("print");
    let mut found = Vec::new();
    ops(&layer.root, &mut found);
    let (mut rules, mut runs) = (Vec::new(), Vec::new());
    for op in found {
        match op {
            PaintOp::Line { line, .. }
                if (line.y1 - line.y2).abs() < 0.1
                    && line.x1.min(line.x2) <= x
                    && line.x1.max(line.x2) >= x =>
            {
                rules.push(line.y1)
            }
            PaintOp::TextRun { bbox, run, .. } => runs.push((bbox.y, run.text.clone())),
            _ => {}
        }
    }
    rules.sort_by(f64::total_cmp);
    rules.dedup_by(|a, b| (*a - *b).abs() < 0.5);
    (rules, runs)
}

fn near(actual: f64, printed: f64, label: &str) {
    assert!(
        (actual - printed).abs() <= 2.0,
        "{label}: {actual}, 인쇄본 {printed}"
    );
}

/// 저장된 첫 조각 상자(70,065HU)는 행 9의 32px에서 닫히고 나머지 18px이 다음 쪽 첫 행이 된다.
#[test]
fn docs_331_first_frame_cuts_the_row_it_closes_in() {
    let core = open();
    let (opening, _) = printed(&core, 2, 110.0);
    let (joint, _) = printed(&core, 2, 400.0);
    let (rest, _) = printed(&core, 3, 400.0);
    let (first, last) = (opening[0], *opening.last().expect("쪽 끝 괘선"));
    near(first, 109.5, "2쪽 표 위끝");
    near(last, 1042.7, "2쪽 표 아래끝");
    near(last - first, 70_065.0 / 75.0, "첫 조각은 저장된 상자다");
    near(rest[0], 77.5, "3쪽 표 위끝");
    near(rest[1], 95.7, "3쪽에 남은 행의 아래끝");
    // 나뉜 행의 두 조각을 더하면 칸 선언 높이다.
    let declared = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .filter_map(|control| match control {
            rhwp::model::control::Control::Table(table) if table.common.height == 70_065 => {
                table.cells.iter().find(|cell| cell.row == 9)
            }
            _ => None,
        })
        .map(|cell| f64::from(cell.height) / 75.0)
        .next()
        .expect("행 9");
    let split = last - joint[joint.len() - 2] + rest[1] - rest[0];
    assert!(
        (split - declared).abs() <= 1.0,
        "행 9: 조각 합 {split}, 선언 {declared}"
    );
}

/// 자식 한 칸 표가 저장한 176,766HU 상자는 20~22쪽 조각이 나눠 갖는다.
#[test]
fn docs_331_fragments_share_the_stored_nested_box() {
    fn walk(node: &RenderNode, found: &mut Vec<(BoundingBox, BoundingBox)>) {
        for child in &node.children {
            if matches!(node.node_type, RenderNodeType::TableCell(_))
                && matches!(child.node_type, RenderNodeType::Table(_))
            {
                found.push((node.bbox, child.bbox));
            }
            walk(child, found);
        }
    }
    let core = open();
    let mut sum = 0.0;
    for (number, top, bottom, parent_bottom) in [
        (20, 318.2, 1037.6, 1041.3),
        (21, 113.6, 1037.6, 1041.3),
        (22, 113.6, 824.7, 828.4),
    ] {
        let tree = core.build_page_render_tree(number - 1).expect("tree");
        let mut found = Vec::new();
        walk(&tree.root, &mut found);
        let (cell, child) = found[0];
        near(child.y, top, "자식 상자 위끝");
        near(child.y + child.height, bottom, "자식 상자 아래끝");
        near(cell.y + cell.height, parent_bottom, "부모 칸 아래끝");
        assert!(
            child.y >= cell.y && child.y + child.height <= cell.y + cell.height,
            "{number}쪽: 자식 상자는 부모 칸 안에 있다"
        );
        // 이어받은 자식 상자 안의 표도 그 상자 안쪽에서 시작해야 첫 줄이 잘리지 않는다.
        assert!(
            found[1..]
                .iter()
                .all(|(_, nested)| nested.y >= child.y && nested.x >= child.x),
            "{number}쪽: 안쪽 표가 자식 상자 위로 나간다: {found:?}"
        );
        sum += child.height;
    }
    assert!(
        (sum - 176_766.0 / 75.0).abs() <= 1.0,
        "세 조각의 합은 저장 상자다: {sum}"
    );
}

/// 인쇄에서 숨는 안내문의 둘째 줄은 행 높이를 차지하지 않고 뒤 문단도 그만큼 올라간다.
#[test]
fn docs_331_hidden_guide_line_gives_back_its_row_height() {
    let core = open();
    let (rules, runs) = printed(&core, 31, 200.0);
    for (rule, expected) in rules.iter().zip([215.9, 254.6, 293.1]) {
        near(*rule, expected, "안내문 표 괘선");
    }
    near(rules[3], 465.3, "뒤 표 위끝");
    assert!(
        runs.iter()
            .any(|(y, text)| text.contains("타법사례") && *y > rules[2] && *y < rules[3]),
        "뒤 문단은 두 표 사이에 있다"
    );
    assert!(
        runs.iter().all(|(_, text)| !text.contains("ISO, IEC")),
        "안내문은 인쇄하지 않는다"
    );
}
