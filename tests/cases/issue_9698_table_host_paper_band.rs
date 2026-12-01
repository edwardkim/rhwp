//! 관계형·고정형 — [#9698] 표를 품은 문단의 종이 기준 자리차지 그림 밴드와, 저장 사다리가
//! 증명한 TAC 표 앞 앵커 줄은 뒤 문단의 흐름을 민다. 쪽수 검사는 고정형이고, 밴드와 뒤 글줄의
//! 위아래 관계와 문단의 쪽 소속 검사는 관계형이다.
//! 주석 갱신: 2026-12-01 16:18 KST (새 파일)
//!
//! 입력: `samples/issue9698/table_host_paper_band.hwpx` — 공개 문서 「2016학년도 본예산
//! 교육자료」(HWP 5.0.3.4, 한/글 2010 계열 저장)를 한/글 2020(11.0.0.9172)이 HWPX 로 저장한 뒤,
//! 저장 줄은 그대로 두고 다음만 줄였다.
//! - 문단 0(구역 정의·제목 줄)을 남기고 원본 문단 1~109 와 130 이후를 지웠다.
//! - 원본 문단 110 에 쪽 나눔 표시를 넣었다.
//! - 쓰지 않는 BinData 를 뺐다.
//!
//! 원본 10·11쪽이 이 파일의 2·3쪽이다. 이 파일의 문단 1~19 가 원본 문단 110~128 이다.
//! - 문단 1(원본 110): 줄 0 은 공백과 개체만 있는 앵커 줄(0, 1100 + 660), 줄 1 은 TAC 「Tip」
//!   표(1760). 종이 기준 자리차지 묶음 그림 두 개 중 첫 그림은 본문 기준 7936~28344HU 다.
//! - 문단 2(원본 111)의 저장 첫 줄은 28344 로, 그림 밴드 아래끝이다.
//! - 문단 9(원본 118)는 자기 종이 기준 그림 밴드 아래끝(22797)에 저장 첫 줄을 두고 다음 쪽에서 시작한다.
//!
//! 기준: `pdf/issue9698/table_host_paper_band-2020.pdf` — 위 입력의 한/글 2020 Hancom PDF Print, 3쪽.
//!
//! 측정: 2026-12-01, `scripts/visual_sweep.py --silhouette-only`(색상 경계 보정 전 2px 이웃 raw 실루엣,
//! 96 DPI), 글꼴 `~/Library/Fonts`. 전체 3쪽(한/글 2020 Print 3쪽과 같음).
//! - Native(head `caf171a315`): 1쪽 100.00, 2쪽 100.00, 3쪽 100.00 — 전쪽 최저 100.00.
//! - fresh WASM(head `c31b576d35`): 1쪽 100.00, 2쪽 100.00, 3쪽 100.00 — 전쪽 최저 100.00.
//! - 수정 전 Native(base `06db483492`): 1쪽 100.00, 2쪽 47.55, 3쪽 13.31.
//!
//! 증거: `mydocs/pr/assets/issue_9698/{native,wasm,base-native}/table_host_paper_band_silhouette.tsv`
//! 와 같은 폴더의 review·overlay PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue9698/table_host_paper_band.hwpx";
const HANCOM_PAGES: u32 = 3;
/// 원본 문단 110 — 종이 기준 그림 밴드와 TAC 「Tip」 표를 가진 문단.
const BAND_HOST: usize = 1;
/// 원본 문단 112 — 밴드 아래 첫 글줄(「⑥ 구분 [오류]선택 …」).
const FIRST_TEXT_BELOW_BAND: usize = 3;
/// 원본 문단 117 — 쪽 끝 「Tip 1. 오류내역 수정 방법」 TAC 표.
const PAGE_TAIL_TABLE: usize = 8;
/// 원본 문단 118 — 자기 종이 기준 그림 아래에서 다음 쪽을 여는 문단.
const NEXT_PAGE_HOST: usize = 9;

fn open() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("fixture 를 연다")
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn group_boxes(root: &RenderNode, para: usize) -> Vec<BoundingBox> {
    nodes(root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::Group(group) if group.para_index == Some(para) => Some(node.bbox),
            _ => None,
        })
        .collect()
}

fn text_line_tops(root: &RenderNode, para: usize) -> Vec<f64> {
    nodes(root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line) if line.para_index == Some(para) => Some(node.bbox.y),
            _ => None,
        })
        .collect()
}

fn has_table(root: &RenderNode, para: usize) -> bool {
    nodes(root).into_iter().any(|node| {
        matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para))
    })
}

fn owns_para(root: &RenderNode, para: usize) -> bool {
    !group_boxes(root, para).is_empty()
        || !text_line_tops(root, para).is_empty()
        || has_table(root, para)
}

#[test]
fn text_after_table_host_paper_band_starts_below_band() {
    let core = open();
    let tree = core.build_page_render_tree(1).expect("2쪽(원본 10쪽)");
    let band = group_boxes(&tree.root, BAND_HOST)
        .into_iter()
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .expect("원본 문단 110 의 종이 기준 그림");
    let band_bottom = band.y + band.height;
    let first_text = text_line_tops(&tree.root, FIRST_TEXT_BELOW_BAND)
        .into_iter()
        .reduce(f64::min)
        .expect("원본 문단 112 의 글줄");
    assert!(
        first_text + 0.5 >= band_bottom,
        "밴드 아래 글줄은 종이 기준 그림 밴드 아래끝 {band_bottom:.2}px 아래에서 시작한다: {first_text:.2}px"
    );
}

#[test]
fn band_page_keeps_tail_table_and_next_host_opens_next_page() {
    let core = open();
    assert_eq!(
        core.page_count(),
        HANCOM_PAGES,
        "한/글 2020 Print 의 전체 쪽수"
    );
    let second = core.build_page_render_tree(1).expect("2쪽");
    let third = core.build_page_render_tree(2).expect("3쪽");
    assert!(
        has_table(&second.root, PAGE_TAIL_TABLE),
        "「Tip 1」 표는 한/글처럼 밴드 쪽(2쪽) 끝에 남는다"
    );
    assert!(
        !owns_para(&second.root, NEXT_PAGE_HOST),
        "원본 문단 118 은 밴드 쪽에 놓이지 않는다"
    );
    assert!(
        owns_para(&third.root, NEXT_PAGE_HOST),
        "원본 문단 118 은 다음 쪽(3쪽)을 연다"
    );
    let own_band = group_boxes(&third.root, NEXT_PAGE_HOST)
        .into_iter()
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .expect("원본 문단 118 의 종이 기준 그림");
    let next_text = text_line_tops(&third.root, NEXT_PAGE_HOST + 1)
        .into_iter()
        .reduce(f64::min)
        .expect("원본 문단 119 의 글줄");
    assert!(
        next_text + 0.5 >= own_band.y + own_band.height,
        "3쪽 첫 글줄은 원본 문단 118 의 그림 밴드 아래에서 시작한다"
    );
}
