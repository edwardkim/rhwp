//! OOXML 차트 → SVG 네이티브 렌더러
//!
//! `OoxmlChart` 데이터 모델을 지정된 bbox 안에 SVG 문자열로 그린다.
//! - 세로/가로 막대, 꺾은선, 원형
//! - **콤보 차트** (bar + line) 및 **이중 Y축** 지원

use super::{
    AxisKind, AxisPos, BarGrouping, LegendPos, OfPieInfo, OfPieType, OoxmlAxis, OoxmlChart,
    OoxmlChartType, OoxmlSeries, SeriesMarker, TickMark, View3D,
};

use super::LineSpec;

mod cartesian_layout;
mod chart_3d;
mod legend_style;
mod text_style;
use cartesian_layout::{CartesianLayout, CategoryLabelLayout, FRAME_PAD, TICK_GAP};
use chart_3d::render_bars_3d;
use legend_style::LegendFlow;
use text_style::{axis_line_height, title_font_px};

/// 기본 시리즈 색상 팔레트 (시리즈 색상 미지정 시 순환 사용)
///
/// 한컴 2022 기본 팔레트(`hncChartStyle colorIndex="0"`) — 앞 5색은 `pdf/chart/` 정답지
/// PDF 픽셀 실측(막대 3시리즈 + 원형 4슬라이스 + ofPie 결합 슬라이스), 6번째는
/// PrEP 원본과 저장 idx만 바꾼 독립 한컴 2024 Print로 확인했다. 7번째 이후는
/// 코퍼스에 초과 샘플이 없어 미실측(Office 유사색 순서로 유추 배치).
const DEFAULT_PALETTE: &[u32] = &[
    0xFF6183D7, // 파랑 (실측)
    0xFFFE813B, // 주황 (실측)
    0xFFB0B0B0, // 회색 (실측)
    0xFFFCD801, // 노랑 (실측)
    0xFF27A172, // 초록계 (실측 — ofPie 결합 슬라이스, 원형대원형·가로막대 교차 일치)
    0xFFA35CC2, // 보라 (독립 Print의 저장 계열 idx=5 범례)
    0xFF9013FE, 0xFF50E3C2,
];

pub(crate) fn palette(i: usize) -> u32 {
    DEFAULT_PALETTE[i % DEFAULT_PALETTE.len()]
}

/// 한/글 기본 차트 서식 — 차트 XML 에 글꼴 크기(`sz`)와 수동 레이아웃(`manualLayout`)이
/// 없을 때 한/글이 자동 배치에 쓰는 값. `pdf/chart/**` 한/글 PDF 28종(프레임 430×250px)의
/// 래스터 실측 (#6624): 제목 잉크 y 18.0~35.5(≈14pt, 검정), 첫 격자선 y 61, 축선 y 209,
/// 카테고리 라벨 잉크 y 226.5~239.5(≈10pt, 검정), 격자·축선 #8C8C8C 1px. 여백은 전부
/// 글꼴 크기의 배수로 두어 차트 크기가 달라도 같은 비율을 유지한다.
mod hancom_default {
    /// 기본 글자 10pt의 자동 제목 글꼴(pt). 다른 글자 크기는 text_style의 프리셋을 따른다.
    pub const TITLE_PT: f64 = 14.0;
    /// 축 라벨·범례 글꼴(pt) — `c:chartSpace > c:txPr` 에 `sz` 가 없을 때. 코퍼스 전건 1000.
    pub const LABEL_PT: f64 = 10.0;
    /// 계열 선 굵기(pt) — 계열 `a:ln` 에 `w` 가 없을 때 (Office 기본 28575 EMU, 한컴 실측 3px).
    pub const SERIES_LINE_PT: f64 = 2.25;
    /// 제목·라벨·범례 글자색.
    pub const TEXT_COLOR: &str = "#000000";
    /// 프레임 상단 → 제목 줄 하단 앵커 = 1.9 × 제목 글꼴 (실측 35.5px = 위 여백 18 + 한글 잉크 17.5).
    pub const TITLE_TEXT_BOTTOM_EM: f64 = 1.9;
    /// 제목이 없을 때 프레임 상단 → 플롯 상단 (라벨 글꼴 배수, 코퍼스에 표본 없음).
    pub const NO_TITLE_TOP_EM: f64 = 1.0;
    /// 플롯 하단 → 카테고리 라벨 줄 하단 = 2.3 × 라벨 글꼴 (실측 239.5 − 209 = 30.5px).
    pub const CATEGORY_LABEL_TEXT_BOTTOM_EM: f64 = 2.3;
    /// 원형: 제목 줄 하단 → 원 상단 = 1.0 × 제목 글꼴 (실측 2차원원형 원 상단 54.5 = 35.5 + 19).
    pub const PIE_TITLE_GAP_EM: f64 = 1.0;
    /// 원형: 원 하단 → 프레임 하단 = 1.1 × 라벨 글꼴 (실측 252.5 − 237.5 = 15px).
    /// 원형은 축 라벨 예약 없이 이 아래 여백을 쓴다. 왼쪽 여백도 0.
    pub const PIE_BOTTOM_PAD_EM: f64 = 1.1;
    /// 축이 없는 원형 플롯과 우측 범례 사이의 반 글줄 간격.
    pub const PIE_RIGHT_PAD_EM: f64 = 0.6;
    /// 한글 한 글자 폭 (em 비율). 숫자·라틴은 `DIGIT_EM`.
    pub const CJK_EM: f64 = 0.9;
    pub const DIGIT_EM: f64 = 0.55;
    /// 격자선·축선 스타일 (실측 #8C8C8C, 1px — 3D 방 선은 `ROOM_LINE_STYLE` 별도 실측).
    pub const GRID_STYLE: &str = "stroke=\"#8c8c8c\" stroke-width=\"1\"";
    /// 주 눈금 길이 = 0.23 × 라벨 글꼴 (실측 4배 래스터 10~12px = 2.5~3px, 축선과 같은 선).
    pub const TICK_EM: f64 = 0.23;
    /// 차트 바깥 테두리의 기본 선. 독립 Print의 명시 0.75pt 선과 같은 두께다.
    /// 명시 선과 같은 pt→px 변환을 소비하며 기본 회색은 RGB 134다.
    pub const FRAME_LINE: super::LineSpec = super::LineSpec::Solid {
        rgb: 0x00868686,
        width_emu: None,
    };
}

/// 선 선언 → SVG stroke 속성. 미지정이면 `default_attr`, `a:noFill` 이면 선 없음. [#6624]
fn line_attr(spec: LineSpec, default_attr: &str) -> String {
    match spec {
        LineSpec::Unspecified => default_attr.to_string(),
        LineSpec::None => "stroke=\"none\"".to_string(),
        LineSpec::Solid { rgb, width_emu } => format!(
            "stroke=\"{}\" stroke-width=\"{:.2}\"",
            color_hex(rgb),
            width_emu.map(|w| w as f64 / EMU_PER_PT).unwrap_or(0.75) * PX_PER_PT
        ),
    }
}

/// 플롯 영역 사각형 — 흰 면 + `c:plotArea > c:spPr > a:ln`. 미지정·noFill 이면 테두리 없음
/// (코퍼스 전건 noFill, 한/글 실측 플롯 테두리 없음). [#6624]
fn orthogonal_line_attr(spec: LineSpec, default_attr: &str) -> String {
    let mut attr = line_attr(spec, default_attr);
    if matches!(spec, LineSpec::Solid { width_emu: Some(w), .. } if w <= 9525) {
        // Thin axis and frame strokes use device pixel coverage, just like
        // orthogonal document strokes. The declared color and width stay intact.
        attr.push_str(" shape-rendering=\"crispEdges\"");
    }
    attr
}

fn plot_rect(chart: &OoxmlChart, px: f64, py: f64, pw: f64, ph: f64) -> String {
    format!(
        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"#ffffff\" {}/>\n",
        px,
        py.min(py + ph),
        pw,
        ph.abs(),
        line_attr(chart.plot_area_line, "stroke=\"none\"")
    )
}

/// 해당 위치의 축 선언. 없으면 코퍼스 기본(격자 있음·눈금 out·표시) — 축 요소를 안 쓴
/// 문서와 모델을 직접 만드는 테스트가 종전 격자 출력을 유지하도록. [#6624]
fn axis_at(chart: &OoxmlChart, pos: AxisPos) -> OoxmlAxis {
    chart
        .axes
        .iter()
        .find(|a| a.pos == pos)
        .cloned()
        .unwrap_or(OoxmlAxis {
            pos,
            major_gridlines: true,
            ..Default::default()
        })
}

/// 눈금 하나 — `outward` 는 축 바깥쪽 단위 벡터. `TickMark::Cross` 는 양쪽. [#6624]
fn push_tick(svg: &mut String, tick: TickMark, x: f64, y: f64, ox: f64, oy: f64, len: f64) {
    let (a, b) = match tick {
        TickMark::Out => (0.0, 1.0),
        TickMark::In => (-1.0, 0.0),
        TickMark::Cross => (-1.0, 1.0),
        TickMark::None => return,
    };
    svg.push_str(&format!(
        "<line class=\"hwp-chart-tick\" x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {}/>\n",
        x + ox * len * a,
        y + oy * len * a,
        x + ox * len * b,
        y + oy * len * b,
        hancom_default::GRID_STYLE
    ));
}

/// CSS px / pt (96dpi).
const PX_PER_PT: f64 = 96.0 / 72.0;
/// OOXML `c:gapWidth`·`c:gapDepth` 기본값(%). 요소가 없을 때.
const OOXML_DEFAULT_GAP_PERCENT: f64 = 150.0;
/// EMU / pt.
const EMU_PER_PT: f64 = 12700.0;

/// 축 라벨·범례 글꼴 px — 차트 XML 의 기본 글꼴(`text_size_pt`), 없으면 한컴 기본 10pt.
fn label_font_px(chart: &OoxmlChart) -> f64 {
    chart.text_size_pt.unwrap_or(hancom_default::LABEL_PT) * PX_PER_PT
}

fn axis_label_font_px(chart: &OoxmlChart, axis: &OoxmlAxis) -> f64 {
    axis.label_size_pt
        .map(|size| size * PX_PER_PT)
        .unwrap_or_else(|| label_font_px(chart))
}

fn legend_font_px(chart: &OoxmlChart) -> f64 {
    chart
        .legend_size_pt
        .map(|size| size * PX_PER_PT)
        .unwrap_or_else(|| label_font_px(chart))
}

fn data_label_font_px(chart: &OoxmlChart, series: &OoxmlSeries) -> f64 {
    series
        .data_label_size_pt
        .map(|pt| pt * PX_PER_PT)
        .unwrap_or_else(|| label_font_px(chart))
}

/// 계열 선 굵기 px — `a:ln w`(EMU), 없으면 Office 기본 2.25pt.
fn series_line_px(ser: &OoxmlSeries) -> f64 {
    ser.line_width_emu
        .map(|w| w as f64 / EMU_PER_PT)
        .unwrap_or(hancom_default::SERIES_LINE_PT)
        * PX_PER_PT
}

/// 라벨 문자열의 대략 폭(px) — 한글은 `CJK_EM`, 나머지는 `DIGIT_EM` 배.
fn label_text_width(text: &str, font: f64) -> f64 {
    text.chars()
        .map(|c| {
            if c == '%' {
                // 백분율 기호는 숫자보다 넓다. 숫자 폭을 재사용하면 100% 값축과
                // 플롯이 겹쳐 큰 차트에서 막대 전체가 왼쪽으로 밀린다.
                font * 1.2
            } else if c.is_ascii() {
                font * hancom_default::DIGIT_EM
            } else {
                font * hancom_default::CJK_EM
            }
        })
        .sum()
}

fn text_color(chart: &OoxmlChart, color: Option<u32>) -> String {
    color
        .or(chart.text_color)
        .map(color_hex)
        .unwrap_or_else(|| hancom_default::TEXT_COLOR.to_owned())
}

fn pie_point_color(series: &OoxmlSeries, index: usize) -> u32 {
    series
        .point_colors
        .get(&index)
        .copied()
        .or(series.color)
        .unwrap_or_else(|| palette(index))
}

fn color_hex(c: u32) -> String {
    format!("#{:06x}", c & 0xFFFFFF)
}

/// RGB 음영 — factor>0 은 흰색 방향 lighten, factor<0 은 검정 방향 darken.
/// 채널별 선형 보간, 상위(알파) 바이트는 보존. 3D 면 음영용. (C2b #2278)
fn shade(rgb: u32, factor: f64) -> u32 {
    let f = factor.clamp(-1.0, 1.0);
    let ch = |c: u32| -> u32 {
        let c = c as f64;
        let v = if f >= 0.0 {
            c + (255.0 - c) * f
        } else {
            c * (1.0 + f)
        };
        v.round().clamp(0.0, 255.0) as u32
    };
    (rgb & 0xFF00_0000)
        | (ch((rgb >> 16) & 0xFF) << 16)
        | (ch((rgb >> 8) & 0xFF) << 8)
        | ch(rgb & 0xFF)
}

/// 3D 막대 면 음영 계수 — 정답지 4종 판독 근사(윗면 밝게/우측면 어둡게,
/// stage1 실측 기록), 시각판정 보정 대상. (C2b #2278)
const BAR3D_SIDE_SHADE: f64 = -0.25;

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // XML 1.0 허용 문자: #x9 | #xA | #xD | [#x20-#xD7FF] | [#xE000-#xFFFD] | [#x10000-#x10FFFF]
            // 그 외(제어문자, U+FFFE, U+FFFF 등)는 제거 — 방출된 SVG 가 불법 XML 이 되지 않도록 (#3382)
            '\u{09}' | '\u{0A}' | '\u{0D}' => out.push(ch),
            '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}' => {
                out.push(ch)
            }
            _ => {} // XML 무효 문자 제거
        }
    }
    out
}

/// 숫자 포맷 (#,##0 기본. 실수면 소수점 반올림)
fn format_num(v: f64, format_code: Option<&str>) -> String {
    let fc = format_code.unwrap_or("#,##0");
    let has_thousands = fc.contains(',');
    let _ = fc; // decimal handling 확장 여지
    let rounded = v.round() as i64;
    let abs = rounded.unsigned_abs();
    let sign = if rounded < 0 { "-" } else { "" };
    let s = abs.to_string();
    if !has_thousands {
        return format!("{}{}", sign, s);
    }
    // 콤마 구분
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*b as char);
    }
    format!("{}{}", sign, out)
}

/// 분산형 수치축 눈금용 소수 포맷. 정수면 소수점 없이, 아니면 소수 2자리 후 trailing 0 제거.
/// (`format_num`은 정수 반올림이라 0.5/2.6 등 소수 눈금을 손상시키므로 별도 헬퍼) — C1b #1660.
fn format_axis_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        return format!("{}", v.round() as i64);
    }
    let mut s = format!("{:.2}", v);
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    s
}

fn format_value_axis_num(v: f64, format_code: Option<&str>) -> String {
    if format_code.is_some_and(|code| code.contains('%')) {
        format!("{}%", (v * 100.0).round() as i64)
    } else {
        format_axis_num(v)
    }
}

/// 축 눈금의 측정과 표시가 같은 문자열을 사용한다.
fn format_grid_value(v: f64, format_code: Option<&str>, percent: bool, decimal: bool) -> String {
    if percent {
        format!("{}%", v.round() as i64)
    } else if format_code.is_some_and(|code| code.contains('%')) {
        format_value_axis_num(v, format_code)
    } else if decimal {
        format_axis_num(v)
    } else {
        format_num(v, format_code)
    }
}

