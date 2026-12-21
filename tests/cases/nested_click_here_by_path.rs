//! 검사 유형: 관계형. 표 안의 표에 있는 누름틀도 한 단계 표의 누름틀과 같게 속성을 읽고 고치고 지우는지 본다.
//! 주석 갱신 2026-12-17T14:10:00+09:00. 새 파일.
//! 입력은 테스트가 만드는 합성 문서다. 기대값은 넣은 속성과, 누름틀을 넣기 전의 글자다.
//!
//! `getFieldList` 는 깊이에 상관없이 누름틀을 돌려주는데 속성 조회와 수정은 한 단계까지만 찾았고,
//! 지우기에는 cellPath 를 받는 함수가 없었다.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;
use serde_json::{json, Value};

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn path_json(path: &[(usize, usize, usize)]) -> String {
    let entries: Vec<Value> = path
        .iter()
        .map(|&(control, cell, para)| {
            json!({"controlIndex": control, "cellIndex": cell, "cellParaIndex": para})
        })
        .collect();
    Value::from(entries).to_string()
}

/// `depth` 겹 표의 가장 안쪽 둘째 칸에 글과 누름틀 두 개를 넣는다.
fn nested(depth: usize) -> (HwpDocument, usize, Vec<(usize, usize, usize)>, [u32; 2]) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    let made = parsed(&doc.create_table_native(0, 0, 0, 2, 2).unwrap());
    let host = made["paraIdx"].as_u64().unwrap() as usize;
    let mut path = vec![(made["controlIdx"].as_u64().unwrap() as usize, 1, 0)];
    for _ in 1..depth {
        let inner = parsed(
            &doc.create_table_in_cell_by_path_native(0, host, &path, 0, 2, 2, None, None, true)
                .unwrap(),
        );
        path.last_mut().unwrap().2 = inner["cellParaIdx"].as_u64().unwrap() as usize;
        path.push((inner["controlIdx"].as_u64().unwrap() as usize, 1, 0));
    }
    doc.insert_text_in_cell_by_path(0, host, &path, 0, "앞뒤끝")
        .unwrap();
    let mut insert = |offset, name: &str| {
        let made = parsed(
            &doc.insert_click_here_field_at_by_path(
                0, host, &path, offset, "안내", "메모", name, true,
            )
            .unwrap(),
        );
        made["fieldId"].as_u64().unwrap() as u32
    };
    let second = insert(2, "둘째");
    let first = insert(1, "첫째");
    (doc, host, path, [first, second])
}

fn cell_para<'a>(
    doc: &'a HwpDocument,
    host: usize,
    path: &[(usize, usize, usize)],
) -> &'a Paragraph {
    let mut para = &doc.document().sections[0].paragraphs[host];
    for &(control, cell, inner) in path {
        let Control::Table(table) = &para.controls[control] else {
            panic!("표")
        };
        para = &table.cells[cell].paragraphs[inner];
    }
    para
}

fn names(doc: &HwpDocument) -> Vec<String> {
    parsed(&doc.get_field_list_json())
        .as_array()
        .unwrap()
        .iter()
        .map(|field| field["name"].as_str().unwrap().to_string())
        .collect()
}

fn round_trips(doc: &HwpDocument) -> [HwpDocument; 4] {
    let hwpx = HwpDocument::new(&doc.export_hwpx().unwrap()).unwrap();
    let hwp = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
    let hwpx_to_hwp = HwpDocument::new(&hwpx.export_hwp().unwrap()).unwrap();
    let hwp_to_hwpx = HwpDocument::new(&hwp.export_hwpx().unwrap()).unwrap();
    [hwpx, hwp, hwpx_to_hwp, hwp_to_hwpx]
}

fn field_id(doc: &HwpDocument, name: &str) -> u32 {
    parsed(&doc.get_field_list_json())
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["name"] == name)
        .unwrap()["fieldId"]
        .as_u64()
        .unwrap() as u32
}

