//! 관계형·고정형 회귀. 머리 자리차지 표 아래 host 저장 줄의 TAC 표와 뒤 문단 위치(#10233).
//! 주석 갱신: 2026-12-12 10:22 KST, 새 파일.
//!
//! 측정: 2026-12-12, `scripts/visual_sweep.py --silhouette-only`, Print·compat2022·96DPI·보정 전2px raw.
//! `approval_header_inline_table.hwpx` 전1쪽: Native 100.00%, fresh WASM 100.00% (수정 전 Native 60.81%, fresh WASM 62.51%).
//! 독립 Print 와 쪽수가 같고 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! 근거: mydocs/pr/assets/issue_10233/{native,wasm}/approval_header_inline_table_silhouette.tsv.
//! PDF: pdf/issue10233/approval_header_inline_table-2020.pdf.
//! TAC 표 위끝·뒤 문단의 ±1px 관계는 양쪽 100.00% 쪽에서 독립 Print 확대 판독 뒤 고정한다.
//!
//! 재현물은 비공개 결재문서 원본(10k 오라클 36306566, 한/글 2020 11.0.0.8227 저장, 모든 문단에
//! 저장 `linesegarray`)에서 본문 글자만 중립 문자(한글·한자 `가`, 숫자 `0`, 라틴 `a`)로 바꾼
//! 파생본이다. 글자 수가 같아 저장 줄의 글자 위치·문단·표·글자모양 속성은 원본 그대로이고,
//! 메타데이터 제목·날짜와 미리보기 글은 지웠으며 로고 그림은 같은 크기의 흰 그림으로 바꿨다.
//! 기준 PDF 는 이 파생본을 한/글 2020(11.0.0.9172) Print(`hancom2020_pdf_driver_one_up`)한 것이며
//! 원본 Print 와 모든 글줄 기준선 y 가 같다.
//!
//! 0구역 문단 0 은 글자 없는 host 다: `[구역·단 정의][자리차지 표(문단 기준, 오프셋 0, 바깥 여백
//! 위 140·아래 852HU, 높이 16653HU)][TAC 표]`. 저장 줄은 둘이다 — 첫 줄 vpos 17645
//! = 0 + 140 + 16653 + 852(표 바깥 아래끝), 표 줄 19565 = 17645 + 1200 + 720, 다음 문단
//! 37373 = 19565 + 17028 + 780. 수정 전 rhwp 는 자리차지 표의 바깥 아래 여백을 흐름에 싣지 않고
//! (host 줄 하나일 때만 받던 저장 등식) TAC 표 줄의 줄간격 780HU 도 버려, TAC 표가 11.4px,
//! 뒤 문단이 21.8px 위로 왔고 조판의 단 사용 높이도 저장 사다리보다 짧았다.
//! 기대 관계(값은 모두 원본 저장값에서 계산):
//! - 쪽수는 한/글 Print 와 같다(고정형: 1쪽).
//! - TAC 표 위끝 = 자리차지 표 아래끝 + 바깥 아래 여백 + 첫 줄 전진(1200+720) + TAC 바깥 위 여백.
//! - 뒤 문단 첫 줄 위끝 = TAC 표 아래끝 + TAC 바깥 아래 여백 + 표 줄 줄간격(780).
//! - 머리 표 → TAC 표 → 뒤 문단 1·2·3 이 겹치지 않고 순서대로 놓인다.
//! - 조판의 단 사용 높이 = 저장 사다리의 단 끝(마지막 항목 pi4 저장 vpos + 줄 전진).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10233/approval_header_inline_table.hwpx";
const HU: f64 = 96.0 / 7200.0;
const TOL_PX: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
struct Rect {
    y: f64,
    h: f64,
}

impl Rect {
    fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

#[derive(Debug)]
struct Line {
    para: Option<usize>,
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
        y: n.bbox.y,
        h: n.bbox.height,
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
            page.lines.push(Line {
                para: line.para_index,
                rect: rect(n),
            });
        }
        _ => {}
    }
    for c in &n.children {
        collect(c, page);
    }
}

