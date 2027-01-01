//! `08서울남산체 B`(2008년 배포본)의 원본 전진 폭(1000 units/em).
//! 근거는 문서 이슈 #592의 한글 2020 인쇄본이다. 영문·숫자·문장부호는 내장한 SeoulNamsanB 부분 글꼴의 hmtx이고,
//! 한글은 hmtx(사 900·지 850)와 실제 글자 간격(사 905·지 900)이 달라 13·15·17pt 줄에서 잰 간격을 자간으로 나눈 평균이다.
//! 한글 폭의 묶음(초성·중성)은 서울시가 지금 배포하는 SeoulNamsanB.ttf 3.2.0의 hmtx에서 읽었다.
//! 인쇄본에 나오지 않은 묶음(된소리 대부분, ㅙ·ㅞ)은 현재 배포본의 폭이다.
//! 영문·숫자·문장부호는 인쇄본에서 확인한 글자만 등록한다(0은 확인하지 않은 글자).
//! 글리프 윤곽선이나 글꼴 파일은 아니다.

use super::{FontMetric, HangulMetric, LatinRange};

// 초성 묶음: 예사소리·거센소리 / 된소리 / ㅇ / ㅎ
// 중성 묶음: ㅏㅑ / ㅐㅒㅔㅖ / ㅓㅕㅣ / ㅚㅝㅟㅢ / ㅗㅛㅜㅠㅡ / ㅘ / ㅙㅞ
static HANGUL: HangulMetric = HangulMetric {
    cho_groups: 4,
    jung_groups: 7,
    jong_groups: 1,
    cho_map: &[0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 1, 2, 0, 1, 0, 0, 0, 0, 3],
    jung_map: &[
        0, 1, 0, 1, 2, 1, 2, 1, 4, 5, 6, 3, 4, 4, 3, 6, 3, 4, 4, 3, 2,
    ],
    jong_map: &[
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
    widths: &[
        908, 900, 878, 898, 912, 910, 939, // 예사소리·거센소리
        920, 935, 890, 898, 912, 940, 958, // 된소리
        908, 918, 878, 898, 912, 910, 939, // ㅇ
        908, 910, 878, 898, 912, 910, 939, // ㅎ
    ],
};

static RANGES: [LatinRange; 5] = [
    LatinRange {
        start: 0x20,
        end: 0x20,
        widths: &[330],
    },
    LatinRange {
        start: 0x2e,
        end: 0x2e,
        widths: &[300],
    },
    LatinRange {
        start: 0x31,
        end: 0x34,
        widths: &[500, 500, 500, 500],
    },
    LatinRange {
        start: 0x49,
        end: 0x49,
        widths: &[260],
    },
    LatinRange {
        start: 0x2160,
        end: 0x2165,
        widths: &[940, 0, 940, 940, 940, 940],
    },
];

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

// 원문 이름 `08서울남산체 B`는 등록하지 않는다. 이 글꼴이 없는 한글은 함초롬돋움으로 찍으므로(issue8759 291쪽,
// 한글 2020·2024 Print) 글꼴 환경이 프로그램 이름으로 골랐을 때만 이 폭을 쓴다.
// 현재 배포본(`서울남산체 B`)은 폭이 달라 넣지 않는다.
pub(super) static METRICS: [FontMetric; 1] = [face("08SeoulNamsan B")];
