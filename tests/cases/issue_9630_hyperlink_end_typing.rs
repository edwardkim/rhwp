//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 3019282f7d 2026-12-03T10:01:52+09:00.
//! 시각 측정: 비해당(문서 편집·반복 저장의 구조 계약). 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9630/analysis.md.
//!
//! [#9630] 문단 끝에서 끝나는 웹 링크의 끝에 친 글은 링크 범위(`field_ranges`)로는 링크 밖이지만, 원시 위치
//! (`char_offsets`)는 링크 끝 표지(FIELD_END) 앞, 곧 원시 스트림의 링크 안에 놓였다. 두 정보가 어긋난 채 링크의
//! 글을 지우고(빈 링크) 친 글 사이에 개체를 넣으면, 개체 자리를 원시 위치로 정해 컨트롤 순서가 틀어지고 저장본에서
//! 링크의 시작이 사라진다(다시 연 문서에 링크가 없다).
//!
//! 고침: `insert_text_at_caret` 의 문단 끝 갈래가 끝 표지를 건너뛰는 조건을 시작 경계와 같은 판정
//! (`keeps_boundary_text_outside` — 웹 링크·날짜·파일 경로 코드·블록 책갈피)으로 넓힌다.
//! 빈 링크 뒤에 입력해도 두 표지의 순서를 보존한다. 같은 자리에 있는 인라인 도형 직후에 입력할 때는
//! 후행 컨트롤로 이미 센 링크 시작 표지를 중복 계산하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::document_core::DocumentCore;
use rhwp::model::control::{Control, FieldType};
use rhwp::wasm_api::HwpDocument;

const URI: &str = "https://example.com/a";

/// 1×1 PNG
const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x64, 0x60, 0xf8, 0x5f,
    0x0f, 0x00, 0x02, 0x87, 0x01, 0x80, 0xeb, 0x47, 0xba, 0x92, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

fn blank(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    core
}

fn link(core: &mut DocumentCore, start: usize, end: usize) {
    core.insert_hyperlink_native(&HyperlinkTarget::body(0, 0), start, end, URI)
        .unwrap();
}

/// 문단 0 의 글·원시 위치·필드 범위
type Raw = (String, Vec<u32>, Vec<(usize, usize)>);

fn raw(core: &DocumentCore) -> Raw {
    let para = &core.document().sections[0].paragraphs[0];
    (
        para.text.clone(),
        para.char_offsets.clone(),
        para.field_ranges
            .iter()
            .map(|range| (range.start_char_idx, range.end_char_idx))
            .collect(),
    )
}

