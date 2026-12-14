//! 관계형 — 나뉜 표의 이어진 조각으로 넘어온 칸 자리차지 그림은 세로 오프셋 없이 조각 위에서 시작하고, 뒤 문단은 저장 사다리를 따른다.
//! 주석 갱신: 2026-12-13 15:20 KST
//!
//! 원본: 공공 연구보고서(HWP, 한컴 2018 저장, 72쪽) 38~39쪽을 `rhwp extract-pages` 로 발췌하고,
//! 끝 표의 범례 행(다음 쪽으로 나뉘던 행)을 `rhwp edit delete-row` 로 지운 뒤 한컴 2020
//! (11.0.0.9172)으로 다시 저장한 입력. 문단 5 의 3×1 RowBreak 표는 2행 칸에 문단 기준 자리차지
//! 그림 하나(세로 오프셋 306HU, 높이 21082HU)를 가지며, 그 행이 2쪽으로 넘어간다. 한컴은
//! 2쪽 조각에서 그림을 위 괘선 바로 아래에 두고 조각 높이를 그림 높이에 맞춘다. 수정 전
//! rhwp 는 세로 오프셋을 다시 더해 조각을 4.08px 키웠고, 뒤 문단·표가 그만큼 아래로 밀렸다.
//!
//! 측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only --dpi 96`, 엔진 2020 Print PDF
//! `pdf/issue10185/split_picture_continuation-hancom2020.pdf`(2쪽) 대비 `silhouette_raw_match_percent`.
//! - 1쪽: Native 100.00 / fresh WASM 100.00
//! - 2쪽(이어진 조각): Native 99.99 / fresh WASM 99.99
//! - 전체 2쪽 = 한컴 2쪽, 전쪽 최저 Native 99.99 · fresh WASM 99.99
//! - 원본 72쪽 보고서 39쪽: Native 96.18 → 97.50, fresh WASM 97.50(당시 남은 차이였던 다음 표
//!   범례 그림의 쪽 배치는 `issue_10185_haccp_report_split_frames.rs` 가 원본으로 검사한다)
//! - 증거: `mydocs/pr/assets/issue_10185/{native,wasm}/split_picture_continuation_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10185/split_picture_continuation.hwp";
const TABLE_PARA: usize = 5;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn px(hu: i64) -> f64 {
    hu as f64 * 96.0 / 7200.0
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

#[test]
fn continued_picture_fragment_drops_the_anchor_offset() {
    let core = load();
    assert_eq!(core.page_count(), 2, "한컴 2020 Print 쪽수");

    let doc = core.document();
    let paragraphs = &doc.sections[0].paragraphs;
    let Some(Control::Table(table)) = paragraphs[TABLE_PARA].controls.first() else {
        panic!("문단 {TABLE_PARA} 표");
    };
    let cell = table
        .cells
        .iter()
        .find(|cell| cell.row == 2)
        .expect("2행 칸");
    let Some(Control::Picture(picture)) = cell.paragraphs[0].controls.first() else {
        panic!("2행 칸 그림");
    };
    let padding = cell.effective_padding(&table.padding);
    assert!(
        (picture.common.vertical_offset as i32) > 0,
        "그림은 양수 세로 오프셋을 가진다"
    );

    let tree = core.build_page_render_tree(1).expect("2쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let cell_node = nodes
        .iter()
        .find(|node| {
            matches!(node.node_type, RenderNodeType::TableCell(_))
                && node
                    .children
                    .iter()
                    .any(|child| matches!(&child.node_type, RenderNodeType::Image(image) if image.para_index == Some(TABLE_PARA)))
        })
        .expect("2쪽 이어진 조각의 그림 칸");
    let image = cell_node
        .children
        .iter()
        .find(|child| matches!(child.node_type, RenderNodeType::Image(_)))
        .expect("그림");

    let top_gap = image.bbox.y - cell_node.bbox.y;
    assert!(
        top_gap >= -0.5 && top_gap <= px(i64::from(padding.top)) + 0.5,
        "넘어온 그림은 세로 오프셋 없이 조각 위 안여백에서 시작: 간격 {top_gap:.2}px"
    );
    let expected_height = px(i64::from(picture.common.height as i32))
        + px(i64::from(picture.common.margin.bottom))
        + px(i64::from(padding.top))
        + px(i64::from(padding.bottom));
    assert!(
        (cell_node.bbox.height - expected_height).abs() <= 0.5,
        "조각 높이 = 그림 + 안여백: 실제 {:.2}px, 기대 {expected_height:.2}px",
        cell_node.bbox.height
    );
    assert!(
        image.bbox.y + image.bbox.height <= cell_node.bbox.y + cell_node.bbox.height + 0.5,
        "그림은 조각 안에 있다"
    );
}

#[test]
fn successors_after_continued_picture_follow_stored_ladder() {
    let core = load();
    let doc = core.document();
    let paragraphs = &doc.sections[0].paragraphs;
    let Some(Control::Table(table)) = paragraphs[TABLE_PARA].controls.first() else {
        panic!("문단 {TABLE_PARA} 표");
    };
    let tree = core.build_page_render_tree(1).expect("2쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let fragment = nodes
        .iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(TABLE_PARA)))
        .expect("이어진 조각");
    let fragment_bottom = fragment.bbox.y + fragment.bbox.height;
    let line_top = |para: usize| {
        nodes
            .iter()
            .find(|node| matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(para) && line.line_index.unwrap_or(0) == 0)
                && node.bbox.x < fragment.bbox.x)
            .map(|node| node.bbox.y)
            .unwrap_or_else(|| panic!("문단 {para} 첫 줄"))
    };

    // 이어진 조각은 단 위 + 바깥 위 여백에서 시작하고, 다음 문단은 그 쪽의 저장 vpos 에 놓인다.
    let column_top = fragment.bbox.y - px(i64::from(table.outer_margin_top));
    let mut previous = fragment_bottom;
    for para in 6..=9 {
        let stored = px(i64::from(paragraphs[para].line_segs[0].vertical_pos));
        let top = line_top(para);
        assert!(
            (top - column_top - stored).abs() <= 0.5,
            "문단 {para} 첫 줄은 저장 vpos 에 놓인다: 실제 {:.2}px, 저장 {stored:.2}px",
            top - column_top
        );
        assert!(top + 0.5 >= previous, "문단 {para} 는 앞 내용 아래에 온다");
        previous = top;
    }
}
