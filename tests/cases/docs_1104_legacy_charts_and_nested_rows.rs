//! 관계형·고정형. 문서 #1104·#478·#364·#655에서 구형 혼합 차트의 눈금과 레이블, 굵은 궁서 제목의 전진, 나란히 이어지는 중첩 표의 칸, 차트 뒤 문단의 자리를 검사한다. 전체 쪽수와 차트 눈금 값은 한글 인쇄본의 고정형이고, 좌표는 원본의 저장 줄·높이·여백에서 계산한다.
//! 주석 갱신 2027-01-01 11:58 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #1104 `consumer-price-trend-page-start-empty-line.hwp` 18쪽: 전쪽 최저 Native 99.13%(16쪽)·fresh WASM 99.08%(16쪽); 3쪽 99.46·99.48.
//! 문서 #478 `handover-form-yeongdeok.hwpx` 42쪽: 전쪽 최저 Native 98.54%(1쪽)·fresh WASM 98.55%(1쪽); 9쪽 99.82·99.82, 25쪽 99.74·99.71.
//! 문서 #364 `electrical-safety-rule-amendment.hwp` 21쪽: 전쪽 최저 Native 99.44%(5쪽)·fresh WASM 99.43%(5쪽); 17쪽 100.00·99.99, 19쪽 100.00·100.00, 20쪽 100.00·100.00, 21쪽 100.00·100.00.
//! 문서 #655 `advanced-trade-nation-report.hwp` 41쪽: 전쪽 최저 Native 98.67%(1쪽)·fresh WASM 98.70%(1쪽); 1쪽 98.67·98.70, 14쪽 99.99·99.99, 22쪽 100.00·100.00, 23쪽 100.00·100.00, 27쪽 99.99·99.99, 28쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_1104_legacy_charts/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine;
use rhwp::document_core::DocumentCore;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::renderer::TextStyle;

const PRICES: &str = "samples/issue9291/consumer-price-trend-page-start-empty-line.hwp";
const SAFETY: &str = "samples/docs364/electrical-safety-rule-amendment.hwp";
const ARTIST: &str = "samples/issue10555/artist_rights_act_comparison.hwp";
const CONTROLLER: &str = "samples/issue6764/1613000-202200037-air-traffic-controller-cbta.hwp";
const TRADE: &str = "samples/docs655/advanced-trade-nation-report.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn collect<'a>(node: &'a RenderNode, found: &mut Vec<&'a RenderNode>) {
    found.push(node);
    for child in &node.children {
        collect(child, found);
    }
}

/// `number` 쪽에서 본문 문단 `para` 가 소유한 첫 글줄의 상자.
fn line(core: &DocumentCore, number: u32, para: usize) -> BoundingBox {
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    nodes
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(para))
        })
        .unwrap_or_else(|| panic!("{number}쪽 문단 {para}"))
        .bbox
}

/// 수동 눈금으로 저장한 혼합 차트는 저장한 간격마다 레이블과 세로 눈금선을 하나씩 둔다.
#[test]
fn docs_1104_manual_category_steps_space_labels_and_grid_lines() {
    let core = open(PRICES, 18);
    let svg = core.render_page_svg_native(2).expect("3쪽");
    let start = svg.find("data-ole-chart-presentation").expect("차트");
    let chart = &svg[start..];
    // 인쇄본의 범주 레이블은 해마다 1월 여덟 개뿐이다.
    for year in 2005..=2012 {
        assert_eq!(chart.matches(&format!(">{year}.1월</text>")).count(), 1);
    }
    assert!(!chart.contains(">2월</text>") && !chart.contains(">.2월</text>"));
    for value in ["80", "110", "0", "6"] {
        assert!(chart.contains(&format!(">{value}</text>")), "{value}");
    }
    // 표식을 끈 꺾은선에는 표식 사각형이 없다.
    assert!(chart.contains("stroke=\"#ff0000\""));
    assert!(!chart.contains("fill=\"#ff0000\""));
}

