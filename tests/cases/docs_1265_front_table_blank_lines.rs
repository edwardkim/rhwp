//! 관계형 + 고정형(쪽수). 문서 #1265의 글 앞으로 표 밑 빈 줄과 표 조각의 바깥 여백을 검사한다.
//! 주석 갱신 2026-12-26T15:07:39+09:00 · 직전 변경 2026-12-26T15:07:25+09:00 12d2863486c9a3cd41dc0eb7159746dd1d98e255
//! 쪽 소속·순서·저장 줄 위치와의 관계를 보며, 화면의 절대 좌표는 고정하지 않는다. 고정값은 한글 인쇄본의 76쪽뿐이다.
//! 측정 2026-12-25, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! kiat_platform_rfp.hwpx: 전체 76쪽(한글 2020·2024 인쇄본과 같음, 수정 전 rhwp 77쪽).
//!   한글 2020 기준 68·69쪽 Native 100.00 / fresh WASM 100.00, 전쪽 최저 98.44 / 98.44(76쪽).
//!   한글 2024 기준 68·69쪽 Native 100.00 / fresh WASM 100.00, 전쪽 최저 98.26 / 98.26(75쪽).
//! picture_band_cell_spaces.hwp(반례): 전체 2쪽, 1·2쪽 Native 100.00 / fresh WASM 100.00, 전쪽 최저 100.00 / 100.00.
//! 증거: mydocs/pr/assets/issue_1265_front_table_blank_lines/
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::shape::TextWrap;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;
use std::path::PathBuf;

const SAMPLE: &str = "samples/docs1265/kiat_platform_rfp.hwpx";
/// 두 쪽에 걸친 글 앞으로 표의 앵커 문단.
const FRONT_TABLE: usize = 550;
/// 표 밑 빈 줄이 끝난 뒤의 첫 본문 문단과, 그 다음 표의 문단.
const RESUMED_TEXT: usize = 593;
const NEXT_TABLE: usize = 594;
/// 앞 쪽에서 이어지는 어울림 표와, 그 끝 조각 바로 아래 문단.
const SQUARE_TABLE: usize = 547;
const AFTER_SQUARE: usize = 548;

fn load(sample: &str) -> DocumentCore {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(sample);
    DocumentCore::from_bytes(&std::fs::read(path).expect(sample)).expect("문서 로드")
}

fn core() -> &'static DocumentCore {
    // `DocumentCore` 는 스레드 사이에 공유할 수 없어 스레드마다 한 번만 연다.
    thread_local! {
        static CORE: &'static DocumentCore = Box::leak(Box::new(load(SAMPLE)));
    }
    CORE.with(|core| *core)
}

fn px(hu: i32) -> f64 {
    rhwp::renderer::hwpunit_to_px(hu, 96.0)
}

fn collect<'a>(
    node: &'a RenderNode,
    pick: &dyn Fn(&RenderNode) -> bool,
    out: &mut Vec<&'a RenderNode>,
) {
    if pick(node) {
        out.push(node);
    }
    for child in &node.children {
        collect(child, pick, out);
    }
}

/// 한 쪽(1부터)의 단 위끝과, 본문 표·첫 줄의 (위끝, 아래끝). 좌표는 단 위끝 기준이다.
struct Page {
    root: RenderNode,
    top: f64,
}

impl Page {
    fn new(page: u32) -> Self {
        Self::of(core(), page)
    }

    fn of(core: &DocumentCore, page: u32) -> Self {
        let root = core.build_page_render_tree(page - 1).expect("쪽").root;
        let mut columns = Vec::new();
        collect(
            &root,
            &|node| matches!(node.node_type, RenderNodeType::Column(_)),
            &mut columns,
        );
        let top = columns.first().expect("본문 단").bbox.y;
        Self { root, top }
    }

    fn first(&self, pick: &dyn Fn(&RenderNode) -> bool) -> Option<(f64, f64)> {
        let mut out = Vec::new();
        collect(&self.root, pick, &mut out);
        out.first().map(|node| {
            let y = node.bbox.y - self.top;
            (y, y + node.bbox.height)
        })
    }

    fn table(&self, para: usize) -> Option<(f64, f64)> {
        self.first(&|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.section_index == Some(0) && table.para_index == Some(para))
        })
    }

    fn line(&self, para: usize) -> Option<(f64, f64)> {
        self.first(&|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.section_index == Some(0)
                    && line.para_index == Some(para)
                    && line.line_index == Some(0))
        })
    }
}

fn stored_top(para: usize) -> f64 {
    px(core().document().sections[0].paragraphs[para].line_segs[0].vertical_pos)
}

/// (바깥 위 여백, 바깥 아래 여백) px
fn outer_margins(para: usize, wrap: TextWrap) -> (f64, f64) {
    let table = core().document().sections[0].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("표");
    assert_eq!(table.common.text_wrap, wrap, "원본의 배치 방식");
    (
        px(i32::from(table.outer_margin_top)),
        px(i32::from(table.outer_margin_bottom)),
    )
}

/// 글 앞으로 표 밑 빈 줄은 표의 이어진 조각이 연 쪽을 다시 넘기지 않는다.
///
/// 관계: 표의 끝 조각과 빈 줄 다음의 본문·표가 같은 쪽에 있고, 본문은 원본 저장 위치에서 표
/// 조각보다 아래에 시작한다. 수정 전에는 빈 줄이 쪽을 한 번 더 넘겨 본문이 70쪽에 있었다.
#[test]
fn body_after_the_blank_run_continues_beside_the_last_front_table_fragment() {
    let (opening, closing) = (Page::new(68), Page::new(69));
    assert!(opening.table(FRONT_TABLE).is_some(), "68쪽 첫 조각");
    let fragment = closing.table(FRONT_TABLE).expect("69쪽 끝 조각");
    let text = closing.line(RESUMED_TEXT).expect("69쪽 본문");
    let next = closing.table(NEXT_TABLE).expect("69쪽 다음 표");
    assert!(
        (text.0 - stored_top(RESUMED_TEXT)).abs() <= 1.0,
        "본문 {:.2}px, 저장 위치 {:.2}px",
        text.0,
        stored_top(RESUMED_TEXT)
    );
    assert!(
        fragment.1 <= text.0 && text.1 <= next.0,
        "표·본문·표의 순서"
    );
    assert!(
        Page::new(70).line(RESUMED_TEXT).is_none(),
        "본문은 한 번만 나온다"
    );
}

