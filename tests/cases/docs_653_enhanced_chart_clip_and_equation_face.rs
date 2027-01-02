//! 관계형. 문서 #653의 그래프 WMF에서 내장 EMF가 푼 클립을 따르는지와, 본문 글꼴로 지정한 수식 글꼴(HyhwpEQ)의 글자 전진·한글 공급을 검사한다.
//! 주석 갱신 2027-01-01 17:32 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #653 원문서(저장소 밖) 158쪽: 전쪽 최저 Native 98.77%(98쪽)·fresh WASM 98.97%(55쪽); 57쪽 99.99·100.00, 58쪽 99.95·99.95, 59쪽 99.98·99.98, 60쪽 99.93·99.93, 61쪽 99.89·99.88, 111쪽 100.00·100.00, 112쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_710_moved_pictures/
//! 원문서에는 담당자 연락처가 있어 57쪽 첫 그래프의 WMF만 저장소에 둔다.
#![cfg(not(target_arch = "wasm32"))]

use base64::Engine;
use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const CHART: &[u8] = include_bytes!("../../samples/docs653/inflation-response-chart.wmf");

/// 그래프를 넣은 문서의 쪽 SVG에서 변환된 그림을 꺼낸다.
fn chart_svg() -> String {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_picture_native(
        0,
        0,
        0,
        &[],
        CHART,
        37800,
        27450,
        504,
        366,
        "wmf",
        "그래프",
        None,
        None,
    )
    .unwrap();
    let page = core.render_page_svg_native(0).unwrap();
    let head = "data:image/svg+xml;base64,";
    let start = page.find(head).expect("변환한 그래프") + head.len();
    let end = start + page[start..].find('"').unwrap();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&page[start..end])
        .unwrap();
    String::from_utf8(bytes).unwrap()
}

/// EMF 원문은 세 계열의 선만 그래프 영역으로 자르고, 범례와 축 글을 그리기 전에 클립을 푼다.
/// 바깥 WMF에는 그 해제가 없어 원문을 따르지 않으면 범례가 그래프 영역 아래에서 잘린다.
#[test]
fn docs_653_legend_is_drawn_after_the_enhanced_source_releases_its_clip() {
    let svg = chart_svg();
    assert!(
        svg.contains("clip-path=\"url(#"),
        "계열의 선은 그래프 영역으로 자른다"
    );
    let texts: Vec<_> = svg.match_indices("<text ").collect();
    assert_eq!(texts.len(), 51);
    for (at, _) in texts {
        let tag = &svg[at..at + svg[at..].find('>').unwrap()];
        assert!(!tag.contains("clip-path"), "잘린 글: {tag}");
    }
}

/// EMF가 클립을 풀고 곧바로 경로로 다시 좁힌 그림이다. 경로를 만드는 도형은 그리기가 아니므로
/// 해제를 소비하지 않는다. 화살표 모양으로 좁힌 그러데이션 띠는 계속 그 모양 안에 그린다.
#[test]
fn docs_653_path_construction_does_not_release_the_clip_of_a_gradient_arrow() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/issue10506/teacher-eval-survey-p12-13.hwp"
    );
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let page = core.render_page_svg_native(0).unwrap();
    let strips = page
        .split("data:image/svg+xml;base64,")
        .skip(1)
        .map(|rest| {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&rest[..rest.find('"').unwrap()])
                .unwrap();
            let svg = String::from_utf8(bytes).unwrap();
            // 여러 사각형으로 된 영역이 화살표 모양의 클립이다.
            svg.split("<clipPath ")
                .skip(1)
                .filter_map(|clip| {
                    let (shape, _) = clip.split_once("</clipPath>")?;
                    let id = shape.split("id=\"").nth(1)?.split('"').next()?;
                    (shape.matches("<rect").count() > 2)
                        .then(|| svg.matches(&format!("url(#{id})")).count())
                })
                .max()
                .unwrap_or(0)
        })
        .max()
        .unwrap();
    assert!(strips > 20, "화살표 안에 자른 띠 {strips}개");
}

fn runs(node: &RenderNode, found: &mut Vec<(String, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        found.push((run.text.clone(), node.bbox.width));
    }
    for child in &node.children {
        runs(child, found);
    }
}

fn width_in_face(face: &str, text: &str, environment: Option<&str>) -> f64 {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.set_font_environment(environment.map(|json| FontEnvironment::from_json(json).unwrap()))
        .unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    let id = core.find_or_create_font_id_native(face);
    core.apply_char_format_native(
        0,
        0,
        0,
        text.chars().count(),
        &format!(r#"{{"fontId":{id},"fontSize":1000}}"#),
    )
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let mut found = Vec::new();
    runs(&tree.root, &mut found);
    found.iter().map(|(_, width)| width).sum()
}

/// 10pt 글자의 폭은 HYHWPEQ.TTF 1.13의 hmtx(1024em)를 따르고, 이 글꼴에 없는 한글은 전각이다.
#[test]
fn docs_653_body_text_in_the_equation_face_uses_its_program_advances() {
    let em = 1000.0 / 75.0;
    for (text, units) in [
        ("2017", 4.0 * 597.0),
        ("case", 512.0 + 512.0 + 512.0 + 554.0),
        ("<5-1>", 853.0 * 3.0 + 597.0 * 2.0),
        ("총지출", 3.0 * 1024.0),
    ] {
        let width = width_in_face("HyhwpEQ", text, None);
        let expected = units / 1024.0 * em;
        assert!(
            (width - expected).abs() < 0.2,
            "{text}: {width} ≠ {expected}"
        );
    }
}

/// 같은 이름의 H2HDRM이라도 버전에 따라 영문·숫자의 전진이 다르다. 인쇄 환경이 6.00을
/// 선언하면 그 hmtx(1024em)를 따르고, 선언하지 않으면 기존 폭을 유지한다.
#[test]
fn docs_725_headline_face_follows_the_program_declared_by_the_print_environment() {
    let em = 1000.0 / 75.0;
    let declared = r#"{"id":"headline-600","substitutions":{},"headlineProgram":"version600"}"#;
    for (text, units) in [
        ("2012", 4.0 * 597.0),
        ("KC", 620.0 + 644.0),
        ("(EU", 298.0 + 518.0 + 640.0),
    ] {
        let width = width_in_face("HY헤드라인M", text, Some(declared));
        let expected = units / 1024.0 * em;
        // 글자마다 HWPUNIT으로 맞추므로 한 글자에 0.02px까지 다를 수 있다.
        assert!(
            (width - expected).abs() < 0.1,
            "{text}: {width} ≠ {expected}"
        );
    }
    // 숫자 폭은 두 버전이 거의 같고, 괄호와 라틴 대문자는 다르다.
    let undeclared = width_in_face("HY헤드라인M", "(EU", None);
    let declared = width_in_face("HY헤드라인M", "(EU", Some(declared));
    assert!(
        (undeclared - declared).abs() > 0.2,
        "선언하지 않은 폭 {undeclared}, 선언한 폭 {declared}"
    );
}
