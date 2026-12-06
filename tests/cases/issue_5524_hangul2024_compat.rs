//! 관계형·고정형. 저장 줄과 그림 아래 공백의 관계 및 독립 인쇄 PDF의 표 좌표를 검사한다.
//! 이 주석을 2026-12-05T21:16:53+09:00에 갱신했다.
//! 직전 파일 변경은 2026-12-05T19:21:45+09:00의 92eeb60b54f8c9f49338b021159ff1bd5df2d00c 커밋이다.
//! 2026-12-05에 96 DPI PDFium 출력에서 2px raw 내용 실루엣을 측정했다.
//! Native Skia와 fresh WASM 순서로 19쪽은 99.91%와 99.99%, 21쪽은 99.85%와 99.90%다.
//! 45쪽은 99.99%와 99.99%, 46쪽은 99.99%와 100.00%, 53쪽은 99.98%와 99.99%다.
//! 66쪽 전체의 최저는 Native Skia 97.77%, fresh WASM 95.16%다.
//! 측정 자료는 mydocs/pr/assets/issue_5524_tac-img-02-saved-layout/README.md에 있다.
//!
//! [#5524] 한글 2024 조판 호환 플래그(Δ1: 자리차지 표 앵커 줄 계상) 계약.
//!
//! 한글 2022 계열은 자리차지(TAC) 표 앵커 문단에 선행 앵커 줄 세그먼트를 흐름에
//! 계상하고, 2024 는 이를 제거했다(재저장 오라클 실측 — 2022 재저장본 앵커 문단
//! lineseg 2개 vs 2024 재저장본 1개). 샘플은 그 차이가 쪽 경계를 가르는 실문서다:
//! 레터헤드 TAC 표(pi0, 선행 세그 1600HU) 때문에 2022 는 pi13 을 2쪽 상단으로,
//! 2024 는 1쪽 말미로 둔다.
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
fn hangul2024_compat_reclaims_tac_anchor_line_and_default_stays_2022() {
    let mut doc = HwpDocument::from_bytes(&sample_bytes()).expect("parse");
    // 기본값(2022 계열): 저장 vpos 리셋(pi13)이 쪽 경계로 존중된다.
    assert_eq!(
        para_page(&doc, 13),
        2,
        "기본값 조판이 바뀌면 안 된다 — 플래그 없는 경로는 2022 계열 유지"
    );
    // compat 2024: 레터헤드 TAC 표(pi0)의 선행 앵커 줄을 회수해 pi13 이 1쪽
    // 말미로 들어간다 — 한글 2024 재저장 지문과 일치.
    doc.set_hangul2024_compat(true);
    assert_eq!(
        para_page(&doc, 13),
        1,
        "--compat 2024 는 앵커 줄 회수분만큼 더 채운다"
    );
    // 끄면 재페이지네이션으로 원상 복귀.
    doc.set_hangul2024_compat(false);
    assert_eq!(para_page(&doc, 13), 2);
    assert_eq!(doc.page_count(), 2);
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
