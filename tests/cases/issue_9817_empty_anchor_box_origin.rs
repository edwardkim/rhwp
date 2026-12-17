//! 관계형: 빈 앵커 자리차지 표 뒤의 줄·표는 표 바깥 상자 아래끝에서 저장 속성만큼 떨어진다 (#9817).
//! 고정형: 쪽수(한컴 2020 Print 와 같은 2·2·5·2·21쪽).
//! 주석 갱신 2026-12-18 01:06 KST(새 파일).
//!
//! 측정 2026-12-18, 96 DPI 전쪽 `silhouette_raw_match_percent`(색상 경계 보정 전 2px 실루엣).
//! 한컴·Windows 글꼴을 Native·fresh WASM, 수정 전·후에 똑같이 공급했다. 수정 전 = devel 24b460ac68.
//!
//! | 문서 | 쪽수 | 대상 쪽 | 수정 전 Native | Native | fresh WASM | 전쪽 최저 Native / WASM |
//! | --- | ---: | ---: | ---: | ---: | ---: | --- |
//! | `156488864_bar_exam.hwp` | 2 | 1 | 88.55 | 99.64 | 99.74 | 99.64 / 99.74 |
//! | `79536_reason.hwp` | 2 | 1 | 66.68 | 99.82 | 99.80 | 99.37 / 99.42 |
//! | `81734_reason.hwpx` | 5 | 3 | 74.98 | 99.64 | 99.63 | 99.64 / 99.63 |
//! | `18287769_food_truck_form.hwp` | 2 | 1 | 49.04 | 98.86 | 98.88 | 98.86 / 98.88 |
//! | `unmunsan_ch5.hwp` | 21 | 16 | 93.57 | 100.00 | 100.00 | 98.27 / 98.21 |
//!
//! 원본은 공개 문서이고 바꾸지 않았다. 기준 PDF `pdf/issue9817/`(한컴 2020 11.0.0.9172 Print),
//! 전쪽 TSV·대표 PNG `mydocs/pr/assets/issue_9817/`.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn open(sample: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {sample}: {e:?}"))
}

fn px(hwpunit: i32) -> f64 {
    f64::from(hwpunit) / 75.0
}

fn source_table(core: &DocumentCore, section: usize, para: usize) -> &Table {
    core.document().sections[section].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("표")
}

/// 쪽(1부터) 본문에서 문단 `para` 의 바깥 표 상자(위, 아래)와 첫 줄 위끝.
fn placed(core: &DocumentCore, page: u32, para: usize) -> (Option<(f64, f64)>, Option<f64>) {
    fn walk(node: &RenderNode, para: usize, found: &mut (Option<(f64, f64)>, Option<f64>)) {
        match &node.node_type {
            RenderNodeType::Table(table) => {
                if table.para_index == Some(para) && found.0.is_none() {
                    found.0 = Some((node.bbox.y, node.bbox.y + node.bbox.height));
                }
                return;
            }
            RenderNodeType::TextLine(line)
                if line.para_index == Some(para) && found.1.is_none() =>
            {
                found.1 = Some(node.bbox.y);
            }
            RenderNodeType::Header | RenderNodeType::Footer | RenderNodeType::MasterPage => return,
            _ => {}
        }
        for child in &node.children {
            walk(child, para, found);
        }
    }
    let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
    let mut found = (None, None);
    walk(&tree.root, para, &mut found);
    found
}

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "{what}: {actual:.2}, 기대 {expected:.2}"
    );
}

/// 빈 앵커 자리차지 표 뒤 문단의 **줄**은 표 바깥 상자 아래끝에서 시작한다. 뒤 문단의 앞 간격과
/// 호스트의 뒤 간격은 그 띠에 들어 있으므로 다시 더하지 않는다.
#[test]
fn line_after_an_empty_anchor_table_starts_at_the_outer_box_bottom() {
    for (sample, section, page, table, next) in [
        // 구역 첫 문단의 표. 앞 간격 300HU, 뒤 간격 300HU, 뒤 문단 앞 간격 300HU.
        ("samples/issue9817/79536_reason.hwp", 0, 1, 0, 1),
        // 쪽 첫 줄의 표. 앞 간격 500HU, 뒤 문단 앞 간격 500HU.
        ("samples/issue9817/81734_reason.hwpx", 0, 3, 24, 25),
        // 호스트 줄을 15쪽에 남기고 16쪽으로 넘어온 표. 호스트 뒤 간격 300HU, 뒤 문단 앞 간격 500HU.
        ("samples/issue9817/unmunsan_ch5.hwp", 2, 16, 36, 38),
    ] {
        let core = open(sample);
        let margin = source_table(&core, section, table).outer_margin_bottom;
        let (_, bottom) = placed(&core, page, table).0.expect("표 상자");
        let line = placed(&core, page, next).1.expect("뒤 문단 첫 줄");
        assert_close(
            line,
            bottom + px(i32::from(margin)),
            &format!("{sample} {page}쪽 문단 {next} 줄 위끝"),
        );
    }
}

/// 뒤 문단이 글자처럼 취급하는 표이면 그 표의 줄이 같은 자리에서 시작한다.
#[test]
fn inline_table_after_an_empty_anchor_table_owns_the_line_at_the_box_bottom() {
    let core = open("samples/issue9817/18287769_food_truck_form.hwp");
    let (_, bottom) = placed(&core, 1, 0).0.expect("앞 표");
    let (top, _) = placed(&core, 1, 1).0.expect("인라인 표");
    let above = source_table(&core, 0, 0).outer_margin_bottom;
    let inline = source_table(&core, 0, 1).outer_margin_top;
    assert_close(
        top,
        bottom + px(i32::from(above) + i32::from(inline)),
        "인라인 표 위 괘선",
    );
}

/// 뒤 문단도 빈 앵커 자리차지 표이면 그 표는 줄이 아니라 문단 윗변(줄 − 앞 간격)에서 잰다.
#[test]
fn stacked_empty_anchor_table_is_measured_from_its_paragraph_top() {
    let core = open("samples/issue9817/156488864_bar_exam.hwp");
    let (_, bottom) = placed(&core, 1, 0).0.expect("앞 표");
    let (top, _) = placed(&core, 1, 1).0.expect("뒤 표");
    let above = source_table(&core, 0, 0).outer_margin_bottom;
    let below = source_table(&core, 0, 1);
    // 문단 모양의 앞 간격 2000(HWPUNIT×2) = 1000HU.
    let expected = bottom
        + px(i32::from(above) - 1000
            + below.common.vertical_offset as i32
            + i32::from(below.outer_margin_top));
    assert_close(top, expected, "뒤 표 위 괘선");
}

/// 표 원점이 바뀌어도 한컴 2020 Print 와 쪽수가 같다.
#[test]
fn page_counts_match_hancom_print() {
    for (sample, pages) in [
        ("samples/issue9817/156488864_bar_exam.hwp", 2),
        ("samples/issue9817/79536_reason.hwp", 2),
        ("samples/issue9817/81734_reason.hwpx", 5),
        ("samples/issue9817/18287769_food_truck_form.hwp", 2),
        ("samples/issue9817/unmunsan_ch5.hwp", 21),
    ] {
        assert_eq!(open(sample).page_count(), pages, "{sample}");
    }
}