/// HWP·HWPX 저장본을 다시 연 문서
fn reopened(core: &DocumentCore) -> [(&'static str, DocumentCore); 2] {
    [
        (
            "HWP",
            DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap(),
        ),
        (
            "HWPX",
            DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap(),
        ),
    ]
}

/// 문서의 웹 링크: (문단, 범위)
fn links(core: &DocumentCore) -> Vec<(usize, (usize, usize))> {
    core.collect_all_fields()
        .into_iter()
        .filter(|info| info.field.field_type == FieldType::Hyperlink)
        .map(|info| {
            let para = &core.document().sections[0].paragraphs[info.location.para_index];
            let range = &para.field_ranges[info.field_range_index];
            (
                info.location.para_index,
                (range.start_char_idx, range.end_char_idx),
            )
        })
        .collect()
}

/// `xy` 에 링크를 걸고, 문단 끝인 링크 끝에 `편글다` 를 친다.
fn typed_at_link_end() -> DocumentCore {
    let mut core = blank("xy");
    link(&mut core, 0, 2);
    core.insert_text_native(0, 0, 2, "편글다").unwrap();
    core
}

#[test]
fn typing_at_a_paragraph_end_link_end_keeps_the_text_outside_on_both_axes() {
    let core = typed_at_link_end();
    let (text, _, ranges) = raw(&core);
    assert_eq!(text, "xy편글다");
    assert_eq!(ranges, vec![(0, 2)], "링크 끝에 친 글은 링크 밖");
    // 원시 위치도 링크 끝 표지 뒤: 저장해 다시 연 문서(저장기가 필드 범위로 다시 쓴 원시 위치)와 같다
    for (format, saved) in reopened(&core) {
        assert_eq!(
            raw(&saved),
            raw(&core),
            "{format} 저장본과 메모리 문단이 같아야 한다"
        );
    }
}

#[test]
fn deleting_the_link_text_and_inserting_a_picture_keeps_the_link_through_save_and_resave() {
    let mut core = typed_at_link_end();
    core.delete_text_native(0, 0, 0, 2).unwrap();
    assert_eq!(
        links(&core),
        vec![(0, (0, 0))],
        "글을 지운 링크는 빈 범위로 남는다"
    );
    core.insert_picture_native(0, 0, 1, &[], PNG, 1500, 1500, 1, 1, "png", "", None, None)
        .unwrap();
    assert_eq!(links(&core), vec![(0, (0, 0))]);
    for (format, saved) in reopened(&core) {
        assert_eq!(
            links(&saved),
            links(&core),
            "{format} 저장 뒤 다시 연 문서에 링크가 남아야 한다"
        );
        let resaved = match format {
            "HWP" => saved.export_hwp_native().unwrap(),
            _ => saved.export_hwpx_native().unwrap(),
        };
        let again = DocumentCore::from_bytes(&resaved).unwrap();
        assert_eq!(
            links(&again),
            links(&core),
            "{format} 재저장 뒤에도 링크가 남아야 한다"
        );
    }
}

#[test]
fn typing_at_a_link_end_inside_the_paragraph_is_unchanged() {
    // 비적용 경로: 링크 끝이 문단 끝이 아니면 다음 글자의 원시 위치가 이미 끝 표지 뒤다
    let mut core = blank("xyz");
    link(&mut core, 0, 2);
    core.insert_text_native(0, 0, 2, "편").unwrap();
    let (text, _, ranges) = raw(&core);
    assert_eq!(text, "xy편z");
    assert_eq!(ranges, vec![(0, 2)]);
    for (format, saved) in reopened(&core) {
        assert_eq!(raw(&saved), raw(&core), "{format}");
    }
}

#[test]
fn typing_at_a_click_here_field_end_at_paragraph_end_is_unchanged() {
    // 비적용 경로: 누름틀은 이 고침의 판정(`keeps_boundary_text_outside`)에 들지 않는다. 문단 끝인 누름틀
    // 끝에 친 글은 누름틀 밖이고, 원시 위치도 이미 끝 표지 뒤다(고치기 전과 같음).
    let mut core = blank("ab");
    core.insert_click_here_field_at(0, 0, 2, "안내", "", "f", true)
        .unwrap();
    core.insert_text_native(0, 0, 2, "가").unwrap();
    assert_eq!(raw(&core).2, vec![(2, 3)], "빈 누름틀에 친 글은 누름틀 안");
    core.insert_text_native(0, 0, 3, "나").unwrap();
    let (text, _, ranges) = raw(&core);
    assert_eq!(text, "ab가나");
    assert_eq!(ranges, vec![(2, 3)]);
    for (format, saved) in reopened(&core) {
        assert_eq!(raw(&saved), raw(&core), "{format}");
    }
}

/// HWP 저장본을 다시 연 문단 0
fn hwp_reopened_raw(core: &DocumentCore) -> Raw {
    raw(&DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap())
}

#[test]
fn undo_and_redo_of_typing_at_the_link_end_return_to_the_same_document() {
    // Studio 의 글 입력 되돌리기는 친 글을 지우고(deleteText), 다시 하기는 다시 친다(insertText).
    // HWPX 저장본은 바이트까지 견준다. HWP 저장본은 문서 속성의 캐럿 위치 한 값만 다르다 — 글을 치면 캐럿이
    // 옮겨 가고 친 글을 지워도 돌아오지 않는다(고치기 전과 같음) — 그래서 다시 연 문단으로 견준다.
    let mut core = blank("xy");
    link(&mut core, 0, 2);
    let before = (raw(&core), core.export_hwpx_native().unwrap());
    core.insert_text_native(0, 0, 2, "편글다").unwrap();
    let typed = (raw(&core), core.export_hwpx_native().unwrap());
    for round in 0..2 {
        core.delete_text_native(0, 0, 2, 3).unwrap();
        assert_eq!(raw(&core), before.0, "되돌리기 {round}");
        assert_eq!(hwp_reopened_raw(&core), before.0, "되돌리기 {round} HWP");
        assert!(
            core.export_hwpx_native().unwrap() == before.1,
            "되돌리기 {round}: 친 글 전 HWPX 저장본과 같아야 한다"
        );
        core.insert_text_native(0, 0, 2, "편글다").unwrap();
        assert_eq!(raw(&core), typed.0, "다시 하기 {round}");
        assert_eq!(hwp_reopened_raw(&core), typed.0, "다시 하기 {round} HWP");
        assert!(
            core.export_hwpx_native().unwrap() == typed.1,
            "다시 하기 {round}: 처음 친 뒤 HWPX 저장본과 같아야 한다"
        );
    }
}

/// `앞 글 링크` 의 `링크`(문단 끝, 4..6)에 링크를 걸고 그 글을 통째로 `새글` 로 덮어 친다. 덮어 친 글은 링크 밖이라 링크는 빈
/// 범위 [4..4] 로 글 앞에 남는다(경계에 넣은 글은 링크 밖 — 그대로인 규칙).
fn overwritten_link() -> DocumentCore {
    let mut core = blank("앞 글 링크");
    link(&mut core, 4, 6);
    core.replace_body_text_local_native(0, 0, 4, 2, "새글")
        .unwrap();
    core
}

#[test]
fn overwriting_a_paragraph_end_link_keeps_the_empty_link_through_save_and_resave() {
    // 원시 위치가 문단 끝 빈 링크의 시작·끝 표지 앞에 들어가면 범위와 거꾸로 되어, HWPX 는 저장만으로, HWP 는 같은 문단에
    // 그림을 넣으면 저장본에서 링크가 사라졌다.
    for picture in [false, true] {
        let mut core = overwritten_link();
        assert_eq!(
            links(&core),
            vec![(0, (4, 4))],
            "시험의 전제: 링크는 빈 범위로 글 앞"
        );
        if picture {
            core.insert_picture_native(0, 0, 5, &[], PNG, 1500, 1500, 1, 1, "png", "", None, None)
                .unwrap();
        }
        for (format, saved) in reopened(&core) {
            assert_eq!(
                raw(&saved),
                raw(&core),
                "{format} 그림 {picture}: 메모리 문단 = 저장본"
            );
            assert_eq!(
                links(&saved),
                links(&core),
                "{format} 그림 {picture}: 빈 링크가 남는다"
            );
            let resaved = match format {
                "HWP" => saved.export_hwp_native().unwrap(),
                _ => saved.export_hwpx_native().unwrap(),
            };
            let again = DocumentCore::from_bytes(&resaved).unwrap();
            assert_eq!(
                links(&again),
                links(&core),
                "{format} 그림 {picture}: 재저장 뒤에도"
            );
        }
    }
}

#[test]
fn deleting_the_first_character_after_typing_behind_an_emptied_link_keeps_the_link() {
    // #9630 본문 ③ 의 글 지우기 재현: 링크 글을 지워 문단 끝에 빈 링크가 남고, 그 뒤에 친 글이 같은 꼴로 표지 앞에 들어갔다.
    // 첫 글자를 지우면 저장본에서 링크가 사라졌다.
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.create_table_native(0, 0, 0, 2, 2).unwrap();
    core.insert_text_native(0, 0, 0, "동집한한").unwrap();
    core.replace_body_text_local_native(0, 1, 0, 0, "한동")
        .unwrap();
    core.delete_range_native(0, 0, 3, 1, 1, None).unwrap();
    core.insert_hyperlink_native(&HyperlinkTarget::body(0, 0), 2, 4, URI)
        .unwrap();
    core.delete_text_native(0, 0, 1, 6).unwrap();
    core.insert_text_native(0, 0, 1, "글").unwrap();
    core.delete_text_native(0, 0, 0, 1).unwrap();
    assert_eq!(links(&core), vec![(0, (0, 0))]);
    for (format, saved) in reopened(&core) {
        assert_eq!(
            links(&saved),
            links(&core),
            "{format}: 저장 뒤 링크가 남는다"
        );
    }
}

#[test]
fn overwriting_a_whole_paragraph_link_keeps_the_empty_link_through_save_and_resave() {
    // 링크가 문단 글 전부이면 덮어 칠 때 문단 글이 비어 "글이 빈 문단" 갈래로 간다. 그 갈래는 원시 위치를 컨트롤 수 × 8 로 두어
    // 빈 링크의 끝 표지(컨트롤이 아님)를 세지 않았다 — 글이 원시 축에서 링크 안에 들어가, 같은 문단에 그림을 넣으면 저장본에서
    // 링크가 사라졌다.
    for replace in [true, false] {
        for picture in [false, true] {
            let mut core = blank("링크");
            link(&mut core, 0, 2);
            if replace {
                core.replace_body_text_local_native(0, 0, 0, 2, "새글")
                    .unwrap();
            } else {
                core.delete_text_native(0, 0, 0, 2).unwrap();
                core.insert_text_native(0, 0, 0, "새글").unwrap();
            }
            assert_eq!(
                links(&core),
                vec![(0, (0, 0))],
                "시험의 전제: 링크는 빈 범위로 글 앞"
            );
            if picture {
                core.insert_picture_native(
                    0,
                    0,
                    1,
                    &[],
                    PNG,
                    1500,
                    1500,
                    1,
                    1,
                    "png",
                    "",
                    None,
                    None,
                )
                .unwrap();
            }
            for (format, saved) in reopened(&core) {
                let tag = format!("{format} 덮어 치기 {replace} 그림 {picture}");
                assert_eq!(raw(&saved), raw(&core), "{tag}: 메모리 문단 = 저장본");
                assert_eq!(links(&saved), links(&core), "{tag}: 빈 링크가 남는다");
            }
        }
    }
}

#[test]
fn an_emptied_paragraph_with_a_link_and_a_click_here_field_matches_the_saved_document() {
    // 비적용 곁: 글이 빈 문단에 빈 링크와 빈 누름틀이 함께 있을 때 친 글 — 누름틀은 친 글을 품고 링크는 글 앞에 남는다. 원시
    // 위치가 두 필드의 범위와 맞아 저장본과 같아야 한다.
    let mut core = blank("링크");
    link(&mut core, 0, 2);
    core.insert_click_here_field_at(0, 0, 2, "안내", "", "f", true)
        .unwrap();
    core.delete_text_native(0, 0, 0, 2).unwrap();
    assert_eq!(raw(&core).0, "", "시험의 전제: 글이 빈 문단");
    assert_eq!(raw(&core).2.len(), 2, "시험의 전제: 빈 링크와 빈 누름틀");
    core.insert_text_native(0, 0, 0, "새글").unwrap();
    for (format, saved) in reopened(&core) {
        assert_eq!(raw(&saved), raw(&core), "{format}: 메모리 문단 = 저장본");
    }
}

#[test]
fn typing_after_an_inline_shape_at_an_empty_link_preserves_both_through_save() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text_native(0, 0, 0, "앞링크").unwrap();
    link(&mut doc, 1, 3);
    doc.create_shape_control(
        r#"{"sectionIdx":0,"paraIdx":0,"charOffset":3,"width":3000,"height":2000,"horzOffset":0,"vertOffset":0,"treatAsChar":true,"textWrap":"Square"}"#,
    )
    .unwrap();
    doc.delete_text_native(0, 0, 1, 2).unwrap();

    let expected_link = vec![(0, (1, 1))];
    let shape_position = |core: &DocumentCore| {
        let paragraph = &core.document().sections[0].paragraphs[0];
        paragraph
            .controls
            .iter()
            .zip(paragraph.control_text_positions())
            .find_map(|(control, position)| {
                matches!(control, Control::Shape(_)).then_some(position)
            })
    };
    assert_eq!(links(&doc), expected_link);
    assert_eq!(shape_position(&doc), Some(1));
    let logical_end = doc.get_logical_length(0, 0).unwrap();
    assert_eq!(logical_end, 2, "본문 한 글자와 인라인 도형 하나");
    doc.insert_text_logical(0, 0, logical_end, "새").unwrap();
    let edited = raw(&doc);
    assert_eq!(edited.0, "앞새");
    assert_eq!(links(&doc), expected_link);
    assert_eq!(shape_position(&doc), Some(1), "도형은 새 글자 앞에 남는다");
    for (format, saved) in reopened(&doc) {
        assert_eq!(links(&saved), expected_link, "{format} 빈 링크 범위");
        assert_eq!(shape_position(&saved), Some(1), "{format} 도형 순서");
        assert_eq!(raw(&saved), edited, "{format} 메모리와 저장본의 원시 위치");
    }
}

