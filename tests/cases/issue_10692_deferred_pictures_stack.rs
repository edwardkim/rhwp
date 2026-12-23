//! 관계형: 쪽 아래 끝을 넘어 함께 다음 쪽으로 넘어가는 자리차지 그림(겹침 허용 안 함)은 문서 순서대로
//! 위아래로 쌓이고, 뒤 글은 그 아래에서 시작한다(#10692).
//! 주석 갱신: 2026-12-23 (Asia/Seoul). 새 파일이며 직전 파일 커밋은 없다.
//! 입력: `samples/issue10692/` 의 합성 HWPX 여덟(생성기 `mydocs/pr/assets/issue_10692/make_deferred_pictures.py`).
//! 앞 글 28줄 뒤 빈 문단의 그림이 남은 높이보다 커서 그림만 2쪽 맨 위로 가고, 글은 1쪽에 남는다.
//! 독립 기대값: 한/글 2022 Print(`pdf/issue10692/`) — 그림 둘 · 셋은 위아래로 쌓이고, 합이 한 쪽을 넘으면 둘째는
//! 3쪽 맨 위다. 가로로 떨어진 그림과 한쪽이라도 겹침을 허용한 그림은 같은 위 끝에 있다.
//! 같은 assertion 이 수정 전 FAIL(둘째 그림이 첫 그림과 같은 위 끝에 겹침) / 수정 후 PASS. 그림이 하나인 문서와
//! 나란한 그림 · 겹침 허용은 수정 전에도 한/글과 같은 대조군이다.
//! 한 문단의 그림 둘은 수정 전에 뒤 글의 자리가 실행마다 달라졌으므로 여러 번 그려 같은지 본다.
//! 독립 절대 px 좌표 대신 본문 · 앞 그림 · 뒤 글과의 관계를 검사한다. 설치 글꼴을 가정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

/// 같은 계산의 반올림 차이만 허용한다(px).
const SAME: f64 = 0.5;

#[derive(Default)]
struct Page {
    body: Option<BoundingBox>,
    /// 문서 순서 = (문단, 컨트롤)
    pictures: Vec<((usize, usize), BoundingBox)>,
    texts: Vec<(String, BoundingBox)>,
}

fn collect(node: &RenderNode, page: &mut Page) {
    match &node.node_type {
        RenderNodeType::Body { .. } => page.body = Some(node.bbox),
        RenderNodeType::Image(image) => page.pictures.push((
            (
                image.para_index.expect("그림의 문단"),
                image.control_index.expect("그림의 컨트롤 번호"),
            ),
            node.bbox,
        )),
        RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
            page.texts.push((run.text.trim().to_string(), node.bbox));
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, page);
    }
}

fn pages(name: &str) -> Vec<Page> {
    let path = format!("samples/issue10692/{name}.hwpx");
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(&path))
        .unwrap_or_else(|error| panic!("{path} 를 읽을 수 없다: {error}"));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    (0..core.page_count())
        .map(|index| {
            let mut page = Page::default();
            collect(
                &core.build_page_render_tree(index).expect("렌더 트리").root,
                &mut page,
            );
            page.pictures.sort_by_key(|(order, _)| *order);
            page
        })
        .collect()
}

/// 첫 그림은 본문 맨 위에, 다음 그림은 앞 그림 바로 아래에 있고 뒤 글은 마지막 그림 아래에서 시작한다.
fn assert_stacked(name: &str, page: &Page, count: usize) {
    let body = page.body.expect("본문 영역");
    assert_eq!(page.pictures.len(), count, "{name}: 이 쪽의 그림 수");
    let mut bottom = body.y;
    for ((para, control), picture) in &page.pictures {
        assert!(
            (picture.y - bottom).abs() <= SAME,
            "{name}: 문단 {para} 그림 {control} 위끝({:.2})은 앞 그림 아래끝({bottom:.2})이다",
            picture.y
        );
        bottom = picture.y + picture.height;
    }
    assert!(
        bottom <= body.y + body.height + SAME,
        "{name}: 그림은 본문 안에 있다"
    );
    for (text, below) in &page.texts {
        assert!(
            below.y + SAME >= bottom,
            "{name}: 글 «{text}»({:.2})은 그림 아래({bottom:.2})에 있다",
            below.y
        );
    }
}

