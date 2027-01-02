//! 표시 Unicode와 구별한 암묵적 기호 프로그램의 전진·잉크 소유.
//!
//! 독립 한컴 Print `pdf/basic/sungeo-hwp-2020.pdf` 5쪽의 Wingdings-Regular
//! (xref 36, glyph 3): UPEM 2048, advance 937, 윤곽 (173,444)..(765,1036).
//! U+F09F의 원은 U+2022를 대체 face로 그린 원과 서로 다른 글리프다.
//! 지정 공식 파일 형식 PDF 70쪽의 Wingdings-Regular glyph 3은 같은 전진·상자의
//! 네모다. U+F0A7을 표시용 U+25AA 글꼴의 폭·잉크로 바꾸지 않는다.
//!
//! U+F0A1(Wingdings 0xA1)은 굵은 고리다. 독립 한컴 2022 Print
//! `pdf/issue614/issue614-bullet-end-char-shape-2022.pdf` 2쪽 F3(xref 22, glyph 3)과
//! 한컴 2020 Print `pdf/issue8680/wingdings_pua_symbols-hwpx-2020.pdf` 1쪽 F2(xref 14,
//! glyph 7)의 윤곽 좌표가 같다: UPEM 2048, advance 1825, 바깥 (173,0)..(1653,1480),
//! 안쪽 (321,148)..(1505,1332). 표시용 U+25CB(○)는 전각에 가까운 가는 원이라 지름이
//! 더 크고 선이 가늘다. 웹한글기안기 Haan Wings 출력(#8680 이력)과 구별한다.
//! 같은 2020 Print 계열 `pdf/1480000-201900042-chemical-labeling-standards-2020.pdf`
//! 16쪽 Wingdings(xref 44)도 0xA1을 같은 윤곽(glyph 3)으로, U+F06F(0x6F, glyph 4)를
//! 굵은 네모 틀로 싣는다: advance 1825, 바깥 (173,0)..(1653,1480), 안쪽
//! (370,197)..(1456,1283). 표시용 U+25A1(□)의 가는 틀로 바꾸지 않는다.
//!
//! U+F06C(Wingdings 0x6C)는 꽉 찬 원이다. 1191000 「과학기술정책 역량 강화방안」 한컴 2020
//! Print 340쪽의 `INPILL+Wingdings-Regular` glyph 3: UPEM 2048, advance 1529, 윤곽
//! (173,148)..(1358,1332). 같은 PDF의 glyph 4(U+F09F)가 위의 937 / (173,444)..(765,1036)과
//! 같아 같은 프로그램이다. 표시용 U+25CF(●)를 문단 글꼴의 대체 글리프로 그리면 지름이 더
//! 크다(#10370).
//!
//! #7153 한컴 2020 Print의 U+F09E(민원 서식 1쪽 CID 3)는 원이고 U+F0A0
//! (unicode-F06C 1쪽 CID 6, synam-001 CID 3)는 네모다. UPEM 2048, hmtx 641,
//! 윤곽 (173,592)..(469,888)은 같지만 점의 개수는 각각 12개와 4개다.
//! 기호의 전진과 윤곽은 원 문자로 함께 선택한다. 표시용 가운뎃점에는 적용하지 않는다.
//!
//! U+F077은 `mydocs/pr/assets/pr8319_evidence_alignment_20261027/official-pdf/hancom-print/ssec2609-2020.pdf`
//! 10·26쪽의 Wingdings-Regular CID 4와 통계청 2024년 주요업무 추진계획 한컴 2022 Print
//! 8쪽의 CID 3에서 같은 마름모다. 두 프로그램 모두 UPEM 2048, advance 1183,
//! 꼭짓점 (173,740), (592,1159), (1010,740), (592,321)을 기록한다.
//!
//! U+F071(Wingdings 0x71)은 오른쪽·아래에 그림자가 붙은 네모 틀(❑)이다. 문서 #727 한컴 2020
//! Print `pdf/docs727/upgrade-agency-interim-report-2020.pdf`의 Wingdings-Regular glyph 3: UPEM
//! 2048, advance 1825, 바깥 (173,1480) (1456,1480) (1653,1283) (1653,0) (370,0) (173,197),
//! 안쪽 (272,296)..(1357,1382). 표시용 U+25A1(□)의 전각 가는 틀로 바꾸지 않는다.
//! U+F072(Wingdings 0x72, ❒)는 그림자가 오른쪽·위에 붙는다. 문서 #788 한컴 2020 Print 4쪽
//! Wingdings-Regular glyph 4: advance 1825, 바깥 (173,0) (173,1283) (370,1480) (1653,1480)
//! (1653,197) (1456,0), 안쪽 (272,98)..(1357,1184)로 U+F071 을 위아래로 뒤집은 윤곽이다.

use super::TextStyle;

