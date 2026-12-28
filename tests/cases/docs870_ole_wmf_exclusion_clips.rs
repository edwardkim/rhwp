//! 관계형·고정형 렌더링 회귀. 제외 클립이 길게 이어지는 OLE 미리보기 WMF가 끝까지 변환되는지, 변환에 쓰는 부품
//! (8×8 무늬 브러시)이 그림 전체를 대신하지 않는지 검사한다.
//! 순서도 그림자(XOR, 마스크, XOR)는 인쇄본처럼 사각형은 단색, 그 밖의 도형은 무늬인지도 검사한다.
//! 앞 쪽 표의 캡션 뒤 제목 간격, 기준선 정렬 글자의 창 크기, 새 쪽 맨 위에서 시작하는 자리차지 표의 쪽 소속도 함께 본다.
//! 주석 갱신 2026-12-27 13:42 KST. 순서도의 글자는 한글 2020 인쇄본에서, 46쪽 기준선은 같은 인쇄본의 좌표에서 옮겼다. 나머지는 WMF 레코드의 상태 계약이다.
//! 측정 2026-12-27, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020
//! Print PDF `pdf/docs870/safety_diagnosis_ch2-2020.pdf`와 전쪽 대조(Native / fresh WASM):
//! - 19쪽 100.00% / 100.00%, 42쪽 98.44% / 100.00%, 43쪽 99.86% / 100.00%, 44쪽 100.00% / 100.00%, 46쪽 100.00% / 100.00%
//! - 전체 53쪽(PDF 53쪽), 전쪽 최저 98.44% / 99.54%
//!
//! 같은 방법, `pdf/docs870/policy_review_agenda-2020.pdf`(한글 2020 Print)와 전쪽 대조(Native / fresh WASM):
//! - 7쪽 99.90% / 99.99%, 8쪽 99.60% / 99.65%
//! - 전체 24쪽(PDF 24쪽), 전쪽 최저 98.70% / 98.94%
//!
//! 증거는 `mydocs/pr/assets/docs870/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use base64::Engine as _;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wmf::converter::{SVGPlayer, WMFConverter};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/docs870/safety_diagnosis_ch2.hwp";

/// 쪽에 있는 OLE 미리보기의 data URI(형식, 내용).
fn previews(core: &DocumentCore, page: u32) -> Vec<(String, Vec<u8>)> {
    fn walk(node: &RenderNode, out: &mut Vec<(String, Vec<u8>)>) {
        if let RenderNodeType::RawSvg(raw) = &node.node_type {
            let uri = raw.svg.split("href=\"data:").nth(1).expect("미리보기 그림");
            let (kind, rest) = uri.split_once(";base64,").expect("base64 그림");
            let data = rest.split('"').next().unwrap();
            let data = base64::engine::general_purpose::STANDARD.decode(data);
            out.push((kind.to_owned(), data.unwrap()));
        }
        node.children.iter().for_each(|child| walk(child, out));
    }
    let mut out = Vec::new();
    walk(&core.build_page_render_tree(page).unwrap().root, &mut out);
    out
}

#[test]
fn docs870_flowcharts_keep_the_printed_labels() {
    let core = DocumentCore::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap();
    assert_eq!(core.page_count(), 53);
    // 인쇄본 42·43·44쪽 순서도의 처음·중간·마지막 상자 글자. 빈칸은 비교하지 않는다.
    for (page, labels) in [
        (
            41,
            ["선박교통상황검토", "해상교통장래예측", "항행안전성평가"],
        ),
        (
            42,
            ["조선상황검토", "선박수역설정", "조선난이도/안전성평가"],
        ),
        (43, ["계류안전성검토", "유체력계수계산", "계류안전성평가"]),
    ] {
        let found = previews(&core, page);
        assert_eq!(found.len(), 1, "{}쪽의 순서도 수", page + 1);
        let (kind, data) = &found[0];
        assert_eq!(
            kind,
            "image/svg+xml",
            "{}쪽은 WMF 전체를 변환한다",
            page + 1
        );
        let svg = String::from_utf8(data.clone()).unwrap();
        let document = roxmltree::Document::parse(&svg).unwrap();
        let text: String = document
            .descendants()
            .filter(|node| node.is_text())
            .filter_map(|node| node.text())
            .flat_map(str::chars)
            .filter(|c| !c.is_whitespace())
            .collect();
        for label in labels {
            assert!(
                text.contains(label),
                "{}쪽 순서도에 «{label}» 가 없다",
                page + 1
            );
        }
    }
}

