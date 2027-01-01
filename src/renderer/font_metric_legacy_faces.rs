//! 한컴 Print에서 확인한 신명 HFT 프로그램의 고유 전진폭.
//!
//! Type3 /Widths와 ToUnicode를 읽은 값이며 글리프 윤곽선이나 글꼴 파일은 아니다.
//! 근거: pdf/issue7642-hft-char-style-diagnostic/char-style-ascii-2020.pdf,
//! Hancom 11.0.0.9136, Print method 0. 생성·해시는 Stage92 기록을 따른다.
//! 굵기 간격은 intrinsic 폭과 분리하여 문자 측정 walk에서 적용한다.

use super::{FontMetric, LatinRange};

#[path = "font_metric_legacy_konghan.rs"]
mod konghan;

#[path = "font_metric_legacy_graphic.rs"]
mod graphic;

#[path = "font_metric_legacy_system.rs"]
mod system;

#[path = "font_metric_hci_hollyhock.rs"]
mod hollyhock;

#[path = "font_metric_legacy_sinmyeong.rs"]
pub(super) mod sinmyeong;

static ASCII_0: [u16; 95] = [
    400, 500, 400, 660, 660, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 660, 660,
    660, 660, 660, 660, 660, 660, 660, 660, 500, 500, 500, 1000, 500, 660, 1000, 782, 713, 764,
    771, 761, 730, 819, 771, 340, 585, 710, 689, 872, 769, 818, 719, 819, 767, 712, 746, 771, 726,
    988, 683, 716, 742, 500, 500, 500, 500, 500, 400, 662, 622, 565, 622, 618, 480, 620, 628, 294,
    294, 562, 294, 896, 627, 621, 623, 622, 467, 574, 456, 627, 567, 783, 573, 559, 649, 500, 500,
    500, 1000,
];
static RANGES_0: [LatinRange; 1] = [LatinRange {
    start: 0x0020,
    end: 0x007e,
    widths: &ASCII_0,
}];

static ASCII_1: [u16; 95] = [
    400, 500, 400, 620, 620, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 620, 620,
    620, 620, 620, 620, 620, 620, 620, 620, 500, 500, 500, 1000, 500, 620, 1000, 779, 696, 756,
    759, 694, 663, 811, 755, 299, 558, 698, 619, 867, 752, 812, 719, 808, 758, 698, 656, 754, 725,
    1010, 720, 710, 641, 500, 500, 500, 500, 500, 400, 571, 619, 521, 619, 575, 400, 573, 578, 244,
    243, 519, 243, 860, 578, 574, 577, 577, 363, 528, 315, 577, 524, 747, 550, 502, 511, 500, 500,
    500, 1000,
];
static RANGES_1: [LatinRange; 1] = [LatinRange {
    start: 0x0020,
    end: 0x007e,
    widths: &ASCII_1,
}];

