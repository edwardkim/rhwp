//! 관계형(막대 길이 비율·레이블 값): 서식 문자열로 저장된 `c:numLit` 값과 값축 표시 단위.
//! 주석 갱신 2026-12-13 18:36:25 KST (직전 변경 533d14af424 2026-12-13 15:50:27 +0900)
//! 한컴 2020 독립 Print와 96 DPI로 렌더링한 2px 실루엣 원값을 비교했다.
//! - 156793437 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 18:23 KST Native Skia 2쪽 98.61%, 전체 9쪽 최저 98.61%.
//!   `mydocs/pr/assets/customs-aeo-chart-numlit/head/native/437_silhouette.tsv`
//!   2026-12-13 18:31 KST fresh WASM Canvas2D 2쪽 98.55%, 전체 9쪽 최저 98.55%.
//!   `mydocs/pr/assets/customs-aeo-chart-numlit/head/wasm/437_silhouette.tsv`
//!
//! 관세청 보도자료(korea.kr 2026-12-11 게시) 2쪽의 두 OOXML 차트는 값을 `c:numLit` 에
//! 서식이 입혀진 문자열로 저장한다. 예: `<c:v xml:space="preserve"> 254,267,546</c:v>`.
//! 앞뒤 공백과 천 단위 쉼표 때문에 평문 해석이 실패해 수정 전 rhwp 는 모든 값을 0 으로 읽었고,
//! 두 차트 모두 막대가 사라졌다. 값축의 `c:dispUnits/c:builtInUnit val="hundredMillions"` 도
//! 무시해, 축 최댓값 `500000000` 이 그대로 눈금 라벨로 그려졌다.
//!
//! 한컴 2020 독립 Print와 배포처의 한컴 2022 PDF 모두 왼쪽 차트는 0~30 축(간격 5)에
//! 막대 2.5/9.2/26.2/10.8, 오른쪽 누적 차트는 0~5 축(간격 0.5)에 수입 1.5 · 수출 2.2 ·
//! 수출입 5.0이다. 왼쪽에는 범주 두 개가, 오른쪽에는 한 개가 세로쓰기로 남는다.
//!
//! 오른쪽 차트의 레이블은 점별 `c:dLbl` 이 `numFmt="0.0_);[빨강](0.0)"`·`showSerName=1`·
//! 구분자 " " 를 지정하므로 한컴은 "수입 1.5" 처럼 계열 이름과 서식 값을 함께 쓴다. 두 차트
//! 모두 `c:legend` 요소가 없고 기준 PDF 에도 범례가 없다.
//!
//! - `samples/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart.hwpx`
//!   (SHA-256 `b183614909dc3ea163674955281f2995a3892bf76990644a29404da3a9847b52`) ↔
//!   `pdf/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart-2020.pdf` (9쪽).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::ooxml_chart::{
    parser::parse_chart_xml, renderer::render_chart_svg, AxisKind, AxisPos, BarGrouping,
    DataLabelPoint, OoxmlAxis, OoxmlChart, OoxmlChartType, OoxmlSeries,
};
use rhwp::DocumentCore;

const INPUT: &[u8] = include_bytes!(
    "../../samples/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart.hwpx"
);

/// 원본 `c:numLit` 값(원) — 왼쪽 차트 `중소/중견/대기업/전체`.
const SIZE_VALUES: [f64; 4] = [
    254_267_546.0,
    921_201_534.0,
    2_619_765_727.0,
    1_080_903_403.0,
];

fn charts(svg: &roxmltree::Document<'_>) -> Vec<roxmltree::NodeId> {
    svg.descendants()
        .filter(|n| n.has_tag_name("g") && n.attribute("class") == Some("hwp-ooxml-chart"))
        .map(|n| n.id())
        .collect()
}

fn texts(svg: &roxmltree::Document<'_>, chart: roxmltree::NodeId) -> Vec<String> {
    svg.get_node(chart)
        .unwrap()
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .filter_map(|n| n.text().map(str::to_string))
        .collect()
}

