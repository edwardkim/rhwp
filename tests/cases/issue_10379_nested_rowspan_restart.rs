//! #10379: 세로 병합이 시작되는 행의 옆 칸은 저장된 문단 경계에서 나뉜다.
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

const INPUT: &[u8] = include_bytes!("../../samples/issue-10379/nested-rowspan-restart.hwp");

#[test]
fn nested_rowspan_preserves_sibling_paragraph_restart() {
    let pages = page_text(INPUT);
    assert_eq!(
        pages,
        [
            "A1 Slot 1 A2 Slot 2 A3 Slot 3 Group Red Blue Green Violet",
            "Grey Gold Silver Orange End Y End Z"
        ]
    );
}

fn table_in(paragraphs: &mut [Paragraph]) -> &mut Table {
    paragraphs
        .iter_mut()
        .flat_map(|p| &mut p.controls)
        .find_map(|ctrl| match ctrl {
            Control::Table(t) => Some(t.as_mut()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn declared_frame_ends_before_span_start() {
    let mut doc = rhwp::parser::parse_document(INPUT).unwrap();
    let section = &mut doc.sections[0];
    section.raw_stream = None;
    let outer = table_in(&mut section.paragraphs);
    let inner = table_in(&mut outer.cells[0].paragraphs);
    // 첫 세 행이 저장된 개체 높이를 모두 채우면 넷째 행은 다음 쪽에서 시작한다.
    let height: u32 = (0..3)
        .map(|row| {
            inner
                .cells
                .iter()
                .filter(|c| c.row == row)
                .map(|c| c.height)
                .max()
                .unwrap()
        })
        .sum();
    let declared = height + 2 * inner.cell_spacing as u32;
    assert_ne!(inner.common.height, declared);
    inner.common.height = declared;
    inner.raw_ctrl_data[16..20].copy_from_slice(&declared.to_le_bytes());
    let bytes = rhwp::serializer::serialize_document(&doc).unwrap();
    let mut stored = rhwp::parser::parse_document(&bytes).unwrap();
    let outer = table_in(&mut stored.sections[0].paragraphs);
    assert_eq!(
        table_in(&mut outer.cells[0].paragraphs).common.height,
        declared
    );
    let pages = page_text(&bytes);
    assert_eq!(pages[0], "A1 Slot 1 A2 Slot 2 A3 Slot 3");
    assert!(pages[1].starts_with("Group Red"), "{pages:?}");
}

fn page_text(bytes: &[u8]) -> Vec<String> {
    let doc = HwpDocument::new(bytes).unwrap();
    let pages: Vec<_> = (0..doc.page_count())
        .map(|page| {
            let layout: serde_json::Value =
                serde_json::from_str(&doc.get_page_text_layout(page).unwrap()).unwrap();
            layout["runs"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|run| run["text"].as_str().unwrap().split_whitespace())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    pages
}
