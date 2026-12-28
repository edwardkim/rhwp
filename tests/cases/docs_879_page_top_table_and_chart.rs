//! 고정형·관계형. 문서 #879의 쪽 맨 위 표, 제목 아래 차트, `PATINVERT` 그러데이션, 인쇄 공급 글꼴의 전진을 검사한다.
//! 주석 갱신 2026-12-29T07:41:27+09:00 (새 파일).
//! 전체 쪽수는 한글 2020 인쇄본의 고정형이고, 쪽 소속·순서·비율은 관계형이다.
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! volunteer-network-research.hwp: 전체 193쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 6쪽 99.93 / 99.91, 21쪽 100.00 / 100.00, 36쪽 99.95 / 99.96, 43쪽 100.00 / 100.00, 100쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.63(5쪽), fresh WASM 98.64(5쪽).
//! 합성 WMF는 MS-WMF의 픽셀 연산 계약만 보며 시각 측정 대상이 아니다.
//! 증거: mydocs/pr/assets/issue_879_page_top/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};
use rhwp::wmf::converter::{SVGPlayer, WMFConverter};
use serde_json::Value;

const REPORT: &str = "samples/docs879/volunteer-network-research.hwp";

/// 인쇄본의 공급 관계: `HCI Poppy` 는 굴림 윤곽, 기호 슬롯 한양신명조의 결측은 한컴바탕이다.
/// 폭은 선언만으로 정해지므로 글꼴 파일은 필요하지 않다.
const PRINT_ENVIRONMENT: &str = r#"{
  "id": "docs879-hwp2020-print",
  "preserveSourceMetrics": true,
  "substitutions": {"HCI Poppy": "Gulim"},
  "trueTypeFaces": ["Gulim"],
  "documentGlyphFallbacks": [
    {"languageSlot": 5, "fontId": 4, "source": "한양신명조", "faces": ["Haansoft Batang"]}
  ]
}"#;

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn page(core: &DocumentCore, number: u32) -> PageRenderTree {
    core.build_page_render_tree(number - 1)
        .expect("render tree")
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

fn text_of(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
        _ => None,
    })
    .concat()
}

/// 글이 있는 줄을 (상자, 글) 로 늘어놓는다.
fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, text_of(node)))
    })
    .into_iter()
    .filter(|(_, text)| !text.trim().is_empty())
    .collect()
}

/// 뒤 문단의 저장 줄이 표 바깥 상자 높이에서 새 쪽을 시작하면 표만 그 쪽 맨 위로 간다.
/// 호스트 글줄은 앞쪽에 남는다.
#[test]
fn docs_879_table_moves_to_the_page_its_successor_restarts_on() {
    let core = open();
    assert_eq!(core.page_count(), 193);
    let tables = |number: u32| {
        pick(&page(&core, number).root, |node| {
            matches!(node.node_type, RenderNodeType::Table(_)).then(|| (node.bbox, text_of(node)))
        })
    };
    assert!(tables(20).is_empty(), "20쪽에는 표가 없다");
    let moved = tables(21);
    let (table, text) = &moved[0];
    assert!(text.contains("업무주선"), "{text}");
    let tree = page(&core, 21);
    let below: Vec<_> = lines(&tree.root)
        .into_iter()
        .filter(|(line, _)| line.y >= table.y + table.height - 0.5)
        .collect();
    let above = lines(&tree.root)
        .into_iter()
        .filter(|(line, _)| line.y + line.height <= table.y + 0.5)
        .count();
    assert_eq!(above, 0, "21쪽은 표로 시작한다");
    assert!(!below.is_empty());
}

/// 저장 줄이 자기 차트 띠 아래에 있으면 차트는 앞 제목 줄 바로 아래에서 시작한다.
#[test]
fn docs_879_chart_starts_right_under_its_title() {
    let core = open();
    let tree = page(&core, 43);
    let lines = lines(&tree.root);
    let title = lines
        .iter()
        .position(|(_, text)| text.contains("<그림 2>"))
        .expect("43쪽 그림 제목");
    let (title, next) = (lines[title].0, lines[title + 1].0);
    let charts = pick(&tree.root, |node| {
        (node.bbox.height > 200.0
            && node.bbox.y >= title.y
            && node.bbox.y + node.bbox.height <= next.y + 0.5
            && !matches!(node.node_type, RenderNodeType::Table(_)))
        .then_some(node.bbox)
    });
    let chart = charts.first().expect("제목과 뒤 본문 사이의 차트");
    assert!(
        chart.y - (title.y + title.height) < 2.0 * title.height,
        "차트가 제목에서 떨어졌다: {chart:?}"
    );
}

