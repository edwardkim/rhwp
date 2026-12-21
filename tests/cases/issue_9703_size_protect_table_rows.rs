//! 관계형 — [Issue #9703] 「크기 고정」(size_protect) 표는 칸 내용이 넘쳐도 행을 저장 칸 높이로 둔다.
//! 주석 갱신: 2026-12-19 (KST, UTC+9). 새 파일.
//!
//! 입력: `tests/fixtures/issue_9703/` — 한/글 2022(12.0.0.3747)로 새로 만든 가짜 견본(pyhwpx).
//! 2행 1열 표, 칸 높이 1282HU(안 여백 위아래 141HU), 첫 칸에 「가나다」 + 빈 줄 8개 + 「끝」.
//! - `protect_tac.hwp`: 크기 고정 켬, 글자처럼 취급
//! - `protect_flow.hwp`: 크기 고정 켬, 쪽 흐름(위아래 배치)
//! - `free_flow.hwp`: 크기 고정 끔(대조군)
//!
//! 독립 기준(2026-11-27 측정, 한/글 2022 「PDF로 저장」 → 96dpi PNG, 가로선 위치):
//! 크기 고정 두 견본의 첫 행은 약 17px(=1282HU)로 저장 칸 높이 그대로이고 넘친 줄은
//! 그려지지 않는다. 대조군 첫 행은 약 187px 로 내용만큼 커진다.
//! 이 PC 에는 한컴 2020/2024 와 Hancom PDF 프린터가 없어 인쇄 PDF 의 Native/fresh WASM
//! Visual Sweep 은 측정하지 않았다(미측정). 그래서 절대 px 좌표는 고정하지 않고, 저장 칸
//! 높이(원본 셀 속성)와 실제 행 경계·뒤 문단 위치의 관계만 검사한다.
//!
//! 수정 전(upstream/devel `c502cd8ed5`): 세 견본 모두 첫 행이 내용만큼 커진다(약 187.8px).

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 견본 칸 높이 1282HU 를 96dpi px 로 바꾼 값.
const DECLARED_ROW_PX: f64 = 1282.0 / 75.0;

struct Cell {
    row: u16,
    y: f64,
    height: f64,
    clip: bool,
    texts: Vec<(String, f64)>,
}

fn collect(node: &RenderNode, cells: &mut Vec<Cell>, tables: &mut Vec<(f64, f64)>) {
    match &node.node_type {
        RenderNodeType::Table(_) => tables.push((node.bbox.y, node.bbox.height)),
        RenderNodeType::TableCell(c) => {
            let mut texts = Vec::new();
            collect_texts(node, &mut texts);
            cells.push(Cell {
                row: c.row,
                y: node.bbox.y,
                height: node.bbox.height,
                clip: c.clip,
                texts,
            });
            return;
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, cells, tables);
    }
}

fn collect_texts(node: &RenderNode, out: &mut Vec<(String, f64)>) {
    if let RenderNodeType::TextRun(t) = &node.node_type {
        out.push((t.text.clone(), node.bbox.y));
    }
    for child in &node.children {
        collect_texts(child, out);
    }
}

fn load(name: &str) -> (u32, Vec<Cell>, Vec<(f64, f64)>) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("tests/fixtures/issue_9703/{name}.hwp"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{name} 읽기: {e}"));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let page = core.build_page_render_tree(0).expect("1쪽 render tree");
    let mut cells = Vec::new();
    let mut tables = Vec::new();
    collect(&page.root, &mut cells, &mut tables);
    assert_eq!(
        cells.len(),
        2,
        "{name}: 2행 1열 표여야 한다 — 시험 설정 오류"
    );
    assert_eq!(
        tables.len(),
        1,
        "{name}: 표가 하나여야 한다 — 시험 설정 오류"
    );
    (core.page_count(), cells, tables)
}

/// 크기 고정 표: 행은 저장 칸 높이 그대로, 둘째 행은 첫 행 바로 밑, 넘친 줄은 칸 clip 밖.
fn assert_size_protected(name: &str) {
    let (pages, cells, tables) = load(name);
    assert_eq!(pages, 1, "{name}: 쪽 수");
    let first = cells.iter().find(|c| c.row == 0).unwrap();
    let second = cells.iter().find(|c| c.row == 1).unwrap();
    for cell in [first, second] {
        assert!(
            (cell.height - DECLARED_ROW_PX).abs() < 0.1,
            "{name}: 행 {} 높이 {:.2}px 는 저장 칸 높이 {DECLARED_ROW_PX:.2}px 여야 한다",
            cell.row,
            cell.height
        );
    }
    assert!(
        (second.y - (first.y + first.height)).abs() < 0.1,
        "{name}: 둘째 행은 첫 행 바로 밑이어야 한다 ({:.2} vs {:.2})",
        second.y,
        first.y + first.height
    );
    let (table_y, table_h) = tables[0];
    assert!(
        (table_y + table_h - (second.y + second.height)).abs() < 0.1,
        "{name}: 표 아래끝은 둘째 행 아래끝이어야 한다"
    );
    // 넘친 줄(「끝」)은 첫 칸 clip 영역 밖에 있어 그려지지 않는다. 내용은 지우지 않는다.
    assert!(
        first.clip,
        "{name}: 첫 칸은 clip 되어야 넘친 줄이 안 보인다"
    );
    let texts: Vec<&str> = first.texts.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(texts.first(), Some(&"가나다"), "{name}: 첫 줄 보존");
    let (_, end_y) = first
        .texts
        .iter()
        .find(|(t, _)| t == "끝")
        .unwrap_or_else(|| panic!("{name}: 마지막 줄 「끝」이 문서 모델에서 사라지면 안 된다"));
    assert!(
        *end_y >= first.y + first.height,
        "{name}: 넘친 줄 「끝」({end_y:.2})은 칸 아래끝({:.2}) 밖이어야 한다",
        first.y + first.height
    );
}

#[test]
fn size_protected_treat_as_char_table_keeps_declared_rows() {
    assert_size_protected("protect_tac");
}

#[test]
fn size_protected_flow_table_keeps_declared_rows() {
    assert_size_protected("protect_flow");
}

/// 대조군: 크기 고정이 아니면 행이 넘친 줄을 모두 담도록 커진다(한/글도 약 187px).
#[test]
fn free_table_still_grows_with_overflowing_content() {
    let (pages, cells, _) = load("free_flow");
    assert_eq!(pages, 1);
    let first = cells.iter().find(|c| c.row == 0).unwrap();
    let second = cells.iter().find(|c| c.row == 1).unwrap();
    assert!(
        first.height > DECLARED_ROW_PX * 5.0,
        "크기 고정이 아닌 표의 첫 행({:.2}px)은 내용만큼 커져야 한다",
        first.height
    );
    let (_, end_y) = first.texts.iter().find(|(t, _)| t == "끝").unwrap();
    assert!(*end_y < first.y + first.height, "마지막 줄은 칸 안");
    assert!(
        second.y >= first.y + first.height - 0.1,
        "둘째 행은 커진 첫 행 밑"
    );
}
