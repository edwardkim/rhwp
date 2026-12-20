//! 관계형 — [#10359] 반각 사각형 `￭`(U+FFED)는 기호 슬롯 글자이고, 원본 칸 1em 은 2024 조판 세대의 기호 슬롯 한양신명조에서만 쓴다.
//! 주석 갱신 2026-12-16 04:19 KST(Asia/Seoul).
//! 측정 2026-12-16, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent(색상 경계 보정 전 2px
//! 내용 실루엣), 96dpi. Native 는 release-test `rhwp`, fresh WASM 은 `scripts/wasm-pack-locked.sh` 의 web 패키지
//! (통합 스택 head `4a2a4d99f5` 소스, 이 시험 파일만 다른 최종 head 와 바이너리 SHA-256 동일).
//! #9217 표본 10·14쪽: Native 100.00·100.00, fresh WASM 100.00·100.00. 전쪽 14쪽(PDF 14쪽) Native 최저 97.73·WASM 최저 97.86(7쪽, 글꼴 예외).
//! 1191000 123쪽: Native 100.00, fresh WASM 100.00. 1191000 전쪽 391쪽(PDF 391쪽): Native 최저 96.67(293쪽)·fresh WASM 최저 96.68(293쪽), 98% 미만은 293·344쪽(글꼴 예외).
//! 증거: `mydocs/pr/assets/issue_10345/`(전쪽 TSV).
//!
//! 근거(독립 한컴 Print, 같은 문서를 엔진별로 출력):
//! - `samples/issue9217/research-task-order-toc-shadow.hwp`(한컴 2010 저장, `￭` 둘레 한글 슬롯
//!   휴먼명조·기호 슬롯 한양신명조): 엔진 2020(Hwp 11.0.0.9172)은 `￭` 를 Haansoft Batang 대체로
//!   반각에 그리고(10쪽 `￭`→「과」 14.17pt @ 14pt, 공백 포함), 엔진 2024 는 한양신명조 HFT 로
//!   1em 에 그린다(같은 간격 21.13pt). 엔진 2020 출력은 `pdf/issue10359/research-task-order-toc-shadow-hancom2020.pdf`,
//!   2024 출력은 `pdf/issue9217/research-task-order-toc-shadow-2024.pdf`. 기존 `pdf/issue9217/…-2020.pdf` 는
//!   `Creator: Hwp 2022` 출력이라 2020 근거가 아니다.
//! - 1191000 「과학기술정책 역량 강화방안」 123쪽(기호 슬롯 바탕, 자간 -8%): 엔진 2020 은 바탕에
//!   없는 글리프라 반각으로 그린다(`￭`→「국」 10.14pt @ 11pt).

use rhwp::{
    renderer::{
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        render_tree::{RenderNode, RenderNodeType},
    },
    DocumentCore,
};

/// 쪽의 첫 `￭` 글자 원점에서 같은 줄의 다음 비공백 글자 원점까지의 거리를 글자 크기(em)로 나눈 값.
fn square_to_next_em(core: &DocumentCore, page: u32) -> f64 {
    // (줄 y, 글자, 절대 x, 글자 크기)
    fn collect(node: &RenderNode, out: &mut Vec<(f64, char, f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            let positions = run.layout_positions.clone().unwrap_or_else(|| {
                EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style)
            });
            for (ch, x) in run.text.chars().zip(positions) {
                out.push((node.bbox.y, ch, node.bbox.x + x, run.style.font_size));
            }
        }
        for child in &node.children {
            collect(child, out);
        }
    }
    let tree = core.build_page_render_tree(page).unwrap();
    let mut glyphs = Vec::new();
    collect(&tree.root, &mut glyphs);
    let &(y, _, x, size) = glyphs
        .iter()
        .find(|glyph| glyph.1 == '\u{FFED}')
        .expect("￭ 글머리");
    let next = glyphs
        .iter()
        .filter(|glyph| (glyph.0 - y).abs() < 1.0 && glyph.2 > x + 0.01 && !glyph.1.is_whitespace())
        .map(|glyph| glyph.2)
        .fold(f64::INFINITY, f64::min);
    assert!(next.is_finite(), "￭ 뒤 글자");
    (next - x) / size
}

#[test]
fn halfwidth_square_uses_full_cell_only_in_2024_generation() {
    let bytes = include_bytes!("../../samples/issue9217/research-task-order-toc-shadow.hwp");
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    // 엔진 2020: `￭`(0.5em) + 공백(0.5em).
    let default_em = square_to_next_em(&core, 9);
    core.set_hangul2024_compat(true);
    // 엔진 2024: 기호 슬롯 한양신명조 HFT `￭`(1em) + 공백(0.5em).
    let hangul2024_em = square_to_next_em(&core, 9);
    assert!(
        (default_em - 1.0).abs() < 0.05,
        "2020 세대 ￭+공백 = 1em 이어야 함: {default_em}"
    );
    assert!(
        (hangul2024_em - default_em - 0.5).abs() < 0.05,
        "2024 세대는 ￭ 가 반 em 더 넓음: {hangul2024_em} vs {default_em}"
    );
}

#[test]
fn halfwidth_square_missing_in_symbol_face_stays_halfwidth() {
    let bytes = include_bytes!("../../samples/issue10345/1191000_science_policy_capacity.hwp");
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    for compat in [false, true] {
        core.set_hangul2024_compat(compat);
        // 기호 슬롯 바탕·자간 -8%: (0.5 - 0.08) + (0.5 - 0.08) = 0.84em 이상, 전각이면 1.34em.
        let em = square_to_next_em(&core, 122);
        assert!(
            (0.8..1.0).contains(&em),
            "기호 슬롯 바탕의 ￭ 는 반각(compat2024={compat}): {em}"
        );
    }
}
