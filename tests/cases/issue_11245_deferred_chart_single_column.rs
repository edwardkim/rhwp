//! 관계형·고정형(전체 쪽수) — [Issue #11245] 다음 단으로 넘긴 차트 바로 뒤에서 단 수가 하나로 바뀌어도 문서가 열린다.
//! 주석 갱신: 2026-12-31T22:20:00+09:00. 새 파일.
//! 2026-12-31 측정 raw(96dpi, `scripts/visual_sweep.py --silhouette-only --compat 2024`): HWPX·HWP 두
//! 입력 모두 1쪽 Native·fresh WASM 각 99.95%, 2쪽 99.97% / 99.98%; 전 2쪽 최저 99.95% / 99.95%.
//! 근거: `mydocs/pr/assets/issue_11245_deferred_chart/`.
//!
//! 입력: `tests/fixtures/issue_11245/chart_next_column_then_one_column.{hwpx,hwp}`
//! `samples/hwpx/143E433F503322BD33.hwpx` 의 차트 바로 다음 문단에 한 단 정의만 넣고, 한컴오피스
//! 2024(13.0.0.711)로 열어 두 형식으로 다시 저장했다. 두 단 구역의 차트가 첫 단에 남은 자리보다
//! 커서 둘째 단으로 넘어가고, 그 뒤 문단에서 단 수가 1 로 바뀐다.
//!
//! 독립 기준: 같은 한컴 2024 의 `Hancom PDF` 인쇄본 `pdf/issue_11245/`(두 형식 모두 2쪽).
//! 차트는 1쪽 둘째 단에 한 번 나오고, 단 수가 바뀐 뒤의 글은 모두 2쪽에 있다. 첫 단 아래에 각주가
//! 있어서다. 각주 배치만 바꿔 인쇄하면 `각 단마다`·`맨 오른쪽 단`은 새 쪽에서, `통단`은 같은 쪽에서
//! 새 구역이 시작한다. 절대 px 좌표는 고정하지 않고 쪽·단·순서만 본다.
//!
//! 수정 전(upstream/devel `1144e12cca`): 쪽 나눔이 두 함수를 끝없이 번갈아 불러 스택이 넘친다.

#![cfg(all(feature = "wasm-api", not(target_arch = "wasm32")))]

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;
use std::io::{Cursor, Read, Write};

const HWPX: &[u8] =
    include_bytes!("../fixtures/issue_11245/chart_next_column_then_one_column.hwpx");
const HWP: &[u8] = include_bytes!("../fixtures/issue_11245/chart_next_column_then_one_column.hwp");
const SECTION: &str = "Contents/section0.xml";
/// 표와 차트가 든 문단, 한 단 구역의 첫 글 문단.
const CHART_PARA: i64 = 7;
const FIRST_SINGLE_COLUMN_TEXT: i64 = 9;

/// 본문 XML 한 곳을 바꾼 견본.
fn with_section(edit: impl Fn(&str) -> String) -> HwpDocument {
    let mut input = zip::ZipArchive::new(Cursor::new(HWPX)).unwrap();
    let mut xml = String::new();
    input
        .by_name(SECTION)
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let edited = edit(&xml);
    assert_ne!(edited, xml, "바꿀 자리가 있어야 한다 — 시험 설정 오류");
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..input.len() {
        let file = input.by_index(index).unwrap();
        if file.name().unwrap() == SECTION {
            output
                .start_file(SECTION, zip::write::SimpleFileOptions::default())
                .unwrap();
            output.write_all(edited.as_bytes()).unwrap();
        } else {
            output.raw_copy_file(file).unwrap();
        }
    }
    HwpDocument::from_bytes(&output.finish().unwrap().into_inner()).unwrap()
}

/// 쪽(0부터)에 놓인 개체 `(종류, 문단, 왼쪽, 위, 아래)`.
fn boxes(doc: &HwpDocument, page: u32) -> Vec<(String, i64, f64, f64, f64)> {
    let json = doc.get_page_control_layout_native(page).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    let num = |control: &Value, key: &str| control[key].as_f64().unwrap_or(f64::NAN);
    value["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["type"].as_str().unwrap_or_default().to_string(),
                c["paraIdx"].as_i64().unwrap_or(-1),
                num(c, "x"),
                num(c, "y"),
                num(c, "y") + num(c, "h"),
            )
        })
        .collect()
}