/// 굵은 `신명 궁서` 제목의 한글은 1.05em, 괄호와 공백은 0.5em 을 바탕으로 나아간다.
#[test]
fn docs_478_bold_sinmyeong_gungseo_advances() {
    let style = TextStyle {
        font_family: "신명 궁서".into(),
        font_size: 20.0,
        bold: true,
        source_verified_hft_bold_tracking: true,
        ..Default::default()
    };
    let at = EmbeddedTextMeasurer.compute_char_positions("임시 (", &style);
    let advance = |index: usize| at[index + 1] - at[index];
    assert!((advance(0) - 21.0).abs() < 0.1, "{at:?}");
    assert!((advance(2) - 10.0).abs() < 0.1, "{at:?}");
}

struct Table {
    frame: BoundingBox,
    cells: Vec<(u16, u16, BoundingBox)>,
}

fn table(node: &RenderNode) -> Table {
    Table {
        frame: node.bbox,
        cells: node
            .children
            .iter()
            .filter_map(|child| match &child.node_type {
                RenderNodeType::TableCell(cell) => Some((cell.row, cell.col, child.bbox)),
                _ => None,
            })
            .collect(),
    }
}

/// 그 쪽의 표를 바깥 표부터 준다.
fn tables(core: &DocumentCore, number: u32) -> Vec<Table> {
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    nodes
        .iter()
        .filter(|node| matches!(&node.node_type, RenderNodeType::Table(_)))
        .map(|node| table(node))
        .collect()
}

/// 쪽 끝까지 닫은 칸은 안의 표를 위아래 가운데에 둔다.
#[test]
fn docs_364_page_end_cell_centers_its_nested_table() {
    let core = open(SAFETY, 21);
    let found = tables(&core, 19);
    let cell = found[0]
        .cells
        .iter()
        .find(|cell| (cell.0, cell.1) == (1, 0))
        .expect("칸")
        .2;
    let inner = found[1].frame;
    let above = inner.y - cell.y;
    let below = cell.y + cell.height - inner.y - inner.height;
    assert!(above > 10.0, "{above}");
    assert!((above - below).abs() < 4.0, "{above} {below}");
}

/// 이어받은 안의 표 뒤에 문단이 있으면 그 문단은 저장된 자기 자리에서 시작한다.
#[test]
fn docs_364_paragraph_after_continued_nested_table_keeps_its_stored_place() {
    let core = open(ARTIST, 30);
    let cell = tables(&core, 28)[0].cells[0].2;
    // 칸 안여백 141HU 아래, 뒤 문단의 저장 위치 11952HU.
    let place = line(&core, 28, 9).y - cell.y;
    assert!((place - (141.0 + 11952.0) * HU).abs() < 0.5, "{place}");
}

/// 이어받은 칸은 안의 표에서 끝나고, 앞 쪽에 두고 온 줄 간격을 다음 행 앞에 남기지 않는다.
#[test]
fn docs_364_continued_cell_closes_at_its_nested_table() {
    let core = open(SAFETY, 21);
    let found = tables(&core, 20);
    let cell = found[0]
        .cells
        .iter()
        .find(|cell| (cell.0, cell.1) == (1, 0))
        .expect("칸")
        .2;
    let inner = found[1].frame;
    let above = inner.y - cell.y;
    let below = cell.y + cell.height - inner.y - inner.height;
    assert!((above - below).abs() < 0.2, "{above} {below}");
    let next = found[0]
        .cells
        .iter()
        .find(|cell| (cell.0, cell.1) == (2, 0))
        .expect("다음 행")
        .2;
    assert!((next.y - cell.y - cell.height).abs() < 0.1);
}

/// 행 사이에서 이어받아 끝까지 담은 안쪽 표도 위아래에 같은 바깥 여백을 둔다. 인쇄본 59쪽의 닫는 선은
/// 276.5~276.75px 이고, 위 여백을 예약하지 않으면 1.5px 넘게 올라간다.
#[test]
fn docs_364_child_closed_after_a_row_break_keeps_both_outer_margins() {
    let core = open(CONTROLLER, 204);
    let found = tables(&core, 59);
    let cell = found[0].cells[0].2;
    let inner = found[1].frame;
    let above = inner.y - cell.y;
    let below = cell.y + cell.height - inner.y - inner.height;
    assert!(
        above > 1.0 && (above - below).abs() < 0.2,
        "{above} {below}"
    );
}

