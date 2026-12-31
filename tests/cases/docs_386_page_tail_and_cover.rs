//! 관계형·고정형. 문서 #386·#749·#593의 표가 채운 끝 쪽 뒤의 빈 쪽, 글자 테두리가 있는 가운데 제목의 끝 공백, 블록 기호의 전진폭, EMF 선 묶음 기록, 나뉜 표 뒤 새 쪽 글줄, 이어 온 도형 줄의 높이, WMF 자르기와 비트맵 원본을 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T15:09:24+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #386 authority-delegation-table.hwp: 전체 5쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 4쪽 99.97 / 99.97, 5쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.97(4쪽), fresh WASM 99.97(4쪽).
//! #749 social-service-job-evaluation.hwp: 전체 23쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.73 / 99.73, 2쪽 99.86 / 99.85, 3쪽 99.84 / 99.81.
//!   전쪽 최저: Native 99.72(14쪽), fresh WASM 99.72(14쪽).
//! #593 national-technology-planning-report.hwp: 전체 173쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 46쪽 99.95 / 99.95, 49쪽 99.98 / 99.98, 101쪽 100.00 / 99.99, 115쪽 96.54 / 96.62.
//!   전쪽 최저: Native 96.54(115쪽), fresh WASM 96.62(115쪽).
//! 증거: mydocs/pr/assets/issue_386_page_tail/{delegation,evaluation,planning}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::emf::convert_to_standalone_svg;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::renderer::TextStyle;
use rhwp::wmf::converter::{SVGPlayer, WMFConverter};

const DELEGATION: &str = "samples/docs386/authority-delegation-table.hwp";
const EVALUATION: &str = "samples/docs749/social-service-job-evaluation.hwp";
const PLANNING: &str = "samples/docs593/national-technology-planning-report.hwp";

fn open(sample: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages, "{sample}");
    core
}

fn runs(node: &RenderNode, found: &mut Vec<(BoundingBox, String)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        found.push((node.bbox, run.text.clone()));
    }
    for child in &node.children {
        runs(child, found);
    }
}

fn page(core: &DocumentCore, number: u32) -> Vec<(BoundingBox, String)> {
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    runs(&tree.root, &mut found);
    found
}

/// 같은 줄의 글자를 이어 붙인 (줄 위치, 글) 목록이다.
fn page_lines(core: &DocumentCore, number: u32) -> Vec<(f64, String)> {
    let mut found: Vec<(f64, String)> = Vec::new();
    for (bbox, text) in page(core, number) {
        match found.last_mut() {
            Some((y, line)) if (*y - bbox.y).abs() < 0.5 => line.push_str(&text),
            _ => found.push((bbox.y, text)),
        }
    }
    found
}

/// 표가 넷째 쪽을 채워 끝 빈 문단의 줄 상자가 남은 자리에 들지 않는다. 한글은 빈 다섯째 쪽을 인쇄한다.
#[test]
fn docs_386_blank_line_below_a_full_table_keeps_its_page() {
    let core = open(DELEGATION, 5);
    let shown = |number| {
        page(&core, number)
            .iter()
            .any(|(_, text)| !text.trim().is_empty())
    };
    assert!(shown(4));
    assert!(!shown(5));
}

/// 오른쪽 테두리를 가진 글자 모양도 끝 공백은 가운데 정렬의 폭에 들지 않는다.
/// 두 제목 줄은 글자 모양이 같으므로 보이는 글의 중심이 같다.
#[test]
fn docs_749_bordered_title_centers_without_its_trailing_space() {
    let core = open(EVALUATION, 23);
    let rows = page(&core, 1);
    let find = |text: &str| {
        rows.iter()
            .find(|(_, run)| run == text)
            .unwrap_or_else(|| panic!("{text}: {rows:?}"))
            .0
    };
    let first = find("사회서비스 일자리 사업 ");
    let second = find("평가체계 구축 연구");
    // 첫 줄은 음절이 둘 더 많고 글과 낱말 공백은 같다. 끝 공백이 폭에 들면 시작이 반 칸 더 왼쪽이다.
    let syllable = (second.width - space(&first, &second) * 2.0) / 8.0;
    let expected = second.x - syllable;
    assert!(
        (first.x - expected).abs() < 1.0,
        "{} != {expected}",
        first.x
    );
}

/// 두 줄의 폭 차이(음절 둘과 끝 공백 하나)에서 낱말 공백 하나의 폭을 구한다.
fn space(first: &BoundingBox, second: &BoundingBox) -> f64 {
    // first = 10s + 3b, second = 8s + 2b
    (8.0 * first.width - 10.0 * second.width) / 4.0
}

/// KoPub 에 없는 블록 기호는 한컴바탕의 1em 으로 나아간다.
#[test]
fn docs_749_block_element_advances_one_em() {
    let style = TextStyle {
        font_family: "KoPub돋움체 Bold".into(),
        font_size: 20.0,
        ..Default::default()
    };
    let at = EmbeddedTextMeasurer.compute_char_positions("▍연", &style);
    assert!((at[1] - 20.0).abs() < 0.1, "{at:?}");
}

/// KoPub 에 있는 상자 그리기 글자는 그 글리프의 0.9em 으로 나아간다.
#[test]
fn docs_749_box_drawing_uses_the_kopub_advance() {
    for font_family in ["KoPub돋움체 Bold", "KoPub바탕체 Light"] {
        let style = TextStyle {
            font_family: font_family.into(),
            font_size: 20.0,
            ..Default::default()
        };
        let at = EmbeddedTextMeasurer.compute_char_positions("┃약", &style);
        assert!((at[1] - 18.0).abs() < 0.1, "{font_family}: {at:?}");
    }
}

