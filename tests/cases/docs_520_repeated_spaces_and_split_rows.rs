//! 관계형. 문서 #520·#342·#355·#77·#165의 거듭 친 공백 줄 나눔, 나뉜 행의 빈 끝 조각, 통째로 넘긴 한 행 표, 저장된 꺾은선 차트 배치, 잘린 WMF 글자를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T15:09:21+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #520 facility-use-permit-form.hwp: 전체 2쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 2쪽 100.00 / 100.00.
//!   전쪽 최저: Native 100.00(1쪽), fresh WASM 100.00(1쪽).
//! #165 156767332-broadcast-revenue-attachment.hwp: 전체 8쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 3쪽 99.99 / 99.99, 4쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.98(7쪽), fresh WASM 99.98(7쪽).
//! #77 product-recall-press-release.hwp: 전체 12쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 3쪽 98.40 / 98.39.
//!   전쪽 최저: Native 98.40(3쪽), fresh WASM 98.39(3쪽).
//! #342 traffic-safety-regulation-impact-analysis.hwp: 전체 25쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 5쪽 98.71 / 98.74, 10쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.71(5쪽), fresh WASM 98.74(5쪽).
//! #355 sports-facility-regulation-impact-analysis.hwp: 전체 20쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 100.00 / 100.00, 5쪽 100.00 / 100.00, 6쪽 99.99 / 99.99.
//!   전쪽 최저: Native 99.73(13쪽), fresh WASM 99.73(13쪽).
//! 증거: mydocs/pr/assets/issue_520_repeated_spaces/{permit,broadcast,recall,traffic,sports}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const PERMIT: &str = "samples/docs520/facility-use-permit-form.hwp";
const RECALL: &str = "samples/docs520/product-recall-press-release.hwp";
const TRAFFIC: &str = "samples/docs520/traffic-safety-regulation-impact-analysis.hwp";
const SPORTS: &str = "samples/docs520/sports-facility-regulation-impact-analysis.hwp";

/// 96 DPI 에서 HWPUNIT 을 px 로 바꾼다.
fn px(hu: i32) -> f64 {
    f64::from(hu) / 75.0
}

fn open(sample: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages, "{sample}");
    core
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

fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
        _ => None,
    })
    .concat()
}

fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, shown(node)))
    })
}

fn body(root: &RenderNode) -> &RenderNode {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node)
    })[0]
}

fn tables(root: &RenderNode) -> Vec<&RenderNode> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node)
    })
}

/// 거듭 친 공백은 공백 최소값으로 줄이지 않고, 줄 끝을 넘친 공백이 다음 줄 앞의 들여쓰기로 남는다.
#[test]
fn docs_520_overflowing_spaces_open_the_next_line() {
    let core = open(PERMIT, 2);
    let tree = page(&core, 2);
    let rows = lines(&tree.root);
    for start in [
        "가능하다.",
        "사진, 출연진",
        "이는 쌍방 간의",
        "처분을 2회",
        "이 경우, 납부한",
        "민․형사상",
        "하여 원상복구",
        "촬영으로 발생한",
        "지정한 장소에",
        "부담한다.",
    ] {
        let found: Vec<_> = rows
            .iter()
            .filter(|(_, text)| text.trim_start().starts_with(start))
            .collect();
        assert_eq!(found.len(), 1, "{start}: {found:?}");
        let text = &found[0].1;
        let indent = text.len() - text.trim_start_matches(' ').len();
        assert_eq!(indent, 4, "{text:?}");
    }
}

/// 공백을 줄여 다음 낱말까지 담을 수 있는 줄은 거듭 친 공백 뒤의 낱말도 앞줄에 둔다.
#[test]
fn docs_520_repeated_spaces_still_shrink_for_a_word_that_fits() {
    let core = open("samples/86712_regulatory_analysis.hwp", 64);
    let rows = lines(&page(&core, 25).root);
    // 줄 끝 위치는 글꼴 환경마다 다르므로 두 칸 공백과 그 뒤 낱말의 줄 소속만 본다.
    let found: Vec<_> = rows
        .iter()
        .filter(|(_, text)| text.contains("추진을 위하여") || text.contains("위하여  "))
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].1.contains("위하여  월"), "{:?}", found[0]);
}

