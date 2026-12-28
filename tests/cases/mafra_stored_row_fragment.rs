//! 관계형·고정형 — 원본 HWPX와 독립 한컴 2020 Print의 6–9·27–29쪽 내용 소속을 비교한다.
//! 한컴 출력에서 6쪽의 안내 넷째 줄 뒤 빈 줄은 7쪽 몫이며, 27쪽의 안내 넷째 줄 뒤 문단은 28쪽 몫이다.
//! 주석 갱신 2026-12-09T04:40:07+09:00. 한컴 2020 Print, 96 DPI·PDFium·2px raw, Native / fresh WASM 순.
//! 6쪽 99.98/99.72%, 7쪽 99.96/99.32%, 8쪽 99.73/99.46%, 9쪽 97.77/97.37%.
//! 10쪽 99.99/99.67%, 11쪽 99.98/99.40%, 12쪽 99.96/99.65%.
//! 27쪽 99.30/98.95%, 28쪽 99.99/99.33%, 29쪽 99.99/99.70%. 전 29쪽 최저 97.77/97.37%.
//! 근거는 mydocs/pr/assets/agri-research/mafra-local-agri-rd-rfp-2027/README.md에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use serde_json::{json, Value};

const SOURCE: &str = "samples/hwpx/agri-research/mafra-local-agri-rd-rfp-2027.hwpx";

fn original() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SOURCE);
    let bytes = std::fs::read(path).expect("농림축산식품부 HWPX 원본");
    DocumentCore::from_bytes(&bytes).expect("원본 문서 조판")
}

fn partial_table(page: &Value, paragraph: u64) -> Option<&Value> {
    page["columns"]
        .as_array()?
        .iter()
        .filter_map(|column| column["items"].as_array())
        .flatten()
        .find(|item| item["kind"] == "partialTable" && item["paraIndex"] == paragraph)
}

#[test]
fn saved_opening_frame_carries_the_reset_line_in_both_directions() {
    let core = original();
    let pages = core.dump_page_items_json(None);
    assert_eq!(core.page_count(), 29, "한컴 Print의 쪽수");

    // 오른쪽 셀에서 안내 네 줄까지 현재 조각이 소유한다. 왼쪽의 완결 두 줄은 건드리지 않는다.
    let mut end_cuts = Vec::new();
    for (page, paragraph, label) in [(5usize, 10, "빈 줄 되감김"), (26, 21, "가시 줄 되감김")]
    {
        let opening = partial_table(&pages[page], paragraph).expect("앞 조각");
        let continuation = partial_table(&pages[page + 1], paragraph).expect("이어지는 조각");
        assert_eq!(opening["endRow"], 13, "{label} 분할 행");
        assert_eq!(continuation["startRow"], 12, "{label} 재개 행");
        assert_eq!(
            continuation["startCut"], opening["endCut"],
            "{label} 줄 보존"
        );
        end_cuts.push(opening["endCut"].clone());
    }
    assert_eq!(
        end_cuts,
        [json!([2, 4]), json!([2, 4])],
        "빈 줄과 가시 줄의 저장 경계"
    );

    // 7쪽의 빈 줄 높이가 보존되어 다음 과제 표가 8쪽에서 첫 행부터 시작한다.
    assert!(partial_table(&pages[6], 11).is_none());
    let next_table = partial_table(&pages[7], 11).expect("8쪽부터 새 과제 표");
    assert_eq!(next_table["startRow"], 0);
}

#[test]
fn hwp_export_keeps_the_blank_restart_and_the_next_project_on_their_pages() {
    let bytes = original()
        .export_hwp_with_adapter_snapshot()
        .expect("원본을 HWP로 저장");
    let core = DocumentCore::from_bytes(&bytes).expect("변환한 HWP 다시 열기");
    let pages = core.dump_page_items_json(None);
    let opening = partial_table(&pages[5], 10).expect("6쪽 앞 조각");
    let continuation = partial_table(&pages[6], 10).expect("7쪽 이어지는 조각");
    assert_eq!(opening["endCut"], json!([2, 4]), "빈 줄 앞에서 분할");
    assert_eq!(continuation["startCut"], opening["endCut"]);

    // 한컴 2020 Print에서는 두 형식 모두 8쪽에 과제 제목, 9쪽에 난방 문장이 나온다.
    // 빈 줄을 6쪽에 포함해도 전체 쪽수는 같으므로 실제 글이 놓인 쪽을 확인한다.
    for page in 7..=9 {
        let text = core
            .extract_page_text_native(page - 1)
            .expect("과제 표가 있는 쪽의 글")
            .split_whitespace()
            .collect::<String>();
        assert_eq!(
            text.contains("4.시설원예농가현장애로해결"),
            page == 8,
            "{page}쪽 제목"
        );
        assert_eq!(
            text.contains("시설원예농가의난방·환경관리또는"),
            page == 9,
            "{page}쪽 난방 문장"
        );
    }
}

fn table_in_fragment(node: &RenderNode, paragraph: usize) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::Table(table)
        if table.para_index == Some(paragraph) && table.control_index == Some(0))
    {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| table_in_fragment(child, paragraph))
}

fn text_bottom(node: &RenderNode) -> Option<f64> {
    if matches!(&node.node_type, RenderNodeType::TextRun(_)) {
        return Some(node.bbox.y + node.bbox.height);
    }
    node.children
        .iter()
        .filter_map(text_bottom)
        .reduce(f64::max)
}

#[test]
fn saved_middle_frame_closes_with_its_own_lines_and_cell_padding() {
    let core = original();
    let pages = core.dump_page_items_json(None);
    let opening = partial_table(&pages[9], 12).expect("10쪽 시작 조각");
    let middle = partial_table(&pages[10], 12).expect("11쪽 가운데 조각");
    let last = partial_table(&pages[11], 12).expect("12쪽 마지막 조각");
    assert_eq!(opening["endCut"], middle["startCut"]);
    assert_eq!(middle["startCut"], json!([2, 3]));
    assert_eq!(middle["endCut"], last["startCut"]);
    assert_eq!(middle["endCut"], json!([2, 42]));

    let Control::Table(source_table) = &core.document().sections[0].paragraphs[12].controls[0]
    else {
        panic!("다섯째 과제 표");
    };
    let source_cell = source_table
        .cells
        .iter()
        .find(|cell| cell.row == 12 && cell.col == 1)
        .expect("이어지는 연구내용 칸");
    let padding = source_cell.effective_padding(&source_table.padding);
    let page = core.build_page_render_tree(10).expect("11쪽 렌더 트리");
    let table = table_in_fragment(&page.root, 12).expect("11쪽의 실제 표 조각");
    let cell = table.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == 12 && cell.col == 1)
    }).expect("11쪽의 실제 연구내용 칸");
    let last_text_edge = text_bottom(cell).expect("조각의 마지막 글줄 상자");
    let cell_bottom = cell.bbox.y + cell.bbox.height;
    let expected_padding = hwpunit_to_px(i32::from(padding.bottom), 96.0);
    let rounding = hwpunit_to_px(2, 96.0);
    let gap = cell_bottom - last_text_edge;
    assert!(
        gap >= 0.0 && gap <= expected_padding + rounding,
        "현재 글줄 뒤에는 원본 칸의 아래 여백만 속한다: {gap:.5} > {expected_padding:.5}"
    );
}