/// 데이터 레이블 `c:numFmt` 의 숫자 서식 — 구역(`양수;음수;0`), 자리표시자 `0 # ?`, 소수점,
/// 천 단위 쉼표, `%`, 따옴표·`\` 리터럴, 색(`[빨강]`)과 너비 맞춤(`_x`·`*x`)을 다룬다.
/// 날짜·지수·분수·텍스트 서식과 `General` 은 `None` — 호출자가 종전 표기를 쓴다.
fn format_number_code(v: f64, code: &str) -> Option<String> {
    if !v.is_finite() || code.trim().eq_ignore_ascii_case("general") {
        return None;
    }
    let mut sections = Vec::new();
    let (mut start, mut quoted, mut bracket, mut skip) = (0, false, false, false);
    for (i, c) in code.char_indices() {
        if skip {
            skip = false;
            continue;
        }
        match c {
            '"' if !bracket => quoted = !quoted,
            _ if quoted => {}
            '[' => bracket = true,
            ']' => bracket = false,
            _ if bracket => {}
            '\\' | '_' | '*' => skip = true,
            ';' => {
                sections.push(&code[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    sections.push(&code[start..]);
    let (section, magnitude, sign) = match sections.as_slice() {
        [_, negative, ..] if v < 0.0 => (*negative, -v, ""),
        [_, _, zero, ..] if v == 0.0 => (*zero, 0.0, ""),
        [positive, ..] => (*positive, v.abs(), if v < 0.0 { "-" } else { "" }),
        [] => return None,
    };

    let (mut prefix, mut suffix) = (String::new(), String::new());
    let (mut int_zeros, mut decimals) = (0usize, 0usize);
    let (mut digits, mut fraction, mut done, mut grouping, mut percent) =
        (false, false, false, false, false);
    let mut chars = section.chars().peekable();
    while let Some(c) = chars.next() {
        let literal: String = match c {
            '0' | '#' | '?' if !done => {
                digits = true;
                if fraction {
                    decimals += 1;
                } else if c == '0' {
                    int_zeros += 1;
                }
                continue;
            }
            '.' if !done && !fraction => {
                fraction = true;
                continue;
            }
            ',' if digits && !fraction && !done => {
                // 자리표시자 사이 쉼표만 천 단위 묶음이다 (끝 쉼표의 1000 배 축소는 미지원).
                if !matches!(chars.peek(), Some('0' | '#' | '?')) {
                    return None;
                }
                grouping = true;
                continue;
            }
            '0' | '#' | '?' | '.' | ',' | '/' | '@' => return None,
            c if c.is_ascii_alphabetic() => return None,
            '"' => chars.by_ref().take_while(|&c| c != '"').collect(),
            '\\' => chars.next().map(String::from).unwrap_or_default(),
            '_' | '*' => {
                chars.next();
                continue;
            }
            '[' => {
                let inner: String = chars.by_ref().take_while(|&c| c != ']').collect();
                // `[$₩-412]` 같은 통화 기호만 글자로 남기고 색·조건은 버린다.
                match inner.strip_prefix('$') {
                    Some(currency) => currency.split('-').next().unwrap_or("").to_string(),
                    None => continue,
                }
            }
            '%' => {
                percent = true;
                "%".to_string()
            }
            c => c.to_string(),
        };
        if digits {
            done = true;
            suffix.push_str(&literal);
        } else {
            prefix.push_str(&literal);
        }
    }
    if !digits {
        return None;
    }
    let scaled = if percent {
        magnitude * 100.0
    } else {
        magnitude
    };
    // 표시 자릿수에서 0 에서 먼 쪽으로 반올림한다 (`format!` 은 이진값 기준이라 3.25 → 3.2).
    let factor = 10f64.powi(decimals as i32);
    let text = format!("{:.*}", decimals, (scaled * factor).round() / factor);
    let (int_part, frac_part) = text.split_once('.').unwrap_or((&text, ""));
    let int_part = int_part.trim_start_matches('0');
    let int_part = format!("{:0>width$}", int_part, width = int_zeros);
    let int_part = if grouping {
        let len = int_part.len();
        let mut out = String::with_capacity(len + len / 3);
        for (i, ch) in int_part.chars().enumerate() {
            if i > 0 && (len - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(ch);
        }
        out
    } else {
        int_part
    };
    let fraction_text = if decimals > 0 {
        format!(".{frac_part}")
    } else {
        String::new()
    };
    Some(format!("{sign}{prefix}{int_part}{fraction_text}{suffix}"))
}

/// 데이터 레이블 문자열. 점별 `c:dLbl` 이 계열 `c:dLbls` 의 표시 항목·서식·구분자를 대신한다.
/// 한컴 실측(관세청 AEO 보도자료 2쪽): `showSerName=1`·`numFmt="0.0_);[빨강](0.0)"`·구분자 " "
/// 인 점 레이블을 "수입 1.5" 로 그린다. 그릴 것이 없으면 `None`.
fn data_label_text(ser: &OoxmlSeries, point: usize, value: f64) -> Option<String> {
    let custom = ser.data_label_points.iter().find(|p| p.index == point);
    if custom.is_some_and(|p| p.deleted) {
        return None;
    }
    let show_value = custom.and_then(|p| p.show_value).unwrap_or(ser.show_values);
    let show_name = custom
        .and_then(|p| p.show_series_name)
        .unwrap_or(ser.data_label_show_series_name);
    let mut parts = Vec::new();
    if show_name && !ser.name.is_empty() {
        parts.push(ser.name.clone());
    }
    if show_value {
        let code = custom
            .and_then(|p| p.format_code.as_deref())
            .or(ser.data_label_format_code.as_deref())
            // 서식을 따로 두지 않은 레이블은 원본 값의 서식을 따른다.
            .or(ser.format_code.as_deref());
        parts.push(
            code.and_then(|code| format_number_code(value, code))
                .unwrap_or_else(|| format_value_axis_num(value, ser.format_code.as_deref())),
        );
    }
    if parts.is_empty() {
        return None;
    }
    let separator = custom
        .and_then(|p| p.separator.as_deref())
        .or(ser.data_label_separator.as_deref())
        .unwrap_or(" ");
    Some(parts.join(separator))
}

/// 값축 표시 단위(`c:dispUnits`)를 계열 값과 축 범위에 미리 적용한 사본.
///
/// 한컴은 `hundredMillions` 값축의 막대 값 254,267,546 을 2.5 로, 축 `max=500000000` 을 5 로
/// 그린다 — 눈금 라벨과 데이터 레이블이 모두 나눈 값이다. 축 하나에 묶인 단일 값축 차트만
/// 대상으로 한다 (이중 축·분산형은 계열↔축 대응이 둘 이상이라 종전대로 둔다).
fn chart_in_display_units(chart: &OoxmlChart) -> Option<OoxmlChart> {
    if chart.has_secondary_axis
        || matches!(
            chart.chart_type,
            OoxmlChartType::Scatter | OoxmlChartType::Pie | OoxmlChartType::Unknown
        )
    {
        return None;
    }
    let mut value_axes = chart.axes.iter().filter(|a| a.kind == AxisKind::Value);
    let axis = value_axes.next()?;
    if value_axes.next().is_some() {
        return None;
    }
    let unit = axis
        .display_unit
        .filter(|u| u.is_finite() && *u > 0.0 && (*u - 1.0).abs() > f64::EPSILON)?;
    let mut scaled = chart.clone();
    for ser in &mut scaled.series {
        for v in &mut ser.values {
            *v /= unit;
        }
    }
    for ax in scaled.axes.iter_mut().filter(|a| a.kind == AxisKind::Value) {
        ax.minimum = ax.minimum.map(|v| v / unit);
        ax.maximum = ax.maximum.map(|v| v / unit);
        ax.major_unit = ax.major_unit.map(|v| v / unit);
        ax.display_unit = None;
    }
    Some(scaled)
}

/// 차트 전체를 SVG 조각으로 렌더
pub fn render_chart_svg(chart: &OoxmlChart, x: f64, y: f64, w: f64, h: f64) -> String {
    render_chart_svg_with_text_measure(chart, x, y, w, h, &|text, font, _| {
        label_text_width(text, font)
    })
}

/// 호출자가 공급한 글꼴 측정 결과를 범례 공간 예약과 실제 전진이 함께 소비한다.
pub fn render_chart_svg_with_text_measure(
    chart: &OoxmlChart,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    measure: &dyn Fn(&str, f64, &str) -> f64,
) -> String {
    if chart.series.is_empty() || chart.chart_type == OoxmlChartType::Unknown {
        return render_fallback(chart, x, y, w, h);
    }
    let scaled;
    let chart = match chart_in_display_units(chart) {
        Some(c) => {
            scaled = c;
            &scaled
        }
        None => chart,
    };

    let frame_line = match chart.chart_line {
        LineSpec::Unspecified => hancom_default::FRAME_LINE,
        line => line,
    };
    let mut svg = String::new();
    svg.push_str(&format!(
        "<g class=\"hwp-ooxml-chart\"><rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"#ffffff\" {}/>\n<g class=\"hwp-chart-content\" font-family=\"{}\">",
        x,
        y,
        w,
        h,
        orthogonal_line_attr(frame_line, ""),
        xml_escape(chart.text_font_family.as_deref().unwrap_or("sans-serif"))
    ));

    // C1c #1882 갭①: 명시 제목이 없어도 c:title 요소가 있고 autoTitleDeleted=0이면
    // 한컴처럼 자동 제목 placeholder "차트 제목"을 그린다 (정답지 PDF 실측).
    // 자동 제목 우선순위(#1882 v2): 명시 텍스트 → 단일 시리즈면 그 이름 → "차트 제목".
    // 한컴 실측: 원형 5종("판매")·단일 시리즈 가로막대("계열 1") 정답지가 시리즈
    // 이름을 제목으로 렌더 — 차트 종류가 아니라 시리즈 수 기준 (Excel 동작과 동일).
    let effective_title: Option<String> = chart.title.clone().or_else(|| {
        (chart.has_title_elem && !chart.auto_title_deleted).then(|| match &chart.series[..] {
            [only] if !only.name.is_empty() => only.name.clone(),
            _ => "차트 제목".to_string(),
        })
    });

    // 제목 글줄과 축 라벨의 예약 프레임을 최종 그리기와 공유한다.
    let title_font = title_font_px(chart);
    let label_font = label_font_px(chart);
    let legend_font = legend_font_px(chart);
    let is_pie = chart.chart_type == OoxmlChartType::Pie;
    let title_h = if is_pie {
        if effective_title.is_some() {
            title_font * (hancom_default::TITLE_TEXT_BOTTOM_EM + hancom_default::PIE_TITLE_GAP_EM)
        } else {
            label_font * hancom_default::NO_TITLE_TOP_EM
        }
    } else {
        cartesian_layout::title_height(chart, effective_title.is_some())
    };
    // 파이는 카테고리 기반 범례라 시리즈 이름과 무관하게 항상 그려진다(파이 분기가
    // render_legend/render_legend_right를 무조건 호출) — 공간 예약도 그에 맞춰야 함.
    // 파싱한 차트에 `c:legend` 가 없으면 한컴은 범례를 그리지 않는다 (`legend_absent`).
    let legend_visible = !chart.legend_absent
        && (chart.chart_type == OoxmlChartType::Pie
            || chart.series.iter().any(|s| !s.name.is_empty()));
    // C1c #1882 갭③: legendPos=r(한컴 코퍼스 전 샘플)은 우측 세로 스택 — 하단 슬롯
    // 대신 우측 폭(legend_w)을 확보. 그 외 위치는 현행 하단 가로 유지.
    // 범례의 실제 글줄 폭을 먼저 예약하며, 프레임 폭으로 다른 위치를 추측하지 않는다.
    let legend_right = legend_visible && chart.legend_pos == LegendPos::Right;
    // 우측 범례는 제목 줄 하단부터 차트 프레임 바닥까지의 가용 영역에서 가운데 놓는다.
    // 플롯의 격자·하단 축 라벨 예약을 범례의 세로 정렬에 다시 적용하지 않는다.
    let title_bottom = if effective_title.is_some() {
        FRAME_PAD + title_font * 1.2
    } else {
        0.0
    };
    let right_legend_y = y + title_bottom;
    let right_legend_h = h - title_bottom;
    let bottom_legend_items = if legend_visible && !legend_right {
        legend_items(chart)
    } else {
        Vec::new()
    };
    let wrapped_row_height = if bottom_legend_items
        .iter()
        .all(|(_, _, kind)| matches!(kind, SwatchKind::Square | SwatchKind::OutlinedSquare { .. }))
    {
        legend_style::square_row_height(legend_font)
    } else {
        legend_font * crate::legend_layout::TEXT_LINE_EM
    };
    let legend_layout = crate::legend_layout::LegendLayout::new(
        bottom_legend_items
            .iter()
            .map(|(label, _, kind)| {
                kind.text_offset(legend_font, LegendFlow::Horizontal)
                    + measure(label, legend_font, legend_family(chart))
            })
            .collect(),
        w,
        legend_font,
        FRAME_PAD,
        wrapped_row_height,
    );
    let legend_h = legend_layout.height();
    // For an automatic DrawingML chart with a bottom legend, Hancom reserves
    // different plot clearance for the square and line keys. Independent
    // 240px and 320px Print frames have the same absolute clearance difference.
    let plot_legend_h = legend_h
        + if chart.implicit_style && legend_visible && !legend_right {
            match chart.chart_type {
                OoxmlChartType::Column => -legend_font / 16.0,
                OoxmlChartType::Line => legend_font / 8.0,
                _ => 0.0,
            }
        } else {
            0.0
        };

    let legend_w = if legend_right {
        let max_w = legend_items(chart)
            .iter()
            .map(|(label, _, kind)| {
                kind.text_offset(legend_font, LegendFlow::Vertical)
                    + measure(label, legend_font, legend_family(chart))
            })
            .fold(0.0f64, f64::max);
        // 범례 키·간격은 선언 글꼴 한 칸, 바깥 여백은 기본 프레임 여백이다.
        max_w + FRAME_PAD * 0.6
    } else {
        0.0
    };
    let layout = CartesianLayout::new(
        chart,
        w,
        h,
        title_h,
        plot_legend_h,
        legend_w,
        effective_title.is_some(),
        legend_right,
        measure,
    );
    let plot_x = x + layout.left;
    let plot_y = y + layout.stored_top.unwrap_or(title_h);
    let plot_w = layout.width;
    let plot_h = layout.height;

    if let Some(ref title) = effective_title {
        // 한컴 제목은 regular weight (정답지 PDF 실측 — C1c #1882 갭①), 14pt 검정 (#6624)
        // 제목 기준선은 내부 프레임 여백에서 한 글자 크기만큼 내려간다.
        // 글꼴의 SVG 텍스트 상단 기준으로 바꾸면 같은 제목의 세로 위치가 달라진다.
        svg.push_str(&format!(
            "<text class=\"hwp-chart-title\" x=\"{:.2}\" y=\"{:.2}\" font-family=\"{}\" font-size=\"{:.2}\" font-weight=\"{}\" fill=\"{}\" text-anchor=\"middle\">{}</text>\n",
            x + w / 2.0,
            y + FRAME_PAD + title_font,
            xml_escape(chart.title_font_family.as_deref().unwrap_or("inherit")),
            title_font,
            if chart.title_bold.unwrap_or(false) { 700 } else { 400 },
            text_color(chart, chart.title_color),
            xml_escape(title)
        ));
    }

    // 파이 차트는 단독 경로 (ofPie 보조플롯 / 3D 타원+측벽 — 2D 경로 무접촉)
    if chart.chart_type == OoxmlChartType::Pie {
        if let Some(of) = &chart.of_pie {
            render_of_pie(&mut svg, chart, of, plot_x, plot_y, plot_w, plot_h);
        } else if chart.is_3d {
            render_pie_3d(&mut svg, chart, plot_x, plot_y, plot_w, plot_h);
        } else {
            render_pie(&mut svg, chart, plot_x, plot_y, plot_w, plot_h);
        }
        if legend_right {
            render_legend_right(
                &mut svg,
                chart,
                x + w - legend_w,
                right_legend_y,
                right_legend_h,
            );
        } else {
            render_legend(
                &mut svg,
                chart,
                x + FRAME_PAD * 0.8,
                y + h - legend_h,
                w - FRAME_PAD * 1.6,
                legend_h,
                &legend_layout,
            );
        }
        svg.push_str("</g></g>\n");
        return svg;
    }

    // 콤보 또는 이중축이면 조합 렌더
    if chart.is_combo() || chart.has_secondary_axis {
        render_combo(&mut svg, chart, plot_x, plot_y, plot_w, plot_h, &layout);
    } else {
        match chart.chart_type {
            OoxmlChartType::Column => render_bars(
                &mut svg, chart, plot_x, plot_y, plot_w, plot_h, false, &layout,
            ),
            OoxmlChartType::Bar => render_bars(
                &mut svg, chart, plot_x, plot_y, plot_w, plot_h, true, &layout,
            ),
            OoxmlChartType::Line => {
                render_line(&mut svg, chart, plot_x, plot_y, plot_w, plot_h, &layout)
            }
            OoxmlChartType::Scatter => {
                render_scatter(&mut svg, chart, plot_x, plot_y, plot_w, plot_h, &layout)
            }
            OoxmlChartType::Stock => {
                render_stock(&mut svg, chart, plot_x, plot_y, plot_w, plot_h, &layout)
            }
            _ => {}
        }
    }

    if legend_right {
        render_legend_right(
            &mut svg,
            chart,
            x + w - legend_w,
            right_legend_y,
            right_legend_h,
        );
    } else {
        render_legend(
            &mut svg,
            chart,
            x + FRAME_PAD * 0.8,
            y + h - legend_h,
            w - FRAME_PAD * 1.6,
            legend_h,
            &legend_layout,
        );
    }
    svg.push_str("</g></g>\n");
    svg
}

fn render_fallback(chart: &OoxmlChart, x: f64, y: f64, w: f64, h: f64) -> String {
    let label = format!("차트 ({})", chart.chart_type.label());
    format!(
        "<g class=\"hwp-ooxml-chart-fallback\"><rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"#f0f0f0\" stroke=\"#707070\" stroke-width=\"1\" stroke-dasharray=\"6 3\"/><text x=\"{:.2}\" y=\"{:.2}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#707070\" text-anchor=\"middle\" dominant-baseline=\"central\">{}</text></g>\n",
        x, y, w, h,
        x + w / 2.0, y + h / 2.0,
        xml_escape(&label)
    )
}

fn series_color(s: &OoxmlSeries, idx: usize) -> String {
    color_hex(s.color.unwrap_or_else(|| palette(idx)))
}

/// 시리즈 부분집합의 원시 값 범위 (0-baseline clamp + 퇴화 방어, nice 반올림 전)
fn raw_value_bounds<'a>(series: impl Iterator<Item = &'a OoxmlSeries>) -> (f64, f64) {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for s in series {
        for (index, &v) in s.values.iter().enumerate() {
            if s.missing_values.binary_search(&index).is_ok() {
                continue;
            }
            if v < min {
                min = v;
            }
            if v > max {
                max = v;
            }
        }
    }
    if !min.is_finite() {
        min = 0.0;
    }
    if !max.is_finite() {
        max = 1.0;
    }
    if min > 0.0 {
        min = 0.0;
    }
    if max == min {
        max = min + 1.0;
    }
    (min, max)
}

/// 시리즈 부분집합의 원 최솟값 (0 clamp 전). 값이 없으면 0.
fn raw_data_min<'a>(series: impl Iterator<Item = &'a OoxmlSeries>) -> f64 {
    let min = series
        .flat_map(|s| {
            s.values
                .iter()
                .enumerate()
                .filter(|(index, _)| s.missing_values.binary_search(index).is_err())
                .map(|(_, value)| *value)
        })
        .fold(f64::INFINITY, f64::min);
    if min.is_finite() {
        min
    } else {
        0.0
    }
}

/// raw 간격에 가장 가까운 "깔끔한" 눈금 간격 (1/2/5/10 × 10^n, 반올림 임계 1.5/3/7)
fn floor_nice_step(raw: f64) -> f64 {
    let mag = 10f64.powf(raw.abs().log10().floor());
    let norm = raw / mag;
    let step = if norm < 1.5 {
        1.0
    } else if norm < 3.0 {
        2.0
    } else if norm < 7.0 {
        5.0
    } else {
        10.0
    };
    step * mag
}

/// 세로 값축 눈금 목표 칸수 (한컴 2022 실측: 세로막대/선의 값축은 ~3칸 — 5.0→0~6
/// step 2, 누적 12.3→0~15 step 5)
const VERTICAL_AXIS_TICKS: f64 = 3.0;
/// 가로 값축·scatter 양축 눈금 목표 칸수 (실측: 가로 누적 12.3→0~14 step 2,
/// 가로 묶은 5.0→0~6 step 1, scatter X 2.6→0~3 step 0.5)
const HORIZONTAL_AXIS_TICKS: f64 = 5.0;

/// min~max 구간을 "깔끔한" 눈금으로 확장하고 `(min', max', step)`을 반환.
///
/// 한컴 정합(C1c #1882 갭④, 시각판정 실측 보강): 데이터 max가 step 경계에 정확히
/// 걸리면 **+1 step headroom**(step은 유지 — 가로 묶은막대 5.0→0~6 step 1 실측).
/// 눈금 밀도는 축 방향별 target_ticks로 제어(세로 3칸/가로·scatter 5칸) — 같은
/// 데이터(합 12.3)가 세로 누적 0~15 step 5, 가로 누적 0~14 step 2로 실측됨.
/// 3차원 계열의 고유 축(묶은 0~5 무헤드룸/누적 0~20 과헤드룸)은 2D 근사 범위 밖(C2).
fn nice_axis(min: f64, max: f64, target_ticks: f64) -> (f64, f64, f64) {
    let (new_min, mut new_max, step) = nice_axis_no_headroom(min, max, target_ticks);
    if (new_max - max).abs() < step * 1e-6 {
        new_max += step; // 경계 headroom +1 step (step 유지)
    }
    (new_min, new_max, step)
}

/// `nice_axis`의 경계 headroom 없는 변형 — 한컴 3D 묶은막대 실측(세로·가로 모두
/// 0~5: 데이터 max 5.0이 step 1 경계에 걸려도 확장하지 않음)용.
fn nice_axis_no_headroom(min: f64, max: f64, target_ticks: f64) -> (f64, f64, f64) {
    if max <= min {
        return (min, max, 1.0);
    }
    let step = floor_nice_step((max - min) / target_ticks);
    let new_min = (min / step).floor() * step;
    let new_max = (max / step).ceil() * step;
    (new_min, new_max, step)
}

/// 분산형 수치축 범위 `(min, max, step)`. 양수 데이터는 **0 기준선으로 clamp**한다 —
/// 한컴 분산형 PDF 정합(정답지 X·Y 모두 0부터: 표식만있는분산형 X 0~3·Y 0~5).
/// 막대·선의 공통 축 계획과 동일한 0-baseline 동작이라 차트 종류 간 일관성도
/// 확보. nice_axis로 눈금 정리(경계 headroom 포함, C1c #1882 갭④). — C1b #1660.
fn scatter_range(vals: impl Iterator<Item = f64>) -> (f64, f64, f64) {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for v in vals {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    if !min.is_finite() {
        min = 0.0;
    }
    if !max.is_finite() {
        max = 1.0;
    }
    if min > 0.0 {
        min = 0.0; // 양수 데이터는 0 기준선 (한컴 분산형 정합)
    }
    if (max - min).abs() < 1e-9 {
        max = min + 1.0;
    }
    nice_axis(min, max, HORIZONTAL_AXIS_TICKS)
}

// ---------------- Bar / Column (단일 축) ----------------

fn render_bars(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    horizontal: bool,
    layout: &CartesianLayout,
) {
    let stacked = matches!(
        chart.grouping,
        BarGrouping::Stacked | BarGrouping::PercentStacked
    );
    let percent = chart.grouping == BarGrouping::PercentStacked;

    let cat_count = chart.categories.len().max(
        chart
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0),
    );
    if cat_count == 0 {
        return;
    }
    let ser_count = chart.series.len().max(1);

    let (vmin, vmax, vstep) = layout.scales.primary.tuple();
    let value_axis = axis_at(
        chart,
        if horizontal {
            AxisPos::Bottom
        } else {
            AxisPos::Left
        },
    );

    if chart.is_3d {
        // 3D는 시어 투영 기반 별도 경로 — 축 범위(vmin/vmax/vstep)는 위에서
        // 플롯 rect 기준으로 이미 확정(#1882 앵커 무접촉). 배치·방·압출만
        // 투영 좌표로 수행. (C2b #2278 v2)
        render_bars_3d(
            svg, chart, px, py, pw, ph, horizontal, stacked, percent, cat_count, ser_count, layout,
        );
        return;
    }

    svg.push_str(&plot_rect(chart, px, py, pw, ph));

    render_value_grid(
        svg,
        chart,
        px,
        py,
        pw,
        ph,
        vmin,
        vmax,
        vstep,
        value_axis
            .format_code
            .as_deref()
            .or_else(|| chart.series.first().and_then(|s| s.format_code.as_deref())),
        horizontal,
        false,
        percent,
        false,
    );

    // [#6624] 밴드 안 막대 묶음 폭 = 밴드 × n/(n + gapWidth/100). gapWidth(기본 150)는
    // 막대 하나 폭에 대한 밴드 사이 간격 비율(OOXML `c:gapWidth`). 누적은 막대 하나(n=1)라
    // 밴드의 0.4 (한/글 실측 누적세로 31.5/82 = 0.38, 묶은세로 3×18/82 = 0.66).
    let n_eff = if stacked { 1.0 } else { ser_count as f64 };
    let gap = chart
        .bar_gap_width
        .unwrap_or(OOXML_DEFAULT_GAP_PERCENT)
        .max(0.0)
        / 100.0;
    let cat_span = if horizontal { ph } else { pw } / cat_count as f64;
    let bar_span_total = cat_span * n_eff / (n_eff + gap);

    // 가로 막대는 카테고리를 아래→위로 배치 (한컴 실측: 항목 1이 맨 아래).
    // 세로는 왼→오른쪽 그대로.
    let cat_slot = |ci: usize| -> f64 {
        let idx = if horizontal { cat_count - 1 - ci } else { ci };
        cat_span * idx as f64
    };

    let zero_fraction = layout.scales.primary.zero_fraction();
    let zero_x = px + pw * zero_fraction;
    let zero_y = py + ph * (1.0 - zero_fraction);
    let mut data_labels = String::new();
    // 이웃 범주의 막대 사이에서 같은 계열의 끝을 잇는 선(`c:serLines`).
    let mut series_ends = vec![Vec::<Option<f64>>::new(); cat_count];
    if stacked {
        // 누적: 카테고리당 단일 막대, 시리즈를 아래/왼쪽부터 쌓음.
        // percent → 카테고리 합으로 정규화(전체 길이 = 100%), stacked → vmax로 정규화.
        for (ci, ends) in series_ends.iter_mut().enumerate() {
            let denom = if percent {
                let s = category_positive_sum(chart, ci);
                if s > 0.0 {
                    s
                } else {
                    1.0
                }
            } else {
                (vmax - vmin).max(1e-9)
            };
            let mut positive_acc = 0.0_f64;
            let mut negative_acc = 0.0_f64;
            let mut preceding_label_y = None::<f64>;
            for (si, ser) in chart.series.iter().enumerate() {
                if ser.missing_values.binary_search(&ci).is_ok() {
                    ends.push(None);
                    continue;
                }
                let signed_value = ser.values.get(ci).copied().unwrap_or(0.0);
                let v = signed_value.abs();
                let acc = if signed_value < 0.0 {
                    negative_acc
                } else {
                    positive_acc
                };
                let color = ser
                    .point_colors
                    .get(&ci)
                    .copied()
                    .map(color_hex)
                    .unwrap_or_else(|| series_color(ser, si));
                let base = zero_x;
                // 셀 시작: 가로=세로축(py) 기준, 세로=가로축(px) 기준
                let cell = if horizontal { py } else { px }
                    + cat_slot(ci)
                    + (cat_span - bar_span_total) / 2.0;
                if horizontal {
                    let seg = pw * (v / denom);
                    let start_x = if signed_value < 0.0 {
                        base - acc - seg
                    } else {
                        base + acc
                    };
                    ends.push(Some(if signed_value < 0.0 {
                        start_x
                    } else {
                        start_x + seg
                    }));
                    svg.push_str(&format!(
                        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" {}/>\n",
                        start_x, cell.min(cell + bar_span_total), seg, bar_span_total.abs(), color, line_attr(ser.shape_line, "")
                    ));
                    let label = if v > 0.0 {
                        data_label_text(ser, ci, signed_value)
                    } else {
                        None
                    };
                    if let Some(label) = label {
                        let font = data_label_font_px(chart, ser);
                        // 가운데(ctr)는 조각 중심에, 안쪽 끝(inEnd)은 끝에 글줄을 맞춘다.
                        let (label_x, anchor) = match ser.data_label_position.as_deref() {
                            Some("ctr") => (base + acc + seg / 2.0, "middle"),
                            Some("inEnd") => (base + acc + seg - 2.0, "end"),
                            Some("inBase") => (base + acc + 2.0, "start"),
                            _ => (base + acc + seg + 2.0, "start"),
                        };
                        // 선언한 글자색은 그대로 쓰고, 색이 없을 때만 흰 테두리로 막대와 구별한다.
                        let paint = ser.data_label_color.map_or_else(
                            || "fill=\"#000000\" stroke=\"#ffffff\" stroke-width=\"1.5\" paint-order=\"stroke\"".to_owned(),
                            |color| format!("fill=\"{}\"", color_hex(color)),
                        );
                        data_labels.push_str(&format!(
                            "<text class=\"hwp-chart-data-label\" x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" {} text-anchor=\"{}\">{}</text>\n",
                            label_x,
                            cell + bar_span_total / 2.0 + font * 0.35,
                            font,
                            paint,
                            anchor,
                            xml_escape(&label)
                        ));
                    }
                    if signed_value < 0.0 {
                        negative_acc += seg;
                    } else {
                        positive_acc += seg;
                    }
                } else {
                    let seg = ph * (v / denom);
                    let by = if signed_value < 0.0 {
                        zero_y + acc
                    } else {
                        zero_y - acc - seg
                    };
                    ends.push(Some(if signed_value < 0.0 { by + seg } else { by }));
                    svg.push_str(&format!(
                        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" {}/>\n",
                        cell, by.min(by + seg), bar_span_total, seg.abs(), color, line_attr(ser.shape_line, "")
                    ));
                    let label = if v > 0.0 {
                        data_label_text(ser, ci, signed_value)
                    } else {
                        None
                    };
                    if let Some(label) = label {
                        let font = data_label_font_px(chart, ser);
                        let label_y = match ser.data_label_position.as_deref() {
                            Some("ctr") => by + seg / 2.0 + font * 0.35,
                            Some("inEnd") => by + font,
                            Some("inBase") => by + seg - 2.0,
                            // SVG 텍스트의 y좌표는 기준선이다. 한컴의 outEnd는
                            // 바로 윗 조각을 침범하지 않도록 글자 한 줄을 더 올린다.
                            Some("outEnd") => by - font - 2.0,
                            _ => by - 2.0,
                        };
                        let label_y = if ser.data_label_position.as_deref() == Some("outEnd") {
                            let packed_y = preceding_label_y
                                .map(|previous| label_y.min(previous - font * 0.9))
                                .unwrap_or(label_y);
                            preceding_label_y = Some(packed_y);
                            packed_y
                        } else {
                            label_y
                        };
                        // outEnd 라벨은 누적 차트의 다음 계열 위에 놓일 수 있다.
                        // 실제 글자 중심이 검은 면에 들어가면 밝은 글자를 사용한다.
                        let label_middle = label_y - font * 0.4;
                        let mut fill_bottom = zero_y;
                        let mut label_fill = "#000000";
                        for (paint_idx, paint_series) in chart.series.iter().enumerate() {
                            let paint_value =
                                paint_series.values.get(ci).copied().unwrap_or(0.0).max(0.0);
                            let fill_top = fill_bottom - ph * (paint_value / denom);
                            if label_middle >= fill_top && label_middle <= fill_bottom {
                                let rgb = paint_series.color.unwrap_or_else(|| palette(paint_idx));
                                let r = (rgb >> 16) & 0xff;
                                let g = (rgb >> 8) & 0xff;
                                let b = rgb & 0xff;
                                if 299 * r + 587 * g + 114 * b < 100_000 {
                                    label_fill = "#ffffff";
                                }
                                break;
                            }
                            fill_bottom = fill_top;
                        }
                        data_labels.push_str(&format!(
                            "<text class=\"hwp-chart-data-label\" x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" text-anchor=\"middle\">{}</text>\n",
                            cell + bar_span_total / 2.0,
                            label_y,
                            font,
                            label_fill,
                            xml_escape(&label)
                        ));
                    }
                    if signed_value < 0.0 {
                        negative_acc += seg;
                    } else {
                        positive_acc += seg;
                    }
                }
            }
        }
    } else {
        let bar_w = bar_span_total / ser_count as f64;
        for ci in 0..cat_count {
            for (si, ser) in chart.series.iter().enumerate() {
                if ser.missing_values.binary_search(&ci).is_ok() {
                    continue;
                }
                let v = *ser.values.get(ci).unwrap_or(&0.0);
                let t = if vmax > vmin {
                    (v - vmin) / (vmax - vmin)
                } else {
                    0.0
                };
                let color = ser
                    .point_colors
                    .get(&ci)
                    .copied()
                    .map(color_hex)
                    .unwrap_or_else(|| series_color(ser, si));
                if horizontal {
                    // 슬롯 내 세로 배치: 계열1이 맨 아래 (정답지 실측 — 위→아래 =
                    // 계열3→1, 범례 역순과 시각 일치. #2277 stage3)
                    let cy = py
                        + cat_slot(ci)
                        + (cat_span - bar_span_total) / 2.0
                        + bar_w * (ser_count - 1 - si) as f64;
                    let bx = px + pw * t.min(zero_fraction);
                    let bw = pw * (t - zero_fraction).abs();
                    svg.push_str(&format!(
                        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" {}/>\n",
                        bx, cy.min(cy + bar_w * 0.95), bw, (bar_w * 0.95).abs(), color, line_attr(ser.shape_line, "")
                    ));
                } else {
                    let cx =
                        px + cat_slot(ci) + (cat_span - bar_span_total) / 2.0 + bar_w * si as f64;
                    let value_y = py + ph * (1.0 - t);
                    let bh = (value_y - zero_y).abs();
                    let by = value_y.min(zero_y);
                    svg.push_str(&format!(
                        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" {}/>\n",
                        cx, by, bar_w * 0.95, bh, color, line_attr(ser.shape_line, "")
                    ));
                }
            }
        }
    }

    if let Some(line) = chart.bar_series_lines.filter(|_| stacked) {
        let attr = line_attr(line, hancom_default::GRID_STYLE);
        let near = |ci: usize| {
            let origin = if horizontal { py } else { px };
            origin + cat_slot(ci) + (cat_span - bar_span_total) / 2.0
        };
        for ci in 1..cat_count {
            // 화면에서 앞에 놓인 막대의 뒤 모서리에서 뒤 막대의 앞 모서리까지 잇는다.
            let (first, second) = if near(ci - 1) < near(ci) {
                (ci - 1, ci)
            } else {
                (ci, ci - 1)
            };
            let (from, to) = (near(first) + bar_span_total, near(second));
            for (a, b) in series_ends[first].iter().zip(&series_ends[second]) {
                let (Some(a), Some(b)) = (a, b) else { continue };
                let (x1, y1, x2, y2) = if horizontal {
                    (*a, from, *b, to)
                } else {
                    (from, *a, to, *b)
                };
                svg.push_str(&format!(
                    "<line class=\"hwp-chart-series-line\" x1=\"{x1:.2}\" y1=\"{y1:.2}\" x2=\"{x2:.2}\" y2=\"{y2:.2}\" {attr}/>\n"
                ));
            }
        }
    }

    // 스택 위 경계에 놓인 값 라벨은 다음 계열의 막대가 덮지 않도록 마지막에 칠한다.
    svg.push_str(&data_labels);
    render_category_labels(
        svg,
        chart,
        px,
        py,
        pw,
        ph,
        cat_count,
        horizontal,
        layout.category,
    );
}

/// 한 카테고리의 (양수) 시리즈 값 합. 누적 막대 축/정규화에 사용.
fn category_positive_sum(chart: &OoxmlChart, ci: usize) -> f64 {
    chart
        .series
        .iter()
        .map(|s| s.values.get(ci).copied().unwrap_or(0.0).max(0.0))
        .sum()
}

// ---------------- Line (단일 축) ----------------

// #10687 한컴에서 막대를 꺾은선으로 바꾸면 도표의 표식은 켜져도
// 개별 계열은 symbol=none이다. 그래프의 점과 범례에 같은 규칙을 적용한다.
fn show_line_markers(chart: &OoxmlChart, series: &OoxmlSeries) -> bool {
    chart.chart_type == OoxmlChartType::Line
        && chart.line_markers
        && series.marker_symbol != SeriesMarker::None
}

fn render_line(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    layout: &CartesianLayout,
) {
    let stacked = matches!(
        chart.line_grouping,
        BarGrouping::Stacked | BarGrouping::PercentStacked
    );
    let percent = chart.line_grouping == BarGrouping::PercentStacked;

    let max_len = chart
        .series
        .iter()
        .map(|s| s.values.len())
        .max()
        .unwrap_or(0);
    if max_len < 2 {
        return;
    }

    let (vmin, vmax, vstep) = layout.scales.primary.tuple();

    svg.push_str(&plot_rect(chart, px, py, pw, ph));
    render_value_grid(
        svg,
        chart,
        px,
        py,
        pw,
        ph,
        vmin,
        vmax,
        vstep,
        chart.series.first().and_then(|s| s.format_code.as_deref()),
        false,
        false,
        percent,
        false,
    );

    // x 배치: 카테고리 슬롯 중앙 (한컴 정합, XML crossBetween=between —
    // 첫/끝 점이 플롯 가장자리가 아닌 반 슬롯 안쪽. 카테고리 라벨과 동일 공식.
    // 작업지시자 시각판정 반영, C1d #2129)
    let cat_span = pw / max_len as f64;
    let mut cum = vec![0.0_f64; max_len]; // 카테고리별 누적값 (값공간)
    let mut data_labels = String::new();
    for (si, ser) in chart.series.iter().enumerate() {
        let color = series_color(ser, si);
        let mut points: Vec<(f64, f64)> = Vec::with_capacity(ser.values.len());
        for (i, &v) in ser.values.iter().enumerate() {
            if ser.missing_values.binary_search(&i).is_ok() {
                points.push((f64::NAN, f64::NAN));
                continue;
            }
            let val = if stacked {
                cum[i] += v.max(0.0); // 음수 clamp — render_bars 누적과 동일 정책
                if percent {
                    let sum = category_positive_sum(chart, i);
                    if sum > 0.0 {
                        cum[i] / sum * 100.0
                    } else {
                        0.0 // 합 0 카테고리 → 0% (막대 denom=1.0 가드와 동등)
                    }
                } else {
                    cum[i]
                }
            } else {
                v
            };
            let t = if vmax > vmin {
                (val - vmin) / (vmax - vmin)
            } else {
                0.0
            };
            points.push((px + cat_span * (i as f64 + 0.5), py + ph - ph * t));
        }
        push_line_data_labels(&mut data_labels, chart, ser, &points, layout.frame);
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\"/>\n",
            polyline_path(&points),
            color,
            series_line_px(ser)
        ));
        if show_line_markers(chart, ser) {
            for &(mx, my) in &points {
                if !mx.is_finite() || !my.is_finite() {
                    continue;
                }
                push_line_marker(svg, si, mx, my, &color);
            }
        }
    }

    // 뒤 계열의 선이 앞 계열의 값 레이블을 덮지 않게 마지막에 칠한다.
    svg.push_str(&data_labels);
    render_category_labels(svg, chart, px, py, pw, ph, max_len, false, layout.category);
}

/// 꺾은선 점과 값 레이블 상자 사이의 간격(px).
const LINE_LABEL_GAP: f64 = 7.5;

/// 꺾은선 점마다 저장된 자리에 값 레이블을 놓는다.
///
/// 한컴 2020 Print(문서 #77 3쪽과 그 차트를 옮긴 합성 문서, 10pt): `t` 는 점 가운데 위로 글자 밑선이
/// 10.7px, `r` 은 점에서 7.6px 오른쪽에서 시작하고 숫자의 세로 가운데가 점과 같다. 점별
/// `manualLayout` 은 그 자리에서 차트 상자 비율만큼 더 옮긴다.
fn push_line_data_labels(
    svg: &mut String,
    chart: &OoxmlChart,
    ser: &OoxmlSeries,
    points: &[(f64, f64)],
    frame: [f64; 2],
) {
    let font = data_label_font_px(chart, ser);
    let middle = font * 0.36;
    for (index, &(px, py)) in points.iter().enumerate() {
        if !px.is_finite() || !py.is_finite() {
            continue;
        }
        let Some(label) = data_label_text(ser, index, ser.values[index]) else {
            continue;
        };
        let position = ser
            .data_label_point_positions
            .get(&index)
            .or(ser.data_label_position.as_ref())
            .map_or("r", String::as_str);
        let (dx, dy, anchor) = match position {
            "t" => (0.0, -LINE_LABEL_GAP - font * 0.24, "middle"),
            "b" => (0.0, LINE_LABEL_GAP + font * 0.96, "middle"),
            "l" => (-LINE_LABEL_GAP, middle, "end"),
            "ctr" => (0.0, middle, "middle"),
            _ => (LINE_LABEL_GAP, middle, "start"),
        };
        let (ox, oy) = ser
            .data_label_point_offsets
            .get(&index)
            .copied()
            .unwrap_or_default();
        svg.push_str(&format!(
            "<text class=\"hwp-chart-data-label\" x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" text-anchor=\"{}\">{}</text>\n",
            px + dx + ox * frame[0],
            py + dy + oy * frame[1],
            font,
            text_color(chart, None),
            anchor,
            xml_escape(&label)
        ));
    }
}

// ---------------- Stock (주식형, hiLowLines/upDownBars) ----------------

/// stock (주식형). 계열 역할은 **위치가 아니라 그리기 장치가 정한다** — OOXML 본래 의미:
/// `c:hiLowLines` 는 그 카테고리의 **전 계열 최소↔최대**, `c:upDownBars` 는 **첫 계열↔끝 계열**.
/// 정답지 정합: 검정 고저선 + 캔들(하락=진회색 채움/상승=흰 채움+검정 테두리) + 마커
/// (마커 사이클·팔레트 폴백이 ▲회색/×노랑을 자동 결정 — `c:symbol val="none"` 계열은 무마커).
///
/// [#6053] 예전에는 역할을 순서로 고정했다(3계열=고/저/종, 4계열=시/고/저/종, 그 밖은
/// `render_line` 폴백). 한컴 실측이 그 규약을 반증한다:
/// - 5계열에서도 캔들·고저선이 남고 고저선이 **추가 계열의 낮은 값까지** 내려온다
///   (`pdf/issue6037/engine/시가고가저가종가-중간계열추가-hwpx.pdf`).
/// - 3계열이어도 `upDownBars` 가 남아 있으면 몸통이 **첫↔끝**으로 다시 잡힌다
///   (`samples/issue6037/MANIFEST.json` `finding.first_end`).
/// - 4계열 HLC(`고가저가종가-꼬리계열추가`)는 옛 `(hi=1, lo=2)` 가 저가↔종가를 집어 **틀렸다**.
///
/// 코퍼스 3·4계열(`고가저가종가`·`시가고가저가종가`)에서는 이 규칙이 옛 위치 매핑과 카테고리마다
/// **같은 값**을 낸다 — 그래서 기존 정답지 정합이 그대로 유지된다. (C2a #2277)
fn render_stock(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    layout: &CartesianLayout,
) {
    let cat_count = chart.categories.len().max(
        chart
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0),
    );
    if cat_count == 0 {
        return;
    }

    let (vmin, vmax, vstep) = layout.scales.primary.tuple();

    svg.push_str(&plot_rect(chart, px, py, pw, ph));
    render_value_grid(
        svg,
        chart,
        px,
        py,
        pw,
        ph,
        vmin,
        vmax,
        vstep,
        chart.series.first().and_then(|s| s.format_code.as_deref()),
        false,
        false,
        false,
        false,
    );

    let y_of = |v: f64| -> f64 {
        let t = if vmax > vmin {
            (v - vmin) / (vmax - vmin)
        } else {
            0.0
        };
        py + ph - ph * t
    };
    // 고저선의 양끝 — 그 카테고리에 값을 가진 **전 계열**의 최소·최대.
    let hi_lo = |ci: usize| -> Option<(f64, f64)> {
        let mut vals = chart
            .series
            .iter()
            .filter(|s| s.missing_values.binary_search(&ci).is_err())
            .filter_map(|s| s.values.get(ci).copied());
        let first = vals.next()?;
        Some(vals.fold((first, first), |(lo, hi), v| (lo.min(v), hi.max(v))))
    };
    // 캔들 몸통 — 첫 계열↔끝 계열. 계열이 하나면 짝이 없어 몸통을 세울 수 없다.
    let open_close = |ci: usize| -> Option<(f64, f64)> {
        if chart.series.len() < 2 {
            return None;
        }
        let first = chart.series.first()?;
        let last = chart.series.last()?;
        if first.missing_values.binary_search(&ci).is_ok()
            || last.missing_values.binary_search(&ci).is_ok()
        {
            return None;
        }
        let open = first.values.get(ci).copied()?;
        let close = last.values.get(ci).copied()?;
        Some((open, close))
    };
    let cat_span = pw / cat_count as f64;
    // 캔들 폭 = cat_span / (1 + gapWidth/100) — 정답지 gapWidth=150 → 슬롯의 40%
    let gap = chart
        .up_down_gap_width
        .unwrap_or(OOXML_DEFAULT_GAP_PERCENT)
        .max(0.0);
    let candle_w = cat_span / (1.0 + gap / 100.0);

    for ci in 0..cat_count {
        let x = px + cat_span * (ci as f64 + 0.5);
        if chart.has_hi_low_lines {
            if let Some((lo, hi)) = hi_lo(ci) {
                svg.push_str(&format!(
                    "<line class=\"hwp-stock-hilow\" x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#000000\" stroke-width=\"1\"/>\n",
                    x,
                    y_of(hi),
                    x,
                    y_of(lo)
                ));
            }
        }
        if chart.has_up_down_bars {
            if let Some((open, close)) = open_close(ci) {
                let top = y_of(open.max(close));
                let bot = y_of(open.min(close));
                // 하락(종<시)=진회색 채움(#404040 근사 — 시각판정에서 픽셀 실측 확정),
                // 상승·동률=흰 채움+검정 테두리 (동률은 미실측 — 상승 처리 고정).
                let (fill, stroke) = if close < open {
                    ("#404040", "none")
                } else {
                    ("#ffffff", "#000000")
                };
                svg.push_str(&format!(
                    "<rect class=\"hwp-stock-candle\" x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>\n",
                    x - candle_w / 2.0,
                    top,
                    candle_w,
                    (bot - top).max(0.5),
                    fill,
                    stroke
                ));
            }
        }
    }

    // [#6053] 계열 선: `a:ln > a:noFill` 이 없는 계열만. 코퍼스 주식형은 계열 전건이
    // noFill 이라 아무것도 안 그려지고(기존 그림 불변), 한컴 편집기가 새로 더한 계열처럼
    // 표기가 없는 계열만 선을 얻는다 — 한컴이 그 계열을 선으로 그리는 것과 같다.
    // 고저선·캔들 위, 마커 아래에 둔다.
    for (si, ser) in chart.series.iter().enumerate() {
        if ser.line_none || ser.values.is_empty() {
            continue;
        }
        let points: Vec<(f64, f64)> = ser
            .values
            .iter()
            .enumerate()
            .map(|(ci, &v)| {
                if ser.missing_values.binary_search(&ci).is_ok() {
                    (f64::NAN, f64::NAN)
                } else {
                    (px + cat_span * (ci as f64 + 0.5), y_of(v))
                }
            })
            .collect();
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\"/>\n",
            polyline_path(&points),
            series_color(ser, si),
            series_line_px(ser)
        ));
    }

    // 마커: Auto/Named 계열만 (코퍼스 = 종가만 Auto). 고저선/캔들 위에 그린다.
    for (si, ser) in chart.series.iter().enumerate() {
        if !matches!(
            ser.marker_symbol,
            SeriesMarker::Auto | SeriesMarker::Named(_)
        ) {
            continue;
        }
        let color = series_color(ser, si);
        for (ci, &v) in ser.values.iter().enumerate() {
            if ser.missing_values.binary_search(&ci).is_ok() {
                continue;
            }
            let x = px + cat_span * (ci as f64 + 0.5);
            push_marker(svg, "hwp-chart-marker", si, x, y_of(v), 3.5, &color);
        }
    }

    render_category_labels(
        svg,
        chart,
        px,
        py,
        pw,
        ph,
        cat_count,
        false,
        layout.category,
    );
}