/// 글자처럼 놓인 도형 바로 앞에 `새` 를 치고, 메모리 문단(글·원시 위치·필드 범위)과 도형 자리가 HWP·HWPX 저장본과 같은지 본다.
fn typing_before_shape_matches_saved(name: &str, mut doc: HwpDocument, logical: u32) {
    let shape_position = |core: &DocumentCore| {
        let paragraph = &core.document().sections[0].paragraphs[0];
        paragraph
            .controls
            .iter()
            .zip(paragraph.control_text_positions())
            .find_map(|(control, position)| {
                matches!(control, Control::Shape(_)).then_some(position)
            })
    };
    doc.insert_text_logical(0, 0, logical, "새").unwrap();
    for (format, saved) in reopened(&doc) {
        assert_eq!(
            raw(&saved),
            raw(&doc),
            "{name} {format}: 메모리 문단 = 저장본"
        );
        assert_eq!(
            shape_position(&saved),
            shape_position(&doc),
            "{name} {format}: 도형 자리"
        );
    }
}

fn shape_at(doc: &mut HwpDocument, offset: usize) {
    doc.create_shape_control(&format!(
        r#"{{"sectionIdx":0,"paraIdx":0,"charOffset":{offset},"width":3000,"height":2000,"horzOffset":0,"vertOffset":0,"treatAsChar":true,"textWrap":"Square"}}"#
    ))
    .unwrap();
}

