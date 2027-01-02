//! 확인된 원본 프로그램의 수직 줄 프레임. 표시 대체 face의 잉크 상자와 구분한다.

use super::{find_metric_decision, MetricMatchKind};

struct VerticalMetric {
    name: &'static str,
    bold: bool,
    italic: bool,
    units_per_em: u16,
    ascent: u16,
    win_descent: u16,
    /// 쪽 번호 글자 칸의 기준선 아래 여유(`win_descent_em`)까지 독립 Print 로 확인했다.
    page_number_frame: bool,
    /// 글꼴에 어울리는 줄 높이의 세로 상자(`font_line_box_em`)까지 저장 줄로 확인했다.
    line_box: bool,
    /// 저장 위쪽 정렬점을 글자 기준선으로 바꾸는 원본 어센트를 Print에서 확인했다.
    top_aligned_text: bool,
    /// 저장 아래쪽 정렬점(글자 높이)을 글자 기준선으로 바꾸는 원본 디센트를 Print에서 확인했다.
    bottom_aligned_text: bool,
}

// HANDotum.ttf (HCR Dotum Regular), UPEM1000, OS/2 Win1070/230,
// hhea1070/-230. 파일 SHA-256:
// 1d0437906d52e96af36943008f144ad74d6e994493df3a4210a9761e077ea898.
// 독립 Print의 PII/7336/biz_plan 및 쪽 여백 대조와 출처는 stage8 C437에서 다룬다.
// HCR Batang Regular/Bold: 한/글 2020(11.0.0.1623) `Hancom PDF` Print 가 내장한
// `HCRBatang`·`HCRBatang-Bold` 부분 글꼴의 hhea 1070/-230, UPEM 1000(#9379, KAF 회의자료
// Print SHA-256 fa1b9e36…6c4c). 같은 한/글이 다시 저장한 글꼴에 어울리는 줄 높이 문단의
// 저장 줄(13pt: 줄 높이 1691·기준선 1391)과 일치한다.
// HumanMyeongJo(휴먼명조) Regular(HMKMM.TTF, SHA-256 d033df71fa41de48905407f7d39aca74ebd9ae87298c5420513acaa187fbefc6):
// UPEM 512, OS/2 Win 440/100, hhea 440/-100. 한/글 2024(13.0.0.4225) `Hancom PDF` Print 의
// 심결제도 연구보고서(#8688) 꼬리말 자동 쪽 번호는 바탕글(10pt 휴먼명조)이며 132쪽 모두 글자 아래끝이
// 아래쪽 여백 선에서 Win 하강 100/512em 위에 놓인다. 줄 높이 세로 상자는 확인하지 않았다.
// HY나무L(HYNAML.TTF, SHA-256 426444500b76ef980f0a933bde22769b50c6b6371f4118995b704c6430a9428a):
// UPEM 1024, OS/2 Win 879/145, hhea 879/-145. 한/글 2020(11.0.0.9172) `Hancom PDF` Print 의
// 문서 #862 꼬리말 자동 쪽 번호(11pt)는 128쪽 모두 글자 아래끝이 아래쪽 여백 선에서
// Win 하강 145/1024em 위에 놓인다. 다른 세로 상자는 확인하지 않았다.
// HY중고딕(H2GTRM.TTF, SHA-256 0b18f81f9d463f6c498853af3bdad577e9c881a5b59dc7ef4c43287588d696d5):
// UPEM 1024, OS/2 Win 879/145, hhea 879/-145. 한/글 2020(11.0.0.9172) `Hancom PDF` Print 의
// 문서 #644 꼬리말 자동 쪽 번호(12pt 굵게)는 글자 아래끝이 아래쪽 여백 선에서 Win 하강
// 145/1024em 위에 놓인다. 다른 세로 상자는 확인하지 않았다.
// 문단 세로 정렬 아래쪽(HWP 5.0 표 44)의 저장 정렬점은 글자 높이다. 한/글 2020(11.0.0.9172)
// `Hancom PDF` Print 는 그 점에서 글꼴 hhea 디센트만큼 올린 자리에 글자 기준선을 둔다.
// docs#1256 표지 표(80px·34.67px)를 함초롬바탕·함초롬돋움으로 바꾼 변형에서 0.2296·0.2305em,
// KoPub바탕체 Bold·KoPub돋움체 Bold 원본에서 0.2500·0.2490em 을 쟀다(위쪽 정렬은 1.069·0.849em).
// 확인되지 않은 프로그램·정체에 수직 프레임을 추측해 적용하지 않는다.
const VERTICAL_METRICS: &[VerticalMetric] = &[
    // 치유농업 시행계획 34쪽 Hancom PDF Print의 MalgunGothicBold와 원본
    // malgunbd.ttf의 hhea가 일치한다. 저장 TOP 정렬점 0에서 실제 글자
    // 기준선까지의 어센트도 해당 글꼴과 일치한다.
    // malgun.ttf 는 굵은 프로그램과 같은 hhea 2229/-495 이다. docs#826 13쪽 표의
    // 아래쪽 정렬 11pt 줄은 저장 정렬점(글자 높이)에서 0.2417em 위에 기준선을 둔다.
    // docs#797 46쪽(쪽 번호) 본문의 위쪽 정렬 11pt·8.5pt 줄은 저장 정렬점 0에서 1.09em 아래에 둔다.
    VerticalMetric {
        name: "Malgun Gothic",
        bold: false,
        italic: false,
        units_per_em: 2048,
        ascent: 2229,
        win_descent: 495,
        page_number_frame: false,
        line_box: false,
        top_aligned_text: true,
        bottom_aligned_text: true,
    },
    VerticalMetric {
        name: "Malgun Gothic",
        bold: true,
        italic: false,
        units_per_em: 2048,
        ascent: 2229,
        win_descent: 495,
        page_number_frame: false,
        line_box: false,
        top_aligned_text: true,
        bottom_aligned_text: false,
    },
    VerticalMetric {
        name: "HCR Dotum",
        bold: false,
        italic: false,
        units_per_em: 1000,
        ascent: 1070,
        win_descent: 230,
        page_number_frame: true,
        line_box: true,
        top_aligned_text: true,
        bottom_aligned_text: true,
    },
    VerticalMetric {
        name: "HCR Batang",
        bold: false,
        italic: false,
        units_per_em: 1000,
        ascent: 1070,
        win_descent: 230,
        page_number_frame: false,
        line_box: true,
        top_aligned_text: true,
        bottom_aligned_text: true,
    },
    // docs#826 14쪽 표 제목 줄(굵은 11pt, 위쪽 정렬, 저장 정렬점 0)의 한/글 2020 Print 기준선은
    // 줄 위에서 1.07em 이다.
    VerticalMetric {
        name: "HCR Batang",
        bold: true,
        italic: false,
        units_per_em: 1000,
        ascent: 1070,
        win_descent: 230,
        page_number_frame: false,
        line_box: true,
        top_aligned_text: true,
        bottom_aligned_text: false,
    },
    VerticalMetric {
        name: "HumanMyeongJo",
        bold: false,
        italic: false,
        units_per_em: 512,
        ascent: 440,
        win_descent: 100,
        page_number_frame: true,
        line_box: false,
        top_aligned_text: false,
        bottom_aligned_text: false,
    },
    // batang.ttc 의 Batang 과 HBATANG.TTF 는 같은 hhea 879/-145, UPEM 1024 이다. docs#565
    // 51쪽 제목 줄(18pt, 위쪽 정렬, 저장 정렬점 0)의 한/글 2020 Print 는 두 글꼴로 찍은
    // 글자를 모두 줄 위에서 0.86em 아래 기준선에 둔다.
    VerticalMetric {
        name: "Batang",
        bold: false,
        italic: false,
        units_per_em: 1024,
        ascent: 879,
        win_descent: 145,
        page_number_frame: false,
        line_box: false,
        top_aligned_text: true,
        bottom_aligned_text: false,
    },
    VerticalMetric {
        name: "Batang",
        bold: true,
        italic: false,
        units_per_em: 1024,
        ascent: 879,
        win_descent: 145,
        page_number_frame: false,
        line_box: false,
        top_aligned_text: true,
        bottom_aligned_text: false,
    },
    VerticalMetric {
        name: "Haansoft Batang",
        bold: false,
        italic: false,
        units_per_em: 1024,
        ascent: 879,
        win_descent: 145,
        page_number_frame: false,
        line_box: false,
        top_aligned_text: true,
        bottom_aligned_text: false,
    },
    VerticalMetric {
        name: "HYnamL",
        bold: false,
        italic: false,
        units_per_em: 1024,
        ascent: 879,
        win_descent: 145,
        page_number_frame: true,
        line_box: false,
        top_aligned_text: false,
        bottom_aligned_text: false,
    },
    VerticalMetric {
        name: "HYGothic-Medium",
        bold: false,
        italic: false,
        units_per_em: 1024,
        ascent: 879,
        win_descent: 145,
        page_number_frame: true,
        line_box: false,
        top_aligned_text: false,
        bottom_aligned_text: false,
    },
    VerticalMetric {
        name: "HYGothic-Medium",
        bold: true,
        italic: false,
        units_per_em: 1024,
        ascent: 879,
        win_descent: 145,
        page_number_frame: true,
        line_box: false,
        top_aligned_text: false,
        bottom_aligned_text: false,
    },
];