#[test]
fn properties_are_read_and_updated_at_any_depth() {
    for depth in 1..=3 {
        let (mut doc, _, _, [first, second]) = nested(depth);
        assert_eq!(
            parsed(&doc.get_click_here_props(first)),
            json!({"ok": true, "guide": "안내", "memo": "메모", "name": "첫째", "editable": true}),
            "depth={depth}"
        );
        let updated = doc.update_click_here_props(first, "새 안내", "새 메모", "새 이름", false);
        assert_eq!(parsed(&updated), json!({"ok": true}), "depth={depth}");

        let expected = json!({
            "ok": true, "guide": "새 안내", "memo": "새 메모", "name": "새 이름", "editable": false
        });
        assert_eq!(parsed(&doc.get_click_here_props(first)), expected);
        assert_eq!(parsed(&doc.get_click_here_props(second))["name"], "둘째");
        for saved in round_trips(&doc) {
            let id = field_id(&saved, "새 이름");
            assert_eq!(
                parsed(&saved.get_click_here_props(id)),
                expected,
                "depth={depth}"
            );
            assert_eq!(names(&saved), ["새 이름", "둘째"], "depth={depth}");
        }
    }
}

#[test]
fn an_unknown_field_changes_nothing() {
    let (doc, ..) = nested(2);
    let mut doc = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
    let before = doc.export_hwp().unwrap();
    assert_eq!(
        parsed(&doc.get_click_here_props(99_999)),
        json!({"ok": false})
    );
    assert_eq!(
        parsed(&doc.update_click_here_props(99_999, "a", "b", "c", true)),
        json!({"ok": false})
    );
    assert!(doc.document().sections[0].raw_stream.is_some());
    assert_eq!(doc.export_hwp().unwrap(), before);
}

#[test]
fn removal_by_path_deletes_only_that_field_at_any_depth() {
    for depth in 1..=3 {
        let (mut doc, host, path, _) = nested(depth);
        let removed = doc.remove_field_at_by_path_api(0, host as u32, &path_json(&path), 1);
        assert_eq!(parsed(&removed), json!({"ok": true}), "depth={depth}");
        assert_eq!(names(&doc), ["둘째"], "depth={depth}");
        assert_eq!(cell_para(&doc, host, &path).text, "앞뒤끝");
        assert!(!cell_para(&doc, host, &path).line_segs.is_empty());
        for saved in round_trips(&doc) {
            assert_eq!(names(&saved), ["둘째"], "depth={depth}");
        }
        let removed = doc.remove_field_at_by_path_api(0, host as u32, &path_json(&path), 2);
        assert_eq!(parsed(&removed), json!({"ok": true}), "depth={depth}");
        assert!(names(&doc).is_empty());
    }
}

#[test]
fn removal_drops_the_value_and_keeps_the_text_around_it() {
    let (mut doc, host, path, [first, _]) = nested(2);
    doc.set_field_value_by_id(first, "채운 값").unwrap();
    assert_eq!(cell_para(&doc, host, &path).text, "앞채운 값뒤끝");
    doc.remove_field_at_by_path(0, host, &path, 2).unwrap();
    assert_eq!(cell_para(&doc, host, &path).text, "앞뒤끝");
    assert_eq!(names(&doc), ["둘째"]);
}

#[test]
fn the_active_field_follows_the_removal() {
    let (mut doc, host, path, _) = nested(2);
    // 뒤 누름틀이 활성이면 컨트롤 번호가 당겨져도 같은 누름틀을 계속 가리킨다.
    assert!(doc.set_active_field_by_path(0, host, &path, 2));
    doc.remove_field_at_by_path(0, host, &path, 1).unwrap();
    assert!(!doc.set_active_field_by_path(0, host, &path, 2));
    // 활성 누름틀을 지우면 활성 상태도 풀린다.
    doc.remove_field_at_by_path(0, host, &path, 2).unwrap();
    doc.insert_click_here_field_at_by_path(0, host, &path, 2, "안내", "", "셋째", true)
        .unwrap();
    assert!(doc.set_active_field_by_path(0, host, &path, 2));
}

#[test]
fn a_wrong_position_fails_without_changing_the_document() {
    let (doc, host, path, _) = nested(2);
    let mut doc = HwpDocument::new(&doc.export_hwp().unwrap()).unwrap();
    let before = doc.export_hwp().unwrap();
    let outside = [path[0], (path[1].0, 99, 0)];
    for (path, offset) in [
        (path_json(&path), 0),
        (path_json(&outside), 1),
        ("[]".to_string(), 1),
        ("깨진 경로".to_string(), 1),
    ] {
        let result = parsed(&doc.remove_field_at_by_path_api(0, host as u32, &path, offset));
        assert_eq!(result["ok"], false, "{path} {offset}");
        assert!(result["error"].is_string());
    }
    assert!(doc.document().sections[0].raw_stream.is_some());
    assert_eq!(doc.export_hwp().unwrap(), before);
}
