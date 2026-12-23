//! [#10643] 양식 개체는 읽는 순서로 한 번씩 이름·상태·값과 함께 전달되고, 받은 주소로 조작돼야 한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::queries::form_action::FormAddress;
use rhwp::document_core::queries::form_control::{
    FormControlChange, FormControlType as Type, MAX_FORM_TEXT_BYTES,
};
use rhwp::document_core::queries::page_text::{
    PageText, PageTextLimitation as Limit, PageTextLimits, PageTextRegion, PageTextRegionKind,
};
use rhwp::model::control::{Control, FormObject, FormType};
use rhwp::model::document::Document;
use rhwp::native_host::commands::NativeEditCommand;
use rhwp::native_host::editor::NativeEditor;
use rhwp::native_host::form_control::NativeFormControlAddress;
use rhwp::native_host::runtime::{
    NativeRuntime, NativeRuntimeCommand as Command, NativeRuntimeConfig,
    NativeRuntimeOutput as Output,
};
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

const BASIC: &str = "samples/form-01.hwp";
const CELLS: &str = "samples/hwpx/form-002.hwpx";

fn open(path: &str) -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn read(core: &DocumentCore, page: u32) -> PageText {
    let limits = PageTextLimits {
        semantics: true,
        ..Default::default()
    };
    core.page_text_ranges(page, &limits).unwrap()
}

fn forms(page: &PageText) -> Vec<&PageTextRegion> {
    page.regions
        .iter()
        .filter(|region| region.kind == PageTextRegionKind::Form)
        .collect()
}

fn address(region: &PageTextRegion) -> NativeFormControlAddress {
    let anchor = region.anchor.as_ref().unwrap();
    NativeFormControlAddress {
        position: anchor.position.clone(),
        control: anchor.control,
    }
}

fn number(value: i32) -> FormControlChange {
    FormControlChange {
        value: Some(value),
        text: None,
    }
}

fn text(value: &str) -> FormControlChange {
    FormControlChange {
        value: None,
        text: Some(value.into()),
    }
}

fn edit(core: &mut DocumentCore, change: impl FnOnce(&mut Document)) {
    let mut document = core.document().clone();
    change(&mut document);
    core.set_document(document);
}

fn form_mut(document: &mut Document, kind: FormType) -> &mut FormObject {
    document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|paragraph| &mut paragraph.controls)
        .find_map(|control| match control {
            Control::Form(form) if form.form_type == kind => Some(form.as_mut()),
            _ => None,
        })
        .unwrap()
}

fn set(
    core: &mut DocumentCore,
    region: &PageTextRegion,
    change: &FormControlChange,
) -> Result<usize, String> {
    let address = FormAddress::from(&address(region));
    let deltas = core
        .plan_form_control_native(&address, change)
        .map_err(|error| error.to_string())?;
    core.apply_form_control_values_native(
        deltas.iter().map(|delta| (&delta.address, &delta.after)),
    )
    .unwrap();
    Ok(deltas.len())
}

#[test]
fn issue_10643_form_controls_are_read_with_name_state_and_value() {
    let core = open(BASIC);
    let page = read(&core, 0);
    let found: Vec<_> = forms(&page)
        .into_iter()
        .map(|region| {
            let form = region.form.as_ref().unwrap();
            assert!(form.enabled && !form.read_only && !form.password);
            assert!(region.page_bounds[0].width > 0.0);
            (form.kind, region.label.as_deref().unwrap(), form.value)
        })
        .collect();
    assert_eq!(
        found,
        [
            (Type::PushButton, "명령 단추", None),
            (Type::CheckBox, "선택 상자", Some(1)),
            (Type::ComboBox, "ComboBox", None),
            (Type::RadioButton, "라디오 단추", Some(0)),
            (Type::Edit, "Edit", None),
        ]
    );
    assert!(!page.limitations.contains(&Limit::OtherControlSemantics));
    let combo = forms(&page)[2].form.as_ref().unwrap();
    assert_eq!(combo.items, ["봄", "여름", "가을", "겨울"]);
}