// 한양신명조 HFT의 정체·굵게 Type3 /Widths는 동일하다.
// 독립 한컴 Print: hft-full-ascii-saved-2020.pdf, stage2394 폭 추출 기록.
static ASCII_2: [u16; 95] = [
    1000, 325, 423, 450, 602, 920, 814, 386, 395, 374, 524, 567, 235, 572, 244, 390, 500, 500, 500,
    500, 500, 500, 500, 500, 500, 500, 276, 292, 729, 570, 734, 511, 920, 794, 704, 690, 749, 677,
    654, 742, 784, 337, 450, 792, 645, 959, 777, 748, 629, 755, 703, 648, 774, 773, 780, 1037, 754,
    769, 599, 362, 397, 352, 429, 500, 382, 509, 556, 485, 543, 482, 352, 588, 560, 277, 314, 557,
    274, 858, 564, 516, 534, 548, 405, 486, 351, 562, 581, 840, 590, 574, 474, 418, 280, 421, 500,
];
// 독립 Print: issue8596_policy_committee_agenda-2020.pdf 11쪽 T6의
// ToUnicode 04 → U+221A, CharProc HFT285의 d1 전진은 1000/1000 em이다.
// 표시 family의 별칭과 무관하게 원 HFT의 확인된 폭을 사용한다.
static SQUARE_ROOT_2: [u16; 1] = [1000];
// report-628 독립 Print 110쪽: 원본 HFT의 U+2022 뒤 본문은 1em 전진한다.
// 대체 paint의 Gulim 기호는 자연 폭0.375em이지만 그 폭으로 원본 전진을
// 재지 않는다. 별도 HFT 프로그램 표를 선택해도 확인된 전각 계약을 보존한다.
static BULLET_2: [u16; 1] = [1000];
// nested 독립 Print T6의 U+2013: /Widths와 HFT376 d1은 모두 1000/1000em이다.
// 일반 정체의 원 HFT 전진이며 다른 서식의 glyph 공급을 인증하지 않는다.
// CBTA Print47쪽의 굵게는 HCI Poppy CID83의500/1000em을 소비한다.
// 조회와 glyph-fit은 아래 서식 범위를 함께 확인하며 기존 대체 폭을 보존한다.
static EN_DASH_2: [u16; 1] = [1000];
static RANGES_2: [LatinRange; 6] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &ASCII_2,
    },
    // 독립 Print의 원본 83쪽·분할 140쪽 Type3 전진은 616/1000em이다.
    // 용역설계서의 영문 슬롯을 굴림으로 인쇄해도 17쪽 수식은 이 전진을 유지한다.
    single(0x00d7, &[616]),
    LatinRange {
        start: 0x2013,
        end: 0x2013,
        widths: &EN_DASH_2,
    },
    LatinRange {
        start: 0x2022,
        end: 0x2022,
        widths: &BULLET_2,
    },
    LatinRange {
        start: 0x221a,
        end: 0x221a,
        widths: &SQUARE_ROOT_2,
    },
    // #10623 HWPX 기호 슬롯의 명시 HFT 한양신명조 U+22C5.
    // 한컴 2020 Print 34쪽 신고⋅접수⋅처리의 각 기호 전진은 1em이다.
    // #10330에서 확인한 같은 원본 글꼴의 전각 계약을 명시 HFT 범위에도 둔다.
    single(0x22c5, &[1000]),
];

// 명시적 대체 글꼴이 없는 한양중고딕의 Type3 프로그램 폭이다.
// HWP5 법령의 명시적 HY중고딕 TrueType 대체 프로그램과 구분한다.
static ASCII_3: [u16; 95] = [
    1000, 248, 420, 535, 529, 867, 643, 240, 288, 281, 369, 518, 246, 518, 245, 263, 500, 500, 500,
    500, 500, 500, 500, 500, 500, 500, 247, 245, 583, 519, 582, 524, 999, 632, 629, 699, 693, 649,
    594, 751, 689, 246, 470, 631, 539, 803, 692, 749, 637, 754, 692, 636, 584, 688, 632, 904, 619,
    619, 585, 253, 283, 253, 448, 500, 256, 534, 527, 483, 531, 532, 255, 529, 529, 195, 196, 473,
    195, 809, 529, 539, 535, 531, 310, 480, 255, 531, 479, 697, 470, 466, 485, 310, 237, 306, 500,
];
// [#8697] 같은 프로그램의 ASCII 밖 Type3 /Widths. 탐침
// samples/issue8697/hft-hanyang_junggothic-probe.hwpx(일곱 슬롯 모두 HFT 한양중고딕)의 독립
// 한컴 2020 Print(pdf/issue8697/, 11.0.0.9136, Print method 0)에서 읽었다. 한/글이 이
// 프로그램으로 그린 글자만 싣는다. 같은 탐침에서 바탕·돋움 TrueType 으로 대체된 글자
// (U+3001 등)는 이 표의 근거가 아니므로 넣지 않는다.
static RANGES_3: [LatinRange; 20] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &ASCII_3,
    },
    single(0x00b7, &[381]),
    single(0x2015, &[1000]),
    LatinRange {
        start: 0x2018,
        end: 0x2019,
        widths: &[225, 225],
    },
    LatinRange {
        start: 0x201c,
        end: 0x201d,
        widths: &[375, 375],
    },
    LatinRange {
        start: 0x2026,
        end: 0x2027,
        widths: &[1000, 500],
    },
    single(0x203b, &[1000]),
    single(0x2192, &[1000]),
    // 문서 #641 29쪽(한컴 2020 Print): 10pt 장평 95%·자간 -10%에서 `⋅` 원점 453.76px →
    // 다음 한글 원점 465.12px로 한글과 같은 1em 전진이다.
    single(0x22c5, &[1000]),
    single(0x25a1, &[1000]),
    single(0x25cb, &[1000]),
    single(0x3000, &[1000]),
    LatinRange {
        start: 0x3004,
        end: 0x3005,
        widths: &[1000, 1000],
    },
    LatinRange {
        start: 0x3007,
        end: 0x3011,
        widths: &[1000; 11],
    },
    LatinRange {
        start: 0x3014,
        end: 0x3015,
        widths: &[1000, 1000],
    },
    LatinRange {
        start: 0x301a,
        end: 0x301c,
        widths: &[1000, 1000, 1000],
    },
    single(0x302b, &[1000]),
    single(0x338f, &[1000]),
    single(0x339c, &[1000]),
    single(0x33a1, &[1000]),
];

