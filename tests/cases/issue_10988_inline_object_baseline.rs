//! 검사 유형: 고정형. 수식과 표·그림·도형이 한 줄에 있을 때 글의 기준선과 개체의 자리를 본다.
//! 주석 갱신 2026-12-27T00:00:00+09:00. 새 파일.
//! 기대값은 같은 편집을 저장해 한글 2024로 인쇄한 PDF에서 쟀다(px, 96dpi). 근거 문서는
//! `samples/inline-object-baseline`과 `pdf/inline-object-baseline`이다. Native와 WASM 모두 0.6px
//! 안에 든다. 수정 전에는 분수가 가장 높은 줄이 한글보다 많게는 3.9px 위에 놓이고, 낮은 표는
//! 글보다 2.6px 아래로 내려갔다.

use rhwp::wasm_api::HwpDocument;

const PNG: &[u8] = include_bytes!("../../assets/logo/logo-16.png");
const SAMPLE: &[u8] =
    include_bytes!("../../samples/inline-object-baseline/inline-object-baseline.hwp");

/// 문단마다 넣는 것: 이름, 수식과 글자 크기, 개체와 높이, 한글의 글 기준선, 개체의 윗선.
type Row = (
    &'static str,
    Option<(&'static str, u32)>,
    Option<(&'static str, u32)>,
    f64,
    Option<f64>,
);
const FRACTION: Option<(&str, u32)> = Some(("a over b", 1000));
const ROWS: [Row; 9] = [
    (
        "분수와 낮은 표",
        FRACTION,
        Some(("표", 1000)),
        153.4,
        Some(135.9),
    ),
    (
        "분수와 표",
        FRACTION,
        Some(("표", 1500)),
        193.8,
        Some(173.9),
    ),
    (
        "분수와 높은 표",
        FRACTION,
        Some(("표", 3000)),
        248.8,
        Some(211.9),
    ),
    (
        "큰 분수와 표",
        Some(("a over b", 2000)),
        Some(("표", 2000)),
        304.7,
        Some(279.1),
    ),
    (
        "근호와 표",
        Some(("sqrt {a over b} + sum _{i=1} ^{n} x", 1200)),
        Some(("표", 1500)),
        374.6,
        Some(354.6),
    ),
    ("분수와 그림", FRACTION, Some(("그림", 2100)), 413.4, None),
    (
        "분수와 도형",
        FRACTION,
        Some(("도형", 2100)),
        451.5,
        Some(427.2),
    ),
    ("분수만", FRACTION, None, 485.9, None),
    ("표만", None, Some(("표", 1800)), 531.0, Some(507.0)),
];

fn text(name: &str) -> String {
    format!("가나다라 {name} 마바사")
}

fn insert(doc: &mut HwpDocument, para: usize, row: &Row) {
    if let Some((script, size)) = row.1 {
        doc.insert_equation_native(0, para, 4, script, size, 0)
            .unwrap();
    }
    let Some((kind, height)) = row.2 else { return };
    let back = if row.1.is_some() { 1 } else { 2 };
    let at = text(row.0).chars().count() - back;
    match kind {
        "표" => {
            doc.create_table_ex_native(0, para, at, 1, 1, true, Some(&[6000]), Some(&[height]))
                .unwrap();
        }
        "그림" => {
            let result = doc
                .insert_picture_native(
                    0,
                    para,
                    at,
                    &[],
                    PNG,
                    6000,
                    height,
                    16,
                    16,
                    "png",
                    "",
                    None,
                    None,
                )
                .unwrap();
            let result: serde_json::Value = serde_json::from_str(&result).unwrap();
            let index = result["controlIdx"].as_u64().unwrap() as usize;
            doc.set_picture_properties_native(0, para, index, r#"{"treatAsChar":true}"#)
                .unwrap();
        }
        _ => {
            doc.create_shape_control_native(
                0,
                para,
                at,
                6000,
                height,
                0,
                0,
                true,
                "TopAndBottom",
                "rectangle",
                false,
                false,
                &[],
            )
            .unwrap();
        }
    }
}

fn edited() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    for (para, row) in ROWS.iter().enumerate() {
        if para > 0 {
            let end = text(ROWS[para - 1].0).chars().count();
            doc.split_paragraph_native(0, para - 1, end, None).unwrap();
        }
        doc.insert_text_native(0, para, 0, &text(row.0)).unwrap();
    }
    for (para, row) in ROWS.iter().enumerate() {
        insert(&mut doc, para, row);
    }
    doc
}

/// 글이 그려진 기준선. 문단마다 하나씩, 위에서부터.
fn baselines(doc: &HwpDocument) -> Vec<f64> {
    let svg = doc.render_page_svg_native(0).unwrap();
    let mut lines: Vec<f64> = svg
        .split("<text ")
        .skip(1)
        .filter(|node| {
            let body = node.split_once('>').unwrap().1;
            body.starts_with('가')
        })
        .map(|node| {
            let y = node.split_once(" y=\"").unwrap().1;
            y.split_once('"').unwrap().0.parse().unwrap()
        })
        .collect();
    lines.sort_by(f64::total_cmp);
    lines
}

fn object_top(doc: &HwpDocument, para: usize, kind: &str) -> f64 {
    let kind = if kind == "표" { "table" } else { "shape" };
    let layout = doc.get_page_control_layout_native(0).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|control| control["paraIdx"] == para && control["type"] == kind)
        .unwrap()["y"]
        .as_f64()
        .unwrap()
}

fn check(doc: &HwpDocument, when: &str) {
    let lines = baselines(doc);
    assert_eq!(lines.len(), ROWS.len(), "{when}: 글줄 수");
    for (para, (name, _, object, baseline, top)) in ROWS.iter().enumerate() {
        let gap = lines[para] - baseline;
        assert!(gap.abs() <= 0.7, "{when} {name}: 기준선이 {gap:+.1}px");
        if let (Some((kind, _)), Some(top)) = (object, top) {
            let gap = object_top(doc, para, kind) - top;
            assert!(gap.abs() <= 0.7, "{when} {name}: 개체가 {gap:+.1}px");
        }
    }
}

#[test]
fn the_object_rising_highest_sets_the_line_baseline() {
    let doc = edited();
    check(&doc, "편집");
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    check(&hwp, "HWP");
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    check(&hwpx, "HWPX");
    check(&HwpDocument::from_bytes(SAMPLE).unwrap(), "비교 문서");
}

/// 저장해 연 문서에서 글자를 입력해 줄을 다시 짜도 자리가 같다.
#[test]
fn typing_in_a_reopened_document_keeps_the_baseline() {
    let mut doc = HwpDocument::from_bytes(SAMPLE).unwrap();
    for (para, row) in ROWS.iter().enumerate() {
        let end = text(row.0).chars().count();
        doc.insert_text_native(0, para, end, "아").unwrap();
    }
    check(&doc, "입력한 뒤");
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    check(&hwp, "입력해 저장한 뒤");
}
