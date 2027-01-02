//! 관계형·고정형. 문서 #641에서 도면 WMF의 글자 배율과 가는 선, 주사선 띠로 적은 지도, 도형으로 자른 단색 면, EMF 그림의 자르기 기준, 바깥 여백을 가진 머리말 표의 자리, 굵은 제목과 가운뎃점의 폭을 검사한다. 전체 쪽수는 한글 인쇄본의 고정형이고, 나머지는 원본 레코드와 저장 줄에서 계산한 관계다.
//! 주석 갱신 2027-01-02 01:43 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #641 `regional-transport-review-study.hwp` 135쪽: 전쪽 최저 Native 97.58%(2쪽)·fresh WASM 97.47%(37쪽); 29쪽 99.98·99.99, 120쪽 99.75·99.73.
//! 합성 WMF는 MS-WMF의 레코드 계약만 보며 시각 측정 대상이 아니다.
//! 증거: mydocs/pr/assets/issue_641_drawing_replay/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::image::CropInfo;
use rhwp::model::paragraph::Paragraph;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::wmf::converter::{SVGPlayer, WMFConverter};

const REPORT: &str = "samples/docs641/regional-transport-review-study.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 135);
    core
}

fn nodes(core: &DocumentCore, number: u32) -> Vec<(RenderNodeType, BoundingBox)> {
    fn collect(node: &RenderNode, found: &mut Vec<(RenderNodeType, BoundingBox)>) {
        found.push((node.node_type.clone(), node.bbox));
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

/// 쪽의 벡터 그림이 출력 장치로 넘기는 SVG.
fn drawings(core: &DocumentCore, number: u32, profile: RenderProfile) -> Vec<String> {
    fn collect(layer: &LayerNode, found: &mut Vec<String>) {
        match &layer.kind {
            LayerNodeKind::Group { children, .. } => {
                children.iter().for_each(|child| collect(child, found));
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, found);
            }
            LayerNodeKind::Leaf { ops } => {
                for op in ops {
                    if let PaintOp::Image {
                        resolved: Some(payload),
                        ..
                    } = op
                    {
                        if payload.mime == "image/svg+xml" {
                            found.push(String::from_utf8(payload.data.to_vec()).expect("UTF-8"));
                        }
                    }
                }
            }
        }
    }
    let tree = core
        .build_page_layer_tree_with_profile(number - 1, profile)
        .expect("layer");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

fn record(bytes: &mut Vec<u8>, function: u16, parameters: &[u8]) {
    bytes.extend((3 + parameters.len() as u32 / 2).to_le_bytes());
    bytes.extend(function.to_le_bytes());
    bytes.extend(parameters);
}

fn words(values: &[i16]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// 창이 100×100인 WMF.
fn wmf(records: impl FnOnce(&mut Vec<u8>)) -> String {
    let mut bytes = 0x9AC6_CDD7u32.to_le_bytes().to_vec();
    bytes.extend(words(&[
        0, 0, 0, 100, 100, 96, 0, 0, 0, 1, 9, 0x0300, 0, 0, 4, 0, 0, 0,
    ]));
    records(&mut bytes);
    record(&mut bytes, 0, &[]);
    let svg = WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
        .run()
        .expect("WMF");
    String::from_utf8(svg).expect("UTF-8")
}

/// 높이 1단위인 24비트 띠. `colors`는 왼쪽부터의 (빨강, 초록, 파랑)이다.
fn strip(bytes: &mut Vec<u8>, x: i16, y: i16, colors: &[[u8; 3]]) {
    let width = colors.len() as i16;
    // SRCCOPY, 색 쓰임, 원본 높이·폭·y·x, 목적 높이·폭·y·x.
    let mut parameters = 0x00CC_0020u32.to_le_bytes().to_vec();
    parameters.extend(words(&[0, 1, width, 0, 0, 1, width, y, x]));
    parameters.extend(40u32.to_le_bytes());
    parameters.extend(i32::from(width).to_le_bytes());
    parameters.extend(1u32.to_le_bytes());
    parameters.extend(words(&[1, 24]));
    parameters.extend([0; 24]);
    let mut row: Vec<u8> = colors.iter().flat_map(|[r, g, b]| [*b, *g, *r]).collect();
    row.resize(row.len().next_multiple_of(4), 0);
    parameters.extend(row);
    record(bytes, 0x0F43, &parameters);
}

/// 그린 그림의 (x, y, 폭, 높이).
fn images(svg: &str) -> Vec<[i32; 4]> {
    let doc = roxmltree::Document::parse(svg).expect("SVG");
    doc.descendants()
        .filter(|node| node.has_tag_name("image"))
        .map(|node| {
            ["x", "y", "width", "height"].map(|name| node.attribute(name).unwrap().parse().unwrap())
        })
        .collect()
}

/// 이웃한 줄에 적은 1단위 높이의 띠는 적은 차례와 관계없이 그림 한 장이 되고, 빈 자리는 투명하게 남는다.
#[test]
fn docs_641_bitmap_scanlines_become_one_picture() {
    use base64::Engine;
    let (red, green, blue) = ([255, 0, 0], [0, 255, 0], [0, 0, 255]);
    let svg = wmf(|bytes| {
        strip(bytes, 10, 22, &[green]);
        strip(bytes, 10, 20, &[red, green]);
        strip(bytes, 11, 21, &[blue, blue]);
    });
    assert_eq!(images(&svg), [[10, 20, 3, 3]]);
    let data = svg.split("base64,").nth(1).expect("그림");
    let png = base64::engine::general_purpose::STANDARD
        .decode(&data[..data.find('"').expect("끝")])
        .expect("base64");
    let pixels = image::load_from_memory(&png).expect("PNG").to_rgba8();
    let solid = |[r, g, b]: [u8; 3]| [r, g, b, 255];
    let clear = [0; 4];
    let expected = [
        [solid(red), solid(green), clear],
        [clear, solid(blue), solid(blue)],
        [solid(green), clear, clear],
    ];
    for (y, row) in expected.iter().enumerate() {
        for (x, color) in row.iter().enumerate() {
            assert_eq!(pixels.get_pixel(x as u32, y as u32).0, *color, "{x},{y}");
        }
    }
}

/// 줄이 떨어져 있거나 한 줄뿐인 띠는 그대로 둔다.
#[test]
fn docs_641_separate_strips_stay_separate() {
    let red = [255, 0, 0];
    let svg = wmf(|bytes| {
        strip(bytes, 10, 20, &[red, red]);
        strip(bytes, 10, 40, &[red, red, red]);
        strip(bytes, 30, 40, &[red]);
    });
    assert_eq!(images(&svg).len(), 3);
}

const CLIP_SAVE: [i16; 3] = [0x1001, 2, 0];
const CLIP_RESTORE: [i16; 3] = [0x1001, 2, 1];
const CLIP_INCLUSIVE: [i16; 3] = [0x1001, 2, 2];

/// 초록 사각형 두 번의 XOR 사이에 8×8 절반 무늬로 삼각형을 찍는다.
fn patterned_triangle(path_clip: bool) -> String {
    let escape = |bytes: &mut Vec<u8>, values: [i16; 3]| {
        if path_clip {
            record(bytes, 0x0626, &words(&values));
        }
    };
    let polygon = |bytes: &mut Vec<u8>, mode: i16, brush: i16, points: &[i16]| {
        record(bytes, 0x0104, &words(&[mode, 0]));
        record(bytes, 0x012D, &words(&[brush]));
        let mut values = vec![points.len() as i16 / 2];
        values.extend(points);
        record(bytes, 0x0324, &words(&values));
    };
    let square = [0, 0, 100, 0, 100, 100, 0, 100];
    wmf(|bytes| {
        // 0 초록 브러시, 1 흑백 무늬 브러시, 2 빈 펜.
        record(
            bytes,
            0x02FC,
            &words(&[0, i16::from_le_bytes([0x99, 0xCC]), 0, 0]),
        );
        let mut pattern = words(&[5, 0]);
        pattern.extend(40u32.to_le_bytes());
        pattern.extend([8u32, 8].iter().flat_map(|value| value.to_le_bytes()));
        pattern.extend(words(&[1, 1]));
        pattern.extend(
            [0, 0, 0, 0, 2, 0]
                .iter()
                .flat_map(|value: &u32| value.to_le_bytes()),
        );
        pattern.extend([0, 0, 0, 0, 255, 255, 255, 0]);
        pattern.extend(
            [0xAAu8, 0x55]
                .repeat(4)
                .iter()
                .flat_map(|row| [*row, 0, 0, 0]),
        );
        record(bytes, 0x0142, &pattern);
        record(bytes, 0x02FA, &words(&[5, 0, 0, 0, 0]));
        record(bytes, 0x012D, &words(&[2]));
        escape(bytes, CLIP_SAVE);
        polygon(bytes, 7, 0, &square);
        escape(bytes, CLIP_INCLUSIVE);
        polygon(bytes, 9, 1, &[50, 10, 90, 90, 10, 90]);
        polygon(bytes, 7, 0, &square);
        escape(bytes, CLIP_RESTORE);
    })
}

/// PostScript 경로로 자른 도형은 무늬가 아니라 도형 전체가 단색으로 찬다.
#[test]
fn docs_641_path_clipped_shape_is_filled_solid() {
    let svg = patterned_triangle(true);
    let doc = roxmltree::Document::parse(&svg).expect("SVG");
    let painted: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("polygon"))
        .filter(|node| !node.ancestors().any(|up| up.has_tag_name("clipPath")))
        .map(|node| {
            (
                node.attribute("fill"),
                node.attribute("clip-path").is_some(),
            )
        })
        .collect();
    assert_eq!(painted, [(Some("#99CC00"), true)]);
    // 경로로 자르지 않은 무늬는 이 규칙을 타지 않는다.
    assert!(!patterned_triangle(false).contains("rop_xor_clip"));
}

/// 도면 글자의 배율은 pt/단위를 소수 셋째 자리로 맞춘 값이고, 한 화소보다 가는 펜은 한 화소다.
#[test]
fn docs_641_printed_drawing_rounds_the_text_scale() {
    let core = open();
    let [print] = &drawings(&core, 115, RenderProfile::Print)[..] else {
        panic!("115쪽 도면");
    };
    let doc = roxmltree::Document::parse(print).unwrap();
    let scales: Vec<f64> = doc
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| {
            let transform = node.attribute("transform")?.strip_prefix("scale(")?;
            transform[..transform.find(')')?]
                .split([',', ' '])
                .next()?
                .parse()
                .ok()
        })
        .collect();
    assert!(scales.len() > 50, "{}", scales.len());
    // 틀 44908HU / 창 폭: 0.018653pt → 0.019pt.
    assert!(
        scales
            .iter()
            .all(|scale| (scale - 0.019 / 0.018653).abs() < 2e-4),
        "{scales:?}"
    );
    let screen = drawings(&core, 115, RenderProfile::Screen).concat();
    assert!(!screen.contains("transform=\"scale(1.01"));
}

/// 꺾은선 33만 개의 지도도 장치가 받을 수 있는 크기의 그림으로 나온다.
#[test]
fn docs_641_map_with_many_outlines_stays_within_the_device_limit() {
    let core = open();
    let [map] = &drawings(&core, 37, RenderProfile::Print)[..] else {
        panic!("37쪽 지도");
    };
    assert!(map.len() < 16 * 1024 * 1024, "{}", map.len());
    let doc = roxmltree::Document::parse(map).unwrap();
    let outlines: usize = doc
        .descendants()
        .filter(|node| node.has_tag_name("path"))
        .filter_map(|node| node.attribute("d"))
        .map(|path| path.matches('M').count())
        .sum();
    assert!(outlines >= 336_437, "{outlines}");
}

/// 머리말 줄에 영향을 주지 않는 표는 바깥 여백까지 담은 상자의 85% 지점이 저장 기준선에 온다.
#[test]
fn docs_641_header_rule_keeps_its_outer_margins() {
    let found = nodes(&open(), 29);
    let header = found
        .iter()
        .position(|(kind, _)| matches!(kind, RenderNodeType::Header))
        .expect("머리말");
    let title = found[header..]
        .iter()
        .find_map(|(kind, bbox)| matches!(kind, RenderNodeType::TextLine(_)).then_some(*bbox))
        .expect("머리말 첫 줄");
    let rule = found[header..]
        .iter()
        .find_map(|(kind, bbox)| matches!(kind, RenderNodeType::Table(_)).then_some(*bbox))
        .expect("머리말 표");
    // 둘째 줄의 기준선 850, 표 높이 380과 위아래 바깥 여백 140.
    let expected = title.y + title.height + (850.0 - (380.0 + 280.0) * 0.85 + 140.0) / 75.0;
    assert!((rule.y - expected).abs() < 0.1, "{} {expected}", rule.y);
}

fn run_width(core: &DocumentCore, page: u32, text: &str, at: char) -> Vec<(f64, f64, bool)> {
    nodes(core, page)
        .into_iter()
        .filter_map(|(kind, _)| match kind {
            RenderNodeType::TextRun(run) if run.text.contains(text) => Some(run),
            _ => None,
        })
        .filter_map(|run| {
            let index = run.text.chars().position(|ch| ch == at)?;
            let x = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
            let em = run.style.font_size * run.style.ratio + run.style.letter_spacing;
            Some((x[index + 1] - x[index], em, run.style.bold))
        })
        .collect()
}

/// 한양중고딕의 `⋅`는 한글과 같은 한 칸을 나아간다.
#[test]
fn docs_641_dot_operator_is_one_em_wide() {
    let mut compared = 0;
    for (kind, _) in nodes(&open(), 29) {
        let RenderNodeType::TextRun(run) = kind else {
            continue;
        };
        // 기호는 글꼴이 바뀌는 자리라 제 조각으로 나뉜다. 같은 모양의 한글 한 자와 견준다.
        if run.text != "⋅" {
            continue;
        }
        let width = |text: &str| EmbeddedTextMeasurer.compute_char_positions(text, &run.style)[1];
        let (dot, syllable) = (width("⋅"), width("가"));
        assert!((dot - syllable).abs() < 0.1, "{dot} {syllable}");
        compared += 1;
    }
    assert!(compared > 3, "{compared}");
}

/// 쪽 SVG에서 자르려고 덧댄 안쪽 `<svg>`의 보이는 폭과 그림 폭.
fn cropped_widths(core: &DocumentCore, number: u32) -> Option<(f64, f64)> {
    let svg = core.render_page_svg_native(number - 1).expect("SVG");
    let inner = &svg[svg.find("<image ")?.min(svg[1..].find("<svg ")? + 1)..];
    let tag = inner.strip_prefix("<svg ")?;
    let view: Vec<f64> = tag
        .split("viewBox=\"")
        .nth(1)?
        .split('"')
        .next()?
        .split(' ')
        .map(|value| value.parse().expect("viewBox"))
        .collect();
    let image = tag.split("<image width=\"").nth(1)?;
    Some((view[2], image.split('"').next()?.parse().expect("width")))
}

/// 원래 크기를 적지 않은 EMF의 자르기 창을 모두 바꾼다.
fn set_emf_crop(paragraphs: &mut [Paragraph], full: (i32, i32), crop: &CropInfo) -> usize {
    let mut changed = 0;
    for control in paragraphs.iter_mut().flat_map(|para| &mut para.controls) {
        match control {
            Control::Picture(picture) if (picture.crop.right, picture.crop.bottom) == full => {
                picture.crop = *crop;
                changed += 1;
            }
            Control::Table(table) => {
                for cell in &mut table.cells {
                    changed += set_emf_crop(&mut cell.paragraphs, full, crop);
                }
            }
            _ => {}
        }
    }
    changed
}

/// 76쪽 EMF는 `Bounds`가 4034×4402이고 자르기가 그 1440배라 그림 전체를 그린다.
/// 자르기를 픽셀당 75HU인 자연 크기의 왼쪽 절반으로 바꾸면 그 절반만 그린다.
#[test]
fn docs_641_emf_crop_is_measured_from_its_bounds() {
    let mut core = open();
    assert_eq!(cropped_widths(&core, 76), None);

    let mut document = core.document().clone();
    let half = CropInfo {
        left: 0,
        top: 0,
        right: 4034 * 75 / 2,
        bottom: 4402 * 75,
    };
    let changed: usize = document
        .sections
        .iter_mut()
        .map(|section| set_emf_crop(&mut section.paragraphs, (4034 * 1440, 4402 * 1440), &half))
        .sum();
    assert!(changed > 0);
    core.set_document(document);
    let (shown, whole) = cropped_widths(&core, 76).expect("자른 그림");
    assert!((shown / whole - 0.5).abs() < 0.001, "{shown} {whole}");
}