fn tick_labels(texts: &[String]) -> Vec<f64> {
    texts
        .iter()
        .filter_map(|t| t.parse::<f64>().ok())
        .collect::<Vec<_>>()
}

#[test]
fn formatted_numlit_values_and_display_units_draw_scaled_bars() {
    let core = DocumentCore::from_bytes(INPUT).expect("원본 배치");
    let svg = core.render_page_svg_native(1).expect("2쪽 SVG");
    let doc = roxmltree::Document::parse(&svg).expect("SVG XML");
    let ids = charts(&doc);
    assert_eq!(ids.len(), 2, "2쪽 차트 두 개");

    // 왼쪽 묶은 가로 막대: 막대 길이 비율이 원본 값 비율과 같다 (0 으로 읽으면 길이 0).
    let left = doc.get_node(ids[0]).unwrap();
    let widths: Vec<f64> = left
        .descendants()
        .filter(|n| {
            n.has_tag_name("rect")
                && n.attribute("class").is_none()
                && n.attribute("fill") == Some("#6183d7")
        })
        .map(|n| n.attribute("width").unwrap().parse().unwrap())
        .collect();
    assert_eq!(widths.len(), SIZE_VALUES.len(), "막대 네 개: {widths:?}");
    for (w, v) in widths.iter().zip(SIZE_VALUES) {
        let expected = widths[0] * v / SIZE_VALUES[0];
        assert!(
            widths[0] > 1.0 && (w - expected).abs() <= expected * 0.01,
            "막대 길이 {widths:?} 가 값 비율 {SIZE_VALUES:?} 과 다르다"
        );
    }
    let left_texts = texts(&doc, ids[0]);
    assert_eq!(tick_labels(&left_texts), [0., 5., 10., 15., 20., 25., 30.]);
    let visible: Vec<_> = left_texts
        .iter()
        .map(String::as_str)
        .filter(|t| ["중소(136)", "중견(102)", "대기업(86)", "전체(324)"].contains(t))
        .collect();
    assert_eq!(visible, ["중소(136)", "대기업(86)"]);

    // 오른쪽 누적 가로 막대: 값축 max=500000000 은 억 단위로 5, 데이터 레이블도 억 단위.
    let right_texts = texts(&doc, ids[1]);
    assert_eq!(
        tick_labels(&right_texts),
        [0., 0.5, 1., 1.5, 2., 2.5, 3., 3.5, 4., 4.5, 5.]
    );
    assert!(!right_texts.iter().any(|t| t == "개별부문"));
    let vertical: Vec<_> = doc
        .get_node(ids[1])
        .unwrap()
        .descendants()
        .filter(|n| n.has_tag_name("text") && n.attribute("writing-mode") == Some("vertical-rl"))
        .filter_map(|n| n.text())
        .collect();
    assert_eq!(vertical, ["동시취득"]);
    for t in left_texts.iter().chain(&right_texts) {
        assert!(
            !(t.len() >= 7 && t.bytes().all(|b| b.is_ascii_digit())),
            "원 단위 숫자가 라벨로 남았다: {t}"
        );
    }
    let labels: Vec<String> = doc
        .get_node(ids[1])
        .unwrap()
        .descendants()
        .filter(|n| n.attribute("class") == Some("hwp-chart-data-label"))
        .filter_map(|n| n.text().map(str::to_string))
        .collect();
    let mut sorted = labels.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        ["수입 1.5", "수출 2.2", "수출입 5.0"],
        "점별 레이블 서식·계열 이름: {labels:?}"
    );

    // `c:legend` 가 없는 두 차트는 범례를 그리지 않는다 (기준 PDF 도 범례 없음).
    for id in &ids {
        let keys = doc
            .get_node(*id)
            .unwrap()
            .descendants()
            .filter(|n| n.attribute("class") == Some("hwp-chart-legend-key"))
            .count();
        assert_eq!(keys, 0, "c:legend 없는 차트에 범례 키");
    }
}

// 원본의 차트 속성을 분리한 합성 입력으로 개별 조건과 반례를 검증한다.