/// 첫 `character` 의 (글자 크기, 장평·자간 적용 전 전진) 을 HWPUNIT 로 준다.
fn advance(core: &DocumentCore, number: u32, character: char) -> (f64, f64) {
    let trace: Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(number - 1, r#"{"maxCharacters":4096}"#)
            .expect("글꼴 결정 기록"),
    )
    .expect("JSON");
    let record = trace["records"]
        .as_array()
        .expect("records")
        .iter()
        .find(|record| {
            record["source"]["codePoint"] == u32::from(character)
                && record["document"]["face"] == "한양신명조"
        })
        .unwrap_or_else(|| panic!("{number}쪽 {character} 없음"));
    let shape = record["source"]["charShapeId"].as_u64().expect("글자 모양") as usize;
    (
        f64::from(core.document().doc_info.char_shapes[shape].base_size),
        record["layoutMetric"]["baseAdvanceHwpunit"]
            .as_f64()
            .expect("전진"),
    )
}

/// 기호 슬롯의 공급자를 한컴바탕으로 선언하면 영문 슬롯을 굴림이 공급해도 그 폭을 쓴다.
/// 인쇄본 105쪽 `•` 는 474/1024em, 36쪽 `∙` 는 반각이다. 선언이 없으면 원본 칸 1em 이다.
#[test]
fn docs_879_declared_symbol_supplier_sets_the_bullet_advance() {
    let mut core = open();
    let (em, saved) = advance(&core, 36, '∙');
    assert_eq!(saved, em, "선언이 없으면 원본 칸");
    core.set_font_environment(Some(
        FontEnvironment::from_json(PRINT_ENVIRONMENT).expect("글꼴 환경"),
    ))
    .expect("글꼴 환경 적용");
    for (number, character, ratio) in [(105, '•', 474.0 / 1024.0), (36, '∙', 0.5)] {
        let (em, width) = advance(&core, number, character);
        assert!(
            (width - em * ratio).abs() <= em * 0.02,
            "{number}쪽 {character}: {width} / {em}"
        );
    }
}

fn record(bytes: &mut Vec<u8>, function: u16, parameters: &[i16]) {
    bytes.extend((3 + parameters.len() as u32).to_le_bytes());
    bytes.extend(function.to_le_bytes());
    bytes.extend(parameters.iter().flat_map(|value| value.to_le_bytes()));
}

/// 빨강·초록 `PATINVERT` 띠, 검정 삼각형, 다시 `second` 순서의 띠를 칠한 WMF의 (모양, 칠, 클립).
fn inverted_bands(second: [i16; 2]) -> Vec<(String, String, bool)> {
    let mut bytes = 0x9AC6_CDD7u32.to_le_bytes().to_vec();
    for value in [
        0i16, 0, 0, 100, 100, 96, 0, 0, 0, 1, 9, 0x0300, 0, 0, 4, 0, 0, 0,
    ] {
        bytes.extend(value.to_le_bytes());
    }
    // 0 빨강, 1 초록, 2 검정 브러시와 3 빈 펜.
    for rgb in [[255u8, 0], [0, 255], [0, 0]] {
        record(&mut bytes, 0x02FC, &[0, i16::from_le_bytes(rgb), 0, 0]);
    }
    record(&mut bytes, 0x02FA, &[5, 0, 0, 0, 0]);
    record(&mut bytes, 0x012D, &[3]);
    let bands = |bytes: &mut Vec<u8>, brushes: [i16; 2]| {
        for (left, brush) in [(0, brushes[0]), (50, brushes[1])] {
            record(bytes, 0x012D, &[brush]);
            // 비트맵 없는 META_DIBBITBLT: 연산, 원본 y·x, 예약, 높이, 폭, 목적 y·x.
            record(bytes, 0x0940, &[0x0049, 0x005A, 0, 0, 0, 100, 50, 0, left]);
        }
    };
    bands(&mut bytes, [0, 1]);
    record(&mut bytes, 0x012D, &[2]);
    record(&mut bytes, 0x0324, &[3, 50, 10, 90, 90, 10, 90]);
    bands(&mut bytes, second);
    record(&mut bytes, 0, &[]);
    let svg = WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
        .run()
        .expect("WMF");
    let svg = String::from_utf8(svg).expect("UTF-8");
    assert!(!svg.contains("data-rhwp-rop2"));
    let doc = roxmltree::Document::parse(&svg).expect("SVG");
    doc.descendants()
        .filter(|node| node.has_tag_name("polygon") || node.has_tag_name("rect"))
        .filter(|node| !node.ancestors().any(|up| up.has_tag_name("clipPath")))
        .map(|node| {
            (
                node.tag_name().name().to_string(),
                node.attribute("fill").unwrap_or_default().to_string(),
                node.attribute("clip-path").is_some(),
            )
        })
        .collect()
}

/// 브러시 사각형의 `PATINVERT`(D ⊕ P)도 두 번이면 상쇄되어 검정 도형 안에만 띠가 남는다.
#[test]
fn docs_879_paired_pattern_inverts_paint_only_inside_the_black_shape() {
    let band = |fill: &str| ("rect".to_string(), fill.to_string(), true);
    assert_eq!(inverted_bands([0, 1]), [band("#FF0000"), band("#00FF00")]);
    // 색이 다른 띠는 상쇄되지 않으므로 어떤 요소도 버리거나 자르지 않는다.
    let unpaired = inverted_bands([1, 0]);
    assert_eq!(unpaired.len(), 5);
    assert!(unpaired.iter().all(|(_, _, clipped)| !clipped));
}