fn exact_vertical_metric(name: &str, bold: bool, italic: bool) -> Option<&'static VerticalMetric> {
    // 문서가 PostScript 이름(name 6)을 선언해도 같은 글꼴 프로그램이다.
    let name = match name {
        "HCRBatang" => "HCR Batang",
        "HCRDotum" => "HCR Dotum",
        _ => name,
    };
    let decision = find_metric_decision(name, bold, italic)?;
    // 바탕과 HY중고딕은 굵은 프로그램이 따로 없어 보통 프로그램의 수직 상자를 그대로 쓴다.
    let synthetic_bold =
        bold && !italic && matches!(decision.metric.name, "Batang" | "HYGothic-Medium");
    if decision.match_kind != MetricMatchKind::Exact && !synthetic_bold {
        return None;
    }
    VERTICAL_METRICS.iter().find(|entry| {
        entry.name == decision.metric.name && entry.bold == bold && entry.italic == italic
    })
}

/// 글꼴에 어울리는 줄 높이(HWP 5.0 문단 모양 속성 1 bit 22)가 쓰는 글꼴의 세로 상자.
/// (위, 아래) 를 em 비율로 돌려준다. 확인된 글꼴만 답한다.
pub(crate) fn font_line_box_em(name: &str, bold: bool, italic: bool) -> Option<(f64, f64)> {
    let metric = exact_vertical_metric(name, bold, italic).filter(|m| m.line_box)?;
    let em = f64::from(metric.units_per_em);
    Some((
        f64::from(metric.ascent) / em,
        f64::from(metric.win_descent) / em,
    ))
}

