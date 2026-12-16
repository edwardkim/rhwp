//! 관계형 — [#10371] 기호 슬롯 한양신명조(HFT) `∘`·`∙` 전진은 조판 세대를 따른다.
//! 주석 갱신 2026-12-17 03:16 KST(Asia/Seoul).
//! 한/글 2007 HWP5 반례는 농업직업교육 보고서의 Native 및 fresh WASM Print에서 검증한다.
//! 농업직업교육 보고서 476쪽의 기호와 다음 글자 원점 간격은 9.5pt × 장평 96% × 자간 93%다.
//! 측정 2026-12-16, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent(색상 경계 보정 전 2px
//! 내용 실루엣), 96dpi. Native 는 release-test `rhwp`, fresh WASM 은 `scripts/wasm-pack-locked.sh` 의 web 패키지
//! (통합 스택 head `4a2a4d99f5` 소스, 이 시험 파일만 다른 최종 head 와 바이너리 SHA-256 동일).
//! 1191000 143쪽: Native 99.91, fresh WASM 99.92. 1191000 전쪽 391쪽(PDF 391쪽): Native 최저 96.67(293쪽)·fresh WASM 최저 96.68(293쪽), 98% 미만은 293·344쪽(글꼴 예외).
//! SO-SUEOP.hwp 26쪽: Native 98.61, fresh WASM 97.95. 전쪽 46쪽(PDF 46쪽) Native 최저 94.89·WASM 최저 94.97(45쪽),
//! 98% 미만 17·23·26·27·43~46쪽은 HWP3 HFT 글꼴 모양·굵기 차이(글꼴 예외, 배치 일치).
//! 증거: `mydocs/pr/assets/issue_10345/`(전쪽 TSV).
//!
//! 근거: 공식 한컴 2020 Print(Hwp 11.0.0.9172)는 두 글자를 Haansoft Batang 으로 그리고 그
//! hmtx 512/1024 만큼 전진한다. 1191000 143쪽 `∙`(9pt) 원점에서 다음 글자 원점까지 4.56pt,
//! 로드맵 연구 44쪽 `∘` 의 엔진 2020 재출력도 Haansoft Batang 반각이다(전쪽 최저 80.87% 라 시험 원본으로
//! 쓰지 않음, 같은 판정 경로).
//! 한컴 2022·2024 Print 는 원본 HFT 프로그램으로 1em 을 전진한다(평가결과서 2022, mode4 2024).
//! 반례: HWP3 원본(SO-SUEOP)의 HFT 슬롯은 한컴 2020 Print 도 1em 이다.

use rhwp::document_core::DocumentCore;

