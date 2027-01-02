//! 관계형(저장 줄·선언 크기와 표·그림·글자의 자리, 글자 폭의 비율)과 고정형(전체 쪽수).
//! 주석 갱신: 2027-01-02 17:50 KST
//!
//! 측정일 2027-01-02, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 Print 다.
//! 수정 전은 49c9c5a5f3 Native 다. 값은 수정 전 / Native / fresh WASM.
//!
//! - `samples/issue11342/gender_equal_workplace_diagnosis.hwp`
//!   ↔ `pdf/issue11342/gender_equal_workplace_diagnosis-2020.pdf`(49쪽):
//!   9쪽 42.88/100.00/99.99, 30쪽 48.24/100.00/100.00, 33쪽 63.66/100.00/99.99, 41쪽 78.21/100.00/100.00,
//!   44쪽 28.83/100.00/100.00, 48쪽 97.64/100.00/100.00.
//!   전쪽 최저 28.83/99.57/99.57.
//!
//! 증거: `mydocs/pr/assets/issue_11342/{base,native,wasm}/gender_equal_workplace_diagnosis_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use serde_json::Value;

const REPORT: &str = "samples/issue11342/gender_equal_workplace_diagnosis.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 49, "한컴 2020 Print 49쪽");
    core
}

fn page(core: &DocumentCore, number: u32) -> RenderNode {
    core.build_page_render_tree(number - 1)
        .unwrap_or_else(|e| panic!("{number}쪽: {e}"))
        .root
}

fn all<'a>(node: &'a RenderNode, matches: &dyn Fn(&RenderNode) -> bool) -> Vec<&'a RenderNode> {
    if matches(node) {
        return vec![node];
    }
    node.children
        .iter()
        .flat_map(|child| all(child, matches))
        .collect()
}

fn table(root: &RenderNode, para: usize) -> &RenderNode {
    let found = all(
        root,
        &|node| matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para)),
    );
    assert_eq!(found.len(), 1, "문단 {para} 표");
    found[0]
}

fn cells(table: &RenderNode) -> Vec<&RenderNode> {
    all(table, &|node| {
        matches!(node.node_type, RenderNodeType::TableCell(_))
    })
}

fn images(node: &RenderNode) -> Vec<BoundingBox> {
    all(node, &|node| {
        matches!(node.node_type, RenderNodeType::Image(_))
    })
    .iter()
    .map(|node| node.bbox)
    .collect()
}

/// 표 조각의 그림 수. 모든 그림은 자기 칸 안에서 위아래 순서대로 놓여야 한다.
fn contained_images(root: &RenderNode, para: usize) -> usize {
    let mut count = 0;
    for cell in cells(table(root, para)) {
        let mut previous = cell.bbox.y;
        for image in images(cell) {
            assert!(
                image.y >= previous - 0.5,
                "문단 {para}: 그림 {image:?}이 {previous}보다 위에 있다"
            );
            previous = image.y + image.height;
            assert!(
                previous <= cell.bbox.y + cell.bbox.height + 0.5,
                "문단 {para}: 그림 {image:?}이 칸 {:?} 아래로 나간다",
                cell.bbox
            );
            count += 1;
        }
    }
    count
}

/// 앞 쪽에 첫 줄을 둔 문단의 둘째 줄 그림도 이어받은 칸 안에 놓인다.
#[test]
fn picture_on_a_carried_over_line_stays_in_its_cell() {
    let core = open();
    for (number, para) in [(9, 51), (30, 157)] {
        assert_eq!(
            contained_images(&page(&core, number), para),
            1,
            "{number}쪽"
        );
    }
}

/// 저장 줄이 그림을 닫으면 그 그림까지 첫 조각에 담고, 나머지는 다음 쪽에서 이어진다.
#[test]
fn first_fragment_keeps_the_picture_its_stored_line_closes() {
    let core = open();
    for (number, para, expected) in [(41, 236, 1), (42, 236, 2), (43, 243, 3), (44, 245, 1)] {
        assert_eq!(
            contained_images(&page(&core, number), para),
            expected,
            "{number}쪽 문단 {para}"
        );
    }
}

/// 마지막 문단의 그림이 닫는 칸은 앵커 줄을 그림 아래에 다시 더하지 않는다.
#[test]
fn closing_picture_keeps_the_stored_table_height() {
    let core = open();
    let root = page(&core, 33);
    let stored = core.document().sections[0].paragraphs[184]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(f64::from(table.common.height) / 75.0),
            _ => None,
        })
        .expect("저장 표");
    let drawn = table(&root, 184).bbox.height;
    assert!(
        (drawn - stored).abs() < 0.5,
        "그린 높이 {drawn}, 저장 {stored}"
    );
    assert_eq!(contained_images(&root, 184), 4);
}

fn text_runs(core: &DocumentCore, number: u32) -> Vec<Value> {
    let layout: Value = serde_json::from_str(
        &core
            .get_page_text_layout_native(number - 1)
            .expect("글자 배치"),
    )
    .expect("json");
    layout["runs"].as_array().expect("runs").clone()
}

/// KoPub 글꼴에 없는 `・`는 한컴바탕의 1em으로 나아간다.
#[test]
fn kopub_katakana_middle_dot_advances_one_em() {
    let core = open();
    let mut checked = 0;
    for run in text_runs(&core, 11) {
        if run["text"] != "・" {
            continue;
        }
        let family = run["fontFamily"].as_str().expect("fontFamily");
        assert!(family.starts_with("KoPub"), "{family}");
        let number = |key: &str| run[key].as_f64().unwrap_or_else(|| panic!("{key}"));
        let advance = number("w") - number("letterSpacing");
        assert!(
            (advance - number("fontSize")).abs() < 0.11,
            "{family} {}px `・`의 전진폭 {advance}",
            number("fontSize")
        );
        checked += 1;
    }
    assert_eq!(checked, 3, "11쪽의 ・");
}

fn line_texts(root: &RenderNode, para: usize) -> Vec<String> {
    all(
        root,
        &|node| matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(para)),
    )
    .iter()
    .map(|line| {
        all(line, &|node| {
            matches!(node.node_type, RenderNodeType::TextRun(_))
        })
        .iter()
        .filter_map(|run| match &run.node_type {
            RenderNodeType::TextRun(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect()
    })
    .collect()
}

/// `・`는 줄 머리에 오지 않고 앞 글자와 함께 내려간다.
#[test]
fn katakana_middle_dot_does_not_open_a_line() {
    let core = open();
    let lines = line_texts(&page(&core, 8), 48);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[1].ends_with("연고주의(학"), "{lines:?}");
    assert!(lines[2].starts_with("연・혈연・지연)"), "{lines:?}");
}

/// KoPub 글꼴에 없는 글머리 `❍`도 1em이므로, 첫 줄은 저장본처럼 「남녀 간」에서 끝난다.
#[test]
fn kopub_outline_mark_keeps_the_stored_line_end() {
    let core = open();
    let lines = line_texts(&page(&core, 48), 300);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].trim_end().ends_with("남녀 간"), "{lines:?}");
    assert!(lines[1].starts_with("상호작용 등"), "{lines:?}");
}
