//! 관계형 — 떠 있는 표를 다른 문단으로 옮겨 붙이면 표 하나가 내용·이름 기록과 함께 그 문단에 속하고,
//! 저장했다가 다시 열어도 남는다. 옮길 수 없는 자리는 문서를 바꾸지 않고 거절한다.
//! 주석 갱신: 2026-12-27 KST. 새 파일이라 직전 변경이 없다.
//! 합성 문서의 소속·개수·위치값만 본다(좌표·쪽수를 고정하지 않으므로 시각 측정 해당 없음).
//! 기대값 근거: 한/글 2022 는 떠 있는 표를 끌어 놓으면 조판 부호를 놓은 자리의 문단으로 옮긴다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;

/// 문단 다섯 개(「문단1」…「문단5」)에서 둘째 문단에 2×2 표를 띄운 문서와 그 표의 (문단, 컨트롤) 번호.
fn five_paragraphs_with_table() -> (DocumentCore, usize, usize) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    for i in 0..5 {
        core.insert_text_native(0, i, 0, &format!("문단{}", i + 1))
            .expect("글자");
        if i < 4 {
            core.split_paragraph_native(0, i, 3, None)
                .expect("문단 나누기");
        }
    }
    let made = core
        .create_table_ex_native(0, 1, 0, 2, 2, false, Some(&[7000, 7000]), None)
        .expect("떠 있는 표");
    let made: serde_json::Value = serde_json::from_str(&made).unwrap();
    let host = made["paraIdx"].as_u64().unwrap() as usize;
    let ci = made["controlIdx"].as_u64().unwrap() as usize;
    core.insert_text_in_cell_native(0, host, ci, 3, 0, 0, "끝 칸")
        .expect("칸 글자");
    (core, host, ci)
}

fn texts(core: &DocumentCore) -> Vec<String> {
    let paras = &core.document().sections[0].paragraphs;
    paras.iter().map(|p| p.text.clone()).collect()
}

fn paragraph_named(core: &DocumentCore, text: &str) -> usize {
    texts(core)
        .iter()
        .position(|t| t == text)
        .expect("이름 있는 문단")
}

/// 본문 표마다 (붙은 문단 번호, 문단 글, 표).
fn tables(core: &DocumentCore) -> Vec<(usize, &str, &Table)> {
    core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .flat_map(|(i, p)| {
            p.controls.iter().filter_map(move |c| match c {
                Control::Table(t) => Some((i, p.text.as_str(), &**t)),
                _ => None,
            })
        })
        .collect()
}

fn relocated(core: &DocumentCore) -> (usize, String, i32, i32, String) {
    let found = tables(core);
    assert_eq!(found.len(), 1, "표는 하나뿐이다");
    let (para, text, table) = found[0];
    (
        para,
        text.to_string(),
        table.common.horizontal_offset as i32,
        table.common.vertical_offset as i32,
        table.cells[3].paragraphs[0].text.clone(),
    )
}

#[test]
fn floating_table_moves_to_another_paragraph_and_survives_saving() {
    let (mut core, host, ci) = five_paragraphs_with_table();
    let target = paragraph_named(&core, "문단4");
    assert_ne!(host, target);
    let before = texts(&core);
    let name = vec![1u8, 2, 3, 4];
    {
        let para = &mut core.document_mut().sections[0].paragraphs[host];
        while para.ctrl_data_records.len() < para.controls.len() {
            para.ctrl_data_records.push(None);
        }
        para.ctrl_data_records[ci] = Some(name.clone());
    }
    let reply = core
        .relocate_floating_control_native(0, host, &[], ci, 0, target, 0, &[], 1200, 900)
        .expect("넷째 문단으로 옮기기");
    let reply: serde_json::Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(reply["paraIdx"], target);
    assert_eq!(reply["cellPath"], serde_json::json!([]));

    let expected = (target, "문단4".to_string(), 1200, 900, "끝 칸".to_string());
    assert_eq!(relocated(&core), expected);
    let new_ci = reply["controlIdx"].as_u64().unwrap() as usize;
    let paras = &core.document().sections[0].paragraphs;
    assert_eq!(
        paras[target].ctrl_data_records[new_ci],
        Some(name),
        "딸린 기록"
    );
    assert_eq!(texts(&core), before, "문단의 글과 순서는 그대로");

    let hwp = DocumentCore::from_bytes(&core.export_hwp_native().expect("hwp 저장")).unwrap();
    assert_eq!(relocated(&hwp), expected, "hwp 로 저장한 뒤");
    let hwpx = DocumentCore::from_bytes(&core.export_hwpx_native().expect("hwpx 저장")).unwrap();
    assert_eq!(relocated(&hwpx), expected, "hwpx 로 저장한 뒤");
}

#[test]
fn relocation_rejects_its_own_cell_and_other_kinds_without_changing_the_document() {
    let (mut core, host, ci) = five_paragraphs_with_table();
    let target = paragraph_named(&core, "문단4");
    let before = relocated(&core);
    assert!(
        core.relocate_floating_control_native(0, host, &[], ci, 0, host, 0, &[(ci, 0, 0)], 0, 0)
            .is_err(),
        "자기 칸"
    );
    assert!(
        core.relocate_floating_control_native(0, host, &[], ci, 0, 99, 0, &[], 0, 0)
            .is_err(),
        "없는 문단"
    );
    assert!(
        core.relocate_floating_picture_native(0, host, &[], ci, 0, target, 0, &[], 0, 0)
            .is_err(),
        "그림 전용 명령은 표를 받지 않는다"
    );
    assert_eq!(relocated(&core), before);

    let made = core
        .create_table_ex_native(0, target, 0, 1, 1, true, Some(&[7000]), None)
        .expect("글자처럼 취급하는 표");
    let made: serde_json::Value = serde_json::from_str(&made).unwrap();
    let inline_para = made["paraIdx"].as_u64().unwrap() as usize;
    let inline = made["controlIdx"].as_u64().unwrap() as usize;
    assert!(
        core.relocate_floating_control_native(0, inline_para, &[], inline, 0, 0, 0, &[], 0, 0)
            .is_err(),
        "글자처럼 취급하는 표"
    );
    assert_eq!(tables(&core).len(), 2);
}