#[derive(Clone, Copy)]
pub(crate) enum InkShape {
    Ellipse,
    Rectangle,
    Diamond,
    CircledRightArrow,
    /// 바깥 타원에서 같은 중심의 안쪽 타원(반지름 × `inner`)을 뺀 고리.
    Ring {
        inner: f64,
    },
    /// 바깥 사각형에서 같은 중심의 안쪽 사각형(반폭 × `inner`)을 뺀 틀.
    Frame {
        inner: f64,
        /// 굵게 획까지 반영한 윤곽에는 합성 볼드를 다시 덧그리지 않는다.
        emboldened: bool,
    },
    /// 왼쪽 네모 틀의 오른쪽과 아래(`shadow_above` 이면 위)에 그림자가 붙은 윤곽
    /// ([`shadowed_frame_vertices`]).
    ShadowedFrame {
        shadow_above: bool,
    },
}

/// 그림자 붙은 네모의 바깥 육각형과 안쪽 네모. U+F071 글리프의 좌표를 상자 반폭 740단위로
/// 나타낸다. 그림자가 위에 붙은 U+F072 는 같은 좌표를 위아래로 뒤집은 것이다.
pub(crate) fn shadowed_frame_vertices(
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    shadow_above: bool,
) -> ([(f64, f64); 6], [(f64, f64); 4]) {
    let ry = if shadow_above { -ry } else { ry };
    let at = |(x, y): (f64, f64)| (cx + rx * (x - 913.0) / 740.0, cy - ry * (y - 740.0) / 740.0);
    (
        [
            (173.0, 1480.0),
            (1456.0, 1480.0),
            (1653.0, 1283.0),
            (1653.0, 0.0),
            (370.0, 0.0),
            (173.0, 197.0),
        ]
        .map(at),
        [
            (272.0, 296.0),
            (1357.0, 296.0),
            (1357.0, 1382.0),
            (272.0, 1382.0),
        ]
        .map(at),
    )
}

pub(crate) fn diamond_vertices(cx: f64, cy: f64, rx: f64, ry: f64) -> [(f64, f64); 4] {
    // 원 글리프의 오른쪽 꼭짓점은 중심에서 418단위, 다른 쪽은 419단위다.
    [
        (cx - rx, cy),
        (cx, cy - ry),
        (cx + rx * (418.0 / 419.0), cy),
        (cx, cy + ry),
    ]
}

/// Wingdings 0xDC. 양봉 농가 복구 자료 4쪽과 교육혁신선도지역 8쪽의
/// 한컴 2020 Print에서 같은 전진과 윤곽을 확인했다. 왼쪽을 연 원호를
/// −angle에서 +angle까지 그린 뒤 아래쪽부터 화살표를 따라 닫는다.
/// 내부는 투명해야 하므로 배경색으로 덧칠하지 않는다.
pub(crate) fn circled_right_arrow(cx: f64, cy: f64, rx: f64, ry: f64) -> (f64, [(f64, f64); 5]) {
    let angle = std::f64::consts::PI - (1.0_f64 / 3.0).asin();
    let neck = cx + rx * (4.0 / 15.0);
    let tip = cx + rx * (14.0 / 15.0);
    let half = ry / 3.0;
    (
        angle,
        [
            (neck, cy + half),
            (neck, cy + 2.0 * half),
            (tip, cy),
            (neck, cy - 2.0 * half),
            (neck, cy - half),
        ],
    )
}

/// 한컴 Print에서 확인한 기호만 원본 글리프 단위로 정의한다.
/// 장평을 적용하기 전의 hmtx와 글리프 상자이며 문단 머리의 예약 폭과는 별개다.
struct Symbol {
    advance: f64,
    shape: InkShape,
    center_x: f64,
    rx: f64,
    ry: f64,
}

fn symbol(source: char) -> Option<Symbol> {
    use InkShape::*;
    let (advance, shape, center_x, rx, ry) = match source {
        '\u{f09e}' => (641., Ellipse, 321., 148., 148.),
        '\u{f0a0}' => (641., Rectangle, 321., 148., 148.),
        '\u{f09f}' => (937., Ellipse, 469., 296., 296.),
        '\u{f0a7}' => (937., Rectangle, 469., 296., 296.),
        '\u{f06c}' => (1529., Ellipse, 765.5, 592.5, 592.),
        '\u{f077}' => (1183., Diamond, 592., 419., 419.),
        '\u{f0dc}' => (1825., CircledRightArrow, 913., 740., 740.),
        '\u{f0a1}' => (1825., Ring { inner: 592. / 740. }, 913., 740., 740.),
        '\u{f071}' => (
            1825.,
            ShadowedFrame {
                shadow_above: false,
            },
            913.,
            740.,
            740.,
        ),
        '\u{f072}' => (
            1825.,
            ShadowedFrame { shadow_above: true },
            913.,
            740.,
            740.,
        ),
        '\u{f06f}' => (
            1825.,
            Frame {
                inner: 543. / 740.,
                emboldened: false,
            },
            913.,
            740.,
            740.,
        ),
        _ => return None,
    };
    Some(Symbol {
        advance,
        shape,
        center_x,
        rx,
        ry,
    })
}

