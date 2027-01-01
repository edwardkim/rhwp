//! 관계형 검사. 안건 제목의 원문 순서와 글꼴 프로그램에 따른 굵기별 전진폭 비교.
//! 재검증 2026-12-28T12:10:42+09:00. 직전 파일 커밋 857c515dd9 (2026-12-23T15:57:50+00:00).
//! 통합본 2649a20412d에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! kmcc-meeting-34-2026 3쪽 · Native 98.84119%, fresh WASM 98.65023%.
//! 2쪽의 제목 순서는 유지되며 대체된 글꼴의 획과 간격 차이가 남는다.
//! 원문 TSV와 비교 이미지:
//! https://github.com/seo-rii/rhwp/tree/bed32746ca11f13bb05b39e923869b5fcfd621c0/mydocs/pr/assets/issue_536/review-20261228/extra
//! 신축 대괄호 보정 뒤의 인쇄 대조는 #10962 본문에서 별도로 추적한다.
//!
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T05:30:32+09:00 (58147772a3b6fc573f2402ec5b2f9a51f6ba69f2).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `kmcc-meeting-34-2026.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 2쪽 Native 98.88379% / fresh WASM 99.67731%.
//! 전 3쪽 최저 Native 98.84114% / fresh WASM 99.55042%.
//! 당시 근거 `58147772a3b:mydocs/pr/assets/institution-085/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/kmcc-meeting-34-2026/`.
//! 시각 수치는 원본의 결과다. 원본 HFT 프로그램을 지정한 조건은 별도 전진폭 대조다.
//! 관계형 검사. 같은 안건 제목에서 대체 인쇄와 원본 HFT의 굵기 간격을 구별한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    model::style::NativeFontProgram,
    renderer::{
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        render_tree::{RenderNode, RenderNodeType},
    },
    DocumentCore,
};

fn check_title(core: &DocumentCore, original_program: bool) {
    let (index, title) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find(|(_, p)| p.text.contains("상품판매형 방송채널사용사업"))
        .expect("변경승인 심사 안건");
    let tree = core.build_page_render_tree(1).unwrap();
    let mut seen = String::new();
    let mut stack: Vec<&RenderNode> = vec![&tree.root];
    while let Some(node) = stack.pop() {
        stack.extend(node.children.iter().rev());
        let RenderNodeType::TextRun(run) = &node.node_type else {
            continue;
        };
        if run.section_index != Some(0)
            || run.para_index != Some(index)
            || run.cell_context.is_some()
        {
            continue;
        }
        let mut plain = run.style.clone();
        plain.bold = false;
        for ch in run.text.chars().filter(|c| ('가'..='힣').contains(c)) {
            seen.push(ch);
            assert!(run.style.bold && run.style.source_font_is_hft);
            let text = ch.to_string();
            let regular = EmbeddedTextMeasurer.compute_char_positions(&text, &plain)[1];
            let bold = EmbeddedTextMeasurer.compute_char_positions(&text, &run.style)[1];
            // 제목의 한글은 장평 100%, 자간 −8%다. 원본 HFT 프로그램만 5% 더 전진한다.
            let expected = if original_program {
                regular * 1.05
            } else {
                regular
            };
            assert!(
                (bold - expected).abs() < 0.06,
                "{ch} 보통 {regular}, 굵게 {bold}"
            );
        }
    }
    let source: String = title
        .text
        .chars()
        .filter(|c| ('가'..='힣').contains(c))
        .collect();
    assert_eq!(seen, source, "2쪽 안건 제목의 한글 순서와 소속");
}

#[test]
fn hwpx_bold_title_retains_tracking_only_for_the_original_hft_program() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/kmcc-meeting-34-2026.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    check_title(&core, false);

    let mut source = core.document().clone();
    for font in &mut source.doc_info.font_faces[0] {
        if font.name == "휴먼명조" && font.alt_type == 2 {
            font.native_program = Some(NativeFontProgram::HumanMyeongJo);
        }
    }
    core.set_document(source);
    check_title(&core, true);
}