/// 위 캡션이 있는 표가 앞 쪽을 채운 뒤의 제목도 저장된 앞 간격을 새 쪽 위에 둔다.
/// 표 42490 + 바깥 여백 282 + 캡션 1600 + 캡션 간격 850 이 저장 줄 높이 45222 를 닫고, 그 줄 끝에서
/// 앞 간격 500 뒤가 제목의 저장 위치다.
#[test]
fn docs870_heading_after_a_captioned_table_keeps_its_saved_space() {
    let core = DocumentCore::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap();
    fn lines(node: &RenderNode, body: bool, out: &mut Vec<(f64, f64)>) {
        let body = body || matches!(node.node_type, RenderNodeType::Body { .. });
        if let (true, RenderNodeType::TextLine(line)) = (body, &node.node_type) {
            out.push((node.bbox.y, node.bbox.y + line.baseline));
        }
        node.children
            .iter()
            .for_each(|child| lines(child, body, out));
    }
    let mut found = Vec::new();
    lines(
        &core.build_page_render_tree(45).unwrap().root,
        false,
        &mut found,
    );
    // 한글 2020 인쇄본 46쪽의 첫 세 글줄 기준선(96 DPI px).
    for ((_, baseline), printed) in found.iter().zip([148.0, 191.3, 226.8]) {
        assert!(
            (baseline - printed).abs() <= 2.0,
            "기준선 {baseline}, 인쇄본 {printed}"
        );
    }
    assert!(found.len() > 3);
}

fn record(function: u16, parameters: &[i16], bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&(3 + parameters.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&function.to_le_bytes());
    for value in parameters {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
}

/// 2000×2000 창에서 대각선을 따라 서로 떨어진 사각형을 `count` 개 제외한다.
/// `draw_each` 면 제외할 때마다, 아니면 마지막에 한 번만 창 전체를 칠한다.
fn staircase(count: i16, draw_each: bool) -> Result<String, String> {
    let mut bytes = Vec::new();
    for value in [1u16, 9, 0x0300, 0, 0, 4, 0, 0, 0] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    record(0x020C, &[2000, 2000], &mut bytes);
    let fill = |bytes: &mut Vec<u8>| record(0x041B, &[2000, 2000, 0, 0], bytes);
    for i in 0..count {
        let at = i * 3;
        record(0x0415, &[at + 1, at + 1, at, at], &mut bytes);
        if draw_each {
            fill(&mut bytes);
        }
    }
    fill(&mut bytes);
    record(0, &[], &mut bytes);
    WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
        .run()
        .map(|svg| String::from_utf8(svg).unwrap())
        .map_err(|error| error.to_string())
}

/// 제외 레코드는 DC 상태만 바꾼다. 그리지 않은 중간 영역은 출력에도 한도에도 들어가지 않는다.
#[test]
fn docs870_unpainted_exclusions_do_not_consume_the_output_budget() {
    let svg = staircase(600, false).expect("마지막에 한 번 그린 그림");
    let document = roxmltree::Document::parse(&svg).unwrap();
    let clips: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("clipPath"))
        .collect();
    assert_eq!(clips.len(), 1, "그림이 쓴 클립만 싣는다");
    let painted = document
        .descendants()
        .find(|node| node.attribute("clip-path").is_some())
        .expect("클립을 쓰는 그림");
    assert_eq!(
        painted.attribute("clip-path"),
        Some(format!("url(#{})", clips[0].attribute("id").unwrap()).as_str())
    );
    // 남은 넓이는 창에서 1×1 제외 600개를 뺀 값이다.
    let area: f64 = clips[0]
        .children()
        .filter(|node| node.has_tag_name("rect"))
        .map(|node| {
            let side = |name| node.attribute(name).unwrap().parse::<f64>().unwrap();
            side("width") * side("height")
        })
        .sum();
    assert_eq!(area, 2000.0 * 2000.0 - 600.0);
}

