//! 관계형. 문서 #871의 WMF XOR 그러데이션과 쪽 끝에서 나뉜 병합 행을 검사한다.
//! 주석 갱신 2026-12-27T15:13:23+09:00 (새 파일).
//! 측정 2026-12-27, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! marine-gifted-report.hwp: 전체 209쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 26쪽 100.00 / 100.00, 146쪽 100.00 / 100.00, 147쪽 100.00 / 100.00.
//!   원 PR 전쪽 최저: Native 91.87(60쪽), fresh WASM 91.93(60쪽).
//!   통합 조판 후보 aed2453208 전쪽 최저: Native 98.24, fresh WASM 98.45.
//!   60쪽 99.93 / 99.95, 53쪽 99.83 / 99.91. mydocs/pr/assets/integration_10947_10960_20261227/
//! 합성 WMF는 MS-WMF의 픽셀 연산 계약만 보며 시각 측정 대상이 아니다.
//! 증거: mydocs/pr/assets/issue_871_xor_gradient/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine as _;
use rhwp::document_core::DocumentCore;
use rhwp::wmf::converter::{SVGPlayer, WMFConverter};

const REPORT: &str = "samples/docs871/marine-gifted-report.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn record(bytes: &mut Vec<u8>, function: u16, parameters: &[i16]) {
    bytes.extend((3 + parameters.len() as u32).to_le_bytes());
    bytes.extend(function.to_le_bytes());
    bytes.extend(parameters.iter().flat_map(|value| value.to_le_bytes()));
}

const XOR: i16 = 7;
const COPY: i16 = 13;

/// 획 없는 단색 다각형.
fn polygon(bytes: &mut Vec<u8>, mode: i16, brush: i16, points: &[(i16, i16)]) {
    record(bytes, 0x0104, &[mode, 0]);
    record(bytes, 0x012D, &[brush]);
    let mut parameters = vec![points.len() as i16];
    parameters.extend(points.iter().flat_map(|&(x, y)| [x, y]));
    record(bytes, 0x0324, &parameters);
}

fn upright(left: i16, right: i16) -> [(i16, i16); 4] {
    [(left, 0), (right, 0), (right, 100), (left, 100)]
}

/// 빨강·초록 띠 두 개를 `modes[0]`로, 검정 삼각형을 복사로, 같은 띠를 `modes[1]`로 칠한다.
fn banded_triangle(modes: [i16; 2]) -> String {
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
    let bands = |bytes: &mut Vec<u8>, mode| {
        polygon(bytes, mode, 0, &upright(0, 50));
        polygon(bytes, mode, 1, &upright(50, 100));
    };
    bands(&mut bytes, modes[0]);
    polygon(&mut bytes, COPY, 2, &[(50, 10), (90, 90), (10, 90)]);
    bands(&mut bytes, modes[1]);
    record(&mut bytes, 0, &[]);
    let svg = WMFConverter::new(bytes.as_slice(), SVGPlayer::new())
        .run()
        .expect("WMF");
    String::from_utf8(svg).expect("UTF-8")
}

/// 문서 순서대로 그려지는 다각형의 (칠, 클립).
fn painted(svg: &str) -> Vec<(String, bool)> {
    let doc = roxmltree::Document::parse(svg).expect("SVG");
    doc.descendants()
        .filter(|node| node.has_tag_name("polygon"))
        .filter(|node| !node.ancestors().any(|up| up.has_tag_name("clipPath")))
        .map(|node| {
            let fill = node.attribute("fill").unwrap_or_default().to_string();
            (fill, node.attribute("clip-path").is_some())
        })
        .collect()
}

/// `D ⊕ P ⊕ P = D`, `0 ⊕ P = P`: 같은 띠를 두 번 XOR하면 사이의 검정 도형 안에만 띠가 남는다.
#[test]
fn docs_871_paired_xor_bands_paint_only_inside_the_black_shape() {
    let svg = banded_triangle([XOR, XOR]);
    assert_eq!(
        painted(&svg),
        [("#FF0000".to_string(), true), ("#00FF00".to_string(), true)]
    );
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let clips: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("clipPath"))
        .collect();
    let [clip] = clips[..] else {
        panic!("클립 {}개", clips.len());
    };
    let shape = clip.first_element_child().expect("삼각형");
    let corners = shape
        .attribute("points")
        .unwrap()
        .split_whitespace()
        .count();
    assert_eq!(corners, 3);
}

