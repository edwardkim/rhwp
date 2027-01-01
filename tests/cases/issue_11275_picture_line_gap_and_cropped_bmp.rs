//! 관계형(그림 줄 뒤 문단의 저장 자리)·고정형(그림 창의 600 DPI 장치 좌표, 116쪽).
//! 주석 갱신: 2027-01-02 02:10 KST
//!
//! 측정일 2027-01-02, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 Print 다.
//! 수정 전은 devel 13600a8811 Native 다. 값은 수정 전 / Native / fresh WASM.
//!
//! - `samples/issue11275/forest_technology_trends_report.hwp`
//!   ↔ `pdf/issue11275/forest_technology_trends_report-2020.pdf`(116쪽):
//!   28쪽 81.78/99.88/99.86, 66쪽 97.55/98.89/98.90, 79쪽 95.71/99.63/99.65,
//!   전쪽 최저 81.78/98.89/98.85.
//! - `samples/docs562/postal-elderly-care-review.hwp`
//!   ↔ `pdf/docs562/postal-elderly-care-review-2020.pdf`(86쪽):
//!   59쪽 99.04/99.15/99.15,
//!   전쪽 최저 98.45/98.45/98.45.
//! - `samples/issue10577/ip_statistics_final_report.hwp`
//!   ↔ `pdf/issue10577/ip_statistics_final_report-2020.pdf`(202쪽):
//!   171쪽 98.58/98.58/98.60,
//!   전쪽 최저 98.58/98.58/98.60.
//! - `samples/issue8382/1490000-200800034_vietnam_labor_report-rhwp.hwpx`
//!   ↔ `pdf/issue8382/1490000-200800034_vietnam_labor_report-rhwp-hwp2020.pdf`(123쪽):
//!   26쪽 99.96/99.96/99.98, 33쪽 99.96/99.97/99.98, 96쪽 99.98/99.98/99.99,
//!   전쪽 최저 98.55/98.55/98.56.
//!
//! 증거: `mydocs/pr/assets/issue_11275/{base,native,wasm}/<문서>_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/issue11275/forest_technology_trends_report.hwp";

fn open_sample(sample: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn open() -> DocumentCore {
    let core = open_sample(REPORT);
    assert_eq!(core.page_count(), 116, "한컴 2020 Print 116쪽");
    core
}

/// 본문 문단의 첫 줄 윗변. 칸과 글상자 안의 줄은 따로 센 문단 번호를 쓰므로 뺀다.
fn body_line_top(node: &RenderNode, para: usize) -> Option<f64> {
    match &node.node_type {
        RenderNodeType::Table(_) | RenderNodeType::TextBox => return None,
        RenderNodeType::TextLine(line) if line.para_index == Some(para) => {
            return Some(node.bbox.y);
        }
        _ => {}
    }
    node.children
        .iter()
        .find_map(|child| body_line_top(child, para))
}

fn body(node: &RenderNode) -> Option<BoundingBox> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox);
    }
    node.children.iter().find_map(body)
}

/// 28쪽: 그림만 있는 줄(문단 375) 뒤의 번호 문단(376)은 저장 줄이 없고 그다음 문단(377)은 있다.
/// 두 문단이 모두 저장 사다리의 자리에 놓여야 줄간격이 한 번만 들어간 것이다.
#[test]
fn unstored_paragraph_after_a_picture_line_keeps_the_line_spacing() {
    let core = open();
    let paragraphs = &core.document().sections[0].paragraphs;
    let picture = &paragraphs[375].line_segs[0];
    let next = &paragraphs[377].line_segs[0];
    assert!(paragraphs[376].line_segs.is_empty());
    assert!(picture.line_spacing > 0);

    let tree = core.build_page_render_tree(27).unwrap();
    let origin = body(&tree.root).expect("본문").y;
    let top = |para| body_line_top(&tree.root, para).unwrap_or_else(|| panic!("문단 {para}"));
    let stored = |vpos: i32| origin + f64::from(vpos) / 75.0;
    let line_end = picture.vertical_pos + picture.line_height + picture.line_spacing;
    // 번호 문단의 위 간격 200 HWPUNIT.
    assert!(
        (top(376) - stored(line_end + 200)).abs() < 0.5,
        "{}",
        top(376)
    );
    assert!(
        (top(377) - stored(next.vertical_pos)).abs() < 0.5,
        "{}",
        top(377)
    );
}