// [#8697] 명시적 대체 글꼴이 없는 신명 중고딕 HFT 의 Type3 /Widths. 탐침
// samples/issue8697/hft-sinmyeong_junggothic-probe.hwpx(일곱 슬롯 모두 HFT 신명 중고딕)의
// 독립 한컴 2020 Print(pdf/issue8697/, 11.0.0.9136, Print method 0)에서 읽었다. 이
// 프로그램으로 그린 글자만 싣는다. CJK 기호(U+3005 제외)·화살표 등은 한컴바탕으로 대체된다.
static ASCII_4: [u16; 95] = [
    400, 500, 400, 680, 680, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 680, 680,
    680, 680, 680, 680, 680, 680, 680, 680, 500, 500, 500, 1000, 500, 680, 1000, 816, 772, 775,
    785, 714, 678, 889, 831, 319, 653, 786, 653, 1066, 895, 888, 714, 854, 775, 769, 719, 889, 779,
    1149, 847, 731, 697, 500, 500, 500, 500, 500, 400, 644, 694, 584, 696, 643, 457, 699, 703, 323,
    322, 598, 323, 1050, 700, 697, 693, 694, 458, 583, 382, 705, 634, 929, 651, 635, 527, 500, 500,
    500, 1000,
];
static RANGES_4: [LatinRange; 5] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &ASCII_4,
    },
    single(0x00b7, &[381]),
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
    single(0x3005, &[1000]),
];

// [#9087] 명시적 대체 글꼴이 없는 신명 순명조 HFT 의 Type3 /Widths. 탐침
// samples/issue9087/hft-sinmyeong_sunmyeongjo-probe.hwpx(일곱 슬롯 모두 HFT 신명 순명조)의
// 독립 한컴 2022 Print(pdf/issue9087/, 12.0.0.4547)에서 읽었다. 굵게 탐침의 /Widths 도 같다.
// 이 프로그램으로 그린 글자만 싣는다. CJK 기호·화살표 등은 한컴바탕으로 대체된다.
static ASCII_5: [u16; 95] = [
    400, 500, 400, 600, 600, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 600, 600,
    600, 600, 600, 600, 600, 600, 600, 600, 500, 500, 500, 1000, 500, 600, 1000, 725, 798, 788,
    846, 771, 692, 850, 847, 374, 654, 769, 646, 961, 792, 845, 659, 854, 753, 711, 671, 834, 742,
    969, 768, 689, 683, 500, 500, 500, 500, 500, 400, 648, 705, 607, 708, 605, 389, 620, 745, 372,
    371, 703, 372, 1027, 748, 644, 706, 663, 500, 607, 451, 768, 607, 859, 644, 698, 563, 500, 500,
    500, 1000,
];
static RANGES_5: [LatinRange; 4] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &ASCII_5,
    },
    single(0x00b7, &[384]),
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

