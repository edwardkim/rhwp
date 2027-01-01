//! 관계형. #10643 그림 설명을 바꾼 뒤 개체의 소속·그림·저장 결과를 비교한다.
//! 주석 갱신 2027-01-01T23:08:58+09:00. 직전 파일 변경 2026-12-31T23:23:13+09:00 (2fe0d3bd916bb3ea2915ecb316146f35c2b1258f).
//! 다음 다섯 원본은 각 그림의 주소를 따라가 설명을 쓴다. 전후 문서 쪽수와 첫 그림이 있는 쪽의 SVG를
//! 비교하고 HWP와 HWPX로 저장한 뒤 다시 열어 설명과 그림 개수가 유지되는지 검사한다.
//! - samples/SO-SUEOP.hwp
//! - samples/kps-ai.hwp — 미리보기의 이미지 형식과 데이터도 확인한다.
//! - samples/hwp3-sample11.hwp
//! - samples/synam-001.hwp
//! - samples/21_언어_기출_편집가능본.hwp
//!
//! 추가 입력 두 개는 별도의 조건을 검사한다.
//! - samples/basic/Textmail.hwp — 작성자가 쓴 설명만 인정하고 잘못된 개체 경로를 거부한다.
//! - samples/form-01.hwp — Native 그림 속성으로 크기와 설명을 바꾸고 되돌릴 때의 상태를 비교한다.
//!
//! 쪽수와 SVG의 대조 기준은 각 입력의 편집 전 상태다. 이 검사는 독립 인쇄본과의 전쪽 일치율을 측정하지 않는다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10922_review.md.
#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;

use rhwp::document_core::queries::object_description::{
    DescribedObject, DescribedObjectKind as Kind, MAX_OBJECT_DESCRIPTION_CHARS,
};
use rhwp::document_core::queries::page_text::PageTextLimits;
use rhwp::model::control::Control;
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

fn open(path: &str) -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn list(core: &DocumentCore) -> Vec<DescribedObject> {
    core.described_objects_native().unwrap()
}

/// 표 안, 머리말 안의 그림까지 모두 고치고 두 형식으로 저장해 다시 읽는다.
#[test]
fn issue_10643_every_picture_can_be_described_and_saved() {
    let mut owners = BTreeSet::new();
    for path in [
        "samples/SO-SUEOP.hwp",
        "samples/kps-ai.hwp",
        "samples/hwp3-sample11.hwp",
        "samples/synam-001.hwp",
        "samples/21_언어_기출_편집가능본.hwp",
    ] {
        let mut core = open(path);
        let before = list(&core);
        assert!(!before.is_empty(), "{path}");
        let picture = core.render_page_svg_native(before[0].page).unwrap();
        let pages = core.page_count();
        for (index, object) in before.iter().enumerate() {
            assert!(object.page < pages, "{path}");
            let mut paragraph =
                &core.document().sections[object.address.section].paragraphs[object.address.para];
            for &(control, list, at) in &object.address.cell_path {
                let (owner, children) = match &paragraph.controls[control] {
                    Control::Table(table) => ("표", &table.cells[list].paragraphs),
                    Control::Header(header) => ("머리말", &header.paragraphs),
                    Control::Footer(footer) => ("꼬리말", &footer.paragraphs),
                    Control::Shape(shape) => (
                        "글상자",
                        &shape
                            .drawing()
                            .unwrap()
                            .text_box
                            .as_ref()
                            .unwrap()
                            .paragraphs,
                    ),
                    Control::Footnote(note) => ("각주", &note.paragraphs),
                    Control::Endnote(note) => ("미주", &note.paragraphs),
                    other => panic!("{other:?}"),
                };
                owners.insert(owner);
                paragraph = &children[at];
            }
            assert!(core
                .set_object_description_native(&object.address, &format!("{index}번 그림의 뜻"))
                .unwrap());
        }
        assert_eq!(core.page_count(), pages);
        assert_eq!(
            core.render_page_svg_native(before[0].page).unwrap(),
            picture,
            "설명은 화면을 바꾸지 않는다: {path}"
        );
        for bytes in [
            core.export_hwp_with_adapter().unwrap(),
            core.export_hwpx_native().unwrap(),
        ] {
            let saved = list(&DocumentCore::from_bytes(&bytes).unwrap());
            assert_eq!(saved.len(), before.len(), "{path}");
            for (index, object) in saved.iter().enumerate() {
                assert_eq!(
                    object.description.as_deref(),
                    Some(format!("{index}번 그림의 뜻").as_str()),
                    "{path} {:?}",
                    object.address
                );
            }
        }
    }
    assert!(
        owners.contains("표") && owners.contains("머리말"),
        "{owners:?}"
    );
}