fn load() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn page(core: &DocumentCore, index: u32) -> Page {
    let tree = core.build_page_render_tree(index).expect("render tree");
    let mut out = Page::default();
    collect(&tree.root, &mut out);
    out
}

fn table(page: &Page, para: usize, control: usize) -> Rect {
    page.tables
        .iter()
        .find(|(p, c, _)| *p == para && *c == control)
        .map(|(_, _, r)| *r)
        .unwrap_or_else(|| panic!("문단 {para} 표 {control}: {:?}", page.tables))
}

fn first_line(page: &Page, para: usize) -> Rect {
    page.lines
        .iter()
        .find(|l| l.para == Some(para))
        .map(|l| l.rect)
        .unwrap_or_else(|| panic!("문단 {para} 의 줄: {:?}", page.lines))
}

#[test]
fn inline_table_line_below_header_float_follows_stored_ladder() {
    let core = load();
    assert_eq!(core.page_count(), 1, "한/글 2020 Print 와 같은 1쪽");
    let page = page(&core, 0);
    let header = table(&page, 0, 2);
    let inline = table(&page, 0, 4);

    // 자리차지 표 바깥 아래 여백 852 + 첫 줄 전진 1200 + 720 + TAC 바깥 위 여백 138.
    let expected_inline_top = header.bottom() + (852.0 + 1200.0 + 720.0 + 138.0) * HU;
    assert!(
        (inline.y - expected_inline_top).abs() <= TOL_PX,
        "TAC 표 위끝은 머리 표 바깥 아래끝 + 첫 줄 전진 + 바깥 위 여백: 기대 {expected_inline_top:.2}, 실제 {:.2}",
        inline.y
    );

    // TAC 바깥 아래 여백 138 + 표 줄 줄간격 780.
    let following = first_line(&page, 1);
    let expected_following = inline.bottom() + (138.0 + 780.0) * HU;
    assert!(
        (following.y - expected_following).abs() <= TOL_PX,
        "뒤 문단은 TAC 표 바깥 아래끝 + 표 줄 줄간격에서 시작: 기대 {expected_following:.2}, 실제 {:.2}",
        following.y
    );

    let order = [
        header,
        inline,
        following,
        first_line(&page, 2),
        first_line(&page, 3),
    ];
    for pair in order.windows(2) {
        assert!(
            pair[1].y >= pair[0].bottom() - 0.01,
            "머리 표 → TAC 표 → 뒤 문단이 겹치지 않고 순서대로: {pair:?}"
        );
    }
}

#[test]
fn typeset_column_height_matches_stored_ladder_after_header_float() {
    let core = load();
    let dump = core.dump_page_items_json(Some(0));
    let column = dump[0]["columns"][0].clone();
    let used = column["usedHeight"]
        .as_f64()
        .unwrap_or_else(|| panic!("usedHeight: {column}"));
    // 저장 사다리의 단 끝: 마지막 항목(pi4) 저장 줄 위치 + 줄 전진(줄 높이 + 줄간격).
    // 이 쪽은 `hwpUsedHeight` 를 내지 않으므로 저장 줄 값에서 직접 계산한다
    // (43229 + 1200 + 720 = 45149HU). 머리 표 바깥 상자를 빼면 조판이 이 값보다 짧아진다.
    let last = column["items"]
        .as_array()
        .and_then(|items| items.last())
        .unwrap_or_else(|| panic!("items: {column}"));
    assert_eq!(last["paraIndex"], 4, "단의 마지막 항목은 pi4: {last}");
    let stored_hu = |key: &str| {
        last["lineSegs"]["last"][key]
            .as_f64()
            .unwrap_or_else(|| panic!("lineSegs.last.{key}: {last}"))
    };
    let vpos = last["vpos"]["last"]
        .as_f64()
        .unwrap_or_else(|| panic!("vpos.last: {last}"));
    let stored = (vpos + stored_hu("lineHeight") + stored_hu("lineSpacing")) * HU;
    assert!(
        (used - stored).abs() <= TOL_PX,
        "조판의 단 사용 높이는 저장 사다리와 같다(머리 표 바깥 상자와 표 줄 줄간격 포함): 저장 {stored:.2}, 조판 {used:.2}"
    );
}
