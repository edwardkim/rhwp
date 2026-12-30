//! 관계형. 문서 #347의 병합 칸 표가 쪽 경계에서 나뉠 때 이어받은 조각의 상자와 행 소속을 검사한다. 상자 높이는 원본의 저장 줄과 칸 여백에서 계산하고, 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T04:20:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #347 quota-tariff-rule-amendment.hwpx: 전체 63쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 9쪽 99.97 / 99.98, 12쪽 99.95 / 99.96, 15쪽 99.96 / 99.96, 17쪽 99.98 / 99.98, 47쪽 99.99 / 99.99.
//!   전쪽 최저: Native 98.38(63쪽), fresh WASM 98.36(63쪽).
//! 증거: mydocs/pr/assets/issue_727_page_number/quota/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const TARIFF: &str = "samples/docs347/quota-tariff-rule-amendment.hwpx";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(TARIFF);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 63);
    core
}

struct Slot {
    row: u16,
    col: u16,
    top: f64,
    height: f64,
    text: String,
}

fn text_of(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(run.display_text.as_deref().unwrap_or(run.text.as_str()));
    }
    for child in &node.children {
        text_of(child, out);
    }
}

/// 그 쪽의 칸을 그리는 순서로 모은다.
fn slots(core: &DocumentCore, number: u32) -> Vec<Slot> {
    let tree = core
        .build_page_render_tree(number - 1)
        .expect("render tree");
    let (mut found, mut stack) = (Vec::new(), vec![&tree.root]);
    while let Some(node) = stack.pop() {
        if let RenderNodeType::TableCell(cell) = &node.node_type {
            let mut text = String::new();
            text_of(node, &mut text);
            found.push(Slot {
                row: cell.row,
                col: cell.col,
                top: node.bbox.y,
                height: node.bbox.height,
                text,
            });
        }
        stack.extend(node.children.iter().rev());
    }
    found
}

fn first_row(slots: &[Slot]) -> Vec<&Slot> {
    let row = slots.iter().map(|slot| slot.row).min().expect("cells");
    slots.iter().filter(|slot| slot.row == row).collect()
}

/// 새 쪽 원점에서 다시 시작한 빈 끝 줄은 줄 높이 1200HU 와 위아래 칸 여백 276HU 의 상자를 갖는다.
#[test]
fn docs_347_a_restarted_blank_line_keeps_the_cell_padding() {
    let core = open();
    let page = slots(&core, 9);
    let first = first_row(&page);
    assert_eq!(first[0].row, 20);
    for slot in first {
        assert!(slot.text.trim().is_empty(), "{}", slot.text);
        let expected = (1200.0 + 276.0) * HU;
        assert!((slot.height - expected).abs() < 0.1, "{}", slot.height);
    }
}

/// 한 번만 나뉜 행의 뒤 조각은 선언 높이에서 앞 조각이 수용한 상자를 뺀 나머지를 갖는다.
#[test]
fn docs_347_a_split_row_keeps_its_declared_height_over_two_pages() {
    let core = open();
    let height = |number: u32| {
        slots(&core, number)
            .iter()
            .find(|slot| slot.row == 61 && slot.col == 0)
            .map_or(0.0, |slot| slot.height)
    };
    let (before, after) = (height(11), height(12));
    let declared = 7956.0 * HU;
    assert!(before > 0.0 && after > 0.0, "{before} {after}");
    assert!((before + after - declared).abs() < 0.1, "{before} {after}");
}

/// 병합 행 묶음이 쪽 끝을 채워도 새 쪽 원점으로 되감긴 빈 끝 줄은 다음 쪽 첫머리에 남는다.
#[test]
fn docs_347_a_filled_row_block_leaves_its_restarted_line_to_the_next_page() {
    let core = open();
    let (before, after) = (slots(&core, 16), slots(&core, 17));
    assert_eq!(before.iter().map(|slot| slot.row).max(), Some(57));
    let blank: Vec<_> = after.iter().filter(|slot| slot.row < 58).collect();
    assert!(!blank.is_empty());
    assert!(blank.iter().all(|slot| slot.text.trim().is_empty()));
    let next = after.iter().find(|slot| slot.row == 58).expect("row 58");
    let end = blank
        .iter()
        .map(|slot| slot.top + slot.height)
        .fold(0.0, f64::max);
    assert!((next.top - end).abs() < 0.1, "{} {end}", next.top);
}

/// 남은 띠에 칸 여백조차 둘 수 없으면 병합 칸이 시작한 행부터 다음 쪽에서 연다.
#[test]
fn docs_347_rows_that_cannot_open_start_on_the_next_page() {
    let core = open();
    let (before, after) = (slots(&core, 46), slots(&core, 47));
    assert_eq!(before.iter().map(|slot| slot.row).max(), Some(383));
    let opened = after
        .iter()
        .find(|slot| slot.row == 384 && slot.col == 2)
        .expect("row 384");
    assert!(opened.text.contains("3. 기타"), "{}", opened.text);
}