/// 실제로 그린 영역의 한도는 그대로다. 한도를 넘으면 잘리지 않은 그림을 내보내지 않고 거부한다.
#[test]
fn docs870_painted_exclusions_still_respect_the_output_budget() {
    assert!(staircase(40, true).is_ok());
    let error = staircase(600, true).expect_err("그린 영역이 한도를 넘는다");
    assert!(error.contains("rectangle budget"), "{error}");
}

/// 기준선이 창 안쪽인 글자는 창을 늘리지 않는다. 기준선 아래 몫이 창을 넘을 때만 그만큼 늘린다.
#[test]
fn docs870_text_extends_the_window_only_below_its_baseline() {
    let height = |baseline: i16| {
        let mut bytes = Vec::new();
        for value in [1u16, 9, 0x0300, 0, 0, 1, 0, 0, 0] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        record(0x020C, &[1000, 1000], &mut bytes);
        // 글자 높이 100, 기준선 정렬(TA_BASELINE).
        record(0x02FB, &[-100, 0, 0, 0, 400, 0, 0, 0, 0, 0x41], &mut bytes);
        record(0x012D, &[0], &mut bytes);
        record(0x012E, &[24], &mut bytes);
        record(0x0A32, &[baseline, 100, 1, 0, 0x41], &mut bytes);
        record(0, &[], &mut bytes);
        let svg = WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
            .run()
            .unwrap();
        let svg = String::from_utf8(svg).unwrap();
        let document = roxmltree::Document::parse(&svg).unwrap();
        assert!(document.descendants().any(|node| node.has_tag_name("text")));
        let height = document.root_element().attribute("height").unwrap();
        height.parse::<i32>().unwrap()
    };
    assert_eq!(height(950), 1000);
    assert_eq!(height(990), 1010);
}

/// 200×200 창에 이어지는 WMF 레코드를 그린 SVG.
fn drawn(records: &[(u16, &[i16])]) -> String {
    let mut bytes = Vec::new();
    for value in [1u16, 9, 0x0300, 0, 0, 4, 0, 0, 0] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    record(0x020C, &[200, 200], &mut bytes);
    for (function, parameters) in records {
        record(*function, parameters, &mut bytes);
    }
    record(0, &[], &mut bytes);
    let svg = WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
        .run()
        .unwrap();
    String::from_utf8(svg).unwrap()
}

const SQUARE: &[i16] = &[4, 20, 20, 80, 20, 80, 80, 20, 80];

/// MS-WMF의 R2_NOP은 바탕을 그대로 둔다. 도형은 사라지고, 연산을 되돌린 뒤의 도형은 남는다.
#[test]
fn docs870_nop_raster_operation_leaves_no_ink() {
    let shapes = |mode: i16| {
        let svg = drawn(&[(0x0104, &[mode, 0]), (0x0324, SQUARE)]);
        let document = roxmltree::Document::parse(&svg).unwrap();
        document
            .descendants()
            .filter(|node| node.has_tag_name("polygon"))
            .count()
    };
    assert_eq!(shapes(11), 0, "R2_NOP");
    assert_eq!(shapes(13), 1, "R2_COPYPEN");
    let svg = drawn(&[
        (0x0104, &[11, 0]),
        (0x0324, SQUARE),
        (0x0104, &[13, 0]),
        (0x0324, SQUARE),
    ]);
    assert_eq!(svg.matches("<polygon").count(), 1, "{svg}");
}

