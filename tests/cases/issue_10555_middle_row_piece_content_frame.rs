//! 관계형·고정형: 가운데 조각 상자는 그 조각 글줄 아래끝 + 칸 아래 안 여백에서 닫히고(14·15쪽), 나뉜 표 꼬리 뒤 선방출 앵커 아래로 넘어온 표는 세로 오프셋 없이 본문 위끝 + 바깥 위 여백에 놓이며(23쪽), 중첩 행 6 두 조각의 합은 선언 높이와 같고 28쪽 표 아래 선은 마지막 빈 줄 상자만큼 내려간다(관계형). 전체 쪽수 30쪽은 고정형이다.
//! 주석 갱신: 2026-12-21T00:50:00+09:00 (새 파일, 직전 파일 커밋 없음).
//! 측정: 2026-12-21, 96dpi, scripts/visual_sweep.py --silhouette-only 의 silhouette_raw_match_percent(2px 실루엣), 기준 PDF 는 한/글 2020 Print(pdf/issue10555/artist_rights_act_comparison-2020.pdf, 전 30쪽).
//! 대상 쪽 Native / fresh WASM: 14쪽 100.00 / 100.00, 15쪽 100.00 / 100.00, 23쪽 100.00 / 100.00, 27쪽 100.00 / 100.00, 28쪽 99.89 / 99.90.
//! 전 30쪽 최저: Native 99.89%, fresh WASM 99.89%(수정 전 devel a9d1557860 Native 최저 27.87%, 23쪽).
//! 측정 source: 66a34ffd00. 증거: mydocs/pr/assets/issue_10555/{native,wasm,base-native}/artist_rights_act_comparison_silhouette.tsv, png/review_*.png·overlay_*.png.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10555/artist_rights_act_comparison.hwp";
/// 독립 한컴 Print PDF 전체 쪽수.
const PDF_PAGES: u32 = 30;
/// 22행×3열 RowBreak 표를 가진 문단.
const TABLE_PARA: usize = 1;
/// 행 14 가운데 칸만 이어지는 가운데 조각들(0 기반 쪽 13·14 = 14·15쪽).
const MIDDLE_PAGES: [u32; 2] = [13, 14];
/// 나뉘는 행과 내용이 긴 가운데 칸 열.
const SPLIT_ROW: u16 = 14;
const TEXT_COL: u16 = 1;
/// 96dpi 에서 1HU 의 px.
const PX_PER_HU: f64 = 96.0 / 7200.0;

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10555 정식 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn find_table(node: &RenderNode) -> Option<&RenderNode> {
    if let RenderNodeType::Table(t) = &node.node_type {
        if t.cell_context.is_none() && t.para_index == Some(TABLE_PARA) {
            return Some(node);
        }
    }
    node.children.iter().find_map(find_table)
}

fn collect_lines(node: &RenderNode, out: &mut Vec<BoundingBox>) {
    if matches!(&node.node_type, RenderNodeType::TextLine(_)) {
        out.push(node.bbox);
        return;
    }
    for child in &node.children {
        collect_lines(child, out);
    }
}

/// 표 조각 상자, 나뉘는 행의 가운데 칸 글줄들, 쪽 본문.
fn fragment(core: &DocumentCore, page: u32) -> (BoundingBox, Vec<BoundingBox>, BoundingBox) {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let table = find_table(&tree.root)
        .unwrap_or_else(|| panic!("{}쪽에 pi={TABLE_PARA} 표 조각이 있어야 한다", page + 1));
    let mut lines = Vec::new();
    for cell in &table.children {
        if let RenderNodeType::TableCell(tc) = &cell.node_type {
            if tc.row == SPLIT_ROW && tc.col == TEXT_COL {
                collect_lines(cell, &mut lines);
            }
        }
    }
    lines.sort_by(|a, b| a.y.total_cmp(&b.y));
    fn body(node: &RenderNode) -> Option<BoundingBox> {
        if matches!(node.node_type, RenderNodeType::Body { .. }) {
            return Some(node.bbox);
        }
        node.children.iter().find_map(body)
    }
    (table.bbox, lines, body(&tree.root).expect("Body 노드"))
}

