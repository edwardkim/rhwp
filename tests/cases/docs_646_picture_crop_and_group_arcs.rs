//! 관계형. 문서 #646·#761의 오른쪽·아래쪽을 함께 자른 그림, 로고 칸의 위아래 그림, 글꼴에 없는 점과 영문 슬롯 구두점의 전진폭, 휴먼엑스포의 숫자 폭과 차례 점선의 점 모양, 묶음 안 회전한 호의 방향을 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-30T11:52:12+09:00 (새 파일).
//! 측정 2026-12-30, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #646 listed-reits-press-release.hwp: 전체 29쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.99 / 99.99, 4쪽 99.88 / 99.95, 9쪽 100.00 / 100.00, 17쪽 99.95 / 99.96.
//!   전쪽 최저: Native 98.26(6쪽), fresh WASM 98.26(6쪽).
//! #761 aluminium-research-brief.hwp: 전체 13쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 98.58 / 98.55, 8쪽 100.00 / 100.00, 9쪽 99.75 / 99.75, 10쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.58(1쪽), fresh WASM 98.55(1쪽).
//! 증거: mydocs/pr/assets/{issue_646_picture_crop,issue_761_leader_dot}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::RenderProfile;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const REITS: &str = "samples/docs646/listed-reits-press-release.hwp";
const ALUMINIUM: &str = "samples/docs646/aluminium-research-brief.hwp";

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
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

fn line_with<'a>(root: &'a RenderNode, text: &str) -> &'a RenderNode {
    let found = pick(root, |node| {
        (matches!(node.node_type, RenderNodeType::TextLine(_)) && shown(node).contains(text))
            .then_some(node)
    });
    assert_eq!(found.len(), 1, "{text}");
    found[0]
}

/// 저장 자르기 창은 픽셀당 75HU 축에서 그림의 왼쪽 위만 고른다. 파일 해상도의 축이면 그림 밖이다.
#[test]
fn docs_646_corner_crop_keeps_the_pixel_unit() {
    let core = open(REITS, 29);
    let tree = page(&core, 4);
    let images = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::Image(image) if image.crop.is_some() => Some(image),
        _ => None,
    });
    assert_eq!(images.len(), 1);
    let image = images[0];
    assert_eq!(image.crop, Some((0, 0, 100_035, 62_019)));
    // 1600×1101px JPEG.
    assert_eq!(image.original_size_hu, Some((1600 * 75, 1101 * 75)));
}

/// HY견명조에 없는 `․`(U+2024)은 함초롬바탕의 178/1024em 만 전진한다.
#[test]
fn docs_761_leader_dot_takes_the_supplier_advance() {
    let core = open(ALUMINIUM, 13);
    let tree = page(&core, 4);
    let title = line_with(&tree.root, "알루미늄 가공산업 경쟁력 조사");
    let runs: Vec<(BoundingBox, &str)> = pick(title, |node| match &node.node_type {
        RenderNodeType::TextRun(run) => Some((node.bbox, run.text.as_str())),
        _ => None,
    });
    let dot = runs
        .iter()
        .position(|(_, text)| *text == "\u{2024}")
        .expect("점 글자");
    // 30pt, 자간 −13%.
    let expected = 40.0 * (178.0 / 1024.0) * 0.87;
    assert!(
        (runs[dot].0.width - expected).abs() < 0.1,
        "{:?} {expected}",
        runs[dot]
    );
    assert!(runs[dot + 1].1.starts_with("연구"), "{runs:?}");
}

/// 부처 로고 칸의 자리차지 로고는 칸 위에 놓이고 다음 문단의 그림과 겹치지 않는다.
#[test]
fn docs_646_opening_logo_stays_above_the_next_picture() {
    let core = open(REITS, 29);
    let tree = page(&core, 1);
    let mut images = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    });
    images.sort_by(|a, b| a.y.total_cmp(&b.y));
    let logo = images
        .iter()
        .position(|image| (image.height - 5669.0 / 75.0).abs() < 1.0)
        .expect("로고");
    let next = images[logo + 1..]
        .iter()
        .find(|image| {
            image.x < images[logo].x + images[logo].width && images[logo].x < image.x + image.width
        })
        .expect("로고 아래 그림");
    assert!(
        images[logo].y + images[logo].height <= next.y + 0.5,
        "{:?} {next:?}",
        images[logo]
    );
}

/// 한글 슬롯이 휴먼명조, 영문 슬롯이 굴림이면 빗금은 굴림의 427/1024em 을 전진한다.
#[test]
fn docs_761_ascii_punctuation_takes_the_latin_slot() {
    let core = open(ALUMINIUM, 13);
    let tree = page(&core, 8);
    let line = line_with(&tree.root, "국내 생산/소비 추이 및 전망");
    let runs: Vec<(BoundingBox, &str)> = pick(line, |node| match &node.node_type {
        RenderNodeType::TextRun(run) => Some((node.bbox, run.text.as_str())),
        _ => None,
    });
    let slash = runs
        .iter()
        .position(|(_, text)| *text == "/")
        .expect("빗금이 영문 슬롯의 글자다");
    let expected = 1400.0 / 75.0 * 427.0 / 1024.0;
    assert!(
        (runs[slash + 1].0.x - runs[slash].0.x - expected).abs() < 0.1,
        "{runs:?} {expected}"
    );
}

