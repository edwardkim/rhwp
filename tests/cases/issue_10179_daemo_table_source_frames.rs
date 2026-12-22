//! 관계형: 분할 표의 저장 프레임, 반복 제목 행 및 TAC 전치 글줄의 페이지 소유를 보존한다.
//! 원본 `samples/issue10180/daemo-supervision.hwp`, 독립 한컴 2024 Print
//! `pdf/issue10180/daemo-supervision-2024.pdf`, 전체 263쪽, 96dpi.
//! 이전 devel은 264쪽. 제목만 앞쪽에 남은 4개 표, 쪽 번호 제어 앞줄,
//! 100쪽 행 잔여 및 172·225쪽의 앞쪽 본문 줄을 개별 원본 좌표로 검증한다.
//! 최종 시각 검증: `mydocs/pr/assets/issues-oldest-batch18-20261222/10179/README.md`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;
use serde_json::{json, Value};

fn page_items(core: &DocumentCore, page: u32) -> Vec<Value> {
    let pages = core.dump_page_items_json(Some(page - 1));
    let page = &pages.as_array().expect("page array")[0];
    page["columns"]
        .as_array()
        .expect("columns")
        .iter()
        .flat_map(|column| column["items"].as_array().expect("items").iter().cloned())
        .collect()
}

fn page_body(core: &DocumentCore, page: u32) -> (BoundingBox, Vec<RenderNode>) {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let body = tree
        .root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("body");
    let nodes = body
        .children
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::Column(_)))
        .flat_map(|column| column.children.iter().cloned())
        .collect();
    (body.bbox, nodes)
}

fn table_top(core: &DocumentCore, page: u32, para: usize) -> (f64, f64) {
    let (body, nodes) = page_body(core, page);
    let node = nodes.iter().find(|node| matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para) && table.cell_context.is_none())).expect("source table");
    (body.y, node.bbox.y)
}

#[test]
fn stored_table_and_text_frames_follow_the_hancom_263_page_print() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10180/daemo-supervision.hwp");
    let mut core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("original HWP")).expect("document");
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 263, "독립 한컴 Print의 전체 쪽수");

    // The next page owns the complete heading. The table on page 200 fits whole,
    // so it has a Table item rather than a PartialTable item.
    for (page, para, expected_kind) in [
        (111, 23, "partialTable"),
        (163, 438, "partialTable"),
        (199, 723, "table"),
        (216, 901, "partialTable"),
    ] {
        let earlier = page_items(&core, page);
        assert!(
            !earlier.iter().any(|item| {
                matches!(item["kind"].as_str(), Some("table" | "partialTable"))
                    && item["paraIndex"] == para
            }),
            "{page}쪽 제목만 있는 첫 조각"
        );
        let next = page_items(&core, page + 1);
        let fragment = next
            .iter()
            .find(|item| item["kind"] == expected_kind && item["paraIndex"] == para)
            .unwrap_or_else(|| panic!("{}쪽 첫 표 조각: {para}", page + 1));
        if expected_kind == "partialTable" {
            assert_eq!(fragment["startRow"], 0, "제목 블록 전체를 다음 쪽에서 시작");
        }
    }

    // The stored page-number position line owns a 1,600 HU advance before the table.
    let (body, table) = table_top(&core, 67, 820);
    assert!(
        (table - body - (1600.0 + 141.0) / 75.0).abs() < 0.5,
        "쪽 번호 제어 앞줄의 물리 전진 보존"
    );

    // All ordinary content in row 33 was consumed on page 99; its physical band
    // continues on page 100 before row 34, without repeating the text.
    let next = page_items(&core, 100);
    let fragment = next
        .iter()
        .find(|item| item["kind"] == "partialTable" && item["paraIndex"] == 993)
        .expect("100쪽 종료 조각");
    assert_eq!(fragment["startRow"], 33);
    assert_eq!(fragment["endRow"], 35);
    assert_eq!(fragment["startCut"], json!([1, 1, 1, 1]));
    let (body, nodes) = page_body(&core, 100);
    let successor = nodes.iter().find(|node| matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(994))).expect("표 후속 저장 줄");
    assert!(
        (successor.bbox.y - body.y - 12139.0 / 75.0).abs() < 0.5,
        "후속 원본 저장 원점 닫힘"
    );

    // The visible text ends the preceding page; the table owns its saved zero on the next.
    for (page, para) in [(172, 453), (225, 916)] {
        let earlier = page_items(&core, page - 1);
        assert!(
            earlier.iter().any(|item| item["kind"] == "partialParagraph"
                && item["paraIndex"] == para
                && item["startLine"] == 0
                && item["endLine"] == 1),
            "앞 쪽 본문 줄의 소유를 보존"
        );
        let current = page_items(&core, page);
        assert!(
            !current
                .iter()
                .any(|item| item["kind"] == "partialParagraph" && item["paraIndex"] == para),
            "같은 본문을 다음 쪽에서 다시 그리지 않음"
        );
        let (body, table) = table_top(&core, page, para as usize);
        assert!(
            (table - body - 140.0 / 75.0).abs() < 0.5,
            "저장 vpos 0의 표 원점"
        );
    }
}