/// 앵커 문단과 사이 글은 앞쪽에 남고 그림은 하나도 남지 않는다.
fn assert_only_pictures_left(name: &str, first: &Page) {
    assert!(first.pictures.is_empty(), "{name}: 그림은 1쪽에 없다");
    assert!(
        first.texts.iter().any(|(text, _)| text == "Tail 1"),
        "{name}: 뒤 글은 1쪽에 남는다"
    );
}

#[test]
fn two_deferred_pictures_stack_in_document_order() {
    let pages = pages("deferred-pictures-two");
    assert_eq!(pages.len(), 2, "한/글과 같은 쪽수");
    assert_only_pictures_left("two", &pages[0]);
    assert_stacked("two", &pages[1], 2);
}

#[test]
fn three_deferred_pictures_stack_in_document_order() {
    let pages = pages("deferred-pictures-three");
    assert_eq!(pages.len(), 2, "한/글과 같은 쪽수");
    assert_only_pictures_left("three", &pages[0]);
    assert_stacked("three", &pages[1], 3);
}

#[test]
fn deferred_pictures_of_one_paragraph_stack_and_hold_the_following_text() {
    // 뒤 글의 자리가 맵 순회 순서에 달려 있었으므로 새 문서로 여러 번 확인한다.
    for _ in 0..8 {
        let pages = pages("deferred-pictures-same-paragraph");
        assert_eq!(pages.len(), 2, "한/글과 같은 쪽수");
        assert_only_pictures_left("same-paragraph", &pages[0]);
        assert_stacked("same-paragraph", &pages[1], 2);
    }
}

#[test]
fn a_deferred_picture_that_does_not_fit_below_starts_the_next_page() {
    let pages = pages("deferred-pictures-sum-over-page");
    assert_eq!(pages.len(), 3, "한/글과 같은 쪽수");
    assert_only_pictures_left("sum-over-page", &pages[0]);
    assert_stacked("sum-over-page", &pages[1], 1);
    assert_stacked("sum-over-page", &pages[2], 1);
    assert!(
        pages[1].pictures[0].0 < pages[2].pictures[0].0,
        "문서 순서대로 넘어간다"
    );
}

#[test]
fn deferred_pictures_side_by_side_share_the_page_top() {
    let pages = pages("deferred-pictures-side-by-side");
    assert_eq!(pages.len(), 2, "한/글과 같은 쪽수");
    assert_only_pictures_left("side-by-side", &pages[0]);
    let page = &pages[1];
    let body = page.body.expect("본문 영역");
    let [(_, left), (_, right)] = page.pictures.as_slice() else {
        panic!("side-by-side: 2쪽의 그림 둘");
    };
    assert!(
        left.x + left.width <= right.x + SAME,
        "두 그림은 가로로 떨어져 있다"
    );
    let mut bottom = body.y;
    for picture in [left, right] {
        assert!(
            (picture.y - body.y).abs() <= SAME,
            "가로로 떨어진 그림({:.2})은 쌓지 않고 본문 맨 위({:.2})에 나란히 둔다",
            picture.y,
            body.y
        );
        bottom = bottom.max(picture.y + picture.height);
    }
    for (text, below) in &page.texts {
        assert!(
            below.y + SAME >= bottom,
            "글 «{text}»({:.2})은 더 긴 그림 아래({bottom:.2})에 있다",
            below.y
        );
    }
}

#[test]
fn a_deferred_picture_does_not_stack_below_one_that_allows_overlap() {
    for name in [
        "deferred-pictures-first-allows-overlap",
        "deferred-pictures-allow-overlap",
    ] {
        let pages = pages(name);
        assert_eq!(pages.len(), 2, "{name}: 한/글과 같은 쪽수");
        assert_only_pictures_left(name, &pages[0]);
        let body = pages[1].body.expect("본문 영역");
        assert_eq!(pages[1].pictures.len(), 2, "{name}: 2쪽의 그림 둘");
        for (_, picture) in &pages[1].pictures {
            assert!(
                (picture.y - body.y).abs() <= SAME,
                "{name}: 한쪽이라도 겹침을 허용하면 두 그림({:.2}) 모두 본문 맨 위({:.2})에 있다",
                picture.y,
                body.y
            );
        }
    }
}

#[test]
fn one_deferred_picture_keeps_the_page_top() {
    let pages = pages("deferred-picture-one-control");
    assert_eq!(pages.len(), 2, "한/글과 같은 쪽수");
    assert_only_pictures_left("one", &pages[0]);
    assert_stacked("one", &pages[1], 1);
}
