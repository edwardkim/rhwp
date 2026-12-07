//! [Issue #10011] 글자 겹침을 고칠 때, 문서에 저장된 내부 글자 크기는 그대로 다시 받는다.
//!
//! 한/글이 만든 저장소 표본 `samples/char_overlap/hancom-mac-shapes.hwpx`에는 내부 글자
//! 크기(`charSz`)가 3인 겹침이 있다. `get_compose_control_native`는 이 값을 `innerSize: 3`으로
//! 돌려주지만 `set_compose_control_native`는 −8~2 밖이라며 거절해, 모양만 바꾸는 편집도 할 수 없었다.
//! 새로 넣는 겹침의 범위(−8~2)는 그대로다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::Value;

const SAMPLES: [&str; 2] = [
    "samples/char_overlap/hancom-mac-shapes.hwpx",
    "samples/char_overlap/hancom-mac-shapes.hwp",
];

fn open(path: &str) -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
    DocumentCore::from_bytes(&bytes).unwrap()
}

/// 본문에서 내부 글자 크기가 `size`인 첫 겹침의 (문단, 컨트롤).
fn overlap_sized(core: &DocumentCore, size: i8) -> Option<(usize, usize)> {
    core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(para, p)| {
            p.controls
                .iter()
                .position(|c| matches!(c, Control::CharOverlap(o) if o.inner_char_size == size))
                .map(|ctrl| (para, ctrl))
        })
}

fn get(core: &DocumentCore, para: usize, ctrl: usize) -> Value {
    serde_json::from_str(&core.get_compose_control_native(0, para, ctrl).unwrap()).unwrap()
}

#[test]
fn setting_a_stored_overlap_keeps_its_stored_size() {
    let mut broken = Vec::new();
    for path in SAMPLES {
        let mut core = open(path);
        let Some((para, ctrl)) = overlap_sized(&core, 3) else {
            broken.push(format!("{path}: 크기 3 겹침 없음"));
            continue;
        };
        let mut value = get(&core, para, ctrl);
        assert_eq!(value["innerSize"], 3, "{path}");
        let shape = (value["shape"].as_u64().unwrap() + 1) % 14;
        value["shape"] = shape.into();
        if let Err(e) = core.set_compose_control_native(0, para, ctrl, &value.to_string()) {
            broken.push(format!("{path}: 모양만 바꾼 set 거절: {e}"));
            continue;
        }
        let want = value.clone();
        if get(&core, para, ctrl) != want {
            broken.push(format!("{path}: 편집 직후 {}", get(&core, para, ctrl)));
        }
        for (label, bytes) in [
            ("export_hwp_native", core.export_hwp_native().unwrap()),
            ("export_hwpx_native", core.export_hwpx_native().unwrap()),
        ] {
            let saved = DocumentCore::from_bytes(&bytes).unwrap();
            if get(&saved, para, ctrl) != want {
                broken.push(format!("{path} {label}: {}", get(&saved, para, ctrl)));
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn new_sizes_outside_the_range_are_still_refused() {
    for path in SAMPLES {
        let mut core = open(path);
        let (para, ctrl) = overlap_sized(&core, 3).expect("크기 3 겹침");
        let mut value = get(&core, para, ctrl);
        value["innerSize"] = 4.into();
        assert!(
            core.set_compose_control_native(0, para, ctrl, &value.to_string())
                .is_err(),
            "{path}: 저장값과 다른 4"
        );
        let insert = r#"{"text":"12","shape":1,"innerSize":3,"overlap":false}"#;
        assert!(
            core.insert_char_overlap_native(0, para, 0, insert).is_err(),
            "{path}: 새로 넣는 3"
        );
        assert_eq!(get(&core, para, ctrl)["innerSize"], 3, "{path}");
    }
}
