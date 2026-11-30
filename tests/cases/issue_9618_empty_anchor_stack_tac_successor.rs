//! 관계형 — [#9618] 빈 앵커 자리차지 표 뒤 문단이 글자처럼 취급한 표 앵커이면 조판은 표 위에
//! 문단 앞 간격을 예약하지 않는다(그리기와 같은 원점). 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-11-30 KST (처음 작성)
//!
//! 입력: `samples/issue9618/schedule_table_before_tac_anchor.hwpx` — 공개 보도자료(행정안전부
//! 2025.5.28 「태풍위원회 방재분과 20주년 …」) 원본, 한컴 2018(10.0.0.13947) 저장. pi=31 은 글 없는
//! 빈 앵커, 표는 문단 기준 자리차지 21행(CellBreak, 문단 앞 간격 500HU), pi=32 는 붙임2 제목
//! TAC 표만 있는 빈 앵커다.
//! 기준: `pdf/issue9618/schedule_table_before_tac_anchor-2020.pdf` — 한/글 2020(11.0.0.9172)
//! Hancom PDF Print, 4쪽.
//!
//! 측정: 2026-11-30 KST, `scripts/visual_sweep.py --silhouette-only`(색상 경계 보정 전 2px 내용 실루엣
//! `silhouette_raw_match_percent`, 96 DPI), 수정 290364458d / base 8db4993c06, 글꼴 공급 `~/Library/Fonts`.
//! - Native 전 4쪽: 100.00 / 100.00 / 100.00 / 99.57 (최저 99.57)
//! - fresh WASM 전 4쪽: 100.00 / 100.00 / 100.00 / 99.57 (최저 99.57)
//! - 수정 전(base): Native·WASM 모두 5쪽, 3쪽 98.96 / 98.96, 4쪽 30.95 / 30.99 (일정표 마지막 행이
//!   4쪽으로 넘어가 붙임2가 밀리고 5쪽은 쪽 번호만 남음)
//! - 증거: `mydocs/pr/assets/issue_9618/{native,wasm,base-native,base-wasm}/schedule_table_before_tac_anchor_silhouette.tsv`
//!   와 같은 폴더의 3·4쪽 review·overlay PNG. 쪽수는 한/글 Print 4쪽과 일치.
//! - 4쪽 남은 차이는 「UNESCAP과 WMO 발의하여 설립」 줄 등의 글자 굵기·모양(글꼴)이며 위치 차이는 없다.
//!
//! 좌표 검사는 일정표 아래 끝과 본문 아래 끝의 관계만 본다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue9618/schedule_table_before_tac_anchor.hwpx";
const HANCOM_PAGES: u32 = 4;
const SCHEDULE_PARA: usize = 31;
const NEXT_ANCHOR_PARA: usize = 32;

fn open() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).expect("fixture");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn find<'a>(
    node: &'a RenderNode,
    pred: &dyn Fn(&RenderNode) -> bool,
    out: &mut Vec<&'a RenderNode>,
) {
    if pred(node) {
        out.push(node);
    }
    for child in &node.children {
        find(child, pred, out);
    }
}

fn body_bottom(root: &RenderNode) -> f64 {
    let mut v = Vec::new();
    find(
        root,
        &|n| matches!(n.node_type, RenderNodeType::Body { .. }),
        &mut v,
    );
    let b = &v.first().expect("본문 영역").bbox;
    b.y + b.height
}

fn tables_of(root: &RenderNode, para: usize) -> Vec<(f64, f64)> {
    let mut v = Vec::new();
    find(
        root,
        &|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.para_index == Some(para)),
        &mut v,
    );
    v.iter()
        .map(|n| (n.bbox.y, n.bbox.y + n.bbox.height))
        .collect()
}

fn text_of(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(run.display_text.as_deref().unwrap_or(&run.text));
    }
    for child in &node.children {
        text_of(child, out);
    }
}

