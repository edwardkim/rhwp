//! #9930: 구역 첫 문단 앞에 문단을 넣어도 구역·단 정의는 구역 첫 문단에 있다.
//!
//! 구역 정의(`SectionDef`)와 단 정의(`ColumnDef`)는 구역 첫 문단의 글 앞에 놓이는 구역
//! 범위 컨트롤이다. `insert_paragraph_native(sec, 0)`은 나누기 표식만 새 첫 문단으로
//! 옮기고(#2384) 두 정의는 밀려난 문단에 두었다. 문단 블록을 구역 맨 앞에 넣는
//! `import_paragraph_block_native`·`repeat_paragraph_block_native`는 둘 다 옮기지 않았다.
//! HWP 저장기는 정의 없는 첫 문단에 구역 정의를 새로 만들어 넣으므로 저장 파일에 구역
//! 정의가 둘이 되고, 다시 열면 구역이 하나 는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::{
    DocumentCore, ImportParagraphBlockLimits, ImportParagraphBlockRequest, ParagraphBlockLimits,
    RepeatParagraphBlockRequest,
};
use rhwp::model::control::Control;
use rhwp::model::paragraph::ColumnBreakType;

/// 문단마다 (구역 정의 수, 단 정의 수, 글)
type Layout = Vec<(usize, usize, String)>;

fn blank(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    core
}

/// 같은 문서를 새로 만든 것, HWP로 저장해 연 것, HWPX로 저장해 연 것.
fn origins(text: &str) -> [(&'static str, DocumentCore); 3] {
    let core = blank(text);
    let hwp = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    let hwpx = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
    [("새 문서", core), ("HWP", hwp), ("HWPX", hwpx)]
}

fn layout(core: &DocumentCore) -> (usize, Layout) {
    let sections = &core.document().sections;
    let paragraphs = sections[0]
        .paragraphs
        .iter()
        .map(|p| {
            let count = |f: fn(&Control) -> bool| p.controls.iter().filter(|c| f(c)).count();
            (
                count(|c| matches!(c, Control::SectionDef(_))),
                count(|c| matches!(c, Control::ColumnDef(_))),
                p.text.clone(),
            )
        })
        .collect();
    (sections.len(), paragraphs)
}

fn expected(texts: &[&str]) -> (usize, Layout) {
    let paragraphs = texts
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let definitions = usize::from(i == 0);
            (definitions, definitions, (*text).to_string())
        })
        .collect();
    (1, paragraphs)
}

/// 편집 직후와 HWP·HWPX 저장 뒤 다시 연 문서에서 정의 자리, 구역 수, 쪽 수를 본다.
fn check(origin: &str, core: &DocumentCore, texts: &[&str]) {
    let want = expected(texts);
    assert_eq!(layout(core), want, "{origin} 편집 직후");
    let paragraphs = &core.document().sections[0].paragraphs;
    assert_eq!(
        paragraphs[0].column_type,
        ColumnBreakType::Section,
        "{origin} 새 첫 문단의 구역 시작 표식"
    );
    for (index, paragraph) in paragraphs.iter().enumerate().skip(1) {
        assert_eq!(
            paragraph.char_offsets.first(),
            Some(&0),
            "{origin} 문단 {index}의 첫 글자 앞에 정의 자리가 남지 않는다"
        );
    }
    for (format, bytes) in [
        ("HWP", core.export_hwp_native().unwrap()),
        ("HWPX", core.export_hwpx_native().unwrap()),
    ] {
        let reopened = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(layout(&reopened), want, "{origin} → {format} 저장 뒤");
        assert_eq!(reopened.page_count(), 1, "{origin} → {format} 쪽 수");
    }
}

#[test]
fn inserting_a_paragraph_before_the_first_keeps_the_definitions_first() {
    for (origin, mut core) in origins("가나다") {
        core.insert_paragraph_native(0, 0).unwrap();
        check(origin, &core, &["", "가나다"]);
    }
}

#[test]
fn importing_a_block_at_the_section_start_keeps_the_definitions_first() {
    // 원본 블록에는 정의가 없어야 한다(블록 검증이 거부한다). 그래서 정의는 빈 0번에 두고
    // 1번 문단을 가져온다.
    let mut source = blank("라마");
    source.split_paragraph_native(0, 0, 0, None).unwrap();
    for (origin, mut core) in origins("가나다") {
        core.import_paragraph_block_native(
            source.document(),
            &ImportParagraphBlockRequest {
                source_section: 0,
                source_start: 1,
                source_end: 2,
                target_section: 0,
                insert_before: 0,
                count: 1,
                limits: ImportParagraphBlockLimits::default(),
            },
        )
        .unwrap();
        check(origin, &core, &["라마", "가나다"]);
    }
}

#[test]
fn repeating_a_block_at_the_section_start_keeps_the_definitions_first() {
    for (origin, mut core) in origins("가나다") {
        let end = core.document().sections[0].paragraphs[0]
            .text
            .chars()
            .count();
        core.split_paragraph_native(0, 0, end, None).unwrap();
        core.insert_text_native(0, 1, 0, "라마").unwrap();
        core.repeat_paragraph_block_native(&RepeatParagraphBlockRequest {
            section_index: 0,
            source_start: 1,
            source_end: 2,
            insert_before: 0,
            count: 1,
            limits: ParagraphBlockLimits::default(),
        })
        .unwrap();
        check(origin, &core, &["라마", "가나다", "라마"]);
    }
}