const fn single(code: u32, widths: &'static [u16]) -> LatinRange {
    LatinRange {
        start: code,
        end: code,
        widths,
    }
}

// 문서 #673 의 신명 태명조 HFT(유형 2, 보통). ASCII 94자를 이 글꼴로 적은 시험 문서의 한컴 2020
// Print(11.0.0.9172) Type3 /Widths 다. 낱말 공백은 글자 원점 간격으로 잰 0.5em 이다.
static SINMYEONG_TAEMYEONGJO: [u16; 95] = [
    500, 500, 400, 710, 710, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 710, 710,
    710, 710, 710, 710, 710, 710, 710, 710, 500, 500, 500, 1000, 500, 710, 1000, 725, 798, 788,
    846, 771, 692, 850, 847, 374, 654, 769, 646, 961, 792, 845, 659, 854, 753, 711, 671, 834, 742,
    969, 768, 689, 683, 500, 500, 500, 500, 500, 400, 648, 705, 607, 708, 605, 389, 620, 745, 372,
    371, 703, 372, 1027, 748, 644, 706, 663, 500, 607, 451, 768, 607, 859, 644, 698, 563, 500, 500,
    500, 1000,
];

// 문서 #557 의 신명 태고딕 HFT(유형 2). 탐침 samples/docs557/hft-sinmyeong_taegothic-probe.hwpx
// (일곱 슬롯 모두 HFT 신명 태고딕)의 한컴 2020 Print Type3 /Widths 다. 이 프로그램으로 그린
// 글자만 싣는다. 낱말 공백은 같은 문서 326쪽의 글자 원점 간격으로 잰 0.5em 이다.
static ASCII_TAEGOTHIC: [u16; 95] = [
    500, 500, 400, 690, 690, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 690, 690,
    690, 690, 690, 690, 690, 690, 690, 690, 500, 500, 500, 1000, 500, 690, 1000, 849, 766, 826,
    829, 764, 733, 881, 825, 360, 628, 768, 689, 937, 822, 882, 789, 878, 828, 768, 706, 824, 795,
    1075, 790, 780, 711, 500, 500, 500, 500, 500, 400, 641, 689, 591, 644, 645, 417, 643, 648, 314,
    313, 589, 313, 930, 648, 644, 647, 647, 433, 598, 379, 647, 594, 817, 620, 572, 581, 500, 500,
    500, 1000,
];
static RANGES_TAEGOTHIC: [LatinRange; 4] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &ASCII_TAEGOTHIC,
    },
    single(0x00b7, &[381]),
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

// 같은 탐침의 글꼴 이름만 `#태고딕` 으로 바꾼 samples/docs557/hft-sharp_taegothic-probe.hwpx 의
// 한컴 2020 Print Type3 /Widths 다. 이름이 비슷하지만 신명 태고딕과 다른 프로그램이다. exam_kor
// 1쪽 `[1～3]` 은 숫자를 신명 태고딕으로, 괄호를 이 글꼴로 그리며 그 PDF 의 괄호 폭도 296이다.
static ASCII_SHARP_TAEGOTHIC: [u16; 95] = [
    500, 264, 422, 528, 528, 950, 616, 264, 278, 278, 351, 570, 264, 370, 264, 500, 475, 475, 475,
    475, 475, 475, 475, 475, 475, 475, 278, 278, 570, 570, 570, 528, 684, 570, 602, 617, 617, 539,
    507, 649, 617, 237, 459, 585, 491, 760, 617, 650, 570, 650, 602, 554, 507, 617, 522, 807, 554,
    554, 539, 296, 500, 296, 600, 1000, 264, 475, 522, 475, 522, 475, 269, 507, 491, 206, 206, 459,
    206, 744, 491, 507, 522, 522, 301, 444, 285, 491, 444, 665, 459, 444, 427, 296, 222, 296, 600,
];
static RANGES_SHARP_TAEGOTHIC: [LatinRange; 4] = [
    LatinRange {
        start: 0x0020,
        end: 0x007e,
        widths: &ASCII_SHARP_TAEGOTHIC,
    },
    single(0x00b7, &[381]),
    LatinRange {
        start: 0x2018,
        end: 0x2019,
        widths: &[264, 264],
    },
    LatinRange {
        start: 0x201c,
        end: 0x201d,
        widths: &[422, 422],
    },
];

