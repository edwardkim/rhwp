//! 관계형 — [#10343] 짝 없는 하위 서로게이트의 `□` 는 그려지되 전진하지 않는다.
//! 주석 갱신 2026-12-17 13:20 KST(새 파일).
//!
//! 측정: 2026-12-17, `scripts/visual_sweep.py --silhouette-only` 96 DPI 전쪽,
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 실루엣). 공개 웹폰트와 그 환경을
//! Native·fresh WASM, 수정 전·후에 똑같이 공급했다.
//! 기준 `pdf/issue10343/sangju-form2-20155677-hancom2024.pdf`(한컴 2024 Print, 1쪽).
//! 전체 1쪽 = 한컴 1쪽 — 수정 후 Native 98.01, fresh WASM 98.00(전쪽 최저값도 같음).
//! 수정 전 Native 87.39, WASM 87.33.
//! 증거: `mydocs/pr/assets/issue_10343/{native,wasm,base-native,base-wasm}/`.
//!
//! 근거: 상주시 별지 제2호서식(HWP 5.0)의 `PARA_TEXT` 에는 짝 없는 코드 단위 `DFDA` 가 네 번
//! 나온다. 한컴 2020·2024 Print 는 그 자리에 `□` 를 그리고 다음 공백을 같은 x 에서 시작한다.
//! 상위 반쪽(`DB80`, 충주시 별지 제2호서식)은 전각만큼 전진하므로 둘을 코드 단위로 가른다.
//!
//! 반례 경계: 사용자가 입력한 실제 U+25A1 은 전각으로 전진한다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10343/sangju-form2-20155677.hwp";
const TOFU: char = '\u{25A1}';

fn open(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("open fixture")
}

fn sample() -> DocumentCore {
    open(&std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).expect("read fixture"))
}

/// 쪽의 글자 런을 원본 순서로 (문단, 글, x, 폭)으로 모은다.
fn runs(core: &DocumentCore) -> Vec<(usize, String, f64, f64)> {
    fn walk(node: &RenderNode, out: &mut Vec<(usize, String, f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if let Some(para) = run.para_index {
                out.push((para, run.text.clone(), node.bbox.x, node.bbox.width));
            }
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(
        &core.build_page_render_tree(0).expect("tree").root,
        &mut out,
    );
    out
}

/// 본문 문단별 짝 없는 서로게이트 (문단, 문자 위치, 코드 단위).
fn surrogates(core: &DocumentCore) -> Vec<(usize, usize, u16)> {
    core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .flat_map(|(index, para)| {
            para.unpaired_surrogates
                .iter()
                .map(move |&(position, unit)| (index, position, unit))
        })
        .collect()
}

#[test]
fn lone_low_surrogate_paints_a_box_without_advancing() {
    let core = sample();
    let runs = runs(&core);
    let boxes: Vec<usize> = (0..runs.len())
        .filter(|&index| runs[index].1.contains(TOFU))
        .collect();
    assert_eq!(boxes.len(), surrogates(&core).len(), "모든 □ 를 그린다");
    assert!(!boxes.is_empty());
    for index in boxes {
        let (para, text, x, width) = &runs[index];
        let (next_para, next_text, next_x, next_width) = &runs[index + 1];
        assert_eq!(text, "\u{25A1}", "□ 는 이웃 글과 다른 전진을 쓰는 독립 런");
        assert_eq!(para, next_para);
        // 한컴 2024 Print 도 □ 다음 공백 세 칸의 시작이 □ 와 같은 x 다.
        assert!(*width < 0.01 && (next_x - x).abs() < 0.01);
        assert!(next_text.starts_with("   ") && *next_width > 0.0);
    }
}

#[test]
fn surrogate_units_survive_edit_save_and_reopen() {
    let mut core = sample();
    let before = surrogates(&core);
    assert!(before
        .iter()
        .all(|(_, _, unit)| (0xDC00..0xE000).contains(unit)));
    let (para, position, _) = before[0];
    // 앞 글자를 넣으면 같은 문단의 기록도 한 칸 뒤로 간다.
    core.insert_text_native(0, para, 0, "가").expect("insert");
    let mut expected = before.clone();
    for item in expected.iter_mut().filter(|item| item.0 == para) {
        item.1 += 1;
    }
    assert_eq!(surrogates(&core), expected);

    let saved = open(&core.export_hwp_native().expect("save"));
    assert_eq!(
        surrogates(&saved),
        expected,
        "HWP 저장이 원래 코드 단위를 쓴다"
    );
    let text: Vec<char> = saved.document().sections[0].paragraphs[para]
        .text
        .chars()
        .collect();
    assert_eq!(text[position + 1], TOFU);

    // 지운 □ 의 기록은 남지 않는다.
    core.delete_text_native(0, para, position + 1, 1)
        .expect("delete");
    expected.retain(|item| !(item.0 == para && item.1 == position + 1));
    assert_eq!(surrogates(&core), expected);
}

#[test]
fn typed_white_square_keeps_its_full_advance() {
    let mut core = sample();
    let (para, position, _) = surrogates(&core)[0];
    core.insert_text_native(0, para, position, "\u{25A1}")
        .expect("insert");
    let mut painted = 0.0;
    for (owner, text, _, width) in runs(&core) {
        if owner == para && text.contains(TOFU) {
            painted += width;
        }
    }
    assert!(
        painted > 5.0,
        "실제 U+25A1 은 전각으로 전진한다 — 전진 합 {painted}"
    );
}