#[test]
fn test_parse_legend_element_presence() {
    // c:legend 가 없는 chartSpace 는 범례 없음으로 기록한다 (한컴은 범례를 그리지 않는다).
    let absent = parse_chart_xml(FORMATTED_NUMLIT_XML.as_bytes()).expect("parse OK");
    assert!(absent.legend_absent);
    let present = parse_chart_xml(
        FORMATTED_NUMLIT_XML
            .replace("</c:plotArea>", "</c:plotArea><c:legend/>")
            .as_bytes(),
    )
    .expect("parse OK");
    assert!(!present.legend_absent);
    assert!(
        !OoxmlChart::default().legend_absent,
        "직접 구성한 모델은 범례 유지"
    );
}

#[test]
fn test_parse_point_data_label_overrides_series() {
    // 관세청 AEO 보도자료 chart2.xml 의 점별 레이블: 서식·계열 이름·공백 구분자는 idx=1 점에만.
    let xml = r#"<?xml version="1.0"?><c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart>
<c:plotArea><c:barChart><c:barDir val="bar"/><c:grouping val="stacked"/><c:ser>
  <c:tx><c:v>수입</c:v></c:tx>
  <c:dLbls><c:dLbl><c:idx val="1"/><c:numFmt formatCode="0.0_);[빨강](0.0)" sourceLinked="0"/>
    <c:dLblPos val="ctr"/><c:showVal val="1"/><c:showSerName val="1"/>
    <c:separator xml:space="preserve"> </c:separator></c:dLbl>
    <c:delete val="0"/><c:dLblPos val="ctr"/><c:showVal val="0"/><c:showSerName val="0"/></c:dLbls>
  <c:val><c:numLit><c:formatCode>General</c:formatCode>
    <c:pt idx="0"><c:v/></c:pt><c:pt idx="1"><c:v>153,176,344 </c:v></c:pt></c:numLit></c:val>
</c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let c = parse_chart_xml(xml.as_bytes()).expect("parse OK");
    let ser = &c.series[0];
    assert_eq!(ser.name, "수입");
    assert!(
        !ser.show_values,
        "점별 showVal 은 계열 전체로 올리지 않는다"
    );
    assert!(!ser.data_label_show_series_name);
    assert_eq!(ser.format_code.as_deref(), Some("General"));
    assert_eq!(
        ser.data_label_points,
        vec![DataLabelPoint {
            index: 1,
            deleted: false,
            show_value: Some(true),
            show_series_name: Some(true),
            format_code: Some("0.0_);[빨강](0.0)".into()),
            separator: Some(" ".into()),
        }]
    );
}

// --- 서식 문자열로 저장된 numLit 값 + 표시 단위 (관세청 AEO 보도자료 실측) ---

/// 한컴 저장 실태 미러: `c:numLit` 의 `c:v` 에 앞뒤 공백·천 단위 쉼표가 든 문자열,
/// 값축은 `hundredMillions` 표시 단위.
const FORMATTED_NUMLIT_XML: &str = r#"<?xml version="1.0"?>
<c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart><c:plotArea>
<c:barChart><c:barDir val="bar"/><c:grouping val="clustered"/>
<c:ser><c:idx val="0"/><c:order val="0"/>
  <c:tx><c:v>혜택</c:v></c:tx>
  <c:cat><c:strLit><c:ptCount val="2"/>
    <c:pt idx="0"><c:v>중소(136)</c:v></c:pt><c:pt idx="1"><c:v>대기업(86)</c:v></c:pt>
  </c:strLit></c:cat>
  <c:val><c:numLit><c:formatCode>General</c:formatCode><c:ptCount val="3"/>
    <c:pt idx="0"><c:v xml:space="preserve"> 254,267,546</c:v></c:pt>
    <c:pt idx="1"><c:v xml:space="preserve">2,619,765,727 </c:v></c:pt>
    <c:pt idx="2"><c:v>-1,080.5</c:v></c:pt>
  </c:numLit></c:val>