/// 저장 줄이 되감기는 경계에서도 편집용 문단과 본문이 같은 쪽 좌표계를 쓴다.
/// 68쪽 마지막 빈 줄과 69쪽 첫 빈 줄을 포함해 표 아래 빈 문단이 한 번씩만 존재해야 한다.
#[test]
fn blank_carets_follow_the_stored_page_boundary_under_the_front_table() {
    let opening = Page::new(68);
    let closing = Page::new(69);
    assert!(stored_top(572) > stored_top(573));
    for para in (FRONT_TABLE + 1)..RESUMED_TEXT {
        let (page, owner) = if para <= 572 {
            (68, &opening)
        } else {
            (69, &closing)
        };
        let position: serde_json::Value =
            serde_json::from_str(&core().get_page_of_position_native(0, para).unwrap()).unwrap();
        assert_eq!(position["page"], page - 1, "문단 {para}의 소속");
        let rect: serde_json::Value =
            serde_json::from_str(&core().get_cursor_rect_native(0, para, 0).unwrap()).unwrap();
        assert_eq!(rect["pageIndex"], page - 1, "문단 {para}의 커서");
        assert!(rect["height"].as_f64().unwrap() > 0.0);
        let mut markers = Vec::new();
        for side in [&opening, &closing] {
            collect(
                &side.root,
                &|node| {
                    matches!(&node.node_type,
                RenderNodeType::TextRun(run) if run.section_index == Some(0)
                    && run.para_index == Some(para) && run.cell_context.is_none()
                    && run.is_para_end)
                },
                &mut markers,
            );
        }
        assert_eq!(markers.len(), 1, "문단 {para}의 중복 또는 누락");
        let y = markers[0].bbox.y;
        assert!(
            (y - owner.top - stored_top(para)).abs() < 0.01,
            "문단 {para}의 저장 줄 원점"
        );
        // 커서 API는 소수 첫째 자리까지 반환한다.
        assert!(
            (rect["y"].as_f64().unwrap() - y).abs() < 0.1,
            "문단 {para}의 커서 원점"
        );
    }
    let body: serde_json::Value =
        serde_json::from_str(&core().get_cursor_rect_native(0, RESUMED_TEXT, 0).unwrap()).unwrap();
    assert_eq!(body["pageIndex"], 68);
    assert!(body["y"].as_f64().unwrap() > closing.top + stored_top(592));
}

/// 표 때문에 늘어난 쪽이 없다.
#[test]
fn the_document_keeps_the_printed_page_count() {
    assert_eq!(core().page_count(), 76, "한/글 2020·2024 Print 의 쪽수");
}

/// 글 앞으로 표의 첫 조각도 앵커 줄에서 바깥 위 여백만큼 내려와 시작한다.
#[test]
fn the_first_front_table_fragment_opens_its_outer_top_margin() {
    let (margin, _) = outer_margins(FRONT_TABLE, TextWrap::InFrontOfText);
    assert!(margin > 1.0, "대상 표에는 바깥 위 여백이 있다");
    let table = Page::new(68).table(FRONT_TABLE).expect("첫 조각");
    let expected = stored_top(FRONT_TABLE) + margin;
    assert!(
        (table.0 - expected).abs() <= 0.5,
        "표 위끝 {:.2}px, 저장 줄 + 바깥 위 여백 {expected:.2}px",
        table.0
    );
}

/// 어울림 표의 끝 조각 아래 문단은 바깥 아래 여백을 지나 원본 저장 위치에서 시작한다.
#[test]
fn the_last_square_table_fragment_closes_its_outer_bottom_margin() {
    let (_, margin) = outer_margins(SQUARE_TABLE, TextWrap::Square);
    let page = Page::new(68);
    let table = page.table(SQUARE_TABLE).expect("끝 조각");
    let text = page.line(AFTER_SQUARE).expect("뒤 문단");
    assert!(
        (text.0 - table.1 - margin).abs() <= 0.5,
        "표와 문단 사이 {:.2}px, 바깥 아래 여백 {margin:.2}px",
        text.0 - table.1
    );
    assert!((text.0 - stored_top(AFTER_SQUARE)).abs() <= 0.5);
}

/// 반례: 쪽 영역 안으로 제한한 글 앞으로 표는 바깥 위 여백을 한 번만 연다.
///
/// 앞 문단은 14pt 빈 줄(줄간격 160%)이고 표는 그 아래 문단에서 7018HU 내려와 놓인다.
#[test]
fn a_page_bound_front_table_opens_its_outer_top_margin_once() {
    let document = load("samples/issue7500/picture_band_cell_spaces.hwp");
    let page = Page::of(&document, 1);
    let blank = page.line(2).expect("앞 빈 줄");
    let table = page.table(3).expect("첫 조각");
    let expected = blank.0 + px(1400 * 160 / 100) + px(7018) + px(141);
    assert!(
        (table.0 - expected).abs() <= 0.5,
        "표 위끝 {:.2}px, 문단 + 세로 위치 + 바깥 위 여백 {expected:.2}px",
        table.0
    );
}