fn cropped_bitmaps(node: &LayerNode, found: &mut Vec<BoundingBox>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            children.iter().for_each(|c| cropped_bitmaps(c, found))
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            cropped_bitmaps(child, found);
        }
        LayerNodeKind::Leaf { ops } => found.extend(ops.iter().filter_map(|op| match op {
            PaintOp::Image { bbox, image, .. } if image.crop.is_some() => Some(*bbox),
            _ => None,
        })),
    }
}

/// 그 쪽의 자른 비트맵 창을 600 DPI 단위의 [왼쪽, 위, 너비, 높이]로 돌려준다.
fn print_windows(core: &DocumentCore, page: u32) -> Vec<[f64; 4]> {
    let tree = core
        .build_page_layer_tree_with_profile(page, RenderProfile::Print)
        .unwrap();
    let mut found = Vec::new();
    cropped_bitmaps(&tree.root, &mut found);
    // 인쇄 용지는 포인트 단위로 내림한 595 × 841pt 다.
    let (x, y) = (595.28 / 595.0 / 0.16, 841.89 / 841.0 / 0.16);
    let mut windows: Vec<[f64; 4]> = found
        .iter()
        .map(|b| [b.x * x, b.y * y, b.width * x, b.height * y])
        .collect();
    windows.sort_by(|a, b| a[0].total_cmp(&b[0]));
    windows
}

/// 66·79쪽: 글상자와 칸의 자른 24비트 BMP가 보이는 창은 한컴 인쇄본의 자르기 경로와 같은
/// 장치 좌표다. 기대값은 PDF 자르기 경로를 600 DPI 단위로 옮긴 값이다.
#[test]
fn cropped_bitmap_windows_start_where_hancom_clips_them() {
    let core = open();
    for (page, expected) in [
        (65, vec![[1027.0, 3774.0, 3078.0, 2035.0]]),
        (
            78,
            vec![
                [777.0, 4436.0, 1685.0, 1497.0],
                [1028.0, 1069.0, 2905.0, 1684.0],
                [2599.0, 4453.0, 1633.0, 1494.0],
            ],
        ),
    ] {
        let windows = print_windows(&core, page);
        assert_eq!(windows.len(), expected.len(), "{}쪽", page + 1);
        for (window, expected) in windows.iter().zip(&expected) {
            for (value, want) in window.iter().zip(expected) {
                assert!(
                    (value - want).abs() < 0.5,
                    "{}쪽 {window:?} ≠ {expected:?}",
                    page + 1
                );
            }
        }
    }
}

/// 본문의 자른 24비트 BMP는 단의 원점과 상대 위치를 따로 반올림한 자리에서 시작한다.
/// 글자처럼 취급한 그림과 자리차지 그림이 같다. 기대값은 한컴 2020 PDF 자르기 경로의
/// [왼쪽, 위]다. 합친 뒤 올리면 다섯 곳 모두 한 축 이상이 어긋난다.
#[test]
fn body_bitmap_windows_round_the_column_and_the_offset_separately() {
    const LABOR: &str = "samples/issue8382/1490000-200800034_vietnam_labor_report-rhwp.hwpx";
    for (sample, page, expected) in [
        (
            "samples/docs562/postal-elderly-care-review.hwp",
            58,
            [714.0, 4871.0],
        ),
        (
            "samples/issue10577/ip_statistics_final_report.hwp",
            170,
            [1096.0, 1810.0],
        ),
        (LABOR, 25, [710.0, 1612.0]),
        (LABOR, 32, [711.0, 4292.0]),
        (LABOR, 95, [1002.0, 4266.0]),
    ] {
        let windows = print_windows(&open_sample(sample), page);
        assert!(
            windows
                .iter()
                .any(|w| (w[0] - expected[0]).abs() < 0.5 && (w[1] - expected[1]).abs() < 0.5),
            "{sample} {}쪽 {windows:?} ≠ {expected:?}",
            page + 1
        );
    }
}