// ---------------- Scatter (분산형, 2 수치축) ----------------

fn render_scatter(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    layout: &CartesianLayout,
) {
    // 전 시리즈가 (x,y) 쌍을 못 만들면 격자도 의미 없음 → 조기 종료.
    // (상위 <g class="hwp-ooxml-chart">는 이미 출력되어 placeholder는 안 뜸)
    if chart
        .series
        .iter()
        .all(|s| s.x_values.is_empty() || s.values.is_empty())
    {
        return;
    }

    let (xmin, xmax, xstep) = layout.scales.secondary.tuple();
    let (ymin, ymax, ystep) = layout.scales.primary.tuple();
    let xspan = (xmax - xmin).max(1e-9);
    let yspan = (ymax - ymin).max(1e-9);

    // 플롯 배경
    svg.push_str(&plot_rect(chart, px, py, pw, ph));
    // X축(하단, 수직 격자선) + Y축(좌측, 수평 격자선) — 둘 다 수치축, 소수 라벨
    render_value_grid(
        svg, chart, px, py, pw, ph, xmin, xmax, xstep, None, true, false, false, true,
    );
    render_value_grid(
        svg, chart, px, py, pw, ph, ymin, ymax, ystep, None, false, false, false, true,
    );

    let (show_line, smooth, show_markers) = chart.scatter_style.flags();

    for (si, ser) in chart.series.iter().enumerate() {
        let color = series_color(ser, si);
        // (x,y) 픽셀 좌표. 데이터 순서 유지(x 정렬 안 함), 길이 불일치 시 짧은 쪽으로 절단.
        let points: Vec<(f64, f64)> = ser
            .x_values
            .iter()
            .zip(ser.values.iter())
            .enumerate()
            .map(|(index, (&x, &y))| {
                if ser.missing_values.binary_search(&index).is_ok()
                    || ser.missing_x_values.binary_search(&index).is_ok()
                {
                    return (f64::NAN, f64::NAN);
                }
                (
                    px + pw * (x - xmin) / xspan,
                    py + ph - ph * (y - ymin) / yspan,
                )
            })
            .collect();
        if points.is_empty() {
            continue;
        }

        if show_line && points.len() >= 2 {
            let d = if smooth {
                points
                    .split(|(x, y)| !x.is_finite() || !y.is_finite())
                    .filter(|part| !part.is_empty())
                    .map(smooth_path)
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                polyline_path(&points)
            };
            svg.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\"/>\n",
                d,
                color,
                series_line_px(ser)
            ));
        }
        if show_markers {
            // 계열 사이클 글리프 ◆■▲× — 정답지 실측(표식만있는분산형: 계열1 ◆/계열2 ■).
            // 반경 4.5 = 라인(3.5)보다 큰 실측 근사, 시각판정 조정 여지. (C2a #2277)
            for &(xp, yp) in &points {
                if !xp.is_finite() || !yp.is_finite() {
                    continue;
                }
                push_marker(svg, "hwp-chart-marker", si, xp, yp, 4.5, &color);
            }
        }
    }
}

/// 마커 경로. 계열 인덱스 사이클 ◆■▲× — 한컴 기본 (정답지 실측: 라인 ◆■▲
/// C1d #2129, OHLC 종가 ×·scatter ◆■ C2a #2277). 반환 `(d, stroke 기반 여부)` —
/// ×는 채움 없는 열린 경로라 stroke=계열색으로 그린다. `r`=명목 반경, ■/×는
/// 하프폭 `r-0.5` (종전 ◆3.5/■3.0 비율 유지 — 출력 바이트 보존).
fn marker_path(si: usize, cx: f64, cy: f64, r: f64) -> (String, bool) {
    let h = r - 0.5;
    match si % 4 {
        0 => (
            // ◆ 다이아몬드
            format!(
                "M{:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2} Z",
                cx,
                cy - r,
                cx + r,
                cy,
                cx,
                cy + r,
                cx - r,
                cy
            ),
            false,
        ),
        1 => (
            // ■ 정사각형
            format!(
                "M{:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2} Z",
                cx - h,
                cy - h,
                cx + h,
                cy - h,
                cx + h,
                cy + h,
                cx - h,
                cy + h
            ),
            false,
        ),
        2 => (
            // ▲ 삼각형
            format!(
                "M{:.2},{:.2} L{:.2},{:.2} L{:.2},{:.2} Z",
                cx,
                cy - r,
                cx + r,
                cy + r * 0.8,
                cx - r,
                cy + r * 0.8
            ),
            false,
        ),
        _ => (
            // × 두 대각선 열린 경로 — OHLC 종가 정답지 실측 (C2a #2277, 종전 원 폴백 교체)
            format!(
                "M{:.2},{:.2} L{:.2},{:.2} M{:.2},{:.2} L{:.2},{:.2}",
                cx - h,
                cy - h,
                cx + h,
                cy + h,
                cx + h,
                cy - h,
                cx - h,
                cy + h
            ),
            true,
        ),
    }
}

/// 마커 1개 방출. 채움형(◆■▲)=fill 계열색+흰 테두리, stroke 기반(×)=fill 없이
/// stroke 계열색. `class`로 데이터 마커("hwp-chart-marker")와 범례 글리프
/// ("hwp-legend-glyph", 4단계)를 구분 — issue_2129 마커 카운트 오염 방지. (C2a #2277)
fn push_marker(svg: &mut String, class: &str, si: usize, cx: f64, cy: f64, r: f64, color: &str) {
    let (d, stroke_based) = marker_path(si, cx, cy, r);
    if stroke_based {
        svg.push_str(&format!(
            "<path class=\"{}\" d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\"/>\n",
            class, d, color
        ));
    } else {
        svg.push_str(&format!(
            "<path class=\"{}\" d=\"{}\" fill=\"{}\" stroke=\"#ffffff\" stroke-width=\"1\"/>\n",
            class, d, color
        ));
    }
}

/// 라인 차트 표식(마커) — `marker_path` 사이클, 반경 3.5(정답지 근사, 시각판정
/// 조정 여지). (C1d #2129)
fn push_line_marker(svg: &mut String, si: usize, cx: f64, cy: f64, color: &str) {
    push_marker(svg, "hwp-chart-marker", si, cx, cy, 3.5, color);
}

/// 직선 폴리라인 path (`M…L…`).
fn polyline_path(points: &[(f64, f64)]) -> String {
    let mut d = String::new();
    let mut start = true;
    for (x, y) in points {
        if !x.is_finite() || !y.is_finite() {
            start = true;
            continue;
        }
        d.push_str(&format!(
            "{}{:.2},{:.2} ",
            if start { "M" } else { "L" },
            x,
            y
        ));
        start = false;
    }
    d.trim().to_string()
}

/// Catmull-Rom → cubic Bézier 곡선 path. 데이터 순서, 끝점 clamp(P₋₁=P₀, Pₙ=Pₙ₋₁). — C1b #1660.
fn smooth_path(points: &[(f64, f64)]) -> String {
    let n = points.len();
    if n < 2 {
        return polyline_path(points);
    }
    let mut d = format!("M{:.2},{:.2}", points[0].0, points[0].1);
    for i in 0..n - 1 {
        let p0 = if i == 0 { points[0] } else { points[i - 1] };
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = if i + 2 >= n {
            points[n - 1]
        } else {
            points[i + 2]
        };
        let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
        d.push_str(&format!(
            " C{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}",
            c1.0, c1.1, c2.0, c2.1, p2.0, p2.1
        ));
    }
    d
}

// ---------------- Pie ----------------

fn render_pie(svg: &mut String, chart: &OoxmlChart, px: f64, py: f64, pw: f64, ph: f64) {
    let first = match chart.series.first() {
        Some(s) => s,
        None => return,
    };
    let total: f64 = first.values.iter().sum();
    if total <= 0.0 {
        return;
    }
    let cx = if chart.implicit_style {
        px + (pw + label_font_px(chart) * hancom_default::PIE_RIGHT_PAD_EM) / 2.0
    } else {
        px + pw / 2.0
    };
    let cy = py + ph / 2.0;
    // 쪼개진원형: 계열 explosion(%)만큼 슬라이스를 중심각 방향으로 이동 —
    // 벌어진 extent(r×(1+e))가 기존 fit과 같도록 반지름 축소. explosion 부재
    // (e=0) 시 기존 산식·출력 그대로. (C2b #2278 Stage 3 v3, 정답지 쪼개진원형)
    let explode = first.explosion.unwrap_or(0.0).max(0.0) / 100.0;
    // 원은 플롯 영역에 꽉 차게 — 여백은 `render_chart_svg` 의 영역 분할이 이미 뺐다
    // (#6624, 실측 2차원원형 지름 183 = 플롯 높이).
    let fit = if chart.implicit_style { 0.85 } else { 1.0 };
    let r = (pw.min(ph) / 2.0) * fit / (1.0 + explode);

    let mut start_angle = -std::f64::consts::FRAC_PI_2;
    for (i, &v) in first.values.iter().enumerate() {
        if first.missing_values.binary_search(&i).is_ok() {
            continue;
        }
        if v == 0.0 {
            continue;
        }
        let sweep = v / total * std::f64::consts::TAU;
        let end_angle = start_angle + sweep;
        let mid = start_angle + sweep / 2.0;
        let (ox, oy) = (cx + r * explode * mid.cos(), cy + r * explode * mid.sin());
        let (x1, y1) = (ox + r * start_angle.cos(), oy + r * start_angle.sin());
        let (x2, y2) = (ox + r * end_angle.cos(), oy + r * end_angle.sin());
        let large = if sweep > std::f64::consts::PI { 1 } else { 0 };
        let color = color_hex(pie_point_color(first, i));
        svg.push_str(&format!(
            "<path d=\"M{:.2},{:.2} L{:.2},{:.2} A{:.2},{:.2} 0 {} 1 {:.2},{:.2} Z\" fill=\"{}\" {}/>\n",
            ox, oy, x1, y1, r, r, large, x2, y2, color,
            line_attr(first.point_lines.get(&i).copied().unwrap_or(LineSpec::Unspecified), "")
        ));
        start_angle = end_angle;
    }
}

/// ofPie — 주 원(앞 n−k 카테고리 + 결합 슬라이스) + 보조 플롯(pie|bar) + serLines.
/// k = split_pos(반올림, 1..=n−1 클램프) 없으면 2. n < 3 → 일반 원형 폴백.
/// 주 원은 결합 슬라이스 중앙이 보조 플롯(3시 방향)을 향하도록 회전. 결합 슬라이스
/// 색 = palette(n)(정답지 실측 초록계 [4]), 보조 플롯 색 = palette(n−k+j)
/// (범례의 카테고리 정순 색과 일치). (C2b #2278 Stage 3)
fn render_of_pie(
    svg: &mut String,
    chart: &OoxmlChart,
    of: &OfPieInfo,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
) {
    use std::f64::consts::TAU;
    let first = match chart.series.first() {
        Some(s) => s,
        None => return,
    };
    let n = first.values.len();
    if n < 3 {
        render_pie(svg, chart, px, py, pw, ph);
        return;
    }
    let total: f64 = first.values.iter().sum();
    if total <= 0.0 {
        return;
    }
    // splitPos 의 count 해석은 splitType=pos(및 미지정 auto — 종전 코퍼스 정책
    // 보존)에만 유효. val/percent/cust 는 값·백분율·점별 임계라 count 로 읽으면
    // 오분할 — splitPos 를 무시하고 기본 2로 폴백한다. (PR #2500 후속)
    let split_pos_as_count = matches!(
        of.split_type,
        super::OfPieSplitType::Auto | super::OfPieSplitType::Pos
    );
    let k = of
        .split_pos
        .filter(|_| split_pos_as_count)
        .map(|v| (v.round() as usize).clamp(1, n - 1))
        .unwrap_or(2)
        .min(n - 1);
    let combined: f64 = first.values[n - k..].iter().sum();

    // 레이아웃 — 정답지(원형대원형-2022 임베드 2702×1577) 픽셀 실측 캘리브레이션:
    // 주 원 중심 x≈0.23·플롯폭, 보조 중심 x≈0.80, r1≈0.38·플롯높이(가로는 캡),
    // r2/r1 실측 0.754 = secondPieSize(75)/100 ✓ (스키마 의미 그대로)
    // [#6624] 원형대가로막대형은 주 원이 더 크고(지름 0.97·플롯높이, 중심 x 0.36·플롯폭)
    // 막대는 플롯폭 0.18 × 플롯높이 0.955 — 정답지(원형대가로막대형-2022) 실측: 플롯
    // 0~357 × 54~235 에서 원 x 40~215, 막대 x 258~323 / y 59.5~232.5.
    let (cx1, r1) = match of.of_pie_type {
        OfPieType::Pie => (px + pw * 0.23, (pw * 0.46).min(ph * 0.76) / 2.0),
        OfPieType::Bar => (px + pw * 0.36, (pw * 0.50).min(ph * 0.97) / 2.0),
    };
    let cy = py + ph / 2.0;
    let cx2 = px + pw * 0.80;
    let r2 = r1 * (of.second_pie_size.max(0.0) / 100.0);
    let bar_h = ph * 0.955;
    let bar_w = pw * 0.18;

    // 주 원 — 값 시퀀스 = values[..n−k] + [combined]. 결합 슬라이스 중앙이 3시(θ=0)
    let sweep_c = combined / total * TAU;
    let start_main = -sweep_c / 2.0 - (total - combined) / total * TAU;
    let main_vals: Vec<(f64, u32)> = first.values[..n - k]
        .iter()
        .enumerate()
        .map(|(ci, &v)| (v, first.color.unwrap_or_else(|| palette(ci))))
        .chain(std::iter::once((
            combined,
            first.color.unwrap_or_else(|| palette(n)),
        )))
        .collect();
    let mut start_angle = start_main;
    for (v, rgb) in &main_vals {
        let sweep = v / total * TAU;
        let end_angle = start_angle + sweep;
        let (x1, y1) = (cx1 + r1 * start_angle.cos(), cy + r1 * start_angle.sin());
        let (x2, y2) = (cx1 + r1 * end_angle.cos(), cy + r1 * end_angle.sin());
        let large = if sweep > std::f64::consts::PI { 1 } else { 0 };
        svg.push_str(&format!(
            "<path class=\"hwp-ofpie-main\" d=\"M{:.2},{:.2} L{:.2},{:.2} A{:.2},{:.2} 0 {} 1 {:.2},{:.2} Z\" fill=\"{}\"/>\n",
            cx1, cy, x1, y1, r1, r1, large, x2, y2, color_hex(*rgb)
        ));
        start_angle = end_angle;
    }

    if combined > 0.0 {
        match of.of_pie_type {
            OfPieType::Pie => {
                // 보조 원 — 시작각 = +sweep_c/2 (결합 슬라이스 아래 모서리 각도와
                // 정렬, 정답지 실측 경계 26°≈유도 30°; 12시 시작 아님)
                let mut s = sweep_c / 2.0;
                for (j, &v) in first.values[n - k..].iter().enumerate() {
                    let sweep = v / combined * TAU;
                    let e = s + sweep;
                    let (x1, y1) = (cx2 + r2 * s.cos(), cy + r2 * s.sin());
                    let (x2, y2) = (cx2 + r2 * e.cos(), cy + r2 * e.sin());
                    let large = if sweep > std::f64::consts::PI { 1 } else { 0 };
                    let rgb = first.color.unwrap_or_else(|| palette(n - k + j));
                    svg.push_str(&format!(
                        "<path class=\"hwp-ofpie-second\" d=\"M{:.2},{:.2} L{:.2},{:.2} A{:.2},{:.2} 0 {} 1 {:.2},{:.2} Z\" fill=\"{}\"/>\n",
                        cx2, cy, x1, y1, r2, r2, large, x2, y2, color_hex(rgb)
                    ));
                    s = e;
                }
            }
            OfPieType::Bar => {
                // 보조 누적 막대 — 첫 분할 카테고리가 맨 위, 위→아래 누적
                let bx = cx2 - bar_w / 2.0;
                let top = cy - bar_h / 2.0;
                let mut acc = 0.0;
                for (j, &v) in first.values[n - k..].iter().enumerate() {
                    let seg = v / combined * bar_h;
                    let rgb = first.color.unwrap_or_else(|| palette(n - k + j));
                    svg.push_str(&format!(
                        "<rect class=\"hwp-ofpie-second\" x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"/>\n",
                        bx,
                        top + acc,
                        bar_w,
                        seg,
                        color_hex(rgb)
                    ));
                    acc += seg;
                }
            }
        }

        // serLines — 결합 슬라이스 양 모서리 → 보조 플롯. 색은 검정(정답지 실측
        // 코어 (8,8,8)). Pie는 보조 원 **접선점**(실측: 원 상/하단 아님 —
        // 모서리에서 원에 접하는 선), Bar는 막대 좌변 상/하단.
        if of.has_ser_lines {
            let (ux, uy) = (
                cx1 + r1 * (-sweep_c / 2.0).cos(),
                cy + r1 * (-sweep_c / 2.0).sin(),
            );
            let (lx, ly) = (
                cx1 + r1 * (sweep_c / 2.0).cos(),
                cy + r1 * (sweep_c / 2.0).sin(),
            );
            // 외부점 P → 원(cx2, cy, r2) 접점: 중심→P 각 α, β=acos(r2/d), α±β 중
            // 위 연결선은 위쪽(작은 y) 접점 선택. d ≤ r2 퇴화 시 원 좌측점 폴백.
            let tangent = |pxp: f64, pyp: f64, upper: bool| -> (f64, f64) {
                let (dx, dy) = (pxp - cx2, pyp - cy);
                let d = (dx * dx + dy * dy).sqrt();
                if d <= r2 {
                    return (cx2 - r2, cy);
                }
                let alpha = dy.atan2(dx);
                let beta = (r2 / d).acos();
                let p1 = (
                    cx2 + r2 * (alpha + beta).cos(),
                    cy + r2 * (alpha + beta).sin(),
                );
                let p2 = (
                    cx2 + r2 * (alpha - beta).cos(),
                    cy + r2 * (alpha - beta).sin(),
                );
                if (p1.1 < p2.1) == upper {
                    p1
                } else {
                    p2
                }
            };
            let ((tx, ty), (bx2, by2)) = match of.of_pie_type {
                OfPieType::Pie => (tangent(ux, uy, true), tangent(lx, ly, false)),
                OfPieType::Bar => {
                    let bx = cx2 - bar_w / 2.0;
                    ((bx, cy - bar_h / 2.0), (bx, cy + bar_h / 2.0))
                }
            };
            for ((x1, y1), (x2, y2)) in [((ux, uy), (tx, ty)), ((lx, ly), (bx2, by2))] {
                svg.push_str(&format!(
                    "<line class=\"hwp-ofpie-serline\" x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#000000\" stroke-width=\"0.75\"/>\n",
                    x1, y1, x2, y2
                ));
            }
        }
    }
}

