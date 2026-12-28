//! 관계형 — 공백만 든 문단에서 글자처럼 취급한 표는 앞 자리차지 표의 바깥 상자 아래에 놓인다(#10964).
//! 주석 갱신: 2026-12-27 21:21 KST
//!
//! 측정일 2026-12-27, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 모두 MCP 한컴 2020 11.0.0.9172 Print 다.
//!
//! - `samples/issue10964/donor_courtesy_card.hwp`(공개 조례 별지 서식, 1쪽)
//!   ↔ `pdf/issue10964/donor_courtesy_card-2020.pdf`(1쪽)
//!   - 수정 전 Native(devel 63b45df711): 37.80.
//!   - 수정 후 Native 100.00, fresh WASM 100.00, 1/1쪽.
//! - `samples/issue10964/donor_courtesy_card_following_text.hwpx`(위 문서를 한컴 2020 으로 HWPX 로
//!   저장하고 문단 3·4 에 글만 넣은 변형, 1쪽)
//!   ↔ `pdf/issue10964/donor_courtesy_card_following_text-2020.pdf`(1쪽)
//!   - 수정 전 Native: 36.73. 수정 후 Native 100.00, fresh WASM 100.00, 1/1쪽.
//! - `samples/issue5807/coanchored_float_tac_order.hwp`(글자가 전혀 없는 host, 3쪽)
//!   ↔ `pdf/issue10964/coanchored_float_tac_order-2020.pdf`(3쪽)
//!   - 수정 전 Native: 3쪽 98.17. 수정 후 Native 100.00(전쪽 최저 99.99), fresh WASM 100.00(전쪽 최저 100.00).
//! - 증거: `mydocs/pr/assets/issue_10964/` 의 Native·fresh WASM TSV 와 PNG.
//!
//! 문단 2 의 저장 줄은 하나다. 줄 위끝은 앞 표의 바깥 상자 끝이고 줄 높이는 뒤 표의 바깥 높이이며,
//! 다음 문단은 줄 높이와 줄간격을 모두 지난 자리에 있다. 한컴 Print 도 이 순서로 놓는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const HOST: usize = 2;
const DPI: f64 = 96.0;

fn open(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(&path).expect("원본 읽기")).expect("문서 열기")
}

/// 본문 문단의 표 상자와 첫 글줄 상자를 모은다. 칸 안으로는 내려가지 않는다.
fn body_boxes(
    node: &RenderNode,
    tables: &mut Vec<(usize, usize, BoundingBox)>,
    lines: &mut Vec<(usize, BoundingBox)>,
) {
    match &node.node_type {
        RenderNodeType::Table(table) => {
            if let (Some(para), Some(control)) = (table.para_index, table.control_index) {
                tables.push((para, control, node.bbox));
            }
            return;
        }
        RenderNodeType::TextLine(line) => {
            if let Some(para) = line.para_index {
                lines.push((para, node.bbox));
            }
        }
        _ => {}
    }
    for child in &node.children {
        body_boxes(child, tables, lines);
    }
}

/// 앞 표와 뒤 표를 각각 한 번만 그리고, 뒤 표와 다음 문단이 바깥 여백·줄간격만큼 떨어지는지 본다.
/// 앞 표의 마지막 조각과 뒤 표가 놓인 쪽을 받는다.
fn assert_front_back_then_next_paragraph(core: &DocumentCore, page: u32, name: &str) {
    let host = &core.document().sections[0].paragraphs[HOST];
    let [Control::Table(front), Control::Table(back)] = host.controls.as_slice() else {
        panic!("{name}: 문단 2 는 표 두 개를 가진다");
    };
    assert!(!front.common.treat_as_char && back.common.treat_as_char);

    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let (mut tables, mut lines) = (Vec::new(), Vec::new());
    body_boxes(&tree.root, &mut tables, &mut lines);
    let table = |control: usize| {
        let found: Vec<_> = tables
            .iter()
            .filter(|(para, index, _)| *para == HOST && *index == control)
            .collect();
        assert_eq!(found.len(), 1, "{name}: 표 {control} 은 한 번만 그린다");
        found[0].2
    };
    let (front_box, back_box) = (table(0), table(1));

    // 뒤 표는 앞 표의 아래 여백과 자기 위 여백을 모두 지난 자리에서 시작한다.
    let gap = hwpunit_to_px(
        i32::from(front.outer_margin_bottom) + i32::from(back.outer_margin_top),
        DPI,
    );
    let actual = back_box.y - (front_box.y + front_box.height);
    assert!(
        (actual - gap).abs() < 1.0,
        "{name}: 앞 표 끝과 뒤 표 시작의 거리 {actual:.1}px 은 두 바깥 여백 {gap:.1}px 이다"
    );

    // 다음 문단은 뒤 표의 아래 여백과 표 줄의 줄간격을 모두 지난다.
    let next = lines
        .iter()
        .find(|(para, _)| *para == HOST + 1)
        .expect("다음 문단 줄")
        .1;
    let advance = hwpunit_to_px(
        i32::from(back.outer_margin_bottom) + host.line_segs[0].line_spacing,
        DPI,
    );
    let actual = next.y - (back_box.y + back_box.height);
    assert!(
        (actual - advance).abs() < 1.0,
        "{name}: 뒤 표 끝과 다음 문단의 거리 {actual:.1}px 은 여백과 줄간격 {advance:.1}px 이다"
    );
}

#[test]
fn inline_table_in_a_whitespace_host_starts_below_the_float() {
    for name in [
        "issue10964/donor_courtesy_card.hwp",
        "issue10964/donor_courtesy_card_following_text.hwpx",
    ] {
        let core = open(name);
        assert_eq!(core.page_count(), 1, "{name}: 한컴 2020 Print 는 1쪽이다");
        let text = &core.document().sections[0].paragraphs[HOST].text;
        assert!(!text.is_empty() && text.chars().all(char::is_whitespace));
        assert_front_back_then_next_paragraph(&core, 0, name);
    }
}

#[test]
fn paragraph_after_an_empty_host_keeps_the_line_spacing() {
    let name = "issue5807/coanchored_float_tac_order.hwp";
    let core = open(name);
    assert_eq!(core.page_count(), 3, "{name}: 한컴 2020 Print 는 3쪽이다");
    assert!(core.document().sections[0].paragraphs[HOST].text.is_empty());
    assert_front_back_then_next_paragraph(&core, 2, name);
}
