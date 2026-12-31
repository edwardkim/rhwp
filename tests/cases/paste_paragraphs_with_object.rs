//! 관계형 검사. 첫 문단에 표·그림·도형이 든 여러 문단을 복사해 붙인 뒤 문단 순서와 개체가 든 문단을 검사한다.
//! 주석 갱신 2026-12-31T19:05:50+09:00 · 직전 변경 a0d7398aa4 2026-12-31T16:19:39+09:00.
//! 메모리에서 만든 문단의 API 계약이다. 실물 인쇄 좌표·픽셀·쪽수를 고정하지 않아 Native/fresh WASM 시각 수치는 비대상이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::Value;

const PNG: &[u8] = include_bytes!("../../assets/logo/logo-16.png");

#[derive(Clone, Copy, Debug)]
enum Object {
    Table,
    Picture,
    InlineShape,
    FloatingShape,
}

const OBJECTS: [Object; 4] = [
    Object::Table,
    Object::Picture,
    Object::InlineShape,
    Object::FloatingShape,
];

fn ok(text: &str) -> Value {
    let value: Value = serde_json::from_str(text).unwrap();
    assert_eq!(value["ok"], true, "{value}");
    value
}

/// 문단마다 글에 개체를 `#` 로 끼워 읽는다. 구역·단 정의는 뺀다.
fn paragraphs(core: &DocumentCore) -> Vec<String> {
    core.document().sections[0]
        .paragraphs
        .iter()
        .map(|para| {
            let objects: Vec<usize> = para
                .control_text_positions()
                .into_iter()
                .zip(&para.controls)
                .filter(|(_, control)| {
                    matches!(
                        control,
                        Control::Table(_) | Control::Picture(_) | Control::Shape(_)
                    )
                })
                .map(|(position, _)| position)
                .collect();
            let chars: Vec<char> = para.text.chars().collect();
            let mut out = String::new();
            for at in 0..=chars.len() {
                out.extend(
                    objects
                        .iter()
                        .filter(|&&position| position == at)
                        .map(|_| '#'),
                );
                out.extend(chars.get(at));
            }
            out
        })
        .collect()
}

/// `머리글 / 앞글자 / 둘째 / 셋째 / 받는곳` 에서 `앞` 뒤에 개체를 둔다.
fn fixture(object: Object) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let texts = ["머리글", "앞글자", "둘째", "셋째", "받는곳"];
    for (index, text) in texts.iter().enumerate() {
        if index > 0 {
            let end = texts[index - 1].chars().count();
            ok(&core
                .split_paragraph_native(0, index - 1, end, None)
                .unwrap());
        }
        core.insert_text_native(0, index, 0, text).unwrap();
    }
    let shape = |core: &mut DocumentCore, inline: bool| {
        core.create_shape_control_native(
            0,
            1,
            1,
            3000,
            2000,
            0,
            0,
            inline,
            "Square",
            "rectangle",
            false,
            false,
            &[],
        )
    };
    let made = match object {
        Object::Table => core.create_table_ex_native(0, 1, 1, 1, 1, true, None, None),
        Object::Picture => {
            core.insert_picture_native(0, 1, 1, &[], PNG, 3000, 3000, 16, 16, "png", "", None, None)
        }
        Object::InlineShape => shape(&mut core, true),
        Object::FloatingShape => shape(&mut core, false),
    };
    ok(&made.unwrap());
    assert_eq!(
        paragraphs(&core),
        ["머리글", "앞#글자", "둘째", "셋째", "받는곳"],
        "{object:?}"
    );
    core
}

#[test]
fn every_copied_paragraph_is_pasted_when_the_first_has_an_object() {
    for object in OBJECTS {
        let mut core = fixture(object);
        core.copy_selection_native(0, 1, 0, 3, 2).unwrap();
        assert!(core.clipboard_has_control_native());

        // `받는` 과 `곳` 사이에 붙인다. 첫 문단은 앞 글과, 끝 문단은 뒤 글과 이어진다.
        let result = ok(&core.paste_control_native(0, 4, 2).unwrap());
        let expected = [
            "머리글",
            "앞#글자",
            "둘째",
            "셋째",
            "받는앞#글자",
            "둘째",
            "셋째곳",
        ];
        assert_eq!(paragraphs(&core), expected, "{object:?}");
        assert_eq!(result["paraIdx"], 6, "{object:?}");
        assert_eq!(result["charOffset"], 2, "{object:?}: 붙인 글의 끝");

        // 두 형식으로 두 번씩 저장하고 다시 연다.
        for hwpx in [false, true] {
            let mut bytes = Vec::new();
            for round in 1..=2 {
                bytes = match (round, hwpx) {
                    (1, false) => core.export_hwp_with_adapter().unwrap(),
                    (1, true) => core.export_hwpx_native().unwrap(),
                    (_, false) => DocumentCore::from_bytes(&bytes)
                        .unwrap()
                        .export_hwp_with_adapter()
                        .unwrap(),
                    (_, true) => DocumentCore::from_bytes(&bytes)
                        .unwrap()
                        .export_hwpx_native()
                        .unwrap(),
                };
                let reopened = DocumentCore::from_bytes(&bytes).unwrap();
                assert_eq!(
                    paragraphs(&reopened),
                    expected,
                    "{object:?} hwpx={hwpx} {round}번째 저장"
                );
            }
        }
    }
}

#[test]
fn last_inline_table_advances_the_caret_but_not_the_text_offset() {
    let mut core = fixture(Object::Table);
    ok(&core
        .create_table_ex_native(0, 3, 1, 1, 1, true, None, None)
        .unwrap());
    core.copy_selection_native(0, 1, 0, 3, 2).unwrap();
    let result = ok(&core.paste_control_native(0, 4, 2).unwrap());
    assert_eq!(paragraphs(&core)[6], "셋#째곳");
    assert_eq!(result["charOffset"], 2);
    assert_eq!(result["logicalCharOffset"], 3);
}

#[test]
fn pasting_after_an_inline_object_splits_at_the_logical_caret() {
    // 캐럿은 개체도 한 자리로 센다. `앞#글자` 의 `글` 앞은 2 다.
    let mut core = fixture(Object::Table);
    core.copy_selection_native(0, 1, 0, 2, 2).unwrap();
    let result = ok(&core.paste_control_native(0, 1, 2).unwrap());
    assert_eq!(
        paragraphs(&core),
        ["머리글", "앞#앞#글자", "둘째글자", "둘째", "셋째", "받는곳"]
    );
    assert_eq!(
        (&result["paraIdx"], &result["charOffset"]),
        (&2.into(), &2.into())
    );
}

#[test]
fn a_single_copied_object_still_gets_its_own_paragraph() {
    for object in OBJECTS {
        let mut core = fixture(object);
        let control = core.document().sections[0].paragraphs[1].controls.len() - 1;
        core.copy_control_native(0, 1, &[], control).unwrap();
        let result = ok(&core.paste_control_native(0, 4, 3).unwrap());
        assert_eq!(result["controlIdx"], 0, "{object:?}");
        assert_eq!(result["paraIdx"], 5, "{object:?}");
        assert!(result["charOffset"].is_null(), "{object:?}");
        let after = paragraphs(&core);
        assert_eq!(
            after[..6],
            ["머리글", "앞#글자", "둘째", "셋째", "받는곳", "#"]
        );
    }
}
