//! 관계형·고정형 회귀. 합성 줄 문단의 자리차지 표 앵커 줄·뒤 줄 밀기와 TAC 표 줄의 채움·양쪽 정렬(#10183).
//! 주석 갱신: 2026-12-11T16:00:23+09:00, 새 파일.
//!
//! 측정: 2026-12-11 KST, `scripts/visual_sweep.py --silhouette-only`, Print·compat2022·96DPI·보정 전2px raw.
//! `anchor_line_inline_float.hwpx` 전2쪽: Native 100.00/100.00%, fresh WASM 100.00/100.00%.
//! `anchor_line_split_host.hwpx` 전1쪽: Native 100.00%, fresh WASM 100.00%.
//! 두 원본 모두 독립 Print 와 쪽수가 같고 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! 근거: mydocs/pr/assets/issue_10183/{native,wasm}/anchor_line_*_silhouette.tsv.
//! PDF: pdf/issue10183/anchor_line_inline_float-2020.pdf, pdf/issue10183/anchor_line_split_host-2020.pdf.
//! 표 위끝·뒤 줄·뒤 문단의 ±1px 관계는 양쪽 100.00% 쪽에서 독립 Print 확대 판독 뒤 고정한다.
//!
//! 재현물은 비공개 결재문서 원본 두 건(10k 오라클 36383989·36414662, 한컴오피스 2020 저장,
//! `linesegarray` 없음)에서 본문 글자만 중립 문자(한글 `가`, 숫자 `0`, 라틴 `a`)로 바꾼
//! 파생본이다. 문단·표·글자모양 속성과 저장 줄 부재는 원본 그대로이고, 메타데이터 제목·날짜와
//! 미리보기 글은 지웠으며 로고 그림은 같은 크기의 흰 그림으로 바꿨다. 기준 PDF 는 이 파생본을
//! 한/글 2020(11.0.0.9172) Print(`hancom2020_pdf_driver_one_up`)한 것이다.
//!
//! `anchor_line_split_host.hwpx` 0구역 문단 2: 저장 줄 없는 8줄 문단의 다섯째 줄 머리에 문단 기준
//! 자리차지 표(세로 오프셋 1345HU, 바깥 여백 위 140·아래 852HU)가 있다. 한/글은 표 조판부호가
//! 든 줄 위에서 오프셋을 재고, 앞 다섯 줄은 제자리에 두며 여섯째 줄부터 표 바깥 아래끝에 잇는다.
//! 수정 전 rhwp 는 문단 위 + 오프셋에 표를 두고 뒤 줄을 밀지 않았다.
//!
//! `anchor_line_inline_float.hwpx` 0구역 문단 7: `[자리차지 표(오프셋 13666HU, 가로 1191HU)][공백]
//! [TAC 표][공백 4]가. …`. 한/글은 TAC 표 줄 위를 앵커 줄로 삼고, TAC 표 뒤 공백 2개를 첫 줄 끝에
//! 건다(다음 줄은 공백 2개로 시작). 첫 줄은 양쪽 정렬로 남는 폭을 앵커 뒤 공백에 주어 TAC 표
//! 바깥 오른끝이 단 오른끝(줄 폭 49608HU)에 닿는다. 자리차지 표를 뺀 대조 변형(한/글 Print
//! 표 머리글 x 118.2px, 원본 125.7px, 공백을 뺀 변형 111.5px)에서는 줄 머리 공백이 자연 폭에
//! 머문다 — 앵커 제어문자도 양쪽 정렬의 줄 요소다.
//! 기대 관계:
//! - 쪽수는 한/글 Print 와 같다(고정형: 1쪽, 2쪽).
//! - 표 위끝 = 앵커 줄 위끝 + 세로 오프셋 + 바깥 위 여백(원본 값에서 계산).
//! - 앵커 줄까지는 표 위에, 뒤 줄은 표 바깥 아래끝부터 순서대로 놓이고 줄이 빠지거나 겹치지 않는다.
//! - TAC 표 바깥 오른끝 = 단 왼끝 + 줄 폭, 둘째 줄은 공백 2개로 시작한다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SPLIT_HOST: &str = "samples/issue10183/anchor_line_split_host.hwpx";
const INLINE_FLOAT: &str = "samples/issue10183/anchor_line_inline_float.hwpx";
const HU: f64 = 96.0 / 7200.0;
const TOL_PX: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn bottom(&self) -> f64 {
        self.y + self.h
    }
    fn right(&self) -> f64 {
        self.x + self.w
    }
}

#[derive(Debug)]
struct Line {
    para: Option<usize>,
    index: Option<u32>,
    text: String,
    rect: Rect,
}

#[derive(Debug, Default)]
struct Page {
    lines: Vec<Line>,
    /// (문단, 제어문, 상자)
    tables: Vec<(usize, usize, Rect)>,
}

fn rect(n: &RenderNode) -> Rect {
    Rect {
        x: n.bbox.x,
        y: n.bbox.y,
        w: n.bbox.width,
        h: n.bbox.height,
    }
}

fn text_of(n: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &n.node_type {
        out.push_str(&run.text);
    }
    for c in &n.children {
        text_of(c, out);
    }
}

