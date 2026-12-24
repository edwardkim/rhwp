//! 관계형: 앞 문단의 자리차지 표가 차지한 띠를 위에서 가로지르는 다음 문단의 자리차지 표(겹침 허용
//! 안 함)는 띠 아래로 간다. 앞 표의 조판 부호가 제목 글 앞에 있든 뒤에 있든 같다(#10691).
//! 주석 갱신: 2026-12-23 (Asia/Seoul). 새 파일이며 직전 파일 커밋은 없다.
//! 입력: `samples/issue10691/` 의 합성 HWPX 일곱(생성기 `mydocs/pr/assets/issue_10691/make_float_table_crosses_band.py`).
//! [표 ONE + 제목 글] 문단 바로 뒤에 표 TWO 만 가진 빈 문단이 온다. TWO 는 ONE 의 띠보다 위에서 시작한다.
//! 독립 기대값: 한/글 2022 Print(`pdf/issue10691/`) — TWO 는 세로 오프셋과 상관없이 ONE 바로 아래에 있고, 남은 자리에
//! 다 들어가지 않으면 TWO 만 통째로 2쪽 맨 위로 가고 뒤 글은 1쪽 ONE 아래에 남는다. 가로로 떨어졌거나 ONE 이 겹침을
//! 허용하거나 TWO 의 «쪽 영역 안으로 제한» 이 꺼져 있으면 TWO 는 앵커 자리에 있다.
//! 같은 assertion 이 수정 전 FAIL(TWO 가 ONE 위에 겹침) / 수정 후 PASS. 앵커 자리에 남는 세 문서와 ONE 의 조판 부호가
//! 글 뒤에 있는 문서는 수정 전에도 한/글과 같은 대조군이다.
//! 독립 절대 px 좌표 대신 제목 글 · 두 표 · 뒤 글 · 본문의 관계를 검사한다. 설치 글꼴을 가정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

/// 같은 계산의 반올림 차이만 허용한다(px).
const SAME: f64 = 0.5;

#[derive(Default)]
struct Page {
    body: Option<BoundingBox>,
    /// 문서 순서의 표: (문단, 상자)
    tables: Vec<(usize, BoundingBox)>,
    /// 표 밖 글
    texts: Vec<(String, BoundingBox)>,
}

fn collect(node: &RenderNode, page: &mut Page) {
    match &node.node_type {
        RenderNodeType::Body { .. } => page.body = Some(node.bbox),
        RenderNodeType::Table(table) => {
            page.tables
                .push((table.para_index.expect("표의 문단"), node.bbox));
            return;
        }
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
    let path = format!("samples/issue10691/{name}.hwpx");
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
            page.tables.sort_by_key(|(para, _)| *para);
            page
        })
        .collect()
}

fn text_top(page: &Page, needle: &str) -> f64 {
    page.texts
        .iter()
        .find(|(text, _)| text == needle)
        .unwrap_or_else(|| panic!("글 «{needle}» 이 이 쪽에 있다"))
        .1
        .y
}

/// 제목 글 → 표 ONE → 표 TWO → 뒤 글이 겹치지 않고 위에서 아래로 놓인다.
fn stacked_tables(name: &str) -> [BoundingBox; 2] {
    let pages = pages(name);
    assert_eq!(pages.len(), 1, "{name}: 한/글과 같은 쪽수");
    let page = &pages[0];
    let [(_, one), (_, two)] = page.tables.as_slice() else {
        panic!("{name}: 표 둘");
    };
    assert!(
        text_top(page, "Heading with table ONE") < one.y,
        "{name}: 제목 글은 표 ONE 위에 있다"
    );
    assert!(
        two.y + SAME >= one.y + one.height,
        "{name}: 표 TWO 위끝({:.2})은 표 ONE 아래끝({:.2}) 아래다",
        two.y,
        one.y + one.height
    );
    assert!(
        text_top(page, "After both tables") + SAME >= two.y + two.height,
        "{name}: 뒤 글은 표 TWO 아래다"
    );
    [*one, *two]
}

#[test]
fn a_float_table_crossing_an_earlier_band_goes_below_it() {
    // 앞 표가 글 뒤에 있는 대조군은 수정 전에도 한/글과 같다. 두 문서의 표 자리는 같아야 한다.
    let expected = stacked_tables("float-table-after-text-control");
    for name in [
        "float-table-crosses-band-negative-offset",
        "float-table-crosses-band-zero-offset",
    ] {
        for (table, expected) in stacked_tables(name).iter().zip(&expected) {
            assert!(
                (table.y - expected.y).abs() <= SAME,
                "{name}: 표 위끝({:.2})은 대조군({:.2})과 같다",
                table.y,
                expected.y
            );
        }
    }
}

#[test]
fn a_float_table_that_does_not_fit_below_the_band_leaves_for_the_next_page_alone() {
    let name = "float-table-crosses-band-next-page";
    let pages = pages(name);
    assert_eq!(pages.len(), 2, "{name}: 한/글과 같은 쪽수");
    let ([(_, one)], [(_, two)]) = (pages[0].tables.as_slice(), pages[1].tables.as_slice()) else {
        panic!("{name}: 표 ONE 은 1쪽에, 표 TWO 는 나뉘지 않고 2쪽에 있다");
    };
    let after = text_top(&pages[0], "After both tables");
    assert!(
        after + SAME >= one.y + one.height,
        "{name}: 뒤 글({after:.2})은 1쪽에 남아 표 ONE 아래끝({:.2}) 아래에 있다",
        one.y + one.height
    );
    let body = pages[1].body.expect("본문 영역");
    assert!(
        (two.y - body.y).abs() <= SAME,
        "{name}: 표 TWO 위끝({:.2})은 2쪽 본문 맨 위({:.2})다",
        two.y,
        body.y
    );
}

#[test]
fn a_float_table_that_may_stay_beside_or_over_the_band_keeps_its_anchor() {
    for name in [
        "float-tables-side-by-side",
        "float-table-crosses-band-first-allows-overlap",
        "float-table-crosses-band-not-restricted",
    ] {
        let pages = pages(name);
        assert_eq!(pages.len(), 1, "{name}: 한/글과 같은 쪽수");
        let page = &pages[0];
        let [(_, one), (_, two)] = page.tables.as_slice() else {
            panic!("{name}: 표 둘");
        };
        let heading = text_top(page, "Heading with table ONE");
        assert!(
            heading < two.y && two.y < one.y,
            "{name}: 표 TWO 위끝({:.2})은 제목 글({heading:.2})과 표 ONE 위끝({:.2}) 사이의 앵커 자리다",
            two.y,
            one.y
        );
        assert!(
            text_top(page, "After both tables") + SAME >= one.y + one.height,
            "{name}: 뒤 글은 더 아래에서 끝나는 표 ONE 아래다"
        );
    }
}
