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
use rhwp::model::paragraph::Paragraph;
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

fn radio_values(core: &DocumentCore) -> Vec<Option<i32>> {
    core.form_controls_native()
        .unwrap()
        .iter()
        .filter(|entry| entry.kind == Type::RadioButton)
        .map(|entry| {
            core.form_control_state_native(&entry.address)
                .unwrap()
                .value
        })
        .collect()
}

/// 이름을 붙인 묶음은 문단과 칸이 달라도 하나만 고를 수 있다.
#[test]
fn issue_10643_a_named_radio_group_spans_paragraphs_and_cells() {
    let mut core = open(BASIC);
    core.create_table_native(0, 0, 0, 1, 2).unwrap();
    edit(&mut core, |document| {
        let mut form = form_mut(document, FormType::RadioButton).clone();
        let section = &mut document.sections[0];
        form.value = 1;
        form.properties.insert("RadioGroupName".into(), "답".into());
        let table = section
            .paragraphs
            .iter_mut()
            .flat_map(|paragraph| &mut paragraph.controls)
            .find_map(|control| match control {
                Control::Table(table) => Some(table),
                _ => None,
            })
            .unwrap();
        for cell in &mut table.cells {
            cell.paragraphs[0]
                .controls
                .push(Control::Form(Box::new(form.clone())));
        }
        section
            .paragraphs
            .last_mut()
            .unwrap()
            .controls
            .push(Control::Form(Box::new(form)));
    });
    let before = radio_values(&core);
    assert_eq!(before.iter().filter(|value| **value == Some(1)).count(), 3);
    let first = core
        .form_controls_native()
        .unwrap()
        .into_iter()
        .find(|entry| entry.kind == Type::RadioButton && !entry.address.cell_path.is_empty())
        .unwrap();
    let deltas = core
        .plan_form_control_native(&first.address, &number(1))
        .unwrap();
    assert_eq!(deltas.len(), 2, "이미 고른 단추는 바뀌지 않는다");
    core.apply_form_control_values_native(
        deltas.iter().map(|delta| (&delta.address, &delta.after)),
    )
    .unwrap();
    let after = radio_values(&core);
    assert_eq!(after.iter().filter(|value| **value == Some(1)).count(), 1);
    assert_eq!(
        core.form_control_state_native(&first.address)
            .unwrap()
            .value,
        Some(1)
    );
    core.apply_form_control_values_native(
        deltas.iter().map(|delta| (&delta.address, &delta.before)),
    )
    .unwrap();
    assert_eq!(radio_values(&core), before);
}

fn text_box(core: &mut DocumentCore) {
    core.create_shape_control_native(
        0,
        0,
        0,
        40_000,
        20_000,
        0,
        0,
        false,
        "InFrontOfText",
        "textbox",
        false,
        false,
        &[],
    )
    .unwrap();
}

fn text_box_paragraphs(document: &mut Document) -> &mut Vec<Paragraph> {
    let shape = document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|paragraph| &mut paragraph.controls)
        .find_map(|control| match control {
            Control::Shape(shape) => Some(shape),
            _ => None,
        })
        .unwrap();
    let text_box = shape.drawing_mut().unwrap().text_box.as_mut().unwrap();
    &mut text_box.paragraphs
}