/// 둘째 묶음이 XOR가 아니면 상쇄되지 않으므로 어떤 요소도 버리거나 자르지 않는다.
#[test]
fn docs_871_unpaired_xor_bands_are_left_alone() {
    for modes in [[XOR, COPY], [COPY, XOR], [COPY, COPY]] {
        let painted = painted(&banded_triangle(modes));
        assert_eq!(painted.len(), 5, "{modes:?}");
        assert!(painted.iter().all(|(_, clipped)| !clipped), "{modes:?}");
    }
}

/// 26쪽 화살표의 그러데이션 띠는 화살표 모양으로 잘린다.
#[test]
fn docs_871_arrow_gradients_stay_inside_the_arrows() {
    let page = open().render_page_svg_native(25).expect("render");
    let data = page
        .split_once("data:image/svg+xml;base64,")
        .expect("WMF 그림")
        .1;
    let data = data.split_once('"').unwrap().0;
    let svg = base64::engine::general_purpose::STANDARD
        .decode(data)
        .expect("base64");
    let svg = String::from_utf8(svg).expect("UTF-8");
    let bands = painted(&svg).iter().filter(|(_, clipped)| *clipped).count();
    assert!(bands > 100, "잘린 띠 {bands}개");
    assert!(!svg.contains("data-rhwp-rop2"));
}

/// 저장 높이가 첫 조각 상자인 표는 그 상자가 끝나는 행 안에서 나뉜다. 병합 칸의 글은 첫 조각에 있다.
#[test]
fn docs_871_split_row_text_stays_in_the_first_fragment() {
    let core = open();
    assert_eq!(core.page_count(), 209);
    let text = |page| {
        core.extract_page_text_native(page)
            .expect("text")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    let (opening, tail) = (text(145), text(146));
    for part in ["제1차전문가회의", "전문가설문조사"] {
        assert!(opening.contains(part), "146쪽: {part}");
        assert!(!tail.contains(part), "147쪽: {part}");
    }
    for part in ["제3차전문가회의", "최종방안도출"] {
        assert!(tail.contains(part), "147쪽: {part}");
        assert!(!opening.contains(part), "146쪽: {part}");
    }
}

/// 2020 인쇄본 60쪽. 묶음 도형 뒤의 내어쓰기 목록에서 첫 줄의 마지막
/// 음절과 둘째 줄의 첫 음절을 함께 대조해 중복과 누락을 막는다.
#[test]
fn docs_871_group_label_fills_first_row_before_hanging_indent() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    fn visit(node: &RenderNode, lines: &mut Vec<String>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            let text: String = node
                .children
                .iter()
                .filter_map(|n| match &n.node_type {
                    RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                    _ => None,
                })
                .collect();
            lines.push(text.trim().to_owned());
        }
        for child in &node.children {
            visit(child, lines);
        }
    }
    // 인쇄 대조와 같은 문서 글꼴 대응표로 대체 글꼴의 전진폭을 고정한다.
    let mut core = open();
    let environment = rhwp::renderer::font_environment::FontEnvironment::from_json(include_str!(
        "../../mydocs/pr/assets/issue_871_xor_gradient/font-environment.json"
    ))
    .expect("원 PR의 인쇄 글꼴 대응표");
    core.set_font_environment(Some(environment)).unwrap();
    let tree = core.build_page_render_tree(59).expect("60쪽");
    let mut lines = Vec::new();
    visit(&tree.root, &mut lines);
    for (head, end, next) in [
        ("영재학교 :", "소수 정", "예 학생의"),
        ("영재교육원 :", "통합교육 및", "분야별"),
        ("영재학급 :", "통합교육 위주", "의 영재교육"),
    ] {
        assert!(
            lines.windows(2).any(|pair| pair[0].starts_with(head)
                && pair[0].ends_with(end)
                && pair[1].starts_with(next)),
            "{head} {lines:?}"
        );
    }
    let mut quoted = Vec::new();
    visit(
        &core.build_page_render_tree(52).expect("53쪽").root,
        &mut quoted,
    );
    assert!(
        quoted
            .windows(2)
            .any(|pair| pair[0].ends_with("타당성 검") && pair[1].starts_with("토” 연구 용역")),
        "{quoted:?}"
    );
}
