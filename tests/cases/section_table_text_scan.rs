//! 검사 유형: 관계형. 같은 표를 첫 구역과 둘째 구역에 두었을 때 글·컨트롤 조회가 같은 내용을 내는지 본다.
//! 주석 갱신 2026-12-16T15:00:00+09:00. 새 파일이라 직전 커밋은 없다.
//! 입력은 테스트가 만드는 합성 문서와 `samples/table-ipc.hwp`다. 화면 좌표와 글자 모양은 검사하지 않는다.
//!
//! 본문 문단 번호는 커서 좌표에서는 구역을 가로질러 이어지고, 리스트 표의 호스트 문단에서는
//! 구역 안 번호다. 둘을 섞으면 둘째 구역부터 표·글상자 안의 글이 조용히 빠진다.

use rhwp::document_core::DocumentCore;
use serde_json::Value;

fn parse(json: &str) -> Value {
    serde_json::from_str(json).expect("JSON")
}

/// 두 구역 문서의 `table_section` 구역에 중첩 표를 넣는다.
fn two_sections_with_nested_table(table_section: usize) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core.insert_text_native(0, 0, 0, "첫구역")
        .expect("첫 구역 글");
    core.split_section_native(0, 0, 3).expect("구역 나누기");
    core.insert_text_native(1, 0, 0, "둘째구역")
        .expect("둘째 구역 글");
    let end = core.document().sections[table_section].paragraphs[0]
        .text
        .chars()
        .count();
    let table = parse(
        &core
            .create_table_native(table_section, 0, end, 1, 1)
            .expect("바깥 표"),
    );
    let host = table["paraIdx"].as_u64().expect("표 문단") as usize;
    let control = table["controlIdx"].as_u64().expect("표 컨트롤") as usize;
    core.insert_text_in_cell_native(table_section, host, control, 0, 0, 0, "바깥칸")
        .expect("바깥 칸 글");
    let inner = parse(
        &core
            .create_table_in_cell_by_path_native(
                table_section,
                host,
                &[(control, 0, 0)],
                3,
                1,
                1,
                None,
                None,
                true,
            )
            .expect("안쪽 표"),
    );
    let path: Vec<(usize, usize, usize)> = inner["cellPath"]
        .as_array()
        .expect("안쪽 칸 경로")
        .iter()
        .map(|step| {
            let at = |key: &str| step[key].as_u64().expect("경로 번호") as usize;
            (at("controlIndex"), at("cellIndex"), at("cellParaIndex"))
        })
        .collect();
    core.insert_text_in_cell_by_path(table_section, host, &path, 0, "안쪽칸")
        .expect("안쪽 칸 글");
    core
}

fn table_controls(core: &DocumentCore) -> Vec<(u64, u64)> {
    parse(&core.controls_json())
        .as_array()
        .expect("컨트롤 목록")
        .iter()
        .filter(|c| c["ctrlId"] == "tbl")
        .map(|c| (c["list"].as_u64().unwrap(), c["para"].as_u64().unwrap()))
        .collect()
}

#[test]
fn table_text_is_read_in_every_section() {
    for section in 0..2 {
        let core = two_sections_with_nested_table(section);
        let text = parse(&core.text_file_unicode_json());
        let text = text.as_str().expect("글");
        for expected in ["첫구역", "둘째구역", "바깥칸", "안쪽칸"] {
            assert_eq!(
                text.matches(expected).count(),
                1,
                "{section}번 구역 표의 {expected}: {text:?}"
            );
        }
        // `TEXT` 형식도 같은 글을 쓴다. 이 글자들은 모두 CP949에 있다.
        assert_eq!(parse(&core.text_file_json()).as_str(), Some(text));
    }
}

#[test]
fn scan_states_do_not_depend_on_the_section() {
    let states = |section: usize| -> Vec<(u64, String)> {
        let items = parse(&two_sections_with_nested_table(section).scan_items_json());
        let items = items.as_array().expect("훑기 항목").clone();
        let from = items
            .iter()
            .position(|i| i["text"].as_str().unwrap().starts_with("바깥칸"))
            .expect("바깥 칸 항목");
        items[from..from + 3]
            .iter()
            .map(|i| {
                (
                    i["state"].as_u64().unwrap(),
                    i["text"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    };
    let first = states(0);
    assert_eq!(first[0].0, 4, "본문에서 표로 들어간다");
    assert_eq!(
        first[1],
        (3, String::new()),
        "같은 칸의 다음 문단에 안쪽 표가 있다"
    );
    assert_eq!(
        first[2],
        (5, "안쪽칸\r\n".to_string()),
        "칸 안의 표로 들어간다"
    );
    assert_eq!(states(1), first);
}

#[test]
fn nested_table_is_listed_in_every_section() {
    for section in 0..2 {
        let core = two_sections_with_nested_table(section);
        let tables = table_controls(&core);
        assert_eq!(tables.len(), 2, "{section}번 구역: {tables:?}");
        assert_eq!(tables[0].0, 0, "바깥 표는 본문에 있다");
        assert_ne!(tables[1].0, 0, "안쪽 표는 칸 리스트에 있다");
    }
    // 본문 문단 번호는 그대로 구역을 가로질러 센다.
    let core = two_sections_with_nested_table(1);
    let before = core.document().sections[0].paragraphs.len() as u64;
    assert!(table_controls(&core)[0].1 >= before);
}

#[test]
fn sample_table_text_after_the_first_section_is_read() {
    let core = DocumentCore::from_bytes(include_bytes!("../../samples/table-ipc.hwp"))
        .expect("table-ipc.hwp");
    assert!(core.document().sections.len() > 1);
    let text = parse(&core.text_file_unicode_json());
    let text = text.as_str().expect("글");
    let mut cells = 0;
    for section in &core.document().sections {
        for para in &section.paragraphs {
            for control in &para.controls {
                let rhwp::model::control::Control::Table(table) = control else {
                    continue;
                };
                for cell in &table.cells {
                    for cell_para in &cell.paragraphs {
                        if cell_para.controls.is_empty() && !cell_para.text.trim().is_empty() {
                            cells += 1;
                            assert!(text.contains(&cell_para.text), "{:?}", cell_para.text);
                        }
                    }
                }
            }
        }
    }
    assert!(cells > 100, "표 글이 있는 표본이어야 한다: {cells}");
}
