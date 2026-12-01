//! 관계형 — [#9479] 단 위끝 TAC 표 문단의 앞 간격과, 음수 줄간격 문단 뒤 문단 기준 자리차지 표의
//! 저장 프레임(앞 줄 끝 + 바깥 상자 = host 줄, host 줄 끝 = 다음 줄). 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-12-01 KST (처음 작성)
//!
//! 입력: `samples/issue9479/customs_trade_first_tac_spacing.hwp` — 공개 보도자료(인천세관 2013년 3월
//! 수출입 동향) 1쪽을 `rhwp extract-pages` 로 발췌. PR #9524 검토에서 요청된 대조군 최소 재현본이다.
//! 기준: `pdf/issue9479/customs_trade_first_tac_spacing-2020.pdf` — 한/글 2020 Hancom PDF Print, 1쪽.
//!
//! 측정: 2026-12-01, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent, 96 DPI,
//! compat 2022, 1쪽 = 한/글 1쪽. head b5c9415f60(측정은 rebase 전 16ad7cd0a6, src 동일), base d8c68ada8d.
//! - Native: 1쪽 99.97 (전쪽 최저 99.97). base 79.99.
//! - fresh WASM: 1쪽 99.97 (전쪽 최저 99.97). base 80.24.
//!   남은 차이는 제목 표 2~3행 굵은 고딕 글자 폭(글꼴)뿐이고 표·괘선·문단 위치는 겹친다(확대 판독).
//! - 정식 증거: `mydocs/pr/assets/issue_9479/customs/{native,wasm,base-native,base-wasm}/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue9479/customs_trade_first_tac_spacing.hwp";
const HANCOM_PAGES: u32 = 1;
/// 단 위끝의 4×5 TAC 표 host 문단.
const OPENING_PARA: usize = 0;
/// 제목 1×1 TAC 표 host 문단.
const TITLE_PARA: usize = 2;
/// 본문 1×1 TAC 표 host 문단.
const BODY_PARA: usize = 4;

fn px(hu: i64) -> f64 {
    hu as f64 * 96.0 / 7200.0
}

fn open() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).expect("fixture");
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    core
}

fn section_para(core: &DocumentCore, index: usize) -> &Paragraph {
    &core.document().sections[0].paragraphs[index]
}

fn host_table(para: &Paragraph) -> &Table {
    para.controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("host 문단의 표")
}

fn first_vpos(para: &Paragraph) -> i64 {
    i64::from(para.line_segs[0].vertical_pos)
}

fn collect_text(node: &RenderNode, text: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        text.push_str(run.display_text.as_deref().unwrap_or(&run.text));
    }
    for child in &node.children {
        collect_text(child, text);
    }
}

/// `needle` 을 담은 글줄의 위끝 y.
fn line_top(node: &RenderNode, needle: &str) -> Option<f64> {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let mut text = String::new();
        collect_text(node, &mut text);
        return text.contains(needle).then_some(node.bbox.y);
    }
    node.children
        .iter()
        .find_map(|child| line_top(child, needle))
}

/// 문서 순서의 칸 위끝 y 와 그 칸의 글.
fn table_cells(node: &RenderNode, out: &mut Vec<(f64, String)>) {
    if matches!(node.node_type, RenderNodeType::TableCell(_)) {
        let mut text = String::new();
        collect_text(node, &mut text);
        out.push((node.bbox.y, text));
    }
    for child in &node.children {
        table_cells(child, out);
    }
}