</c:ser>
<c:axId val="1"/><c:axId val="2"/></c:barChart>
<c:catAx><c:axId val="1"/><c:axPos val="l"/><c:crossAx val="2"/></c:catAx>
<c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/><c:max val="500000000"/></c:scaling>
  <c:axPos val="b"/><c:crossAx val="1"/>
  <c:dispUnits><c:builtInUnit val="hundredMillions"/></c:dispUnits></c:valAx>
</c:plotArea></c:chart></c:chartSpace>"#;

#[test]
fn test_parse_formatted_numlit_values() {
    let c = parse_chart_xml(FORMATTED_NUMLIT_XML.as_bytes()).expect("parse OK");
    assert_eq!(c.series.len(), 1);
    assert_eq!(
        c.series[0].values,
        vec![254_267_546.0, 2_619_765_727.0, -1080.5]
    );
}

#[test]
fn test_parse_display_unit() {
    let c = parse_chart_xml(FORMATTED_NUMLIT_XML.as_bytes()).expect("parse OK");
    let val_ax = c
        .axes
        .iter()
        .find(|a| a.kind == AxisKind::Value)
        .expect("값축");
    assert_eq!(val_ax.display_unit, Some(1e8));
    assert_eq!(val_ax.maximum, Some(500_000_000.0));
}

#[test]
fn test_parse_cached_number_grouping_only() {
    // 잘못된 묶음과 숫자가 아닌 값은 공개 파서에서 해당 점의 값을 0으로 유지한다.
    for (raw, expected) in [
        (" 12.5 ", 12.5),
        ("1,234,567", 1_234_567.0),
        ("+1,000.25", 1000.25),
        ("1,5", 0.0),
        ("12,34,567", 0.0),
        ("abc", 0.0),
        ("", 0.0),
    ] {
        let xml = FORMATTED_NUMLIT_XML.replace(" 254,267,546", raw);
        let chart = parse_chart_xml(xml.as_bytes()).expect("numLit 파싱");
        assert_eq!(
            chart.series[0].values,
            [expected, 2_619_765_727.0, -1080.5],
            "{raw:?}"
        );
    }
}

