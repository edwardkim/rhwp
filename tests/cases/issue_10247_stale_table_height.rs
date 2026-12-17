//! 관계형 — [#10247] 저장 줄이 있는 칸과 없는 칸이 섞인 표는 높이를 행에서 다시 구한다.
//! 주석 갱신 2026-12-17 13:20 KST(새 파일).
//!
//! 측정: 2026-12-17, `scripts/visual_sweep.py --silhouette-only` 96 DPI 전쪽,
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 실루엣). 공개 웹폰트와 그 환경을
//! Native·fresh WASM, 수정 전·후에 똑같이 공급했다.
//! 기준은 한컴 2024 Print(`pdf/issue10247/*-hancom2024.pdf`), 쪽수는 모두 한컴과 같다.
//! - 36443652(1쪽): Native 99.81, fresh WASM 99.81. 수정 전 64.63 / 64.62.
//! - 36411048(2쪽): 전쪽 최저 Native 99.75, fresh WASM 99.75. 수정 전 65.66 / 65.66.
//! - 36321423(1쪽): Native 97.69, fresh WASM 97.74. 수정 전 78.44 / 78.33. 남은 차이는 인쇄본이
//!   쓴 굴림·굴림체의 `*` 높이와 제목 획 굵기뿐이다(글꼴 예외 증거 제출).
//!
//! 증거: `mydocs/pr/assets/issue_10247/{native,wasm,base-native,base-wasm}/`.
//!
//! 근거: 서울시 공개 결재문서는 저장 뒤 일부 칸의 글과 줄만 지워, 표 높이(`hp:sz`)와 뒤 문단
//! 좌표가 예전 값이다. 같은 파일을 한/글 2020 으로 다시 저장하면 `sz` 가 행 합으로 바뀌고
//! 뒤 줄도 줄어든 만큼 당겨진다. `36321423-hancom2020-resaved.hwp` 가 그 재저장본이다.
//!
//! 반례 경계: 모든 칸에 저장 줄이 있는 같은 서식은 선언 높이가 행 합보다 커도 그대로다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

fn open(relative: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    DocumentCore::from_bytes(&std::fs::read(path).expect("read fixture")).expect("open fixture")
}

fn table(core: &DocumentCore, para: usize) -> &Table {
    core.document().sections[0].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("table")
}

fn first_line(core: &DocumentCore, para: usize) -> i32 {
    core.document().sections[0].paragraphs[para].line_segs[0].vertical_pos
}

/// 첫 쪽에서 문단이 소유한 최외곽 표와 첫 글줄의 상자.
fn painted(core: &DocumentCore, para: usize) -> (Option<BoundingBox>, Option<BoundingBox>) {
    fn walk(
        node: &RenderNode,
        para: usize,
        found: &mut (Option<BoundingBox>, Option<BoundingBox>),
    ) {
        match &node.node_type {
            RenderNodeType::Table(table) => {
                if table.para_index == Some(para) {
                    found.0.get_or_insert(node.bbox);
                }
                return;
            }
            RenderNodeType::TextLine(line) if line.para_index == Some(para) => {
                found.1.get_or_insert(node.bbox);
            }
            _ => {}
        }
        for child in &node.children {
            walk(child, para, found);
        }
    }
    let mut found = (None, None);
    walk(
        &core.build_page_render_tree(0).expect("tree").root,
        para,
        &mut found,
    );
    found
}

/// 파일 sz 18476 · 17738 · 29283 → 한/글 2020 재저장 sz 16653 · 16486 · 27683(반올림 ±1HU).
#[test]
fn stale_table_height_follows_its_rows() {
    for (document, para, hancom) in [
        ("samples/issue10247/36443652.hwpx", 0, 16653i64),
        ("samples/issue10247/36321423.hwpx", 0, 16486),
        ("samples/issue10247/36411048.hwpx", 1, 27683),
    ] {
        let core = open(document);
        let height = i64::from(table(&core, para).common.height);
        assert!((height - hancom).abs() <= 1, "{document}: {height}");
        let (drawn, _) = painted(&core, para);
        let drawn = drawn.expect("table node").height * 75.0;
        assert!((drawn - hancom as f64).abs() <= 2.0, "{document}: {drawn}");
    }
}