/// 가운데 조각은 그 조각 내용에서 닫힌다. 수정 전에는 14쪽 조각이 본문 끝까지 늘어나
/// 가운데 정렬 칸의 첫 글줄이 표 위 선 + 안 여백보다 10.7px 아래에 놓인다.
#[test]
fn middle_piece_of_content_tall_row_closes_at_its_own_lines() {
    let core = load();
    assert_eq!(
        core.page_count(),
        PDF_PAGES,
        "독립 한컴 Print PDF 는 전 30쪽"
    );
    let Some(Control::Table(table)) = core.document().sections[0].paragraphs[TABLE_PARA]
        .controls
        .first()
    else {
        panic!("pi=1 첫 컨트롤은 표");
    };
    let cell = table
        .cells
        .iter()
        .find(|c| c.row == SPLIT_ROW && c.col == TEXT_COL)
        .expect("행 14 가운데 칸");
    let padding = cell.effective_padding(&table.padding);
    let pad_top = f64::from(padding.top) * PX_PER_HU;
    let pad_bottom = f64::from(padding.bottom) * PX_PER_HU;
    let mut previous_last: Option<f64> = None;
    for page in MIDDLE_PAGES {
        let (frame, lines, body) = fragment(&core, page);
        let (Some(first), Some(last)) = (lines.first(), lines.last()) else {
            panic!("{}쪽 조각에 행 14 가운데 칸 글줄이 있어야 한다", page + 1);
        };
        assert!(
            lines.len() >= 20,
            "{}쪽 가운데 조각은 칸 글줄 여러 줄을 잇는다({}줄)",
            page + 1,
            lines.len()
        );
        assert!(
            (first.y - (frame.y + pad_top)).abs() <= 1.0,
            "{}쪽 첫 글줄 위끝 {:.1} = 표 위 선 {:.1} + 안 여백 {pad_top:.1}",
            page + 1,
            first.y,
            frame.y
        );
        let bottom = last.y + last.height + pad_bottom;
        assert!(
            (frame.y + frame.height - bottom).abs() <= 1.5,
            "{}쪽 표 아래 선 {:.1} = 끝 글줄 아래끝 {:.1} + 안 여백 {pad_bottom:.1}",
            page + 1,
            frame.y + frame.height,
            last.y + last.height
        );
        // 상자는 본문 안에서 닫히고, 그 아래 남는 띠는 다음 글줄이 못 들어간 몫이다.
        assert!(frame.y + frame.height <= body.y + body.height + 0.5);
        assert!(
            frame.y + frame.height + 5.0 < body.y + body.height,
            "{}쪽 조각은 본문 끝까지 늘지 않는다",
            page + 1
        );
        // 쪽마다 위 선 바로 아래에서 다시 시작한다(앞 쪽 끝 글줄과 같은 쪽 상대 위치가 아님).
        if let Some(prev) = previous_last {
            assert!(first.y < prev, "다음 쪽 조각은 쪽 위에서 다시 시작한다");
        }
        previous_last = Some(last.y);
    }
}

fn body_of(node: &RenderNode) -> Option<BoundingBox> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox);
    }
    node.children.iter().find_map(body_of)
}

fn top_table(node: &RenderNode, para: usize) -> Option<&RenderNode> {
    if let RenderNodeType::Table(t) = &node.node_type {
        if t.cell_context.is_none() && t.para_index == Some(para) {
            return Some(node);
        }
    }
    node.children
        .iter()
        .find_map(|child| top_table(child, para))
}

fn nested_tables<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    for child in &node.children {
        if let RenderNodeType::Table(t) = &child.node_type {
            if t.cell_context.is_some() {
                out.push(child);
            }
        }
        nested_tables(child, out);
    }
}

fn model_table(core: &DocumentCore, para: usize) -> &rhwp::model::table::Table {
    match core.document().sections[0].paragraphs[para]
        .controls
        .first()
    {
        Some(Control::Table(table)) => table,
        _ => panic!("pi={para} 첫 컨트롤은 표"),
    }
}

