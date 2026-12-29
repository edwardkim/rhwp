//! 관계형·고정형 렌더링 회귀. 표 줄이 넘친 문단의 줄 나눔, 행 끝에서 끝난 표 조각의 다음 행, 다시 정한 WMF 창의 배율이 인쇄본과 같은지 검사한다.
//! 주석 갱신 2026-12-30 06:43 KST. 글줄 기준선과 괘선은 한글 2020 인쇄본에서 읽었고, 행 소속·개수와 합성 WMF의 비율은 관계 검사다.
//! 측정 2026-12-30, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020 Print PDF와
//! 전쪽 대조(Native / fresh WASM):
//! - `pdf/docs674/water_industry_plan-2020.pdf`: 3쪽 99.87% / 99.81%, 전체 5쪽(PDF 5쪽), 전쪽 최저 99.78% / 99.81%
//! - `pdf/docs674/exemption_license_table-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 6쪽(PDF 6쪽), 전쪽 최저 99.94% / 99.92%
//! - `pdf/docs674/labor_trend_proposal-2020.pdf`: 10쪽 99.95% / 99.99%, 전체 12쪽(PDF 12쪽), 전쪽 최저 99.74% / 99.81%
//!
//! 증거는 `mydocs/pr/assets/docs674/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use base64::Engine as _;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::wmf::converter::{SVGPlayer, WMFConverter};
use rhwp::DocumentCore;

const PLAN: &str = "samples/docs674/water_industry_plan.hwp";
const LICENSES: &str = "samples/docs674/exemption_license_table.hwp";
const WINDOWS: &str = "samples/table_scattered_header_rowbreak.hwp";
const PROPOSAL: &str = "samples/docs674/labor_trend_proposal.hwp";

fn open(path: &str, pages: u32) -> DocumentCore {
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(core.page_count(), pages, "{path}");
    core
}

#[derive(Default)]
struct Page {
    /// 글줄의 글자와 기준선.
    lines: Vec<(String, f64)>,
    /// (행, 병합 행 수, 상자).
    cells: Vec<(u16, u16, BoundingBox)>,
}