/// 앞 쪽에 내용이 모두 놓인 한 행 표의 빈 끝 조각은 다음 쪽 첫머리에 자리를 남긴다.
#[test]
fn docs_342_empty_row_tail_keeps_its_place_on_the_next_page() {
    let core = open(TRAFFIC, 25);
    let (before, after) = (page(&core, 4), page(&core, 5));
    assert!(shown(&before.root).contains("합리적인 개정안 마련"));
    let area = body(&after.root);
    let rows = lines(area);
    // 행 8750HU 가운데 앞 조각 5545HU 를 뺀 끝 조각과 바깥 여백 141×2.
    let tail = px(8750 - 5545 + 141 * 2);
    assert!(
        (rows[0].0.y - area.bbox.y - tail).abs() < 0.5,
        "{:?}",
        rows[0]
    );
    assert!(rows[1].1.starts_with("3. 규제목표"), "{:?}", rows[1]);
}

/// 뒤 문단의 저장 줄이 끝 조각 바로 아래에서 시작하면 글자가 없는 조각도 테두리를 그린다.
#[test]
fn docs_342_blank_last_piece_of_a_table_is_drawn() {
    let core = open(TRAFFIC, 25);
    let tree = page(&core, 10);
    let area = body(&tree.root);
    let found = tables(area);
    assert_eq!(found.len(), 1);
    assert!(shown(found[0]).trim().is_empty());
    let table = found[0].bbox;
    let next = lines(area)
        .into_iter()
        .map(|(bbox, _)| bbox)
        .find(|line| line.y >= table.y + table.height)
        .expect("표 뒤 문단");
    // 뒤 문단의 저장 줄 2028HU = 바깥 여백 141×2 + 빈 줄 1300 + 칸 여백 223×2.
    assert!((next.y - area.bbox.y - px(2028)).abs() < 0.5, "{next:?}");
    assert!((table.height - px(1300 + 223 * 2)).abs() < 0.5, "{table:?}");
    // 내용은 앞뒤 쪽에 한 번씩만 있다.
    assert!(shown(&page(&core, 9).root).contains("사회적 편익을"));
    assert!(shown(&page(&core, 11).root).contains("< 규제 개요 >"));
}

/// 첫 컷이 앞 쪽에 들지 않고 저장 줄이 새 쪽의 전체 행 높이를 가리키면 표를 나누지 않는다.
#[test]
fn docs_355_single_row_table_moves_whole_to_the_next_page() {
    let core = open(SPORTS, 20);
    let (before, after) = (page(&core, 5), page(&core, 6));
    let first = shown(&before.root);
    assert!(first.contains("규제대안의 비교"));
    assert!(!first.contains("구분장점단점"), "{first}");
    let area = body(&after.root);
    let text = shown(area);
    assert_eq!(text.matches("구분장점단점").count(), 1);
    assert!(text.starts_with("구분장점단점"), "{text}");
    // 저장 11203HU = 바깥 여백 141×2 + 중첩 표 행 10921.
    let nested = tables(area)
        .into_iter()
        .find(|table| shown(table).starts_with("구분장점단점"))
        .expect("중첩 표")
        .bbox;
    let next = lines(area)
        .into_iter()
        .map(|(bbox, _)| bbox)
        .find(|line| line.y >= nested.y + nested.height)
        .expect("표 뒤 문단");
    assert!((next.y - area.bbox.y - px(11203)).abs() < 0.5, "{next:?}");
}