#[test]
fn issue_10643_only_author_text_counts_as_a_description() {
    let mut core = open("samples/basic/Textmail.hwp");
    let target = list(&core)
        .into_iter()
        .find(|object| object.kind == Kind::Picture)
        .unwrap();
    assert_eq!(target.description, None);
    let raw = |core: &DocumentCore| {
        format!(
            "{:?}",
            core.document().sections[target.address.section].paragraphs[target.address.para]
        )
    };
    let original = raw(&core);
    let mut set = |text: &str| core.set_object_description_native(&target.address, text);

    // 비어 있던 설명을 비워 두면 프로그램이 채운 원본도 그대로다.
    assert!(!set("").unwrap());
    // 저장해도 설명으로 읽히지 않을 글은 성공한 것처럼 받지 않는다.
    for text in [
        "그림입니다.",
        "This is Picture.",
        "C:\\사진\\a.png",
        "가\0나",
    ] {
        assert!(set(text).is_err(), "{text:?}");
    }
    assert!(set(&"가".repeat(MAX_OBJECT_DESCRIPTION_CHARS + 1)).is_err());
    assert_eq!(raw(&core), original);

    let mut check = |text: &str, read: Option<&str>| {
        assert!(core
            .set_object_description_native(&target.address, text)
            .unwrap());
        let object = list(&core)
            .into_iter()
            .find(|object| object.address == target.address)
            .unwrap();
        assert_eq!(object.description.as_deref(), read);
    };
    let longest = "가".repeat(MAX_OBJECT_DESCRIPTION_CHARS);
    check(&longest, Some(&longest));
    check(
        "This is a chart of sales.",
        Some("This is a chart of sales."),
    );
    check("첫 줄\n둘째 줄", Some("첫 줄 둘째 줄"));
    check("", None);

    let mut wrong = target.address.clone();
    wrong.cell_path = vec![(99, 0, 0)];
    assert!(core.set_object_description_native(&wrong, "글").is_err());
}

#[test]
fn issue_10643_a_picture_can_be_previewed_while_describing_it() {
    let core = open("samples/kps-ai.hwp");
    let mut seen = 0;
    for object in list(&core) {
        let Some((mime, bytes)) = core.described_object_preview_native(&object.address) else {
            continue;
        };
        assert!(mime.starts_with("image/") && !bytes.is_empty());
        seen += 1;
    }
    assert!(seen > 0);
}

/// 앱의 그림 속성은 크기와 설명을 한 번에 바꾸고 한 번에 되돌린다.
#[test]
fn issue_10643_native_picture_properties_edit_the_description() {
    let session = NativeDocumentSession::from_core(open("samples/form-01.hwp"));
    let position = serde_json::json!({
        "section": 0, "paragraph": 1, "scalarOffset": 0, "cellPath": [],
    });
    let selection =
        serde_json::from_value(serde_json::json!({"anchor": position, "focus": position})).unwrap();
    let revision = session.revision();
    let mut editor = NativeEditor::new(session, selection).unwrap();
    let png = {
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(40, 20)
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    };
    let inserted = editor.insert_picture(revision, &png).unwrap();
    let object = list(editor.session().document())
        .into_iter()
        .find(|object| object.kind == Kind::Picture)
        .unwrap();
    let address = serde_json::json!({
        "section": object.address.section,
        "paragraph": object.address.para,
        "control": object.address.control,
    });
    let read = |editor: &NativeEditor| {
        let picture = editor
            .session()
            .picture_object(
                editor.session().revision(),
                object.page,
                serde_json::from_value(address.clone()).unwrap(),
            )
            .unwrap()
            .unwrap();
        assert!(picture.can_describe);
        (picture.properties.width, picture.properties.description)
    };
    let (width, description) = read(&editor);
    assert_eq!(description, None);

    let mut command = serde_json::json!({
        "command": "resizePictureObject", "picture": address,
        "width": width * 2, "description": "파란 상자",
    });
    let run = |editor: &mut NativeEditor, revision, command: &serde_json::Value| {
        let command: NativeEditCommand = serde_json::from_value(command.clone()).unwrap();
        editor.execute_command(revision, command)
    };
    let edited = run(&mut editor, inserted.revision, &command).unwrap();
    assert_eq!(read(&editor), (width * 2, Some("파란 상자".into())));
    let labels: Vec<_> = editor
        .session()
        .document()
        .page_text_ranges(
            object.page,
            &PageTextLimits {
                semantics: true,
                ..Default::default()
            },
        )
        .unwrap()
        .regions
        .into_iter()
        .filter_map(|region| region.label)
        .collect();
    assert!(
        labels.iter().any(|label| label == "파란 상자"),
        "{labels:?}"
    );

    let undone = editor.undo(edited.outcome.revision).unwrap();
    assert_eq!(read(&editor), (width, None));
    let redone = editor.redo(undone.revision).unwrap();
    assert_eq!(read(&editor), (width * 2, Some("파란 상자".into())));

    // 크기를 빼면 설명만, 설명을 빼면 크기만 다룬다. 같은 값은 기록하지 않는다.
    let same = run(&mut editor, redone.revision, &command).unwrap();
    assert_eq!(same.outcome.revision, redone.revision);
    command["width"] = serde_json::Value::Null;
    command["description"] = "".into();
    let cleared = run(&mut editor, same.outcome.revision, &command).unwrap();
    assert_eq!(read(&editor), (width * 2, None));
    command["description"] = "그림입니다.".into();
    assert!(run(&mut editor, cleared.outcome.revision, &command).is_err());
    assert_eq!(read(&editor), (width * 2, None));
}
