//! 관계형과 고정형 검사 — #6624 OOXML 차트 자동 레이아웃과 기본 서식.
//! 주석 갱신 2026-11-29T05:53:36+09:00. 직전 변경 2026-10-27T12:57:13+09:00, b4003b826224035de947cd634c4f18ad4fce2a24.
//! 2026-11-29 독립 한컴 Print와 96 DPI·2px raw 실루엣으로 묶은 세로 막대형 전 1쪽을 비교했다.
//! 한컴 2020 기준 Native 99.58% / fresh WASM 97.94%, 2022 기준 99.56% / 97.93%로 각 경로의 전쪽 최저값이다.
//! TSV와 확대 비교는 mydocs/pr/assets/issue7445/subissue-completion/8044/6624/에 보존한다.
//!
//! 차트 XML 에는 글꼴 크기가 `c:chartSpace/c:txPr` 의 10pt 하나뿐이고 제목 크기·계열 선
//! 굵기·배치(`c:manualLayout`)는 없다. 한/글은 그 자리를 기본 서식으로 채운다: 제목 14pt
//! 검정, 라벨 10pt 검정, 격자·축선 #8c8c8c 1px, 계열 선 2.25pt. 제목의 잉크 하단과
//! SVG 기준선을 구분하고 제목 줄의 논리 범위로 프레임·플롯과의 순서를 검사한다.
//! 이 파일은 표본 문서의 1쪽 SVG 에서 그 서식이 실제로 나오는지 본다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::ooxml_chart::renderer::render_chart_svg;
use rhwp::ooxml_chart::{
    AxisKind, AxisPos, BarGrouping, LegendPos, LineSpec, OoxmlChart, OoxmlChartType, OoxmlSeries,
    TickMark,
};

fn page0_svg(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let doc = rhwp::wasm_api::HwpDocument::from_bytes(&bytes)
        .unwrap_or_else(|e| panic!("parse {rel}: {e:?}"));
    doc.render_page_svg(0)
        .unwrap_or_else(|e| panic!("render {rel}: {e:?}"))
}

fn chart_group(svg: &str) -> &str {
    let i = svg
        .find("<g class=\"hwp-ooxml-chart\">")
        .expect("OOXML 차트 그룹");
    &svg[i..]
}

/// `pat` 바로 뒤의 숫자.
fn num_after(s: &str, pat: &str) -> f64 {
    let i = s.find(pat).unwrap_or_else(|| panic!("{pat} 없음")) + pat.len();
    let rest = &s[i..];
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(rest.len());
    rest[..end]
        .parse()
        .unwrap_or_else(|_| panic!("{pat} 뒤 숫자 아님: {rest:.20}"))
}

fn title_line_bounds(title: &str) -> (f64, f64) {
    let anchor = num_after(title, " y=\"");
    let em = num_after(title, " font-size=\"");
    // SVG 상단 앵커와 기본 문자 기준선을 같은 논리 범위로 환산한다.
    if title.contains("dominant-baseline=\"text-before-edge\"") {
        (anchor, anchor + em)
    } else {
        (anchor - em, anchor)
    }
}

#[test]
fn clustered_column_uses_hancom_default_typography_and_axis() {
    let svg = page0_svg("samples/chart/세로막대형/묶은세로막대형.hwp");
    let g = chart_group(&svg);
    // 차트 XML 기본 글꼴 sz=1000 → 라벨 13.33px 검정. 제목은 sz 없음 → 14pt.
    assert!(g.contains("class=\"hwp-chart-title\""), "제목");
    assert!(g.contains("font-size=\"18.67\""), "제목 14pt");
    assert!(
        g.contains("font-size=\"13.33\" fill=\"#000000\""),
        "라벨 10pt 검정"
    );
    assert!(
        !g.contains("fill=\"#666\"") && !g.contains("fill=\"#333\""),
        "옛 회색 글자 잔존"
    );
    assert!(g.contains("class=\"hwp-chart-axis\""), "축선");
    assert!(
        g.contains("stroke=\"#8c8c8c\" stroke-width=\"1\""),
        "격자·축선 #8c8c8c 1px"
    );
    assert!(!g.contains("stroke=\"#e8e8e8\""), "옛 연회색 격자 잔존");

    // 제목 줄과 축은 같은 프레임 안에서 겹치지 않는다.
    let frame_y = num_after(g, " y=\"");
    let frame_h = num_after(g, " height=\"");
    let title = tag_after(g, "class=\"hwp-chart-title\"");
    let (title_top, title_bottom) = title_line_bounds(title);
    let axis = &g[g.find("class=\"hwp-chart-axis\"").unwrap()..];
    let plot_top = num_after(axis, " y1=\"");
    let plot_bottom = num_after(axis, " y2=\"");
    assert!(
        frame_y < title_top
            && title_bottom < plot_top
            && plot_top < plot_bottom
            && plot_bottom < frame_y + frame_h,
        "프레임 안 제목·플롯의 순서와 비겹침"
    );
}

