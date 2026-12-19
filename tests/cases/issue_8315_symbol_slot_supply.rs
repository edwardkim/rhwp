//! 관계형: [#8315·#8136] 기호 슬롯 글자는 한컴 Print 가 고른 프로그램(슬롯 글꼴·대체 글꼴·HFT 기호 묶음)의 전진폭으로 잰다.
//! 주석 갱신: 2026-12-18T14:05:27+09:00.
//! 2026-12-18, 96 DPI, 독립 한컴 2020(11.0.0.9172)·2024(13.0.0.4225) Print와 2px raw 실루엣 전쪽 비교.
//! 표본 4종은 각 1쪽(Native / WASM):
//! - symbol-slot-gungsuh: 2020 99.48% / 99.48%, 2024 99.48% / 99.48%
//! - symbol-slot-hysinmyeongjo: 2020 99.96% / 99.96%, 2024 99.19% / 99.17%
//! - symbol-slot-hft-human-myeongjo: 2020 99.59% / 99.57%, 2024 98.91% / 98.80%
//! - symbol-slot-hft-hanyang-junggothic: 2020 99.12% / 98.99%, 2024 98.58% / 98.45%
//! - 독일법 `samples/issue8482/germany_law_ch3_resaved2020.hwp`(2020 Print, 11쪽): 7쪽 Native 99.72% /
//!   WASM 99.72%, 전쪽 최저 Native 99.01% / WASM 98.99%.
//!
//! 전 원본·두 경로의 전쪽 최저는 98.45%. 증거: mydocs/pr/assets/issue_8315/symbol-slot-supply/{native,wasm}/*_silhouette.tsv.
//!
//! 입력 `samples/issue8315/symbol-slot-*.hwpx` 는 `samples/lang_slot/gen_lang_slot_probe.py` 로 만든 합성
//! 문서다(한글 맑은 고딕 · 영문 Arial · 한자 바탕 · 일본어·기타 돋움 · 기호 슬롯만 문서마다 다름, 저장 줄 없음).
//! 문단마다 `XXXX 가X가` 를 적어, X 의 전진폭을 같은 줄 첫 `가` 의 전진폭으로 나눈 비율을 본다(절대 좌표가
//! 아니라 관계). 기대값은 정본 `pdf/issue8315/symbol-slot-*-2020.pdf`(한컴 2020 11.0.0.9172 Print)의 같은
//! 비율이다. `…-2024.pdf`(한컴 2024 13.0.0.4225 Print)도 0.02 안에서 같고, 2024 가 함초롬바탕으로 그리는
//! KS X 1001 밖의 그리스 글자(Ϊ ΰ)만 다르다.
//!
//! 보는 것:
//! - 궁서(TrueType): 글리프가 있으면 궁서 hmtx(그리스·№·㈠), 없으면 한컴바탕 hmtx(‐ ‖ ‴ ‼ ⁰ ₀ ℅).
//!   궁서에도 없고 한컴바탕도 그리지 않는 ⁇ ⁕ 는 Segoe UI Symbol hmtx.
//!   `is_symbol_slot_char` 에 새로 넣은 글자(‐ ‖ ⁰ ₀ ก ｢ ･ ｱ)는 기호 슬롯 글꼴, 일본어 슬롯으로 옮긴
//!   글자(㈱ ㊤ ㌁ ㏍)는 일본어 슬롯 글꼴을 따른다.
//! - HY신명조(TrueType): 그리스·† ⁴ № ™ ⅓ 은 자기 글리프 1em, 없는 글자는 한컴바탕 hmtx.
//! - 휴먼명조(HFT 선언): 같은 이름의 프로그램이 좁은 기호 묶음과 KS X 1001 의 그리스를 1em 으로 갖는다.
//!   그 밖의 그리스 글자(Ϊ ΰ)는 한컴바탕 hmtx 다.
//! - 한양중고딕(HFT): 넓은 기호 묶음(‐ ‖ † ‴ ‼ ₩ € ℀ ℅ ⅛)이 1em, 그리스는 바탕 hmtx.
//!
//! 수정 전에는 폭 표에 없는 글자가 반각(0.5em)·전각 추정으로 떨어졌다.

#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeMap;
use std::path::Path;

use rhwp::document_core::DocumentCore;