#[test]
fn issue_10643_form_controls_in_cells_keep_a_working_address() {
    let mut core = open(CELLS);
    let expected = core.form_controls_native().unwrap();
    assert!(expected.len() > 10);
    let mut seen = Vec::new();
    for page in 0..core.page_count() {
        for region in forms(&read(&core, page)) {
            seen.push(FormAddress::from(&address(region)));
        }
    }
    let mut unique = seen.clone();
    unique.dedup();
    assert_eq!(unique, seen, "같은 개체를 두 번 읽지 않는다");
    let expected: Vec<_> = expected.into_iter().map(|entry| entry.address).collect();
    assert_eq!(seen, expected, "문서 순서대로 모두 읽는다");

    let page = (0..core.page_count())
        .find(|page| !forms(&read(&core, *page)).is_empty())
        .unwrap();
    let before = read(&core, page);
    let boxes = forms(&before);
    let target = boxes
        .iter()
        .find(|region| region.form.as_ref().unwrap().value == Some(0))
        .unwrap();
    assert!(!address(target).position.cell_path.is_empty());
    assert_eq!(set(&mut core, target, &number(1)).unwrap(), 1);
    let after = read(&core, page);
    let changed: Vec<_> = boxes
        .iter()
        .zip(forms(&after))
        .filter(|(old, new)| old.form != new.form)
        .map(|(old, _)| &old.key)
        .collect();
    assert_eq!(changed, [&target.key]);
}

#[test]
fn issue_10643_a_password_is_never_read_out() {
    let mut core = open(BASIC);
    edit(&mut core, |document| {
        let form = form_mut(document, FormType::Edit);
        form.text = "비밀번호".into();
        form.properties.insert("PasswordChar".into(), "*".into());
    });
    let page = read(&core, 0);
    let form = forms(&page)[4].form.clone().unwrap();
    assert!(form.password);
    assert_eq!(form.text.as_deref(), Some("****"));
    assert!(!serde_json::to_string(&page).unwrap().contains("비밀번호"));
}

#[test]
fn issue_10643_a_form_change_must_match_the_control_and_its_state() {
    let mut core = open(BASIC);
    let page = read(&core, 0);
    let [button, check, combo, radio, field] = forms(&page)[..] else {
        panic!("양식 다섯 개")
    };
    for (region, change) in [
        (button, number(1)),
        (check, number(3)),
        (check, text("1")),
        (radio, number(0)),
        (field, number(1)),
        (field, text(&"가".repeat(MAX_FORM_TEXT_BYTES / 3 + 1))),
        (field, FormControlChange::default()),
    ] {
        assert!(set(&mut core, region, &change).is_err(), "{change:?}");
    }
    assert_eq!(set(&mut core, combo, &text("가을")).unwrap(), 1);
    assert_eq!(set(&mut core, combo, &text("가을")).unwrap(), 0);
    assert_eq!(set(&mut core, field, &text("홍길동😀")).unwrap(), 1);
    let page = read(&core, 0);
    assert_eq!(
        forms(&page)[2].form.as_ref().unwrap().text.as_deref(),
        Some("가을")
    );
    assert_eq!(
        forms(&page)[4].form.as_ref().unwrap().text.as_deref(),
        Some("홍길동😀")
    );

    edit(&mut core, |document| {
        form_mut(document, FormType::CheckBox).enabled = false;
        form_mut(document, FormType::Edit)
            .properties
            .insert("ReadOnly".into(), "1".into());
        form_mut(document, FormType::ComboBox)
            .properties
            .insert("EditEnable".into(), "0".into());
    });
    let page = read(&core, 0);
    let now = forms(&page);
    assert!(!now[1].form.as_ref().unwrap().enabled);
    assert!(now[4].form.as_ref().unwrap().read_only);
    assert!(set(&mut core, now[1], &number(0)).is_err());
    assert!(set(&mut core, now[4], &text("바꿈")).is_err());
    assert!(set(&mut core, now[2], &text("장마")).is_err());
    assert_eq!(set(&mut core, now[2], &text("겨울")).unwrap(), 1);
}