fn page_text(root: &RenderNode) -> String {
    let mut text = String::new();
    text_of(root, &mut text);
    text
}

struct Page {
    schedule: Vec<(f64, f64)>,
    next_anchor: Vec<(f64, f64)>,
    body_bottom: f64,
    text: String,
}

fn pages(core: &mut DocumentCore) -> Vec<Page> {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).unwrap();
            Page {
                schedule: tables_of(&tree.root, SCHEDULE_PARA),
                next_anchor: tables_of(&tree.root, NEXT_ANCHOR_PARA),
                body_bottom: body_bottom(&tree.root),
                text: page_text(&tree.root),
            }
        })
        .collect()
}

fn pages_with(pages: &[Page], pick: impl Fn(&Page) -> bool) -> Vec<usize> {
    (0..pages.len()).filter(|&p| pick(&pages[p])).collect()
}

#[test]
fn schedule_table_followed_by_tac_anchor_keeps_its_last_row_on_the_same_page() {
    let mut core = open();
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    let pages = pages(&mut core);

    assert_eq!(
        pages_with(&pages, |p| !p.schedule.is_empty()),
        [2],
        "일정표는 셋째 쪽에서 나뉘지 않는다"
    );
    let page = &pages[2];
    let [(_, table_bottom)] = page.schedule.as_slice() else {
        panic!("일정표 상자 하나: {:?}", page.schedule);
    };
    assert!(
        *table_bottom <= page.body_bottom + 0.5,
        "일정표 아래 끝 {table_bottom:.2} 은 본문 아래 끝 {:.2} 안",
        page.body_bottom
    );
    let closing = page
        .text
        .rfind("폐회식")
        .expect("마지막 둘째 행 「폐회식」");
    assert!(
        page.text[closing..].contains("오찬"),
        "마지막 행 「오찬」은 「폐회식」 뒤 같은 쪽"
    );

    assert_eq!(
        pages_with(&pages, |p| !p.next_anchor.is_empty()),
        [3],
        "붙임2 제목 표는 넷째 쪽"
    );
    assert!(
        pages[3].text.contains("태풍위원회 및 방재분과 연혁"),
        "붙임2 본문은 넷째 쪽"
    );
    assert!(
        !pages[3].text.contains("오찬"),
        "일정표 행은 넷째 쪽에 없다"
    );
}

#[test]
fn schedule_table_followed_by_topbottom_anchor_still_reserves_spacing_before() {
    // 반례: 다음 문단의 제목 표를 문단 기준 자리차지(글자처럼 취급 아님)로 바꾸면 두 문단은
    // 자리차지 표 앵커 스택이다. 스택 사이 문단 앞 간격(#1880)은 그대로 예약되어, 1.6px 가
    // 모자란 마지막 행은 다음 쪽으로 넘어간다. 수정이 스택 간격까지 없애지 않음을 확인한다.
    let mut core = open();
    let paragraph = &mut core.document_mut().sections[0].paragraphs[NEXT_ANCHOR_PARA];
    let Some(Control::Table(table)) = paragraph
        .controls
        .iter_mut()
        .find(|c| matches!(c, Control::Table(_)))
    else {
        panic!("pi=32 제목 표가 필요하다");
    };
    assert!(table.common.treat_as_char, "원본 제목 표는 글자처럼 취급");
    table.common.treat_as_char = false;
    let document = core.document().clone();
    core.set_document(document);

    let pages = pages(&mut core);
    assert_eq!(
        pages_with(&pages, |p| !p.schedule.is_empty()),
        [2, 3],
        "자리차지 앵커 스택에서는 일정표 마지막 행이 다음 쪽으로 나뉜다"
    );
    assert_eq!(
        pages_with(&pages, |p| !p.next_anchor.is_empty()),
        [3],
        "제목 표는 일정표 끝 조각과 같은 넷째 쪽"
    );
}
