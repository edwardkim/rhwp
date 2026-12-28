//! 관계형·고정형: 검사 대상 — 찾아 바꾸기 뒤 글자처럼 취급한 개체와 필드 경계의 자리.
//! 주석 갱신: 2026-12-27T12:40:00+09:00.
//! 입력·기준: `samples/replace_keeps_inline_objects/`의 한/글 2022 저장본(바꾸기 전·후 두 벌).
//! 모델·API·직렬화 계약을 검사하며 화면 시각 일치율은 측정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

//! 글자처럼 취급한 그림 바로 뒤의 낱말을 찾아 바꾸면 그림이 새 낱말 뒤로 밀리던 결함.
//!
//! `*_before.hwpx` 를 한/글 2022 에서 열어 「나나」를 「새글자」로 모두 바꿔 저장한 것이
//! `*_after.hwpx` 다. 한/글은 바꾼 낱말 앞의 개체·필드 경계를 앞에, 뒤의 것을 뒤에 둔다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::{Control, FieldType};
use rhwp::model::paragraph::Paragraph;

fn load(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("samples/replace_keeps_inline_objects/{name}.hwpx"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("한/글 저장본 파싱")
}

fn reopened(core: &DocumentCore) -> DocumentCore {
    let bytes = core.export_hwpx_native().expect("HWPX 저장");
    DocumentCore::from_bytes(&bytes).expect("저장본 재파싱")
}

/// 「나나」나 「새글자」가 든 문단: 본문, 이어서 표 칸.
fn target_paragraphs(core: &DocumentCore) -> Vec<&Paragraph> {
    let mut found = Vec::new();
    for para in &core.document().sections[0].paragraphs {
        found.push(para);
        for control in &para.controls {
            if let Control::Table(table) = control {
                found.extend(table.cells.iter().flat_map(|cell| &cell.paragraphs));
            }
        }
    }
    found.retain(|para| para.text.contains("나나") || para.text.contains("새글자"));
    found
}

/// 글과 표지를 놓인 차례로 적는다: 그림 `P`, 각주 `N`, 수식 `Q`, 웹 링크 `[]`, 누름틀 `{}`.
fn layout(para: &Paragraph) -> String {
    let positions = para.control_text_positions();
    let brackets = |control_idx: usize| match &para.controls[control_idx] {
        Control::Field(field) if field.field_type == FieldType::Hyperlink => Some(('[', ']')),
        Control::Field(field) if field.field_type == FieldType::ClickHere => Some(('{', '}')),
        _ => None,
    };
    let chars: Vec<char> = para.text.chars().collect();
    let mut out = String::new();
    for at in 0..=chars.len() {
        for range in para.field_ranges.iter().filter(|r| r.end_char_idx == at) {
            out.extend(brackets(range.control_idx).map(|(_, close)| close));
        }
        for (index, control) in para.controls.iter().enumerate() {
            let begin = para.field_ranges.iter().find(|r| r.control_idx == index);
            if begin.map_or(positions[index], |r| r.start_char_idx) != at {
                continue;
            }
            match control {
                Control::Picture(_) => out.push('P'),
                Control::Footnote(_) => out.push('N'),
                Control::Equation(_) => out.push('Q'),
                _ => out.extend(brackets(index).map(|(open, _)| open)),
            }
        }
        out.extend(chars.get(at));
    }
    out
}

/// 문단마다 (놓인 차례, 글자별 진하게).
fn signature(core: &DocumentCore) -> Vec<(String, Vec<bool>)> {
    let shapes = &core.document().doc_info.char_shapes;
    target_paragraphs(core)
        .into_iter()
        .map(|para| {
            let bold = (0..para.text.chars().count())
                .map(|i| shapes[para.char_shape_id_at(i).unwrap_or(0) as usize].bold)
                .collect();
            (layout(para), bold)
        })
        .collect()
}

#[test]
fn replace_all_leaves_objects_where_hancom_leaves_them() {
    for (name, count) in [("objects", 24), ("fields", 17)] {
        let mut core = load(&format!("{name}_before"));
        let expected = signature(&load(&format!("{name}_after")));
        let json = core
            .replace_all_native("나나", "새글자", true)
            .expect("치환");
        assert_eq!(json, format!(r#"{{"ok":true,"count":{count}}}"#), "{name}");
        assert_eq!(signature(&core), expected, "{name}: 치환 직후");
        assert_eq!(
            signature(&reopened(&core)),
            expected,
            "{name}: 저장 뒤 다시 열기"
        );
    }
}

#[test]
fn single_replace_paths_leave_objects_in_place() {
    let expected = signature(&load("objects_after"));
    let body = expected.len() / 2;

    let mut core = load("objects_before");
    while core
        .replace_one_native("나나", "새글자", true)
        .expect("치환")
        .starts_with(r#"{"ok":true"#)
    {}
    assert_eq!(signature(&core)[..body], expected[..body], "replace_one");

    let mut core = load("objects_before");
    for index in (0..core.document().sections[0].paragraphs.len()).rev() {
        while let Some(at) = core.document().sections[0].paragraphs[index]
            .text
            .find("나나")
        {
            let text = &core.document().sections[0].paragraphs[index].text;
            let offset = text[..at].chars().count();
            core.replace_text_native(0, index, offset, 2, "새글자")
                .expect("치환");
        }
    }
    assert_eq!(signature(&core)[..body], expected[..body], "replace_text");
}
