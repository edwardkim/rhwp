//! 관계형·고정형. 문서 #1252의 EMF 그림 속 글자 기준점과 글꼴 이름이 없는 옛 수식을 검사한다.
//! 주석 갱신 2026-12-27 16:34 KST · 직전 변경 da81b92b52c7 2026-12-27 12:38:32 +0900
//! 고정형은 실물 5·32·80쪽의 한글 2020 인쇄본 좌표(±2px)이고, 21쪽 세로 글과 합성 EMF의 정렬·회전·현재 위치는 관계형이다.
//! 측정 2026-12-27, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! industrial-activity-201103.hwp: 전체 82쪽(한글 2020 인쇄본과 같음).
//!   5쪽 Native 99.68%·fresh WASM 99.91%, 32쪽 99.87%·99.79%, 80쪽 99.47%·99.56%.
//!   전쪽 최저 Native 71쪽 99.16%, fresh WASM 71쪽 99.14%.
//! issue9817/unmunsan_ch5.hwp: 전체 21쪽(한글 2020 인쇄본과 같음).
//!   21쪽 Native 99.42%·fresh WASM 99.45%. 전쪽 최저 Native 5쪽 98.16%, fresh WASM 5쪽 98.23%.
//! 합성 EMF는 MS-WMF 2.1.2.3·2.1.2.4의 기준점 계약만 보며 시각 측정 대상이 아니다.
//! 증거: mydocs/pr/assets/issue_1252_emf_text_origin/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rhwp::document_core::DocumentCore;
use rhwp::emf::convert_to_svg;

const INDUSTRY: &str = "samples/docs1252/industrial-activity-201103.hwp";
const UNMUNSAN: &str = "samples/issue9817/unmunsan_ch5.hwp";

fn page_svg(path: &str, page: u32) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes)
        .expect("open")
        .render_page_svg_native(page)
        .expect("render")
}

fn attribute(tag: &str, name: &str) -> Option<f64> {
    let value = tag.split_once(&format!(" {name}=\""))?.1;
    value.split_once('"')?.0.parse().ok()
}

/// `>글<`을 담은 여는 태그.
fn tag_of<'a>(svg: &'a str, text: &str) -> &'a str {
    let end = svg
        .find(&format!(">{text}<"))
        .unwrap_or_else(|| panic!("{text} 없음"));
    &svg[svg[..end].rfind('<').expect("tag")..end]
}

fn near(what: &str, actual: f64, hancom: f64) {
    assert!(
        (actual - hancom).abs() <= 2.0,
        "{what}: {actual:.2}, 한글 {hancom:.2}"
    );
}

/// 차트 축 숫자는 기준점이 글자 칸 위(`TA_TOP`)다. 5쪽은 Arial, 32쪽은 Times New Roman이다.
/// 기준점을 기준선으로 쓰면 글자가 한 줄 높이만큼 올라간다.
#[test]
fn docs_1252_chart_labels_sit_on_the_hancom_baseline() {
    for (page, labels) in [
        (4, [("10.7", 561.04), ("36", 498.21)]),
        (31, [("110", 480.85), ("90", 677.03)]),
    ] {
        let svg = page_svg(INDUSTRY, page);
        let label = svg.find(&format!(">{}<", labels[0].0)).expect("라벨");
        // 라벨을 감싼 EMF 그룹의 배치 행렬. 이동이 없는 행렬은 그림 안 도형의 것이다.
        let (start, matrix) = svg[..label]
            .rmatch_indices("<g transform=\"matrix(")
            .map(|(start, open)| {
                let values = svg[start + open.len()..].split_once(')').unwrap().0;
                let values: Vec<f64> = values.split(' ').map(|v| v.parse().unwrap()).collect();
                (start, values)
            })
            .find(|(_, matrix)| matrix[5] != 0.0)
            .expect("EMF 원점");
        for (text, hancom) in labels {
            let y = attribute(tag_of(&svg[start..], text), "y").unwrap();
            near(text, matrix[5] + matrix[3] * y, hancom);
        }
    }
}

/// 저장 폭에 맞춘 글자는 한 글자씩 놓이므로, 이어 읽어 `word`가 되고 뒤가 `not`이 아닌
/// 첫 글자의 태그를 찾는다.
fn word_tag<'a>(svg: &'a str, word: &str, not: Option<char>) -> &'a str {
    let mut glyphs = Vec::new();
    for (start, _) in svg.match_indices("<text ") {
        let (tag, rest) = svg[start..].split_once('>').expect("text");
        glyphs.extend(rest.split('<').next().unwrap().chars().map(|ch| (ch, tag)));
    }
    let length = word.chars().count();
    (0..glyphs.len().saturating_sub(length))
        .find(|&at| {
            word.chars().eq(glyphs[at..at + length].iter().map(|g| g.0))
                && not != Some(glyphs[at + length].0)
        })
        .map(|at| glyphs[at].1)
        .unwrap_or_else(|| panic!("{word} 없음"))
}

