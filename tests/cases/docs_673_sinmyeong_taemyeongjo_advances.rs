//! 고정형·관계형. 문서 #673의 신명 태명조 영문·숫자 전진과 줄 머리 `- ` 뒤 글자 자리를 검사한다.
//! 주석 갱신 2026-12-29T11:33:55+09:00 (새 파일).
//! 고정형은 전체 쪽수와 한글 2020 인쇄본에서 잰 글자 간격(±2px)이고, 관계형은 글자 폭끼리의 비율이다.
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! water-dispenser-scope.hwp: 전체 8쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.91 / 99.91, 4쪽 100.00 / 100.00, 5쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.91(1쪽), fresh WASM 99.91(1쪽).
//! sinmyeong-taemyeongjo-ascii.hwp는 위 문서의 네 줄을 ASCII 94자로 바꾼 글자 폭 시험 문서이며 시각 측정 대상이 아니다.
//! 증거: mydocs/pr/assets/issue_673_sinmyeong_taemyeongjo/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;

const SCOPE: &str = "samples/docs673/water-dispenser-scope.hwp";
const ASCII: &str = "samples/docs673/sinmyeong-taemyeongjo-ascii.hwp";

fn open(path: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

/// 문서에서 빈칸을 뺀 글자들이 `text` 로 이어지는 첫 줄의 글자 원점 x.
fn at(core: &DocumentCore, text: &str) -> Vec<f64> {
    let want: Vec<char> = text.chars().collect();
    for page in 0..core.page_count() {
        let raw = core
            .get_page_text_layout_native(page)
            .expect("text-layout JSON");
        let layout: serde_json::Value = serde_json::from_str(&raw).expect("text-layout JSON 해석");
        let mut rows = std::collections::BTreeMap::<i64, Vec<(char, f64)>>::new();
        for run in layout["runs"].as_array().into_iter().flatten() {
            let (x, y) = (run["x"].as_f64().unwrap(), run["y"].as_f64().unwrap());
            let offsets = run["charX"].as_array().cloned().unwrap_or_default();
            for (ch, dx) in run["text"].as_str().unwrap().chars().zip(offsets) {
                if !ch.is_whitespace() {
                    rows.entry(y.round() as i64)
                        .or_default()
                        .push((ch, x + dx.as_f64().unwrap()));
                }
            }
        }
        for mut row in rows.into_values() {
            row.sort_by(|a, b| a.1.total_cmp(&b.1));
            if let Some(found) = row
                .windows(want.len())
                .find(|window| window.iter().zip(&want).all(|(cell, ch)| cell.0 == *ch))
            {
                return found.iter().map(|cell| cell.1).collect();
            }
        }
    }
    panic!("{text} 없음")
}

/// 줄 머리 `- ` 는 `-` 0.5em 과 빈칸 0.5em 이라 뒤 글자가 한글 한 자 폭만큼 뒤에서 시작한다.
#[test]
fn docs_673_text_after_a_leading_hyphen_starts_one_em_later() {
    let core = open(SCOPE);
    assert_eq!(core.page_count(), 8);
    let x = at(&core, "-미생물");
    let (gap, em) = (x[1] - x[0], x[2] - x[1]);
    assert!(
        (gap - em).abs() <= 0.5,
        "`-` 뒤 간격 {gap:.2}px, 한글 한 자 {em:.2}px"
    );
    let print = 144.6 - 127.3;
    assert!(
        (gap - print).abs() <= 2.0,
        "인쇄본 {print:.1}px, {gap:.2}px"
    );
}

/// 5쪽의 한점 리더가 앞의 하이픈을 기호 슬롯으로 끌어가면 첫 글자가 오른쪽으로 밀린다.
#[test]
fn docs_673_a_later_symbol_does_not_change_the_leading_hyphen_advance() {
    let core = open(SCOPE);
    let simple = at(&core, "-미생물");
    let dotted = at(&core, "-냉․온수기");
    let plain_gap = simple[1] - simple[0];
    let dotted_gap = dotted[1] - dotted[0];
    assert!(
        (dotted_gap - plain_gap).abs() <= 0.5,
        "기호 없는 줄 {plain_gap:.2}px, 한점 리더가 있는 줄 {dotted_gap:.2}px"
    );
}

/// 굵은 표지 날짜도 원 글꼴의 숫자 폭에 굵기 전진을 더한다. 기대 간격은 인쇄본의 두 `2` 원점 차이다.
#[test]
fn docs_673_bold_cover_date_uses_the_source_digit_advances() {
    let x = at(&open(SCOPE), "2007.2.");
    let (width, print) = (x[5] - x[0], 433.7 - 327.3);
    assert!(
        (width - print).abs() <= 2.0,
        "날짜 간격 {width:.2}px, 한글 인쇄본 {print:.2}px"
    );
}

/// 글자마다 시험 인쇄본 Type3 `/Widths`(1/1000em)대로 전진한다.
#[test]
fn docs_673_ascii_advances_match_the_print_widths() {
    let core = open(ASCII);
    let em = {
        let x = at(&core, "-미생물");
        x[2] - x[1]
    };
    for (text, widths) in [
        (
            "!\"#$%&'()*+,-./0123",
            &[
                500, 400, 710, 710, 1000, 1000, 400, 500, 500, 500, 1000, 400, 500, 400, 500, 710,
                710, 710,
            ][..],
        ),
        (
            "9:;<=>?@ABCDEFGHIJKLMNO",
            &[
                710, 500, 500, 500, 1000, 500, 710, 1000, 725, 798, 788, 846, 771, 692, 850, 847,
                374, 654, 769, 646, 961, 792,
            ],
        ),
        (
            "QRSTUVWXYZ[\\]^_`abcdefg",
            &[
                854, 753, 711, 671, 834, 742, 969, 768, 689, 683, 500, 500, 500, 500, 500, 400,
                648, 705, 607, 708, 605, 389,
            ],
        ),
        (
            "ijklmnopqrstuvwxyz{|}",
            &[
                372, 371, 703, 372, 1027, 748, 644, 706, 663, 500, 607, 451, 768, 607, 859, 644,
                698, 563, 500, 500,
            ],
        ),
    ] {
        let x = at(&core, text);
        for (index, (pair, want)) in x.windows(2).zip(widths).enumerate() {
            let got = (pair[1] - pair[0]) / em * 1000.0;
            assert!(
                (got - f64::from(*want)).abs() <= 12.0,
                "{:?} 전진 {got:.0}, 인쇄본 {want}",
                text.chars().nth(index)
            );
        }
    }
}
