//! 관계형(칸 안쪽 상자의 위·아래 여유, 행 보존) — 중첩 표의 행 사이에서 나뉜 가운데 정렬 칸(#11136).
//! 주석 갱신: 2026-12-29 23:23 KST
//!
//! 측정일 2026-12-29, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 3142bedbc2 의 Native 다. 전체 9쪽으로 한컴과 같다.
//!
//! - `samples/issue11136/weekly_plan.hwp`(산업통상자원부 공개 보도자료)
//!   ↔ `pdf/issue11136/weekly_plan-2020.pdf`:
//!   1쪽 수정 전 70.45, 수정 후 Native 99.95, fresh WASM 99.95
//!   2쪽 수정 전 52.22, 수정 후 Native 99.88, fresh WASM 99.94
//! - 전쪽 최저는 Native 99.81(3·5쪽), fresh WASM 99.66(3쪽)이다.
//!
//! 원본은 하이퍼링크 주소의 짝 없는 `)` 때문에 한컴이 문법이 깨진 PDF 를 만든다. 기준 PDF 는
//! 그 주소만 같은 길이로 고친 사본 `mydocs/pr/assets/issue_11136/weekly_plan-print-input.hwp` 를
//! 인쇄한 것이다. 통합 검증에서 두 파일의 Native 출력은 전쪽 픽셀이 같다.
//! 7쪽 SVG에는 클릭 영역의 href 두 곳에 주소 차이가 남아 있다.
//!
//! 증거: `mydocs/pr/assets/issue_11136/{devel,native,wasm}/weekly_plan_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::{Table, VerticalAlign};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const HU_PER_PX: f64 = 7200.0 / 96.0;
/// 본문 전체를 담은 1×1 표의 문단과, 그 칸 안에서 쪽 경계에 걸린 23행 표의 문단.
const OUTER_PARA: usize = 1;
const NESTED_PARA: usize = 11;

fn load(sample: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn weekly_plan() -> DocumentCore {
    load("samples/issue11136/weekly_plan.hwp")
}

fn outer_table(core: &DocumentCore) -> &Table {
    core.document().sections[0].paragraphs[OUTER_PARA]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(&**table),
            _ => None,
        })
        .expect("바깥 표")
}

fn nested_table(core: &DocumentCore) -> &Table {
    outer_table(core).cells[0].paragraphs[NESTED_PARA]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(&**table),
            _ => None,
        })
        .expect("칸 안 표")
}

fn table_node(node: &RenderNode, para: usize) -> Option<&RenderNode> {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(para) {
            return Some(node);
        }
    }
    node.children
        .iter()
        .find_map(|child| table_node(child, para))
}

/// 한 쪽의 조각에서 잰 칸 안쪽 상자의 위 여유와 아래 여유. 중첩 표는 바깥 여백까지가 내용이다.
fn slacks(core: &DocumentCore, page: u32) -> (f64, f64) {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let table = table_node(&tree.root, OUTER_PARA).expect("바깥 표 조각");
    let cell = table
        .children
        .iter()
        .find(|child| matches!(child.node_type, RenderNodeType::TableCell(_)))
        .expect("바깥 칸");
    let nested = nested_table(core);
    let (mut top, mut bottom) = (f64::MAX, f64::MIN);
    for child in &cell.children {
        let (above, below) = match &child.node_type {
            RenderNodeType::TextLine(_) => (0, 0),
            RenderNodeType::Table(found) if found.para_index == Some(NESTED_PARA) => {
                (nested.outer_margin_top, nested.outer_margin_bottom)
            }
            RenderNodeType::Table(_) => (0, 0),
            _ => continue,
        };
        // 앞 조각이 소유해 칸 위로 잘려 나간 줄은 세지 않는다.
        if child.bbox.y + child.bbox.height <= cell.bbox.y {
            continue;
        }
        top = top.min(child.bbox.y - f64::from(above) / HU_PER_PX);
        bottom = bottom.max(child.bbox.y + child.bbox.height + f64::from(below) / HU_PER_PX);
    }
    let padding = &outer_table(core).cells[0].padding;
    (
        top - (cell.bbox.y + f64::from(padding.top) / HU_PER_PX),
        cell.bbox.y + cell.bbox.height - f64::from(padding.bottom) / HU_PER_PX - bottom,
    )
}

/// 쪽 경계가 칸 안 표의 온전한 행 사이에 있어도, 가운데 정렬 칸의 두 조각은 각자의 내용을
/// 쪽 상자 가운데에 놓는다.
#[test]
fn fragments_cut_between_nested_rows_keep_their_content_centered() {
    let core = weekly_plan();
    assert!(matches!(
        outer_table(&core).cells[0].vertical_align,
        VerticalAlign::Center
    ));
    for page in [0, 1] {
        let (above, below) = slacks(&core, page);
        assert!(
            above > 5.0 && below > 5.0 && (above - below).abs() <= 1.0,
            "{}쪽: 위 여유 {above:.2}, 아래 여유 {below:.2}",
            page + 1
        );
    }
}

/// 두 쪽의 칸 안 표 조각은 행을 빠뜨리거나 되풀이하지 않는다.
#[test]
fn the_split_nested_table_keeps_every_row_once() {
    let core = weekly_plan();
    let rows = |page: u32| {
        let tree = core.build_page_render_tree(page).expect("렌더 트리");
        let node = table_node(&tree.root, NESTED_PARA).expect("칸 안 표 조각");
        let mut rows: Vec<usize> = node
            .children
            .iter()
            .filter_map(|child| match &child.node_type {
                RenderNodeType::TableCell(cell) => Some(usize::from(cell.row)),
                _ => None,
            })
            .collect();
        rows.sort_unstable();
        rows.dedup();
        rows
    };
    let mut all = rows(0);
    all.extend(rows(1));
    let expected: Vec<usize> = (0..usize::from(nested_table(&core).row_count)).collect();
    assert_eq!(all, expected);
}

/// 반례: 위 정렬 칸은 같은 자리에서 나뉘어도 내용을 상자 위에 붙인다.
#[test]
fn a_top_aligned_cell_stays_at_the_top() {
    let mut document = weekly_plan().document().clone();
    for control in &mut document.sections[0].paragraphs[OUTER_PARA].controls {
        if let Control::Table(table) = control {
            table.cells[0].vertical_align = VerticalAlign::Top;
        }
    }
    let mut core = DocumentCore::new_empty();
    core.set_document(document);
    for page in [0, 1] {
        let (above, _) = slacks(&core, page);
        assert!(above.abs() <= 1.0, "{}쪽: 위 여유 {above:.2}", page + 1);
    }
}