#[test]
fn line_series_default_width_is_office_2_25pt() {
    // 계열 spPr 에 a:ln w 가 없다 → Office 기본 2.25pt = 3px (한/글 실측 3px).
    let svg = page0_svg("samples/chart/라인/꺽은선형.hwp");
    let g = chart_group(&svg);
    let series_paths: Vec<&str> = g
        .split("<path d=\"M")
        .skip(1)
        .map(|p| &p[..p.find("/>").expect("path 닫힘")])
        .filter(|p| p.contains("fill=\"none\""))
        .collect();
    assert_eq!(series_paths.len(), 3, "계열 3");
    for p in series_paths {
        assert!(
            p.contains("stroke-width=\"3.00\""),
            "계열 선 3px 아님: {p:.80}"
        );
    }
}

#[test]
fn pie_fills_plot_region_like_hancom() {
    // 한/글 실측 2차원원형: 프레임 252.5 에 지름 183(0.725), 중심 y 146(0.578).
    let svg = page0_svg("samples/chart/원형/2차원원형.hwp");
    let g = chart_group(&svg);
    let frame_y = num_after(g, " y=\"");
    let frame_h = num_after(g, " height=\"");
    let r = num_after(g, " A");
    let first = &g[g.find("<path d=\"M").unwrap()..];
    let cy = num_after(&first[first.find(',').unwrap()..], ",");
    let d_ratio = 2.0 * r / frame_h;
    let cy_ratio = (cy - frame_y) / frame_h;
    assert!(
        (d_ratio - 0.725).abs() < 0.02,
        "지름/프레임 높이 0.725: {d_ratio:.3}"
    );
    assert!(
        (cy_ratio - 0.578).abs() < 0.02,
        "중심 y/프레임 높이 0.578: {cy_ratio:.3}"
    );
}

// ---- 축 선언대로: 격자선·축선·눈금 ----

/// 차트 그룹 안의 `<line …/>` 태그들.
fn lines(g: &str) -> Vec<&str> {
    g.split("<line ")
        .skip(1)
        .map(|l| &l[..l.find("/>").expect("line 닫힘")])
        .collect()
}

#[test]
fn stock_has_axes_and_ticks_but_no_gridlines() {
    // 주식형 XML 은 두 축 다 `c:majorGridlines` 없음, `c:majorTickMark val="out"`.
    // 한/글 실측: 격자 없음, 값축(왼쪽)·카테고리축(아래) 축선, 눈금 바깥 약 3px.
    let svg = page0_svg("samples/chart/기타/시가고가저가종가.hwp");
    let g = chart_group(&svg);
    let ls = lines(g);
    let plain: Vec<&&str> = ls.iter().filter(|l| !l.contains("class=")).collect();
    assert!(
        plain.is_empty(),
        "격자선이 없어야 한다: {:?}",
        plain.first()
    );
    assert_eq!(
        ls.iter().filter(|l| l.contains("hwp-chart-axis")).count(),
        1,
        "값축 축선"
    );
    assert_eq!(
        ls.iter()
            .filter(|l| l.contains("hwp-chart-cat-axis"))
            .count(),
        1,
        "카테고리 축선"
    );
    // 값축 눈금 5(0·20·40·60·80) + 카테고리 경계 눈금 5(4 카테고리)
    let ticks: Vec<&&str> = ls.iter().filter(|l| l.contains("hwp-chart-tick")).collect();
    assert_eq!(ticks.len(), 10, "눈금 수");
    let t = ticks[0];
    let (x1, x2) = (num_after(t, " x1=\""), num_after(t, " x2=\""));
    let (y1, y2) = (num_after(t, " y1=\""), num_after(t, " y2=\""));
    assert!(
        ((x2 - x1).abs() - 3.07).abs() < 0.05 || ((y2 - y1).abs() - 3.07).abs() < 0.05,
        "눈금 길이 0.23L = 3.07px: {t}"
    );
}