fn collect(n: &RenderNode, page: &mut Page) {
    match &n.node_type {
        RenderNodeType::Table(table) => {
            if let (Some(para), Some(control)) = (table.para_index, table.control_index) {
                page.tables.push((para, control, rect(n)));
            }
            // 표 안 글줄은 본문 흐름이 아니다.
            return;
        }
        RenderNodeType::TextLine(line) => {
            let mut text = String::new();
            text_of(n, &mut text);
            page.lines.push(Line {
                para: line.para_index,
                index: line.line_index,
                text,
                rect: rect(n),
            });
        }
        _ => {}
    }
    for c in &n.children {
        collect(c, page);
    }
}

fn pages(fixture: &str) -> Vec<Page> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("render tree");
            let mut out = Page::default();
            collect(&tree.root, &mut out);
            out
        })
        .collect()
}

fn table(page: &Page, para: usize, control: usize) -> Rect {
    page.tables
        .iter()
        .find(|(p, c, _)| *p == para && *c == control)
        .map(|(_, _, r)| *r)
        .unwrap_or_else(|| panic!("문단 {para} 표 {control}: {:?}", page.tables))
}

fn para_lines(page: &Page, para: usize) -> Vec<&Line> {
    page.lines.iter().filter(|l| l.para == Some(para)).collect()
}

#[test]
fn split_host_table_anchors_on_control_line_and_pushes_following_lines() {
    let pages = pages(SPLIT_HOST);
    assert_eq!(pages.len(), 1, "한/글 2020 Print 와 같은 1쪽");
    let page = &pages[0];
    let tbl = table(page, 2, 0);
    let lines = para_lines(page, 2);
    let indices: Vec<u32> = lines.iter().filter_map(|l| l.index).collect();
    assert_eq!(
        indices,
        (0..8).collect::<Vec<_>>(),
        "문단 2 의 8줄이 빠짐·중복 없이 순서대로: {lines:?}"
    );

    let anchor = lines[4];
    let expected_top = anchor.rect.y + (1345.0 + 140.0) * HU;
    assert!(
        (tbl.y - expected_top).abs() <= TOL_PX,
        "표 위끝은 조판부호 줄(다섯째 줄) 위 + 오프셋 1345HU + 바깥 위 여백: 기대 {expected_top:.2}, 실제 {:.2}",
        tbl.y
    );
    for line in &lines[..5] {
        assert!(
            line.rect.bottom() <= tbl.y + 0.01,
            "앵커 줄까지는 표 위에 남는다: {line:?}, 표 {tbl:?}"
        );
    }
    let band_end = tbl.bottom() + 852.0 * HU;
    assert!(
        (lines[5].rect.y - band_end).abs() <= TOL_PX,
        "여섯째 줄은 표 바깥 아래끝 {band_end:.2} 에서 시작한다: {:?}",
        lines[5]
    );
    for pair in lines[5..].windows(2) {
        assert!(
            pair[1].rect.y >= pair[0].rect.bottom() - 0.01,
            "뒤 줄은 겹치지 않고 순서대로: {pair:?}"
        );
    }
}

#[test]
fn inline_float_host_anchors_on_tac_row_and_justifies_after_anchor() {
    let pages = pages(INLINE_FLOAT);
    assert_eq!(pages.len(), 2, "한/글 2020 Print 와 같은 2쪽");
    let page = &pages[0];
    let float = table(page, 7, 0);
    let inline = table(page, 7, 1);

    // 두 표의 바깥 위 여백은 같은 140HU 다. 앵커 줄 위끝은 TAC 표 줄 위끝이다.
    let gap = float.y - inline.y;
    assert!(
        (gap - 13666.0 * HU).abs() <= TOL_PX,
        "자리차지 표는 TAC 표 줄 위 + 오프셋 13666HU: 실제 간격 {gap:.2}"
    );

    // 자리차지 표의 가로 오프셋(1191HU)과 바깥 왼 여백(140HU)으로 단 왼끝을 되돌린다.
    let column_left = float.x - (1191.0 + 140.0) * HU;
    let column_right = column_left + 49608.0 * HU;
    let inline_outer_right = inline.right() + 140.0 * HU;
    assert!(
        (inline_outer_right - column_right).abs() <= TOL_PX,
        "양쪽 정렬로 TAC 표 바깥 오른끝이 단 오른끝 {column_right:.2} 에 닿는다: 실제 {inline_outer_right:.2}"
    );

    let lines = para_lines(page, 7);
    let text_line = lines
        .iter()
        .find(|l| l.text.trim_start().starts_with("가."))
        .unwrap_or_else(|| panic!("문단 7 의 글 줄: {lines:?}"));
    let leading = text_line.text.chars().take_while(|c| *c == ' ').count();
    assert_eq!(
        leading, 2,
        "TAC 표 뒤 공백 2개는 첫 줄 끝에 걸리고 둘째 줄은 공백 2개로 시작: {text_line:?}"
    );
    assert!(
        text_line.rect.y >= inline.bottom() && text_line.rect.bottom() <= float.y,
        "글 줄은 TAC 표 아래, 자리차지 표 위: 줄 {text_line:?}, TAC {inline:?}, 자리차지 {float:?}"
    );

    let following = para_lines(page, 8);
    let first = following.first().expect("문단 8 의 줄");
    let band_end = float.bottom() + 140.0 * HU;
    assert!(
        (first.rect.y - band_end).abs() <= TOL_PX,
        "뒤 문단은 자리차지 표 바깥 아래끝 {band_end:.2} 에서 시작: {first:?}"
    );
}
