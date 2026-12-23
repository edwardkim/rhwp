//! 관계형. #10687 종류 변경과 두 저장 표현의 값, 복사한 차트, 그래프·범례의 표식 유무를 검사한다.
//! 주석 갱신 2026-12-23T19:42:59+09:00.
//! 2026-12-23 PDFium 96 dpi 실루엣 원점수(2px). 각 원본 HWP·HWPX 한 쪽 전체, Native / fresh WASM.
//! 세로 막대 99.61 / 99.84%, 가로 막대 99.86 / 99.75%, 꺾은선 97.85 / 97.99%.
//! 표식이 있는 꺾은선 96.70 / 96.89%, 표식이 있는 누적 꺾은선 97.10 / 97.31%.
//! 첫 변환본의 12쪽 중 최저는 꺾은선 97.90 / 98.07%. 막대의 각 방향은 원본과 같다.
//! 최종 변환본은 각 목표 종류의 원본과 일치하며 꺾은선 4쪽의 최저는 97.85 / 97.99%다.
//! 근거 mydocs/working/assets/issue10687/{pilot,initial,final,controls}.tsv 및 pdf/issue10687/.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::{queries::chart_extract::collect_charts, DocumentCore};
use serde_json::{json, Value};
use std::path::Path;

const TYPES: [(&str, &str); 3] = [
    ("column", "세로막대형/묶은세로막대형"),
    ("bar", "가로막대형/묶은가로막대형"),
    ("line", "라인/꺽은선형"),
];

fn open(name: &str, ext: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("samples/chart/{name}.{ext}"));
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn read(core: &DocumentCore, index: usize) -> Value {
    serde_json::from_str(&core.get_chart_data_by_index_native(index).unwrap()).unwrap()
}

fn save(core: &DocumentCore, ext: &str) -> Vec<u8> {
    match ext {
        "hwp" => core.export_hwp_with_adapter_snapshot().unwrap(),
        "hwpx" => core.export_hwpx_native().unwrap(),
        _ => unreachable!(),
    }
}

fn submit(core: &mut DocumentCore, index: usize, edits: Value) -> Value {
    let result = core
        .set_chart_data_by_index_native(index, &edits.to_string())
        .unwrap();
    serde_json::from_str(&result).unwrap()
}

