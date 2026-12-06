//! 관계형 — 낡은 쪽 단위 음수 오프셋만 남은 1×1 RowBreak 표 칸의 자리차지 그림은 오프셋을 버리고 칸 선언 높이의 여유를 칸 세로 정렬로 나눈다. 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-12-02T07:10:00+09:00 (처음 작성)
//!
//! 입력 1: `samples/issue7198/156403546_negative_spacing_host_after_table.hwp` (기존 fixture, 21쪽).
//! 문단 88의 1×1 표 칸(선언 높이 14213HU, 안 여백 위·아래 141HU, 가운데 정렬)에 자리차지 그림(높이
//! 13239HU, 세로 오프셋 −61872HU)이 하나 있다. 표 세로 오프셋은 0.
//! 기준: 같은 폴더의 `-2020.pdf` — 한/글 2020 11.0.0.9172 Hancom PDF Print, 21쪽. 5쪽에서 그림은 칸 안
//! 여백 위끝보다 4.6px(여유 692HU 의 절반) 아래에 있다.
//! 수정 전: 낡은 오프셋 형상(#3738)을 칸 위끝에 붙여 그림이 4.6px 위였다(5쪽 Native 97.11).
//!
//! 입력 2(반례): `samples/정책연구용역사업 중간진도보고서(살아있는 간장 기증자의 의학적 선별기준 연구).hwp`
//! (기존 sample, 215쪽) 문단 357 — 같은 형상이지만 칸 선언 높이 282HU 가 안 여백뿐이라 여유가 없다.
//! 기준: `pdf/…-hwp-2024.pdf` 25쪽에서 그림은 칸 안 여백 위끝에 있다(같은 영역 블록 대조 0px).
//!
//! 측정: 2026-12-02, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent, 96 DPI,
//! compat 2022. 측정 소스는 `2b842312f6` 위의 이 변경(커밋 전 작업 트리).
//! - 입력 1 Native: 5쪽 99.92 (전 21쪽 최저 99.37, 7쪽). fresh WASM: 5쪽 99.99 (전 21쪽 최저 99.46, 7쪽).
//! - 입력 2 는 이 변경으로 SVG 가 바뀌지 않는다(전 215쪽 동일). 시각 수치는 #3738 의 기존 증거를 따른다.
//! - 정식 증거: `mydocs/pr/assets/issue_9479/followup/split_host_tail/{native,wasm}/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn px(hu: i64) -> f64 {
    hu as f64 * 96.0 / 7200.0
}

fn open(rel: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let bytes = std::fs::read(&path).expect("fixture");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn find<'a>(node: &'a RenderNode, pred: &dyn Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pred(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, pred))
}

/// (그림 위끝 − 표 위끝, 칸 위 안 여백, 칸 선언 높이의 여유) — px.
fn picture_drop(core: &mut DocumentCore, para: usize, page: u32) -> (f64, f64, f64) {
    let (pad_top, slack) = {
        let host = &core.document().sections[0].paragraphs[para];
        let [Control::Table(table)] = host.controls.as_slice() else {
            panic!("문단 {para} 는 표 하나");
        };
        assert_eq!((table.row_count, table.col_count), (1, 1));
        assert_eq!(table.common.vertical_offset, 0, "표 세로 오프셋은 0");
        let cell = &table.cells[0];
        let [Control::Picture(picture)] = cell.paragraphs[0].controls.as_slice() else {
            panic!("칸의 그림 하나");
        };
        assert!(
            (picture.common.vertical_offset as i32) < -40_000,
            "쪽 단위 음수 오프셋"
        );
        let pad_top = i64::from(cell.padding.top);
        let slack = i64::from(cell.height)
            - pad_top
            - i64::from(cell.padding.bottom)
            - i64::from(picture.common.height);
        (px(pad_top), px(slack.max(0)))
    };
    let tree = core.build_page_render_tree(page).expect("render tree");
    let table = find(&tree.root, &|node| {
        matches!(&node.node_type, RenderNodeType::Table(t)
            if t.para_index == Some(para) && t.cell_context.is_none())
    })
    .expect("표");
    let image = find(table, &|node| {
        matches!(node.node_type, RenderNodeType::Image(_))
    })
    .expect("칸의 그림");
    (image.bbox.y - table.bbox.y, pad_top, slack)
}

#[test]
fn stale_offset_picture_is_centered_in_the_declared_cell_slack() {
    let mut core = open("samples/issue7198/156403546_negative_spacing_host_after_table.hwp");
    assert_eq!(core.page_count(), 21, "한/글 Print 의 전체 쪽수");
    let (drop, pad_top, slack) = picture_drop(&mut core, 88, 4);
    assert!(slack > 8.0, "fixture 의 칸 선언 높이 여유 {slack:.2}px");
    assert!(
        (drop - (pad_top + slack / 2.0)).abs() <= 1.0,
        "그림 위끝 {drop:.2}px 는 안 여백 {pad_top:.2}px + 여유의 절반 {:.2}px (±1)",
        slack / 2.0
    );
}

#[test]
fn stale_offset_picture_without_declared_slack_stays_at_the_cell_padding() {
    let mut core = open(
        "samples/정책연구용역사업 중간진도보고서(살아있는 간장 기증자의 의학적 선별기준 연구).hwp",
    );
    assert_eq!(core.page_count(), 215, "한/글 Print 의 전체 쪽수");
    let (drop, pad_top, slack) = picture_drop(&mut core, 357, 24);
    assert_eq!(slack, 0.0, "칸 선언 높이에 여유가 없다");
    assert!(
        (drop - pad_top).abs() <= 1.0,
        "그림 위끝 {drop:.2}px 는 안 여백 {pad_top:.2}px (±1)"
    );
}