pub(crate) fn advance_em(source: char) -> Option<f64> {
    symbol(source).map(|s| s.advance / 2048.)
}

fn has_original_hft_bullet(style: &TextStyle) -> bool {
    style.source_font_is_hft
        && !style.italic
        && style
            .original_glyph_metric_family
            .as_deref()
            .is_some_and(|face| face == "한양신명조")
}

/// 일대일 표시 투영만 원 주소를 연결한다. 옛한글 확장 등은 추측하지 않는다.
pub(crate) fn sources(source: &str, display: &str, style: &TextStyle) -> Option<Vec<char>> {
    if !source.chars().any(|ch| {
        advance_em(ch).is_some()
            || super::layout::is_ideographic_variation_selector(ch)
            || ('\u{100000}'..='\u{10FFFD}').contains(&ch)
            || (ch == '•' && has_original_hft_bullet(style))
    }) || source.chars().count() != display.chars().count()
    {
        return None;
    }
    Some(source.chars().collect())
}

/// 도형과 기준선 원점에 더할 중심·반폭·반높이. 문서·backend·설치 글꼴과 무관하다.
pub(crate) fn ink(
    sources: Option<&[char]>,
    index: usize,
    style: &TextStyle,
) -> Option<(InkShape, f64, f64, f64, f64)> {
    let sources = sources?;
    let source = *sources.get(index)?;
    let ratio = if style.ratio > 0.0 { style.ratio } else { 1.0 };
    if super::layout::is_hancom_print_glyph_zero(sources, index) {
        // 한컴 2020 Print 156793376 3쪽 F7(Haansoft Batang) glyph 0, UPEM 1024.
        // 바깥 (154,9)..(870,725), 안쪽 (204,59)..(820,675). U+25A1의 폭과
        // 잉크를 빌리지 않고 선택자의 원래 위치에서 .notdef 윤곽만 그린다.
        let size = style.script_font_size(style.effective_font_size());
        let emboldened = style.bold && style.text_paint.is_none() && style.outline_type == 0;
        // 2 Tr 2.34 w / 117 Tf. 획은 바깥과 안쪽 양쪽 경계에 반씩 걸친다.
        let stroke_radius = if emboldened {
            super::HANCOM_FAUX_BOLD_STROKE_EM / 2.0
        } else {
            0.0
        };
        let outer = 358.0 / 1024.0 + stroke_radius;
        let inner = 308.0 / 1024.0 - stroke_radius;
        return Some((
            InkShape::Frame {
                inner: inner / outer,
                emboldened,
            },
            size * ratio * (512.0 / 1024.0),
            -size * (367.0 / 1024.0),
            size * ratio * outer,
            size * outer,
        ));
    }
    if source == '•' && has_original_hft_bullet(style) {
        if style.legacy_batang_bullet() || style.explicit_batang_symbol_supplier() {
            // #10522 108쪽 독립 한컴 2020 Print의 Haansoft Batang CID 634.
            // 1024 UPEM, advance 474, bbox (41,178)..(424,558).
            let size = style.script_font_size(style.effective_font_size());
            let stroke = if style.bold {
                super::HANCOM_FAUX_BOLD_STROKE_EM / 2.0
            } else {
                0.0
            };
            return Some((
                InkShape::Ellipse,
                size * ratio * (232.5 / 1024.0),
                -size * (368.0 / 1024.0),
                size * ratio * (191.5 / 1024.0 + stroke),
                size * (190.0 / 1024.0 + stroke),
            ));
        }
        // 한컴 2020 Print의 화학제품 표시 기준 91쪽 Type3 T11/T18은
        // 같은 1em 원형 잉크를 쓰며, 굵게만 0.02em 외곽선을 더한다.
        // 원점·장평은 문서에서 가져오고 전진폭은 기존 조판 결정에 맡긴다.
        let size = style.script_font_size(style.effective_font_size());
        let bold_radius = if style.bold { 10.0 } else { 0.0 };
        return Some((
            InkShape::Ellipse,
            size * ratio * (501.375 / 1000.0),
            -size * (348.0 / 1000.0),
            size * ratio * ((185.625 + bold_radius) / 1000.0),
            size * ((186.0 + bold_radius) / 1000.0),
        ));
    }
    symbol_ink(source, style)
}

fn symbol_ink(source: char, style: &TextStyle) -> Option<(InkShape, f64, f64, f64, f64)> {
    let s = symbol(source)?;
    let sy = style.script_font_size(style.font_size) / 2048.;
    let sx = sy * if style.ratio > 0. { style.ratio } else { 1. };
    Some((s.shape, sx * s.center_x, -sy * 740., sx * s.rx, sy * s.ry))
}
