//! 관계형 · #536. 편집·실행 취소 뒤의 그림 재사용과 새 세션 대비 픽셀 일치를 검사한다.
//! 주석 갱신: 2026-12-24T07:02:28+09:00. 합성 문서만 쓰며 시간 임계값은 없다.
//! 같은 문서를 새로 연 세션이 비교 기준이고 실물 쪽의 좌표를 고정하지 않으므로
//! 한컴 Print 대비 raw 측정은 비해당이다. 근거: bindings/README.md의 cacheStats 설명.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

const RED: [u8; 3] = [220, 40, 40];
const BLUE: [u8; 3] = [40, 40, 220];

/// 크기가 같고 색만 다른 그림. 캐시 키가 내용을 놓치면 이전 색이 남는다.
fn picture(color: [u8; 3]) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(96, 96, image::Rgb(color))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn caret(paragraph: u32, scalar_offset: u32) -> NativeTextSelection {
    let point = NativeTextPosition {
        section: 0,
        paragraph,
        scalar_offset,
        cell_path: Vec::new(),
        inline_affinity: 0,
    };
    NativeTextSelection {
        anchor: point.clone(),
        focus: point,
    }
}

/// 글자 문단 뒤의 문단에 그림 하나를 넣은 한 쪽 문서.
fn editor(color: [u8; 3]) -> NativeEditor {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "ABCDEF").unwrap();
    core.split_paragraph_native(0, 0, 6, None).unwrap();
    let session = NativeDocumentSession::from_core(core);
    let mut editor = NativeEditor::new(session, caret(1, 0)).unwrap();
    editor.insert_picture(0, &picture(color)).unwrap();
    editor
}

fn draw(session: &NativeDocumentSession) -> Vec<u8> {
    session.render_page(0, 1.0).unwrap().pixels.bytes
}

/// 현재 문서를 다시 열어 캐시가 하나도 없는 상태로 그린다.
fn draw_fresh(session: &NativeDocumentSession) -> Vec<u8> {
    let mut core = DocumentCore::new_empty();
    core.set_document(session.document().document().clone());
    draw(&NativeDocumentSession::from_core(core))
}

fn contains(pixels: &[u8], color: [u8; 3]) -> bool {
    pixels.chunks_exact(4).any(|px| px[..3] == color)
}

fn run(editor: &mut NativeEditor, command: serde_json::Value) {
    let command: NativeEditCommand = serde_json::from_value(command).unwrap();
    let revision = editor.session().revision();
    editor.execute_command(revision, command).unwrap();
}

#[test]
fn split_undo_and_redo_reuse_the_decoded_picture_and_match_a_fresh_session() {
    let mut editor = editor(RED);
    let first = draw(editor.session());
    assert!(contains(&first, RED));
    let cold = editor.session().cache_stats().images;
    assert_eq!((cold.misses, cold.hits), (1, 0));

    let revision = editor.session().revision();
    editor.set_selection(revision, caret(0, 3)).unwrap();
    run(
        &mut editor,
        serde_json::json!({"command": "splitParagraph"}),
    );
    let split = draw(editor.session());
    let revision = editor.session().revision();
    let undone = editor.undo(revision).unwrap();
    let restored = draw(editor.session());
    editor.redo(undone.revision).unwrap();
    let repeated = draw(editor.session());

    let warm = editor.session().cache_stats().images;
    assert_eq!((warm.misses, warm.hits), (1, 3), "편집마다 다시 복호함");
    assert!(split != first);
    assert!(restored == first);
    assert!(repeated == split);
    assert!(split == draw_fresh(editor.session()));
}

#[test]
fn a_replaced_picture_and_later_format_edits_never_show_retained_pixels() {
    let mut editor = editor(RED);
    let red = draw(editor.session());
    assert!(contains(&red, RED) && !contains(&red, BLUE));

    // 같은 자리에 크기가 같은 다른 그림을 넣는다.
    let revision = editor.session().revision();
    let undone = editor.undo(revision).unwrap();
    editor
        .insert_picture(undone.revision, &picture(BLUE))
        .unwrap();
    let blue = draw(editor.session());
    assert!(contains(&blue, BLUE) && !contains(&blue, RED));
    assert!(blue == draw_fresh(editor.session()));

    let mut word = caret(0, 1);
    word.focus.scalar_offset = 5;
    let revision = editor.session().revision();
    editor.set_selection(revision, word).unwrap();
    for command in [
        serde_json::json!({"command": "formatCharacters", "bold": true}),
        serde_json::json!({"command": "formatCharacters", "textColor": "#2060c0"}),
        serde_json::json!({"command": "setParagraphAlignment", "alignment": "right"}),
        serde_json::json!({"command": "splitParagraph"}),
        serde_json::json!({"command": "createTable", "rows": 2, "columns": 2}),
    ] {
        let before = draw(editor.session());
        run(&mut editor, command.clone());
        let after = draw(editor.session());
        assert!(after != before, "바뀌지 않은 화면: {command}");
        assert!(after == draw_fresh(editor.session()), "{command}");
    }
    while editor.can_undo() {
        let revision = editor.session().revision();
        editor.undo(revision).unwrap();
        assert!(draw(editor.session()) == draw_fresh(editor.session()));
    }
}
