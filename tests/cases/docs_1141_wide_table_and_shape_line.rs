//! 관계형·고정형. 문서 #1141에서 본문보다 넓은 표의 폭, 아래 여백이 음수인 도형 줄의 높이, WMF 차트 다각형의 획을 검사한다. 전체 쪽수는 한글 인쇄본의 고정형이고, 폭과 높이는 원본 저장값에서 계산한다.
//! 주석 갱신 2027-01-01 11:58 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #1141 `consumer-price-trend-201805.hwp` 25쪽: 전쪽 최저 Native 98.48%(10쪽)·fresh WASM 98.47%(10쪽); 9쪽 99.82·99.89.
//! 증거: mydocs/pr/assets/issue_1104_legacy_charts/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine;
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const TREND: &str = "samples/docs1141/consumer-price-trend-201805.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(TREND);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 25);
    core
}

fn collect(node: &RenderNode, found: &mut Vec<(RenderNodeType, BoundingBox)>) {
    found.push((node.node_type.clone(), node.bbox));
    for child in &node.children {
        collect(child, found);
    }
}

fn nodes(core: &DocumentCore, number: u32) -> Vec<(RenderNodeType, BoundingBox)> {
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

fn line(found: &[(RenderNodeType, BoundingBox)], para: usize) -> BoundingBox {
    found
        .iter()
        .find(|(kind, _)| {
            matches!(kind, RenderNodeType::TextLine(line) if line.para_index == Some(para))
        })
        .unwrap_or_else(|| panic!("문단 {para}"))
        .1
}

/// 도형 2240HU 에 아래 여백 -459HU 가 붙은 줄은 저장 높이 1781HU 가 아니라 도형 높이만큼 나아간다.
/// 인쇄본에서 뒤 표의 위 괘선은 저장 자리보다 459HU 아래에 있다.
#[test]
fn docs_1141_negative_margin_shape_line_advances_by_the_shape() {
    let core = open();
    let found = nodes(&core, 4);
    let body = found
        .iter()
        .find(|(kind, _)| matches!(kind, RenderNodeType::Body { .. }))
        .expect("본문")
        .1;
    let shape_line = body.y + 40534.0 * HU;
    let advance = line(&found, 12).y - shape_line;
    assert!((advance - 2240.0 * HU).abs() < 0.1, "{advance}");
    // 이어지는 두 줄은 저장 간격을 지킨다.
    let step = line(&found, 13).y - line(&found, 12).y;
    assert!((step - 1000.0 * HU).abs() < 0.1, "{step}");
}

/// 칸을 채운 그림에 밀려 폭이 0인 줄은 표를 본문 폭으로 줄이라는 근거가 아니다.
#[test]
fn docs_1141_table_wider_than_the_body_keeps_its_declared_width() {
    let core = open();
    let found = nodes(&core, 9);
    let widest = found
        .iter()
        .filter(|(kind, _)| matches!(kind, RenderNodeType::Table(_)))
        .map(|(_, bbox)| bbox.width)
        .fold(0.0, f64::max);
    assert!((widest - 49890.0 * HU).abs() < 0.5, "{widest}");
}

/// 면과 같은 색의 폭 1 펜은 가는 띠로 그린 차트 선을 굵게 만들지 않는다.
#[test]
fn docs_1141_wmf_polygon_bands_have_no_outline_of_their_own() {
    let svg = open().render_page_svg_native(8).expect("9쪽");
    let mut charts = 0;
    for part in svg.split("data:image/svg+xml;base64,").skip(1) {
        let data = &part[..part.find('"').expect("끝")];
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .expect("base64");
        let chart = String::from_utf8(bytes).expect("utf-8");
        let bands: Vec<&str> = chart
            .split('<')
            .filter(|element| {
                (element.starts_with("polygon") || element.starts_with("path"))
                    && element.contains("fill=\"#0000FF\"")
            })
            .collect();
        if bands.is_empty() {
            continue;
        }
        charts += 1;
        for band in bands {
            assert!(!band.contains("stroke=\"#0000FF\""), "{band}");
        }
    }
    assert_eq!(charts, 4);
}