/// 문단 `XXXX 가X가` 마다 (X 전진폭 / 첫 `가` 전진폭, X 를 그린 run 의 첫 글꼴 이름).
fn probe(sample: &str) -> BTreeMap<u32, (f64, String)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let core =
        DocumentCore::from_bytes(&std::fs::read(&path).expect("정식 원본")).expect("문서 로드");
    let mut out = BTreeMap::new();
    for page in 0..core.page_count() {
        let raw = core
            .get_page_text_layout_native(page)
            .expect("text-layout JSON");
        let layout: serde_json::Value = serde_json::from_str(&raw).expect("text-layout JSON 해석");
        let mut lines: BTreeMap<i64, Vec<(f64, char, String)>> = BTreeMap::new();
        for run in layout["runs"].as_array().into_iter().flatten() {
            let face = run["fontFamily"]
                .as_str()
                .unwrap_or_default()
                .split(',')
                .next()
                .unwrap_or_default()
                .trim()
                .trim_matches(['\'', '"'])
                .to_string();
            let x0 = run["x"].as_f64().unwrap_or_default();
            let y = run["y"].as_f64().unwrap_or_default().round() as i64;
            let xs = run["charX"].as_array().cloned().unwrap_or_default();
            for (i, c) in run["text"].as_str().unwrap_or_default().chars().enumerate() {
                let dx = xs.get(i).and_then(|v| v.as_f64()).unwrap_or_default();
                lines.entry(y).or_default().push((x0 + dx, c, face.clone()));
            }
        }
        for mut chars in lines.into_values() {
            chars.sort_by(|a, b| a.0.total_cmp(&b.0));
            let text: String = chars.iter().map(|c| c.1).collect();
            let Some(code) = text.get(..4).and_then(|h| u32::from_str_radix(h, 16).ok()) else {
                continue;
            };
            let Some(i) = chars
                .iter()
                .skip(4)
                .position(|c| c.1 == '가')
                .map(|i| i + 4)
            else {
                continue;
            };
            if i + 2 < chars.len() {
                let hangul = chars[i + 1].0 - chars[i].0;
                let symbol = chars[i + 2].0 - chars[i + 1].0;
                out.insert(code, (symbol / hangul, chars[i + 1].2.clone()));
            }
        }
    }
    out
}

fn assert_ratios(sample: &str, cases: &[(u32, f64)]) {
    let got = probe(sample);
    for &(code, want) in cases {
        let (ratio, _) = got.get(&code).unwrap_or_else(|| {
            panic!("{sample} {code:04X} 문단을 찾지 못했다 — 검사 대상 0건은 통과 증거가 아니다")
        });
        assert!(
            (ratio - want).abs() <= 0.03,
            "{sample} {code:04X} {} 전진폭 비율 {ratio:.3} ≠ 한컴 Print {want:.3}",
            char::from_u32(code).unwrap()
        );
    }
}

fn assert_faces(sample: &str, codes: &[u32], want: &str) {
    let got = probe(sample);
    for code in codes {
        let (_, face) = got.get(code).unwrap_or_else(|| {
            panic!("{sample} {code:04X} 문단을 찾지 못했다 — 검사 대상 0건은 통과 증거가 아니다")
        });
        assert_eq!(face, want, "{sample} {code:04X}");
    }
}

const GUNGSUH: &str = "samples/issue8315/symbol-slot-gungsuh.hwpx";
const HY_SINMYEONGJO: &str = "samples/issue8315/symbol-slot-hysinmyeongjo.hwpx";
const HUMAN_MYEONGJO_HFT: &str = "samples/issue8315/symbol-slot-hft-human-myeongjo.hwpx";
const HANYANG_JUNGGOTHIC_HFT: &str = "samples/issue8315/symbol-slot-hft-hanyang-junggothic.hwpx";

#[test]
fn newly_classified_characters_follow_the_symbol_and_japanese_slot_faces() {
    assert_faces(
        GUNGSUH,
        &[
            0x2010, 0x2016, 0x2034, 0x203C, 0x2070, 0x2080, 0x2100, 0x2155, 0x3220, 0x33E0, 0xFE33,
            0xFF62, 0xFF65, 0xFF71, 0x0E01,
        ],
        "궁서",
    );
    assert_faces(GUNGSUH, &[0x3231, 0x32A4, 0x3301, 0x33CD], "돋움");
}

