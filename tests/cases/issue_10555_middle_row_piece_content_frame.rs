//! 관계형: 선언 높이보다 내용이 긴 행이 여러 쪽에 걸쳐 나뉠 때, 끝 컷 뒤에 내용이 남은 가운데 조각의 표 상자는 그 조각 글줄의 아래끝 + 칸 아래 안 여백에서 닫히고, 첫 글줄은 표 위 선 + 칸 위 안 여백에서 시작한다.
//! 주석 갱신: (측정 후 채움)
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
