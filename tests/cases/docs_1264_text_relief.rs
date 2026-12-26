//! 관계형 + 고정형(겹침 간격·색). 문서 #1264의 양각·음각 글자를 한글 인쇄 간격으로 겹치는지 검사한다.
//! 주석 갱신 2026-12-26T10:52:15+09:00.
//! 본문 글자에 대한 상대 이동과 순서를 보며, 화면의 절대 좌표는 고정하지 않는다. 고정값은 한글 2020·2024 인쇄본의 벡터 좌표에서 읽은 간격과 색이다.
//! 측정 2026-12-26, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! weekly_work_plan.hwpx: 전체 21쪽(한글 2020 인쇄본과 같음, 수정 전 rhwp 22쪽).
//!   1쪽(양각 제목) Native 99.56 / fresh WASM 99.56, 전쪽 최저 99.17 / 99.17(2쪽).
//! 증거: mydocs/pr/assets/issue_1264_stored_inline_table_row/
#![cfg(not(target_arch = "wasm32"))]

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
use rhwp::renderer::TextStyle;
use rhwp::DocumentCore;
use std::path::PathBuf;

const SAMPLE: &str = "samples/docs1264/weekly_work_plan.hwpx";
/// 한글 인쇄 장치점 하나의 px.
const DOT: f64 = 96.0 / 600.0;

/// SVG `<text>` 하나의 (자리, 채움색). 장평이 있으면 자리는 `translate` 에 있다.
fn text_place(line: &str) -> ([f64; 2], &str) {
    let after = |key: &str, end: char| {
        let start = line.find(key).unwrap_or_else(|| panic!("{key}: {line}")) + key.len();
        let rest = &line[start..];
        &rest[..rest.find(end).expect("닫는 문자")]
    };
    let place = if line.contains("translate(") {
        let (x, y) = after("translate(", ')').split_once(',').expect("좌표 둘");
        [x, y]
    } else {
        [after(" x=\"", '"'), after(" y=\"", '"')]
    };
    (
        place.map(|value| value.parse().expect("좌표")),
        after("fill=\"", '"'),
    )
}

/// 48pt 양각 제목은 회색을 오른쪽 아래, 흰색을 왼쪽 위에 8장치점씩 옮겨 먼저 그리고 본문을 덮는다.
#[test]
fn an_embossed_title_is_raised_by_the_distance_hancom_prints() {
    let bytes =
        std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).expect(SAMPLE);
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let svg = core.render_page_svg_native(0).expect("1쪽");
    for glyph in ["간", "요", "업", "무"] {
        let passes: Vec<_> = svg
            .lines()
            .filter(|line| line.starts_with("<text") && line.contains(&format!(">{glyph}</text>")))
            .map(text_place)
            .collect();
        let [lower, upper, body] = passes.as_slice() else {
            panic!("{glyph}: 겹 {}개", passes.len());
        };
        assert_eq!(
            [lower.1, upper.1, body.1],
            ["#999999", "#ffffff", "#000000"],
            "{glyph}: 그리는 순서"
        );
        for axis in 0..2 {
            let dots = [lower, upper].map(|pass| (pass.0[axis] - body.0[axis]) / DOT);
            assert!(
                (dots[0] - 8.0).abs() < 0.01 && (dots[1] + 8.0).abs() < 0.01,
                "{glyph}: 축 {axis} 이동 {dots:?}장치점"
            );
        }
    }
}

fn relief_json(style: TextStyle) -> serde_json::Value {
    let run = TextRunNode {
        text: "가".into(),
        style,
        char_shape_id: None,
        para_shape_id: None,
        section_index: None,
        para_index: None,
        char_start: None,
        cell_context: None,
        is_para_end: false,
        is_line_break_end: false,
        rotation: 0.0,
        is_vertical: false,
        char_overlap: None,
        border_fill_id: 0,
        baseline: 60.0,
        field_marker: Default::default(),
        layout_positions: None,
        display_text: None,
    };
    let bounds = BoundingBox::new(0.0, 0.0, 100.0, 100.0);
    let op = PaintOp::text_run(bounds, run);
    let page = PageLayerTree::new(100.0, 100.0, LayerNode::leaf(bounds, None, vec![op]));
    let json: serde_json::Value = serde_json::from_str(&page.to_json()).expect("JSON");
    fn style_of(value: &serde_json::Value) -> Option<&serde_json::Value> {
        match value {
            serde_json::Value::Object(map) => map
                .get("style")
                .filter(|style| style.get("emboss").is_some())
                .or_else(|| map.values().find_map(style_of)),
            serde_json::Value::Array(items) => items.iter().find_map(style_of),
            _ => None,
        }
    }
    style_of(&json).expect("글자 모양").clone()
}

/// 기대값은 한글 2020·2024 인쇄본의 벡터 좌표에서 읽은 (글자 크기, 간격) 장치점이다.
#[test]
fn relief_distance_follows_the_printed_glyph_size() {
    for (size, distance) in [
        (75.0, 2.0),
        (80.0, 2.0),
        (125.0, 3.0),
        (167.0, 3.0),
        (200.0, 4.0),
        (208.0, 4.0),
        (233.0, 5.0),
        (400.0, 8.0),
    ] {
        for emboss in [true, false] {
            let style = relief_json(TextStyle {
                font_size: size * DOT,
                emboss,
                engrave: !emboss,
                ..Default::default()
            });
            let passes = style["reliefPasses"].as_array().expect("두 겹");
            let colors = if emboss {
                ["#999999", "#ffffff"]
            } else {
                ["#ffffff", "#999999"]
            };
            for ((pass, sign), color) in passes.iter().zip([1.0, -1.0]).zip(colors) {
                let dots = pass["offset"].as_f64().expect("간격") / DOT;
                assert!(
                    (dots - sign * distance).abs() < 0.01,
                    "크기 {size}장치점: {dots}"
                );
                assert_eq!(pass["color"], color, "크기 {size}장치점 양각 {emboss}");
            }
        }
    }
}

/// 양각도 음각도 아닌 글자에는 겹을 만들지 않는다.
#[test]
fn plain_text_has_no_relief() {
    let style = relief_json(TextStyle {
        font_size: 20.0,
        ..Default::default()
    });
    assert!(style.get("reliefPasses").is_none());
}
