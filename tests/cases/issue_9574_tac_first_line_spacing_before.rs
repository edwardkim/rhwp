//! 관계형 — [#9574] 문단 첫 줄의 글자처럼 취급한 표 뒤 줄에 개체가 있으면, 문단 앞 간격도
//! 표 줄과 함께 조판 누적에 들어가 뒤 줄 개체의 쪽 판정이 실제 위치를 본다. 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-11-29 KST (처음 작성)
//!
//! 입력: `samples/issue9574/press_logo_line_next_page.hwp` — 공개 보도자료(소방청 2026.3.17
//! 「제7대 소방청장 김승룡 소방총감 취임」) 원본, 한컴 2018(10.0.0.14727) 저장. pi=13 줄 0 담당 부서 표
//! (lh 4262, vpos 62400), 줄 1 로고 사각형(lh 3729, vpos 0 되감김), 문단 앞 간격 2000HU.
//! 기준: `pdf/issue9574/press_logo_line_next_page-2020.pdf` — 한/글 2020(11.0.0.9172) Hancom PDF Print, 4쪽.
//!
//! 측정: 2026-11-29 KST, `scripts/visual_sweep.py --silhouette-only`(색상 경계 보정 전 2px 내용 실루엣
//! `silhouette_raw_match_percent`, 96 DPI), 수정 9442265931 / base fa417fbb32(이전 base 7e6a033051 에서도
//! 같은 수치 재현), 글꼴 공급 `~/Library/Fonts`.
//! - Native 전 4쪽: 100.00 / 100.00 / 99.98 / 99.92 (최저 99.92)
//! - fresh WASM 전 4쪽: 100.00 / 100.00 / 99.98 / 99.95 (최저 99.95)
//! - 수정 전(base): Native·WASM 모두 3쪽, 2쪽 92.96 / 93.10 (로고가 2쪽 본문 아래로 넘침)
//! - 증거: `mydocs/pr/assets/issue_9574/{native,wasm,base-native,base-wasm}/press_logo_line_next_page_silhouette.tsv`
//!   와 같은 폴더의 2·3쪽 review·overlay PNG. 쪽수는 한/글 Print 4쪽과 일치.
//!
//! 좌표 검사는 로고·표와 본문 영역, 로고와 표 사이의 위아래 관계만 본다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue9574/press_logo_line_next_page.hwp";
const HANCOM_PAGES: u32 = 4;
const HOST_PARA: usize = 13;
const LOGO_CONTROL: usize = 1;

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

fn logos_of(root: &RenderNode, para: usize) -> Vec<(f64, f64)> {
    let mut v = Vec::new();
    find(
        root,
        &|n| {
            matches!(&n.node_type, RenderNodeType::Rectangle(r)
                if r.para_index == Some(para) && r.control_index == Some(LOGO_CONTROL))
        },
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
    let mut lines = Vec::new();
    find(
        root,
        &|n| matches!(n.node_type, RenderNodeType::TextLine(_)),
        &mut lines,
    );
    let mut text = String::new();
    for line in lines {
        text_of(line, &mut text);
    }
    text
}

/// 문서 각 쪽의 (표 상자들, 로고 상자들, 본문 아래 끝, 쪽 글).
fn pages(
    core: &mut DocumentCore,
    para: usize,
) -> Vec<(Vec<(f64, f64)>, Vec<(f64, f64)>, f64, String)> {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).unwrap();
            (
                tables_of(&tree.root, para),
                logos_of(&tree.root, para),
                body_bottom(&tree.root),
                page_text(&tree.root),
            )
        })
        .collect()
}

#[test]
fn logo_line_that_overflows_after_the_spaced_table_line_starts_the_next_page() {
    let mut core = open();
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    let pages = pages(&mut core, HOST_PARA);

    let table_pages: Vec<_> = (0..pages.len())
        .filter(|&p| !pages[p].0.is_empty())
        .collect();
    let logo_pages: Vec<_> = (0..pages.len())
        .filter(|&p| !pages[p].1.is_empty())
        .collect();
    assert_eq!(table_pages, [1], "담당 부서 표는 둘째 쪽에 한 번");
    assert_eq!(logo_pages, [2], "로고 줄은 셋째 쪽에 한 번");

    // 표는 둘째 쪽 본문 글 뒤에 놓이고, 로고는 셋째 쪽 본문 안에 들어간다.
    let (tables, _, bottom, text) = &pages[1];
    let [(_, table_bottom)] = tables.as_slice() else {
        panic!("표 상자 하나: {tables:?}");
    };
    assert!(*table_bottom <= bottom + 0.5, "표는 본문 안");
    assert!(text.contains("다짐했다"), "앞 문단 끝 글은 표와 같은 쪽");
    let (_, logos, bottom, text) = &pages[2];
    for (_, logo_bottom) in logos {
        assert!(
            *logo_bottom <= bottom + 0.5,
            "로고 아래 끝 {logo_bottom:.2} 은 본문 안"
        );
    }
    assert!(
        !text.contains("소방청장 프로필"),
        "프로필은 로고 쪽에 오지 않는다"
    );
    assert!(pages[3].3.contains("소방청장 프로필"), "프로필은 넷째 쪽");
}

#[test]
fn logo_line_that_still_fits_after_the_spaced_table_line_stays_with_the_table() {
    // 반례: 앞 문단(pi=12, 다섯 줄)을 지워 표 줄 뒤에 로고 줄이 들어갈 공간이 남으면
    // 로고는 표와 같은 쪽에 남는다. 앞 간격을 더해도 들어가는 줄을 넘기지 않는다.
    let mut core = open();
    core.delete_paragraph_native(0, HOST_PARA - 1)
        .expect("앞 문단 삭제");
    let host = HOST_PARA - 1;
    let pages = pages(&mut core, host);
    let table_pages: Vec<_> = (0..pages.len())
        .filter(|&p| !pages[p].0.is_empty())
        .collect();
    let logo_pages: Vec<_> = (0..pages.len())
        .filter(|&p| !pages[p].1.is_empty())
        .collect();
    assert_eq!(table_pages, [1], "표는 둘째 쪽");
    assert_eq!(logo_pages, table_pages, "로고는 표와 같은 쪽");
    let (tables, logos, bottom, _) = &pages[1];
    let [(_, table_bottom)] = tables.as_slice() else {
        panic!("표 상자 하나: {tables:?}");
    };
    for (logo_top, logo_bottom) in logos {
        assert!(logo_top + 0.5 >= *table_bottom, "로고는 표 아래 줄");
        assert!(*logo_bottom <= bottom + 0.5, "로고는 본문 안");
    }
}
