//! 관계형·고정형 — [#9709] 1×1 RowBreak 칸의 문단 경계에서 음수 저장 줄간격의 한 걸음은
//! 저장 쪽 되감김이 아니고, 잘려 위 정렬이 된 가운데 정렬 칸의 첫 줄은 저장 vpos 에 한 번만
//! 놓인다. 쪽수 검사는 고정형이고, 칸 문단의 쪽 소속·칸 위끝과 첫 줄의 간격·칸 안 포함 검사는
//! 관계형이다.
//! 주석 갱신: 2026-12-06 KST (직전 파일 변경 커밋 394e75974c, 2026-12-03 21:17:52 +0900)
//!
//! 입력: `samples/issue9709/rowbreak_cell_negative_step.hwp` — 공개 문서 「제21대 대통령선거
//! 경선후보자 및 그 후원회의 정치자금 회계실무 [별지서식]」(HWP 5.1.0.1, 한/글 2018 저장)에서
//! 다음 순서로 만들었다.
//! - `rhwp extract-pages --from 22 --to 24` 로 원본 22~24쪽(구역 0 문단 88~90)만 남겼다.
//!   저장 레코드는 그대로다.
//! - 24쪽 서식 표를 `rhwp edit delete-control` 로 지웠다.
//! - 그 앞 「[서식 17]」 글자를 `rhwp edit apply-char-format` 으로 한컴바탕으로 바꿨다.
//!   원 글꼴 KoPub돋움체 Medium 은 기준 PDF 출력 환경에 없어 한/글이 한컴바탕으로 대체한다.
//!
//! 문단 0 의 1×1 RowBreak 표(칸 높이 113316HU, 세로 가운데 정렬, 안 여백 141)가 두 쪽에 걸친다.
//! - 칸 문단 0 의 저장 첫 줄 vpos 1000 은 문단 앞 간격 1000 을 품는다.
//! - 칸 문단 34 는 vpos 42584, 줄 높이 900, 줄간격 −272 다.
//! - 칸 문단 35(「원본대조필」 내부 표)는 vpos 43212 = 42584 + 900 − 272 이다.
//!
//! 기준: `pdf/issue9709/rowbreak_cell_negative_step-2020.pdf` — 위 입력의 한/글 2020(11.0.0.9172)
//! Hancom PDF Print, 3쪽.
//!
//! 측정: 2026-12-01, `scripts/visual_sweep.py --silhouette-only`(색상 경계 보정 전 2px 이웃 raw 실루엣,
//! 96 DPI), 글꼴 `~/Library/Fonts`. 전체 3쪽(한/글 2020 Print 3쪽과 같음).
//! - Native(조판 코드 head `caeabfa0d5`): 1쪽 98.23, 2쪽 98.59, 3쪽 100.00 — 전쪽 최저 98.23.
//! - fresh WASM(같은 head): 1쪽 98.32, 2쪽 98.59, 3쪽 100.00 — 전쪽 최저 98.32.
//! - 수정 전 Native(base `a85b3941fb`): 4쪽(쪽수 불일치), 1쪽 33.06, 2쪽 26.85, 3쪽 5.11.
//! - #9806 후속 보정 Native: 같은 2020 Print에서 1쪽 100.00, 2쪽 99.61, 3쪽 100.00.
//! - #9806 후속 보정 fresh WASM: 같은 2020 Print에서 1쪽 100.00, 2쪽 99.62, 3쪽 100.00.
//!
//! - [#9833] 2026-12-06 300 DPI 재측정(같은 2020 Print 1쪽): 첫 조각을 조각 내용으로 가운데
//!   정렬하면 글줄 윗변이 464·705·852px 로 PDF(464·705·852)와 같고, 저장 vpos 에 그대로 두면
//!   2px(96 DPI 0.64px) 위다. 96 DPI raw 는 두 경우 모두 1쪽 100.00·2쪽 99.61·3쪽 100.00 이라
//!   양쪽 100.00% 쪽의 ±1px 허용으로 첫 줄 위치를 고정한다.
//!
//! 증거: `mydocs/pr/assets/issue_9709/{native,wasm,base-native}/rowbreak_cell_negative_step_silhouette.tsv`
//! 와 같은 폴더의 review·overlay PNG.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue9709/rowbreak_cell_negative_step.hwp";
const HANCOM_PAGES: u32 = 3;
/// 칸 안 여백 위(141HU)와 칸 문단 0 의 저장 첫 줄 vpos(1000HU).
const CELL_PAD_TOP_HU: f64 = 141.0;
const FIRST_LINE_VPOS_HU: i32 = 1000;