/// 묶음 안에서 회전·대칭한 호 세 개는 저장 행렬이 정한 쪽으로 휘고 양 끝 화살촉을 가진다.
#[test]
fn docs_761_rotated_group_arcs_keep_their_quadrant_and_arrows() {
    use rhwp::renderer::{ArrowStyle, PathCommand};
    let core = open(ALUMINIUM, 13);
    let tree = page(&core, 9);
    let mut arcs = pick(&tree.root, |node| {
        let RenderNodeType::Path(path) = &node.node_type else {
            return None;
        };
        let [PathCommand::MoveTo(x0, y0), PathCommand::CurveTo(ax, ay, bx, by, x1, y1)] =
            path.commands.as_slice()
        else {
            return None;
        };
        let arrows = path.line_style.as_ref().is_some_and(|line| {
            line.start_arrow != ArrowStyle::None && line.end_arrow != ArrowStyle::None
        });
        // 휘어 나간 방향: 제어점 가운데에서 현 가운데를 뺀 부호.
        let bulge = (
            (ax + bx - x0 - x1).signum() as i32,
            (ay + by - y0 - y1).signum() as i32,
        );
        Some((node.bbox, arrows, bulge))
    });
    arcs.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    // 인쇄본: 공공기관↔KONMA 는 왼쪽 아래, KONMA↔산업체 는 왼쪽 위, KONMA↔유관기관 은 왼쪽 아래.
    assert_eq!(arcs.len(), 3, "{arcs:?}");
    arcs[1..].sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    let seen: Vec<_> = arcs
        .iter()
        .map(|(_, arrows, bulge)| (*arrows, *bulge))
        .collect();
    assert_eq!(
        seen,
        [(true, (-1, 1)), (true, (-1, -1)), (true, (-1, 1))],
        "{arcs:?}"
    );
}

/// 휴먼엑스포의 차례 점선은 그 글꼴의 네모난 가운뎃점(80/512em, 원점에서 217/512em)이다.
#[test]
fn docs_646_human_expo_leader_uses_its_square_dot() {
    let core = open(REITS, 29);
    let svg = core
        .render_page_svg_layer_with_profile_native(8, RenderProfile::Print)
        .expect("SVG");
    let value = |tag: &str, key: &str| -> f64 {
        let at = tag.find(&format!(" {key}=\"")).expect("속성") + key.len() + 3;
        tag[at..].split('"').next().unwrap().parse().unwrap()
    };
    let dots: Vec<(f64, f64)> = svg
        .split("<rect")
        .skip(1)
        .map(|rest| &rest[..rest.find('>').unwrap()])
        .filter(|tag| {
            let (width, height) = (value(tag, "width"), value(tag, "height"));
            width == height && (width - 24.0 * 80.0 / 512.0).abs() < 0.05
        })
        .map(|tag| (value(tag, "x"), value(tag, "y")))
        .collect();
    let first = dots[0];
    let row: Vec<f64> = dots
        .iter()
        .filter(|dot| dot.1 == first.1)
        .map(|dot| dot.0)
        .collect();
    assert!(row.len() > 30, "{row:?}");
    let steps: Vec<f64> = row.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(
        steps.iter().all(|step| (6.0..6.3).contains(step)),
        "점은 1/4em 셀에 놓인다: {steps:?}"
    );
    assert!(!svg.contains("<circle"), "둥근 점이 남았다");
}

/// 휴먼엑스포의 숫자와 마침표는 글꼴 프로그램의 폭(188·104/512em)으로 전진한다.
#[test]
fn docs_646_human_expo_digits_use_the_program_advances() {
    let core = open(REITS, 29);
    let tree = page(&core, 9);
    let line = line_with(&tree.root, "공모");
    let runs = pick(line, |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.text.trim_start().starts_with("1.") => Some(run),
        _ => None,
    });
    let positions = EmbeddedTextMeasurer.compute_char_positions(&runs[0].text, &runs[0].style);
    let digit = runs[0].text.chars().take_while(|ch| *ch == ' ').count();
    for (index, width) in [(digit, 188.0), (digit + 1, 104.0)] {
        let advance = positions[index + 1] - positions[index];
        let want = runs[0].style.font_size * width / 512.0;
        assert!((advance - want).abs() < 0.05, "{index}: {advance} {want}");
    }
    // 가운뎃점은 글꼴에 1em 으로 들어 있다. 좁은 문장부호로 어림하지 않는다.
    let dotted = EmbeddedTextMeasurer.compute_char_positions("공정·갈등", &runs[0].style);
    let (dot, syllable) = (dotted[3] - dotted[2], dotted[1] - dotted[0]);
    assert!((dot - syllable).abs() < 0.05, "{dot} {syllable}");
}