/// 3D 원형 측벽 높이 / rx — 정답지(3차원원형-2022, rotX=30/persp=30) 픽셀 실측
/// 175px/846.5px. 한컴 스펙 표 43 Pie.ThicknessRatio(반지름의 백분율) 구조 채택,
/// 비율값은 실측 캘리브레이션. hPercent(기본 100)로 스케일.
const PIE3D_WALL_RATIO: f64 = 0.207;

/// 3D 원형 — 타원(top) 슬라이스 + 하반부 측벽 밴드 (rAngAx=0 회전+원근).
///
/// 타원비 `ry/rx = sin(rotX)·cos(perspective/2°)` — 정답지 실측 0.480과 유도
/// 0.483이 0.5% 이내 정합(캘리브레이션 1점). 앞/뒤 반타원이 실측 대칭(407.5px
/// 동일)이라 원근 나눗셈(비대칭) 모델은 기각 — 대칭 타원 유지. rotY는 시작각
/// 오프셋. 벽 전체를 먼저, top을 나중에 그린다(은면 제거 — 페인트 순서).
/// 2D `render_pie`는 무접촉(바이트 불변). (C2b #2278 Stage 2)
fn render_pie_3d(svg: &mut String, chart: &OoxmlChart, px: f64, py: f64, pw: f64, ph: f64) {
    let first = match chart.series.first() {
        Some(s) => s,
        None => return,
    };
    let total: f64 = first.values.iter().sum();
    if total <= 0.0 {
        return;
    }
    let view = chart.view3d.clone().unwrap_or_default();
    // 정의역 방어: rotX 5..90 클램프(0° 타원 퇴화 차단), perspective 0..90 클램프
    // (perspective/2 > 90° → cos 음수 차단) — 코퍼스(30/30) 밖 카메라 방어
    let tilt = view.rot_x.clamp(5.0, 90.0).to_radians().sin();
    let persp = (view.perspective.clamp(0.0, 90.0) / 2.0).to_radians().cos();
    let ratio = tilt * persp;
    let wall_k = PIE3D_WALL_RATIO * (view.h_percent.max(0.0) / 100.0);
    // 반경: 타원+벽 블록(가로 2rx, 세로 (2·타원비+벽비)·rx)이 플롯에 맞는 최대 —
    // 2D의 원 fit(min(pw,ph))과 달리 납작한 타원의 세로 여유를 사용 (한컴 실측:
    // rx=846.5 ≈ 플롯 절반폭 × 0.85, 세로는 비구속)
    let rx = (pw / 2.0).min(ph / (2.0 * ratio + wall_k).max(1e-6)) * 0.9;
    let ry = rx * ratio;
    let wall_h = rx * wall_k;
    let cx = px + pw / 2.0;
    let cy = py + (ph - wall_h) / 2.0;

    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    let start0 = -FRAC_PI_2 + view.rot_y.to_radians();

    // 1차 루프 — 하반부(θ∈(0,π), SVG y-down에서 벽 노출면) 측벽. rotY 오프셋으로
    // 각도가 τ를 넘을 수 있어 (0,π)와 (τ,τ+π) 두 윈도우 클립 — 랩어라운드 불요.
    let mut s = start0;
    for (i, &v) in first.values.iter().enumerate() {
        let e = s + v / total * TAU;
        let rgb = first.color.unwrap_or_else(|| palette(i));
        for (w0, w1) in [(0.0, PI), (TAU, TAU + PI)] {
            let a = s.max(w0);
            let b = e.min(w1);
            if b - a > 1e-6 {
                let (xa, ya) = (cx + rx * a.cos(), cy + ry * a.sin());
                let (xb, yb) = (cx + rx * b.cos(), cy + ry * b.sin());
                svg.push_str(&format!(
                    "<path class=\"hwp-pie3d-wall\" d=\"M{:.2},{:.2} A{:.2},{:.2} 0 0 1 {:.2},{:.2} L{:.2},{:.2} A{:.2},{:.2} 0 0 0 {:.2},{:.2} Z\" fill=\"{}\"/>\n",
                    xa,
                    ya,
                    rx,
                    ry,
                    xb,
                    yb,
                    xb,
                    yb + wall_h,
                    rx,
                    ry,
                    xa,
                    ya + wall_h,
                    color_hex(shade(rgb, BAR3D_SIDE_SHADE))
                ));
            }
        }
        s = e;
    }

    // 2차 루프 — top 타원 슬라이스 (2D render_pie 로직의 타원호 버전)
    let mut start_angle = start0;
    for (i, &v) in first.values.iter().enumerate() {
        if first.missing_values.binary_search(&i).is_ok() {
            continue;
        }
        let sweep = v / total * TAU;
        let end_angle = start_angle + sweep;
        let (x1, y1) = (cx + rx * start_angle.cos(), cy + ry * start_angle.sin());
        let (x2, y2) = (cx + rx * end_angle.cos(), cy + ry * end_angle.sin());
        let large = if sweep > PI { 1 } else { 0 };
        let color = color_hex(pie_point_color(first, i));
        svg.push_str(&format!(
            "<path class=\"hwp-pie3d-top\" d=\"M{:.2},{:.2} L{:.2},{:.2} A{:.2},{:.2} 0 {} 1 {:.2},{:.2} Z\" fill=\"{}\"/>\n",
            cx, cy, x1, y1, rx, ry, large, x2, y2, color
        ));
        start_angle = end_angle;
    }
}

// ---------------- Combo + Dual Axis ----------------

fn render_combo(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    layout: &CartesianLayout,
) {
    let cat_count = chart.categories.len().max(
        chart
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0),
    );
    if cat_count == 0 {
        return;
    }

    // 기본축/보조축 시리즈 분리
    let pri: Vec<&OoxmlSeries> = chart.series.iter().filter(|s| s.axis_group == 0).collect();
    let sec: Vec<&OoxmlSeries> = chart.series.iter().filter(|s| s.axis_group == 1).collect();

    let (pri_min, pri_max, pri_step) = layout.scales.primary.tuple();
    let (sec_min, sec_max, sec_step) = layout.scales.secondary.tuple();

    svg.push_str(&plot_rect(chart, px, py, pw, ph));

    // 기본축 격자 (좌측)
    let pri_fmt = pri.first().and_then(|s| s.format_code.as_deref());
    render_value_grid(
        svg, chart, px, py, pw, ph, pri_min, pri_max, pri_step, pri_fmt, false, false, false, false,
    );

    // 보조축 격자 (우측, 눈금만) — step 기반이라 기본축과 눈금 수가 다를 수 있음
    // (보조축은 라벨만 출력하므로 격자선 불일치 없음)
    if !sec.is_empty() {
        let sec_fmt = sec.first().and_then(|s| s.format_code.as_deref());
        render_value_grid(
            svg, chart, px, py, pw, ph, sec_min, sec_max, sec_step, sec_fmt, false, true, false,
            false,
        );
    }

    // 막대 시리즈만 추려서 그룹화 렌더 (카테고리별 여러 바는 나란히)
    let bar_series: Vec<(usize, &OoxmlSeries)> = chart
        .series
        .iter()
        .enumerate()
        .filter(|(_, s)| matches!(s.series_type, OoxmlChartType::Column | OoxmlChartType::Bar))
        .collect();
    let line_series: Vec<(usize, &OoxmlSeries)> = chart
        .series
        .iter()
        .enumerate()
        .filter(|(_, s)| s.series_type == OoxmlChartType::Line)
        .collect();

    let cat_span = pw / cat_count as f64;
    // 막대 그룹 너비를 더 좁혀 라인이 바 양옆으로 가려지지 않게 함
    let bar_group_w = cat_span * 0.55;
    let bar_w = if bar_series.is_empty() {
        0.0
    } else {
        bar_group_w / bar_series.len() as f64
    };

    // 막대 렌더 (각 시리즈 축 기준)
    for ci in 0..cat_count {
        for (bi, (si, ser)) in bar_series.iter().enumerate() {
            if ser.missing_values.binary_search(&ci).is_ok() {
                continue;
            }
            let v = *ser.values.get(ci).unwrap_or(&0.0);
            let (vmin, vmax) = if ser.axis_group == 1 {
                (sec_min, sec_max)
            } else {
                (pri_min, pri_max)
            };
            let t = if vmax > vmin {
                (v - vmin) / (vmax - vmin)
            } else {
                0.0
            };
            let color = series_color(ser, *si);
            let cx = px + cat_span * ci as f64 + (cat_span - bar_group_w) / 2.0 + bar_w * bi as f64;
            let bh = ph * t;
            let by = py + ph - bh;
            svg.push_str(&format!(
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"/>\n",
                cx,
                by,
                (bar_w * 0.95).max(0.0),
                bh.max(0.0),
                color
            ));
        }
    }

    // 라인 렌더 (각자 축 기준) — 바보다 항상 위에 그려지고, 데이터 포인트 마커까지 표시
    let step = if cat_count > 1 {
        pw / (cat_count - 1) as f64
    } else {
        pw
    };
    let line_x_offset = cat_span / 2.0;
    for (si, ser) in &line_series {
        let (vmin, vmax) = if ser.axis_group == 1 {
            (sec_min, sec_max)
        } else {
            (pri_min, pri_max)
        };
        let color = series_color(ser, *si);
        let mut d = String::new();
        let mut points: Vec<(f64, f64)> = Vec::new();
        let mut start = true;
        for (i, &v) in ser.values.iter().enumerate() {
            if ser.missing_values.binary_search(&i).is_ok() {
                start = true;
                continue;
            }
            let t = if vmax > vmin {
                (v - vmin) / (vmax - vmin)
            } else {
                0.0
            };
            let xp = if !bar_series.is_empty() {
                px + cat_span * i as f64 + line_x_offset
            } else {
                px + step * i as f64
            };
            let yp = py + ph - ph * t;
            d.push_str(&format!(
                "{}{:.2},{:.2} ",
                if start { "M" } else { "L" },
                xp,
                yp
            ));
            start = false;
            points.push((xp, yp));
        }
        // 라인: 3px + 흰색 외곽 1px (바와 겹쳐도 선명하게)
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"4\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>\n",
            d.trim()
        ));
        svg.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.5\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>\n",
            d.trim(), color
        ));
        // 데이터 포인트 마커
        for (xp, yp) in &points {
            svg.push_str(&format!(
                "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"2.5\" fill=\"{}\" stroke=\"#ffffff\" stroke-width=\"1\"/>\n",
                xp, yp, color
            ));
        }
    }

    render_category_labels(
        svg,
        chart,
        px,
        py,
        pw,
        ph,
        cat_count,
        false,
        layout.category,
    );
}

// ---------------- 공통: 값 격자/라벨 ----------------

#[allow(clippy::too_many_arguments)]
fn render_value_grid(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    vmin: f64,
    vmax: f64,
    step: f64,
    format_code: Option<&str>,
    horizontal: bool,
    secondary: bool,
    percent: bool,
    decimal: bool,
) {
    // 비정수 step은 소수 라벨 강제 — format_num의 정수 반올림이 0.5 간격 라벨을
    // "0,1,1,2…"로 손상시키는 것 차단 (C1c #1882 갭④)
    let decimal = decimal || (step - step.round()).abs() > 1e-9;
    let label = |v: f64| format_grid_value(v, format_code, percent, decimal);
    // step 기반 눈금: v = vmin + step*i (정수 루프 — 부동소수 누적 드리프트 방지)
    let span = (vmax - vmin).max(1e-9);
    let step = if step > 0.0 { step } else { span / 5.0 };
    // 축 범위가 저장된 단위로 나누어떨어지지 않아도 마지막 격자를 축 밖에 놓지 않는다.
    let grid_lines = cartesian_layout::tick_intervals(vmin, vmax, step);
    // [#6624] 축 선언대로: 격자선은 `c:majorGridlines` 가 있는 축만, 축선은 숨기지 않은 축,
    // 눈금은 `c:majorTickMark` 방향으로 (한/글 실측: 값축 축선 있음, 눈금 out 약 3px,
    // 주식형은 격자 없음). 셋 다 격자선과 같은 선 스타일.
    let axis = axis_at(
        chart,
        match (horizontal, secondary) {
            (true, false) => AxisPos::Bottom,
            (true, true) => AxisPos::Top,
            (false, false) => AxisPos::Left,
            (false, true) => AxisPos::Right,
        },
    );
    let font = axis_label_font_px(chart, &axis);
    // 격자는 원래 간격을 보존하고 숫자 글줄만 겹치지 않는 배수로 표시한다.
    // 아주 낮은 프레임도 0 라벨을 보존하며 중복된 숫자를 같은 원점에 쌓지 않는다.
    let label_stride = if !horizontal && grid_lines > 0 {
        let spacing = ph.abs() / grid_lines as f64;
        if spacing > 0.0 {
            (axis_line_height(font) / spacing)
                .ceil()
                .clamp(1.0, (grid_lines + 1) as f64) as usize
        } else {
            grid_lines + 1
        }
    } else {
        1
    };
    let tick_len = font * hancom_default::TICK_EM;
    if !secondary && !axis.deleted {
        if horizontal {
            svg.push_str(&format!(
                "<line class=\"hwp-chart-axis\" x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {}/>\n",
                px,
                py + ph,
                px + pw,
                py + ph,
                orthogonal_line_attr(axis.line, hancom_default::GRID_STYLE)
            ));
        } else {
            svg.push_str(&format!(
                "<line class=\"hwp-chart-axis\" x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {}/>\n",
                px,
                py,
                px,
                py + ph,
                orthogonal_line_attr(axis.line, hancom_default::GRID_STYLE)
            ));
        }
    }
    for i in 0..=grid_lines {
        let t = (step * i as f64) / span;
        if horizontal {
            let gx = px + pw * t;
            // 보조축일 때는 격자선 중복 방지, 라벨만
            if !secondary && axis.major_gridlines {
                svg.push_str(&format!(
                    "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {}/>\n",
                    gx,
                    py,
                    gx,
                    py + ph,
                    line_attr(axis.grid_line, hancom_default::GRID_STYLE)
                ));
            }
            if axis.deleted {
                continue;
            }
            if !secondary {
                push_tick(svg, axis.major_tick_mark, gx, py + ph, 0.0, 1.0, tick_len);
            }
            let v = vmin + step * i as f64;
            svg.push_str(&format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" text-anchor=\"middle\" dominant-baseline=\"text-after-edge\">{}</text>\n",
                gx,
                py + ph + font * hancom_default::CATEGORY_LABEL_TEXT_BOTTOM_EM,
                font,
                text_color(chart, axis.label_color),
                xml_escape(&label(v))
            ));
        } else {
            let gy = py + ph - ph * t;
            if !secondary && axis.major_gridlines {
                svg.push_str(&format!(
                    "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {}/>\n",
                    px,
                    gy,
                    px + pw,
                    gy,
                    line_attr(axis.grid_line, hancom_default::GRID_STYLE)
                ));
            }
            if axis.deleted {
                continue;
            }
            if !secondary {
                push_tick(svg, axis.major_tick_mark, px, gy, -1.0, 0.0, tick_len);
            }
            if i % label_stride != 0 {
                continue;
            }
            let v = vmin + step * i as f64;
            let gap = FRAME_PAD;
            let (tx, anchor) = if secondary {
                (px + pw + gap, "start")
            } else {
                (px - gap, "end")
            };
            svg.push_str(&format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" text-anchor=\"{}\">{}</text>\n",
                tx,
                gy + font * 0.35,
                font,
                text_color(chart, axis.label_color),
                anchor,
                xml_escape(&label(v))
            ));
        }
    }
}

fn render_category_labels(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    cat_count: usize,
    horizontal: bool,
    layout: CategoryLabelLayout,
) {
    let tick = if horizontal && cartesian_layout::bar_axes_are_tickless(chart) {
        layout.label_font * hancom_default::TICK_EM
    } else {
        0.0
    };
    render_category_labels_at(
        svg,
        chart,
        px,
        py,
        pw,
        ph,
        cat_count,
        horizontal,
        FRAME_PAD + TICK_GAP - tick,
        true,
        layout,
    );
}

/// 범주 라벨은 계획한 0 축과 글줄 방향을 소비한다. 3D는 투영 프레임과 별도 틱 여백을 넘긴다.
#[allow(clippy::too_many_arguments)]
fn render_category_labels_at(
    svg: &mut String,
    chart: &OoxmlChart,
    px: f64,
    py: f64,
    pw: f64,
    ph: f64,
    cat_count: usize,
    horizontal: bool,
    left_gap: f64,
    paint_axis: bool,
    layout: CategoryLabelLayout,
) {
    let cat_span = if horizontal {
        ph / cat_count as f64
    } else {
        pw / cat_count as f64
    };
    // [#6624] 카테고리 축선 + 경계 눈금 (한/글 실측: 아래/왼쪽 축선, 카테고리 경계마다
    // 바깥 눈금 약 3px). `c:delete` 면 축선·눈금·라벨 전부 생략.
    let cat_axis = axis_at(
        chart,
        if horizontal {
            AxisPos::Left
        } else {
            AxisPos::Bottom
        },
    );
    if cat_axis.deleted {
        return;
    }
    let axis_y = layout.axis_y(py, ph);
    let axis_x = px + pw * layout.axis_fraction;
    let font = layout.label_font;
    // 3D는 투영한 방이 축·눈금을 이미 소유한다. 라벨 이후에 축을 덮어쓰지 않는다.
    if paint_axis {
        let tick_len = font * hancom_default::TICK_EM;
        if horizontal {
            if !layout.axis_drawn_by_grid {
                svg.push_str(&format!(
            "<line class=\"hwp-chart-cat-axis\" x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {}/>\n",
            axis_x,
            py,
            axis_x,
            py + ph,
            line_attr(cat_axis.line, hancom_default::GRID_STYLE)
        ));
            }
            for i in 0..=cat_count {
                let y = py + cat_span * i as f64;
                push_tick(
                    svg,
                    cat_axis.major_tick_mark,
                    axis_x,
                    y,
                    -1.0,
                    0.0,
                    tick_len,
                );
            }
        } else {
            if !layout.axis_drawn_by_grid {
                svg.push_str(&format!(
            "<line class=\"hwp-chart-cat-axis\" x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {}/>\n",
            px,
            axis_y,
            px + pw,
            axis_y,
            line_attr(cat_axis.line, hancom_default::GRID_STYLE)
        ));
            }
            for i in 0..=cat_count {
                let x = px + cat_span * i as f64;
                push_tick(svg, cat_axis.major_tick_mark, x, axis_y, 0.0, 1.0, tick_len);
            }
        }
    }
    for (ci, cat) in chart.categories.iter().enumerate() {
        if ci >= cat_count {
            break;
        }
        if !ci.is_multiple_of(layout.label_stride.max(1)) {
            continue;
        }
        if horizontal {
            // 가로 막대: 카테고리 아래→위 (한컴 실측 — 막대 배치와 동일 순서)
            let row = cat_count - 1 - ci;
            let center = py + cat_span * (row as f64 + 0.5);
            let font = layout.label_font;
            if layout.east_asian_vertical {
                svg.push_str(&format!(
                    "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" writing-mode=\"vertical-rl\" text-anchor=\"middle\">{}</text>\n",
                    axis_x - left_gap - font / 2.0,
                    center,
                    font,
                    text_color(chart, cat_axis.label_color),
                    xml_escape(cat)
                ));
                continue;
            }
            let cy = center + font * 0.35;
            svg.push_str(&format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" text-anchor=\"end\">{}</text>\n",
                axis_x - left_gap,
                cy,
                font,
                text_color(chart, cat_axis.label_color),
                xml_escape(cat)
            ));
        } else {
            let cx = px + cat_span * ci as f64 + cat_span / 2.0;
            if layout.rotation_degrees > 0.0 {
                let label_y = axis_y + font;
                svg.push_str(&format!(
                    "<text x=\"{:.2}\" y=\"{:.2}\" transform=\"rotate(-{:.0} {:.2} {:.2})\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" text-anchor=\"end\" dominant-baseline=\"central\">{}</text>\n",
                    cx, label_y, layout.rotation_degrees, cx, label_y, font, text_color(chart, cat_axis.label_color), xml_escape(cat)
                ));
            } else {
                svg.push_str(&format!(
                    "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" text-anchor=\"middle\" dominant-baseline=\"text-after-edge\">{}</text>\n",
                    cx, axis_y + cartesian_layout::category_text_bottom(font), font,
                    text_color(chart, cat_axis.label_color), xml_escape(cat)
                ));
            }
        }
    }
}

// ---------------- Legend ----------------

/// 범례 항목 역순 여부 — 정답지 PDF 28종 전수 실측 규칙 (#2277 stage3 보고서 표, 예외 0).
///
/// 한컴은 계열이 플롯에서 **세로 방향으로 배열되는 차트**의 우측 세로 범례를 시각적
/// 상→하 순서와 일치시키기 위해 역순으로 나열한다 (C1c의 "관찰 상충"은 이 규칙):
/// - 세로 값축 누적(막대·라인 stacked/percentStacked): 스택 맨 위 = 마지막 계열
/// - 가로막대 묶음(clustered): 슬롯 맨 위 = 마지막 계열 (슬롯 배치 반전과 세트)
///
/// 3D는 2D와 동일 규칙(실측 4종 일치). pie(카테고리 범례)/scatter/stock/콤보/이중축
/// = 정순. 하단 가로 범례는 코퍼스 미실측(전 샘플 legendPos=r) — 현행 정순 유지.
fn legend_order_reversed(chart: &OoxmlChart) -> bool {
    if chart.legend_pos != LegendPos::Right || chart.is_combo() || chart.has_secondary_axis {
        return false;
    }
    match chart.chart_type {
        OoxmlChartType::Column => matches!(
            chart.grouping,
            BarGrouping::Stacked | BarGrouping::PercentStacked
        ),
        OoxmlChartType::Bar => chart.grouping == BarGrouping::Clustered,
        OoxmlChartType::Line => matches!(
            chart.line_grouping,
            BarGrouping::Stacked | BarGrouping::PercentStacked
        ),
        _ => false,
    }
}

/// 범례 스와치 형태 — 정답지 28종 전수 실측 (#2277 stage3 표). 글리프 인덱스는
/// **원 계열 인덱스**(역순 나열과 무관하게 플롯 마커·팔레트와 동일 형상/색 유지).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SwatchKind {
    /// 막대·원형 계열의 색상 키.
    Square,
    /// 계열 자체에 선언된 사각형 테두리를 범례 키도 함께 표시한다.
    OutlinedSquare { rgb: u32, width_emu: Option<u32> },
    /// 무표식 라인·콤보 라인: 14px 색 선분 (현행 유지)
    LineOnly,
    /// 표식 라인·선+표식 분산형: 선분 + 중앙 마커 글리프 (—◆—)
    LineGlyph(usize),
    /// 표식만 표시한다. 분산형은 선을 숨겨도 선형 계열의 슬롯을 유지한다.
    GlyphOnly { index: usize, line_slot: bool },
    /// stock 시/고/저 (`c:symbol val="none"`): 스와치 없음 — 텍스트 정렬은 유지
    Blank,
}

impl SwatchKind {
    fn right_row_height(self, font: f64) -> f64 {
        if matches!(self, Self::Square | Self::OutlinedSquare { .. }) {
            legend_style::square_row_height(font)
        } else {
            // 빈 키도 같은 계열의 마커 슬롯을 보존한다. 사각 키의 잉크
            // 프리셋으로 선·마커·stock 행의 기존 점유를 줄이지 않는다.
            font * (crate::legend_layout::TEXT_LINE_EM + 0.1)
        }
    }

    /// 키의 잉크가 슬롯 안에서 이동해도 다음 항목의 전진 폭은 보존한다.
    fn paint_text_offset(self, font: f64, flow: LegendFlow) -> f64 {
        if matches!(self, Self::Square | Self::OutlinedSquare { .. }) {
            legend_style::SquareLegendInk::new(font, flow).text
        } else {
            self.text_offset(font, flow)
        }
    }

    fn key_width(self, font: f64) -> f64 {
        match self {
            Self::LineOnly
            | Self::LineGlyph(_)
            | Self::GlyphOnly {
                line_slot: true, ..
            } => font * 1.05,
            _ => font * 0.6,
        }
    }

    fn text_offset(self, font: f64, flow: LegendFlow) -> f64 {
        if matches!(flow, LegendFlow::Horizontal)
            && matches!(self, Self::Square | Self::OutlinedSquare { .. })
        {
            return legend_style::SquareLegendInk::new(font, flow).advance;
        }
        // 선과 중앙 마커는 면색 키보다 긴 가로 공간이 필요하다.
        self.key_width(font)
            + font
                * if matches!(
                    self,
                    Self::LineOnly
                        | Self::LineGlyph(_)
                        | Self::GlyphOnly {
                            line_slot: true,
                            ..
                        }
                ) {
                    0.3
                } else {
                    0.4
                }
    }
}

/// 계열별 스와치 형태 결정. 실측 근거: 표식 라인 = 선+글리프 / 분산형 = 스타일
/// flags 따라 선·글리프 조합 / stock = 종가만 글리프·나머지 빈 스와치. (C2a #2277)
fn swatch_kind(chart: &OoxmlChart, s: &OoxmlSeries, i: usize) -> SwatchKind {
    match s.series_type {
        // 순수 라인 차트 + plot 레벨 표식 → 선+글리프. 콤보의 라인 계열은
        // render_combo가 마커를 그리지 않으므로 선만 (현행 유지).
        OoxmlChartType::Line if show_line_markers(chart, s) => SwatchKind::LineGlyph(i),
        OoxmlChartType::Line => SwatchKind::LineOnly,
        OoxmlChartType::Scatter => {
            let (line, _, marker) = chart.scatter_style.flags();
            match (line, marker) {
                (true, true) => SwatchKind::LineGlyph(i),
                (false, true) => SwatchKind::GlyphOnly {
                    index: i,
                    line_slot: true,
                },
                _ => SwatchKind::LineOnly,
            }
        }
        OoxmlChartType::Stock => {
            if matches!(s.marker_symbol, SeriesMarker::Auto | SeriesMarker::Named(_)) {
                SwatchKind::GlyphOnly {
                    index: i,
                    line_slot: false,
                }
            } else {
                SwatchKind::Blank
            }
        }
        _ => match s.shape_line {
            LineSpec::Solid { rgb, width_emu } => SwatchKind::OutlinedSquare { rgb, width_emu },
            _ => SwatchKind::Square,
        },
    }
}

/// 범례 항목 목록 `(라벨, 색상, 스와치 형태)`. pie와 점별 색을 지정한 단일 막대는 카테고리별
/// (색·글리프 매핑 후 `legend_order_reversed`면 역순 나열).
fn legend_items(chart: &OoxmlChart) -> Vec<(String, u32, SwatchKind)> {
    match chart.chart_type {
        OoxmlChartType::Pie => {
            let first = chart.series.first();
            first
                .map(|s| {
                    s.values
                        .iter()
                        .enumerate()
                        .map(|(i, _)| {
                            let label = chart
                                .categories
                                .get(i)
                                .cloned()
                                .unwrap_or_else(|| format!("항목 {}", i + 1));
                            let color = pie_point_color(s, i);
                            (label, color, SwatchKind::Square)
                        })
                        .collect()
                })
                .unwrap_or_default()
        }
        OoxmlChartType::Column | OoxmlChartType::Bar
            if chart.series.len() == 1 && !chart.series[0].point_colors.is_empty() =>
        {
            // 한컴 2020 Print에서 단일 막대의 dPt 색상 지정은 범례의 소유자를
            // 계열에서 항목으로 전환한다. 면색과 별개로 지정되지 않은 항목
            // 키에는 원래 계열의 팔레트 색을 쓴다.
            let series = &chart.series[0];
            let default_color = palette(series.source_index.unwrap_or(0) as usize);
            series
                .values
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    let label = chart
                        .categories
                        .get(index)
                        .cloned()
                        .unwrap_or_else(|| format!("항목 {}", index + 1));
                    let color = series
                        .point_colors
                        .get(&index)
                        .copied()
                        .unwrap_or(default_color);
                    (label, color, SwatchKind::Square)
                })
                .collect()
        }
        _ => {
            let mut items: Vec<(String, u32, SwatchKind)> = chart
                .series
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let label = if s.name.is_empty() {
                        format!("시리즈 {}", i + 1)
                    } else {
                        s.name.clone()
                    };
                    // 한컴 사용자 서식은 면색과 별도로 저장 idx의 기본 범례 키를 쓴다.
                    // idx만 바꾼 Print 대조군에서 막대 면은 유지되고 범례 키만 바뀐다.
                    let color = if let (Some(-1), Some(index)) = (chart.color_index, s.source_index)
                    {
                        palette(index as usize)
                    } else {
                        s.color.unwrap_or_else(|| palette(i))
                    };
                    (label, color, swatch_kind(chart, s, i))
                })
                .collect();
            if legend_order_reversed(chart) {
                items.reverse();
            }
            items
        }
    }
}

