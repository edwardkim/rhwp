//! `08서울한강체 L`(2008년 배포본)의 원본 전진 폭(1000 units/em).
//! 근거는 문서 이슈 #862의 한글 2020 인쇄본이 내장한 SeoulHangangL 부분 글꼴의 `/W`다.
//! 한글 폭은 서울시가 지금 배포하는 SeoulHangangL.ttf의 hmtx에서 읽었고, 인쇄본에 쓰인 한글 77자의 폭이 모두 같다.
//! 영문·숫자·문장부호 폭은 두 배포본이 달라 인쇄본에서 확인한 18자만 등록한다(0은 확인하지 않은 글자).
//! 현재 배포본 SHA-256 0a6d4183e64b62c5f2a8bbd157cfa0484c5a88366101d368916e85c2eb7cb71f
//! 글리프 윤곽선이나 글꼴 파일은 아니다.

use super::{FontMetric, HangulMetric, LatinRange};

static HANGUL: HangulMetric = HangulMetric {
    cho_groups: 2,
    jung_groups: 4,
    jong_groups: 1,
    cho_map: &[0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0],
    jung_map: &[
        0, 1, 0, 1, 2, 1, 2, 1, 3, 0, 1, 2, 3, 3, 2, 1, 2, 3, 3, 2, 2,
    ],
    jong_map: &[
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    widths: &[910, 890, 850, 900, 920, 900, 860, 900],
};

static RANGES: [LatinRange; 1] = [LatinRange {
    start: 0x20,
    end: 0x7e,
    widths: &[
        330, 0, 0, 0, 0, 0, 0, 0, 330, 330, 0, 0, 300, 0, 300, 405, 500, 500, 500, 500, 500, 500,
        0, 0, 0, 500, 300, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 660, 0, 255, 0, 0, 0, 0, 0, 0, 570,
        0, 590, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
}];

const fn face(name: &'static str) -> FontMetric {
    FontMetric {
        name,
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &RANGES,
        hangul: Some(&HANGUL),
    }
}

// 같은 face의 한글·영문 family 이름이다. 현재 배포본(`서울한강체 L`)은 영문 폭이 달라 넣지 않는다.
pub(super) static METRICS: [FontMetric; 2] = [face("08서울한강체 L"), face("08SeoulHangang L")];