/// 저장된 그림 영역 상자와 점별 값 레이블 자리를 지키고, 값축 눈금은 자료 위까지 이어진다.
#[test]
fn docs_77_line_chart_keeps_its_saved_plot_box_and_labels() {
    let core = open(RECALL, 12);
    let svg = core.render_page_svg_native(2).expect("3쪽");
    let xml = roxmltree::Document::parse(&svg).expect("SVG");
    let class = |name: &'static str| {
        xml.descendants()
            .filter(move |node| node.attribute("class") == Some(name))
    };
    let chart = class("hwp-ooxml-chart").next().expect("차트");
    let number = |node: roxmltree::Node<'_, '_>, name: &str| -> f64 {
        node.attribute(name)
            .and_then(|value| value.parse().ok())
            .unwrap_or_else(|| panic!("{name}"))
    };
    let mut boxes = chart.descendants().filter(|node| node.has_tag_name("rect"));
    let (frame, plot) = (
        boxes.next().expect("차트 상자"),
        boxes.next().expect("그림 영역"),
    );
    assert!(number(plot, "x") > number(frame, "x"));
    let right = |node| number(node, "x") + number(node, "width");
    let bottom = |node| number(node, "y") + number(node, "height");
    assert!(right(plot) < right(frame) && bottom(plot) < bottom(frame));

    let path = chart
        .descendants()
        .find(|node| node.has_tag_name("path") && node.attribute("fill") == Some("none"))
        .and_then(|node| node.attribute("d"))
        .expect("꺾은선");
    let points: Vec<(f64, f64)> = path
        .split(['M', 'L', ' '])
        .filter_map(|pair| pair.split_once(','))
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .collect();
    let labels: Vec<_> = class("hwp-chart-data-label").collect();
    let values: Vec<_> = labels.iter().filter_map(|node| node.text()).collect();
    assert_eq!(values, ["2,220", "2,523", "2,213", "3,470", "3,586"]);
    assert_eq!(points.len(), labels.len());
    for (index, (label, point)) in labels.iter().zip(&points).enumerate() {
        // 모든 값은 점 위에 있다. 둘째·넷째·다섯째는 점 가운데, 나머지는 저장된 만큼 옮긴 자리다.
        assert!(number(*label, "y") < point.1, "{index}");
        let centred = label.attribute("text-anchor") == Some("middle")
            && (number(*label, "x") - point.0).abs() < 0.01;
        assert_eq!(centred, matches!(index, 1 | 3 | 4), "{index}");
    }
    // 값 순서와 점 높이의 순서가 같고, 가장 큰 값도 그림 영역 안에 있다.
    assert!(points[4].1 < points[3].1 && points[3].1 < points[1].1);
    assert!(points[4].1 > number(plot, "y"));
}

/// 잘림 사각형 안에 기울인 글자 둘을 쓴 WMF. 창은 9000×3000, 글자 원점은 x=1000 과 8000 이다.
fn clipped_text_wmf() -> Vec<u8> {
    fn record(out: &mut Vec<u8>, function: u16, words: &[i16]) {
        out.extend((words.len() as u32 + 3).to_le_bytes());
        out.extend(function.to_le_bytes());
        words.iter().for_each(|word| out.extend(word.to_le_bytes()));
    }
    let mut body = Vec::new();
    record(&mut body, 0x020B, &[0, 0]); // SetWindowOrg
    record(&mut body, 0x020C, &[3000, 9000]); // SetWindowExt
    record(&mut body, 0x0324, &[3, 0, 0, 9000, 0, 0, 3000]); // Polygon
    let mut font = [0i16; 25];
    font[0] = -400;
    font[4] = 400;
    font[5] = 1; // 기울임
    let name = b"RHWP Clip";
    for (index, pair) in name.chunks(2).enumerate() {
        font[9 + index] = i16::from_le_bytes([pair[0], pair.get(1).copied().unwrap_or(0)]);
    }
    record(&mut body, 0x02FB, &font); // CreateFontIndirect
    record(&mut body, 0x012D, &[0]); // SelectObject
    record(&mut body, 0x012E, &[24]); // SetTextAlign: 밑선
    record(&mut body, 0x0416, &[3000, 9000, 0, 0]); // IntersectClipRect
    for x in [1000, 8000] {
        // ExtTextOut
        record(&mut body, 0x0A32, &[1500, x, 1, 0, i16::from(b'H')]);
    }
    record(&mut body, 0, &[]);
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A];
    let placeable: [i16; 7] = [0, 0, 0, 9000, 3000, 1440, 0];
    placeable
        .iter()
        .for_each(|word| out.extend(word.to_le_bytes()));
    out.extend([0, 0]);
    let checksum = out.chunks(2).fold(0u16, |sum, pair| {
        sum ^ u16::from_le_bytes([pair[0], pair[1]])
    });
    out.extend(checksum.to_le_bytes());
    let words = (body.len() / 2 + 9) as u32;
    for word in [1u16, 9, 0x0300] {
        out.extend(word.to_le_bytes());
    }
    out.extend(words.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(28u32.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(body);
    out
}

/// 원본 WMF 를 SVG 로 옮긴 그림을 (상자, 자료) 로 모은다.
fn converted_images<'a>(node: &'a LayerNode, out: &mut Vec<(BoundingBox, &'a str)>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => children
            .iter()
            .for_each(|child| converted_images(child, out)),
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            converted_images(child, out)
        }
        LayerNodeKind::Leaf { ops } => out.extend(ops.iter().filter_map(|op| match op {
            PaintOp::Image {
                bbox,
                resolved: Some(payload),
                ..
            } => Some((*bbox, std::str::from_utf8(&payload.data).ok()?)),
            _ => None,
        })),
    }
}