#[test]
fn scatter_draws_gridlines_only_for_the_axis_that_declares_them() {
    // 분산형 XML: valAx(b) 격자 없음, valAx(l) 격자 있음 → 가로 격자선만.
    let svg = page0_svg("samples/chart/분산형/직선이있는분산형.hwp");
    let g = chart_group(&svg);
    let ls = lines(g);
    let grid: Vec<&&str> = ls.iter().filter(|l| !l.contains("class=")).collect();
    assert!(!grid.is_empty(), "값축(l) 격자선");
    for l in grid {
        let (y1, y2) = (num_after(l, " y1=\""), num_after(l, " y2=\""));
        assert!((y1 - y2).abs() < 0.01, "세로 격자선이 그려졌다: {l}");
    }
}

#[test]
fn plot_area_has_no_border_and_frame_uses_hancom_default() {
    // plotArea spPr 는 `a:noFill` + `a:ln > a:noFill` → 플롯 테두리 없음. chartSpace spPr 없음
    // → 한/글 기본 바깥 테두리 RGB134, 0.75pt(96DPI에서1px).
    // 명시0.75pt 독립 Print와 대조했으며 pt를 px로 오인하지 않는다.
    let svg = page0_svg("samples/chart/기타/시가고가저가종가.hwp");
    let g = chart_group(&svg);
    assert!(!g.contains("#cccccc"), "옛 연회색 테두리 잔존");
    let frame = &g[..g.find("/>").unwrap()];
    assert!(
        frame.contains("stroke=\"#868686\" stroke-width=\"1.00\""),
        "바깥 테두리: {frame}"
    );
    let plot = g.split("<rect ").nth(2).expect("플롯 rect");
    let plot = &plot[..plot.find("/>").unwrap()];
    assert!(plot.contains("stroke=\"none\""), "플롯 테두리 없음: {plot}");
}

#[test]
fn parse_plot_area_and_chart_space_lines() {
    let xml = r#"<c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart>
<c:title><c:spPr><a:ln><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln></c:spPr></c:title>
<c:plotArea><c:barChart><c:barDir val="col"/><c:ser>
  <c:spPr><a:ln w="12700"><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></a:ln></c:spPr>
  <c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>3</c:v></c:pt></c:numCache></c:numRef></c:val>
</c:ser></c:barChart>
<c:valAx><c:axPos val="l"/><c:spPr><a:ln><a:noFill/></a:ln></c:spPr></c:valAx>
<c:spPr><a:noFill/><a:ln w="9525"><a:noFill/></a:ln></c:spPr>
</c:plotArea>
<c:legend><c:spPr><a:ln><a:solidFill><a:srgbClr val="0000FF"/></a:solidFill></a:ln></c:spPr></c:legend>
</c:chart>
<c:spPr><a:ln w="19050"><a:solidFill><a:srgbClr val="123456"/></a:solidFill></a:ln></c:spPr>
</c:chartSpace>"#;
    let c = OoxmlChart::parse(xml.as_bytes()).expect("parse OK");
    assert_eq!(c.plot_area_line, LineSpec::None, "plotArea ln noFill");
    assert_eq!(
        c.chart_line,
        LineSpec::Solid {
            rgb: 0x123456,
            width_emu: Some(19050)
        },
        "chartSpace ln (제목·범례·축 spPr 은 무관)"
    );
    assert_eq!(c.series[0].color, Some(0x00FF00));
}

