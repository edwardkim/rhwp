//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). 여러 줄 테두리 사각형의 바탕이 칠하는 범위를 검사한다 (#11241).
//! 주석 갱신: 2026-12-31 18:06 KST (새 파일)
//! 측정: 2026-12-31, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `compound-border-fill.hwpx`(전체 2쪽) 전쪽 최저 100.00 / 100.00
//!   (수정 전에도 Native 100.00이다. 2px 허용 범위 안의 색 차이라 점수에는 나타나지 않는다)
//! - 같은 원인의 문서 #843 9쪽은 Native 97.86에서 100.00이 되었다.
//!
//! 증거: `mydocs/pr/assets/issue_11241/`
//!
//! 견본은 선 종류·굵기·모서리만 다른 사각형 열 개다. 기준 PDF는 한/글 2020(11.0.0.9172)으로
//! Print했다. 인쇄본의 바탕은 60/425/1600 HU 선에서 외곽선 중심보다 600dpi 기준 2/14/53칸
//! 바깥까지 닿는다. 단선은 선이 그 자리를 덮어 바탕 범위가 드러나지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{PathNode, RenderNode, RenderNodeType};
use rhwp::renderer::PathCommand;
use rhwp::DocumentCore;

const FILL: u32 = 0x00E6_E6E6;
const LINE: u32 = 0x0000_00FF;

/// (왼쪽, 위, 오른쪽, 아래)
type Extent = [f64; 4];

fn extent(points: impl Iterator<Item = (f64, f64)>) -> Extent {
    points.fold(
        [f64::MAX, f64::MAX, f64::MIN, f64::MIN],
        |[l, t, r, b], (x, y)| [l.min(x), t.min(y), r.max(x), b.max(y)],
    )
}

fn drawn(path: &PathNode) -> Extent {
    extent(path.commands.iter().filter_map(|command| match *command {
        PathCommand::MoveTo(x, y)
        | PathCommand::LineTo(x, y)
        | PathCommand::CurveTo(_, _, _, _, x, y)
        | PathCommand::ArcTo(_, _, _, _, _, x, y) => Some((x, y)),
        PathCommand::ClosePath => None,
    }))
}

struct Drawn {
    outline: Extent,
    /// 자식 경로의 색과 범위(그리는 순서).
    paths: Vec<(Option<u32>, Extent)>,
    own_fill: Option<u32>,
    stroke: Option<u32>,
}

fn rectangles(node: &RenderNode, out: &mut Vec<Drawn>) {
    if let RenderNodeType::Rectangle(rect) = &node.node_type {
        if rect.control_index.is_some() {
            let b = &node.bbox;
            out.push(Drawn {
                outline: [b.x, b.y, b.x + b.width, b.y + b.height],
                paths: node
                    .children
                    .iter()
                    .filter_map(|child| match &child.node_type {
                        RenderNodeType::Path(path) => Some((path.style.fill_color, drawn(path))),
                        _ => None,
                    })
                    .collect(),
                own_fill: rect.style.fill_color,
                stroke: rect.style.stroke_color,
            });
        }
    }
    for child in &node.children {
        rectangles(child, out);
    }
}

/// 네 변이 각각 바깥으로 나간 거리.
fn outset(inner: Extent, outer: Extent) -> [f64; 4] {
    [
        inner[0] - outer[0],
        inner[1] - outer[1],
        outer[2] - inner[2],
        outer[3] - inner[3],
    ]
}

#[test]
fn issue_11241_fill_reaches_under_the_compound_border() {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11241/compound-border-fill.hwpx");
    let core = DocumentCore::from_bytes(&std::fs::read(input).expect("견본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), 2, "한/글 2020 Print 전체 쪽수");
    let mut found = Vec::new();
    for page in 0..2 {
        let tree = core.build_page_render_tree(page).expect("조판");
        rectangles(&tree.root, &mut found);
    }

    // 견본의 순서대로 선 굵기(HU). `None`은 단선이다.
    let widths = [
        Some(425.0),
        Some(425.0),
        Some(425.0),
        Some(425.0),
        Some(425.0),
        None,
        Some(1600.0),
        Some(60.0),
        None,
        Some(1600.0),
    ];
    assert_eq!(found.len(), widths.len(), "사각형의 누락·중복");
    for (index, (shape, width)) in found.iter().zip(widths).enumerate() {
        let Some(width) = width else {
            assert_eq!((shape.own_fill, shape.stroke), (Some(FILL), Some(LINE)));
            assert!(shape.paths.is_empty(), "{index}: 단선은 원래 경로");
            continue;
        };
        assert_eq!(shape.own_fill, None, "{index}: 바탕을 두 번 칠하지 않는다");
        let [(fill, background), (line, border)] = shape.paths[..] else {
            panic!("{index}: 바탕과 테두리 경로 하나씩: {:?}", shape.paths);
        };
        assert_eq!(
            (fill, line),
            (Some(FILL), Some(LINE)),
            "{index}: 바탕 다음 테두리"
        );
        let half = width / 75.0 / 2.0;
        for (fill, line) in outset(shape.outline, background)
            .into_iter()
            .zip(outset(shape.outline, border))
        {
            assert!(
                fill > half * 0.5 && fill <= line + 1e-6,
                "{index}: 바탕 {fill}은 선 안에서 테두리 바깥 끝 {line} 가까이까지 닿는다"
            );
        }
    }

    // 인쇄본 1쪽의 첫 상자와 1600 HU 상자의 바탕(600dpi 칸을 96dpi로 바꾼 값).
    for (index, printed) in [
        (0, [177.8, 161.9, 662.0, 219.6]),
        (6, [171.6, 739.0, 668.3, 809.2]),
    ] {
        for (actual, printed) in found[index].paths[0].1.into_iter().zip(printed) {
            assert!(
                (actual - printed).abs() <= 2.0,
                "{index}: 바탕 경계 {actual} (인쇄본 {printed})"
            );
        }
    }
}
