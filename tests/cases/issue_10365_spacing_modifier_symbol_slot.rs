//! 관계형·고정형 — [#10365] 수정자 글자(U+02B0–02FF)는 기호 슬롯 글자이고, 기호 슬롯 한양신명조 HFT 는 원본 전진을 쓴다.
//! 주석 갱신 2026-12-16 04:19 KST(Asia/Seoul).
//! 측정 2026-12-16, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent(색상 경계 보정 전 2px
//! 내용 실루엣), 96dpi. Native 는 release-test `rhwp`, fresh WASM 은 `scripts/wasm-pack-locked.sh` 의 web 패키지
//! (통합 스택 head `4a2a4d99f5` 소스, 이 시험 파일만 다른 최종 head 와 바이너리 SHA-256 동일).
//! 합성 입력 `spacing_modifier_symbol_slot_run.hwpx` 1쪽(PDF 1쪽): Native 99.98, fresh WASM 99.94.
//! 1191000 142쪽: Native 99.97, fresh WASM 99.98. 1191000 전쪽 391쪽(PDF 391쪽): Native 최저 96.67(293쪽)·fresh WASM 최저 96.68(293쪽), 98% 미만은 293·344쪽(글꼴 예외).
//! 증거: `mydocs/pr/assets/issue_10345/`(전쪽 TSV).
//!
//! 근거(독립 한컴 Print, 합성 입력은 `samples/lang_slot/gen_lang_slot_probe.py` 로 생성):
//! - `samples/issue10365/spacing_modifier_hangul_slot.hwpx`(한글 슬롯만 한양신명조)와 기호 슬롯만
//!   한양신명조로 둔 같은 입력의 엔진 2020 Print: 기호 슬롯 입력에서만 `ʼ` 가 한양신명조로 그려진다.
//!   `pdf/issue10365/spacing_modifier_hangul_slot-2020.pdf` 의 `ʼ` 는 대체 글꼴 HCRDotum 이다.
//! - `samples/issue10365/spacing_modifier_symbol_slot_run.hwpx`(기호 슬롯 한양신명조, 10pt, 글자마다
//!   20개 연속): `pdf/issue10365/spacing_modifier_symbol_slot_run-2020.pdf`·`-2024.pdf` 에서 첫 글자
//!   원점부터 뒤 `가` 원점까지 ÷20 이 ʼ 0.1595 · ˆ 0.4120 · ː 0.2039 · ˜ 0.3838 · ˈ 0.1481 em 이다
//!   (두 엔진 같음, 11·14pt 재출력도 ±0.0015em 안).
//! - 1191000 「과학기술정책 역량 강화방안」 142쪽 엔진 2020 Print: `(` 285.48 → `ʼ` 289.08 → `0` 290.88pt
//!   (11pt). `ʼ` 의 전진이 `(` 보다 좁다.

use rhwp::{
    renderer::{
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        render_tree::{RenderNode, RenderNodeType},
    },
    DocumentCore,
};

/// (줄 y, 글자, 절대 x, 글자 크기)
fn glyphs(core: &DocumentCore, page: u32) -> Vec<(f64, char, f64, f64)> {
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
    let mut out = Vec::new();
    collect(&tree.root, &mut out);
    out
}

/// 같은 줄에서 `ch` 의 첫 출현 원점부터 그 뒤 다음 다른 글자 원점까지(em), 그 사이 `ch` 개수.
fn run_advance_em(glyphs: &[(f64, char, f64, f64)], ch: char) -> (f64, usize) {
    let first = glyphs.iter().position(|g| g.1 == ch).expect("시험 글자");
    let (y, _, x, size) = glyphs[first];
    let mut line: Vec<_> = glyphs
        .iter()
        .filter(|g| (g.0 - y).abs() < 1.0 && g.2 >= x - 0.01)
        .collect();
    line.sort_by(|a, b| a.2.total_cmp(&b.2));
    let count = line.iter().take_while(|g| g.1 == ch).count();
    let next = line[count].2;
    ((next - x) / size, count)
}

#[test]
fn symbol_slot_hft_modifier_letters_use_original_advance() {
    let bytes = include_bytes!("../../samples/issue10365/spacing_modifier_symbol_slot_run.hwpx");
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let glyphs = glyphs(&core, 0);
    for (ch, expected) in [
        ('\u{02BC}', 0.1595),
        ('\u{02C6}', 0.4120),
        ('\u{02D0}', 0.2039),
        ('\u{02DC}', 0.3838),
        ('\u{02C8}', 0.1481),
    ] {
        let (em, count) = run_advance_em(&glyphs, ch);
        assert_eq!(count, 20, "U+{:04X} 20개 연속", ch as u32);
        let per = em / count as f64;
        assert!(
            (per - expected).abs() < 0.002,
            "U+{:04X} 전진 {per:.4}em ≠ 한컴 {expected}em",
            ch as u32
        );
    }
}

#[test]
fn modifier_apostrophe_is_narrower_than_parenthesis_in_source_document() {
    let bytes = include_bytes!("../../samples/issue10345/1191000_science_policy_capacity.hwp");
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let glyphs = glyphs(&core, 141);
    let paren = glyphs
        .iter()
        .position(|g| {
            g.1 == '('
                && glyphs
                    .iter()
                    .any(|h| h.1 == '\u{02BC}' && (h.0 - g.0).abs() < 1.0 && h.2 > g.2)
        })
        .expect("( ʼ");
    let (y, _, paren_x, size) = glyphs[paren];
    let mut line: Vec<_> = glyphs
        .iter()
        .filter(|g| (g.0 - y).abs() < 1.0 && g.2 >= paren_x - 0.01)
        .collect();
    line.sort_by(|a, b| a.2.total_cmp(&b.2));
    assert_eq!(line[1].1, '\u{02BC}', "( 바로 뒤 ʼ");
    let paren_em = (line[1].2 - line[0].2) / size;
    let apostrophe_em = (line[2].2 - line[1].2) / size;
    assert!(
        apostrophe_em < paren_em && apostrophe_em < 0.25,
        "ʼ {apostrophe_em:.3}em 은 ( {paren_em:.3}em 보다 좁아야 함(한컴 0.16 < 0.33)"
    );
}