#[test]
fn parse_axes_gridlines_ticks_delete() {
    let xml = r#"<c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart><c:plotArea>
<c:barChart><c:barDir val="col"/><c:ser>
  <c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>3</c:v></c:pt></c:numCache></c:numRef></c:val>
  <c:dLbls><c:delete val="1"/></c:dLbls>
</c:ser><c:axId val="A"/><c:axId val="B"/></c:barChart>
<c:catAx><c:axId val="A"/><c:delete val="0"/><c:axPos val="b"/><c:majorTickMark val="none"/></c:catAx>
<c:valAx><c:axId val="B"/><c:delete val="1"/><c:axPos val="l"/><c:majorGridlines/><c:majorTickMark val="cross"/></c:valAx>
</c:plotArea></c:chart></c:chartSpace>"#;
    let c = OoxmlChart::parse(xml.as_bytes()).expect("parse OK");
    assert_eq!(c.axes.len(), 2);
    assert_eq!(c.axes[0].kind, AxisKind::Category);
    assert_eq!(c.axes[0].pos, AxisPos::Bottom);
    assert!(!c.axes[0].major_gridlines && !c.axes[0].deleted);
    assert_eq!(c.axes[0].major_tick_mark, TickMark::None);
    assert_eq!(c.axes[1].kind, AxisKind::Value);
    assert_eq!(c.axes[1].pos, AxisPos::Left);
    assert!(
        c.axes[1].major_gridlines && c.axes[1].deleted,
        "dLbls 의 delete 는 축과 무관"
    );
    assert_eq!(c.axes[1].major_tick_mark, TickMark::Cross);
}

// ---- 파서: 차트 XML 에서 읽는 값 ----

#[test]
fn parse_text_size_from_chart_space_tx_pr_only() {
    // 차트 기본 글꼴은 c:chartSpace 직계 c:txPr 의 defRPr sz. c:chart 안의 txPr(범례 800·축
    // 제목 900)은 그 요소 것이라 기본 글꼴도 제목 글꼴도 아니다.
    let xml = r#"<c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart>
<c:title><c:txPr><a:p><a:pPr><a:defRPr b="0"/></a:pPr></a:p></c:txPr></c:title>
<c:plotArea><c:barChart><c:barDir val="col"/><c:ser>
  <c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>3</c:v></c:pt></c:numCache></c:numRef></c:val>
</c:ser></c:barChart>
<c:valAx><c:title><c:txPr><a:p><a:pPr><a:defRPr sz="900"/></a:pPr></a:p></c:txPr></c:title></c:valAx>
</c:plotArea>
<c:legend><c:txPr><a:p><a:pPr><a:defRPr sz="800"/></a:pPr></a:p></c:txPr></c:legend>
</c:chart>
<c:txPr><a:p><a:pPr><a:defRPr sz="1000"/></a:pPr></a:p></c:txPr>
</c:chartSpace>"#;
    let c = OoxmlChart::parse(xml.as_bytes()).expect("parse OK");
    assert_eq!(c.text_size_pt, Some(10.0));
    assert_eq!(
        c.title_size_pt, None,
        "제목에 sz 없음 → None (축 제목 900 은 제목이 아님)"
    );
}

#[test]
fn parse_title_size_from_title_run() {
    // 제목 run 의 rPr sz 가 제목 글꼴. 차트 기본 글꼴은 없으면 None.
    let xml = r#"<c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart>
<c:title><c:tx><c:rich><a:p><a:pPr><a:defRPr/></a:pPr><a:r><a:rPr sz="1600"/><a:t>제목</a:t></a:r></a:p></c:rich></c:tx></c:title>
<c:plotArea><c:barChart><c:barDir val="col"/><c:ser>
  <c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>3</c:v></c:pt></c:numCache></c:numRef></c:val>
</c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>"#;
    let c = OoxmlChart::parse(xml.as_bytes()).expect("parse OK");
    assert_eq!(c.title_size_pt, Some(16.0));
    assert_eq!(c.text_size_pt, None);
}

#[test]
fn parse_series_line_width_skips_marker_and_dpt() {
    // 계열 선 굵기는 계열 직계 spPr 의 a:ln w. 표식(marker)·점별(dPt) spPr 은 제외.
    let xml = r#"<c:chartSpace xmlns:c="x" xmlns:a="y"><c:chart><c:plotArea>
<c:lineChart><c:ser>
  <c:marker><c:symbol val="circle"/><c:spPr><a:ln w="9525"/></c:spPr></c:marker>
  <c:dPt><c:idx val="0"/><c:spPr><a:ln w="12700"/></c:spPr></c:dPt>
  <c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>3</c:v></c:pt></c:numCache></c:numRef></c:val>
</c:ser><c:ser>
  <c:spPr><a:ln w="28575" cap="rnd"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:ln></c:spPr>
  <c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>3</c:v></c:pt></c:numCache></c:numRef></c:val>
</c:ser></c:lineChart></c:plotArea></c:chart></c:chartSpace>"#;
    let c = OoxmlChart::parse(xml.as_bytes()).expect("parse OK");
    assert_eq!(c.series.len(), 2);
    assert_eq!(
        c.series[0].line_width_emu, None,
        "표식·점별 spPr 의 ln w 는 계열 선 굵기가 아니다"
    );
    assert_eq!(c.series[1].line_width_emu, Some(28575));
}

