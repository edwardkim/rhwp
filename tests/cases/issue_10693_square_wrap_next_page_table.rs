//! 관계형: 어울림 그림 옆 글 바로 뒤에서, 저장 첫 줄이 새 쪽 맨 위(0)인 문단의 자리차지 표는 새 쪽에서
//! 시작한다. 이미 찬 앞쪽 맨 위에 겹쳐 그리지 않는다(#10693).
//! 주석 갱신: 2026-12-23 (Asia/Seoul). 새 파일이며 직전 파일 커밋은 없다.
//! 입력: `samples/issue10693/` 의 합성 HWPX 셋(생성기 `mydocs/pr/assets/issue_10693/make_square_wrap_next_page_table.py`).
//! 어울림 그림 옆 글 문단 5개 · 자리차지 그림 문단 뒤에, 저장 첫 줄 `vertpos=0` 인 문단의 자리차지 표가 온다.
//! 표 높이가 한 쪽에 가까운 것과 30000 HU 인 것, 그리고 어울림 그림만 없는 대조군이다.
//! 독립 기대값: 한/글 2022 Print(`pdf/issue10693/`) — 표는 2쪽 맨 위에서 시작하고 1쪽에는 표 앞 글과 그림만 있다.
//! 같은 assertion 이 수정 전 FAIL(표가 1쪽에 겹쳐 쪽수가 하나씩 모자람) / 수정 후 PASS. 대조군은 수정 전에도 같다.
//! 독립 절대 px 좌표 대신 표가 있는 쪽, 뒤 글과의 위아래, 대조군과의 같음을 검사한다. 설치 글꼴을 가정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

const TALL: &str = "samples/issue10693/square-wrap-then-next-page-table.hwpx";
const SHORT: &str = "samples/issue10693/square-wrap-then-next-page-short-table.hwpx";
const CONTROL: &str = "samples/issue10693/no-square-wrap-next-page-table-control.hwpx";
/// 같은 계산의 반올림 차이만 허용한다(px).
const SAME: f64 = 0.5;

#[derive(Default)]
struct Page {
    tables: Vec<BoundingBox>,
    images: Vec<BoundingBox>,
    /// 표 밖 글 (내용, 상자)
    body_texts: Vec<(String, BoundingBox)>,
}

fn collect(node: &RenderNode, page: &mut Page) {
    match &node.node_type {
        RenderNodeType::Table(_) => {
            page.tables.push(node.bbox);
            return;
        }
        RenderNodeType::Image(_) => page.images.push(node.bbox),
        RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
            page.body_texts
                .push((run.text.trim().to_string(), node.bbox));
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, page);
    }
}

fn pages(path: &str) -> Vec<Page> {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path} 를 읽을 수 없다: {error}"));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    (0..core.page_count())
        .map(|index| {
            let mut page = Page::default();
            collect(
                &core.build_page_render_tree(index).expect("렌더 트리").root,
                &mut page,
            );
            page
        })
        .collect()
}

/// 앞쪽에는 표가 없고, 표는 둘째 쪽에서 그 쪽의 다른 글 · 그림보다 위에 있으며 겹치지 않는다.
fn assert_table_starts_second_page(path: &str, pages: &[Page]) -> BoundingBox {
    assert!(
        pages[0].tables.is_empty(),
        "{path}: 이미 찬 1쪽에 표를 그리지 않는다: {:?}",
        pages[0].tables
    );
    assert!(
        pages[0]
            .body_texts
            .iter()
            .any(|(text, _)| text == "Beside 5"),
        "{path}: 표 앞 글은 1쪽에 남는다"
    );
    assert_eq!(pages[1].tables.len(), 1, "{path}: 표는 2쪽에 하나");
    let table = pages[1].tables[0];
    for (text, below) in &pages[1].body_texts {
        assert!(
            below.y + SAME >= table.y + table.height,
            "{path}: 2쪽 글 «{text}»({:.2})은 표 아래({:.2})에 있다",
            below.y,
            table.y + table.height
        );
    }
    assert!(pages[1].images.is_empty(), "{path}: 그림은 1쪽에 남는다");
    table
}

#[test]
fn a_new_page_table_after_square_wrapped_text_matches_the_document_without_the_wrap() {
    let (wrapped, control) = (pages(TALL), pages(CONTROL));
    assert_eq!(control.len(), 3, "대조군: 한/글과 같은 쪽수");
    assert_eq!(wrapped.len(), control.len(), "한/글과 같은 쪽수");
    let (table, expected) = (
        assert_table_starts_second_page(TALL, &wrapped),
        assert_table_starts_second_page(CONTROL, &control),
    );
    assert!(
        (table.y - expected.y).abs() <= SAME && (table.height - expected.height).abs() <= SAME,
        "어울림 그림이 있어도 표의 자리는 대조군과 같다: {table:?} / {expected:?}"
    );
}

#[test]
fn a_short_new_page_table_after_square_wrapped_text_starts_the_new_page() {
    let pages = pages(SHORT);
    assert_eq!(pages.len(), 2, "한/글과 같은 쪽수");
    assert_table_starts_second_page(SHORT, &pages);
    assert!(
        pages[1]
            .body_texts
            .iter()
            .any(|(text, _)| text == "After table"),
        "표 뒤 글은 같은 쪽 표 아래에 이어진다"
    );
}