/// `EMR_POLYPOLYLINE16` 세 개로 그린 머리띠의 굵은 선 둘과 가는 선 하나가 모두 나온다.
#[test]
fn docs_749_emf_poly_polylines_are_drawn() {
    let core = open(EVALUATION, 23);
    let emf = core
        .document()
        .bin_data_content
        .iter()
        .map(|content| content.data.load())
        .find(|bytes| bytes.get(40..44) == Some(b" EMF"))
        .expect("EMF");
    let svg = String::from_utf8(convert_to_standalone_svg(&emf).expect("svg")).unwrap();
    // 원본 기록의 색: 바탕 띠, 아래 선, 진한 띠.
    for color in ["rgb(220,221,221)", "rgb(0,0,0)", "rgb(114,113,113)"] {
        let stroke = format!("stroke=\"{color}\"");
        assert_eq!(svg.matches(&stroke).count(), 1, "{color}: {svg}");
    }
    assert!(svg.contains("stroke-linecap=\"round\""), "{svg}");
}

/// 컷으로 끝난 나뉜 표의 호스트 글줄은 새 쪽 맨 위, 저장한 문단 위 간격 아래에서 시작한다.
#[test]
fn docs_593_host_line_after_a_cut_table_opens_the_next_page() {
    let core = open(PLANNING, 173);
    let has = |text: &str| text.contains("수행주체의 독립성 문제");
    assert!(!page_lines(&core, 45).iter().any(|(_, text)| has(text)));
    let rows = page_lines(&core, 46);
    let top = |wanted: &dyn Fn(&str) -> bool| {
        let found: Vec<f64> = rows
            .iter()
            .filter(|(_, text)| wanted(text))
            .map(|(y, _)| *y)
            .collect();
        assert_eq!(found.len(), 1, "{rows:?}");
        found[0]
    };
    let host = top(&has);
    let next = top(&|text: &str| text.contains("수행주체가 행정부에"));
    assert!(host < next, "{host} {next}");
}

/// 앞 쪽에서 이어 온 문단의 도형 줄도 도형 높이만큼 흐름을 내린다. 그림 제목은 조직도 아래에 있다.
#[test]
fn docs_593_caption_follows_the_continued_shape_line() {
    let core = open(PLANNING, 173);
    let tree = core.build_page_render_tree(48).expect("tree");
    fn group_bottom(node: &RenderNode) -> Option<f64> {
        if matches!(node.node_type, RenderNodeType::Group(_)) {
            return Some(node.bbox.y + node.bbox.height);
        }
        node.children.iter().find_map(group_bottom)
    }
    let bottom = group_bottom(&tree.root).expect("group");
    let caption = page(&core, 49)
        .into_iter()
        .find(|(_, text)| text.contains("추진체계"))
        .expect("caption")
        .0;
    assert!(caption.y >= bottom, "{} {bottom}", caption.y);
}

/// 자기 창을 가진 WMF의 자르기 (0, 0, 15000, 15000)은 6272×3293 창의 왼쪽 위 200×200이다.
#[test]
fn docs_593_wmf_crop_uses_the_window_extent() {
    let svg = open(PLANNING, 173)
        .render_page_svg_native(100)
        .expect("svg");
    let doc = roxmltree::Document::parse(&svg).expect("xml");
    let image = doc
        .descendants()
        .find(|node| {
            node.has_tag_name("image")
                && node
                    .parent()
                    .is_some_and(|p| p.has_tag_name("svg") && p.attribute("viewBox").is_some())
        })
        .expect("cropped picture");
    let shown: Vec<f64> = image
        .parent()
        .unwrap()
        .attribute("viewBox")
        .unwrap()
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    let full: f64 = image.attribute("width").unwrap().parse().unwrap();
    assert!(
        (shown[2] / full - 15000.0 / 470400.0).abs() < 0.001,
        "{shown:?} {full}"
    );
}

/// 519칸 비트맵을 520칸으로 읽는 WMF 기록은 남은 원본만 목적 사각형 전체에 늘린다.
#[test]
fn docs_593_wmf_bitmap_source_stops_at_the_bitmap_edge() {
    let core = open(PLANNING, 173);
    let wmf = core
        .document()
        .bin_data_content
        .iter()
        .map(|content| content.data.load())
        .filter(|bytes| bytes.starts_with(&[1, 0, 9, 0]))
        .max_by_key(|bytes| bytes.len())
        .expect("WMF");
    let svg = WMFConverter::new(&wmf[..], SVGPlayer::new()).run().unwrap();
    let svg = String::from_utf8(svg).unwrap();
    let doc = roxmltree::Document::parse(&svg).expect("xml");
    let image = doc
        .descendants()
        .find(|node| node.has_tag_name("image"))
        .expect("image");
    // 남은 원본이 비트맵 전체이므로 창을 두지 않고 비트맵이 목적 사각형을 채운다.
    assert_eq!(image.attribute("preserveAspectRatio"), Some("none"));
    assert_ne!(image.attribute("width"), Some("519"));
    assert!(!svg.contains("viewBox=\"0 0 520 229\""));
    // 창 끝에 마지막 화소 번호를 적은 그림은 창(522×228)을 틀에 맞추고 넘친 한 칸을 자른다.
    assert_eq!(doc.root_element().attribute("viewBox"), Some("0 0 522 228"));
}