#[test]
fn truetype_symbol_face_uses_its_own_advance_or_the_haansoft_batang_fallback() {
    // 궁서에 글리프가 있는 글자: 궁서 hmtx.
    assert_ratios(
        GUNGSUH,
        &[
            (0x0391, 0.711),
            (0x03C9, 0.783),
            (0x0416, 1.012),
            (0x044F, 0.663),
            (0x2020, 0.566),
            (0x2074, 1.012),
            (0x20A9, 0.738),
            (0x20AC, 0.702),
            (0x2116, 0.964),
            (0x2122, 1.012),
            (0x2153, 1.012),
            (0x215B, 0.488),
            (0x3200, 1.012),
            (0x3260, 1.012),
            (0x3380, 1.012),
        ],
    );
    // 궁서에 없는 글자: 한컴바탕 hmtx.
    assert_ratios(
        GUNGSUH,
        &[
            (0x2010, 0.265),
            (0x2016, 0.337),
            (0x2034, 0.554),
            (0x203C, 0.602),
            (0x2070, 0.470),
            (0x2080, 0.470),
            (0x2100, 1.012),
            (0x2105, 0.819),
            (0x2155, 1.012),
            (0x3220, 1.012),
            (0x33E0, 0.988),
            (0xFF62, 0.488),
            (0xFF65, 0.488),
            (0xFF71, 0.488),
        ],
    );
    // 궁서에도 한컴바탕에도 맡기지 않고 Segoe UI Symbol 이 그리는 글자(정본 PDF 의 글꼴 이름).
    assert_ratios(GUNGSUH, &[(0x2047, 0.843), (0x2055, 0.687)]);
    // 궁서에 글리프가 있는 KS X 1001 밖의 그리스 글자는 궁서 hmtx.
    assert_ratios(GUNGSUH, &[(0x03AA, 0.590), (0x03B0, 0.619)]);
}

#[test]
fn hy_sinmyeongjo_symbols_are_fullwidth_where_the_font_has_them() {
    assert_ratios(
        HY_SINMYEONGJO,
        &[
            (0x0391, 1.012),
            (0x03C9, 1.012),
            (0x2020, 1.012),
            (0x2074, 1.012),
            (0x2105, 1.012),
            (0x2116, 1.012),
            (0x2122, 1.012),
            (0x2153, 1.012),
            (0x215B, 0.988),
        ],
    );
    // HY신명조에 없는 글자: 한컴바탕 hmtx.
    assert_ratios(
        HY_SINMYEONGJO,
        &[
            (0x2010, 0.265),
            (0x2016, 0.337),
            (0x2034, 0.554),
            (0x203C, 0.446),
            (0x2070, 0.470),
            (0x2080, 0.470),
            (0x20A9, 0.786),
            (0x20AC, 0.667),
        ],
    );
    // KS X 1001 밖의 그리스 글자는 한컴바탕, 한컴바탕이 그리지 않는 글자는 함초롬바탕 hmtx.
    assert_ratios(
        HY_SINMYEONGJO,
        &[
            (0x03AA, 0.373),
            (0x03B0, 0.524),
            (0x2047, 0.880),
            (0x2055, 0.566),
        ],
    );
}

#[test]
fn human_myeongjo_declared_as_hft_uses_its_symbol_program() {
    assert_ratios(
        HUMAN_MYEONGJO_HFT,
        &[
            (0x0391, 1.012),
            (0x03C9, 1.012),
            (0x2020, 1.012),
            (0x2074, 1.012),
            (0x2116, 1.012),
            (0x2122, 1.012),
            (0x2153, 1.012),
            (0x215B, 0.988),
            (0x3200, 1.012),
            (0x3380, 1.012),
        ],
    );
    // 좁은 묶음 밖의 글자: 한컴바탕 hmtx.
    assert_ratios(
        HUMAN_MYEONGJO_HFT,
        &[
            (0x2010, 0.265),
            (0x2016, 0.337),
            (0x2034, 0.554),
            (0x203C, 0.446),
            (0x2070, 0.470),
            (0x20A9, 0.786),
            (0x20AC, 0.667),
        ],
    );
    // 반례: 그리스 블록이어도 KS X 1001 밖의 글자(Ϊ ΰ)는 제 글리프가 아니라 한컴바탕 hmtx 다.
    assert_ratios(HUMAN_MYEONGJO_HFT, &[(0x03AA, 0.373), (0x03B0, 0.524)]);
    // 한컴바탕에 글리프가 있어도 쓰이지 않는 글자는 함초롬바탕 hmtx.
    assert_ratios(HUMAN_MYEONGJO_HFT, &[(0x2047, 0.892), (0x2055, 0.566)]);
}

