//! HFT 「신명 신명조」·「신명 신신명조」·「신명 세명조」의 영문·숫자·문장부호 전진폭.
//!
//! 글자마다 `가?가` 한 줄을 적고 일곱 언어 슬롯에 같은 HFT(유형 2)를 둔 시험 문서를 한컴 2020
//! Print(11.0.0.9172)로 인쇄해 Type3 `/Widths` 와 ToUnicode 를 읽은 값이다. 입력과 인쇄본은
//! `samples/issue11175/hft-*-probe.hwpx`, `pdf/issue11175/hft-*-probe-2020.pdf` 이다.
//! 신명 신명조의 굵게 탐침도 `/Widths` 가 같고, 굵기 전진 0.05em 은 다른 HFT 표와 같이 문자 측정
//! walk 가 더한다. 표시 대체(HY신명조)는 `-` 가 0.833em 이지만 이 프로그램들은 0.5em 이다.
//! 낱말 공백은 「글꼴에 어울리는 빈칸」을 켠 글자모양에서만 0.4em 이고(같은 탐침에 그 속성만 켠
//! 한컴 2020·2024 Print 의 글자 원점 간격), 끈 글자모양에서는 다른 글꼴과 같이 반각이다.
//! 신명 중명조·태명조·세고딕은 같은 탐침의 CJK 기호 아홉 글자를 `§ÄÖÜßäéöü` 로 바꾸어 잰 값이고,
//! 입력과 인쇄본은 `samples/issue11298/`, `pdf/issue11298/` 의 `hft-sinmyeong-*-probe` 이다.
//! 인쇄본이 한컴바탕으로 그린 화살표·CJK 기호는 넣지 않는다.

use super::super::{FontMetric, LatinRange};

static SINMYEONGJO: [u16; 95] = [
    400, 500, 400, 640, 640, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 640, 640,
    640, 640, 640, 640, 640, 640, 640, 640, 500, 500, 500, 1000, 500, 640, 1000, 778, 780, 783,
    836, 781, 751, 836, 894, 434, 611, 818, 729, 1008, 876, 840, 731, 842, 788, 691, 726, 874, 779,
    1034, 764, 763, 670, 500, 500, 500, 500, 500, 400, 618, 619, 508, 639, 561, 374, 581, 672, 354,
    337, 659, 356, 947, 673, 563, 640, 612, 483, 528, 456, 673, 603, 835, 600, 600, 548, 500, 500,
    500, 1000,
];
static SINSINMYEONGJO: [u16; 95] = [
    400, 500, 400, 600, 600, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 600, 600,
    600, 600, 600, 600, 600, 600, 600, 600, 500, 500, 500, 1000, 500, 600, 1000, 803, 848, 778,
    827, 775, 744, 828, 885, 441, 610, 808, 727, 994, 865, 834, 725, 835, 779, 689, 721, 863, 771,
    1015, 755, 759, 670, 500, 500, 500, 500, 500, 400, 620, 617, 514, 640, 565, 384, 581, 669, 363,
    352, 657, 366, 933, 669, 568, 639, 614, 520, 534, 461, 670, 601, 825, 598, 598, 552, 500, 500,
    500, 1000,
];
static SEMYEONGJO: [u16; 95] = [
    400, 500, 400, 620, 620, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 620, 620,
    620, 620, 620, 620, 620, 620, 620, 620, 500, 500, 500, 1000, 500, 620, 1000, 787, 739, 727,
    773, 658, 661, 759, 780, 337, 485, 775, 647, 929, 789, 755, 602, 769, 726, 693, 672, 765, 767,
    978, 749, 757, 626, 500, 500, 500, 500, 500, 400, 553, 564, 520, 573, 554, 372, 560, 582, 266,
    313, 572, 318, 845, 587, 562, 573, 565, 383, 484, 345, 598, 627, 842, 598, 587, 534, 500, 500,
    500, 1000,
];

const fn ranges(ascii: &'static [u16; 95]) -> [LatinRange; 4] {
    [
        LatinRange {
            start: 0x0020,
            end: 0x007e,
            widths: ascii,
        },
        LatinRange {
            start: 0x00b7,
            end: 0x00b7,
            widths: &[384],
        },
        LatinRange {
            start: 0x2018,
            end: 0x2019,
            widths: &[200, 200],
        },
        LatinRange {
            start: 0x201c,
            end: 0x201d,
            widths: &[300, 300],
        },
    ]
}
static SINMYEONGJO_RANGES: [LatinRange; 4] = ranges(&SINMYEONGJO);
static SINSINMYEONGJO_RANGES: [LatinRange; 4] = ranges(&SINSINMYEONGJO);
static SEMYEONGJO_RANGES: [LatinRange; 4] = ranges(&SEMYEONGJO);

