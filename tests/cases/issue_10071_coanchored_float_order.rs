//! 관계형·고정형: 빈 host 문단의 자리차지 형제 표 쪽 소속·순서·겹침 없음(관계), 전체 쪽수와 제2장 표의 저장 줄 위치(고정).
//! 주석 갱신: 2026-12-08 KST.
//!
//! 입력: 공개 문서 「성북구 자원순환집행계획」(HWP5, 한/글 2010 저장) 19~24쪽을
//! `rhwp extract-pages` 로 발췌한 뒤 한/글 2020(11.0.0.9172)으로 다시 저장한
//! `samples/issue10071/coanchored_float_order.hwp`. 기준은 그 저장본의 한/글 2020 Print
//! `pdf/issue10071/coanchored_float_order-2020.pdf`(5쪽).
//!
//! 문단 4 는 글자 없는 빈 host 이며 자리차지·문단 기준 표 셋을 단다.
//! ci0 [표 1-2] 5×3 RowBreak(오프셋 1.1mm, 227.7mm) · ci1 [그림 1-2] 1×1(0.5mm, 87.6mm) ·
//! ci2 [표 1-3] 5×2(8.4mm, 121.9mm). 한/글: 2·3쪽 표 1-2 → 4쪽 그림 1-2·표 1-3 →
//! 5쪽 host 글줄·빈 문단 13개 뒤 제2장 표(문단 18).
//!
//! 측정(2026-12-08, `scripts/visual_sweep.py --silhouette-only --dpi 96`,
//! `silhouette_raw_match_percent`, rebase 뒤 수정 커밋 `46b786eaf3`): 전체 5쪽 Native 100.00·100.00·100.00·
//! 100.00·100.00, fresh WASM 100.00·100.00·100.00·100.00·100.00 — 두 경로 전쪽 최저 100.00.
//! devel `65f4039b15` Native 는 6쪽(1~5쪽 100.00·23.14·33.74·23.40·23.74), `f84501f327` 도 6쪽.
//! 증거: `mydocs/pr/assets/issue_10071/{native,wasm,base-native}/coanchored_float_order_silhouette.tsv`.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10071/coanchored_float_order.hwp";
/// 한/글 2020 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 5;
const HOST: usize = 4;
const CHAPTER: usize = 18;

fn core() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("fixture 를 연다")
}

/// 쪽의 최상위 표(문단, 컨트롤) 와 상자. 셀 안 중첩 표는 내려가지 않는다.
fn collect_tables(node: &RenderNode, out: &mut Vec<((usize, usize), BoundingBox)>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        if let (Some(para), Some(ctrl)) = (table.para_index, table.control_index) {
            out.push(((para, ctrl), node.bbox));
        }
        return;
    }
    for child in &node.children {
        collect_tables(child, out);
    }
}

fn find_body(node: &RenderNode) -> Option<BoundingBox> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox);
    }
    node.children.iter().find_map(find_body)
}

struct Page {
    body: BoundingBox,
    tables: Vec<((usize, usize), BoundingBox)>,
}

fn pages(core: &DocumentCore) -> Vec<Page> {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
            let mut tables = Vec::new();
            collect_tables(&tree.root, &mut tables);
            Page {
                body: find_body(&tree.root).expect("본문 영역"),
                tables,
            }
        })
        .collect()
}

fn pages_of(pages: &[Page], key: (usize, usize)) -> Vec<usize> {
    pages
        .iter()
        .enumerate()
        .filter(|(_, page)| page.tables.iter().any(|(k, _)| *k == key))
        .map(|(index, _)| index)
        .collect()
}

fn bbox_on(page: &Page, key: (usize, usize)) -> BoundingBox {
    page.tables
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, bbox)| *bbox)
        .unwrap_or_else(|| panic!("{key:?} 표가 이 쪽에 없다"))
}

#[test]
fn page_count_matches_independent_print() {
    assert_eq!(core().page_count(), PRINT_PAGE_COUNT);
}

#[test]
fn coanchored_floats_keep_declaration_order_when_they_overlap() {
    let pages = pages(&core());
    // 관계: 그림 상자(오프셋 0.5mm)는 먼저 선언된 표 1-2(1.1mm)와 겹치므로 그 앞으로 오지
    // 않는다. 표 1-2 는 2·3쪽, 그림 상자와 표 1-3 은 그 뒤 4쪽(한/글 2020 Print).
    assert_eq!(pages_of(&pages, (HOST, 0)), vec![1, 2]);
    assert_eq!(pages_of(&pages, (HOST, 1)), vec![3]);
    assert_eq!(pages_of(&pages, (HOST, 2)), vec![3]);
    assert_eq!(pages_of(&pages, (CHAPTER, 0)), vec![4]);

    // 관계: 4쪽의 두 표는 선언 순서로 위아래에 놓이고 겹치지 않으며 본문 안에 든다.
    let page = &pages[3];
    let figure = bbox_on(page, (HOST, 1));
    let table = bbox_on(page, (HOST, 2));
    assert!(
        figure.y + figure.height <= table.y + 0.5,
        "그림 상자 {figure:?} 와 표 1-3 {table:?} 이 겹치거나 순서가 바뀌었다"
    );
    assert!(
        figure.y >= page.body.y - 0.5,
        "그림 상자가 본문 위로 나갔다"
    );
    assert!(
        table.y + table.height <= page.body.y + page.body.height + 0.5,
        "표 1-3 이 본문 아래로 넘쳤다: {table:?} / {:?}",
        page.body
    );
}

#[test]
fn host_line_follows_deferred_tables_onto_next_page() {
    let core = core();
    let pages = pages(&core);
    // 관계: 4쪽에 들어가지 않은 host 글줄은 5쪽 위로 옮겨 빈 문단 13개 앞에 놓인다.
    // 문단 18 의 저장 줄 vpos(host 글줄 + 빈 문단 13개 = 14줄 × 1900HU)는 이 사다리를
    // 기록한다. 제2장 표는 본문 위에서 그 vpos + 표 바깥 위 여백만큼 아래에 놓인다.
    // host 글줄을 버리면 한 줄(25.3px) 위로, 4쪽에 남기면 표 1-3 이 5쪽으로 밀린다.
    let paragraph = &core.document().sections[0].paragraphs[CHAPTER];
    let rhwp::model::control::Control::Table(table) = &paragraph.controls[0] else {
        panic!("문단 18 의 첫 컨트롤이 표가 아니다");
    };
    let stored_vpos = paragraph.line_segs[0].vertical_pos;
    let expected =
        rhwp::renderer::hwpunit_to_px(stored_vpos + i32::from(table.outer_margin_top), 96.0);
    let page = &pages[4];
    let chapter = bbox_on(page, (CHAPTER, 0));
    let offset = chapter.y - page.body.y;
    assert!(
        (offset - expected).abs() <= 0.5,
        "제2장 표의 본문 위 거리 {offset:.2}px, 저장 사다리 {expected:.2}px"
    );
}