fn blank_doc(text: &str) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text_native(0, 0, 0, text).unwrap();
    doc
}

#[test]
fn typing_before_an_inline_shape_after_a_link_end_keeps_raw_slots() {
    // 도형 바로 앞에 치면 "개체 앞 넣기" 갈래가 글을 개체 앞에 둔다. 그 자리에서 끝나는 링크의 끝 표지와 개체보다 앞선
    // 빈 링크의 끝 표지(컨트롤이 아님)를 세지 않아, 글이 원시 축에서 링크 안(끝 표지 앞)에 들어가 저장본과 원시 위치가
    // 한 표지만큼 어긋났다.
    // 글이 빈 문단의 빈 링크 + 도형
    let mut doc = blank_doc("링크");
    link(&mut doc, 0, 2);
    shape_at(&mut doc, 2);
    doc.delete_text_native(0, 0, 0, 2).unwrap();
    assert_eq!(links(&doc), vec![(0, (0, 0))]);
    typing_before_shape_matches_saved("빈 문단의 빈 링크", doc, 0);
    // 앞 글 + 빈 링크 + 도형
    let mut doc = blank_doc("앞링크");
    link(&mut doc, 1, 3);
    shape_at(&mut doc, 3);
    doc.delete_text_native(0, 0, 1, 2).unwrap();
    assert_eq!(links(&doc), vec![(0, (1, 1))]);
    typing_before_shape_matches_saved("앞 글 + 빈 링크", doc, 1);
    // 글이 있는 링크의 끝 = 도형 자리
    let mut doc = blank_doc("앞링크");
    link(&mut doc, 1, 3);
    shape_at(&mut doc, 3);
    typing_before_shape_matches_saved("링크 끝 = 도형 자리", doc, 3);
}