#[test]
fn hanyang_junggothic_hft_wide_symbol_set_is_fullwidth() {
    assert_ratios(
        HANYANG_JUNGGOTHIC_HFT,
        &[
            (0x2010, 1.012),
            (0x2016, 1.012),
            (0x2020, 1.012),
            (0x2034, 1.012),
            (0x203C, 1.012),
            (0x2074, 1.012),
            (0x20A9, 0.988),
            (0x20AC, 0.988),
            (0x2100, 1.012),
            (0x2105, 1.012),
            (0x2116, 1.012),
            (0x215B, 0.988),
            (0x3200, 1.012),
        ],
    );
    // 넓은 묶음에 없는 글자: 그리스는 바탕, 윗첨자·아래첨자는 한컴바탕, 반각 가타카나는 반각.
    assert_ratios(
        HANYANG_JUNGGOTHIC_HFT,
        &[
            (0x0391, 0.759),
            (0x03C9, 0.627),
            (0x2070, 0.470),
            (0x2080, 0.470),
            (0xFF62, 0.488),
            (0xFF71, 0.488),
        ],
    );
    // KS X 1001 밖의 그리스 글자도 바탕, Segoe UI Symbol 이 그리는 글자는 그 hmtx.
    assert_ratios(
        HANYANG_JUNGGOTHIC_HFT,
        &[
            (0x03AA, 0.373),
            (0x03B0, 0.476),
            (0x2047, 0.843),
            (0x2055, 0.687),
        ],
    );
}

/// 반례: 기호 슬롯으로 옮긴 `｢` 가 각주 번호의 글꼴까지 바꾸면 안 된다.
///
/// 각주 번호 자리표는 중립 문자여서 같은 런의 첫 비한글 글자 언어를 물려받는다. 독일법 7쪽 각주
/// 「16) 여기에서 … ｢현실로 존재하는 것(reale Gegebenheiten)｣」 은 `｢` 가 영문보다 앞에 있어, `｢` 를
/// 기호 슬롯으로 옮기자 숫자 번호가 기호 슬롯 글꼴(한양신명조)로 그려졌다. 한컴 2020 Print 는 번호를
/// 영문 슬롯 글꼴로 그린다(숫자 전진 0.62em, 기호 슬롯 글꼴이면 0.5em).
#[test]
fn a_numeric_note_number_does_not_inherit_the_symbol_slot_from_a_later_bracket() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue8482/germany_law_ch3_resaved2020.hwp");
    let core =
        DocumentCore::from_bytes(&std::fs::read(&path).expect("정식 원본")).expect("문서 로드");
    let raw = core
        .get_page_text_layout_native(6)
        .expect("text-layout JSON");
    let layout: serde_json::Value = serde_json::from_str(&raw).expect("text-layout JSON 해석");
    let face = |run: &serde_json::Value| {
        run["fontFamily"]
            .as_str()
            .unwrap_or_default()
            .split(',')
            .next()
            .unwrap_or_default()
            .trim()
            .trim_matches(['\'', '"'])
            .to_string()
    };
    let runs = layout["runs"].as_array().expect("runs");
    let find = |pick: &dyn Fn(&serde_json::Value) -> bool, what: &str| {
        runs.iter()
            .find(|run| pick(run))
            .map(face)
            .unwrap_or_else(|| panic!("7쪽에서 {what} 런을 찾지 못했다"))
    };
    let number = find(
        &|run| run["displayText"].as_str() == Some("16)"),
        "각주 번호 16)",
    );
    let latin = find(
        &|run| {
            run["text"]
                .as_str()
                .is_some_and(|text| text.contains("Gegebenheiten"))
        },
        "영문 Gegebenheiten",
    );
    let bracket = find(
        &|run| {
            run["text"]
                .as_str()
                .is_some_and(|text| text.starts_with('｢'))
        },
        "반각 낫표",
    );
    assert_ne!(
        latin, bracket,
        "영문 슬롯과 기호 슬롯 글꼴이 같으면 이 검사는 구분하지 못한다"
    );
    assert_eq!(number, latin, "숫자 각주 번호는 영문 슬롯 글꼴을 쓴다");
}