pub(super) static METRICS: [FontMetric; 18] = [
    FontMetric {
        name: "신명 디나루 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_0,
        hangul: None,
    },
    FontMetric {
        name: "신명 신그래픽 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_1,
        hangul: None,
    },
    FontMetric {
        name: "한양신명조 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_2,
        hangul: None,
    },
    FontMetric {
        name: "한양중고딕 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_3,
        hangul: None,
    },
    FontMetric {
        name: "신명 중고딕 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_4,
        hangul: None,
    },
    FontMetric {
        name: "신명 순명조 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_5,
        hangul: None,
    },
    // [#9426] 한/글이 HFT(유형 2)로 저장한 `신명 중명조` 도 표시 대체(HY신명조)가 아니라
    // 원 프로그램의 폭으로 잰다. 폭은 #7293 이 한/글 2020 Print 의 Type3 `/Widths` 로 잰
    // 표를 그대로 공유한다 — `germany_law-resaved2020.hwp` 의 한/글 2020·2024 Print 260쪽
    // 보통(T7)·굵게(T4) 글꼴의 공통 51·65자도 이 표와 1.2% 안에서 같다. 굵게의 원점은
    // 같은 폭에 TJ 로만 약 0.05em 더 전진하며(비공백, 마지막 줄 `Schulrecht` 포함) 그 간격은
    // 다른 HFT 표와 같이 문자 측정 walk 가 더한다.
    FontMetric {
        name: "신명 중명조 (HFT)",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &super::SINMYEONG_JUNGMYEONGJO_LATIN_RANGES,
        hangul: None,
    },
    // 표시 대체(HY신명조)는 `-` 가 0.833em 이라 줄 머리 `- ` 뒤 글이 밀린다. 인쇄본은 0.5em 이다.
    FontMetric {
        name: "신명 태명조 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &[LatinRange {
            start: 0x0020,
            end: 0x007e,
            widths: &SINMYEONG_TAEMYEONGJO,
        }],
        hangul: None,
    },
    FontMetric {
        name: "신명 태고딕 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_TAEGOTHIC,
        hangul: None,
    },
    FontMetric {
        name: "#태고딕 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES_SHARP_TAEGOTHIC,
        hangul: None,
    },
    // 새터민 주거지원 보고서(문서 #861) 2쪽의 한/글 2020 Print 는 HFT `신명 신문명조` 를
    // Type3 로 그린다. 굵은 한글은 1em 에 약 0.05em 을 더 전진하고(14.5·15·16pt, 장평
    // 95·97%, 자간 -3% 다섯 줄), 낱말 공백은 0.5em 이다. 표시 대체(HY신명조)로 재면 굵기
    // 전진이 빠진다. 다른 로마자·숫자는 인쇄본에 없어 넣지 않는다.
    FontMetric {
        name: "신명 신문명조 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &[single(0x0020, &[500])],
        hangul: None,
    },
    // 인계인수서 서식(문서 #478)의 한/글 2020 Print 는 HFT `신명 궁서` 를 Type3 로 그린다. 굵은
    // 20pt 제목에서 한글은 1em 에 0.05em 을 더 전진하고, 괄호는 9쪽(자간 20%)과 25쪽(자간
    // -20%)에서 모두 0.5em, 낱말 공백은 12쪽에서 0.5em 이다. 표시 대체(궁서)의 괄호는 더
    // 좁아 뒤 글이 당겨진다. 다른 로마자·숫자는 인쇄본에 없어 넣지 않는다.
    FontMetric {
        name: "신명 궁서 (HFT)",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &[
            single(0x0020, &[500]),
            single(0x0028, &[500]),
            single(0x0029, &[500]),
        ],
        hangul: None,
    },
    // [#8480] 한컴 Print의 한양견고딕 굵은 제목(17pt, 장평 90%)에서
    // 한글 원점 간격은 21.36px, 공백은 10.2px다. 원래 폭은 유지하고
    // 다른 HFT와 같이 공백을 제외한 전진에만 굵기 간격을 적용한다.
    FontMetric {
        name: "한양견고딕 (HFT)",
        bold: false,
        italic: false,
        em_size: 1024,
        latin_ranges: &super::HANYANGKYUNGOTHIC_LATIN_RANGES,
        hangul: Some(&super::FONT_266_HANGUL),
    },
    konghan::METRIC,
    system::METRIC,
    hollyhock::METRIC,
    graphic::TAEGRAPHIC,
    graphic::HANYANG,
];