// ---- 렌더러: 합성 차트로 기하 핀 (코퍼스 프레임 430×250) ----

fn bars_chart() -> OoxmlChart {
    OoxmlChart {
        chart_type: OoxmlChartType::Column,
        grouping: BarGrouping::Clustered,
        // name 비움 → 범례 미렌더
        series: vec![
            OoxmlSeries {
                values: vec![4.0, 3.0],
                ..Default::default()
            },
            OoxmlSeries {
                values: vec![2.0, 1.0],
                ..Default::default()
            },
            OoxmlSeries {
                values: vec![2.0, 4.0],
                ..Default::default()
            },
        ],
        categories: vec!["a".into(), "b".into()],
        ..Default::default()
    }
}

fn line_chart() -> OoxmlChart {
    OoxmlChart {
        chart_type: OoxmlChartType::Line,
        series: vec![
            OoxmlSeries {
                values: vec![4.3, 2.5, 3.5, 4.5],
                ..Default::default()
            },
            OoxmlSeries {
                values: vec![2.4, 4.4, 1.8, 2.8],
                ..Default::default()
            },
            OoxmlSeries {
                values: vec![2.0, 2.0, 3.0, 5.0],
                ..Default::default()
            },
        ],
        categories: vec!["a".into(), "b".into(), "c".into(), "d".into()],
        ..Default::default()
    }
}

/// `pat` 가 있는 태그의 속성 문자열(`pat` 부터 `>` 앞까지).
fn tag_after<'a>(svg: &'a str, pat: &str) -> &'a str {
    let i = svg.find(pat).unwrap_or_else(|| panic!("{pat} 없음"));
    let rest = &svg[i..];
    &rest[..rest.find('>').expect("태그 닫힘")]
}

/// 한/글 기본 서식과 같은 프레임 안 제목·축·라벨의 소유와 순서를 검사한다.
#[test]
fn hancom_default_layout_keeps_title_plot_and_labels_in_order() {
    let mut chart = bars_chart();
    chart.title = Some("차트 제목".into());
    let svg = render_chart_svg(&chart, 0.0, 0.0, 430.0, 250.0);

    let title = tag_after(&svg, "class=\"hwp-chart-title\"");
    assert!(title.contains("font-size=\"18.67\""), "제목 14pt: {title}");
    assert!(title.contains("fill=\"#000000\""), "제목 검정: {title}");
    let (title_top, title_bottom) = title_line_bounds(title);
    assert!(title_top > 0.0, "제목은 프레임 위 여백 안쪽");

    let axis = tag_after(&svg, "class=\"hwp-chart-axis\"");
    assert!(
        axis.contains("stroke=\"#8c8c8c\"") && axis.contains("stroke-width=\"1\""),
        "축선 스타일: {axis}"
    );
    let top = num_after(axis, " y1=\"");
    let bottom = num_after(axis, " y2=\"");
    assert!(title_bottom < top);
    assert!(top < bottom, "플롯의 위아래 순서");

    let cat = svg
        .split("<text ")
        .find(|t| t.contains(">a<"))
        .expect("카테고리 라벨");
    assert!(
        cat.contains("font-size=\"13.33\"") && cat.contains("fill=\"#000000\""),
        "라벨 10pt 검정: {cat}"
    );
    let cy = num_after(cat, " y=\"");
    assert!(
        bottom < cy && cy < 250.0,
        "범주 라벨은 축 아래이면서 호출자가 준 프레임 안에 위치: {cy}"
    );

    for l in svg.split("<line ").skip(1) {
        let l = &l[..l.find("/>").expect("line 닫힘")];
        assert!(
            l.contains("stroke=\"#8c8c8c\"") && l.contains("stroke-width=\"1\""),
            "격자·축선 #8c8c8c 1px: {l}"
        );
    }
}