/// 같은 서식이지만 모든 칸에 저장 줄이 있는 표는 선언이 칸 선언 합(16312·26353)보다 커도 지킨다.
#[test]
fn fully_stored_tables_keep_their_declared_height() {
    let core = open(
        "samples/hwpx/opengov/36384285_결재문서본문_[여의도] 2026년 6월 기본업무수행 급식비 지급.hwpx",
    );
    let heights: Vec<u32> = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| &para.controls)
        .filter_map(|control| match control {
            Control::Table(table) => Some(table.common.height),
            _ => None,
        })
        .collect();
    assert_eq!(&heights[..2], &[16649, 28991]);
}

/// 표 뒤 저장 줄은 줄어든 만큼 당겨지고, 쪽에 고정된 표 아래의 줄은 그 표 아래끝에 남는다.
/// 기대값은 같은 문서를 한/글 2020 으로 다시 저장한 파일의 좌표다.
#[test]
fn following_lines_match_the_hancom_resave() {
    let core = open("samples/issue10247/36321423.hwpx");
    let resaved = open("samples/issue10247/36321423-hancom2020-resaved.hwp");
    for para in 0..3 {
        let (ours, hancom) = (first_line(&core, para), first_line(&resaved, para));
        assert!((ours - hancom).abs() <= 1, "문단 {para}: {ours} / {hancom}");
    }
}

#[test]
fn text_after_the_refreshed_table_closes_up() {
    let core = open("samples/issue10247/36411048.hwpx");
    assert_eq!(core.page_count(), 2, "한컴 2024 Print 와 같은 쪽수");
    let (body, _) = painted(&core, 1);
    let (_, blank) = painted(&core, 2);
    let (_, note) = painted(&core, 3);
    let (body, blank, note) = (body.unwrap(), blank.unwrap(), note.unwrap());
    // 바깥 아래 여백(853HU) 안에서 빈 줄이, 바로 다음 줄에서 안내문이 이어진다.
    let gap = blank.y - (body.y + body.height);
    assert!((0.0..=16.0).contains(&gap), "표와 빈 줄 사이 {gap}");
    assert!(note.y >= blank.y + blank.height && note.y - blank.y < 2.0 * blank.height);
}

/// 쪽 고정 표의 빈 앵커 줄이 표 위에 남았으면 다음 글은 표 바로 아래에서 시작한다.
#[test]
fn anchor_line_above_a_page_band_is_not_counted_below_it() {
    for document in [
        "samples/issue10247/36321423.hwpx",
        "samples/issue10247/36321423-hancom2020-resaved.hwp",
    ] {
        let core = open(document);
        let (band, _) = painted(&core, 1);
        let (_, next) = painted(&core, 2);
        let (band, next) = (band.unwrap(), next.unwrap());
        let gap = next.y - (band.y + band.height);
        // 바깥 아래 여백 852HU = 11.4px. 앵커 줄(16px + 9.6px)을 더하지 않는다.
        assert!((gap - 11.4).abs() <= 1.0, "{document}: {gap}");
    }
}

#[test]
fn refreshed_height_is_stable_across_hwpx_save() {
    let core = open("samples/issue10247/36443652.hwpx");
    let saved = DocumentCore::from_bytes(&core.export_hwpx_native().expect("save")).expect("open");
    assert_eq!(
        table(&saved, 0).common.height,
        table(&core, 0).common.height
    );
    let (ours, again) = (painted(&core, 1).1.unwrap(), painted(&saved, 1).1.unwrap());
    assert!((ours.y - again.y).abs() <= 0.5);
}