/// HFT로 해소한 선언 face에만 원본 프로그램의 메트릭 이름을 공급한다.
pub(crate) fn metric_face_name(requested: &str) -> Option<&'static str> {
    match requested {
        "한양신명조" | "HanyangSinMyeongJo" => Some("한양신명조 (HFT)"),
        "한양견고딕" | "HanyangKyunGothic" => Some("한양견고딕 (HFT)"),
        "한양중고딕" | "HanyangJungGothic" => Some("한양중고딕 (HFT)"),
        "신명 디나루" => Some("신명 디나루 (HFT)"),
        "신명 신그래픽" => Some("신명 신그래픽 (HFT)"),
        "신명 중고딕" => Some("신명 중고딕 (HFT)"),
        "신명 순명조" => Some("신명 순명조 (HFT)"),
        "신명 중명조" => Some("신명 중명조 (HFT)"),
        "신명 태명조" => Some("신명 태명조 (HFT)"),
        "신명 태그래픽" => Some("신명 태그래픽 (HFT)"),
        "한양그래픽" => Some("한양그래픽 (HFT)"),
        "신명 태고딕" => Some("신명 태고딕 (HFT)"),
        "#태고딕" => Some("#태고딕 (HFT)"),
        "신명 신문명조" => Some("신명 신문명조 (HFT)"),
        "신명 궁서" => Some("신명 궁서 (HFT)"),
        "중간공한" | "Konghan Normal" => Some("중간공한 (HFT)"),
        "시스템" => Some("시스템 (HFT)"),
        "HCI Hollyhock" => Some("HCI Hollyhock (HFT)"),
        _ => sinmyeong::metric_face_name(requested),
    }
}

pub(crate) fn is_metric_face(name: &str) -> bool {
    METRICS
        .iter()
        .chain(&sinmyeong::METRICS)
        .any(|metric| metric.name == name)
}

fn owns_regular_bar(face: &str, character: char) -> bool {
    let source = metric_face_name(face).unwrap_or(face);
    character == '\u{2013}' && source == "한양신명조 (HFT)"
}

/// 부분 표의 일반 막대 근거를 확인하지 않은 서식으로 상속하지 않는다.
/// 굵게의 독립 Print는 다른 공급자를 사용하므로 기존 표시 대체 조회를 유지한다.
pub(crate) fn rejects_regular_bar_style(
    face: &str,
    bold: bool,
    italic: bool,
    character: char,
) -> bool {
    owns_regular_bar(face, character) && (bold || italic)
}

/// 독립 Print의 일반 막대가 소유하는 원 HFT 칸이다. 표시 glyph의 hmtx와 구분한다.
/// 측정과 같은 프로그램·서식 범위에서만 1em 칸 가운데에 잉크를 둔다.
pub(crate) fn centered_bar_advance_em(
    face: &str,
    bold: bool,
    italic: bool,
    character: char,
) -> Option<f64> {
    if !owns_regular_bar(face, character)
        || rejects_regular_bar_style(face, bold, italic, character)
    {
        return None;
    }
    let source = metric_face_name(face).unwrap_or(face);
    let metric = METRICS.iter().find(|metric| metric.name == source)?;
    Some(f64::from(metric.get_width(character)?) / f64::from(metric.em_size))
}
