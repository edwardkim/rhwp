//! 관계형·고정형. 문서 #800·#797에서 쪽을 연 표 뒤 빈 줄, 앞 쪽에 남은 어울림 도형, 걸침 칸이 있는 행의 나눔, 차트의 그림 영역, WMF 글자의 기준선, 쪽을 닫는 표 줄을 검사한다. 전체 쪽수와 차트 축 자리는 한글 인쇄본의 고정형이고, 나머지는 원본 저장 줄에서 계산한다.
//! 주석 갱신 2027-01-01 11:58 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #800 `district-organization-diagnosis.hwp` 185쪽: 전쪽 최저 Native 98.06%(5쪽)·fresh WASM 98.05%(5쪽); 3쪽 100.00·100.00, 4쪽 98.34·98.33, 11쪽 99.93·99.90, 55쪽 100.00·100.00, 57쪽 100.00·100.00, 58쪽 100.00·100.00, 68쪽 100.00·100.00, 141쪽 98.85·98.77, 147쪽 99.97·99.97, 150쪽 100.00·100.00.
//! 문서 #797 `district-welfare-needs-survey.hwp` 594쪽: 전쪽 최저 Native 99.24%(523쪽)·fresh WASM 99.25%(523쪽); 592쪽 100.00·100.00, 593쪽 99.96·99.96.
//! 증거: mydocs/pr/assets/issue_1104_legacy_charts/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine;
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const DIAGNOSIS: &str = "samples/docs800/district-organization-diagnosis.hwp";
const SURVEY: &str = "samples/docs797/district-welfare-needs-survey.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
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

fn body(found: &[(RenderNodeType, BoundingBox)]) -> BoundingBox {
    found
        .iter()
        .find(|(kind, _)| matches!(kind, RenderNodeType::Body { .. }))
        .expect("본문")
        .1
}

fn text_top(found: &[(RenderNodeType, BoundingBox)], text: &str) -> Option<f64> {
    found.iter().find_map(|(kind, bbox)| match kind {
        RenderNodeType::TextRun(run) if run.text.contains(text) => Some(bbox.y),
        _ => None,
    })
}

/// 쪽을 연 장 제목 표의 빈 호스트 줄도 표 아래에서 한 번 나아간다. 뒤 제목은 저장 줄 15645HU 에 있다.
#[test]
fn docs_800_line_after_page_opening_table_keeps_its_stored_origin() {
    let core = open(DIAGNOSIS, 185);
    let found = nodes(&core, 68);
    let top = text_top(&found, "절 개요").expect("절 제목") - body(&found).y;
    assert!((top - 15645.0 * HU).abs() < 0.5, "{top}");
}

/// 달린 줄만 다음 쪽으로 되감긴 어울림 도형은 문단이 시작한 쪽에서 용지 아래로 내려간다.
#[test]
fn docs_800_square_shape_of_a_rewound_line_leaves_the_next_page_clear() {
    let core = open(DIAGNOSIS, 185);
    let start = nodes(&core, 3);
    let page = start[0].1;
    let top = text_top(&start, "동력확보").expect("도형 글");
    assert!(top > page.y + page.height, "{top}");
    assert_eq!(text_top(&nodes(&core, 4), "동력확보"), None);
}

/// 표의 끝 행 높이. 걸침 칸은 세지 않는다.
fn last_row_height(core: &DocumentCore, number: u32, row: u16) -> f64 {
    nodes(core, number)
        .iter()
        .find_map(|(kind, bbox)| match kind {
            RenderNodeType::TableCell(cell) if cell.row == row && cell.col == 3 => {
                Some(bbox.height)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{number}쪽 {row}행"))
}

/// 걸침 칸의 선언 높이를 앞 행들이 다 썼으면 나뉜 끝 행은 제 줄에서 닫힌다. 걸침 칸이 저장한 첫
/// 조각이 더 높으면 그 조각까지 연다.
#[test]
fn docs_800_split_rows_close_at_their_stored_lines() {
    let core = open(DIAGNOSIS, 185);
    // 55쪽 끝 행은 네 줄(간격 1174HU)과 안 여백에서 닫힌다.
    let rows = last_row_height(&core, 55, 246);
    assert!((rows - 62.6).abs() < 1.0, "{rows}");
    // 57쪽 끝 행은 걸침 칸의 저장 줄 셋 3244HU 와 안 여백 282HU 다.
    let rows = last_row_height(&core, 57, 259);
    assert!((rows - (3244.0 + 282.0) * HU).abs() < 0.5, "{rows}");
}

fn number(tag: &str, name: &str) -> f64 {
    let value = &tag[tag.find(&format!(" {name}=\"")).expect("속성") + name.len() + 3..];
    value[..value.find('"').expect("끝")].parse().expect("수")
}

/// 눈금 없는 가로 누적 차트는 한 줄 범례를 쓰고, 이웃 막대의 계열 끝을 선으로 잇는다.
#[test]
fn docs_800_percent_bar_chart_draws_series_lines_above_one_legend_row() {
    let svg = open(DIAGNOSIS, 185)
        .render_page_svg_native(10)
        .expect("11쪽");
    // 계열 여덟 개의 끝을 두 막대 사이에서 하나씩 잇는다. 차트는 두 개다.
    assert_eq!(svg.matches("hwp-chart-series-line").count(), 16);
    let rows: Vec<f64> = ["인천중구", "인천연수구", "인천서구"]
        .iter()
        .map(|name| {
            let end = svg.find(&format!(">{name}</text>")).expect("범례");
            number(&svg[svg[..end].rfind("<text").expect("글")..end], "y")
        })
        .collect();
    assert!(rows.windows(2).all(|pair| pair[0] == pair[1]), "{rows:?}");
}

/// WMF 의 맑은 고딕은 글자 칸 위끝에서 1.088em 아래에 기준선을 둔다. 첫 표 그림의 "신설" 줄은 칸 안에 있다.
#[test]
fn docs_800_wmf_malgun_text_sits_on_its_own_ascent() {
    let svg = open(DIAGNOSIS, 185)
        .render_page_svg_native(146)
        .expect("147쪽");
    let data = svg
        .split("data:image/svg+xml;base64,")
        .nth(1)
        .expect("그림");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&data[..data.find('"').expect("끝")])
        .expect("base64");
    let picture = String::from_utf8(bytes).expect("utf-8");
    let title = picture.split("<text ").nth(1).expect("제목");
    // 15 단위 글자의 칸 위끝은 1 이고 기준선은 16.3 단위 아래다(0.8em 이면 13).
    assert_eq!(number(&format!(" {title}"), "font-size"), 15.0);
    assert_eq!(number(&format!(" {title}"), "y"), 17.0);
}

/// 표 줄의 줄간격과 문단 아래 간격을 다 쓴 자리에 다음 줄이 들어가지 않으면 그 줄이 새 쪽을 연다.
#[test]
fn docs_797_line_after_page_filling_table_opens_the_next_page() {
    let core = open(SURVEY, 594);
    let found = nodes(&core, 592);
    let frame = body(&found);
    let first = found
        .iter()
        .find(|(kind, bbox)| {
            matches!(kind, RenderNodeType::TextLine(line) if line.para_index == Some(3129))
                && bbox.y >= frame.y
        })
        .expect("592쪽 첫 줄")
        .1;
    assert!((first.y - frame.y).abs() < 0.1, "{first:?} {frame:?}");
}