#[test]
fn explicit_text_and_title_sizes_are_honored() {
    // 선언 크기는 보존하고 커진 제목·라벨의 점유를 같은 플롯 예약에 반영한다.
    let mut chart = bars_chart();
    chart.title = Some("T".into());
    chart.text_size_pt = Some(12.0);
    chart.title_size_pt = Some(21.0);
    let svg = render_chart_svg(&chart, 0.0, 0.0, 430.0, 250.0);
    let mut default_chart = chart.clone();
    default_chart.text_size_pt = None;
    default_chart.title_size_pt = None;
    let default_svg = render_chart_svg(&default_chart, 0.0, 0.0, 430.0, 250.0);
    let title = tag_after(&svg, "class=\"hwp-chart-title\"");
    assert!(title.contains("font-size=\"28.00\""), "제목 21pt: {title}");
    let (title_top, title_bottom) = title_line_bounds(title);
    let default_title = tag_after(&default_svg, "class=\"hwp-chart-title\"");
    let (default_top, default_bottom) = title_line_bounds(default_title);
    assert!(
        (title_top - default_top).abs() < 0.02 && title_bottom > default_bottom,
        "커진 제목 줄은 같은 위 여백에서 아래로 늘어난다"
    );
    let cat = svg
        .split("<text ")
        .find(|t| t.contains(">a<"))
        .expect("카테고리 라벨");
    assert!(cat.contains("font-size=\"16.00\""), "라벨 12pt: {cat}");
    let axis = tag_after(&svg, "class=\"hwp-chart-axis\"");
    let top = num_after(axis, " y1=\"");
    assert!(title_bottom < top);
    assert!(
        top > num_after(
            tag_after(&default_svg, "class=\"hwp-chart-axis\""),
            " y1=\""
        ),
        "커진 제목·축 글줄에 더 많은 위 공간을 예약"
    );
}

#[test]
fn pie_fills_plot_region_430x250() {
    // 원형: 왼쪽 여백 0, 제목 baseline + 1.0T 아래부터 프레임 하단 1.1L 위까지가 플롯이고
    // 원은 거기에 꽉 찬다 (한/글 실측 2차원원형 지름 183, 중심 y 146).
    let chart = OoxmlChart {
        chart_type: OoxmlChartType::Pie,
        title: Some("판매".into()),
        legend_pos: LegendPos::Right,
        series: vec![OoxmlSeries {
            name: "판매".into(),
            values: vec![8.0, 3.0, 1.0, 1.0],
            series_type: OoxmlChartType::Pie,
            ..Default::default()
        }],
        categories: vec![
            "1 분기".into(),
            "2 분기".into(),
            "3 분기".into(),
            "4 분기".into(),
        ],
        ..Default::default()
    };
    let svg = render_chart_svg(&chart, 0.0, 0.0, 430.0, 250.0);
    let r = num_after(&svg, " A");
    let top = 18.6667 * 2.9;
    let ph = 250.0 - top - 13.3333 * 1.1;
    assert!(
        (r - ph / 2.0).abs() < 0.1,
        "반지름 = 플롯 높이/2: r={r} ph={ph}"
    );
    let first = &svg[svg.find("<path d=\"M").unwrap()..];
    let cy = num_after(&first[first.find(',').unwrap()..], ",");
    assert!(
        (cy - (top + ph / 2.0)).abs() < 0.1,
        "중심 y = 플롯 세로 중앙: {cy}"
    );
}

#[test]
fn series_line_width_default_and_explicit() {
    // a:ln w 없음 → Office 기본 2.25pt(3px); 12700 EMU(1pt) → 1.33px.
    let mut chart = line_chart();
    chart.series[1].line_width_emu = Some(12700);
    let svg = render_chart_svg(&chart, 0.0, 0.0, 430.0, 250.0);
    let widths: Vec<&str> = svg
        .split("<path d=\"M")
        .skip(1)
        .filter(|p| p.contains("fill=\"none\""))
        .map(|p| {
            let i = p.find("stroke-width=\"").expect("stroke-width") + 14;
            &p[i..i + 4]
        })
        .collect();
    assert_eq!(widths, vec!["3.00", "1.33", "3.00"]);
}
