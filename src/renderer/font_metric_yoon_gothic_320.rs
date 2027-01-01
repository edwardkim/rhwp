//! YDIYGO320(문서 이름 `-윤고딕320`)의 원본 전진 폭(1000 units/em).
//! 근거는 문서 이슈 #592의 한글 2020 인쇄본이 내장한 YDIYGO320 부분 글꼴의 hmtx다.
//! 확인한 한글 121자의 폭이 모두 920이고, 빈칸·숫자·문장부호는 확인한 글자만 등록한다.
//! 글리프 윤곽선이나 글꼴 파일은 아니다.

use super::{FontMetric, HangulMetric, LatinRange};

static HANGUL: HangulMetric = HangulMetric {
    cho_groups: 1,
    jung_groups: 1,
    jong_groups: 1,
    cho_map: &[0; 19],
    jung_map: &[0; 21],
    jong_map: &[0; 28],
    widths: &[920],
};

static RANGES: [LatinRange; 5] = [
    LatinRange {
        start: 0x20,
        end: 0x20,
        widths: &[350],
    },
    LatinRange {
        start: 0x28,
        end: 0x29,
        widths: &[293, 288],
    },
    LatinRange {
        start: 0x2c,
        end: 0x2c,
        widths: &[255],
    },
    LatinRange {
        start: 0x31,
        end: 0x33,
        widths: &[562, 562, 562],
    },
    // 이 글꼴에 없는 `․`는 한컴바탕 글리프(214/1024em)로 찍힌다(#592 54쪽).
    LatinRange {
        start: 0x2024,
        end: 0x2024,
        widths: &[209],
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

// 원문 이름 `-윤고딕320`은 등록하지 않는다. 이 글꼴이 없는 한글은 한컴바탕으로 찍으므로(issue10945 표 제목,
// 2026-12-27 한글 2020 Print) 글꼴 환경이 프로그램 이름으로 골랐을 때만 이 폭을 쓴다.
pub(super) static METRICS: [FontMetric; 1] = [face("YDIYGO320")];