pub(crate) fn win_descent_em(name: &str, bold: bool, italic: bool) -> Option<f64> {
    // 문서에 적힌 한글 이름이다. 본문 폭 표에는 별칭으로 넣지 않는다. 문서 #862 41쪽의 인쇄본은
    // 이 글꼴 글의 따옴표를 `HYnamL` 표의 폭으로 놓지 않는다.
    // KoPub 원 프로그램 여섯의 usWinDescent 는 250/1000 이다. 문서 #685 4쪽의 KoPub돋움체 Medium 9pt
    // 쪽번호는 한컴 2020 Print 에서 기준선이 103.52px 이다.
    if !italic && is_kopub_original(name) {
        return Some(0.25);
    }
    let name = if name == "HY나무L" { "HYnamL" } else { name };
    let metric = exact_vertical_metric(name, bold, italic).filter(|m| m.page_number_frame)?;
    Some(f64::from(metric.win_descent) / f64::from(metric.units_per_em))
}

/// 저장 위쪽 정렬점에서 원본 글자 기준선까지의 거리(em).
pub(crate) fn top_aligned_ascent_em(name: &str, bold: bool, italic: bool) -> Option<f64> {
    if !italic && is_kopub_original(name) {
        return Some(0.85);
    }
    let metric = exact_vertical_metric(name, bold, italic).filter(|m| m.top_aligned_text)?;
    Some(f64::from(metric.ascent) / f64::from(metric.units_per_em))
}

/// KoPub 은 메트릭 DB 가 아니라 전용 전진폭 표로 해석하므로 이름으로 따로 판정한다.
/// KoPub바탕체·KoPub돋움체의 Light·Medium·Bold 원 프로그램은 모두 UPEM 1000, hhea
/// 850/-250 이다. 개정판 KoPubWorld 는 Print 로 확인하지 않아 제외한다.
fn is_kopub_original(name: &str) -> bool {
    ["KoPub바탕체", "KoPub돋움체", "KoPubBatang", "KoPubDotum"]
        .iter()
        .any(|family| name.starts_with(family))
}

/// 저장 아래쪽 정렬점에서 원본 글자 기준선까지 올라가는 거리(em).
pub(crate) fn bottom_aligned_descent_em(name: &str, bold: bool, italic: bool) -> Option<f64> {
    if !italic && is_kopub_original(name) {
        return Some(0.25);
    }
    let metric = exact_vertical_metric(name, bold, italic).filter(|m| m.bottom_aligned_text)?;
    Some(f64::from(metric.win_descent) / f64::from(metric.units_per_em))
}
