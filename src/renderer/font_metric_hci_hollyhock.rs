//! 한컴 2024 Print 독립 ASCII 표본의 HCI Hollyhock 일반 전진폭.
//! Type3 T1 ToUnicode와 /Widths. 표본은 U+0020..U+007E를 각각 A 사이에 놓았다.
//! 입력 SHA-256 52311adf2b0bcc1fcd516082c2e743a432404bf5972ded41deff855a34e10af1.
//! PDF SHA-256 645bfaced7fd09f6e88ae9949d86b2b2de360eb6d2fe62f04f5fa7f0d0925f50.
//! 한컴 2022 report-2022.pdf 83쪽 T2와 겹치는 64자도 모두 일치한다.
//! 윤곽과 표시용 대체 글꼴은 변경하지 않는다.

use super::{FontMetric, LatinRange};

static ASCII: [u16; 95] = [
    277, 277, 353, 554, 554, 888, 667, 220, 332, 332, 388, 582, 277, 332, 277, 277, 554, 554, 554,
    554, 554, 554, 554, 554, 554, 554, 277, 277, 582, 582, 582, 554, 1015, 667, 667, 722, 722, 667,
    609, 777, 722, 277, 498, 667, 554, 832, 722, 777, 667, 777, 722, 667, 609, 722, 667, 943, 667,
    667, 609, 277, 277, 277, 468, 554, 220, 554, 554, 498, 554, 554, 277, 554, 554, 220, 220, 498,
    220, 832, 554, 554, 554, 554, 332, 498, 277, 554, 498, 722, 498, 498, 498, 333, 259, 333, 582,
];
// 영문 슬롯이 요청한 곱셈·나눗셈 기호는 별도 Type3 프로그램에 있다.
// 한컴 2024 독립 표본 A×A A÷A A× 1 A÷ 6의 T2와 2022 보고서 83쪽 T10이 일치한다.
// PDF SHA-256 cb3a184c3d314ccd372645ed7cf4f4a50ba5be3f577c5aef7b08dd78b301615e.
static RANGES: [LatinRange; 5] = [
    LatinRange {
        start: 0x20,
        end: 0x7e,
        widths: &ASCII,
    },
    LatinRange {
        start: 0x00d7,
        end: 0x00d7,
        widths: &[620],
    },
    LatinRange {
        start: 0x00f7,
        end: 0x00f7,
        widths: &[621],
    },
    // 2024 독립 표본의 T1. 2022 보고서 43쪽 T2의 작은따옴표와 일치한다.
    // PDF SHA-256 1d18cbd8ea5abcaecbac4f4f694073adbfa45a30f0a74e00a51b711918e26490.
    LatinRange {
        start: 0x2018,
        end: 0x2019,
        widths: &[220, 220],
    },
    LatinRange {
        start: 0x201c,
        end: 0x201d,
        widths: &[332, 332],
    },
];

pub(super) const METRIC: FontMetric = FontMetric {
    name: "HCI Hollyhock (HFT)",
    bold: false,
    italic: false,
    em_size: 1000,
    latin_ranges: &RANGES,
    hangul: None,
};