/// 글이 있는 줄에서 시작한 차트 뒤의 문단은 저장 줄 자리에서 이어진다.
#[test]
fn docs_655_paragraph_after_a_chart_keeps_its_stored_line() {
    let core = open(TRADE, 41);
    // 27쪽: 11844HU 줄에 붙은 차트 뒤의 문단은 30442HU 에 저장돼 있다.
    let gap = line(&core, 27, 585).y - line(&core, 27, 584).y;
    assert!((gap - (30442.0 - 11844.0) * HU).abs() < 0.5, "{gap}");
}

/// 옛 네모 숫자로 시작하는 문단은 저장 줄 대신 다시 나눈 줄로 넘어간다. 인쇄본 22쪽의
/// 셋째 문단 첫 줄은 저장 줄보다 한 글자 많은 "서비스시" 에서 끝난다.
#[test]
fn docs_655_legacy_symbol_paragraph_breaks_after_reflow() {
    let core = open(TRADE, 41);
    let tree = core.build_page_render_tree(21).expect("tree");
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let lines: Vec<String> = nodes
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
        .map(|node| {
            let mut runs = Vec::new();
            collect(node, &mut runs);
            runs.iter()
                .filter_map(|run| match &run.node_type {
                    RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let first = lines
        .iter()
        .position(|line| line.contains("선진국이라면"))
        .expect("셋째 문단");
    assert!(
        lines[first].trim_end().ends_with("서비스시"),
        "{:?}",
        &lines[first..first + 2]
    );
    assert!(lines[first + 1].starts_with("장의"));
}

/// 저장 줄 높이가 저장 틀 높이와 같은 차트는 그 줄의 윗변에서 시작한다.
#[test]
fn docs_655_inline_chart_starts_at_its_line_top() {
    let core = open(TRADE, 41);
    let tree = core.build_page_render_tree(39).expect("40쪽");
    let mut nodes = Vec::new();
    collect(&tree.root, &mut nodes);
    let chart = nodes
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::RawSvg(_)) && node.bbox.height > 200.0
        })
        .expect("차트")
        .bbox;
    let owner = line(&core, 40, 827);
    assert!((owner.height - 21032.0 * HU).abs() < 0.1);
    assert!((chart.y - owner.y).abs() < 0.1, "{chart:?} {owner:?}");
}

/// 표지 로고는 머리가 12바이트인 옛 BMP다. 가로 475·세로 249 화소를 16비트로 적는다.
#[test]
fn docs_655_core_header_bitmap_keeps_its_pixel_size() {
    let svg = open(TRADE, 41).render_page_svg_native(0).expect("svg");
    let logo = svg
        .split("<image ")
        .skip(1)
        .find(|element| element.contains("data:image/bmp"))
        .expect("표지 로고");
    let head = &logo[..logo.find("href").unwrap()];
    assert!(head.contains("width=\"475\""), "{head}");
    assert!(head.contains("height=\"249\""), "{head}");
}

/// 폭이 0인 점선 펜도 점선으로 그린다. 길이와 간격은 인쇄본에서 선 폭의 네 배다.
#[test]
fn docs_655_zero_width_dot_pen_stays_dotted() {
    let svg = open(TRADE, 41).render_page_svg_native(13).expect("14쪽");
    let pictures = svg
        .split("data:image/svg+xml;base64,")
        .skip(1)
        .map(|part| {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&part[..part.find('"').unwrap()])
                .expect("base64");
            String::from_utf8(bytes).expect("svg")
        })
        .collect::<String>();
    assert!(pictures.contains("stroke-dasharray=\"4 4\""));
    assert!(!pictures.contains("stroke-dasharray=\"0 0\""));
}