/// 앵커 글줄이 앞 쪽(22쪽) 끝에 남고 표만 23쪽 맨 위로 넘어가면 문단 기준 세로 오프셋은
/// 앞 쪽에서 쓰였다(#9060 과 같은 한/글 규칙). 표는 본문 위끝 + 바깥 위 여백에서 시작한다.
/// 수정 전에는 오프셋을 다시 더해 표 위 선이 146.0px(한컴 135~136px)에 놓였다.
#[test]
fn table_moved_below_pre_emitted_anchor_drops_paragraph_offset() {
    const PARA: usize = 2;
    const PAGE: u32 = 22;
    let core = load();
    let table = model_table(&core, PARA);
    assert!(
        table.common.vertical_offset > 0,
        "pi=2 표는 양수 세로 오프셋을 저장한다"
    );
    let tree = core.build_page_render_tree(PAGE).expect("render tree");
    let body = body_of(&tree.root).expect("Body 노드");
    let frame = top_table(&tree.root, PARA)
        .expect("23쪽에 pi=2 표 첫 조각")
        .bbox;
    let expected = body.y + f64::from(table.outer_margin_top) * PX_PER_HU;
    assert!(
        (frame.y - expected).abs() <= 1.0,
        "23쪽 표 위 선 {:.1} = 본문 위끝 {:.1} + 바깥 위 여백",
        frame.y,
        body.y
    );
}

/// 27·28쪽의 1×1 RowBreak 표(pi=7): 칸 안 9×5 중첩 표의 행 6 이 쪽을 넘는다. 부모 칸
/// 원장이 선언 높이로 나눈 두 조각의 합은 행 선언 높이와 같아야 한다(수정 전 47.0 + 39.0).
/// 또 칸의 마지막 빈 문단은 앞 문단의 자리차지 표 바깥 상자가 그 저장 vpos 에서 닫혀
/// 줄 상자를 가지므로, 28쪽 표 아래 선은 마지막 중첩 표(5×2) 아래에서 그 줄 높이만큼 더 내려간다.
#[test]
fn nested_row_pieces_and_closing_empty_line_keep_stored_boxes() {
    const PARA: usize = 7;
    let core = load();
    let outer = model_table(&core, PARA);
    let cell = &outer.cells[0];
    let child = match cell.paragraphs[8].controls.first() {
        Some(Control::Table(table)) => table,
        _ => panic!("칸 문단 8 은 9×5 중첩 표"),
    };
    let declared = child
        .cells
        .iter()
        .filter(|c| c.row == 6)
        .map(|c| f64::from(c.height) * PX_PER_HU)
        .fold(0.0, f64::max);
    let mut pieces = Vec::new();
    for page in [26u32, 27] {
        let tree = core.build_page_render_tree(page).expect("render tree");
        let table = top_table(&tree.root, PARA).expect("pi=7 표 조각");
        let mut nested = Vec::new();
        nested_tables(table, &mut nested);
        let grid = nested
            .iter()
            .find(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.row_count == 9 && t.col_count == 5))
            .unwrap_or_else(|| panic!("{}쪽에 9×5 중첩 표 조각", page + 1));
        let row6 = grid
            .children
            .iter()
            .find(|c| matches!(&c.node_type, RenderNodeType::TableCell(tc) if tc.row == 6 && tc.col == 0))
            .unwrap_or_else(|| panic!("{}쪽에 행 6 조각", page + 1));
        pieces.push(row6.bbox.height);
        if page == 27 {
            let last = nested
                .iter()
                .find(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.row_count == 5 && t.col_count == 2))
                .expect("28쪽에 5×2 중첩 표");
            let closing = cell.paragraphs[11]
                .line_segs
                .first()
                .expect("빈 문단 저장 줄");
            let line = f64::from(closing.line_height) * PX_PER_HU;
            let gap = table.bbox.y + table.bbox.height - (last.bbox.y + last.bbox.height);
            assert!(
                gap + 0.5 >= line,
                "28쪽 표 아래 선은 5×2 표 아래 {gap:.1}px — 빈 줄 상자 {line:.1}px 이상"
            );
        }
    }
    let total: f64 = pieces.iter().sum();
    assert!(
        (total - declared).abs() <= 1.5,
        "행 6 조각 {pieces:?} 합 {total:.1} = 선언 {declared:.1}"
    );
}