#[test]
fn typing_before_table_with_following_empty_link_keeps_both_field_slots() {
    let mut doc = blank_doc("");
    doc.insert_text_logical(0, 0, 0, "나한입력").unwrap();
    doc.create_table_native(0, 0, 14, 2, 2).unwrap();
    doc.replace_body_text_local_native(0, 2, 0, 0, "나가")
        .unwrap();
    doc.create_table_native(0, 2, 1, 2, 2).unwrap();
    doc.insert_hyperlink_native(&HyperlinkTarget::body(0, 5), 0, 1, URI)
        .unwrap();
    doc.merge_paragraph_native(0, 1).unwrap();
    doc.delete_range_native(0, 3, 0, 4, 3, None).unwrap();
    doc.delete_range_native(0, 2, 1, 3, 3, None).unwrap();
    doc.merge_paragraph_native(0, 1).unwrap();
    assert_eq!(links(&doc), vec![(1, (0, 0))]);
    assert!(doc.document().sections[0].paragraphs[1].text.is_empty());
    doc.replace_body_text_local_native(0, 1, 0, 0, "한집")
        .unwrap();
    assert_eq!(links(&doc), vec![(1, (2, 2))]);
    for (format, saved) in reopened(&doc) {
        assert_eq!(links(&saved), links(&doc), "{format}: empty link survives");
        let bytes = if format == "HWP" {
            saved.export_hwp_native()
        } else {
            saved.export_hwpx_native()
        }
        .unwrap();
        let again = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(links(&again), links(&doc), "{format}: repeated save");
    }
}

#[test]
fn typing_before_an_inline_shape_at_a_click_here_field_is_unchanged() {
    // 비적용: 누름틀은 경계에 친 글을 품으므로 개체 앞 넣기에서 그 끝 표지를 글 앞에 두지 않는다.
    let mut doc = blank_doc("앞");
    doc.insert_click_here_field_at(0, 0, 1, "안내", "", "f", true)
        .unwrap();
    shape_at(&mut doc, 1);
    typing_before_shape_matches_saved("빈 누름틀", doc, 1);
    let mut doc = blank_doc("앞");
    doc.insert_click_here_field_at(0, 0, 1, "안내", "", "f", true)
        .unwrap();
    doc.insert_text_native(0, 0, 1, "값").unwrap();
    shape_at(&mut doc, 2);
    typing_before_shape_matches_saved("누름틀 끝 = 도형 자리", doc, 2);
}