#[test]
fn issue_10643_choosing_a_radio_button_clears_its_group_in_one_edit() {
    let mut core = open(BASIC);
    edit(&mut core, |document| {
        let mut form = form_mut(document, FormType::RadioButton).clone();
        let paragraph = document.sections[0]
            .paragraphs
            .iter_mut()
            .find(|paragraph| {
                paragraph.controls.iter().any(|control| {
                    matches!(control, Control::Form(form) if form.form_type == FormType::RadioButton)
                })
            })
            .unwrap();
        form.value = 1;
        form.name = "RadioButton2".into();
        paragraph
            .controls
            .push(Control::Form(Box::new(form.clone())));
        form.name = "다른 묶음".into();
        form.properties
            .insert("RadioGroupName".into(), "other".into());
        paragraph.controls.push(Control::Form(Box::new(form)));
    });
    let session = NativeDocumentSession::from_core(core);
    let radios = |session: &NativeDocumentSession| -> Vec<i32> {
        session.document().document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|paragraph| &paragraph.controls)
            .filter_map(|control| match control {
                Control::Form(form) if form.form_type == FormType::RadioButton => Some(form.value),
                _ => None,
            })
            .collect()
    };
    assert_eq!(radios(&session), [0, 1, 1]);
    let page = read(session.document(), 0);
    let radio = forms(&page)
        .into_iter()
        .find(|region| region.form.as_ref().unwrap().value == Some(0))
        .map(address)
        .unwrap();
    let revision = session.revision();
    let selection = serde_json::from_value(serde_json::json!({
        "anchor": {"section": 0, "paragraph": 1, "scalarOffset": 0, "cellPath": []},
        "focus": {"section": 0, "paragraph": 1, "scalarOffset": 0, "cellPath": []},
    }))
    .unwrap();
    let mut editor = NativeEditor::new(session, selection).unwrap();
    let command: NativeEditCommand = serde_json::from_value(serde_json::json!({
        "command": "setFormControl", "form": radio, "change": {"value": 1},
    }))
    .unwrap();
    let outcome = editor.execute_command(revision, command.clone()).unwrap();
    assert_eq!(radios(editor.session()), [1, 0, 1]);
    let again = editor
        .execute_command(outcome.outcome.revision, command)
        .unwrap();
    assert_eq!(
        again.outcome.revision, outcome.outcome.revision,
        "바뀌지 않으면 기록하지 않는다"
    );
    let undone = editor.undo(again.outcome.revision).unwrap();
    assert_eq!(radios(editor.session()), [0, 1, 1]);
    editor.redo(undone.revision).unwrap();
    assert_eq!(radios(editor.session()), [1, 0, 1]);
}

/// 이 문서는 첫 문단부터 글줄에 양식 개체가 있어 캐럿을 놓을 수 없다.
#[test]
fn issue_10643_a_form_change_can_be_the_first_edit_of_a_viewer() {
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig::default()).unwrap();
    let mut run = |command| {
        runtime.try_submit(command).unwrap();
        runtime
            .recv_timeout(std::time::Duration::from_secs(30))
            .unwrap()
            .expect("worker completion")
            .result
    };
    let Output::Info(info) = run(Command::Open {
        bytes: std::fs::read(BASIC).unwrap(),
        password: None,
        replace: None,
    })
    .unwrap() else {
        panic!("expected document info");
    };
    assert!(!info.editing);
    let core = open(BASIC);
    let page = read(&core, 0);
    let form = address(forms(&page)[1]);
    let Output::CommandExecuted(outcome) = run(Command::ExecuteCommand {
        target: info.target(),
        command: NativeEditCommand::SetFormControl {
            form,
            change: number(0),
        },
    })
    .unwrap() else {
        panic!("expected a command outcome");
    };
    assert!(outcome.outcome.document_changed);
    let target = rhwp::native_host::runtime::NativeRuntimeTarget {
        revision: outcome.outcome.revision,
        ..info.target()
    };
    let Output::Edited(undone) = run(Command::Undo { target }).unwrap() else {
        panic!("expected an edit outcome");
    };
    assert!(undone.document_changed);
}