/// 쪽(0부터)에 나온 본문 글 조각 `(문단, 위, 글)`. 칸·글상자·각주 안 글은 뺀다.
fn body_runs(doc: &HwpDocument, page: u32) -> Vec<(i64, f64, String)> {
    let json = doc.get_page_text_layout_native(page).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    value["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| run.get("cellIdx").is_none_or(Value::is_null))
        .filter_map(|run| {
            Some((
                run["paraIdx"].as_i64()?,
                run["y"].as_f64()?,
                run["text"].as_str()?.to_string(),
            ))
        })
        .collect()
}

/// 차트는 1쪽 둘째 단에 한 번만 놓인다. 놓인 상자의 아래끝을 돌려준다.
fn chart_bottom_in_second_column(doc: &HwpDocument) -> f64 {
    let charts: Vec<_> = (0..doc.page_count())
        .flat_map(|page| boxes(doc, page).into_iter().map(move |found| (page, found)))
        .filter(|(_, found)| found.0 == "ole")
        .collect();
    let [(0, (_, CHART_PARA, x, y, bottom))] = &charts[..] else {
        panic!("차트는 1쪽에 한 번: {charts:?}");
    };
    let paper = &doc.document().sections[0].section_def.page_def;
    let px = |hwp: u32| f64::from(hwp) / 75.0;
    assert!(*x > px(paper.width) / 2.0, "차트는 둘째 단에 놓인다: x={x}");
    assert!(
        *y >= px(paper.margin_top) && *bottom <= px(paper.height - paper.margin_bottom),
        "차트는 본문 안에 있다: {y}~{bottom}"
    );
    *bottom
}

#[test]
fn text_after_the_column_change_starts_on_the_page_after_the_column_footnote() {
    for (name, bytes) in [("hwpx", HWPX), ("hwp", HWP)] {
        let doc = HwpDocument::from_bytes(bytes).unwrap();
        assert_eq!(doc.page_count(), 2, "{name}: 한컴 2024 인쇄본은 2쪽");
        chart_bottom_in_second_column(&doc);
        let mut shown = vec![String::new(); doc.document().sections[0].paragraphs.len()];
        for page in 0..2 {
            for (para, _, text) in body_runs(&doc, page) {
                assert!(
                    text.trim().is_empty() || u32::from(para >= FIRST_SINGLE_COLUMN_TEXT) == page,
                    "{name}: 문단 {para} {text:?} 가 {}쪽에 있다",
                    page + 1
                );
                if para >= FIRST_SINGLE_COLUMN_TEXT {
                    shown[para as usize].push_str(&text);
                }
            }
        }
        // 단 수가 바뀐 뒤의 글은 빠지거나 겹치지 않는다.
        let squeeze = |text: &str| -> String { text.split_whitespace().collect() };
        let paragraphs = &doc.document().sections[0].paragraphs;
        for para in FIRST_SINGLE_COLUMN_TEXT as usize..paragraphs.len() {
            assert_eq!(
                squeeze(&shown[para]),
                squeeze(&paragraphs[para].text),
                "{name}: 문단 {para}"
            );
        }
    }
}

/// 각주가 단 바닥을 막지 않으면 새 구역은 같은 쪽에서 앞 구역의 가장 낮은 단 아래에 이어진다.
#[test]
fn without_a_column_footnote_the_next_zone_follows_the_tallest_column() {
    let spanning = with_section(|xml| {
        xml.replacen(
            r#"<hp:placement place="EACH_COLUMN""#,
            r#"<hp:placement place="MERGED_COLUMN""#,
            1,
        )
    });
    let no_note = with_section(|xml| {
        let start = xml.find("<hp:footNote ").unwrap();
        let end = xml.find("</hp:footNote>").unwrap() + "</hp:footNote>".len();
        format!("{}{}", &xml[..start], &xml[end..])
    });
    for (name, doc) in [("통단 각주", spanning), ("각주 없음", no_note)] {
        let chart_bottom = chart_bottom_in_second_column(&doc);
        let table_bottom = boxes(&doc, 0)
            .into_iter()
            .find(|found| found.0 == "table" && found.1 == CHART_PARA)
            .map(|found| found.4)
            .expect("첫 단의 표");
        let first = body_runs(&doc, 0)
            .into_iter()
            .find(|(para, _, text)| *para == FIRST_SINGLE_COLUMN_TEXT && !text.trim().is_empty())
            .unwrap_or_else(|| panic!("{name}: 새 구역의 글이 1쪽에서 시작한다"));
        assert!(
            first.1 >= chart_bottom.max(table_bottom),
            "{name}: 새 구역의 글 {} 은 차트 {chart_bottom} 와 표 {table_bottom} 아래",
            first.1
        );
    }
}