#[test]
fn column_top_tac_table_keeps_the_spacing_before_its_stored_line_proves() {
    let mut core = open();
    // 문단 0: 저장 첫 줄 vpos 500 = 자기 앞 간격, lh 16866 (= 표 16300 + 바깥 여백 566), ls −1300.
    let opening = section_para(&core, OPENING_PARA);
    let opening_table = host_table(opening);
    let opening_seg = &opening.line_segs[0];
    assert!(opening_table.common.treat_as_char);
    assert!(
        opening_seg.vertical_pos > 0,
        "단 위끝 줄이 앞 간격만큼 내려와 저장됐다"
    );
    assert!(opening_seg.line_spacing < 0, "fixture 의 음수 줄간격");
    assert_eq!(
        opening_seg.line_height,
        opening_table.common.height as i32
            + i32::from(opening_table.outer_margin_top)
            + i32::from(opening_table.outer_margin_bottom),
        "저장 줄 상자가 표 바깥 상자와 같다"
    );
    let title = section_para(&core, TITLE_PARA);
    let title_table = host_table(title);
    assert!(title_table.common.treat_as_char);
    // 두 표 윗변 사이의 저장 거리: 각 줄 윗변 + 바깥 위 여백.
    let expected = px(
        (first_vpos(title) + i64::from(title_table.outer_margin_top))
            - (first_vpos(opening) + i64::from(opening_table.outer_margin_top)),
    );

    let tree = core.build_page_render_tree(0).unwrap();
    let mut cells = Vec::new();
    table_cells(&tree.root, &mut cells);
    let (opening_top, _) = cells.first().cloned().expect("단 위끝 표의 첫 칸");
    let (title_top, _) = cells
        .iter()
        .find(|(_, text)| text.starts_with("- 인천세관 2013년도 03월"))
        .cloned()
        .expect("제목 표의 칸");
    assert!(
        ((title_top - opening_top) - expected).abs() <= 1.0,
        "단 위끝 표와 제목 표 윗변 간격 {:.2}px 는 저장 사다리 {expected:.2}px (±1)",
        title_top - opening_top
    );
}

#[test]
fn para_float_table_after_negative_line_spacing_keeps_its_stored_host_line() {
    let mut core = open();
    let cell = &host_table(section_para(&core, BODY_PARA)).cells[0];
    // 칸 p[4]: 음수 줄간격(lh 1100, ls −220). p[5]: 문단 기준 자리차지 6×11 표 하나의 host.
    let previous = &cell.paragraphs[4];
    let host = &cell.paragraphs[5];
    let next = &cell.paragraphs[6];
    let previous_last = previous.line_segs.last().unwrap();
    assert!(previous_last.line_spacing < 0, "fixture 의 음수 줄간격");
    let table = host_table(host);
    assert!(!table.common.treat_as_char);
    // 저장 프레임: 앞 줄 끝 + (세로 오프셋 + 바깥 위 + 높이 + 바깥 아래) = host 줄, host 줄 끝 = 다음 줄.
    let previous_end = i64::from(previous_last.vertical_pos)
        + i64::from(previous_last.line_height)
        + i64::from(previous_last.line_spacing);
    let outer = i64::from(table.common.vertical_offset)
        + i64::from(table.outer_margin_top)
        + i64::from(table.common.height)
        + i64::from(table.outer_margin_bottom);
    assert_eq!(
        previous_end + outer,
        first_vpos(host),
        "host 줄은 바깥 상자 아래"
    );
    let host_seg = &host.line_segs[0];
    assert_eq!(
        first_vpos(host) + i64::from(host_seg.line_height) + i64::from(host_seg.line_spacing),
        first_vpos(next),
        "다음 문단은 host 줄 뒤"
    );
    let expected = px(first_vpos(next) - i64::from(previous_last.vertical_pos));

    let tree = core.build_page_render_tree(0).unwrap();
    // p[4] 의 글은 숫자 폭 공백(U+2007)을 쓴다.
    let before = line_top(&tree.root, "(단위\u{2007}:\u{2007}백만달러)").expect("표 앞 글줄");
    let after = line_top(&tree.root, "무역수지동향").expect("표 뒤 글줄");
    assert!(
        ((after - before) - expected).abs() <= 1.0,
        "표를 사이에 둔 글줄 간격 {:.2}px 는 저장 사다리 {expected:.2}px (±1)",
        after - before
    );
    // 표의 칸은 두 글줄 사이에 있다(순서·포함).
    let mut cells = Vec::new();
    table_cells(&tree.root, &mut cells);
    let (heading_top, _) = cells
        .iter()
        .find(|(_, text)| text.trim() == "구 분")
        .cloned()
        .expect("6×11 표의 머리 칸");
    assert!(before < heading_top && heading_top < after);
}