/// 범례 키의 크기와 중심은 선언 글꼴에서 정한다. 플롯 마커와 범례 키의 소속도 구분한다.
fn push_legend_swatch(
    svg: &mut String,
    ix: f64,
    cy: f64,
    color: u32,
    kind: SwatchKind,
    font: f64,
    flow: LegendFlow,
) {
    let square = legend_style::SquareLegendInk::new(font, flow);
    let swatch_line = |svg: &mut String| {
        svg.push_str(&format!(
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>\n",
            ix,
            cy,
            ix + kind.key_width(font),
            cy,
            color_hex(color),
            hancom_default::SERIES_LINE_PT * PX_PER_PT
        ));
    };
    match kind {
        SwatchKind::Square => {
            svg.push_str(&format!(
                "<rect x=\"{:.2}\" y=\"{:.2}\" class=\"hwp-chart-legend-key\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"/>\n",
                ix + square.left,
                cy + square.top,
                square.side,
                square.side,
                color_hex(color)
            ));
        }
        SwatchKind::OutlinedSquare { rgb, width_emu } => {
            svg.push_str(&format!(
                "<rect x=\"{:.2}\" y=\"{:.2}\" class=\"hwp-chart-legend-key\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" {}/>\n",
                ix + square.left,
                cy + square.top,
                square.side,
                square.side,
                color_hex(color),
                line_attr(LineSpec::Solid { rgb, width_emu }, "stroke=\"none\"")
            ));
        }
        SwatchKind::LineOnly => swatch_line(svg),
        SwatchKind::LineGlyph(si) => {
            swatch_line(svg);
            push_marker(
                svg,
                "hwp-legend-glyph",
                si,
                ix + kind.key_width(font) * 0.5,
                cy,
                font * 0.225,
                &color_hex(color),
            );
        }
        SwatchKind::GlyphOnly { index: si, .. } => {
            push_marker(
                svg,
                "hwp-legend-glyph",
                si,
                ix + kind.key_width(font) * 0.5,
                cy,
                font * 0.2625,
                &color_hex(color),
            );
        }
        SwatchKind::Blank => {}
    }
}

/// 하단 가로 범례 (legendPos=b 및 기본값)
fn legend_family(chart: &OoxmlChart) -> &str {
    chart
        .legend_font_family
        .as_deref()
        .or(chart.text_font_family.as_deref())
        .unwrap_or("sans-serif")
}

fn render_legend(
    svg: &mut String,
    chart: &OoxmlChart,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    layout: &crate::legend_layout::LegendLayout,
) {
    let items = legend_items(chart);
    let font = legend_font_px(chart);
    svg.push_str(&format!(
        "<g class=\"hwp-chart-legend\"><g font-family=\"{}\">\n",
        xml_escape(legend_family(chart))
    ));
    // 가장 넓은 행을 기준으로 블록을 가운데 놓고 다음 행도 같은 왼쪽에서 시작한다.
    // 플롯이 예약한 높이와 실제 행 간격은 동일한 layout에서 가져온다.
    let start_x = x + (w - layout.width) / 2.0;
    for (row_index, row) in layout.rows.iter().enumerate() {
        let mut ix = start_x;
        let text_bottom = y + h
            - layout.bottom_padding
            - layout.row_height * (layout.rows.len() - 1 - row_index) as f64;
        let cy = text_bottom - font * 0.5;
        let (text_y, text_anchor) = if layout.rows.len() > 1 {
            // 여러 줄 키는 행의 논리 바닥에서 각 글꼴의 실제 기준선을 공유한다.
            (text_bottom - font / 3.0, "")
        } else {
            (text_bottom, " dominant-baseline=\"text-after-edge\"")
        };
        for i in row.clone() {
            let (label, color, kind) = &items[i];
            push_legend_swatch(svg, ix, cy, *color, *kind, font, LegendFlow::Horizontal);
            svg.push_str(&format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\"{}>{}</text>\n",
                ix + kind.paint_text_offset(font, LegendFlow::Horizontal), text_y, font,
                text_color(chart, chart.legend_color), text_anchor, xml_escape(label)
            ));
            ix += layout.widths[i];
        }
    }
    svg.push_str("</g></g>\n");
}