fn attr(tag: &str, name: &str) -> Option<f64> {
    let tag = format!(" {tag}");
    let key = format!(" {name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag[start..].find('"')? + start;
    tag[start..end].parse().ok()
}

/// 쪽의 첫 `marker` 원점에서 같은 줄 다음 글자 원점까지(px, 다음 글자 크기 px).
fn marker_to_next(core: &DocumentCore, page: u32, marker: char) -> (f64, f64) {
    let svg = core.render_page_svg_native(page).expect("SVG");
    let texts: Vec<(f64, f64, Option<f64>, String)> = svg
        .split("<text ")
        .skip(1)
        .filter_map(|tag| {
            let head = &tag[..tag.find('>')?];
            let body = tag[tag.find('>')? + 1..tag.find("</text>")?].to_string();
            let size = attr(head, "font-size");
            let (x, y) = match (attr(head, "x"), attr(head, "y")) {
                (Some(x), Some(y)) => (x, y),
                // 장평이 있는 글자는 `transform="translate(x,y) scale(..)"` 로 놓인다.
                _ => {
                    let start = head.find("translate(")? + "translate(".len();
                    let end = head[start..].find(')')? + start;
                    let (x, y) = head[start..end].split_once(',')?;
                    (x.trim().parse().ok()?, y.trim().parse().ok()?)
                }
            };
            Some((x, y, size, body))
        })
        .collect();
    let index = texts
        .iter()
        .position(|(_, _, _, body)| body.starts_with(marker))
        .unwrap_or_else(|| panic!("{marker} 가 쪽에 있어야 함"));
    let (x, y, _, _) = &texts[index];
    let (next_x, _, size, _) = texts[index + 1..]
        .iter()
        .find(|(nx, ny, _, _)| (ny - y).abs() < 0.5 && nx > x)
        .expect("같은 줄 다음 글자");
    (next_x - x, size.expect("다음 글자 크기"))
}

#[test]
fn round_markers_use_half_width_in_2020_generation_and_full_cell_in_2024() {
    let bytes = include_bytes!("../../samples/issue10345/1191000_science_policy_capacity.hwp");
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    // 1191000 143쪽 `∙` 원점→다음 글자 원점: 한컴 2020 Print 4.56pt(뒤 공백 없음).
    let (legacy, size) = marker_to_next(&core, 142, '\u{2219}');
    let print_px = 4.56 * 96.0 / 72.0;
    assert!(
        (legacy - print_px).abs() < 0.3,
        "2020 세대 ∙→다음 글자 {legacy:.2}px ≠ 한컴 2020 Print {print_px:.2}px"
    );
    core.set_hangul2024_compat(true);
    let (modern, _) = marker_to_next(&core, 142, '\u{2219}');
    assert!(
        (modern - legacy) / size > 0.4,
        "2024 세대는 원본 칸 1em 이라 반 em 가까이 넓어야 함({legacy:.2}→{modern:.2}px)"
    );
}

#[test]
fn hwp3_source_round_marker_keeps_full_cell_in_2020_generation() {
    // 반례: HWP3 원본의 HFT 슬롯은 한컴 2020 도 원본 프로그램(이름 없는 Type3)으로 그린다.
    // `pdf/issue10371/SO-SUEOP-hwp3-hancom2020.pdf` 26쪽 `적∙심` 원점 226.08·234.00·241.92pt:
    // `∙` 전진이 앞 한글과 같은 칸이다.
    let bytes = include_bytes!("../../samples/SO-SUEOP.hwp");
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let svg = core.render_page_svg_native(25).expect("26쪽 SVG");
    let origins: Vec<(f64, f64, String)> = svg
        .split("<text ")
        .skip(1)
        .filter_map(|tag| {
            let head = &tag[..tag.find('>')?];
            let body = tag[tag.find('>')? + 1..tag.find("</text>")?].to_string();
            let start = head.find("translate(").map(|i| i + "translate(".len());
            let (x, y) = match start {
                Some(start) => {
                    let end = head[start..].find(')')? + start;
                    let (x, y) = head[start..end].split_once(',')?;
                    (x.trim().parse().ok()?, y.trim().parse().ok()?)
                }
                None => (attr(head, "x")?, attr(head, "y")?),
            };
            Some((x, y, body))
        })
        .collect();
    let i = origins
        .iter()
        .position(|(_, _, body)| body == "∙")
        .expect("26쪽 ∙");
    let (prev, mark, next) = (&origins[i - 1], &origins[i], &origins[i + 1]);
    assert_eq!(
        (prev.2.as_str(), next.2.as_str()),
        ("적", "심"),
        "Print 와 같은 글자 이웃"
    );
    let before = mark.0 - prev.0;
    let after = next.0 - mark.0;
    // 장평 90%·자간이 있어도 앞 한글 전진과 같은 칸이다(Print 7.92pt = 7.92pt).
    assert!(
        (after - before).abs() < 0.3,
        "HWP3 원본 ∙ 전진 {after:.2}px ≠ 앞 한글 전진 {before:.2}px"
    );
}

#[test]
fn hwp2007_symbol_slot_round_marker_retains_its_full_cell_with_tracking() {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9833/agri_vocational_education_report.hwp");
    let bytes = std::fs::read(input).expect("농업직업교육 보고서");
    let core = DocumentCore::from_bytes(&bytes).expect("HWP5");
    let (advance, _) = marker_to_next(&core, 475, '\u{2219}');
    let full_cell = 9.5 * 96.0 / 72.0 * 0.96 * 0.93;
    assert!(
        (advance - full_cell).abs() < 0.35,
        "한/글 2007 기호에서 뒤 글자까지 {advance:.2}px, 원본 한 칸 {full_cell:.2}px"
    );
}