static JUNGMYEONGJO: [u16; 95] = [
    400, 500, 400, 620, 620, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 620, 620,
    620, 620, 620, 620, 620, 620, 620, 620, 500, 500, 500, 1000, 500, 620, 1000, 821, 816, 823,
    888, 819, 789, 879, 938, 462, 647, 861, 770, 1057, 919, 881, 770, 883, 829, 728, 765, 918, 821,
    1084, 806, 805, 708, 500, 500, 500, 500, 500, 400, 654, 654, 539, 674, 594, 386, 627, 710, 380,
    363, 697, 382, 998, 709, 597, 674, 648, 515, 561, 486, 710, 636, 878, 636, 635, 580, 500, 500,
    500, 1000,
];
static JUNGMYEONGJO_RANGES: [LatinRange; 13] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &JUNGMYEONGJO,
    },
    LatinRange {
        start: 0x00a7,
        end: 0x00a7,
        widths: &[486],
    },
    LatinRange {
        start: 0x00b7,
        end: 0x00b7,
        widths: &[384],
    },
    LatinRange {
        start: 0x00c4,
        end: 0x00c4,
        widths: &[794],
    },
    LatinRange {
        start: 0x00d6,
        end: 0x00d6,
        widths: &[748],
    },
    LatinRange {
        start: 0x00dc,
        end: 0x00dc,
        widths: &[770],
    },
    LatinRange {
        start: 0x00df,
        end: 0x00df,
        widths: &[553],
    },
    LatinRange {
        start: 0x00e4,
        end: 0x00e4,
        widths: &[509],
    },
    LatinRange {
        start: 0x00e9,
        end: 0x00e9,
        widths: &[490],
    },
    LatinRange {
        start: 0x00f6,
        end: 0x00f6,
        widths: &[519],
    },
    LatinRange {
        start: 0x00fc,
        end: 0x00fc,
        widths: &[560],
    },
    LatinRange {
        start: 0x2018,
        end: 0x2019,
        widths: &[200, 200],
    },
    LatinRange {
        start: 0x201c,
        end: 0x201d,
        widths: &[300, 300],
    },
];
static TAEMYEONGJO: [u16; 95] = [
    400, 500, 400, 710, 710, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 710, 710,
    710, 710, 710, 710, 710, 710, 710, 710, 500, 500, 500, 1000, 500, 710, 1000, 725, 798, 788,
    846, 771, 692, 850, 847, 374, 654, 769, 646, 961, 792, 845, 659, 854, 753, 711, 671, 834, 742,
    969, 768, 689, 683, 500, 500, 500, 500, 500, 400, 648, 705, 607, 708, 605, 389, 620, 745, 372,
    371, 703, 372, 1027, 748, 644, 706, 663, 500, 607, 451, 768, 607, 859, 644, 698, 563, 500, 500,
    500, 1000,
];
static TAEMYEONGJO_RANGES: [LatinRange; 13] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &TAEMYEONGJO,
    },
    LatinRange {
        start: 0x00a7,
        end: 0x00a7,
        widths: &[486],
    },
    LatinRange {
        start: 0x00b7,
        end: 0x00b7,
        widths: &[384],
    },
    LatinRange {
        start: 0x00c4,
        end: 0x00c4,
        widths: &[794],
    },
    LatinRange {
        start: 0x00d6,
        end: 0x00d6,
        widths: &[748],
    },
    LatinRange {
        start: 0x00dc,
        end: 0x00dc,
        widths: &[770],
    },
    LatinRange {
        start: 0x00df,
        end: 0x00df,
        widths: &[553],
    },
    LatinRange {
        start: 0x00e4,
        end: 0x00e4,
        widths: &[509],
    },
    LatinRange {
        start: 0x00e9,
        end: 0x00e9,
        widths: &[490],
    },
    LatinRange {
        start: 0x00f6,
        end: 0x00f6,
        widths: &[519],
    },
    LatinRange {
        start: 0x00fc,
        end: 0x00fc,
        widths: &[560],
    },
    LatinRange {
        start: 0x2018,
        end: 0x2019,
        widths: &[200, 200],
    },
    LatinRange {
        start: 0x201c,
        end: 0x201d,
        widths: &[400, 400],
    },
];
static SEGOTHIC: [u16; 95] = [
    400, 500, 400, 650, 650, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 650, 650,
    650, 650, 650, 650, 650, 650, 650, 650, 500, 500, 500, 1000, 500, 650, 1000, 720, 752, 797,
    775, 672, 613, 845, 785, 261, 587, 719, 620, 921, 784, 833, 710, 836, 749, 733, 641, 782, 689,
    1002, 666, 658, 650, 500, 500, 500, 500, 500, 400, 617, 678, 629, 677, 634, 347, 657, 637, 264,
    264, 589, 264, 945, 637, 657, 678, 677, 371, 595, 335, 637, 553, 838, 569, 548, 557, 500, 500,
    500, 1000,
];
static SEGOTHIC_RANGES: [LatinRange; 13] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &SEGOTHIC,
    },
    LatinRange {
        start: 0x00a7,
        end: 0x00a7,
        widths: &[643],
    },
    LatinRange {
        start: 0x00b7,
        end: 0x00b7,
        widths: &[381],
    },
    LatinRange {
        start: 0x00c4,
        end: 0x00c4,
        widths: &[632],
    },
    LatinRange {
        start: 0x00d6,
        end: 0x00d6,
        widths: &[749],
    },
    LatinRange {
        start: 0x00dc,
        end: 0x00dc,
        widths: &[688],
    },
    LatinRange {
        start: 0x00df,
        end: 0x00df,
        widths: &[585],
    },
    LatinRange {
        start: 0x00e4,
        end: 0x00e4,
        widths: &[534],
    },
    LatinRange {
        start: 0x00e9,
        end: 0x00e9,
        widths: &[532],
    },
    LatinRange {
        start: 0x00f6,
        end: 0x00f6,
        widths: &[539],
    },
    LatinRange {
        start: 0x00fc,
        end: 0x00fc,
        widths: &[531],
    },
    LatinRange {
        start: 0x2018,
        end: 0x2019,
        widths: &[200, 200],
    },
    LatinRange {
        start: 0x201c,
        end: 0x201d,
        widths: &[300, 300],
    },
];