/// 우측 세로 범례 (legendPos=r — 한컴 코퍼스 전 샘플). 전달한 가용 프레임의 세로 중앙 정렬.
/// C1c #1882 갭③.
fn render_legend_right(svg: &mut String, chart: &OoxmlChart, x: f64, y: f64, h: f64) {
    if chart.series.is_empty() {
        return;
    }
    let items = legend_items(chart);
    let font = legend_font_px(chart);
    // 혼합 범례는 모든 키가 필요한 행 공간을 수용한다.
    let row_h = items
        .iter()
        .map(|(_, _, kind)| kind.right_row_height(font))
        .fold(0.0_f64, f64::max);
    let total_h = row_h * items.len() as f64;
    let start_y = y + ((h - total_h) / 2.0).max(0.0);

    svg.push_str(&format!(
        "<g class=\"hwp-chart-legend\"><g font-family=\"{}\">\n",
        xml_escape(legend_family(chart))
    ));
    for (i, (label, color, kind)) in items.iter().enumerate() {
        let cy = start_y + row_h * i as f64 + row_h / 2.0;
        push_legend_swatch(svg, x, cy, *color, *kind, font, LegendFlow::Vertical);
        svg.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"inherit\" font-size=\"{:.2}\" fill=\"{}\" dominant-baseline=\"text-after-edge\">{}</text>\n",
            x + kind.paint_text_offset(font, LegendFlow::Vertical),
            cy + font * 0.5,
            font,
            text_color(chart, chart.legend_color),
            xml_escape(label)
        ));
    }
    svg.push_str("</g></g>\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScatterStyle;

    #[test]
    fn test_render_empty_chart() {
        let chart = OoxmlChart::default();
        let svg = render_chart_svg(&chart, 0.0, 0.0, 100.0, 100.0);
        assert!(svg.contains("fallback"));
    }

    #[test]
    fn test_pie_legend_reserves_space_regardless_of_series_name() {
        // 파이 범례는 카테고리 기반이라 시리즈 이름과 무관하게 항상 그려진다
        // (render_chart_svg 파이 분기는 legend_h/legend_w 계산과 무관하게
        // render_legend를 무조건 호출). 그런데 legend_h/legend_w는
        // `legend_visible`(= 시리즈 이름 존재 여부)로만 계산되므로, 시리즈
        // 이름이 없으면 범례가 그려지는데도 plot_h가 legend 공간을 빼지 않고
        // 계산되어(버그) 파이 반지름이 이름 있는 경우보다 부당하게 커진다.
        fn pie(name: &str) -> OoxmlChart {
            OoxmlChart {
                chart_type: OoxmlChartType::Pie,
                series: vec![OoxmlSeries {
                    name: name.to_string(),
                    values: vec![1.0, 2.0, 3.0],
                    series_type: OoxmlChartType::Pie,
                    ..Default::default()
                }],
                categories: vec!["가".into(), "나".into(), "다".into()],
                ..Default::default()
            }
        }
        fn pie_radius(svg: &str) -> f64 {
            // path의 `A{r},{r}` 반지름 값을 첫 슬라이스에서 추출
            let a_pos = svg.find(" A").expect("파이 path 없음");
            let rest = &svg[a_pos + 2..];
            let comma = rest.find(',').unwrap();
            rest[..comma].parse::<f64>().unwrap()
        }

        let named_svg = render_chart_svg(&pie("판매"), 0.0, 0.0, 400.0, 300.0);
        let unnamed_svg = render_chart_svg(&pie(""), 0.0, 0.0, 400.0, 300.0);

        // 두 경우 모두 범례가 그려진다 (카테고리 기반이므로 시리즈 이름 무관)
        assert!(named_svg.contains("hwp-chart-legend"));
        assert!(unnamed_svg.contains("hwp-chart-legend"));

        let named_r = pie_radius(&named_svg);
        let unnamed_r = pie_radius(&unnamed_svg);
        // 범례가 동일하게 그려지므로 예약 공간도 동일해야 하고, 따라서 두
        // 반지름이 같아야 한다. 버그 상태에서는 unnamed_r > named_r (범례
        // 공간이 예약되지 않아 파이가 legend와 겹치도록 더 크게 그려짐).
        assert_eq!(
            named_r, unnamed_r,
            "시리즈 이름 유무와 무관하게 파이 범례 공간이 동일하게 예약되어야 함 (named={named_r}, unnamed={unnamed_r})"
        );
    }

    #[test]
    fn test_render_column() {
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Column,
            title: Some("test".to_string()),
            series: vec![OoxmlSeries {
                name: "A".to_string(),
                values: vec![1.0, 2.0, 3.0],
                series_type: OoxmlChartType::Column,
                ..Default::default()
            }],
            categories: vec!["x".to_string(), "y".to_string(), "z".to_string()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(svg.contains("<rect"));
        assert!(svg.contains("test"));
    }

    #[test]
    fn test_render_combo_dual_axis() {
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Column,
            has_secondary_axis: true,
            series: vec![
                OoxmlSeries {
                    name: "금액".into(),
                    values: vec![100.0, 200.0],
                    series_type: OoxmlChartType::Column,
                    axis_group: 0,
                    color: Some(0x70AD47),
                    ..Default::default()
                },
                OoxmlSeries {
                    name: "건수".into(),
                    values: vec![5.0, 10.0],
                    series_type: OoxmlChartType::Line,
                    axis_group: 1,
                    color: Some(0x4472C4),
                    ..Default::default()
                },
            ],
            categories: vec!["1월".into(), "2월".into()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 500.0, 300.0);
        assert!(svg.contains("<rect")); // 막대
        assert!(svg.contains("<path")); // 라인
        assert!(svg.contains("금액"));
        assert!(svg.contains("건수"));
    }

    #[test]
    fn test_format_num() {
        assert_eq!(format_num(1234.0, Some("#,##0")), "1,234");
        assert_eq!(format_num(-1234567.0, Some("#,##0")), "-1,234,567");
        assert_eq!(format_num(0.0, Some("#,##0")), "0");
        assert_eq!(format_num(123.0, None), "123");
    }

    #[test]
    fn test_color_hex() {
        assert_eq!(color_hex(0xFFFF00FF), "#ff00ff");
    }

    // --- C1c (#1882) 갭②: 한컴 2022 기본 팔레트 ---

    #[test]
    fn test_default_palette_hancom_order() {
        // 색 미지정 3시리즈 → 팔레트 순환: 파랑 → 주황 → 회색 (한컴 2022 실측)
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Column,
            series: (0..3)
                .map(|i| OoxmlSeries {
                    values: vec![1.0 + i as f64, 2.0],
                    series_type: OoxmlChartType::Column,
                    ..Default::default()
                })
                .collect(),
            categories: vec!["a".into(), "b".into()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let i_blue = svg.find("#6183d7").expect("시리즈1 파랑");
        let i_orange = svg.find("#fe813b").expect("시리즈2 주황");
        let i_gray = svg.find("#b0b0b0").expect("시리즈3 회색");
        assert!(
            i_blue < i_orange && i_orange < i_gray,
            "팔레트 순서: 파랑→주황→회색"
        );
        assert!(!svg.contains("#70ad47"), "구 녹색-우선 팔레트 미사용");
    }

    // --- C1a Part B (#1453): 막대 누적 기하 ---

    /// 데이터 막대(fill="#...", stroke 없음)의 x 좌표 목록. 배경/플롯 rect 제외.
    /// (시리즈 name 비움 → 범례 미렌더 → 데이터 막대만 남음)
    fn data_bar_xs(svg: &str) -> Vec<i64> {
        let mut xs = Vec::new();
        for chunk in svg.split("<rect ").skip(1) {
            let end = chunk.find('>').unwrap_or(chunk.len());
            let tag = &chunk[..end];
            // 배경/플롯 rect(stroke) + 범례 swatch(10×10) 제외 → 데이터 막대만.
            if tag.contains("stroke")
                || !tag.contains("fill=\"#")
                || tag.contains("width=\"10\" height=\"10\"")
            {
                continue;
            }
            if let Some(p) = tag.find("x=\"") {
                let s = p + 3;
                if let Some(e) = tag[s..].find('"') {
                    if let Ok(v) = tag[s..s + e].parse::<f64>() {
                        xs.push((v * 10.0).round() as i64); // 0.1 단위 라운드
                    }
                }
            }
        }
        xs
    }

    fn distinct(mut v: Vec<i64>) -> usize {
        v.sort_unstable();
        v.dedup();
        v.len()
    }

    fn bars_chart(grouping: BarGrouping) -> OoxmlChart {
        OoxmlChart {
            chart_type: OoxmlChartType::Column,
            grouping,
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

    #[test]
    fn test_stacked_bars_share_x_per_category() {
        // 누적: 카테고리(2)당 단일 컬럼 → 서로 다른 x = 2개 (시리즈가 같은 x 공유)
        let svg = render_chart_svg(&bars_chart(BarGrouping::Stacked), 0.0, 0.0, 400.0, 300.0);
        assert_eq!(
            distinct(data_bar_xs(&svg)),
            2,
            "stacked는 카테고리당 단일 x"
        );
    }

    #[test]
    fn test_clustered_bars_distinct_x() {
        // 묶은: 카테고리(2) × 시리즈(3) = 6개 서로 다른 x (무회귀 가드)
        let svg = render_chart_svg(&bars_chart(BarGrouping::Clustered), 0.0, 0.0, 400.0, 300.0);
        assert_eq!(
            distinct(data_bar_xs(&svg)),
            6,
            "clustered는 시리즈별 x 분리"
        );
    }

    #[test]
    fn test_percent_stacked_axis_and_single_column() {
        // 백프로: % 축 라벨 + 카테고리당 단일 컬럼
        let svg = render_chart_svg(
            &bars_chart(BarGrouping::PercentStacked),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert!(svg.contains("100%"), "percentStacked는 % 축 라벨");
        assert!(svg.contains("0%"));
        assert_eq!(
            distinct(data_bar_xs(&svg)),
            2,
            "percent도 카테고리당 단일 x"
        );
    }

    // --- C1d (#2129): 라인 누적/백프로 기하 ---

    /// 데이터 라인 path(fill="none" stroke-width="2")의 d 문자열 목록 (시리즈 순서).
    /// 마커 path(fill=색)·격자선(line)·배경(rect)은 제외됨.
    fn data_line_paths(svg: &str) -> Vec<String> {
        let mut out = Vec::new();
        for chunk in svg.split("<path ").skip(1) {
            let end = chunk.find("/>").unwrap_or(chunk.len());
            let tag = &chunk[..end];
            if !tag.contains("fill=\"none\"") || !tag.contains("stroke-width=\"3.00\"") {
                continue;
            }
            if let Some(p) = tag.find("d=\"") {
                let s = p + 3;
                if let Some(e) = tag[s..].find('"') {
                    out.push(tag[s..s + e].to_string());
                }
            }
        }
        out
    }

    /// path d의 (x,y) 점 목록 (`M`/`L` 접두 제거).
    fn path_points(d: &str) -> Vec<(f64, f64)> {
        d.split_whitespace()
            .filter_map(|tok| {
                let t = tok.trim_start_matches(['M', 'L']);
                let (x, y) = t.split_once(',')?;
                Some((x.parse().ok()?, y.parse().ok()?))
            })
            .collect()
    }

    /// 3계열×4카테고리, 카테고리 합 최대 12.3 (합: 8.7/8.9/8.3/12.3 — 코퍼스 라인
    /// 샘플과 동일 스케일). 개별값 최대 5.0 → 비누적 축 0~6, 누적 축 0~15로 구분됨.
    fn line_chart(line_grouping: BarGrouping) -> OoxmlChart {
        OoxmlChart {
            chart_type: OoxmlChartType::Line,
            line_grouping,
            // name 비움 → 범례 미렌더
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

    #[test]
    fn test_line_stacked_axis_from_category_sum() {
        // 범위는 원본의 카테고리 합을 포함한다. 눈금 수는 실제 프레임과
        // 글줄 예산에 따르므로 다른 크기 정답지의 0~15를 고정하지 않는다.
        let svg = render_chart_svg(&line_chart(BarGrouping::Stacked), 0.0, 0.0, 400.0, 300.0);
        let labels = numeric_labels(&svg);
        assert_eq!(labels.first(), Some(&0.0));
        assert!(labels.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(
            labels.last().unwrap() >= &(12.3 * 1.1),
            "누적 합과 범위 여유"
        );
        let plain = render_chart_svg(&line_chart(BarGrouping::Clustered), 0.0, 0.0, 400.0, 300.0);
        assert!(labels.last().unwrap() > numeric_labels(&plain).last().unwrap());
    }

    #[test]
    fn test_line_stacked_series_order() {
        // 누적: 시리즈2 첫 점(누적 6.7)이 시리즈1 첫 점(4.3) 위 (화면 y 작음)
        let svg = render_chart_svg(&line_chart(BarGrouping::Stacked), 0.0, 0.0, 400.0, 300.0);
        let paths = data_line_paths(&svg);
        assert_eq!(paths.len(), 3, "데이터 라인 3개");
        let y0 = path_points(&paths[0])[0].1;
        let y1 = path_points(&paths[1])[0].1;
        assert!(y1 < y0, "누적이면 시리즈2(y={y1})가 시리즈1(y={y0})보다 위");
    }

    #[test]
    fn test_line_percent_axis_labels() {
        // 백프로: 축 0%~100% step 20% — 정답지 실측 (막대 percent와 동일 정책)
        let svg = render_chart_svg(
            &line_chart(BarGrouping::PercentStacked),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert!(svg.contains("100%"), "percent 축 100% 라벨");
        assert!(svg.contains("20%"), "step 20%");
    }

    #[test]
    fn test_line_percent_top_series_flat() {
        // 최상위 시리즈 누적 = 카테고리 합 = 100% → 수평선 (정답지: 계열3이 100% 평행선)
        let svg = render_chart_svg(
            &line_chart(BarGrouping::PercentStacked),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        let paths = data_line_paths(&svg);
        let pts = path_points(&paths[2]);
        assert_eq!(pts.len(), 4);
        assert!(
            pts.windows(2).all(|w| (w[0].1 - w[1].1).abs() < 1e-6),
            "최상위 시리즈 y 전부 동일해야: {pts:?}"
        );
    }

    #[test]
    fn test_line_percent_zero_sum_category_no_nan() {
        // 합 0 카테고리 → cum/0 NaN 방지 가드 (0%로 렌더)
        let mut chart = line_chart(BarGrouping::PercentStacked);
        chart.series = vec![
            OoxmlSeries {
                values: vec![1.0, 0.0],
                ..Default::default()
            },
            OoxmlSeries {
                values: vec![1.0, 0.0],
                ..Default::default()
            },
        ];
        chart.categories = vec!["a".into(), "b".into()];
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(!svg.contains("NaN"), "합 0 카테고리 NaN 가드");
    }

    /// `>{label}<` 텍스트 요소의 x 좌표.
    fn text_label_x(svg: &str, label: &str) -> f64 {
        let i = svg
            .find(&format!(">{label}<"))
            .unwrap_or_else(|| panic!("라벨 {label} 없음"));
        let start = svg[..i].rfind("<text ").expect("text 태그");
        let tag = &svg[start..i];
        let p = tag.find("x=\"").expect("x 속성") + 3;
        let e = p + tag[p..].find('"').expect("닫는 따옴표");
        tag[p..e].parse().expect("x 파싱")
    }

    #[test]
    fn test_line_points_at_category_slot_centers() {
        // 한컴 정합(작업지시자 시각판정 2026-07-10): 라인 점은 카테고리 슬롯 중앙 —
        // 첫/끝 점이 플롯 가장자리에 붙지 않고 반 슬롯 안쪽 (XML crossBetween=between).
        // 카테고리 라벨(슬롯 중앙, text-anchor=middle)과 x가 일치해야 한다.
        let svg = render_chart_svg(&line_chart(BarGrouping::Clustered), 0.0, 0.0, 400.0, 300.0);
        let pts = path_points(&data_line_paths(&svg)[0]);
        assert!(
            (pts[0].0 - text_label_x(&svg, "a")).abs() < 0.5,
            "첫 점 x={} ≠ 첫 카테고리 라벨 x={} (슬롯 중앙 아님)",
            pts[0].0,
            text_label_x(&svg, "a")
        );
        assert!(
            (pts[3].0 - text_label_x(&svg, "d")).abs() < 0.5,
            "끝 점 x={} ≠ 끝 카테고리 라벨 x={} (슬롯 중앙 아님)",
            pts[3].0,
            text_label_x(&svg, "d")
        );
    }

    /// `hwp-chart-marker` path의 d 문자열 목록 (시리즈×점 순서).
    fn marker_ds(svg: &str) -> Vec<String> {
        let mut out = Vec::new();
        for chunk in svg.split("<path ").skip(1) {
            let end = chunk.find("/>").unwrap_or(chunk.len());
            let tag = &chunk[..end];
            if !tag.contains("hwp-chart-marker") {
                continue;
            }
            if let Some(p) = tag.find("d=\"") {
                let s = p + 3;
                if let Some(e) = tag[s..].find('"') {
                    out.push(tag[s..s + e].to_string());
                }
            }
        }
        out
    }

    #[test]
    fn test_line_markers_rendered() {
        // line_markers=true → 마커 수 = 계열(3) × 점(4) = 12 (누적에서도 동일)
        let mut chart = line_chart(BarGrouping::Stacked);
        chart.line_markers = true;
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(marker_ds(&svg).len(), 12, "3계열×4점 마커");
    }

    #[test]
    fn test_line_marker_shape_cycle() {
        // 계열별 기본 표식 사이클 ◆■▲ (정답지 실측 — 표식이있는누적꺽은선형)
        let mut chart = line_chart(BarGrouping::Clustered);
        chart.line_markers = true;
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let ds = marker_ds(&svg);
        assert_eq!(ds.len(), 12);
        let skel = |d: &str| {
            d.chars()
                .filter(|c| c.is_ascii_alphabetic())
                .collect::<String>()
        };
        // 시리즈별 첫 마커: [0]=◆, [4]=■, [8]=▲
        assert_eq!(skel(&ds[0]), "MLLLZ", "◆ 4각형");
        assert_eq!(skel(&ds[4]), "MLLLZ", "■ 4각형");
        assert_eq!(skel(&ds[8]), "MLLZ", "▲ 3각형");
        // ◆ vs ■ 구분: 첫 세그먼트가 ◆는 대각(y 변화), ■는 수평(y 동일)
        let dia = path_points(&ds[0]);
        assert!((dia[0].1 - dia[1].1).abs() > 1e-6, "◆ 첫 세그먼트 대각");
        let sq = path_points(&ds[4]);
        assert!((sq[0].1 - sq[1].1).abs() < 1e-6, "■ 첫 세그먼트 수평");
    }

    #[test]
    fn test_line_marker_x_series4() {
        // 사이클 4번째는 × — OHLC 종가 정답지 실측 (C2a #2277, 종전 원 폴백 교체)
        let mut chart = line_chart(BarGrouping::Clustered);
        chart.line_markers = true;
        chart.series.push(OoxmlSeries {
            values: vec![1.0, 1.0, 1.0, 1.0],
            ..Default::default()
        });
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let ds = marker_ds(&svg);
        assert_eq!(ds.len(), 16);
        let skel: String = ds[12].chars().filter(|c| c.is_ascii_alphabetic()).collect();
        assert_eq!(skel, "MLML", "계열4는 × (두 대각선 열린 경로): {}", ds[12]);
        // × 는 stroke 기반 — 채움이면 안 보임 (열린 경로)
        assert!(
            svg.contains(&format!("d=\"{}\" fill=\"none\"", ds[12])),
            "× 마커는 fill=none + stroke=계열색"
        );
    }

    #[test]
    fn test_line_no_markers_by_default() {
        // 기본값(line_markers=false) → 마커 없음 (꺽은선형/누적꺽은선형 무회귀)
        let svg = render_chart_svg(&line_chart(BarGrouping::Stacked), 0.0, 0.0, 400.0, 300.0);
        assert!(!svg.contains("hwp-chart-marker"), "기본은 무마커");
    }

    #[test]
    fn test_line_clustered_unchanged() {
        // 비누적(기본, 꺽은선형 무회귀 핀): 개별값 축 0~6 + 시리즈1(4.3)이 시리즈2(2.4) 위
        let svg = render_chart_svg(&line_chart(BarGrouping::Clustered), 0.0, 0.0, 400.0, 300.0);
        assert!(svg.contains(">6<"), "개별값 축 max 6");
        assert!(!svg.contains(">15<"), "누적 축 미사용");
        let paths = data_line_paths(&svg);
        assert_eq!(paths.len(), 3);
        let y0 = path_points(&paths[0])[0].1;
        let y1 = path_points(&paths[1])[0].1;
        assert!(y0 < y1, "비누적: 개별값 기준 시리즈1이 위");
    }

    // --- C1b (#1660): 분산형(scatter) 렌더 ---

    fn scatter_chart(style: ScatterStyle) -> OoxmlChart {
        OoxmlChart {
            chart_type: OoxmlChartType::Scatter,
            scatter_style: style,
            series: vec![OoxmlSeries {
                name: "Y1".into(),
                x_values: vec![0.7, 1.8, 2.6],
                values: vec![2.7, 3.2, 0.8],
                series_type: OoxmlChartType::Scatter,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn test_render_scatter_marker_only() {
        // marker: 점만(사이클 글리프 — C2a #2277, 종전 circle 교체), 연결선 없음.
        let svg = render_chart_svg(&scatter_chart(ScatterStyle::Marker), 0.0, 0.0, 400.0, 300.0);
        assert!(
            !svg.contains("<circle"),
            "표식은 circle이 아니라 사이클 글리프"
        );
        assert_eq!(marker_ds(&svg).len(), 3, "1계열×3점 마커");
        assert!(data_line_paths(&svg).is_empty(), "marker는 연결선 없어야");
        assert!(!svg.contains("차트 (미지원)"));
        assert!(svg.contains("hwp-ooxml-chart\""));
    }

    #[test]
    fn test_render_scatter_line_only() {
        // line: 직선만, 표식 없음.
        let svg = render_chart_svg(&scatter_chart(ScatterStyle::Line), 0.0, 0.0, 400.0, 300.0);
        assert_eq!(data_line_paths(&svg).len(), 1, "line은 연결선 있어야");
        assert!(marker_ds(&svg).is_empty(), "line은 표식 없어야");
        assert!(!svg.contains("<circle"));
        assert!(!svg.contains(" C"), "line은 직선(C 베지어 없음)");
    }

    #[test]
    fn test_render_scatter_line_marker() {
        // lineMarker: 직선 + 표식.
        let svg = render_chart_svg(
            &scatter_chart(ScatterStyle::LineMarker),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert_eq!(data_line_paths(&svg).len(), 1);
        assert_eq!(marker_ds(&svg).len(), 3);
        assert!(!svg.contains(" C"), "lineMarker는 직선");
    }

    #[test]
    fn test_render_scatter_smooth() {
        // smoothMarker: 곡선(cubic Bézier C) + 표식.
        let svg = render_chart_svg(
            &scatter_chart(ScatterStyle::SmoothMarker),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert_eq!(marker_ds(&svg).len(), 3);
        assert!(svg.contains(" C"), "smooth는 cubic Bézier(C) 곡선");
    }

    #[test]
    fn test_scatter_markers_use_cycle() {
        // scatter 마커 = 라인과 동일 계열 사이클 (정답지 실측: 계열1 ◆ / 계열2 ■ —
        // 표식만있는분산형-2022.pdf. C2a #2277)
        let mut chart = scatter_chart(ScatterStyle::Marker);
        chart.series.push(OoxmlSeries {
            name: "Y2".into(),
            x_values: vec![0.7, 1.8, 2.6],
            values: vec![1.0, 2.0, 4.0],
            series_type: OoxmlChartType::Scatter,
            ..Default::default()
        });
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let ds = marker_ds(&svg);
        assert_eq!(ds.len(), 6, "2계열×3점");
        let skel = |d: &str| {
            d.chars()
                .filter(|c| c.is_ascii_alphabetic())
                .collect::<String>()
        };
        // 계열1=◆, 계열2=■ (둘 다 4각형 path — 첫 세그먼트 대각/수평으로 구분)
        assert_eq!(skel(&ds[0]), "MLLLZ", "계열1 ◆");
        assert_eq!(skel(&ds[3]), "MLLLZ", "계열2 ■");
        let dia = path_points(&ds[0]);
        assert!((dia[0].1 - dia[1].1).abs() > 1e-6, "◆ 첫 세그먼트 대각");
        let sq = path_points(&ds[3]);
        assert!((sq[0].1 - sq[1].1).abs() < 1e-6, "■ 첫 세그먼트 수평");
    }

    // --- C2a (#2277): stock (주식형) 렌더 ---

    /// 코퍼스 실측 스케일 미러: 고가 max 59 → stock 전용 축 0~80 step 20.
    /// n=3: 고/저/종(HLC), n=4: 시/고/저/종(OHLC — 1월만 하락(시44>종32), 나머지 상승).
    fn stock_chart(n: usize) -> OoxmlChart {
        let ser = |name: &str, values: Vec<f64>, marker: SeriesMarker| OoxmlSeries {
            name: name.into(),
            values,
            marker_symbol: marker,
            series_type: OoxmlChartType::Stock,
            // [#6053] 코퍼스 주식형은 계열 전건이 `a:ln > a:noFill` 이라 선이 없다.
            // 픽스처가 이를 빠뜨리면 실물과 달라져 선이 그려진다.
            line_none: true,
            ..Default::default()
        };
        let mut series = Vec::new();
        if n == 4 {
            series.push(ser(
                "시가",
                vec![44.0, 32.0, 33.0, 34.0],
                SeriesMarker::None,
            ));
        }
        series.push(ser(
            "고가",
            vec![55.0, 57.0, 57.0, 59.0],
            SeriesMarker::None,
        ));
        series.push(ser(
            "저가",
            vec![11.0, 12.0, 13.0, 21.0],
            SeriesMarker::None,
        ));
        series.push(ser(
            "종가",
            vec![32.0, 35.0, 34.0, 35.0],
            SeriesMarker::Auto,
        ));
        OoxmlChart {
            chart_type: OoxmlChartType::Stock,
            has_hi_low_lines: true,
            has_up_down_bars: n == 4,
            up_down_gap_width: (n == 4).then_some(150.0),
            categories: vec!["1월".into(), "2월".into(), "3월".into(), "4월".into()],
            series,
            ..Default::default()
        }
    }

    #[test]
    fn test_stock_axis_unconditional_headroom() {
        // 정답지 실측: max 59 → 0~80 step 20. 경계 조건부 headroom(nice_axis)이면 0~60.
        let svg = render_chart_svg(&stock_chart(3), 0.0, 0.0, 400.0, 300.0);
        assert!(
            svg.contains(">80<"),
            "stock 전용 +1 step 헤드룸 → 축 max 80"
        );
        assert!(svg.contains(">20<"), "step 20");
        assert!(!svg.contains(">100<"), "과확장 금지");
    }

    #[test]
    fn test_stock_hilow_lines_per_category() {
        let svg = render_chart_svg(&stock_chart(3), 0.0, 0.0, 400.0, 300.0);
        assert_eq!(
            svg.matches("hwp-stock-hilow").count(),
            4,
            "카테고리당 고저선 1"
        );
        assert_eq!(
            svg.matches("hwp-stock-candle").count(),
            0,
            "HLC는 캔들 없음"
        );
    }

    #[test]
    fn test_stock_ohlc_candles() {
        let svg = render_chart_svg(&stock_chart(4), 0.0, 0.0, 400.0, 300.0);
        let candles: Vec<&str> = svg
            .split("<rect ")
            .skip(1)
            .filter(|c| c[..c.find("/>").unwrap_or(c.len())].contains("hwp-stock-candle"))
            .collect();
        assert_eq!(candles.len(), 4, "카테고리당 캔들 1");
        let down = candles.iter().filter(|c| c.contains("#404040")).count();
        let up = candles
            .iter()
            .filter(|c| c.contains("fill=\"#ffffff\"") && c.contains("stroke=\"#000000\""))
            .count();
        assert_eq!(down, 1, "1월(시44>종32)만 하락 = 진회색 채움");
        assert_eq!(up, 3, "상승 = 흰 채움 + 검정 테두리");
    }

    #[test]
    fn test_stock_close_marker_only() {
        // 종가(Auto)만 마커 — HLC 종가는 3번째 계열(si=2 → ▲), OHLC는 4번째(si=3 → ×)
        let skel = |d: &str| {
            d.chars()
                .filter(|c| c.is_ascii_alphabetic())
                .collect::<String>()
        };
        let svg3 = render_chart_svg(&stock_chart(3), 0.0, 0.0, 400.0, 300.0);
        let ds3 = marker_ds(&svg3);
        assert_eq!(ds3.len(), 4, "HLC: 종가 4점만 (고/저 무마커)");
        assert_eq!(skel(&ds3[0]), "MLLZ", "HLC 종가 ▲");
        let svg4 = render_chart_svg(&stock_chart(4), 0.0, 0.0, 400.0, 300.0);
        let ds4 = marker_ds(&svg4);
        assert_eq!(ds4.len(), 4, "OHLC: 종가 4점만");
        assert_eq!(skel(&ds4[0]), "MLML", "OHLC 종가 ×");
    }

    #[test]
    fn test_stock_series_count_and_line_are_independent() {
        // [#6053] ① 계열 수는 역할을 정하지 않는다 — 고저선은 전 계열 최소↔최대라 3·4 밖에서도
        // 그려진다. 예전에는 여기서 render_line 으로 폴백했는데, 한컴은 5계열에서도 주식형으로
        // 그린다는 실측이 그 규약을 반증했다(pdf/issue6037/engine/시가고가저가종가-중간계열추가).
        let mut chart = stock_chart(3);
        chart.series.truncate(2); // [고가, 저가]
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(
            svg.matches("hwp-stock-hilow").count(),
            4,
            "카테고리당 고저선 1 — 선형 폴백이 아니다",
        );
        // upDownBars 가 없는 픽스처(n != 4)라 몸통은 서지 않는다.
        assert_eq!(svg.matches("hwp-stock-candle").count(), 0);
        assert!(!svg.contains("hwp-ooxml-chart-fallback"));

        // ② 계열 선은 `a:ln > a:noFill` 표기가 가른다. 코퍼스 주식형은 전건이 그 표기를 달고
        // 있어 선이 없고(고저선·캔들이 그림을 만든다), 표기가 없는 계열 — 한컴 편집기가 새로
        // 더한 계열이 그렇다 — 만 선을 얻는다. 한컴이 그 계열을 선으로 그리는 것과 같다.
        let mut with_line = stock_chart(4);
        assert_eq!(
            data_line_paths(&render_chart_svg(&with_line, 0.0, 0.0, 400.0, 300.0)).len(),
            0,
            "코퍼스 구성(전건 noFill)은 계열 선이 없다",
        );
        with_line.series.push(OoxmlSeries {
            name: "새 계열".into(),
            values: vec![11.0, 11.0, 11.0, 11.0],
            series_type: OoxmlChartType::Stock,
            line_none: false,
            ..Default::default()
        });
        assert_eq!(
            data_line_paths(&render_chart_svg(&with_line, 0.0, 0.0, 400.0, 300.0)).len(),
            1,
            "noFill 표기가 없는 계열만 선을 얻는다",
        );
    }

    // --- C2a (#2277) stage3: 범례 순서 규칙 (정답지 28종 전수 실측 — 예외 0) ---

    /// 이름 있는 3계열 차트 (범례 순서 검증용). 우측 범례 = 코퍼스 전 샘플 legendPos=r.
    fn named3(chart_type: OoxmlChartType, grouping: BarGrouping) -> OoxmlChart {
        let ser = |i: usize| OoxmlSeries {
            name: format!("계열 {}", i + 1),
            values: vec![4.3, 2.5, 3.5, 4.5],
            series_type: chart_type,
            ..Default::default()
        };
        let mut c = OoxmlChart {
            chart_type,
            legend_pos: LegendPos::Right,
            series: vec![ser(0), ser(1), ser(2)],
            categories: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            ..Default::default()
        };
        match chart_type {
            OoxmlChartType::Line => c.line_grouping = grouping,
            _ => c.grouping = grouping,
        }
        c
    }

    fn first_legend_label(chart: &OoxmlChart) -> String {
        legend_items(chart)
            .first()
            .map(|(l, _, _)| l.clone())
            .unwrap_or_default()
    }

    #[test]
    fn test_legend_order_rule_table() {
        use BarGrouping::*;
        use OoxmlChartType::*;
        // 역순 = (세로 값축 && 누적/백프로) || (가로막대 && 묶음) — 실측 28종 예외 0
        let cases: &[(OoxmlChartType, BarGrouping, bool)] = &[
            (Column, Stacked, true),
            (Column, PercentStacked, true),
            (Column, Clustered, false),
            (Bar, Clustered, true),
            (Bar, Stacked, false),
            (Bar, PercentStacked, false),
            (Line, Stacked, true),
            (Line, PercentStacked, true),
            (Line, Clustered, false), // standard 라인
        ];
        for &(t, g, reversed) in cases {
            let expect = if reversed { "계열 3" } else { "계열 1" };
            assert_eq!(
                first_legend_label(&named3(t, g)),
                expect,
                "{:?}/{:?} → 역순={}",
                t,
                g,
                reversed
            );
        }
    }

    #[test]
    fn test_legend_order_3d_same_as_2d() {
        // 실측: 3D누적세로·3D묶은가로=역순, 3D묶은세로·3D누적가로=정순 — 2D와 동일 규칙
        let mut c = named3(OoxmlChartType::Column, BarGrouping::Stacked);
        c.is_3d = true;
        assert_eq!(first_legend_label(&c), "계열 3", "3D 누적세로 역순");
        let mut c = named3(OoxmlChartType::Bar, BarGrouping::Clustered);
        c.is_3d = true;
        assert_eq!(first_legend_label(&c), "계열 3", "3D 묶은가로 역순");
    }

    #[test]
    fn test_legend_order_forward_for_stock_and_bottom_legend() {
        // stock = 정순 (실측: 고가→저가→종가)
        let mut c = stock_chart(3);
        c.legend_pos = LegendPos::Right;
        assert_eq!(first_legend_label(&c), "고가");
        // 하단 가로 범례는 코퍼스 미실측 — 역순 규칙 미적용 (현행 정순 유지)
        let mut c2 = named3(OoxmlChartType::Column, BarGrouping::Stacked);
        c2.legend_pos = LegendPos::Bottom;
        assert_eq!(first_legend_label(&c2), "계열 1");
    }

    #[test]
    fn test_legend_order_combo_forward() {
        // 콤보(막대+라인)는 정순 고정 — 역순 규칙에서 명시 제외
        let mut c = named3(OoxmlChartType::Column, BarGrouping::Stacked);
        c.series[2].series_type = OoxmlChartType::Line;
        assert_eq!(first_legend_label(&c), "계열 1");
    }

    #[test]
    fn test_hbar_clustered_slot_series1_at_bottom() {
        // 묶은가로 실측: 슬롯 내 위→아래 = 계열3→2→1 (계열1이 맨 아래 = y 최대).
        // 범례 역순과 세트로 시각 일치 (#2277 stage3).
        let c = named3(OoxmlChartType::Bar, BarGrouping::Clustered);
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let rect_y = |color: &str| -> f64 {
            let tag = svg
                .split("<rect ")
                .skip(1)
                .map(|ch| &ch[..ch.find("/>").unwrap_or(ch.len())])
                .find(|t| t.contains(&format!("fill=\"{}\"", color)))
                .unwrap_or_else(|| panic!("{color} 막대 없음"));
            let p = tag.find("y=\"").unwrap() + 3;
            let e = tag[p..].find('"').unwrap();
            tag[p..p + e].parse().unwrap()
        };
        assert!(
            rect_y("#6183d7") > rect_y("#b0b0b0"),
            "계열1(파랑)이 슬롯 맨 아래 (y가 계열3(회색)보다 커야)"
        );
    }

    // --- C2a (#2277) stage5: 특이케이스 1카테고리 미니차트 0.5축 ---

    #[test]
    fn test_hbar_single_category_half_step() {
        // 같은 값·글꼴·가용 너비의 값축은 범주 개수만으로 눈금을 절반으로
        // 만들지 않는다. 원본 값의 포함과 공통 축 계획의 일관성을 보호한다.
        let mut c = named3(OoxmlChartType::Bar, BarGrouping::Clustered);
        c.series.truncate(1);
        c.series[0].values = vec![4.3];
        c.categories = vec!["항목 1".into()];
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let labels = numeric_labels(&svg);
        assert_eq!(labels.first(), Some(&0.0));
        assert!(labels.last().unwrap() >= &(4.3 * 1.1));
        c.series[0].values = vec![4.3; 4];
        c.categories = (1..=4).map(|i| format!("항목 {i}")).collect();
        let svg4 = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(labels, numeric_labels(&svg4), "같은 값축의 눈금과 순서");
    }

    // --- C2a (#2277) stage4: 범례 스와치 글리프 (SwatchKind) ---

    /// 범례 그룹(`hwp-chart-legend`) 조각만 잘라 반환.
    fn legend_fragment(svg: &str) -> &str {
        let start = svg
            .find("<g class=\"hwp-chart-legend\">")
            .expect("범례 그룹 없음");
        let end = svg[start..].find("</g>").expect("범례 그룹 종료") + start;
        &svg[start..end]
    }

    #[test]
    fn test_legend_swatch_marker_line_has_glyph() {
        // 실측(표식이있는꺽은선형): 스와치 = 선분 + 플롯 마커와 동일 글리프 (—◆—)
        let mut c = named3(OoxmlChartType::Line, BarGrouping::Clustered);
        c.line_markers = true;
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let legend = legend_fragment(&svg);
        assert_eq!(
            legend.matches("hwp-legend-glyph").count(),
            3,
            "계열별 글리프 1개"
        );
        assert_eq!(
            legend.matches("stroke-width=\"3.00\"").count(),
            3,
            "선분 스와치 유지"
        );
        // 플롯 마커 카운트 무오염 (issue_2129 보호 — 별도 클래스)
        assert_eq!(
            svg.matches("hwp-chart-marker").count(),
            12,
            "플롯 마커 12개 불변"
        );
    }

    #[test]
    fn test_legend_swatch_plain_line_no_glyph() {
        // 실측(꺽은선형): 무표식 라인 스와치 = 선분만 (글리프 없음, 현행 유지)
        let c = named3(OoxmlChartType::Line, BarGrouping::Clustered);
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let legend = legend_fragment(&svg);
        assert_eq!(legend.matches("hwp-legend-glyph").count(), 0);
        assert_eq!(legend.matches("stroke-width=\"3.00\"").count(), 3);
    }

    #[test]
    fn test_legend_swatch_scatter_marker_only_glyph_only() {
        // 실측(표식만있는분산형): 스와치 = 마커 글리프만 (선분 없음)
        let mut c = scatter_chart(ScatterStyle::Marker);
        c.legend_pos = LegendPos::Right;
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let legend = legend_fragment(&svg);
        assert_eq!(
            legend.matches("hwp-legend-glyph").count(),
            1,
            "1계열 글리프"
        );
        assert_eq!(
            legend.matches("stroke-width=\"3.00\"").count(),
            0,
            "표식만은 선분 스와치 없음"
        );
    }

    #[test]
    fn test_legend_swatch_scatter_line_marker_line_glyph() {
        // 실측(직선및표식/곡선및표식): 스와치 = 선분 + 글리프
        let mut c = scatter_chart(ScatterStyle::LineMarker);
        c.legend_pos = LegendPos::Right;
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let legend = legend_fragment(&svg);
        assert_eq!(legend.matches("hwp-legend-glyph").count(), 1);
        assert_eq!(
            legend.matches("stroke-width=\"3.00\"").count(),
            1,
            "선분 스와치 동반"
        );
    }

    #[test]
    fn test_legend_swatch_stock_blank_except_close() {
        // 실측(stock 2종): 시/고/저 스와치 없음(라벨 정렬 유지), 종가만 글리프
        let mut c = stock_chart(4);
        c.legend_pos = LegendPos::Right;
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let legend = legend_fragment(&svg);
        assert_eq!(
            legend.matches("hwp-legend-glyph").count(),
            1,
            "종가(Auto)만 글리프"
        );
        assert_eq!(
            legend.matches("<rect ").count(),
            0,
            "stock 범례에 색 사각형 스와치 없음"
        );
        assert_eq!(
            legend.matches("stroke-width=\"3.00\"").count(),
            0,
            "stock 범례에 선분 스와치 없음"
        );
        for name in ["시가", "고가", "저가", "종가"] {
            assert!(
                legend.contains(&format!(">{name}</text>")),
                "{name} 라벨 유지"
            );
        }
    }

    #[test]
    fn test_legend_swatch_square_unchanged_for_bars() {
        // 막대 범례는 계열별 정사각 키다. 글자 크기에서 만든 키를 고정
        // 10px 문자열이나 속성 순서로 판정하지 않는다.
        let c = named3(OoxmlChartType::Column, BarGrouping::Clustered);
        let svg = render_chart_svg(&c, 0.0, 0.0, 400.0, 300.0);
        let legend = legend_fragment(&svg);
        let keys: Vec<_> = legend
            .split("<rect ")
            .skip(1)
            .filter(|tag| tag.contains("class=\"hwp-chart-legend-key\""))
            .collect();
        assert_eq!(keys.len(), c.series.len(), "계열별 범례 키의 누락·중복");
        for key in keys {
            let width = attr_f64_of(key, "width=\"").unwrap();
            let height = attr_f64_of(key, "height=\"").unwrap();
            assert!(width > 0.0);
            assert_eq!(width, height, "막대 범례의 정사각형 계약");
        }
        assert_eq!(legend.matches("hwp-legend-glyph").count(), 0);
    }

    #[test]
    fn test_render_scatter_decimal_axis_labels() {
        // 소수 데이터 → 소수 축 라벨 (format_num 정수 반올림이 아니라 format_axis_num).
        // 0-baseline clamp 후 X 0~3(step 0.5) → 눈금 0.5/1.5/2.5 등 (소수 라벨). — C1c 갭④
        let svg = render_chart_svg(&scatter_chart(ScatterStyle::Marker), 0.0, 0.0, 400.0, 300.0);
        assert!(
            svg.contains(">2.5<"),
            "분산형 축은 소수 라벨이어야 (정수 반올림 시 '2'로 손상)",
        );
        assert!(!svg.contains("차트 (미지원)"));
    }

    #[test]
    fn test_render_scatter_zero_baseline() {
        // 양수 데이터 → 축이 0부터 (한컴 분산형 PDF 정합). 0 라벨이 X·Y에 존재.
        let svg = render_chart_svg(&scatter_chart(ScatterStyle::Marker), 0.0, 0.0, 400.0, 300.0);
        assert!(svg.contains(">0<"), "분산형 축은 0 기준선이어야");
    }

    // --- C1c (#1882) 갭①: 자동 제목 ---

    #[test]
    fn test_render_auto_title_placeholder() {
        // c:title 요소 존재 + autoTitleDeleted=0 + 명시 텍스트 없음 →
        // 한컴처럼 자동 제목 "차트 제목" 렌더 (regular weight).
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Column,
            has_title_elem: true,
            series: vec![OoxmlSeries {
                values: vec![1.0, 2.0],
                series_type: OoxmlChartType::Column,
                ..Default::default()
            }],
            categories: vec!["a".into(), "b".into()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(svg.contains("차트 제목"), "자동 제목 placeholder 렌더");
        assert!(
            !svg.contains("font-weight=\"600\""),
            "한컴 제목은 regular weight (600 아님)"
        );
    }

    #[test]
    fn test_render_no_auto_title_when_deleted_or_absent() {
        // autoTitleDeleted=1 또는 c:title 요소 자체가 없으면 자동 제목 없음.
        let base = OoxmlChart {
            chart_type: OoxmlChartType::Column,
            series: vec![OoxmlSeries {
                values: vec![1.0, 2.0],
                series_type: OoxmlChartType::Column,
                ..Default::default()
            }],
            categories: vec!["a".into(), "b".into()],
            ..Default::default()
        };
        let deleted = OoxmlChart {
            has_title_elem: true,
            auto_title_deleted: true,
            ..base.clone()
        };
        assert!(!render_chart_svg(&deleted, 0.0, 0.0, 400.0, 300.0).contains("차트 제목"));
        // has_title_elem=false (기본값) → 자동 제목 없음
        assert!(!render_chart_svg(&base, 0.0, 0.0, 400.0, 300.0).contains("차트 제목"));
    }

    // --- #1882 v2: 단일 시리즈 이름 자동 제목 fallback ---

    /// 제목 텍스트(`class="hwp-chart-title"`)만 추출
    fn title_text(svg: &str) -> Option<String> {
        let chunk = svg.split("class=\"hwp-chart-title\"").nth(1)?;
        let s = chunk.find('>')? + 1;
        let e = s + chunk[s..].find('<')?;
        Some(chunk[s..e].to_string())
    }

    fn single_series_chart(name: &str, chart_type: OoxmlChartType) -> OoxmlChart {
        OoxmlChart {
            chart_type,
            has_title_elem: true,
            series: vec![OoxmlSeries {
                name: name.into(),
                values: vec![4.3, 2.5],
                series_type: chart_type,
                ..Default::default()
            }],
            categories: vec!["a".into(), "b".into()],
            ..Default::default()
        }
    }

    #[test]
    fn test_render_auto_title_single_series_uses_name() {
        // 한컴 실측: 단일 시리즈면 자동 제목 = 시리즈 이름 (원형 5종 "판매",
        // 단일 시리즈 가로막대 "계열 1" — 차트 종류 불문 시리즈 수 기준 규칙).
        for chart_type in [
            OoxmlChartType::Pie,
            OoxmlChartType::Bar,
            OoxmlChartType::Column,
        ] {
            let svg = render_chart_svg(
                &single_series_chart("판매", chart_type),
                0.0,
                0.0,
                400.0,
                300.0,
            );
            assert_eq!(
                title_text(&svg).as_deref(),
                Some("판매"),
                "{chart_type:?}: 단일 시리즈 이름이 제목이어야"
            );
        }
    }

    #[test]
    fn test_render_auto_title_single_series_fallbacks() {
        // 단일 시리즈여도 이름이 비면 placeholder 유지.
        let unnamed = single_series_chart("", OoxmlChartType::Column);
        let svg = render_chart_svg(&unnamed, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(title_text(&svg).as_deref(), Some("차트 제목"));

        // 명시 제목이 있으면 시리즈 이름보다 우선.
        let mut explicit = single_series_chart("판매", OoxmlChartType::Column);
        explicit.title = Some("명시 제목".into());
        let svg = render_chart_svg(&explicit, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(title_text(&svg).as_deref(), Some("명시 제목"));

        // autoTitleDeleted=1이면 시리즈 이름 fallback도 억제 (제목 요소 없음).
        let mut suppressed = single_series_chart("판매", OoxmlChartType::Column);
        suppressed.auto_title_deleted = true;
        let svg = render_chart_svg(&suppressed, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(title_text(&svg), None);

        // 다계열이면 종전대로 placeholder (이름 있는 2계열).
        let mut multi = single_series_chart("판매", OoxmlChartType::Column);
        multi.series.push(OoxmlSeries {
            name: "재고".into(),
            values: vec![1.0, 2.0],
            series_type: OoxmlChartType::Column,
            ..Default::default()
        });
        let svg = render_chart_svg(&multi, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(title_text(&svg).as_deref(), Some("차트 제목"));
    }

    // --- C1c (#1882) 갭③: 범례 우측 배치 ---

    /// `hwp-chart-legend` 그룹 안 첫 `<text>`의 지정 속성 값
    fn legend_first_text_attr(svg: &str, attr: &str) -> f64 {
        let g = svg
            .split("class=\"hwp-chart-legend\"")
            .nth(1)
            .expect("범례 그룹");
        let text = g.split("<text ").nth(1).expect("범례 텍스트");
        let pat = format!("{attr}=\"");
        let s = text.find(&pat).expect("attr") + pat.len();
        let e = s + text[s..].find('"').expect("attr close");
        text[s..e].parse().expect("f64")
    }

    fn named_chart(legend_pos: LegendPos) -> OoxmlChart {
        OoxmlChart {
            chart_type: OoxmlChartType::Column,
            legend_pos,
            series: vec![
                OoxmlSeries {
                    name: "계열 1".into(),
                    values: vec![1.0, 2.0],
                    series_type: OoxmlChartType::Column,
                    ..Default::default()
                },
                OoxmlSeries {
                    name: "계열 2".into(),
                    values: vec![3.0, 4.0],
                    series_type: OoxmlChartType::Column,
                    ..Default::default()
                },
            ],
            categories: vec!["a".into(), "b".into()],
            ..Default::default()
        }
    }

    #[test]
    fn test_render_legend_right_vertical() {
        // legendPos=Right → 범례가 플롯 우측(x > 차트 폭 65%)에 세로 스택.
        let svg = render_chart_svg(&named_chart(LegendPos::Right), 0.0, 0.0, 400.0, 300.0);
        let tx = legend_first_text_attr(&svg, "x");
        assert!(tx > 260.0, "우측 범례 텍스트 x={tx} > 260 이어야");
        let ty = legend_first_text_attr(&svg, "y");
        assert!(ty < 250.0, "우측 범례는 플롯 세로 중앙부(y={ty} < 250)여야");
    }

    #[test]
    fn test_render_legend_bottom_default_unchanged() {
        // 기본(Bottom) → 종전 하단 가로 배치 유지.
        let svg = render_chart_svg(&named_chart(LegendPos::Bottom), 0.0, 0.0, 400.0, 300.0);
        let ty = legend_first_text_attr(&svg, "y");
        assert!(ty > 270.0, "하단 범례 텍스트 y={ty} > 270 이어야");
    }

    #[test]
    fn test_horizontal_bar_category_labels_not_clipped() {
        // 가로 막대: 좌측은 숫자 값축이 아니라 카테고리 라벨("항목 1" 등) —
        // left_pad를 값축 숫자 폭(2자≈32px)으로 잡으면 라벨이 차트 왼쪽 밖으로 잘림.
        // 카테고리 라벨 anchor x(= plot_x - 4)가 라벨 폭 이상 확보돼야 한다.
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Bar,
            series: vec![OoxmlSeries {
                values: vec![4.3, 2.5, 3.5, 4.5],
                series_type: OoxmlChartType::Bar,
                ..Default::default()
            }],
            categories: vec![
                "항목 1".into(),
                "항목 2".into(),
                "항목 3".into(),
                "항목 4".into(),
            ],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let chunk = svg.split(">항목 1<").next().expect("카테고리 라벨");
        let tag_start = chunk.rfind("<text ").expect("text 태그");
        let x = attr_f64_of(&chunk[tag_start..], "x=\"").expect("x 속성");
        assert!(
            x >= 45.0,
            "카테고리 라벨 anchor x={x} — 라벨 폭(≈40px)만큼 왼쪽 여백 필요"
        );
    }

    fn attr_f64_of(tag: &str, pat: &str) -> Option<f64> {
        let s = tag.find(pat)? + pat.len();
        let e = s + tag[s..].find('"')?;
        tag[s..e].parse().ok()
    }

    /// 아래 합성 계약의 범주 이름은 문자인 반면 값축 라벨은 숫자다.
    fn numeric_labels(svg: &str) -> Vec<f64> {
        svg.split("<text ")
            .skip(1)
            .filter_map(|tag| {
                let (_, body) = tag.split_once('>')?;
                body.split_once("</text>")?.0.parse().ok()
            })
            .collect()
    }

    #[test]
    fn test_render_legend_right_narrow_chart_no_panic() {
        // 폭이 좁으면(w*0.30 < 50) clamp(50, w*0.30)이 min>max로 패닉하던 결함 가드 —
        // 하단 폴백으로 렌더되고 패닉하지 않아야 한다. NaN 폭도 패닉 금지.
        let svg = render_chart_svg(&named_chart(LegendPos::Right), 0.0, 0.0, 100.0, 80.0);
        assert!(
            svg.contains("hwp-chart-legend"),
            "좁은 차트는 하단 폴백 범례"
        );
        let _ = render_chart_svg(&named_chart(LegendPos::Right), 0.0, 0.0, f64::NAN, 80.0);
    }

    // --- C1c (#1882) 갭④: Y축 headroom + step 기반 눈금 (한컴 실측 앵커 3점) ---

    #[test]
    fn test_axis_headroom_bar_max_on_boundary() {
        // 값5.0은 축 끝에 붙지 않고 여유 범위 안에 있다. 다른 프레임의
        // 성긴 라벨 목록을 재사용하지 않고 값의 포함과 눈금 순서를 검사한다.
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Column,
            series: vec![
                OoxmlSeries {
                    values: vec![4.3, 2.5, 3.5, 4.5],
                    series_type: OoxmlChartType::Column,
                    ..Default::default()
                },
                OoxmlSeries {
                    values: vec![2.0, 2.0, 3.0, 5.0],
                    series_type: OoxmlChartType::Column,
                    ..Default::default()
                },
            ],
            categories: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let labels = numeric_labels(&svg);
        assert_eq!(labels.first(), Some(&0.0));
        assert!(labels.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(
            labels.last().unwrap() >= &(5.0 * 1.1),
            "원본 최댓값과 범위 여유"
        );
        assert!(
            labels.last().unwrap() <= &10.0,
            "데이터와 무관한 과대 범위 금지"
        );
        let short = render_chart_svg(&chart, 0.0, 0.0, 400.0, 150.0);
        assert!(
            labels.len() > numeric_labels(&short).len(),
            "더 긴 값축은 같은 글꼴의 눈금을 더 많이 수용"
        );
    }

    #[test]
    fn test_axis_vertical_stacked_coarse_ticks() {
        // 누적 세로막대는 개별 최대값이 아닌 합12.3을 포함한다.
        // 눈금의 고정 개수 대신 같은 프레임의 비누적 대조와 비교한다.
        let mut chart = bars_chart(BarGrouping::Stacked);
        chart.series[0].values = vec![4.3, 2.5, 3.5, 4.5];
        chart.series[1].values = vec![2.4, 4.4, 1.8, 2.8];
        chart.series[2].values = vec![2.0, 2.0, 3.0, 5.0];
        chart.categories = vec!["a".into(), "b".into(), "c".into(), "d".into()];
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let labels = numeric_labels(&svg);
        assert_eq!(labels.first(), Some(&0.0));
        assert!(labels.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(labels.last().unwrap() >= &(12.3 * 1.1));
        chart.grouping = BarGrouping::Clustered;
        let plain = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(labels.last().unwrap() > numeric_labels(&plain).last().unwrap());
    }

    #[test]
    fn test_axis_horizontal_stacked_fine_ticks() {
        // 한컴 실측: 누적'가로'막대(합 max 12.3) → 축 0~14 step 2 (가로 값축은 ~5칸).
        let mut chart = bars_chart(BarGrouping::Stacked);
        chart.chart_type = OoxmlChartType::Bar;
        chart.series[0].values = vec![4.3, 2.5, 3.5, 4.5];
        chart.series[1].values = vec![2.4, 4.4, 1.8, 2.8];
        chart.series[2].values = vec![2.0, 2.0, 3.0, 5.0];
        for s in &mut chart.series {
            s.series_type = OoxmlChartType::Bar;
        }
        chart.categories = vec!["a".into(), "b".into(), "c".into(), "d".into()];
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        for want in [">2<", ">14<"] {
            assert!(
                svg.contains(want),
                "가로 누적 라벨 {want} 있어야 (0~14 step 2)"
            );
        }
        assert!(!svg.contains(">15<"), "가로 누적은 0~14 (15 아님)");
    }

    #[test]
    fn test_axis_horizontal_clustered_headroom_keeps_step() {
        // 한컴 실측: 묶은'가로'막대(max 5.0, step 1 경계) → 0~6 **step 1 유지**
        // (라벨 0~6 전부 — 경계 headroom 후 step 재계산하지 않음).
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Bar,
            series: vec![
                OoxmlSeries {
                    values: vec![4.3, 2.5, 3.5, 4.5],
                    series_type: OoxmlChartType::Bar,
                    ..Default::default()
                },
                OoxmlSeries {
                    values: vec![2.0, 2.0, 3.0, 5.0],
                    series_type: OoxmlChartType::Bar,
                    ..Default::default()
                },
            ],
            categories: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        for want in [">1<", ">3<", ">5<", ">6<"] {
            assert!(
                svg.contains(want),
                "가로 묶은 라벨 {want} 있어야 (0~6 step 1)"
            );
        }
    }

    #[test]
    fn test_axis_3d_clustered_no_headroom() {
        // 한컴 실측: 3D 묶은막대는 세로·가로 모두 0~5 step 1 — 촘촘 눈금 + 경계
        // headroom 없음 (2D 묶은세로 0~6 step 2 / 2D 묶은가로 0~6 step 1과 다름).
        for chart_type in [OoxmlChartType::Column, OoxmlChartType::Bar] {
            let chart = OoxmlChart {
                chart_type,
                is_3d: true,
                series: vec![OoxmlSeries {
                    values: vec![4.3, 2.5, 3.5, 5.0],
                    series_type: chart_type,
                    ..Default::default()
                }],
                categories: vec!["a".into(), "b".into(), "c".into(), "d".into()],
                ..Default::default()
            };
            let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
            for want in [">1<", ">4<", ">5<"] {
                assert!(
                    svg.contains(want),
                    "{chart_type:?}: 3D 묶은 라벨 {want} (0~5 step 1)"
                );
            }
            assert!(
                !svg.contains(">6<"),
                "{chart_type:?}: 3D 묶은은 headroom 없음 (0~5)"
            );
        }
    }

    #[test]
    fn test_axis_3d_stacked_vertical_extra_headroom() {
        // 한컴 실측: 3D 누적'세로'(합 max 12.3) → 0~20 step 5 (2D 15 + 1 step).
        let mut chart = bars_chart(BarGrouping::Stacked);
        chart.is_3d = true;
        chart.series[0].values = vec![4.3, 2.5, 3.5, 4.5];
        chart.series[1].values = vec![2.4, 4.4, 1.8, 2.8];
        chart.series[2].values = vec![2.0, 2.0, 3.0, 5.0];
        chart.categories = vec!["a".into(), "b".into(), "c".into(), "d".into()];
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(svg.contains(">20<"), "3D 누적세로는 0~20 (2D 15 + 1 step)");
        assert!(!svg.contains(">14<"));

        // 3D 누적'가로'는 2D 가로와 동일 (0~14 step 2, 실측).
        let mut hchart = chart.clone();
        hchart.chart_type = OoxmlChartType::Bar;
        for s in &mut hchart.series {
            s.series_type = OoxmlChartType::Bar;
        }
        let hsvg = render_chart_svg(&hchart, 0.0, 0.0, 400.0, 300.0);
        assert!(hsvg.contains(">14<"), "3D 누적가로는 2D와 동일 0~14");
        assert!(!hsvg.contains(">16<") && !hsvg.contains(">20<"));
    }

    #[test]
    fn test_horizontal_bar_categories_bottom_up() {
        // 한컴 실측: 가로막대는 카테고리를 아래→위로 배치 (항목 1이 맨 아래).
        let chart = OoxmlChart {
            chart_type: OoxmlChartType::Bar,
            series: vec![OoxmlSeries {
                values: vec![1.0, 2.0],
                series_type: OoxmlChartType::Bar,
                ..Default::default()
            }],
            categories: vec!["catA".into(), "catB".into()],
            ..Default::default()
        };
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let y_of = |label: &str| -> f64 {
            let chunk = svg.split(&format!(">{label}<")).next().expect("라벨");
            let tag = &chunk[chunk.rfind("<text ").expect("text")..];
            attr_f64_of(tag, "y=\"").expect("y")
        };
        assert!(
            y_of("catA") > y_of("catB"),
            "첫 카테고리(catA)가 아래쪽(y 큼)이어야: catA={} catB={}",
            y_of("catA"),
            y_of("catB"),
        );
    }

    #[test]
    fn test_stacked_vertical_bars_align_with_category_labels() {
        // 누적 세로 막대 x가 plot_y 기반으로 계산되던 결함 가드 — 막대 중심이
        // 카테고리 라벨 중심과 일치해야 한다 (y 오프셋이 있는 배치에서 검증).
        let svg = render_chart_svg(&bars_chart(BarGrouping::Stacked), 0.0, 100.0, 400.0, 300.0);
        let label_chunk = svg.split(">a<").next().expect("라벨 a");
        let label_x = attr_f64_of(
            &label_chunk[label_chunk.rfind("<text ").expect("text")..],
            "x=\"",
        )
        .expect("라벨 x");
        let bar_chunk = svg.split("fill=\"#6183d7\"").next().expect("첫 파랑 막대");
        let bar_tag = &bar_chunk[bar_chunk.rfind("<rect ").expect("rect")..];
        let bar_center = attr_f64_of(bar_tag, "x=\"").expect("x")
            + attr_f64_of(bar_tag, "width=\"").expect("w") / 2.0;
        assert!(
            (bar_center - label_x).abs() < 2.0,
            "누적 막대 중심({bar_center})과 라벨 중심({label_x}) 불일치",
        );
    }

    #[test]
    fn test_axis_headroom_scatter_y_on_boundary() {
        // 한컴 실측 앵커: scatter Y max 4.0(step 1 경계) → 축 0~5, 라벨 1 간격
        // (표식만있는분산형-2022.pdf).
        let mut chart = scatter_chart(ScatterStyle::Marker);
        chart.series[0].values = vec![2.7, 3.2, 4.0];
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(svg.contains(">5<"), "Y축 headroom: max 4.0 → 축 0~5");
        assert!(svg.contains(">4<"), "step 1 라벨 유지");
    }

    #[test]
    fn test_axis_no_headroom_when_max_off_boundary() {
        // 한컴 실측 앵커: scatter X max 2.6(경계 아님) → 축 0~3, step 0.5 유지
        // (무조건 step 재계산 시 1.0으로 승격되는 회귀 방지).
        let svg = render_chart_svg(&scatter_chart(ScatterStyle::Marker), 0.0, 0.0, 400.0, 300.0);
        for want in [">0.5<", ">2.5<", ">3<"] {
            assert!(svg.contains(want), "X축 {want} 있어야 (0~3, step 0.5)");
        }
    }

    // --- C2b (#2278) Stage 1: 3D 막대 압출 ---

    fn bars3d_chart(chart_type: OoxmlChartType, grouping: BarGrouping) -> OoxmlChart {
        let mut chart = bars_chart(grouping);
        chart.chart_type = chart_type;
        chart.is_3d = true;
        chart
    }

    #[test]
    fn test_shade_lighten_darken() {
        // 채널별 선형 보간: +0.25 = 흰색 방향 25%, -0.25 = 검정 방향 25%
        assert_eq!(shade(0x006183D7, 0.25), 0x0089A2E1);
        assert_eq!(shade(0x006183D7, -0.25), 0x004962A1);
        // 극단값 클램프
        assert_eq!(shade(0x00123456, 1.0), 0x00FFFFFF);
        assert_eq!(shade(0x00123456, -1.0), 0x00000000);
        // factor 0 항등 + 상위(알파) 바이트 보존
        assert_eq!(shade(0xFF6183D7, 0.0), 0xFF6183D7);
        assert_eq!(shade(0xFF6183D7, 0.25) >> 24, 0xFF);
    }

    #[test]
    fn test_bar3d_clustered_faces_both_orientations() {
        // 3D 묶은: 막대(2cat×3ser=6)마다 top/side 면 1쌍 (정답지: 윗면 밝게 +
        // 우측면 어둡게 사선 압출). 2D는 면 없음.
        // [지원 범위 — PR #2500 리뷰 P2] 이 시어 투영은 rAngAx=1(직각 축)
        // 코퍼스 한정 근사다. rAngAx=0(회전 투영)·rotX/rotY 임의 조합은
        // 동일 시어로 폴백하며 정답지 검증이 없다 — 별도 후속 트랙.
        for chart_type in [OoxmlChartType::Column, OoxmlChartType::Bar] {
            let chart = bars3d_chart(chart_type, BarGrouping::Clustered);
            let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
            assert_eq!(
                svg.matches("hwp-bar3d-top").count(),
                6,
                "{chart_type:?}: top 면 6개"
            );
            assert_eq!(
                svg.matches("hwp-bar3d-side").count(),
                6,
                "{chart_type:?}: side 면 6개"
            );
        }
        let svg2d = render_chart_svg(&bars_chart(BarGrouping::Clustered), 0.0, 0.0, 400.0, 300.0);
        assert!(!svg2d.contains("hwp-bar3d-"), "2D 묶은막대에 3D 면 없어야");
    }

    #[test]
    fn test_bar3d_stacked_all_segments_extrude() {
        // 3D 누적: 모든 세그먼트가 자기 색 top/side를 그림 (2cat×3ser=6쌍).
        // 은면 제거는 페인트 순서(세로: 아래→위 = 계열1 먼저)가 담당 — 순서 핀.
        let chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Stacked);
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(svg.matches("hwp-bar3d-top").count(), 6, "top 면 6개");
        assert_eq!(svg.matches("hwp-bar3d-side").count(), 6, "side 면 6개");
        let s1 = color_hex(shade(palette(0), BAR3D_SIDE_SHADE));
        let s3 = color_hex(shade(palette(2), BAR3D_SIDE_SHADE));
        assert!(
            svg.find(&s1).expect("계열1 side 색") < svg.find(&s3).expect("계열3 side 색"),
            "누적 페인트 순서: 계열1(아래) 먼저 → 계열3(위) 나중"
        );
    }

    #[test]
    fn test_bar3d_zero_segment_skipped() {
        // 0값 세그먼트는 면 무방출 — 이웃 세그먼트의 캡(top) 재도색 방지.
        let mut chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Stacked);
        chart.series[1].values = vec![0.0, 1.0]; // 카테고리 a의 계열2 = 0
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(
            svg.matches("hwp-bar3d-top").count(),
            5,
            "0값 세그먼트는 스킵 (6-1)"
        );
    }

    // --- C2b (#2278) v2: 투영 기하 헬퍼 ---

    /// room 그룹 조각 (첫 </g>까지)
    fn room_slice(svg: &str) -> &str {
        let s = svg.find("hwp-bar3d-room").expect("room");
        let room = &svg[s..];
        &room[..room.find("</g>").expect("room 닫힘")]
    }

    /// polygon points="..." → (x,y) 목록
    fn poly_points(chunk: &str) -> Vec<(f64, f64)> {
        let pts = &chunk[chunk.find("points=\"").expect("points") + 8..];
        let pts = &pts[..pts.find('"').expect("닫는 따옴표")];
        pts.split_whitespace()
            .map(|p| {
                let mut it = p.split(',');
                (
                    it.next().unwrap().parse().unwrap(),
                    it.next().unwrap().parse().unwrap(),
                )
            })
            .collect()
    }

    /// 방 바닥 폴리곤(room 첫 polygon) 4점: p1=(fx,fyb) p2=(fx+dxf,fyb−dyf)
    /// p3=(fx+fw+dxf,·) p4=(fx+fw,fyb) — 씬 파라미터를 SVG에서 역산하는 기준
    fn floor_points(svg: &str) -> Vec<(f64, f64)> {
        let room = room_slice(svg);
        let start = room.find("<polygon").expect("바닥 폴리곤");
        poly_points(&room[start..])
    }

    /// 첫 top 면 폴리곤 → 막대 압출 벡터 (bdx, bdy)
    fn bar_extrusion(svg: &str) -> (f64, f64) {
        let chunk = svg.split("hwp-bar3d-top").nth(1).expect("top 폴리곤");
        let pts = poly_points(chunk);
        (pts[1].0 - pts[0].0, pts[0].1 - pts[1].1)
    }

    /// 파랑(계열1) front rect (x, y, w, h) 목록 — 범례 swatch(10×10) 제외
    fn blue_fronts(svg: &str) -> Vec<(f64, f64, f64, f64)> {
        let parts: Vec<&str> = svg.split("fill=\"#6183d7\"").collect();
        parts[..parts.len() - 1]
            .iter()
            .filter_map(|chunk| {
                let tag = &chunk[chunk.rfind("<rect ")?..];
                if tag.contains("width=\"10\" height=\"10\"") {
                    return None;
                }
                Some((
                    attr_f64_of(tag, "x=\"")?,
                    attr_f64_of(tag, "y=\"")?,
                    attr_f64_of(tag, "width=\"")?,
                    attr_f64_of(tag, "height=\"")?,
                ))
            })
            .collect()
    }

    #[test]
    fn test_bar3d_shear_direction() {
        // 시어 방향: fit 역산으로 pre-fit 성분비 oy/ox == sin(rotX)/sin(rotY)
        // (기본 카메라 15/20). 비등방 fit(sx≠sy) 때문에 화면 비율은 순수 sin비가
        // 아님 — pw=fw+dxf, ph=fh+dyf 복원으로 역산 (v2 설계 리뷰 반영).
        let chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Clustered);
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let fl = floor_points(&svg);
        let dxf = fl[1].0 - fl[0].0;
        let dyf = fl[0].1 - fl[1].1;
        let fw = fl[3].0 - fl[0].0;
        // 뒷벽 rect height = fh
        let room = room_slice(&svg);
        let wall = &room[room.find("<rect").expect("뒷벽")..];
        let fh = attr_f64_of(wall, "height=\"").expect("fh");
        let ox = dxf * (fw + dxf) / fw;
        let oy = dyf * (fh + dyf) / fh;
        let expected = 15.0_f64.to_radians().sin() / 20.0_f64.to_radians().sin();
        assert!(
            (oy / ox - expected).abs() < 2e-3,
            "pre-fit 시어 성분비 sin15/sin20={expected}, 실제 {}",
            oy / ox
        );
        // 막대 압출은 방 깊이 벡터와 평행
        let (bdx, bdy) = bar_extrusion(&svg);
        assert!(
            (bdy / bdx - dyf / dxf).abs() < 2e-3,
            "막대 압출({},{})이 방 깊이({dxf},{dyf})와 평행해야",
            bdx,
            bdy
        );
    }

    #[test]
    fn test_bar3d_room_depth_ratio() {
        // 방 깊이 / 막대 깊이 = 1 + gapDepth/100 (기본 150 → 2.5) — 센터링과
        // 무관하게 성립(dxf/bdx = D/b).
        let chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Clustered);
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let fl = floor_points(&svg);
        let dxf = fl[1].0 - fl[0].0;
        let (bdx, _) = bar_extrusion(&svg);
        assert!(
            (dxf / bdx - 2.5).abs() < 1e-2,
            "기본 gapDepth 150 → D/b = 2.5, 실제 {}",
            dxf / bdx
        );
        // gapDepth=300 → 4.0
        let mut chart2 = bars3d_chart(OoxmlChartType::Column, BarGrouping::Clustered);
        chart2.gap_depth = Some(300.0);
        let svg2 = render_chart_svg(&chart2, 0.0, 0.0, 400.0, 300.0);
        let fl2 = floor_points(&svg2);
        let dxf2 = fl2[1].0 - fl2[0].0;
        let (bdx2, _) = bar_extrusion(&svg2);
        assert!(
            (dxf2 / bdx2 - 4.0).abs() < 1e-2,
            "gapDepth 300 → 4.0, 실제 {}",
            dxf2 / bdx2
        );
    }

    #[test]
    fn test_bar3d_thickness_from_gap_width() {
        // 두께 규칙 slot/(n_eff+gapWidth/100) — v3 눈대중 상수(누적 0.4)의 유도
        // 원형. 기본 150: 누적 1/2.5=0.4, 묶은 3계열 bar_w = slot/4.5.
        let cat_span_of = |fronts: &[(f64, f64, f64, f64)]| fronts[1].0 - fronts[0].0;

        let stacked3d = bars3d_chart(OoxmlChartType::Column, BarGrouping::Stacked);
        let svg = render_chart_svg(&stacked3d, 0.0, 0.0, 400.0, 300.0);
        let f = blue_fronts(&svg);
        assert_eq!(f.len(), 2, "2 카테고리 파랑 front");
        let ratio = f[0].2 / cat_span_of(&f);
        assert!(
            (ratio - 0.4).abs() < 1e-3,
            "누적 두께/슬롯 0.4, 실제 {ratio}"
        );

        let clustered3d = bars3d_chart(OoxmlChartType::Column, BarGrouping::Clustered);
        let svg_c = render_chart_svg(&clustered3d, 0.0, 0.0, 400.0, 300.0);
        let fc = blue_fronts(&svg_c);
        let ratio_c = fc[0].2 / cat_span_of(&fc);
        assert!(
            (ratio_c - 1.0 / 4.5).abs() < 1e-3,
            "묶은 3계열 bar_w/슬롯 = 1/4.5, 실제 {ratio_c}"
        );

        // gapWidth=300 누적 → 1/4 = 0.25
        let mut wide_gap = bars3d_chart(OoxmlChartType::Column, BarGrouping::Stacked);
        wide_gap.bar_gap_width = Some(300.0);
        let svg_g = render_chart_svg(&wide_gap, 0.0, 0.0, 400.0, 300.0);
        let fg = blue_fronts(&svg_g);
        let ratio_g = fg[0].2 / cat_span_of(&fg);
        assert!(
            (ratio_g - 0.25).abs() < 1e-3,
            "gapWidth 300 누적 → 0.25, 실제 {ratio_g}"
        );

        // 2D 도 같은 규칙 (#6624): 누적 = 1/(1+1.5) = 0.4 — 한/글 실측 누적세로 31.5/82 = 0.38.
        // (종전 0.7 고정은 한/글보다 1.8배 두꺼웠다.)
        let svg2d = render_chart_svg(&bars_chart(BarGrouping::Stacked), 0.0, 0.0, 400.0, 300.0);
        let f2 = blue_fronts(&svg2d);
        let ratio2 = f2[0].2 / cat_span_of(&f2);
        assert!((ratio2 - 0.4).abs() < 1e-3, "2D 누적 0.4, 실제 {ratio2}");
    }

    #[test]
    fn test_bar3d_bars_depth_centered() {
        // 막대 깊이 센터링: 세로 막대 하단 y = 앞면 하단(fyb) − bdy0,
        // bdy0 = (dyf − bdy)/2 (z0 = (D−b)/2).
        let chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Clustered);
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let fl = floor_points(&svg);
        let fyb = fl[0].1;
        let dyf = fl[0].1 - fl[1].1;
        let (_, bdy) = bar_extrusion(&svg);
        let f = blue_fronts(&svg);
        let bottom = f[0].1 + f[0].3;
        let expected_off = (dyf - bdy) / 2.0;
        assert!(
            ((fyb - bottom) - expected_off).abs() < 2e-2,
            "센터링 오프셋 (dyf−bdy)/2 = {expected_off}, 실제 {}",
            fyb - bottom
        );
    }

    #[test]
    fn test_bar3d_faces_within_plot() {
        // fit 스모크: 모든 3D 면 좌표가 차트 bbox(0..400, 0..300) 안.
        for grouping in [BarGrouping::Clustered, BarGrouping::Stacked] {
            for chart_type in [OoxmlChartType::Column, OoxmlChartType::Bar] {
                let chart = bars3d_chart(chart_type, grouping);
                let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
                for class in ["hwp-bar3d-top", "hwp-bar3d-side"] {
                    for chunk in svg.split(class).skip(1) {
                        for (x, y) in poly_points(chunk) {
                            assert!(
                                (-0.5..=400.5).contains(&x) && (-0.5..=300.5).contains(&y),
                                "{chart_type:?}/{grouping:?}: 면 좌표({x},{y}) 이탈"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_bar3d_degenerate_cameras() {
        // 퇴화·경계 카메라 무패닉 + NaN 무방출 + front 존재.
        // 음수/역방향 성분은 shear_proj 클램프(정의역 방어)로 0 처리.
        let cases: &[(f64, f64, f64)] = &[
            (0.0, 0.0, 100.0),    // 시어 없음 → front만
            (90.0, 20.0, 100.0),  // rotX 최대
            (-15.0, 20.0, 100.0), // rotX<0 → 수직 성분 클램프
            (15.0, 200.0, 100.0), // sin(rotY)<0 → 수평 성분 클램프
            (15.0, 20.0, 0.0),    // depthPercent=0 → d_scene=0 NaN 가드
        ];
        for &(rx, ry, dp) in cases {
            let mut chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Clustered);
            chart.view3d = Some(View3D {
                rot_x: rx,
                rot_y: ry,
                depth_percent: dp,
                ..Default::default()
            });
            let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
            assert!(!svg.contains("NaN"), "({rx},{ry},{dp}): NaN 방출");
            assert!(
                svg.contains("fill=\"#6183d7\""),
                "({rx},{ry},{dp}): front 미방출"
            );
        }
    }

    #[test]
    fn test_bar3d_room_only_when_3d() {
        // 3D 방(뒷벽+바닥+커넥터)은 is_3d 막대에만 1회 — 2D는 부재 (시각판정 보정
        // 2026-07-16: 방 표현 추가, 정답지 4종 공통).
        for chart_type in [OoxmlChartType::Column, OoxmlChartType::Bar] {
            for grouping in [BarGrouping::Clustered, BarGrouping::Stacked] {
                let chart = bars3d_chart(chart_type, grouping);
                let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
                assert_eq!(
                    svg.matches("hwp-bar3d-room").count(),
                    1,
                    "{chart_type:?}/{grouping:?}: 방 1회"
                );
                // 방 그룹 안: 바닥 평행사변형(첫 polygon) + 커넥터/뒷벽 격자 라인
                let room = &svg[svg.find("hwp-bar3d-room").unwrap()..];
                let room = &room[..room.find("</g>").expect("방 그룹 닫힘")];
                assert!(room.contains("<polygon"), "바닥 평행사변형");
                assert!(room.matches("<line").count() >= 5, "커넥터+뒷벽 격자");
            }
        }
        let svg2d = render_chart_svg(&bars_chart(BarGrouping::Clustered), 0.0, 0.0, 400.0, 300.0);
        assert!(!svg2d.contains("hwp-bar3d-room"), "2D에 방 없음");
    }

    #[test]
    fn test_bar3d_room_grid_on_back_wall() {
        // 뒷벽 격자선은 (+d,-d) 오프셋 — 세로 차트의 격자 y가 앞면 눈금보다 d만큼
        // 위(작음). 라벨 텍스트/위치는 2D와 동일(#1882 — test_axis_3d_*가 문자열 핀).
        let chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Clustered);
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let room = &svg[svg.find("hwp-bar3d-room").unwrap()..];
        let room = &room[..room.find("</g>").unwrap()];
        // 뒷벽 수평 격자(x1≠x2, y1==y2)의 x1 = px+d — 앞면(px)보다 오른쪽
        let grid_line = room
            .split("<line ")
            .skip(1)
            .find(|l| {
                let y1 = attr_f64_of(l, "y1=\"");
                let y2 = attr_f64_of(l, "y2=\"");
                let x1 = attr_f64_of(l, "x1=\"");
                let x2 = attr_f64_of(l, "x2=\"");
                y1.is_some() && y1 == y2 && x1 != x2
            })
            .expect("뒷벽 수평 격자선");
        let gx1 = attr_f64_of(grid_line, "x1=\"").unwrap();
        // 방 뒷벽 rect의 x와 격자 x1 일치 (= px+d)
        let wall_x = attr_f64_of(&room[room.find("<rect").expect("뒷벽")..], "x=\"").unwrap();
        assert!(
            (gx1 - wall_x).abs() < 1e-6,
            "뒷벽 격자 x1({gx1}) == 뒷벽 x({wall_x})"
        );
    }

    // --- Stage 1R v2: 방 선 처리 한컴 정합 (시각판정 피드백 2026-07-19) ---

    /// room 내 `<line>`들의 (x1,y1,x2,y2) 목록
    fn room_lines(room: &str) -> Vec<(f64, f64, f64, f64)> {
        room.split("<line ")
            .skip(1)
            .map(|l| {
                (
                    attr_f64_of(l, "x1=\"").unwrap(),
                    attr_f64_of(l, "y1=\"").unwrap(),
                    attr_f64_of(l, "x2=\"").unwrap(),
                    attr_f64_of(l, "y2=\"").unwrap(),
                )
            })
            .collect()
    }

    #[test]
    fn test_bar3d_room_hancom_line_style() {
        // 정답지 임베드(2702px) 픽셀 실측: 축선·조그·격자·틱 전부 #808080 균일
        // (실측 gray 126~148)·0.75pt=1px — 2D의 축/격자 명암 구분과 다름.
        // 뒷벽 테두리·바닥 채움 없음(흰 면 + #808080 외곽선만).
        for chart_type in [OoxmlChartType::Column, OoxmlChartType::Bar] {
            let chart = bars3d_chart(chart_type, BarGrouping::Stacked);
            let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
            let room = room_slice(&svg);
            for stale in ["#cccccc", "#e8e8e8", "#f2f2f2"] {
                assert!(
                    !room.contains(stale),
                    "{chart_type:?}: 연회색 어휘 잔존 {stale}"
                );
            }
            for l in room.split("<line ").skip(1) {
                let l = &l[..l.find("/>").expect("line 닫힘")];
                assert!(
                    l.contains("stroke=\"#808080\"")
                        && attr_f64_of(l, "stroke-width=\"") == Some(1.0),
                    "{chart_type:?}: 균일 선 스타일 아님: {l}"
                );
            }
            let wall = &room[room.find("<rect").expect("뒷벽")..];
            let wall = &wall[..wall.find("/>").unwrap()];
            assert!(!wall.contains("stroke"), "{chart_type:?}: 뒷벽 무테두리");
            let floor = &room[room.find("<polygon").expect("바닥")..];
            let floor = &floor[..floor.find("/>").unwrap()];
            assert!(
                floor.contains("fill=\"#ffffff\"") && floor.contains("stroke=\"#808080\""),
                "{chart_type:?}: 바닥 흰 면 + #808080 외곽선"
            );
        }
    }

    #[test]
    fn test_bar3d_axis_ticks_vertical() {
        // 세로형: 값 눈금마다 좌측 틱(fx−5→fx, 길이 실측 44px≈5.3pt) + 카테고리
        // 경계 하단 틱(fyb→fyb+4, 실측 31px≈3.7pt) — 경계+양끝 = cat_count+1개.
        let chart = bars3d_chart(OoxmlChartType::Column, BarGrouping::Stacked);
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let room = room_slice(&svg);
        let fl = floor_points(&svg);
        let (fx, fyb) = fl[0];
        let lines = room_lines(room);
        let left_ticks = lines
            .iter()
            .filter(|(x1, y1, x2, y2)| (y1 - y2).abs() < 1e-6 && (x2 - fx).abs() < 1e-6 && x1 < x2)
            .count();
        for (x1, y1, x2, y2) in &lines {
            if (y1 - y2).abs() < 1e-6 && (x2 - fx).abs() < 1e-6 && x1 < x2 {
                assert!(((x2 - x1) * 72.0 / 96.0 - 5.0).abs() < 0.02, "좌측 틱 5pt");
            }
            if (x1 - x2).abs() < 1e-6 && (y1 - fyb).abs() < 1e-6 && y2 > y1 {
                assert!(((y2 - y1) * 72.0 / 96.0 - 4.0).abs() < 0.02, "하단 틱 4pt");
            }
        }
        let back_grids = lines
            .iter()
            .filter(|(x1, y1, x2, y2)| (y1 - y2).abs() < 1e-6 && (x2 - x1) > 10.0)
            .count();
        assert!(back_grids >= 2, "뒷벽 수평 격자 존재");
        assert_eq!(left_ticks, back_grids, "값 눈금마다 좌측 틱");
        let down_ticks = lines
            .iter()
            .filter(|(x1, y1, x2, y2)| (x1 - x2).abs() < 1e-6 && (y1 - fyb).abs() < 1e-6 && y2 > y1)
            .count();
        assert_eq!(down_ticks, 3, "카테고리 경계 하단 틱 = cat_count(2)+1");
    }

    #[test]
    fn test_bar3d_axis_ticks_horizontal() {
        // 가로형: 값 눈금마다 하단 틱 + 카테고리 경계 좌측 틱(cat_count+1) —
        // 한컴 실측(누적가로: 하단 값틱 8개 등간격 225px, 좌측 경계틱 5개).
        let chart = bars3d_chart(OoxmlChartType::Bar, BarGrouping::Stacked);
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        let room = room_slice(&svg);
        let fl = floor_points(&svg);
        let (fx, fyb) = fl[0];
        let lines = room_lines(room);
        let down_ticks = lines
            .iter()
            .filter(|(x1, y1, x2, y2)| (x1 - x2).abs() < 1e-6 && (y1 - fyb).abs() < 1e-6 && y2 > y1)
            .count();
        // 뒷벽 세로 격자(x1==x2, 앞면 축선(x==fx)보다 오른쪽, 길이 > 틱)
        for (x1, y1, x2, y2) in &lines {
            if (y1 - y2).abs() < 1e-6 && (x2 - fx).abs() < 1e-6 && x1 < x2 {
                assert!(((x2 - x1) * 72.0 / 96.0 - 5.0).abs() < 0.02, "좌측 틱 5pt");
            }
            if (x1 - x2).abs() < 1e-6 && (y1 - fyb).abs() < 1e-6 && y2 > y1 {
                assert!(((y2 - y1) * 72.0 / 96.0 - 4.0).abs() < 0.02, "하단 틱 4pt");
            }
        }
        let back_grids = lines
            .iter()
            .filter(|(x1, y1, x2, y2)| {
                (x1 - x2).abs() < 1e-6 && *x1 > fx + 1e-6 && (y1 - y2).abs() > 10.0
            })
            .count();
        assert!(back_grids >= 2, "뒷벽 세로 격자 존재");
        assert_eq!(down_ticks, back_grids, "값 눈금마다 하단 틱");
        let left_ticks = lines
            .iter()
            .filter(|(x1, y1, x2, y2)| (y1 - y2).abs() < 1e-6 && (x2 - fx).abs() < 1e-6 && x1 < x2)
            .count();
        assert_eq!(left_ticks, 3, "카테고리 경계 좌측 틱 = cat_count(2)+1");
    }

    // --- C2b (#2278) Stage 2: 3D 원형 (rAngAx=0 회전+원근) ---

    fn pie3d_chart(values: Vec<f64>, rot_x: f64, perspective: f64) -> OoxmlChart {
        OoxmlChart {
            chart_type: OoxmlChartType::Pie,
            is_3d: true,
            view3d: Some(View3D {
                rot_x,
                rot_y: 0.0,
                perspective,
                r_ang_ax: false,
                ..View3D::default()
            }),
            series: vec![OoxmlSeries {
                values,
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    /// 첫 top 타원호의 (cx, cy, rx, ry) — "M{cx},{cy} … A{rx},{ry}" 파싱
    fn pie3d_top_geom(svg: &str) -> (f64, f64, f64, f64) {
        let chunk = svg.split("hwp-pie3d-top").nth(1).expect("top 경로");
        let d = &chunk[chunk.find("d=\"M").expect("M") + 4..];
        let (cx, rest) = d.split_once(',').unwrap();
        let (cy, _) = rest.split_once(' ').unwrap();
        let a = &chunk[chunk.find(" A").expect("타원호") + 2..];
        let (rx, rest) = a.split_once(',').unwrap();
        let (ry, _) = rest.split_once(' ').unwrap();
        (
            cx.parse().unwrap(),
            cy.parse().unwrap(),
            rx.parse().unwrap(),
            ry.parse().unwrap(),
        )
    }

    /// 벽 경로의 좌표쌍 목록 — 순서: M점, A반지름, 호끝, L점, A반지름, 호끝
    /// (인덱스 0=시작점, 2=1차 호 끝, 3=벽 하단, 5=복귀 호 끝)
    fn wall_pairs(chunk: &str) -> Vec<(f64, f64)> {
        let d = &chunk[chunk.find("d=\"").unwrap() + 3..];
        let d = &d[..d.find('"').unwrap()];
        d.split_whitespace()
            .filter_map(|t| {
                let t = t.trim_start_matches(['M', 'A', 'L', 'Z']);
                let (x, y) = t.split_once(',')?;
                Some((x.parse().ok()?, y.parse().ok()?))
            })
            .collect()
    }

    #[test]
    fn test_pie3d_ellipse_ratio_follows_rotx() {
        // 타원비 = sin(rotX)·cos(perspective/2°) — 정답지(rotX=30/persp=30) 실측
        // ry/rx=0.480, 유도 0.483 (0.5% 이내). 앞뒤 반타원 대칭(원근 비대칭 부재).
        let svg = render_chart_svg(
            &pie3d_chart(vec![25.0, 25.0, 50.0], 30.0, 30.0),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        let (_, _, rx, ry) = pie3d_top_geom(&svg);
        let expected = 30f64.to_radians().sin() * 15f64.to_radians().cos();
        assert!(
            (ry / rx - expected).abs() < 2e-3,
            "rotX=30/persp=30 → ry/rx≈{expected:.4}, 실제 {}",
            ry / rx
        );
        let svg = render_chart_svg(
            &pie3d_chart(vec![25.0, 25.0, 50.0], 60.0, 30.0),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        let (_, _, rx, ry) = pie3d_top_geom(&svg);
        let expected = 60f64.to_radians().sin() * 15f64.to_radians().cos();
        assert!(
            (ry / rx - expected).abs() < 2e-3,
            "rotX=60 → ry/rx≈{expected:.4}, 실제 {}",
            ry / rx
        );
    }

    #[test]
    fn test_pie3d_wall_height_measured() {
        // 측벽 높이 = rx × 0.207 × hPercent/100 — 정답지 실측 175px/846.5px
        let svg = render_chart_svg(
            &pie3d_chart(vec![25.0, 25.0, 50.0], 30.0, 30.0),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        let (_, _, rx, _) = pie3d_top_geom(&svg);
        let wall = svg.split("hwp-pie3d-wall").nth(1).expect("벽");
        let pts = wall_pairs(wall);
        // 복귀 호 끝(xa, ya+wall) − 시작점(xa, ya)
        let wall_h = pts[5].1 - pts[0].1;
        assert!(
            (wall_h / rx - 0.207).abs() < 5e-3,
            "벽 높이/rx ≈ 0.207, 실제 {}",
            wall_h / rx
        );
    }

    #[test]
    fn test_pie3d_wall_lower_half_only() {
        // 하반부(θ∈(0,π))만 벽: [25,25,50] → 슬라이스1(우상) 벽 없음, 2·3만 —
        // 벽 색 = shade(팔레트, SIDE) (윗면은 원색)
        let svg = render_chart_svg(
            &pie3d_chart(vec![25.0, 25.0, 50.0], 30.0, 30.0),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert_eq!(svg.matches("hwp-pie3d-wall").count(), 2, "벽 2개");
        assert_eq!(svg.matches("hwp-pie3d-top").count(), 3, "top 3개");
        let w1 = svg.split("hwp-pie3d-wall").nth(1).unwrap();
        let w2 = svg.split("hwp-pie3d-wall").nth(2).unwrap();
        assert!(
            w1.contains(&color_hex(shade(palette(1), BAR3D_SIDE_SHADE))),
            "벽1 = 팔레트1 음영"
        );
        assert!(
            w2.contains(&color_hex(shade(palette(2), BAR3D_SIDE_SHADE))),
            "벽2 = 팔레트2 음영"
        );
    }

    #[test]
    fn test_pie3d_wall_clipped_at_boundaries() {
        // 첫 벽 시작 = θ=0 클립(cx+rx, cy), 마지막 벽 호 끝 = θ=π 클립(cx−rx, cy)
        let svg = render_chart_svg(
            &pie3d_chart(vec![25.0, 25.0, 50.0], 30.0, 30.0),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        let (cx, cy, rx, _) = pie3d_top_geom(&svg);
        let w1 = wall_pairs(svg.split("hwp-pie3d-wall").nth(1).unwrap());
        assert!(
            (w1[0].0 - (cx + rx)).abs() < 0.05 && (w1[0].1 - cy).abs() < 0.05,
            "첫 벽 시작 (cx+rx, cy), 실제 {:?}",
            w1[0]
        );
        let w2 = wall_pairs(svg.split("hwp-pie3d-wall").nth(2).unwrap());
        assert!(
            (w2[2].0 - (cx - rx)).abs() < 0.05 && (w2[2].1 - cy).abs() < 0.05,
            "마지막 벽 호 끝 (cx−rx, cy), 실제 {:?}",
            w2[2]
        );
    }

    #[test]
    fn test_pie3d_walls_before_tops() {
        // 페인트 순서: 벽 전체 → top 전체 (은면 제거)
        let svg = render_chart_svg(
            &pie3d_chart(vec![25.0, 25.0, 50.0], 30.0, 30.0),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert!(
            svg.rfind("hwp-pie3d-wall").unwrap() < svg.find("hwp-pie3d-top").unwrap(),
            "벽이 top보다 선행"
        );
    }

    #[test]
    fn test_pie_2d_no_pie3d_vocab() {
        // 2D 원형 가드: is_3d=false → 3D 어휘 부재 (2D 바이트 불변의 방증)
        let mut chart = pie3d_chart(vec![25.0, 25.0, 50.0], 30.0, 30.0);
        chart.is_3d = false;
        chart.view3d = None;
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(!svg.contains("hwp-pie3d"), "2D에 3D 어휘 없음");
    }

    // --- C2b (#2278) Stage 3: ofPie 보조플롯 + 팔레트 #5 ---

    fn ofpie_chart(of: OfPieInfo) -> OoxmlChart {
        OoxmlChart {
            chart_type: OoxmlChartType::Pie,
            of_pie: Some(of),
            series: vec![OoxmlSeries {
                values: vec![10.0, 3.5, 1.5, 1.2],
                ..Default::default()
            }],
            categories: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            ..Default::default()
        }
    }

    #[test]
    fn test_palette_index4_measured() {
        // [4] = ofPie 결합 슬라이스 실측 초록계 #27A172 (원형대원형·원형대가로막대형
        // 정답지 임베드 픽셀 히스토그램 최빈값 — 두 파일 교차 일치)
        assert_eq!(palette(4), 0xFF27A172, "팔레트 [4] 실측 고정");
    }

    #[test]
    fn test_ofpie_pie_secondary_and_serlines() {
        // 주 원 3(= n−k+1 = 4−2+1) + 보조 원 2(= k) + serLines 2
        let svg = render_chart_svg(
            &ofpie_chart(OfPieInfo {
                has_ser_lines: true,
                ..Default::default()
            }),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert_eq!(svg.matches("hwp-ofpie-main").count(), 3, "주 원 슬라이스 3");
        assert_eq!(
            svg.matches("hwp-ofpie-second").count(),
            2,
            "보조 원 슬라이스 2"
        );
        assert_eq!(svg.matches("hwp-ofpie-serline").count(), 2, "serLines 2");
        // has_ser_lines=false → serline 0
        let svg2 = render_chart_svg(&ofpie_chart(OfPieInfo::default()), 0.0, 0.0, 400.0, 300.0);
        assert_eq!(
            svg2.matches("hwp-ofpie-serline").count(),
            0,
            "serLines 부재"
        );
    }

    #[test]
    fn test_ofpie_combined_slice_uses_palette4() {
        // 결합 슬라이스 = palette(n) (n=4 → 실측 초록계) — hex 하드코딩 대신 참조
        let svg = render_chart_svg(&ofpie_chart(OfPieInfo::default()), 0.0, 0.0, 400.0, 300.0);
        let main = svg.split("hwp-ofpie-main").nth(3).expect("결합 슬라이스");
        let main = &main[..main.find("/>").unwrap()];
        assert!(
            main.contains(&color_hex(palette(4))),
            "결합 슬라이스 fill = palette(4)"
        );
    }

    #[test]
    fn test_ofpie_bar_secondary_first_split_cat_on_top() {
        // Bar형 보조: rect 2개, 첫 분할 카테고리(palette(2))가 맨 위
        let svg = render_chart_svg(
            &ofpie_chart(OfPieInfo {
                of_pie_type: OfPieType::Bar,
                ..Default::default()
            }),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        let rects: Vec<&str> = svg.split("hwp-ofpie-second").skip(1).collect();
        assert_eq!(rects.len(), 2, "보조 rect 2");
        let y_of = |chunk: &str| attr_f64_of(&chunk[..chunk.find("/>").unwrap()], "y=\"").unwrap();
        let c_of =
            |chunk: &str, rgb: u32| chunk[..chunk.find("/>").unwrap()].contains(&color_hex(rgb));
        assert!(
            c_of(rects[0], palette(2)) && c_of(rects[1], palette(3)),
            "보조 색 [2],[3]"
        );
        assert!(y_of(rects[0]) < y_of(rects[1]), "첫 분할 카테고리가 맨 위");
    }

    #[test]
    fn test_ofpie_split_pos_respected() {
        // split_pos=3 → 주 원 2(= 4−3+1) + 보조 3
        let svg = render_chart_svg(
            &ofpie_chart(OfPieInfo {
                split_pos: Some(3.0),
                ..Default::default()
            }),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert_eq!(svg.matches("hwp-ofpie-main").count(), 2, "주 원 2");
        assert_eq!(svg.matches("hwp-ofpie-second").count(), 3, "보조 3");
    }

    #[test]
    fn test_ofpie_non_pos_split_type_falls_back_to_default() {
        // PR #2500 후속: val/percent/cust 의 splitPos 는 count 가 아니므로
        // 무시하고 기본 k=2 로 폴백 — 주 원 3(= 4−2+1) + 보조 2.
        for ty in [
            super::super::OfPieSplitType::Val,
            super::super::OfPieSplitType::Percent,
            super::super::OfPieSplitType::Cust,
        ] {
            let svg = render_chart_svg(
                &ofpie_chart(OfPieInfo {
                    split_type: ty,
                    split_pos: Some(3.0),
                    ..Default::default()
                }),
                0.0,
                0.0,
                400.0,
                300.0,
            );
            assert_eq!(svg.matches("hwp-ofpie-main").count(), 3, "{ty:?}: 주 원 3");
            assert_eq!(svg.matches("hwp-ofpie-second").count(), 2, "{ty:?}: 보조 2");
        }
        // splitType=pos 는 종전대로 count 적용
        let svg = render_chart_svg(
            &ofpie_chart(OfPieInfo {
                split_type: super::super::OfPieSplitType::Pos,
                split_pos: Some(3.0),
                ..Default::default()
            }),
            0.0,
            0.0,
            400.0,
            300.0,
        );
        assert_eq!(svg.matches("hwp-ofpie-main").count(), 2, "pos: 주 원 2");
        assert_eq!(svg.matches("hwp-ofpie-second").count(), 3, "pos: 보조 3");
    }

    #[test]
    fn test_ofpie_legend_categories_in_order_no_combined() {
        // 범례: 카테고리 4개 정순(palette 0..3), 결합 슬라이스(palette 4) 부재
        let svg = render_chart_svg(&ofpie_chart(OfPieInfo::default()), 0.0, 0.0, 400.0, 300.0);
        let legend = &svg[svg.find("hwp-chart-legend").expect("범례")..];
        let mut last = 0usize;
        for i in 0..4 {
            let p = legend
                .find(&color_hex(palette(i)))
                .unwrap_or_else(|| panic!("범례 스와치 {i}"));
            assert!(p >= last, "범례 정순 위반 ({i})");
            last = p;
        }
        assert!(
            !legend.contains(&color_hex(palette(4))),
            "범례에 결합 슬라이스 없음"
        );
    }

    #[test]
    fn test_ofpie_two_values_plain_pie_fallback() {
        // n=2 < 3 → 일반 원형 폴백 (ofpie 어휘·serline 부재)
        let mut chart = ofpie_chart(OfPieInfo {
            has_ser_lines: true,
            ..Default::default()
        });
        chart.series[0].values = vec![7.0, 3.0];
        chart.categories = vec!["a".into(), "b".into()];
        let svg = render_chart_svg(&chart, 0.0, 0.0, 400.0, 300.0);
        assert!(!svg.contains("hwp-ofpie"), "n<3은 일반 원형 폴백");
    }

    #[test]
    fn test_pie_exploded_slices_offset() {
        // 쪼개진원형(계열 explosion 25): 각 슬라이스 꼭짓점이 중심에서 중심각
        // 방향으로 r×0.25 이동, 반지름은 1/(1+0.25)로 축소(벌어진 만큼 fit).
        // 정답지: 한컴 쪼개진원형-2022 — 전 슬라이스 균일 벌어짐.
        let mut plain = OoxmlChart {
            chart_type: OoxmlChartType::Pie,
            series: vec![OoxmlSeries {
                values: vec![4.0, 3.0, 2.0],
                ..Default::default()
            }],
            categories: vec!["a".into(), "b".into(), "c".into()],
            ..Default::default()
        };
        let svg_plain = render_chart_svg(&plain, 0.0, 0.0, 400.0, 300.0);
        // 2D 원형 슬라이스 path: "M{cx},{cy} L..." — 전 슬라이스 동일 꼭짓점 = 중심
        let apex = |chunk: &str| -> (f64, f64) {
            let d = &chunk[chunk.find("d=\"M").unwrap() + 4..];
            let (x, rest) = d.split_once(',').unwrap();
            let (y, _) = rest.split_once(' ').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        };
        let arc_r = |chunk: &str| -> f64 {
            let a = &chunk[chunk.find(" A").unwrap() + 2..];
            a.split_once(',').unwrap().0.parse().unwrap()
        };
        // plain 중심/반지름
        let plain_slices: Vec<String> = svg_plain
            .split("<path ")
            .skip(1)
            .filter(|c| c.starts_with("d=\"M"))
            .map(|c| c[..c.find("/>").unwrap()].to_string())
            .collect();
        assert_eq!(plain_slices.len(), 3, "2D 원형 3슬라이스");
        let (cx, cy) = apex(&plain_slices[0]);
        let r_plain = arc_r(&plain_slices[0]);

        plain.series[0].explosion = Some(25.0);
        let svg_ex = render_chart_svg(&plain, 0.0, 0.0, 400.0, 300.0);
        let ex_slices: Vec<String> = svg_ex
            .split("<path ")
            .skip(1)
            .filter(|c| c.starts_with("d=\"M"))
            .map(|c| c[..c.find("/>").unwrap()].to_string())
            .collect();
        assert_eq!(ex_slices.len(), 3);
        let r_ex = arc_r(&ex_slices[0]);
        assert!(
            (r_ex - r_plain / 1.25).abs() < 0.05,
            "반지름 fit 축소: {r_ex} vs {}",
            r_plain / 1.25
        );
        let off = r_ex * 0.25;
        for (i, s) in ex_slices.iter().enumerate() {
            let (ax, ay) = apex(s);
            let d = ((ax - cx).powi(2) + (ay - cy).powi(2)).sqrt();
            assert!(
                (d - off).abs() < 0.05,
                "슬라이스 {i} 꼭짓점 오프셋 {d} ≠ {off}"
            );
        }
        // 서로 다른 방향으로 벌어짐 (꼭짓점 전부 상이)
        let a0 = apex(&ex_slices[0]);
        let a1 = apex(&ex_slices[1]);
        let a2 = apex(&ex_slices[2]);
        assert!(a0 != a1 && a1 != a2 && a0 != a2, "슬라이스별 방향 분리");
    }

    #[test]
    fn test_pie_slices_butt_joined_no_white_border() {
        // 시각판정 확정(2026-07-19): 한컴 원형 계열은 슬라이스 밀착 — 2D/3D/ofPie
        // 정답지 원주 전수 스캔 흰 run 0건 → 흰 테두리 미방출 (마커/라인 할로 무관)
        let pie2d = OoxmlChart {
            chart_type: OoxmlChartType::Pie,
            series: vec![OoxmlSeries {
                values: vec![4.0, 3.0, 2.0],
                ..Default::default()
            }],
            categories: vec!["a".into(), "b".into(), "c".into()],
            ..Default::default()
        };
        let charts = [
            pie2d,
            pie3d_chart(vec![25.0, 25.0, 50.0], 30.0, 30.0),
            ofpie_chart(OfPieInfo {
                has_ser_lines: true,
                ..Default::default()
            }),
            ofpie_chart(OfPieInfo {
                of_pie_type: OfPieType::Bar,
                ..Default::default()
            }),
        ];
        for (i, chart) in charts.iter().enumerate() {
            let svg = render_chart_svg(chart, 0.0, 0.0, 400.0, 300.0);
            assert!(
                !svg.contains("stroke=\"#ffffff\""),
                "원형 계열 {i}: 슬라이스 흰 테두리 잔존"
            );
        }
    }

    #[test]
    fn test_pie3d_degenerate_cameras() {
        // 정의역 방어: rotX=0(타원 퇴화)·90(정원)·perspective=240(cos 음수 위험)
        for (rx_deg, persp) in [(0.0, 30.0), (90.0, 30.0), (30.0, 240.0), (-15.0, 0.0)] {
            let svg = render_chart_svg(
                &pie3d_chart(vec![25.0, 25.0, 50.0], rx_deg, persp),
                0.0,
                0.0,
                400.0,
                300.0,
            );
            assert!(
                !svg.contains("NaN"),
                "rotX={rx_deg}/persp={persp}: NaN 없음"
            );
            let (_, _, rx, ry) = pie3d_top_geom(&svg);
            assert!(
                ry > 0.0 && ry <= rx + 1e-6,
                "타원비 (0,1] 유지: {}",
                ry / rx
            );
        }
    }
}