fn unnamed_legacy_equation_matches_hancom(svg: &str) {
    let start = svg.find("<g transform=\"translate(143,166").expect("수식");
    let origin = svg[start..].split_once("translate(").unwrap().1;
    let (x, y) = origin.split_once(')').unwrap().0.split_once(',').unwrap();
    let (x, y): (f64, f64) = (x.parse().unwrap(), y.parse().unwrap());
    let body = &svg[start..];
    let first = word_tag(body, "전년동월비", None);
    near("첫 글자", x + attribute(first, "x").unwrap(), 146.40);
    near("본문 기준선", y + attribute(first, "y").unwrap(), 191.84);
    let denominator = word_tag(body, "전년동월", Some('비'));
    near("분모", x + attribute(denominator, "x").unwrap(), 260.80);
    near(
        "분모 기준선",
        y + attribute(denominator, "y").unwrap(),
        201.28,
    );
}

/// 버전은 빈 값이고 글꼴 이름은 생략된 수식도 기본 수식 글꼴의 옛 표시다.
#[test]
fn docs_1252_unnamed_legacy_equation_keeps_the_hancom_frame() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(INDUSTRY);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("read")).expect("open");
    unnamed_legacy_equation_matches_hancom(&core.render_page_svg_native(79).expect("render"));
    // 빈 버전·빈 글꼴은 HWPX로 바꿔도 같은 저장 형식이다.
    let hwpx = core.export_hwpx_native().expect("hwpx");
    let reopened = DocumentCore::from_bytes(&hwpx).expect("reopen");
    unnamed_legacy_equation_matches_hancom(&reopened.render_page_svg_native(79).expect("render"));
}

/// 세로로 돌린 글은 기준점을 중심으로 돌고, 화살표는 Wingdings 코드로 남지 않는다.
#[test]
fn docs_1252_rotated_labels_and_wingdings_arrows_are_drawn() {
    let page = page_svg(UNMUNSAN, 20);
    // 자르기 상자가 있는 EMF는 따로 그린 SVG 그림으로 들어간다.
    let svg = page
        .split("data:image/svg+xml;base64,")
        .skip(1)
        .map(|part| STANDARD.decode(part.split_once('"').unwrap().0).unwrap())
        .map(|bytes| String::from_utf8(bytes).unwrap())
        .find(|svg| svg.contains("Wingdings"))
        .expect("Wingdings EMF");
    let turned = |text: &str| {
        svg.match_indices(&format!(">{text}<"))
            .map(|(end, _)| &svg[svg[..end].rfind('<').unwrap()..end])
            .find(|tag| tag.contains("rotate(-90 "))
            .unwrap_or_else(|| panic!("{text}: 돌린 글 없음"))
    };
    let (first, second) = (turned("등록"), turned("인증"));
    assert_eq!(attribute(first, "x"), attribute(second, "x"));
    // 반시계 90도라 읽는 순서가 아래에서 위다.
    assert!(attribute(first, "y") > attribute(second, "y"));
    let arrows = svg.matches("font-family=\"Wingdings\"").count();
    assert_eq!(arrows, 2);
    assert!(!svg.contains('\u{f0e0}'));
}

fn record(out: &mut Vec<u8>, kind: u32, payload: &[u8]) {
    out.extend(kind.to_le_bytes());
    out.extend((payload.len() as u32 + 8).to_le_bytes());
    out.extend(payload);
}

/// 글자 크기 100의 Arial로 (500, 400)에 폭 90의 `abc`를 두 번 쓴다.
fn text_tags(align: u32, height: i32, escapement: i32) -> Vec<String> {
    let svg = three_unit_emf(align, height, escapement, "Arial", "abc");
    svg.match_indices(">abc<")
        .map(|(end, _)| svg[svg[..end].rfind('<').unwrap()..end].to_owned())
        .collect()
}

