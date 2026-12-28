//! 휴먼모음T(MoeumT R, HMFMMUEX.TTC 첫 face)의 cmap과 hmtx에서 읽은 원본 전진 폭(512 units/em).
//! TTC SHA-256 be52401ea71e34d7c52bffacf25f95e3cc0bfdadc8a2a1f377d458f22484f7b7
//! 글리프 윤곽선이나 글꼴 파일은 아니다. 문서 이슈 #866의 한글 2020 인쇄본이 이 글꼴을 내장한다.
//! KS X 1001 한글 2,350자는 모두 420/512em이고, 나머지 한글 음절은 원본에 글자 모양이 없어 따로 구분하지 않는다.

use super::{FontMetric, HangulMetric, LatinRange};

static HANGUL: HangulMetric = HangulMetric {
    cho_groups: 1,
    jung_groups: 1,
    jong_groups: 1,
    cho_map: &[0; 19],
    jung_map: &[0; 21],
    jong_map: &[0; 28],
    widths: &[420],
};

static RANGES: [LatinRange; 1] = [LatinRange {
    start: 0x20,
    end: 0x7e,
    widths: &[
        282, 189, 146, 272, 280, 448, 357, 142, 183, 183, 282, 278, 148, 183, 145, 166, 282, 282,
        282, 282, 282, 282, 282, 282, 282, 282, 136, 136, 282, 282, 282, 282, 450, 309, 314, 306,
        334, 270, 256, 334, 329, 149, 248, 306, 278, 422, 337, 342, 324, 326, 328, 310, 274, 342,
        321, 445, 312, 304, 276, 189, 150, 189, 282, 274, 142, 246, 282, 250, 278, 246, 154, 282,
        291, 127, 127, 251, 132, 432, 282, 282, 282, 273, 202, 244, 154, 283, 249, 373, 253, 235,
        222, 152, 137, 152, 282,
    ],
}];

const fn face(name: &'static str) -> FontMetric {
    FontMetric {
        name,
        bold: false,
        italic: false,
        em_size: 512,
        latin_ranges: &RANGES,
        hangul: Some(&HANGUL),
    }
}

// 같은 face의 한글·영문 family 이름이다.
pub(super) static METRICS: [FontMetric; 2] = [face("휴먼모음T"), face("MoeumT R")];