/// 글상자 안의 양식도 이름·상태와 함께 읽고 값을 바꾼다.
#[test]
fn issue_10643_form_controls_in_a_text_box_can_be_changed() {
    let mut core = open(BASIC);
    text_box(&mut core);
    edit(&mut core, |document| {
        let moved = form_paragraph(document);
        *text_box_paragraphs(document) = vec![moved];
    });
    let entries: Vec<_> = core
        .form_controls_native()
        .unwrap()
        .into_iter()
        .filter(|entry| entry.in_text_box)
        .collect();
    assert!(!entries.is_empty());
    let page = read(&core, 0);
    let boxed: Vec<_> = forms(&page)
        .into_iter()
        .filter(|region| !address(region).position.cell_path.is_empty())
        .collect();
    assert_eq!(
        boxed
            .iter()
            .map(|region| FormAddress::from(&address(region)))
            .collect::<Vec<_>>(),
        entries
            .iter()
            .map(|entry| entry.address.clone())
            .collect::<Vec<_>>()
    );
    assert!(!page.limitations.contains(&Limit::OtherControlSemantics));
    let order = |kind| page.regions.iter().position(|region| region.kind == kind);
    assert!(
        order(PageTextRegionKind::TextBox)
            < page
                .regions
                .iter()
                .position(|region| region.key == boxed[0].key)
    );
    let checkbox = *boxed
        .iter()
        .find(|region| region.form.as_ref().unwrap().kind == Type::CheckBox)
        .unwrap();
    let anchor = checkbox.anchor.as_ref().unwrap();
    assert_eq!(
        anchor.cell_layouts.len() + 1,
        anchor.position.cell_path.len()
    );
    let old = checkbox.form.as_ref().unwrap().value.unwrap();
    let key = checkbox.key.clone();
    let checkbox = address(checkbox);

    let session = NativeDocumentSession::from_core(core);
    let selection =
        rhwp::native_host::form_control::form_edit_selection(&session, &checkbox).unwrap();
    let revision = session.revision();
    let mut editor = NativeEditor::new(session, selection).unwrap();
    let outcome = editor
        .execute_command(
            revision,
            NativeEditCommand::SetFormControl {
                form: checkbox,
                change: number(1 - old),
            },
        )
        .unwrap();
    let value = |editor: &NativeEditor| {
        read(editor.session().document(), 0)
            .regions
            .iter()
            .find(|region| region.key == key)
            .and_then(|region| region.form.as_ref()?.value)
    };
    assert_eq!(value(&editor), Some(1 - old));
    editor.undo(outcome.outcome.revision).unwrap();
    assert_eq!(value(&editor), Some(old));
}

/// 선택 상자가 든 문단.
fn form_paragraph(document: &Document) -> Paragraph {
    document.sections[0]
        .paragraphs
        .iter()
        .find(|paragraph| {
            paragraph.controls.iter().any(|control| {
                matches!(control, Control::Form(form) if form.form_type == FormType::CheckBox)
            })
        })
        .unwrap()
        .clone()
}

/// `inside`가 고른 문단 목록에 양식 문단과, 양식이 든 1×2 표 문단을 놓는다.
fn with_forms_inside(
    core: &mut DocumentCore,
    inside: impl FnOnce(&mut Document) -> &mut Vec<Paragraph>,
) {
    core.create_table_native(0, 0, 0, 1, 2).unwrap();
    edit(core, |document| {
        let form = form_paragraph(document);
        let paragraphs = &mut document.sections[0].paragraphs;
        let at = paragraphs
            .iter()
            .position(|paragraph| {
                let mut controls = paragraph.controls.iter();
                controls.any(|control| matches!(control, Control::Table(_)))
            })
            .unwrap();
        let mut table = paragraphs[at].clone();
        paragraphs[at]
            .controls
            .retain(|control| !matches!(control, Control::Table(_)));
        table
            .controls
            .retain(|control| matches!(control, Control::Table(_)));
        let Control::Table(own) = &mut table.controls[0] else {
            unreachable!()
        };
        own.cells[1].paragraphs = vec![form.clone()];
        // 저장된 세로 위치가 거꾸로면 글상자는 뒤 문단을 이어진 상자의 글로 본다.
        let mut paragraphs = vec![form, table];
        for (at, paragraph) in paragraphs.iter_mut().enumerate() {
            paragraph.line_segs[0].vertical_pos = at as i32 * 3000;
        }
        *inside(document) = paragraphs;
    });
}