/// XOR, 흑백 무늬 도형, XOR은 도형 안의 검은 비트에만 색을 남긴다. 다각형 하나로 그려도 같다.
#[test]
fn docs870_a_single_polygon_masks_the_xor_pair() {
    // 8×8 1비트 무늬(팔레트 검정·흰색).
    let mut pattern = vec![5, 0, 40, 0, 8, 0, 8, 0, 1, 1, 0, 0, 32, 0, 0, 0, 0, 0];
    pattern.extend([0, 0, 0, 0, 0, 0, -1, 0xFF]);
    pattern.extend([0x55, 0, 0xFF, 0].repeat(4));
    let invert: &[i16] = &[0x49, 0x5A, 0, 0, 0, 100, 100, 10, 10];
    let svg = drawn(&[
        (0x02FC, &[0, 0x3412, 0x56, 0]), // 단색 브러시 #123456
        (0x0142, &pattern),
        (0x02FA, &[5, 0, 0, 0, 0]), // PS_NULL
        (0x012D, &[2]),
        (0x012D, &[0]),
        (0x0940, invert),
        (0x0104, &[9, 0]), // R2_MASKPEN
        (0x012D, &[1]),
        (0x0324, SQUARE),
        (0x0104, &[13, 0]),
        (0x012D, &[0]),
        (0x0940, invert),
    ]);
    let document = roxmltree::Document::parse(&svg).unwrap();
    let painted: Vec<_> = document
        .descendants()
        .filter(|node| node.attribute("fill") == Some("#123456"))
        .collect();
    assert_eq!(painted.len(), 1, "XOR 사각형은 남지 않는다: {svg}");
    assert!(painted[0].has_tag_name("polygon"));
    assert!(painted[0].attribute("mask").is_some());
}

/// 인쇄 장치에 직접 재생하는 OLE 순서도의 그림자. 인쇄본 43쪽의 WMF에는 사각형 그림자가 9개,
/// 도형 마스크가 15개 있고, 인쇄본은 앞의 것을 단색으로, 뒤의 것을 무늬로 칠한다.
#[test]
fn docs870_printed_shadows_are_solid_rectangles_and_patterned_shapes() {
    let core = DocumentCore::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap();
    let svg = String::from_utf8(previews(&core, 42).remove(0).1).unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    let shadows: Vec<_> = document
        .descendants()
        .filter(|node| node.attribute("fill") == Some("#4979C0"))
        .collect();
    let solid = shadows
        .iter()
        .filter(|node| node.has_tag_name("rect") && node.attribute("mask").is_none())
        .count();
    let patterned = shadows
        .iter()
        .filter(|node| !node.has_tag_name("rect") && node.attribute("mask").is_some())
        .count();
    assert_eq!((solid, patterned, shadows.len()), (9, 15, 24));
}

/// 자리차지 표가 첫 줄을 자기 아래로 민 문단이 새 쪽 맨 위에서 시작하면, 표도 그 쪽에 놓인다.
/// 저장 위치 3296 = 표 3014 + 위·아래 바깥 여백 141×2 이고, 앞 문단의 65816에서 되감겼다.
#[test]
fn docs772_table_that_opens_a_page_stays_with_its_paragraph() {
    let core = DocumentCore::from_bytes(
        &std::fs::read("samples/docs870/policy_review_agenda.hwp").unwrap(),
    )
    .unwrap();
    assert_eq!(core.page_count(), 24);
    fn text(node: &RenderNode, out: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            out.extend(run.text.chars().filter(|c| !c.is_whitespace()));
        }
        node.children.iter().for_each(|child| text(child, out));
    }
    let page = |index| {
        let mut out = String::new();
        text(&core.build_page_render_tree(index).unwrap().root, &mut out);
        out
    };
    let (before, after) = (page(6), page(7));
    assert!(!before.contains("새만금청요청사항"), "앞 쪽에 표가 남았다");
    assert!(after.contains("새만금청요청사항"), "표가 새 쪽에 없다");
    assert!(after.contains("기본방향"));
}

/// 반례: 앞 문단의 같은 높이 표가 새 쪽을 연 뒤 이어지는 표. 첫 줄 22782가 자기 표 상자와도 같지만
/// 줄 폭이 0이고 다음 문단이 45564라 표는 줄 위치에서 시작한다. 인쇄본 109쪽에도 표가 둘 있다.
#[test]
fn docs772_table_below_an_equal_table_does_not_open_another_page() {
    let core = DocumentCore::from_bytes(
        &std::fs::read("samples/issue8842/1351000-201800239_hpv_cohort_final_report.hwp").unwrap(),
    )
    .unwrap();
    fn tables(node: &RenderNode) -> usize {
        usize::from(matches!(node.node_type, RenderNodeType::Table(_)))
            + node.children.iter().map(tables).sum::<usize>()
    }
    assert_eq!(tables(&core.build_page_render_tree(108).unwrap().root), 2);
    assert_eq!(tables(&core.build_page_render_tree(109).unwrap().root), 0);
}
