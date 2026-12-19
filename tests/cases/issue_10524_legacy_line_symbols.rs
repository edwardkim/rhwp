//! 고정형. 5.0.1.6 미만 HWP 본문의 한컴 BMP 선문자(U+A811~A81B)가 그린 괘선 글자 수를 한컴 2020 저장본의 평면 15 글자 수와, 현대 버전 반례의 원문 보존을 대조한다.
//! 주석 작성: 2026-12-19 07:30 KST.
//! 측정: 2026-12-19, source 1f3318fde9(base devel 11078aa600), `scripts/visual_sweep.py --silhouette-only --dpi 96`
//! 의 `silhouette_raw_match_percent`(4열), 기준 한/글 2020(11.0.0.9172) Print PDF, 글꼴 KoPub·사용자 글꼴 폴더 공급.
//! - `samples/issue10506/teacher-eval-survey-table-p19.hwp`(5.0.0.4, 3쪽, 기준
//!   `pdf/issue10506/teacher-eval-survey-table-p19-hancom2020.pdf`, 시험은 1쪽 선문자 1,310자): 1쪽 Native 100.00% /
//!   fresh WASM 100.00%(수정 전 Native 99.95%), 전쪽 최저 Native 99.10% / WASM 99.10%.
//! - 원본 40쪽 `teacher-eval-survey-full40.hwp`: 선문자가 있는 19~26·29~35쪽 Native 99.98~100.00% / WASM 100.00%
//!   (수정 전 Native 99.88~99.97%). 98% 미만 2·38쪽(Native 95.69·96.55)과 WASM 11·12쪽은 수정 전과 같은 값이며
//!   #10506 의 글꼴 공급·#10507·#10515 범위다.
//! - 반례 `samples/issue5140-version-boundary/legacy-symbols-v5.0.1.{5,6}.hwp`: Native 100.00% / 99.70%,
//!   WASM 100.00% / 99.67%.
//!
//! 기대 개수는 구현이 아니라 한컴 2020 SaveAs HWPX 본문의 `U+F08xx` 개수다. 수정 전 실패 근거와 TSV·PNG 는
//! `mydocs/pr/assets/issue_10524/`.

use rhwp::DocumentCore;

const TABLE_P19: &str = "samples/issue10506/teacher-eval-survey-table-p19.hwp";

/// 한컴 2020(11.0.0.9172) SaveAs HWPX 의 본문 글자 수와 Print 글리프(HBATANG `uF08xx`)에서 얻은
/// (원본 BMP 표기, 평면 15, 같은 모양의 box drawing, 개수). Print 1쪽의 해당 글리프는 1,310개다.
const HANCOM_LINE_SET: [(char, char, char, usize); 11] = [
    ('\u{A811}', '\u{F0811}', '┌', 1),
    ('\u{A812}', '\u{F0812}', '┬', 2),
    ('\u{A813}', '\u{F0813}', '┐', 1),
    ('\u{A814}', '\u{F0814}', '├', 15),
    ('\u{A815}', '\u{F0815}', '┼', 30),
    ('\u{A816}', '\u{F0816}', '┤', 15),
    ('\u{A817}', '\u{F0817}', '└', 1),
    ('\u{A818}', '\u{F0818}', '┴', 2),
    ('\u{A819}', '\u{F0819}', '┘', 1),
    ('\u{A81A}', '\u{F081A}', '─', 986),
    ('\u{A81B}', '\u{F081B}', '│', 256),
];

fn load(path: &str) -> DocumentCore {
    let bytes = std::fs::read(path).expect(path);
    DocumentCore::from_bytes(&bytes).expect(path)
}

/// SVG 의 `<text>` 한 글자 요소만 센다.
fn svg_glyph_counts(svg: &str) -> std::collections::HashMap<char, usize> {
    let mut counts = std::collections::HashMap::new();
    for chunk in svg.split("<text ").skip(1) {
        let Some(open) = chunk.find('>') else {
            continue;
        };
        let body = &chunk[open + 1..chunk.find("</text").unwrap_or(chunk.len())];
        let mut chars = body.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            *counts.entry(ch).or_insert(0) += 1;
        }
    }
    counts
}

#[test]
fn legacy_hancom_line_set_paints_box_drawing_not_syloti_nagri() {
    let core = load(TABLE_P19);
    let version = &core.document().header.version;
    assert!(
        (
            version.major,
            version.minor,
            version.build,
            version.revision
        ) < (5, 0, 1, 6),
        "5.0.1.6 미만 저장본이어야 한다: {version:?}"
    );
    let svg = core.render_page_svg_native(0).expect("1쪽 SVG");
    let counts = svg_glyph_counts(&svg);
    for (raw, plane15, rule, expected) in HANCOM_LINE_SET {
        assert_eq!(
            counts.get(&raw).copied().unwrap_or(0),
            0,
            "U+{:04X} 를 실로티 나그리 글자로 그리면 안 된다",
            raw as u32
        );
        assert_eq!(
            counts.get(&plane15).copied().unwrap_or(0),
            0,
            "U+{:05X} 원 PUA 를 공개 글꼴로 그리면 두부가 된다",
            plane15 as u32
        );
        assert_eq!(
            counts.get(&rule).copied().unwrap_or(0),
            expected,
            "{rule}(U+{:04X}) 개수는 한컴 2020 저장본 U+{:05X} 개수와 같다",
            raw as u32,
            plane15 as u32
        );
    }
}

#[test]
fn legacy_hancom_line_set_is_saved_as_plane15_pua() {
    let core = load(TABLE_P19);
    for bytes in [
        core.export_hwpx_native().expect("HWPX"),
        core.export_hwp_native().expect("HWP"),
    ] {
        // 다시 연 HWPX·HWP 의 1쪽도 같은 괘선이어야 한다. 원본 BMP 표기로 저장했다면
        // 현대 버전으로 다시 열 때 실로티 나그리 글자가 된다.
        let reopened = DocumentCore::from_bytes(&bytes).expect("다시 열기");
        let counts = svg_glyph_counts(&reopened.render_page_svg_native(0).expect("1쪽 SVG"));
        for (raw, _, rule, expected) in HANCOM_LINE_SET {
            assert_eq!(
                counts.get(&raw).copied().unwrap_or(0),
                0,
                "U+{:04X}",
                raw as u32
            );
            assert_eq!(counts.get(&rule).copied().unwrap_or(0), expected, "{rule}");
        }
    }
}

#[test]
fn modern_body_keeps_syloti_nagri_and_legacy_body_converts_typed_line_set() {
    // 반례: 5.0.1.6 이상 본문의 U+A8xx 는 실로티 나그리 원문이다(#5140·#9322 한컴 대조).
    let typed: String = HANCOM_LINE_SET.iter().map(|(raw, ..)| *raw).collect();
    for revision in [5, 6] {
        let name =
            format!("samples/issue5140-version-boundary/legacy-symbols-v5.0.1.{revision}.hwp");
        let mut core = load(&name);
        core.insert_text_native(0, 1, 0, &typed).expect("입력");
        let expected: String = HANCOM_LINE_SET
            .iter()
            .map(|(raw, plane15, ..)| if revision == 5 { *plane15 } else { *raw })
            .collect();
        let reopened =
            DocumentCore::from_bytes(&core.export_hwpx_native().expect("HWPX")).expect("다시 열기");
        let text = &reopened.document().sections[0].paragraphs[1].text;
        assert!(
            text.starts_with(&expected),
            "{name}: {:?}",
            text.chars().take(12).collect::<String>()
        );
    }
}
