//! [#11057] 고정형·관계형 회귀. 저장 줄이 없는 HWP 칸 문단의 중첩 표 배치.
//! 주석 갱신 2026-12-30 04:29 KST. 직전 파일 변경 2026-12-30 03:51:25 KST
//! `946b2ab425285b00881eda299cedc68eb49997ac`.
//! 입력은 `samples/issue11057/*.hwp`, 독립 기준은 `pdf/issue11057/*-2020.pdf`이다.
//! 한글 2020 인쇄 결과 세 문서는 각각 한 쪽이다. 수정 전 `95ea033f49`는
//! 10050929에서 표 위 바깥 여백 283HU를 빼고 22068865의 공백 두 칸·네 칸 뒤
//! 표를 같은 x에 놓았다. 20359421에서는 직인과 발신명의 표가 함께 있는 행이
//! 약 16px 높았다. 원본 속성, 줄 원점과 표의 거리, 공백 폭, 다음 행 위치를 검사한다.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! 10050929 1쪽 99.98 / 99.98 (최저 99.98 / 99.98).
//! 20359421 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 22068865 1쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/11057/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/11057.md.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::TextWrap;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

fn open(name: &str) -> DocumentCore {
    let bytes = std::fs::read(format!("samples/issue11057/{name}.hwp")).unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(doc.page_count(), 1, "{name}");
    doc
}

fn outer_table(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(&node.node_type, RenderNodeType::Table(_)) {
        return Some(node);
    }
    node.children.iter().find_map(outer_table)
}

fn cell(table: &RenderNode, row: u16, col: u16) -> &RenderNode {
    table.children.iter().find(|node| {
        matches!(&node.node_type, RenderNodeType::TableCell(c) if c.row == row && c.col == col)
    }).expect("바깥 표의 칸")
}

fn nested(cell: &RenderNode, para: usize, control: usize) -> BoundingBox {
    cell.children
        .iter()
        .find(|node| {
            node.visible
                && !node.editor_only
                && matches!(&node.node_type, RenderNodeType::Table(t)
            if t.para_index == Some(para) && t.control_index == Some(control))
        })
        .expect("중첩 표")
        .bbox
}

fn verify_origin(doc: &DocumentCore, col: u16, paragraphs: &[(usize, usize)]) {
    let table = doc.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .find_map(|c| match c {
            Control::Table(t) => Some(t),
            _ => None,
        })
        .unwrap();
    let model = table
        .cells
        .iter()
        .find(|c| c.row == 0 && c.col == col)
        .unwrap();
    let tree = doc.build_page_render_tree(0).unwrap();
    let container = cell(outer_table(&tree.root).unwrap(), 0, col);
    for &(index, spaces) in paragraphs {
        let para = &model.paragraphs[index];
        assert!(para.line_segs.is_empty());
        assert_eq!(para.text, " ".repeat(spaces));
        let [Control::Table(t)] = para.controls.as_slice() else {
            panic!("문단 {index}에는 글자처럼 취급한 표 하나가 있다");
        };
        assert!(t.common.treat_as_char && t.outer_margin_top > 0);
        let line = container.children.iter().find(|n| {
            matches!(&n.node_type, RenderNodeType::TextLine(l) if l.para_index == Some(index))
        }).unwrap();
        let bbox = nested(container, index, 0);
        let y = line.bbox.y + f64::from(t.outer_margin_top) / 75.0;
        assert!(
            (bbox.y - y).abs() <= 0.5,
            "문단 {index} 표 위끝 {} 기대 {y}",
            bbox.y
        );
        if spaces > 0 {
            let right = line
                .children
                .iter()
                .filter(|run| matches!(&run.node_type, RenderNodeType::TextRun(_)))
                .map(|run| run.bbox.x + run.bbox.width)
                .fold(line.bbox.x, f64::max);
            assert!(right > line.bbox.x);
            let x = right + f64::from(t.outer_margin_left) / 75.0;
            assert!(
                (bbox.x - x).abs() <= 0.5,
                "문단 {index} 표 왼끝 {} 기대 {x}",
                bbox.x
            );
        }
    }
}

#[test]
fn original_cell_line_opens_the_outer_top_margin_once() {
    verify_origin(&open("10050929"), 0, &[(5, 0), (9, 0), (14, 0)]);
}

#[test]
fn leading_spaces_contribute_to_the_pen_of_the_table() {
    let doc = open("22068865");
    verify_origin(&doc, 0, &[(3, 0)]);
    verify_origin(&doc, 1, &[(2, 2), (3, 4)]);
}

#[test]
fn seal_overlay_preserves_inline_table_height_and_the_following_row() {
    let doc = open("20359421");
    let Control::Table(t) = &doc.document().sections[0].paragraphs[0].controls[2] else {
        panic!()
    };
    let para = &t
        .cells
        .iter()
        .find(|c| c.row == 7 && c.col == 0)
        .unwrap()
        .paragraphs[4];
    let [Control::Table(seal), Control::Table(sender)] = para.controls.as_slice() else {
        panic!()
    };
    assert!(para.line_segs.is_empty());
    assert!(!seal.common.treat_as_char && seal.common.text_wrap == TextWrap::InFrontOfText);
    assert!(sender.common.treat_as_char);

    let tree = doc.build_page_render_tree(0).unwrap();
    let outer = outer_table(&tree.root).unwrap();
    let owner = cell(outer, 7, 0);
    let stamp = nested(owner, 4, 0);
    let sender = nested(owner, 4, 1);
    assert!(stamp.x > sender.x && stamp.x < sender.x + sender.width);
    assert!(stamp.y >= sender.y && stamp.y < sender.y + sender.height);
    let next = cell(outer, 8, 0);
    // 한글 2020 인쇄본에서 7행 높이는 약 252.4px이다.
    assert!((next.bbox.y - owner.bbox.y - 252.4).abs() <= 1.0);
    assert!((next.bbox.y - (owner.bbox.y + owner.bbox.height)).abs() <= 0.5);
}

#[test]
fn seal_in_the_senders_terminal_spacing_is_not_a_text_collision() {
    use rhwp::diagnostics::layout_anomaly::{scan_page, AnomalyOptions};

    fn move_seal(node: &mut RenderNode) -> bool {
        if matches!(&node.node_type, RenderNodeType::TextRun(run)
            if run.display_or_text().trim() == "직인")
        {
            node.bbox.x -= 10.0;
            return true;
        }
        node.children.iter_mut().any(move_seal)
    }

    let doc = open("20359421");
    let mut root = doc.build_page_render_tree(0).unwrap().root;
    let options = AnomalyOptions::default();
    let page = scan_page(0, &root, 1, &options);
    assert!(page.text_overlap.is_empty(), "{:?}", page.text_overlap);
    // 한컴 인쇄본에서도 용지 규격이 본문 아래에 있다. 표 전체는 용지 안에 남는다.
    assert!(page.off_canvas.is_empty());
    let table = outer_table(&root).unwrap();
    assert!((table.bbox.height - 68700.0 / 75.0).abs() <= 1.0);

    // ‘의’와 ‘직인’ 사이의 약 5px보다 더 옮기면 본래 자간을 빼도 글자가 겹친다.
    assert!(move_seal(&mut root));
    assert_eq!(scan_page(0, &root, 1, &options).text_overlap.len(), 1);
}