fn hu_to_px(hu: f64) -> f64 {
    hu * 96.0 / 7200.0
}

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

/// 쪽에서 가장 높은 칸 — 쪽에 걸친 1×1 RowBreak 표의 칸 조각.
fn split_cell(root: &RenderNode) -> &RenderNode {
    nodes(root)
        .into_iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TableCell(_)))
        .max_by(|a, b| a.bbox.height.total_cmp(&b.bbox.height))
        .expect("쪽에 걸친 칸")
}

fn text_lines(root: &RenderNode) -> Vec<(BoundingBox, Option<i32>)> {
    nodes(root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line) => Some((node.bbox, line.vpos)),
            _ => None,
        })
        .collect()
}

fn has_run(root: &RenderNode, needle: &str) -> bool {
    nodes(root).into_iter().any(
        |node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(needle)),
    )
}

#[test]
fn negative_step_paragraph_stays_on_continuation_page() {
    let core = open();
    assert_eq!(
        core.page_count(),
        HANCOM_PAGES,
        "한/글 2020 Print 의 전체 쪽수"
    );
    let continuation = core.build_page_render_tree(1).expect("2쪽(표 이어진 조각)");
    let cell = split_cell(&continuation.root);
    assert!(
        has_run(cell, "원본대조필"),
        "칸 문단 35(「원본대조필」 표)는 앞 줄의 음수 줄간격 한 걸음 뒤에 이어 2쪽에 놓인다"
    );
    let last = core.build_page_render_tree(2).expect("3쪽");
    assert!(
        !has_run(&last.root, "원본대조필"),
        "칸 문단 35 는 따로 다음 쪽으로 넘어가지 않는다"
    );
}

#[test]
fn centered_cell_cut_to_top_places_first_line_at_stored_vpos_once() {
    let core = open();
    let first = core.build_page_render_tree(0).expect("1쪽(표 첫 조각)");
    let cell = split_cell(&first.root);
    let (line, _) = text_lines(cell)
        .into_iter()
        .find(|(_, vpos)| *vpos == Some(FIRST_LINE_VPOS_HU))
        .expect("칸 문단 0 의 첫 줄");
    let expected = hu_to_px(CELL_PAD_TOP_HU + f64::from(FIRST_LINE_VPOS_HU));
    let actual = line.y - cell.bbox.y;
    assert!(
        (actual - expected).abs() <= 1.0,
        "칸 첫 줄은 칸 위끝 + 안 여백 + 저장 vpos({expected:.2}px)에 한 번만 놓인다: {actual:.2}px"
    );
    let cell_bottom = cell.bbox.y + cell.bbox.height;
    for (line, vpos) in text_lines(cell) {
        assert!(
            line.y + line.height <= cell_bottom + 0.5,
            "첫 조각의 글줄(vpos {vpos:?})은 칸 아래끝 {cell_bottom:.2}px 안에 있다: {:.2}px",
            line.y + line.height
        );
    }
}

/// 고정형. 독립 한컴 2020 Print의 제목 말미 글자 원점으로 폭을 확인한다.
#[test]
fn declared_hancom_batang_fallback_preserves_title_half_spaces() {
    let mut core = open();
    let environment = FontEnvironment::from_json(
        r#"{"id":"hancom2020-print-fallback","substitutions":{"KoPub바탕체 Bold":"Haansoft Batang"}}"#,
    )
    .unwrap();
    core.set_font_environment(Some(environment)).unwrap();
    let page = core.build_page_render_tree(0).unwrap();
    let title = nodes(&page.root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run)
                if run.text == "후원회 설립 회의록")
        })
        .expect("표 칸의 첫 제목 글줄");
    // 첫 음절 원점 466.627px, 마지막 음절 원점 626.381px, 한 음절 전진 19.989px.
    let print_width = 626.381 - 466.627 + 19.989;
    assert!(
        (title.bbox.width - print_width).abs() <= 1.0,
        "두 공백을 포함한 제목 폭은 {print_width:.2}px여야 한다: {:.2}px",
        title.bbox.width,
    );
}