/// 값축 표시 단위(`hundredMillions`)는 눈금 라벨·데이터 레이블을 1e8 로 나눠 그린다.
#[test]
fn test_display_unit_scales_axis_and_labels() {
    let chart = OoxmlChart {
        chart_type: OoxmlChartType::Bar,
        series: vec![OoxmlSeries {
            name: "수입".into(),
            values: vec![153_176_344.0],
            series_type: OoxmlChartType::Bar,
            show_values: true,
            ..Default::default()
        }],
        categories: vec!["동시취득".into()],
        // 데이터 레이블은 누적 막대 경로가 그린다 (한컴 원본 차트도 stacked).
        grouping: BarGrouping::Stacked,
        axes: vec![
            OoxmlAxis {
                kind: AxisKind::Category,
                pos: AxisPos::Left,
                ..Default::default()
            },
            OoxmlAxis {
                kind: AxisKind::Value,
                pos: AxisPos::Bottom,
                major_gridlines: true,
                maximum: Some(500_000_000.0),
                display_unit: Some(1e8),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 200.0);
    assert!(
        !svg.contains("100000000"),
        "원값 눈금 라벨이 남으면 안 됨: {svg}"
    );
    assert!(svg.contains(">5</text>"), "축 최대 5(=5억/1억) 라벨: {svg}");
    assert!(
        svg.contains(">1.53</text>"),
        "데이터 레이블은 나눈 값: {svg}"
    );

    // 단위가 없으면 종전대로 원값을 그린다.
    let mut raw = chart.clone();
    raw.axes[1].display_unit = None;
    let raw_svg = render_chart_svg(&raw, 0.0, 0.0, 400.0, 200.0);
    assert!(raw_svg.contains("153176344"));
}

fn numeric_labels(svg: &str) -> Vec<f64> {
    let doc = roxmltree::Document::parse(svg).expect("차트 SVG");
    tick_labels(&texts(&doc, doc.root_element().id()))
}

fn horizontal_chart_with_axes(category: &str, value: &str) -> OoxmlChart {
    let xml = format!(
        r#"<c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart><c:plotArea>
          <c:barChart><c:barDir val="bar"/><c:ser>
            <c:cat><c:strLit><c:pt idx="0"><c:v>첫째항목</c:v></c:pt><c:pt idx="1"><c:v>둘째항목</c:v></c:pt>
            <c:pt idx="2"><c:v>셋째항목</c:v></c:pt><c:pt idx="3"><c:v>넷째항목</c:v></c:pt></c:strLit></c:cat>
            <c:val><c:numLit><c:pt idx="0"><c:v>1200</c:v></c:pt><c:pt idx="1"><c:v>3700</c:v></c:pt>
            <c:pt idx="2"><c:v>2400</c:v></c:pt><c:pt idx="3"><c:v>4800</c:v></c:pt></c:numLit></c:val>
          </c:ser></c:barChart>
          <c:catAx><c:axPos val="l"/>{category}</c:catAx>
          <c:valAx><c:scaling><c:max val="5000"/></c:scaling><c:axPos val="b"/>{value}
            <c:dispUnits><c:builtInUnit val="thousands"/></c:dispUnits></c:valAx>
        </c:plotArea></c:chart></c:chartSpace>"#
    );
    parse_chart_xml(xml.as_bytes()).unwrap()
}

#[test]
fn horizontal_fixed_bounds_fit_ticks_to_label_width() {
    let chart = horizontal_chart_with_axes("", "");
    let wide = numeric_labels(&render_chart_svg(&chart, 0.0, 0.0, 440.0, 180.0));
    let narrow = numeric_labels(&render_chart_svg(&chart, 0.0, 0.0, 230.0, 180.0));
    assert_eq!(wide, (0..=10).map(|i| i as f64 / 2.0).collect::<Vec<_>>());
    assert_eq!(narrow, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
}

#[test]
fn horizontal_stored_major_unit_uses_display_units_and_stays_in_bounds() {
    let chart = horizontal_chart_with_axes("", r#"<c:majorUnit val="1800"/>"#);
    let labels = numeric_labels(&render_chart_svg(&chart, 0.0, 0.0, 440.0, 180.0));
    assert_eq!(labels, [0.0, 1.8, 3.6]);
}

#[test]
fn horizontal_unusable_major_units_fall_back_to_automatic_ticks() {
    let render = |value: &str| {
        let chart = horizontal_chart_with_axes("", value);
        numeric_labels(&render_chart_svg(&chart, 0.0, 0.0, 440.0, 180.0))
    };
    let automatic = render("");
    for value in ["0", "-1", "NaN", "inf", "1e-310"] {
        assert_eq!(
            render(&format!(r#"<c:majorUnit val="{value}"/>"#)),
            automatic
        );
    }
}

#[test]
fn horizontal_dense_categories_keep_bars_and_ticks() {
    let chart = horizontal_chart_with_axes("", "");
    let short = render_chart_svg(&chart, 0.0, 0.0, 440.0, 100.0);
    let tall = render_chart_svg(&chart, 0.0, 0.0, 440.0, 260.0);
    let labels = |svg: &str| {
        chart
            .categories
            .iter()
            .filter(|name| svg.contains(name.as_str()))
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(&short), [&chart.categories[0], &chart.categories[2]]);
    assert_eq!(labels(&tall).len(), 4);
    assert_eq!(short.matches("#6183d7").count(), 4);
    assert_eq!(
        short.matches("hwp-chart-tick").count(),
        tall.matches("hwp-chart-tick").count()
    );
}

#[test]
fn horizontal_east_asian_category_uses_axis_text_properties() {
    let chart = horizontal_chart_with_axes(
        r#"<c:txPr><a:bodyPr vert="eaVert"/><a:p><a:pPr><a:defRPr sz="800"/></a:pPr></a:p></c:txPr>"#,
        "",
    );
    let short = render_chart_svg(&chart, 0.0, 0.0, 440.0, 160.0);
    let tall = render_chart_svg(&chart, 0.0, 0.0, 440.0, 320.0);
    assert_eq!(short.matches(r#"writing-mode="vertical-rl""#).count(), 2);
    assert_eq!(short.matches(r#"font-size="10.67""#).count(), 2);
    assert!(short.contains(">첫째항목</text>") && short.contains(">셋째항목</text>"));
    assert_eq!(tall.matches(r#"writing-mode="vertical-rl""#).count(), 4);
}

/// 점별 레이블의 서식·계열 이름(관세청 AEO 보도자료 한컴 출력 "수입 1.5")과 `c:legend` 부재.
#[test]
fn test_point_data_label_format_series_name_and_absent_legend() {
    let point = |index| DataLabelPoint {
        index,
        show_value: Some(true),
        show_series_name: Some(true),
        format_code: Some("0.0_);[빨강](0.0)".into()),
        separator: Some(" ".into()),
        ..Default::default()
    };
    let series = |name: &str, values: Vec<f64>, index| OoxmlSeries {
        name: name.into(),
        values,
        series_type: OoxmlChartType::Bar,
        show_values: true,
        format_code: Some("General".into()),
        data_label_position: Some("ctr".into()),
        data_label_points: vec![point(index)],
        ..Default::default()
    };
    let chart = OoxmlChart {
        chart_type: OoxmlChartType::Bar,
        grouping: BarGrouping::Stacked,
        series: vec![
            series("수입", vec![0.0, 1.53176344], 1),
            series("수출입", vec![5.01604001, 0.0], 0),
        ],
        categories: vec!["동시취득".into(), "개별부문".into()],
        legend_absent: true,
        ..Default::default()
    };
    let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 200.0);
    assert!(svg.contains(">수입 1.5</text>"), "{svg}");
    assert!(svg.contains(">수출입 5.0</text>"), "{svg}");
    assert!(
        svg.contains("text-anchor=\"middle\">수입 1.5<"),
        "ctr 은 가운데 정렬: {svg}"
    );
    assert!(
        !svg.contains("hwp-chart-legend-key"),
        "c:legend 없음 → 범례 없음: {svg}"
    );

    // 점별 설정이 없는 점·계열은 종전 표기, c:legend 가 있던 차트는 범례 유지.
    let mut plain = chart.clone();
    plain.legend_absent = false;
    for ser in &mut plain.series {
        ser.data_label_points.clear();
    }
    let plain_svg = render_chart_svg(&plain, 0.0, 0.0, 400.0, 200.0);
    assert!(plain_svg.contains(">1.53</text>"), "{plain_svg}");
    assert!(plain_svg.contains("hwp-chart-legend-key"), "{plain_svg}");
}

#[test]
fn test_format_number_code_sections() {
    // 일반·날짜 서식은 계열의 0%로 되돌아간다. 나머지는 계열에 별도의
    // 숫자 서식을 주지 않아 레이블 자체의 백분율·반올림 처리를 판별한다.
    let code = "0.0_);[빨강](0.0)";
    for (value, format, expected) in [
        (1.53176344, code, "1.5"),
        (-2.0, code, "(2.0)"),
        (1234.5, "#,##0.00", "1,234.50"),
        (0.257, "0%", "26%"),
        (3.25, "0.0", "3.3"),
        (7.0, "General", "700%"),
        (7.0, "yyyy-mm-dd", "700%"),
    ] {
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Bar,
            grouping: BarGrouping::Stacked,
            series: vec![OoxmlSeries {
                series_type: OoxmlChartType::Bar,
                values: vec![value],
                show_values: true,
                format_code: matches!(format, "General" | "yyyy-mm-dd").then(|| "0%".into()),
                data_label_format_code: Some(format.into()),
                ..Default::default()
            }],
            categories: vec!["항목".into()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 200.0);
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let labels: Vec<_> = doc
            .descendants()
            .filter(|n| n.attribute("class") == Some("hwp-chart-data-label"))
            .filter_map(|n| n.text())
            .collect();
        assert_eq!(labels, [expected], "{value} / {format}");
    }
}
