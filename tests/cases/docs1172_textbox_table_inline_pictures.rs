//! 고정형·관계형 조판 회귀. 글상자 안 표의 칸에 글자처럼 취급한 그림이 문단 정렬과 칸 세로 정렬을 따르는지,
//! 칸 첫 문단의 글줄이 그 문단에 딸린 자리차지 표 아래에 놓이는지 검사한다.
//! 주석 갱신 2026-12-26 11:09 KST. 고정 좌표는 한글 2020 인쇄본의 그림 위치이고, 나머지는 칸·그림·표·글줄의 관계다.
//! 측정 2026-12-26, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020
//! Print PDF `pdf/docs1172/156436026-2020.pdf`와 전쪽 대조(Native / fresh WASM):
//! - 10쪽 100.00% / 100.00%, 14쪽 100.00% / 100.00%, 전체 15쪽(PDF 15쪽), 전쪽 최저 6쪽 98.49% / 98.51%
//!
//! 증거는 `mydocs/pr/assets/docs1172/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::{Table, VerticalAlign};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/docs1172/156436026.hwp";
const PAGE: u32 = 13;
/// 한글 2020 인쇄본 14쪽의 그림 왼쪽·위 끝(96 DPI px).
const PRINTED: [(f64, f64); 8] = [
    (146.0, 221.7),
    (293.3, 223.4),
    (430.6, 222.3),
    (569.0, 243.9),
    (149.2, 631.0),
    (293.4, 631.3),
    (430.3, 631.1),
    (575.9, 634.2),
];

fn open() -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap()
}

/// 14쪽 표에서 그림이 든 칸과 그 그림의 상자.
fn pictures(core: &DocumentCore) -> Vec<(BoundingBox, BoundingBox)> {
    fn walk(
        node: &RenderNode,
        cell: Option<BoundingBox>,
        out: &mut Vec<(BoundingBox, BoundingBox)>,
    ) {
        let cell = match (&node.node_type, cell) {
            (RenderNodeType::TableCell(_), _) => Some(node.bbox),
            (RenderNodeType::Image(_), Some(cell)) => {
                out.push((cell, node.bbox));
                return;
            }
            (_, cell) => cell,
        };
        node.children
            .iter()
            .for_each(|child| walk(child, cell, out));
    }
    let mut out = Vec::new();
    walk(
        &core.build_page_render_tree(PAGE).unwrap().root,
        None,
        &mut out,
    );
    out
}

/// 14쪽 글상자 안의 표.
fn textbox_table(core: &mut DocumentCore, edit: impl FnOnce(&mut Table)) {
    let mut document = core.document().clone();
    let Control::Shape(shape) = &mut document.sections[2].paragraphs[2].controls[0] else {
        panic!("글상자")
    };
    let text_box = shape.drawing_mut().unwrap().text_box.as_mut().unwrap();
    let Control::Table(table) = &mut text_box.paragraphs[1].controls[0] else {
        panic!("글상자 안 표")
    };
    edit(table);
    core.set_document(document);
}

#[test]
fn docs1172_pictures_match_the_print_and_stay_centered() {
    let core = open();
    assert_eq!(core.page_count(), 15);
    let found = pictures(&core);
    assert_eq!(found.len(), PRINTED.len());
    for ((cell, picture), (x, y)) in found.iter().zip(PRINTED) {
        assert!(
            (picture.x - x).abs() <= 2.0 && (picture.y - y).abs() <= 2.0,
            "{picture:?}, 인쇄 {x}, {y}"
        );
        let left = picture.x - cell.x;
        let right = cell.x + cell.width - picture.x - picture.width;
        let above = picture.y - cell.y;
        let below = cell.y + cell.height - picture.y - picture.height;
        assert!((left - right).abs() <= 1.0, "{left} / {right}");
        assert!((above - below).abs() <= 1.0, "{above} / {below}");
    }
}

/// 칸이 위 정렬이면 그림은 칸 안쪽 여백 바로 아래에 있고, 가로 가운데 맞춤은 그대로다.
#[test]
fn docs1172_top_aligned_cells_keep_pictures_at_the_top() {
    let mut core = open();
    let centered = pictures(&core);
    let mut top = 0.0;
    textbox_table(&mut core, |table| {
        top = f64::from(table.padding.top) / 75.0;
        for cell in &mut table.cells {
            cell.vertical_align = VerticalAlign::Top;
        }
    });
    let found = pictures(&core);
    assert_eq!(found.len(), centered.len());
    for ((cell, picture), (_, before)) in found.iter().zip(&centered) {
        assert!(
            (picture.y - cell.y - top).abs() <= 0.5,
            "{picture:?} {cell:?}"
        );
        assert!((picture.x - before.x).abs() <= 0.5);
    }
}

/// 10쪽 칸의 첫 문단은 자리차지 표와 글 "○ : 이상 없음"을 함께 담는다. 글줄은 표 아래, 다음 문단 위에 있다.
#[test]
fn docs1172_host_line_sits_between_its_table_and_the_next_paragraph() {
    fn find<'a>(
        node: &'a RenderNode,
        hit: &impl Fn(&RenderNode) -> bool,
    ) -> Option<&'a RenderNode> {
        let inner = node.children.iter().find_map(|child| find(child, hit));
        inner.or_else(|| hit(node).then_some(node))
    }
    fn text(node: &RenderNode) -> String {
        match &node.node_type {
            RenderNodeType::TextRun(run) => run.text.clone(),
            _ => node.children.iter().map(text).collect(),
        }
    }
    let line = |node: &RenderNode, start: &str| {
        matches!(node.node_type, RenderNodeType::TextLine(_)) && text(node).starts_with(start)
    };
    let tree = open().build_page_render_tree(9).unwrap();
    let host = find(&tree.root, &|node| line(node, "○ : 이상"))
        .unwrap()
        .bbox;
    let next = find(&tree.root, &|node| line(node, "주1)")).unwrap().bbox;
    let table = find(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Table(_)) && text(node).starts_with("기호")
    })
    .unwrap()
    .bbox;
    assert!(host.y >= table.y + table.height, "{host:?} {table:?}");
    assert!(host.y + host.height <= next.y, "{host:?} {next:?}");
}
