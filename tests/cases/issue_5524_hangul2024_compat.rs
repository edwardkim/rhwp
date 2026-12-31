//! 관계형·고정형. 저장 줄과 그림 아래 공백의 관계 및 독립 인쇄 PDF의 표 좌표를 검사한다.
//! 이 주석을 2026-12-31 01:54 KST에 갱신했다.
//! 직전 파일 변경은 2026-12-06T01:16:15+09:00의 399b7be16e638cd5b72b6c846db6f3da372b360c 커밋이다.
//! 2026-12-05에 96 DPI PDFium 출력에서 2px raw 내용 실루엣을 측정했다.
//! Native Skia와 fresh WASM 순서로 19쪽은 99.91%와 99.99%, 21쪽은 99.85%와 99.90%다.
//! 45쪽은 99.99%와 99.99%, 46쪽은 99.99%와 100.00%, 53쪽은 99.98%와 99.99%다.
//! 66쪽 전체의 최저는 Native Skia 97.77%, fresh WASM 95.16%다.
//! 측정 자료는 mydocs/pr/assets/issue_5524_tac-img-02-saved-layout/README.md에 있다.
//!
//! [#5524] 표 앞 제어 줄이 있는 첫 표의 계약(문서 이슈 #1251 후속).
//!
//! 저장본의 첫 문단은 쪽 번호·머리말 제어 줄(1600HU)과 레터헤드 표 줄을 따로 갖는다.
//! 한글 2024 는 빌드에 따라 이 앞 줄을 다르게 둔다. 13.0.0.564 는 줄을 없애 표를 21.5px 위에
//! 놓고, 13.0.0.4225 는 저장 줄 그대로 둔다. 기준 인쇄본은 13.0.0.4225 이며
//! pdf/issue5524/letterhead-2024.pdf 다. 이 인쇄본은 pi13(공백 일곱 자)을 2쪽 첫 줄에 둔다.
//! 2026-12-30~31 코드 792070911e, 96 DPI, --compat 2024, 보정 전 2px 실루엣 Native / fresh WASM:
//! 1쪽 99.88% / 99.88%, 전체 2쪽 최저 99.88%(1쪽) / 99.85%(2쪽).
//! 증거 mydocs/pr/assets/docs1251/{native,wasm}/letterhead_*.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::wasm_api::HwpDocument;

fn sample_bytes() -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue5524_hangul2024_compat_letterhead.hwp"),
    )
    .expect("sample")
}

/// 문단이 처음 등장하는 1-기반 쪽 번호.
fn para_page(doc: &HwpDocument, target_pi: u64) -> u64 {
    let v = doc.dump_page_items_json(None);
    // dump_page_items_json 은 쪽 배열 자체를 돌려준다 (CLI 가 "pages" 로 감싼다).
    let pages = v.as_array().expect("pages array");
    for (pg_idx, page) in pages.iter().enumerate() {
        for col in page["columns"].as_array().expect("columns") {
            for item in col["items"].as_array().expect("items") {
                if item["paraIndex"].as_u64() == Some(target_pi) {
                    return (pg_idx as u64) + 1;
                }
            }
        }
    }
    panic!("pi {target_pi} 미배치");
}

#[test]
fn control_line_above_the_letterhead_keeps_the_saved_page_break() {
    let mut doc = HwpDocument::from_bytes(&sample_bytes()).expect("parse");
    // 저장 vpos 가 되감기는 pi13 은 2022 계열과 2024 조판 모두 2쪽을 연다.
    for compat in [false, true, false] {
        doc.set_hangul2024_compat(compat);
        assert_eq!(para_page(&doc, 13), 2, "compat 2024 = {compat}");
        assert_eq!(doc.page_count(), 2);
    }
}

