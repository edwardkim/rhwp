//! 검사 유형: 관계형. 줄 폭을 다 쓰는 「글자처럼 취급」 표가 문단 머리에 있고 같은 문단에 글이 이어질 때,
//! 글이 표 바로 아래·다음 문단 위에 놓이는지 본다. 저장하고 다시 열어도 같은지 함께 본다.
//! 주석 갱신 2026-12-17T21:40:00+09:00. 새 파일.
//!
//! rhwp 가 편집하며 다시 만든 줄은 표 폭을 세지 않아 표와 글을 한 줄로 적는다. 이 줄을 한글의 줄로 읽는
//! 규칙 두 개가 글을 잘못 놓았다.
//! - #10204: 표와 글이 나란한 줄로 보아 글을 다음 문단 아래에 그렸다(기준선 290.3px, 수정 뒤 248.2px).
//! - #10019: 표 아래로 내린 글줄의 자리표시 높이(400HU)를 저장된 줄 높이로 보아 둘째 줄이 8px 위에
//!   붙었다(기준선 354.6px, 수정 뒤 362.6px).
//!
//! 한글 2024(13.0.0.4225) 인쇄 대조: 입력 samples/tac-table-leading-text/tac-table-leading-text.hwpx,
//! 인쇄본 pdf/tac-table-leading-text/tac-table-leading-text-2024.pdf. 인쇄본의 글 위치(pt)를 첫 문단
//! 기준 간격으로 바꿔 비교하며, Native·WASM 모두 1px 안이다.
//! 실루엣 일치율은 수정 전 Native 52.75·WASM 53.21, 수정 뒤 둘 다 100.00 이다
//! (mydocs/pr/assets/tac_table_leading_text/).

use rhwp::wasm_api::HwpDocument;

const SAMPLE: &str = "samples/tac-table-leading-text/tac-table-leading-text.hwpx";

/// 첫 쪽의 글줄을 위에서 아래 순서로 (기준선 y, 글자) 로 모은다. 공백은 그리지 않으므로 빠진다.
fn lines(doc: &HwpDocument) -> Vec<(f64, String)> {
    let svg = doc.render_page_svg(0).unwrap();
    let mut lines: Vec<(f64, String)> = Vec::new();
    for tag in svg.split("<text").skip(1) {
        let (attrs, rest) = tag.split_once('>').unwrap();
        let text = rest.split('<').next().unwrap().trim();
        let Some(y) = attrs
            .split(" y=\"")
            .nth(1)
            .and_then(|v| v.split('"').next()?.parse::<f64>().ok())
        else {
            continue;
        };
        match lines.iter_mut().find(|(at, _)| (at - y).abs() < 1.0) {
            Some((_, line)) => line.push_str(text),
            None => lines.push((y, text.to_string())),
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines
}

fn y_of(lines: &[(f64, String)], prefix: &str) -> f64 {
    lines
        .iter()
        .find(|(_, text)| text.starts_with(prefix))
        .unwrap_or_else(|| panic!("{prefix} 줄이 없음: {lines:?}"))
        .0
}

fn assert_same(actual: &[(f64, String)], expected: &[(f64, String)], label: &str) {
    assert_eq!(actual.len(), expected.len(), "{label}: 줄 수");
    for (actual, expected) in actual.iter().zip(expected) {
        assert_eq!(actual.1, expected.1, "{label}: 글 순서");
        assert!(
            (actual.0 - expected.0).abs() < 0.5,
            "{label}: {actual:?} != {expected:?}"
        );
    }
}

#[test]
fn text_after_a_full_width_inline_table_stays_under_the_table() {
    let doc = HwpDocument::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap();
    let lines = lines(&doc);
    let order: Vec<&str> = lines.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(
        order,
        [
            "가.짧은글앞의표",
            "칸1칸2",
            "칸3칸4",
            "칸5칸6",
            "칸7칸8",
            "표뒤에이어지는글",
            "나.여러줄글앞의표",
            "칸1칸2",
            "칸3칸4",
            order[9],
            order[10],
            order[11],
            "다.표다음문단",
            "끝문단",
        ],
        "문단 순서대로 그려야 한다"
    );
    assert!(order[9].starts_with("표뒤에이어지는글이길어서"));

    // 한글 인쇄본(pt)과 첫 문단을 기준으로 잰 간격을 비교한다. 실측 차이는 1px 안이다.
    let origin = y_of(&lines, "가.짧은글앞의표");
    for (index, hancom_pt) in [
        (5, 178.258),
        (6, 194.201),
        (9, 247.423),
        (10, 263.485),
        (11, 279.428),
        (12, 295.370),
        (13, 311.433),
    ] {
        let expected = (hancom_pt - 99.385) * 96.0 / 72.0;
        let actual = lines[index].0 - origin;
        assert!(
            (actual - expected).abs() < 1.5,
            "{}: 간격 {actual:.1}px, 한글 {expected:.1}px",
            lines[index].1
        );
    }
}

#[test]
fn saving_and_reopening_keeps_the_text_under_the_table() {
    let doc = HwpDocument::from_bytes(&std::fs::read(SAMPLE).unwrap()).unwrap();
    let expected = lines(&doc);
    let mut hwpx = doc.export_hwpx_native().unwrap();
    let mut hwp = doc.export_hwp_native().unwrap();
    for round in 1..=2 {
        let from_hwpx = HwpDocument::from_bytes(&hwpx).unwrap();
        assert_same(&lines(&from_hwpx), &expected, &format!("HWPX {round}번째"));
        hwpx = from_hwpx.export_hwpx_native().unwrap();
        let from_hwp = HwpDocument::from_bytes(&hwp).unwrap();
        assert_same(&lines(&from_hwp), &expected, &format!("HWP {round}번째"));
        hwp = from_hwp.export_hwp_native().unwrap();
    }
}

/// 새 문서에서 표를 넣은 문단에 글을 이어 쓰는 편집 경로. 글 길이가 한 글자여도, 한 줄을 넘어도 같다.
#[test]
fn typing_after_a_new_inline_table_keeps_paragraph_order() {
    for text in [
        "글",
        "표 뒤에 이어지는 글",
        &"여러 줄에 걸치는 글 ".repeat(12),
    ] {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document().unwrap();
        doc.insert_text(0, 0, 0, text).unwrap();
        let end = text.chars().count() as u32;
        doc.split_paragraph(0, 0, end, None).unwrap();
        doc.insert_text(0, 1, 0, "다음 문단").unwrap();
        doc.create_table_ex(
            r#"{"sectionIdx":0,"paraIdx":0,"charOffset":0,"rowCount":3,"colCount":2,"treatAsChar":true}"#,
        )
        .unwrap();
        let lines = lines(&doc);
        let first: String = text.split_whitespace().next().unwrap().to_string();
        let body = y_of(&lines, &first);
        let next = y_of(&lines, "다음문단");
        assert!(body < next, "{text:.12}: 글 {body}, 다음 문단 {next}");
        // 표 세 행(한 행 약 17px)이 글 위에 있다.
        assert!(body > 132.0 + 3.0 * 15.0, "{text:.12}: 글 {body}");
    }
}
