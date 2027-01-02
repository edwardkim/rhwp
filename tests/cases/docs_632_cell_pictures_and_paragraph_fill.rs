//! 관계형·고정형. 문서 #632: 96dpi 밀도 BMP의 자르기, 위 캡션이 있는 칸 안 그림, 이어진 칸의 그림, 나뉜 표 칸의 문단 배경을 검사한다. 순서·포함·개수는 관계형, 전체 쪽수와 인쇄본에서 잰 ±2px 좌표는 고정형이다.
//! 주석 갱신 2027-01-01T02:40:53+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! trade-cooperation-report.hwp: 전체 185쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 134쪽 99.99 / 99.99, 138쪽 100.00 / 100.00, 139쪽 100.00 / 100.00, 141쪽 100.00 / 100.00, 166쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.48(107쪽), fresh WASM 99.43(164쪽).
//! 증거: mydocs/pr/assets/issue_632_cell_pictures_and_table_hosts/trade/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs632/trade-cooperation-report.hwp";

fn open(pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), pages, "{SAMPLE}");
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

fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

/// 글줄의 기준선과 글자.
fn baselines(root: &RenderNode) -> Vec<(f64, String)> {
    pick(root, |node| match &node.node_type {
        RenderNodeType::TextLine(line) => Some((node.bbox.y + line.baseline, shown(node))),
        _ => None,
    })
}

/// `printed` 의 각 글줄이 쪽에 한 번만, 적힌 순서대로, 인쇄본 기준선 ±2px 안에 있다.
fn assert_printed_baselines(root: &RenderNode, printed: &[(&str, f64)]) {
    let lines = baselines(root);
    let mut last = 0.0;
    for (start, expected) in printed {
        let found: Vec<_> = lines
            .iter()
            .filter(|(_, text)| text.trim_start().starts_with(start))
            .collect();
        assert_eq!(found.len(), 1, "{start}: {found:?}");
        let y = found[0].0;
        assert!((y - expected).abs() <= 2.0, "{start}: {y} / {expected}");
        assert!(y > last, "{start}: {y} <= {last}");
        last = y;
    }
}

fn pictures(root: &RenderNode, para: usize) -> Vec<BoundingBox> {
    pick(root, |node| match &node.node_type {
        RenderNodeType::Image(image) if image.para_index == Some(para) => Some(node.bbox),
        _ => None,
    })
}

/// 인쇄 경로가 그리는 그림.
fn printed_images(core: &DocumentCore, number: u32) -> Vec<PaintOp> {
    fn collect(node: &LayerNode, out: &mut Vec<PaintOp>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => children.iter().for_each(|c| collect(c, out)),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, out)
            }
            LayerNodeKind::Leaf { ops } => out.extend(
                ops.iter()
                    .filter(|op| matches!(op, PaintOp::Image { .. }))
                    .cloned(),
            ),
        }
    }
    let tree = core
        .build_page_layer_tree_with_profile(number - 1, RenderProfile::Print)
        .expect("layer tree");
    let mut out = Vec::new();
    collect(&tree.root, &mut out);
    out
}

/// 96dpi 를 적은 BMP 의 자르기 창은 밀도를 비워 둔 BMP 와 같은 픽셀당 75 HWPUNIT 이다.
#[test]
fn docs_632_bmp_with_96_dpi_density_keeps_its_pixel_crop() {
    let core = open(185);
    let images = printed_images(&core, 134);
    let declared: Vec<_> = images
        .iter()
        .filter_map(|op| match op {
            PaintOp::Image { image, .. } if image.crop == Some((0, 0, 35_409, 21_132)) => {
                Some(image.original_size_hu)
            }
            _ => None,
        })
        .collect();
    // BMP 머리말의 가로·세로 픽셀 수에 75 를 곱한 전체 영역이다.
    assert_eq!(declared, [Some((480 * 75, 288 * 75))]);
}