fn page(core: &DocumentCore, index: u32) -> Page {
    fn walk(node: &RenderNode, out: &mut Page) {
        match &node.node_type {
            RenderNodeType::TableCell(cell) => {
                out.cells.push((cell.row, cell.row_span, node.bbox));
            }
            RenderNodeType::TextLine(line) => {
                let text: String = node
                    .children
                    .iter()
                    .filter_map(|child| match &child.node_type {
                        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                        _ => None,
                    })
                    .collect();
                if !text.trim().is_empty() {
                    out.lines.push((text, node.bbox.y + line.baseline));
                }
            }
            _ => {}
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Page::default();
    walk(&core.build_page_render_tree(index).unwrap().root, &mut out);
    out
}

impl Page {
    fn assert_baselines(&self, expected: &[(&str, f64)]) {
        for (text, baseline) in expected {
            let found: Vec<_> = self
                .lines
                .iter()
                .filter(|(line, _)| line.contains(text))
                .collect();
            assert_eq!(found.len(), 1, "{text}");
            let actual = found[0].1;
            assert!(
                (actual - baseline).abs() <= 2.0,
                "{text}: {actual} {baseline}"
            );
        }
    }
}

/// #674: 공백 줄과 글자처럼 취급한 표 줄로 된 문단은 줄 사이에서 나뉜다. 공백 줄은 2쪽 끝에
/// 남고 표는 3쪽 맨 위에서 시작한다.
#[test]
fn docs674_table_line_starts_at_the_top_of_the_next_page() {
    let core = open(PLAN, 5);
    page(&core, 1).assert_baselines(&[("동법 시행령 제26조제1항제4호", 935.3)]);
    let next = page(&core, 2);
    next.assert_baselines(&[
        ("각호와 같다", 178.0),
        ("수의계약기관 선정", 313.6),
        ("Ⅲ. 용역사업 내용", 683.6),
        ("물산업기술 연구개발 관리기관", 982.8),
    ]);
    page(&core, 3).assert_baselines(&[("물산업육성을 위한 우수 인력양성방안 연구", 142.2)]);
}

/// 반례: 문단이 줄을 함께 두라고 정하면 공백 줄도 표와 같이 다음 쪽으로 간다.
#[test]
fn docs674_kept_lines_move_together() {
    let mut core = open(PLAN, 5);
    let first = page(&core, 2).lines[0].1;
    let mut document = core.document().clone();
    let shape = document.sections[0].paragraphs[15].para_shape_id as usize;
    let mut kept = document.doc_info.para_shapes[shape].clone();
    kept.attr1 |= 1 << 18;
    kept.raw_data = None;
    document.doc_info.para_shapes.push(kept);
    document.sections[0].paragraphs[15].para_shape_id =
        (document.doc_info.para_shapes.len() - 1) as u16;
    core.set_document(document);
    let moved = page(&core, 2).lines[0].1;
    assert!(moved > first + 20.0, "{moved} {first}");
}

/// #453: 저장 상자가 행 합보다 0.4px 작아도 그 행은 앞 조각에서 끝난다. 다음 조각은 새 행에서
/// 시작하고 어느 행도 두 쪽에 걸쳐 되풀이되지 않는다.
#[test]
fn docs674_row_closed_by_a_rounded_frame_is_not_reopened() {
    let core = open(LICENSES, 6);
    let first = page(&core, 0);
    let last_row = first.cells.iter().map(|(row, _, _)| *row).max().unwrap();
    assert_eq!(last_row, 11);
    let second = page(&core, 1);
    // 제목 행(0)은 되풀이된다. 걸친 칸을 빼면 본문은 행 12 에서 시작한다.
    let opening: Vec<_> = second
        .cells
        .iter()
        .filter(|(row, span, _)| *row > 0 && *span == 1)
        .collect();
    assert_eq!(opening.iter().map(|(row, _, _)| *row).min(), Some(12));
    // 첫 본문 행의 위아래 괘선은 인쇄본 160.6, 247.6 이다.
    let head = opening.iter().find(|(row, _, _)| *row == 12).unwrap().2;
    assert!((head.y - 160.6).abs() <= 2.0, "{head:?}");
    let next = opening
        .iter()
        .filter(|(row, _, _)| *row > 12)
        .map(|(_, _, at)| at.y)
        .fold(f64::MAX, f64::min);
    assert!((next - 247.6).abs() <= 2.0, "{next}");
}

/// 반례: 저장 상자가 똑같이 1px 모자라도 그 행에 글자가 있으면 행은 통째로 다음 쪽에서 시작한다.
#[test]
fn docs674_short_frame_moves_a_row_with_text() {
    let core = open(WINDOWS, 52);
    let closing = page(&core, 37);
    assert!(closing.lines.iter().all(|(text, _)| text != "KS F 2278"));
    closing.assert_baselines(&[("KS F 10140-1", 1065.8)]);
    // 다음 쪽에서는 되풀이한 제목 행 바로 아래에 놓인다.
    let next = page(&core, 38);
    let opening = next
        .lines
        .iter()
        .find(|(text, _)| text == "KS F 2278")
        .unwrap();
    assert!((opening.1 - 113.4).abs() <= 2.0, "{opening:?}");
}

fn attribute(node: roxmltree::Node<'_, '_>, name: &str) -> f64 {
    node.attribute(name).unwrap().parse().unwrap()
}

/// #549: 그림 안에서 창을 작게 다시 정해도 조직도는 그림 상자 전체를 채운다. 맨 아랫줄 부서 이름의
/// 기준선은 인쇄본과 같다.
#[test]
fn docs674_nested_window_fills_the_picture() {
    let core = open(PROPOSAL, 12);
    let svg = core.render_page_svg_native(9).unwrap();
    let page = roxmltree::Document::parse(&svg).unwrap();
    let pictures: Vec<_> = page
        .descendants()
        .filter(|node| node.has_tag_name("image"))
        .filter_map(|node| {
            let href = node.attributes().find(|a| a.name() == "href")?.value();
            let data = href.strip_prefix("data:image/svg+xml;base64,")?;
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data)
                .unwrap();
            let frame = ["x", "y", "width", "height"].map(|name| attribute(node, name));
            Some((frame, String::from_utf8(bytes).unwrap()))
        })
        .collect();
    assert_eq!(pictures.len(), 1);
    let ([x, y, width, height], chart) = &pictures[0];
    let chart = roxmltree::Document::parse(chart).unwrap();
    let view: Vec<f64> = chart
        .root_element()
        .attribute("viewBox")
        .unwrap()
        .split_whitespace()
        .map(|value| value.parse().unwrap())
        .collect();
    // 바깥 창 4008×1314 가 그림의 장치 범위다.
    assert_eq!(view, [0.0, 0.0, 4008.0, 1314.0]);
    let label = |name: &str| {
        let found: Vec<_> = chart
            .descendants()
            .filter(|node| node.has_tag_name("text"))
            .filter(|node| {
                let text: String = node
                    .descendants()
                    .filter(|child| child.is_text())
                    .filter_map(|child| child.text())
                    .collect();
                text.contains(name)
            })
            .collect();
        assert_eq!(found.len(), 1, "{name}");
        let left = found[0]
            .descendants()
            .find(|node| node.has_tag_name("tspan"))
            .map_or_else(|| attribute(found[0], "x"), |cell| attribute(cell, "x"));
        (
            x + left / view[2] * width,
            y + attribute(found[0], "y") / view[3] * height,
        )
    };
    // 한글 2020 인쇄본의 글자 원점(96 DPI px).
    for (name, left, baseline) in [("서울청", 115.8, 965.1), ("경인청", 638.0, 965.1)] {
        let actual = label(name);
        assert!(
            (actual.0 - left).abs() <= 2.0 && (actual.1 - baseline).abs() <= 2.0,
            "{name}: {actual:?} {left} {baseline}"
        );
    }
}

/// 창 900×600 에서 시작해 이어지는 레코드를 그린 SVG 의 (viewBox 폭·높이, 그린 상자).
fn drawn(records: &[(u16, &[i16])]) -> ([f64; 2], [f64; 4]) {
    fn record(function: u16, parameters: &[i16], bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&(3 + parameters.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&function.to_le_bytes());
        for value in parameters {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    let mut bytes = Vec::new();
    for value in [1u16, 9, 0x0300, 0, 0, 4, 0, 0, 0] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    record(0x0103, &[8], &mut bytes);
    record(0x020C, &[600, 900], &mut bytes);
    for (function, parameters) in records {
        record(*function, parameters, &mut bytes);
    }
    record(0, &[], &mut bytes);
    let svg = WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
        .run()
        .unwrap();
    let svg = String::from_utf8(svg).unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    let shapes: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("polygon"))
        .collect();
    assert_eq!(shapes.len(), 1, "{svg}");
    let points: Vec<f64> = shapes[0]
        .attribute("points")
        .unwrap()
        .split([' ', ','])
        .filter(|value| !value.is_empty())
        .map(|value| value.parse().unwrap())
        .collect();
    let axis = |offset: usize| {
        let values = points.iter().skip(offset).step_by(2).copied();
        (
            values.clone().fold(f64::MAX, f64::min),
            values.fold(f64::MIN, f64::max),
        )
    };
    let ((left, right), (top, bottom)) = (axis(0), axis(1));
    let root = document.root_element();
    (
        [attribute(root, "width"), attribute(root, "height")],
        [left, top, right, bottom],
    )
}

const SAVE: (u16, &[i16]) = (0x001E, &[]);
const RESTORE: (u16, &[i16]) = (0x0127, &[-1]);
/// 논리 (30,20)~(90,60) 사각형.
const BOX: (u16, &[i16]) = (0x0324, &[4, 30, 20, 90, 20, 90, 60, 30, 60]);

/// MS-WMF META_SETWINDOWEXT: 뷰포트는 그대로이고 논리 창만 바뀐다.
#[test]
fn docs674_smaller_window_inside_save_dc_keeps_the_viewport() {
    let nested = drawn(&[SAVE, (0x020C, &[200, 300]), BOX, RESTORE]);
    assert_eq!(nested, ([900.0, 600.0], [90.0, 60.0, 270.0, 180.0]));
    // 두 번 다시 정해도 바깥 뷰포트에 대한 비율은 마지막 창으로 한 번만 정한다.
    let twice = drawn(&[
        SAVE,
        (0x020C, &[300, 450]),
        (0x020C, &[200, 300]),
        BOX,
        RESTORE,
    ]);
    assert_eq!(twice, nested);
    // RestoreDC 없이 끝나도 같은 범위다.
    assert_eq!(drawn(&[SAVE, (0x020C, &[200, 300]), BOX]), nested);
}

/// 반례: 창을 다시 정하지 않았거나 SaveDC 밖에서 정한 창은 좌표를 바꾸지 않는다.
#[test]
fn docs674_other_window_changes_keep_their_coordinates() {
    let plain = [30.0, 20.0, 90.0, 60.0];
    assert_eq!(drawn(&[SAVE, BOX, RESTORE]), ([900.0, 600.0], plain));
    assert_eq!(
        drawn(&[SAVE, (0x020C, &[600, 900]), BOX, RESTORE]),
        ([900.0, 600.0], plain)
    );
    assert_eq!(
        drawn(&[(0x020C, &[200, 300]), BOX]),
        ([300.0, 200.0], plain)
    );
}