/// 그림 창으로 잘린 WMF 글자는 줄인 배율과 상관없이 창 안의 원래 비율 자리에 놓이고, 기울임
/// 얼굴이 없는 글꼴은 1/3 만큼 기울인다.
#[test]
fn docs_165_clipped_metafile_text_keeps_its_origin_and_slant() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("mydocs/pr/assets/issue7445/metafile-primitives-8047/controls.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).expect("표본")).expect("open");
    let mut document = core.document().clone();
    // 같은 자료를 여러 그림이 쓰면 앞선 다각형 상태가 갈려 옮기지 않으므로 첫 그림만 바꾼다.
    let content = &mut document.bin_data_content[0];
    content.data = clipped_text_wmf().into();
    content.extension = "wmf".into();
    core.set_document(document);
    core.register_metafile_font_native(
        "RHWP Clip",
        include_bytes!("../fixtures/fonts/RHWPEquationLatinOnly.ttf"),
        0,
    )
    .expect("글꼴 등록");
    let tree = core
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .expect("1쪽");
    let mut images = Vec::new();
    converted_images(&tree.root, &mut images);
    images.retain(|(_, svg)| svg.contains("data-rhwp-print-wmf-text"));
    assert_eq!(images.len(), 1);
    for (bbox, svg) in images {
        let xml = roxmltree::Document::parse(svg).expect("SVG");
        let texts: Vec<_> = xml
            .descendants()
            .filter(|node| node.has_attribute("data-rhwp-print-wmf-text"))
            .collect();
        assert_eq!(texts.len(), 2, "{svg}");
        for (text, origin) in texts.iter().zip([1000.0, 8000.0]) {
            let matrix: Vec<f64> = text
                .attribute("data-rhwp-print-wmf-text")
                .unwrap()
                .split(' ')
                .map(|value| value.parse().unwrap())
                .collect();
            // PDF pt 행렬 [배율 x, 배율 y, 원점 x, 원점 y] 로 옮긴 글자 원점을 96 DPI 로 바꾼다.
            let x = (matrix[3] + origin * matrix[1]) * 96.0 / 72.0;
            let expected = bbox.x + bbox.width * origin / 9000.0;
            assert!((x - expected).abs() < 0.3, "{x} {expected} {matrix:?}");
            assert!(text
                .descendants()
                .filter_map(|node| node.attribute("transform"))
                .any(|value| value.starts_with("matrix(1 0 -0.333 1 ")));
        }
    }
}

/// 단색 브러시가 든 차트도 인쇄 장치 좌표로 옮겨 그린다. 장치 격자에서 한 점이 된 선은 펜 표식을
/// 받지 않고, 표식을 받은 나머지 펜은 모두 피복률로 나눌 길이나 넓이가 있다.
#[test]
fn docs_165_patterned_charts_keep_device_pens() {
    let mut core = open(
        "samples/issue6879/156767332-broadcast-revenue-attachment.hwp",
        8,
    );
    for name in ["Calibri", "맑은 고딕"] {
        core.register_metafile_font_native(
            name,
            include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf"),
            0,
        )
        .expect("글꼴 등록");
    }
    let tree = core
        .build_page_layer_tree_with_profile(2, RenderProfile::Print)
        .expect("3쪽");
    let mut images = Vec::new();
    converted_images(&tree.root, &mut images);
    images.retain(|(_, svg)| svg.contains("data-rhwp-wmf-pattern-bpp"));
    assert!(!images.is_empty(), "단색 브러시가 든 차트가 없다");
    let mut boxes = 0;
    for (_, svg) in images {
        assert!(
            svg.contains("data-rhwp-print-wmf-pen"),
            "단색 브러시가 든 차트가 장치 좌표로 옮겨지지 않았다"
        );
        let xml = roxmltree::Document::parse(svg).expect("SVG");
        for marker in xml
            .descendants()
            .filter_map(|node| node.attribute("data-rhwp-print-wmf-pen"))
        {
            let value: Vec<f64> = marker.split(' ').map(|v| v.parse().unwrap()).collect();
            let (wide, tall) = (value[0] < value[2], value[1] < value[3]);
            if value[5] == 1.0 {
                boxes += 1;
                assert!(wide && tall, "넓이가 없는 상자 {marker}");
            } else {
                assert!(wide != tall, "길이가 없는 선 {marker}");
            }
        }
    }
    assert!(boxes > 0, "차트 테두리 상자가 없다");
}