fn payload(core: &DocumentCore, index: usize, target: &str) -> Value {
    let chart = read(core, index);
    let series: Vec<_> = chart["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| json!({"values": s["values"]}))
        .collect();
    json!({"series": series, "targetType": target})
}

fn check_chart(actual: &Value, source: &Value, target: &str) {
    assert_eq!(actual["convertibleType"], target, "{actual}");
    assert_eq!(actual["series"], source["series"]);
    assert_eq!(actual["labels"], source["labels"]);
}

#[test]
fn converting_both_directions_keeps_data_across_undo_and_both_save_formats() {
    for ext in ["hwp", "hwpx"] {
        for (from, name) in TYPES {
            for (to, _) in TYPES {
                let mut core = open(name, ext);
                let original = read(&core, 0);
                assert_eq!(original["convertibleType"], from);
                let before = core.save_snapshot_native();
                let mut edits = payload(&core, 0, to);
                for dry in [true, false] {
                    edits["dryRun"] = json!(dry);
                    let result = submit(&mut core, 0, edits.clone());
                    assert_eq!(result["ok"], true, "{name}.{ext} → {to}: {result}");
                    assert_eq!(result["changedCount"], i32::from(from != to));
                    if dry || from == to {
                        assert_eq!(read(&core, 0), original);
                    }
                }
                if from == to {
                    continue;
                }
                check_chart(&read(&core, 0), &original, to);
                let after = core.save_snapshot_native();
                core.restore_snapshot_native(before).unwrap();
                assert_eq!(read(&core, 0), original);
                core.restore_snapshot_native(after).unwrap();
                check_chart(&read(&core, 0), &original, to);
                for output in ["hwp", "hwpx"] {
                    let first = DocumentCore::from_bytes(&save(&core, output)).unwrap();
                    check_chart(&read(&first, 0), &original, to);
                    let second = DocumentCore::from_bytes(&save(&first, output)).unwrap();
                    check_chart(&read(&second, 0), &original, to);
                }
            }
        }
    }
}

#[test]
fn converting_a_copy_and_editing_values_does_not_change_its_sibling() {
    for ext in ["hwp", "hwpx"] {
        let mut core = open(TYPES[0].1, ext);
        let c = collect_charts(core.document())[0].clone();
        core.copy_control_native(c.section, c.paragraph, &[], c.control)
            .unwrap();
        core.paste_internal_native(c.section, c.paragraph, 0)
            .unwrap();
        let original = read(&core, 0);
        let mut edits = payload(&core, 1, "line");
        edits["series"][0]["values"][0] = json!("7.25");
        let slots = core.document().bin_data_content.len();
        edits["dryRun"] = json!(true);
        assert_eq!(submit(&mut core, 1, edits.clone())["ok"], true);
        assert_eq!(core.document().bin_data_content.len(), slots);
        edits["dryRun"] = json!(false);
        assert_eq!(submit(&mut core, 1, edits)["ok"], true);
        let mut edited = original.clone();
        edited["series"][0]["values"][0] = json!("7.25");
        for output in ["hwp", "hwpx"] {
            let saved = DocumentCore::from_bytes(&save(&core, output)).unwrap();
            check_chart(&read(&saved, 0), &original, "column");
            check_chart(&read(&saved, 1), &edited, "line");
        }
    }
}

#[test]
fn reject_a_conflicting_part_or_unsupported_style_without_writing_either_copy() {
    for (pattern, replacement) in [
        (r#"barDir val="col""#, r#"barDir val="bar""#),
        (r#"gapWidth val="150""#, r#"gapWidth val="100""#),
        (r#"invertIfNegative val="0""#, r#"invertIfNegative val="1""#),
        (r#"crossAx val=""#, r#"crossAx val="0x"#),
    ] {
        let mut core = open(TYPES[0].1, "hwpx");
        let index = collect_charts(core.document())[0].zip_part.unwrap();
        let part = &mut core.document_mut().bin_data_content[index];
        let xml = String::from_utf8(part.data.load().to_vec()).unwrap();
        assert!(xml.contains(pattern));
        part.data = xml.replacen(pattern, replacement, 1).into_bytes().into();
        assert!(read(&core, 0).get("convertibleType").is_none());
        let before = save(&core, "hwpx");
        let mut edits = payload(&core, 0, "line");
        edits["series"][0]["values"][0] = json!("7.25");
        for dry in [true, false] {
            edits["dryRun"] = json!(dry);
            let rejected = submit(&mut core, 0, edits.clone());
            assert_eq!(rejected["invalid"][0]["reason"], "unsupportedChartType");
            assert!(save(&core, "hwpx") == before);
        }
    }
}

#[test]
fn point_and_legend_follow_the_series_marker_setting() {
    let mut core = open(TYPES[1].1, "hwpx");
    let edits = payload(&core, 0, "line");
    assert_eq!(submit(&mut core, 0, edits)["ok"], true);
    let svg = core.render_page_svg_native(0).unwrap();
    assert!(svg.contains("hwp-chart-legend"));
    assert!(!svg.contains("hwp-chart-marker"));
    assert!(!svg.contains("hwp-legend-glyph"));
    for name in ["라인/표식이있는꺽은선형", "라인/표식이있는누적꺽은선형"] {
        let marked = open(name, "hwpx");
        let svg = marked.render_page_svg_native(0).unwrap();
        let data = read(&marked, 0);
        let series = data["series"].as_array().unwrap();
        let points: usize = series
            .iter()
            .map(|s| s["values"].as_array().unwrap().len())
            .sum();
        assert!(points > 0);
        assert_eq!(svg.matches("hwp-chart-marker").count(), points);
        assert_eq!(svg.matches("hwp-legend-glyph").count(), series.len());
    }
}

#[test]
fn type_change_preserves_sparse_point_addresses_and_formulas() {
    use rhwp::document_core::queries::chart_extract::{nested_chart_xml, zip_chart_xml};
    use rhwp::serializer::ole_container::replace_ole_stream;
    // 같은 표본의 1번 점만 두 캐시에서 비운다. 남은 점의 idx는 바꾸지 않는다.
    let mut core = open(TYPES[0].1, "hwpx");
    let chart = &collect_charts(core.document())[0];
    let sparse = |xml: Vec<u8>| {
        let text = String::from_utf8(xml).unwrap();
        let point = r#"<c:pt idx="1"><c:v>2.5</c:v></c:pt>"#;
        assert!(text.contains(point));
        text.replacen(point, "", 1).into_bytes()
    };
    let part = sparse(zip_chart_xml(core.document(), chart).unwrap());
    let nested = sparse(nested_chart_xml(core.document(), chart).unwrap());
    let bin = &mut core.document_mut().bin_data_content;
    bin[chart.zip_part.unwrap()].data = part.into();
    let ole = &mut bin[chart.nested_copy.unwrap()];
    let bytes = replace_ole_stream(&ole.data.load(), "OOXMLChartContents", &nested).unwrap();
    ole.data = bytes.into();

    let original = read(&core, 0);
    assert_eq!(
        original["series"][0]["values"],
        json!(["4.3", "", "3.5", "4.5"])
    );
    let edits = payload(&core, 0, "line");
    let response = submit(&mut core, 0, edits);
    assert_eq!(response["ok"], true, "{response}");
    let reopened = DocumentCore::from_bytes(&save(&core, "hwpx")).unwrap();
    check_chart(&read(&reopened, 0), &original, "line");
    let chart = &collect_charts(reopened.document())[0];
    for xml in [
        zip_chart_xml(reopened.document(), chart).unwrap(),
        nested_chart_xml(reopened.document(), chart).unwrap(),
    ] {
        let text = String::from_utf8(xml).unwrap();
        assert!(text.contains("<c:f>Sheet1!$B$2:$B$5</c:f>"));
        assert!(text.contains(r#"<c:pt idx="0"><c:v>4.3</c:v></c:pt><c:pt idx="2">"#));
    }
}