#[test]
fn letterhead_table_starts_below_its_control_line_in_2024() {
    use rhwp::document_core::DocumentCore;
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn find<'a>(
        node: &'a RenderNode,
        hit: &impl Fn(&RenderNodeType) -> bool,
    ) -> Option<&'a RenderNode> {
        if hit(&node.node_type) {
            return Some(node);
        }
        node.children.iter().find_map(|child| find(child, hit))
    }

    let mut doc = DocumentCore::from_bytes(&sample_bytes()).expect("parse");
    doc.set_hangul2024_compat(true);
    let line = &doc.document().sections[0].paragraphs[0].line_segs[1];
    assert_eq!(line.vertical_pos, 1600);
    let tree = doc.build_page_render_tree(0).expect("first page");
    let column = find(&tree.root, &|kind| {
        matches!(kind, RenderNodeType::Column(0))
    })
    .unwrap();
    let table = find(
        &tree.root,
        &|kind| matches!(kind, RenderNodeType::Table(table) if table.para_index == Some(0)),
    )
    .unwrap();
    // 표 줄의 저장 원점에 표의 바깥 위 여백 283HU 를 더한다.
    let expected = column.bbox.y + f64::from(line.vertical_pos + 283) / 75.0;
    assert!(
        (table.bbox.y - expected).abs() < 0.1,
        "{} {expected}",
        table.bbox.y
    );
}

#[test]
fn hwpx_stored_tac_rows_keep_their_2024_print_positions() {
    use rhwp::document_core::DocumentCore;
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn table_y(node: &RenderNode, paragraph: usize) -> Option<f64> {
        if matches!(&node.node_type, RenderNodeType::Table(table)
            if table.para_index == Some(paragraph) && table.cell_context.is_none())
        {
            return Some(node.bbox.y);
        }
        node.children
            .iter()
            .find_map(|child| table_y(child, paragraph))
    }

    let bytes =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/tac-img-02.hwpx"))
            .expect("sample");
    let mut doc = DocumentCore::from_bytes(&bytes).expect("parse");
    doc.set_hangul2024_compat(true);

    // p19 follows a negative line-spacing table. The other pages preserve the
    // prefix rows and the blank line at the next saved page's origin.
    // Coordinates are the table ink tops in the Hancom 2024 print reference,
    // in HWP units from the page top (including each table's outer margin).
    for (page, paragraph, top_hu) in [
        (19, 290, 52_092),
        (45, 732, 32_600),
        (46, 738, 8_028),
        (53, 841, 32_464),
        (53, 845, 56_227),
    ] {
        let tree = doc.build_page_render_tree(page - 1).expect("render tree");
        let y = table_y(&tree.root, paragraph).expect("table on its saved page");
        let expected = f64::from(top_hu) / 75.0;
        assert!(
            (y - expected).abs() <= 0.5,
            "page {page}, paragraph {paragraph}: {y:.3}px, expected {expected:.3}px"
        );
    }
}

#[test]
fn hwpx_saved_blank_row_stays_below_full_width_square_picture() {
    use rhwp::document_core::DocumentCore;
    use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

    fn bounds<'a>(
        node: &'a RenderNode,
        predicate: &impl Fn(&RenderNodeType) -> bool,
    ) -> Option<&'a BoundingBox> {
        if predicate(&node.node_type) {
            return Some(&node.bbox);
        }
        node.children
            .iter()
            .find_map(|child| bounds(child, predicate))
    }

    let bytes =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/tac-img-02.hwpx"))
            .expect("sample");
    let mut doc = DocumentCore::from_bytes(&bytes).expect("parse");
    doc.set_hangul2024_compat(true);
    let tree = doc.build_page_render_tree(20).expect("render page 21");
    let picture = bounds(&tree.root, &|kind| {
        matches!(kind, RenderNodeType::Image(image)
            if image.para_index == Some(330) && image.control_index == Some(0))
    })
    .expect("square picture on its saved page");
    let text_row = |paragraph| {
        bounds(&tree.root, &|kind| {
            matches!(kind, RenderNodeType::TextLine(line) if line.para_index == Some(paragraph))
        })
        .expect("row on its saved page")
    };
    let blank = text_row(331);
    let title = text_row(332);
    assert!(
        (blank.y - (picture.y + picture.height)).abs() <= 0.5,
        "blank row starts at {} but picture ends at {}",
        blank.y,
        picture.y + picture.height
    );
    // The original paragraph occupies 1300 HU and advances by another 780 HU.
    let stored_advance_px = 2080.0 / 75.0;
    assert!((title.y - blank.y - stored_advance_px).abs() <= 0.5);
}
