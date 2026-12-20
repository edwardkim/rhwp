//! 관계형 검사. 첫 줄의 기호 대체가 뒤쪽 두 줄 사이의 어절 경계를 바꾸지 않는지 확인한다.
//! 주석 갱신 2026-12-20 16:20:41 KST.
//! 2026-12-20 편람 HWPX와 한컴 2024 Print PDF, 96 DPI, 색상 경계 보정 전 2px 실루엣.
//! 272쪽은 Native 100.00%, fresh WASM 기본 99.97%, 기호 대체 지정 시 100.00%.
//! 383쪽 최저는 Native 99.97%, fresh WASM 기본 99.96%, 기호 대체 지정 시 99.95%.
//! 원본과 전쪽 TSV, 확대 대조 근거는 pdf/docs1094/handbook-272.md 참조.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::{
        font_environment::FontEnvironment,
        render_tree::{RenderNode, RenderNodeType},
    },
    DocumentCore,
};

fn collect_lines(node: &RenderNode, lines: &mut Vec<String>, explicit: &mut bool) {
    if let RenderNodeType::TextLine(line) = &node.node_type {
        if line.section_index == Some(9) && line.para_index == Some(214) {
            let mut text = String::new();
            for child in &node.children {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    if run.text.contains('〇') {
                        *explicit |= run.style.glyph_fallback_advance_explicit;
                    }
                    text.push_str(&run.text);
                }
            }
            lines.push(text);
        }
    }
    for child in &node.children {
        collect_lines(child, lines, explicit);
    }
}

#[test]
fn first_line_symbol_fallback_preserves_later_word_boundary() {
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/2025 행정업무운영 편람(최종).hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(input).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    let original = core.document().sections[9].paragraphs[214].text.clone();
    let symbols = FontEnvironment::from_json(
        r#"{
            "id": "handbook-symbols",
            "substitutions": {},
            "preserveSourceMetrics": true,
            "documentGlyphFallbacks": [{
                "source": "KoPub바탕체 Light", "languageSlot": 5, "fontId": 13,
                "faces": ["Noto Serif", "HCRBatang"]
            }]
        }"#,
    )
    .unwrap();
    for environment in [None, Some(symbols)] {
        let requested = environment.is_some();
        core.set_font_environment(environment).unwrap();
        let tree = core.build_page_render_tree(271).unwrap();
        let mut lines = Vec::new();
        let mut explicit = false;
        collect_lines(&tree.root, &mut lines, &mut explicit);
        assert_eq!(explicit, requested, "{lines:?}");
        assert_eq!(lines.concat(), original);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains('〇') && lines[0].ends_with("직접 "));
        assert!(lines[1].ends_with("창구 "), "{lines:?}");
        assert_eq!(lines[2], "마련");
    }
}