fn three_unit_emf(align: u32, height: i32, escapement: i32, family: &str, run: &str) -> String {
    assert_eq!(run.encode_utf16().count(), 3);
    let mut emf = Vec::new();
    let mut header = Vec::new();
    for value in [0i32, 0, 1000, 1000, 0, 0, 26458, 26458] {
        header.extend(value.to_le_bytes());
    }
    header.extend(0x464D_4520u32.to_le_bytes());
    header.extend(0x0001_0000u32.to_le_bytes());
    for value in [0u32, 0, 0x0000_0002, 0, 0, 0, 1000, 1000, 264, 264] {
        header.extend(value.to_le_bytes());
    }
    record(&mut emf, 1, &header);
    let mut font = 1u32.to_le_bytes().to_vec();
    for value in [height, 0, escapement, escapement, 400] {
        font.extend(value.to_le_bytes());
    }
    font.extend([0u8; 8]);
    let mut face: Vec<u16> = family.encode_utf16().collect();
    face.resize(32, 0);
    font.extend(face.iter().flat_map(|unit| unit.to_le_bytes()));
    record(&mut emf, 0x52, &font);
    record(&mut emf, 0x25, &1u32.to_le_bytes());
    record(&mut emf, 0x16, &align.to_le_bytes());
    let mut position = 500i32.to_le_bytes().to_vec();
    position.extend(400i32.to_le_bytes());
    record(&mut emf, 0x1B, &position);
    for _ in 0..2 {
        let mut text = vec![0u8; 16];
        text.extend(1u32.to_le_bytes());
        text.extend(1f32.to_le_bytes());
        text.extend(1f32.to_le_bytes());
        for value in [500i32, 400, 3, 76, 0, 0, 0, -1, -1, 84] {
            text.extend(value.to_le_bytes());
        }
        text.extend(run.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        for advance in [30u32; 3] {
            text.extend(advance.to_le_bytes());
        }
        record(&mut emf, 0x54, &text);
    }
    record(&mut emf, 0x0E, &[0, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0]);
    convert_to_svg(&emf, (0.0, 0.0, 1000.0, 1000.0)).expect("convert")
}

#[test]
fn wingdings_keeps_the_symbol_mapping_and_the_recorded_word_origins() {
    let arrows = "\u{f0e0} \u{f0df}";
    let svg = three_unit_emf(0, -100, 0, "Wingdings", arrows);
    assert!(
        svg.contains(r#"<tspan x="500">→ </tspan><tspan x="560">←</tspan>"#),
        "{svg}"
    );
    assert!(!svg.contains(['\u{f0e0}', '\u{f0df}']));
    let plain = three_unit_emf(0, -100, 0, "Arial", arrows);
    assert!(plain.contains('\u{f0e0}') && plain.contains('\u{f0df}'));
}

fn at(tag: &str) -> (f64, f64) {
    (attribute(tag, "x").unwrap(), attribute(tag, "y").unwrap())
}

/// 기준점은 `EMR_SETTEXTALIGN`이 정한 글자 칸의 자리다.
#[test]
fn docs_1252_reference_point_follows_text_alignment() {
    let point = |align| at(&text_tags(align, -100, 0)[0]);
    assert_eq!(point(0x18), (500.0, 400.0), "TA_BASELINE");
    let (top, bottom) = (point(0x00).1, point(0x08).1);
    assert!(bottom < 400.0 && 400.0 < top, "위 {top}, 아래 {bottom}");
    // 위 기준과 아래 기준의 차이는 글자 칸 높이다.
    assert!((100.0..=130.0).contains(&(top - bottom)));
    assert_eq!(point(0x1A).0, 410.0, "TA_RIGHT");
    assert_eq!(point(0x1E).0, 455.0, "TA_CENTER");
}

/// 양수 높이는 글자 칸 전체라서 같은 값의 음수 높이보다 글자가 작다.
#[test]
fn docs_1252_positive_font_height_is_the_cell_height() {
    let size = |height| attribute(&text_tags(0x18, height, 0)[0], "font-size").unwrap();
    assert_eq!(size(-100), 100.0);
    assert!((80.0..100.0).contains(&size(100)));
}

/// 회전은 기준점을 중심으로 하고, 현재 위치 방식만 다음 글을 이어 쓴다.
#[test]
fn docs_1252_escapement_and_current_position() {
    assert!(text_tags(0x18, -100, 900)[0].contains("rotate(-90 500 400)"));
    let fixed = text_tags(0x18, -100, 0);
    assert_eq!(at(&fixed[0]), at(&fixed[1]));
    assert!(!fixed[0].contains("transform"));
    let moving = text_tags(0x19, -100, 0);
    assert_eq!(at(&moving[0]), (500.0, 400.0));
    assert_eq!(at(&moving[1]), (590.0, 400.0));
}