/// 영역마다 따로 전달한 선택 상자를 하나씩 바꾸고 저장해도 남는지 본다.
fn check_forms_inside(core: &mut DocumentCore, container: PageTextRegionKind, outer: usize) {
    let page = read(core, 0);
    assert!(!page.limitations.contains(&Limit::OtherControlSemantics));
    let at = page
        .regions
        .iter()
        .position(|region| region.kind == container);
    let boxes: Vec<_> = page
        .regions
        .iter()
        .enumerate()
        .filter(|(_, region)| {
            let form = region.form.as_ref();
            form.is_some_and(|form| form.kind == Type::CheckBox)
                && !address(region).position.cell_path.is_empty()
        })
        .collect();
    let depths: Vec<_> = boxes
        .iter()
        .map(|(_, region)| address(region).position.cell_path.len())
        .collect();
    assert_eq!(depths, [outer, outer + 1], "바로 놓인 것과 표의 칸에 든 것");
    for (index, region) in boxes {
        assert!(at.is_none_or(|at| index > at), "담은 영역 뒤에 읽는다");
        assert!(region.anchor.as_ref().unwrap().cell_layouts.is_empty());
        let old = region.form.as_ref().unwrap().value.unwrap();
        assert_eq!(set(core, region, &number(1 - old)).unwrap(), 1);
        let target = FormAddress::from(&address(region));
        let shown = read(core, 0);
        let changed: Vec<_> = (page.regions.iter().zip(&shown.regions))
            .filter(|(old, new)| old.form != new.form)
            .map(|(old, _)| &old.key)
            .collect();
        assert_eq!(changed, [&region.key]);
        let saved = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
        let kept = saved.form_control_state_native(&target).unwrap();
        assert_eq!(kept.value, Some(1 - old), "저장해도 남는다");
        set(core, region, &number(old)).unwrap();
    }
}

#[test]
fn issue_10643_form_controls_in_a_header_or_footer_can_be_changed() {
    for (is_header, kind) in [
        (true, PageTextRegionKind::Header),
        (false, PageTextRegionKind::Footer),
    ] {
        let mut core = open(BASIC);
        core.create_header_footer_native(0, is_header, 0).unwrap();
        with_forms_inside(&mut core, |document| {
            document.sections[0]
                .paragraphs
                .iter_mut()
                .flat_map(|paragraph| &mut paragraph.controls)
                .find_map(Control::header_footer_paragraphs_mut)
                .unwrap()
        });
        let entries = core.form_controls_native().unwrap();
        assert!(entries.iter().any(|entry| entry.in_header_footer));
        assert!(entries.iter().any(|entry| !entry.in_header_footer));
        check_forms_inside(&mut core, kind, 1);

        // 머리말은 본문보다 먼저, 꼬리말은 나중에 읽는다.
        let page = read(&core, 0);
        let own = |region: &&PageTextRegion| !address(region).position.cell_path.is_empty();
        let edge = if is_header {
            forms(&page).first().is_some_and(own)
        } else {
            forms(&page).last().is_some_and(own)
        };
        assert!(edge);
        if is_header {
            assert_eq!(forms(&page)[0].node_index, 0);
        }
    }
}

#[test]
fn issue_10643_form_controls_in_a_table_of_a_text_box_can_be_changed() {
    let mut core = open(BASIC);
    text_box(&mut core);
    with_forms_inside(&mut core, text_box_paragraphs);
    check_forms_inside(&mut core, PageTextRegionKind::TextBox, 1);
}

/// 머리말 안의 글상자는 머리말의 글로 읽고, 그 안의 양식은 따로 바꿀 수 있다.
#[test]
fn issue_10643_form_controls_in_a_text_box_of_a_header_can_be_changed() {
    let mut core = open(BASIC);
    text_box(&mut core);
    with_forms_inside(&mut core, text_box_paragraphs);
    core.create_header_footer_native(0, true, 0).unwrap();
    edit(&mut core, |document| {
        let is_box = |control: &Control| matches!(control, Control::Shape(_));
        let paragraphs = &mut document.sections[0].paragraphs;
        let host = paragraphs
            .iter_mut()
            .find(|paragraph| paragraph.controls.iter().any(is_box))
            .unwrap();
        let mut moved = host.clone();
        moved.controls.retain(is_box);
        host.controls.retain(|control| !is_box(control));
        *paragraphs
            .iter_mut()
            .flat_map(|paragraph| &mut paragraph.controls)
            .find_map(Control::header_footer_paragraphs_mut)
            .unwrap() = vec![moved];
    });
    check_forms_inside(&mut core, PageTextRegionKind::Header, 2);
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