const fn face(name: &'static str, latin_ranges: &'static [LatinRange]) -> FontMetric {
    FontMetric {
        name,
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges,
        hangul: None,
    }
}

/// 이 두 글꼴은 옛 HFT 표(`font_metric_legacy_faces`)의 자리에 그대로 실린다.
pub(super) const JUNGMYEONGJO_FACE: FontMetric = face("신명 중명조 (HFT)", &JUNGMYEONGJO_RANGES);
pub(super) const TAEMYEONGJO_FACE: FontMetric = face("신명 태명조 (HFT)", &TAEMYEONGJO_RANGES);

pub(in super::super) static METRICS: [FontMetric; 4] = [
    face("신명 신명조 (HFT)", &SINMYEONGJO_RANGES),
    face("신명 신신명조 (HFT)", &SINSINMYEONGJO_RANGES),
    face("신명 세명조 (HFT)", &SEMYEONGJO_RANGES),
    face("신명 세고딕 (HFT)", &SEGOTHIC_RANGES),
];

pub(super) fn metric_face_name(requested: &str) -> Option<&'static str> {
    match requested {
        "신명 신명조" => Some("신명 신명조 (HFT)"),
        "신명 신신명조" => Some("신명 신신명조 (HFT)"),
        "신명 세명조" => Some("신명 세명조 (HFT)"),
        "신명 세고딕" => Some("신명 세고딕 (HFT)"),
        _ => None,
    }
}

/// 「글꼴에 어울리는 빈칸」을 켠 글자모양이 쓰는 원 프로그램의 공백 폭(em).
pub(in super::super) fn space_advance_em(metric_face: &str) -> Option<f64> {
    let metric = METRICS
        .iter()
        .chain([&JUNGMYEONGJO_FACE, &TAEMYEONGJO_FACE])
        .find(|metric| metric.name == metric_face)?;
    Some(f64::from(metric.get_width(' ')?) / f64::from(metric.em_size))
}