/// 칸 안 자리차지 그림은 위 캡션의 여러 줄과 간격을 모두 지난 자리에서 시작한다.
#[test]
fn docs_632_cell_picture_starts_below_its_whole_top_caption() {
    let core = open(185);
    let single = core.build_page_render_tree(137).expect("138");
    let [chart] = pictures(&single.root, 504)[..] else {
        panic!("138쪽 그림");
    };
    assert!((chart.y - 591.7).abs() <= 2.0, "{chart:?}");
    assert_printed_baselines(
        &single.root,
        &[("자료: 한국무역협회", 758.7), ("○ 지난 25년간", 802.6)],
    );

    let pair = core.build_page_render_tree(138).expect("139");
    let [left, right] = pictures(&pair.root, 516)[..] else {
        panic!("139쪽 그림");
    };
    assert!((left.y - 483.6).abs() <= 2.0, "{left:?}");
    assert!((right.y - 483.2).abs() <= 2.0, "{right:?}");
    assert!(left.x + left.width <= right.x, "{left:?} {right:?}");
    // 캡션 두 줄이 모두 그림 위에 있고 자료 줄은 아래에 있다.
    let lines = baselines(&pair.root);
    let above = |text: &str| {
        lines
            .iter()
            .any(|(y, line)| line.contains(text) && *y < left.y)
    };
    assert!(
        above("한국의 대중국 교역 비") && above("중국의 대한국 교역 비"),
        "{lines:?}"
    );
    assert_printed_baselines(&pair.root, &[("(2) 교역구조와 형태", 741.1)]);
}

/// 나뉜 표의 뒤 조각은 이월한 그림을 칸에 담고, 뒤 글은 조각 아래에서 이어진다.
#[test]
fn docs_632_continued_cell_keeps_its_picture_and_pushes_the_text() {
    let core = open(185);
    let before = core.build_page_render_tree(139).expect("140");
    assert!(pictures(&before.root, 532).is_empty());
    let tree = core.build_page_render_tree(140).expect("141");
    let tables = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::Table(table) if table.para_index == Some(532) => Some(node.bbox),
        _ => None,
    });
    let [table] = tables[..] else {
        panic!("{tables:?}");
    };
    let images = pictures(&tree.root, 532);
    assert_eq!(images.len(), 2, "{images:?}");
    for (image, printed) in images.iter().zip([182.4, 182.8]) {
        assert!((image.y - printed).abs() <= 2.0, "{image:?}");
        assert!(
            image.y + image.height <= table.y + table.height,
            "{image:?} {table:?}"
        );
    }
    assert_printed_baselines(
        &tree.root,
        &[
            ("○ 한국은 2017년", 427.7),
            ("- 특히 2011년", 499.7),
            ("- 특히 사드", 862.9),
            ("- 금년 들어", 982.9),
        ],
    );
}

/// 쪽에서 나뉜 표의 칸 문단도 문단 모양의 배경을 그린다.
#[test]
fn docs_632_split_table_cell_paints_its_paragraph_background() {
    let core = open(185);
    let tree = core.build_page_render_tree(165).expect("166");
    let cells = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::TableCell(_)).then_some(node)
    });
    // 단색 문단 배경은 칸 여백 안쪽에 놓인 사각형이다.
    let fills = |cell: &RenderNode| {
        pick(cell, |node| match &node.node_type {
            RenderNodeType::Rectangle(rect) if rect.style.fill_color.is_some() => Some(node.bbox),
            _ => None,
        })
    };
    let filled = |text: &str| {
        cells
            .iter()
            .filter(|cell| shown(cell).trim() == text)
            .map(|cell| fills(cell).len())
            .collect::<Vec<_>>()
    };
    // 인쇄본 이 쪽의 글자 뒤 채움 사각형은 머리글 1개와 숫자 칸 48개다.
    assert_eq!(
        cells.iter().map(|cell| fills(cell).len()).sum::<usize>(),
        49
    );
    // 문단 배경이 있는 칸과 없는 칸이 같은 행에 섞여 있다.
    assert_eq!(filled("업종"), [1]);
    assert_eq!(filled("2.82"), [1]);
    assert_eq!(filled("0.58"), [0]);
    assert_eq!(filled("20.98"), [1]);
}
