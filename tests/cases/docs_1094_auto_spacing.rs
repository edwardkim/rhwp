//! 관계형 검사. 관세율표 문단의 영문·숫자 자동 간격과 가운데 정렬을 확인한다.
//! 주석 갱신 2026-12-20 12:38 KST.
//! 2026-12-20, 34105.hwp와 한컴 2020 Print PDF, 96 DPI, 색상 경계 보정 전 2px 실루엣.
//! Native / fresh WASM 순서로 155쪽 98.98 / 99.04%, 280쪽 99.99 / 100.00%.
//! 전 918쪽 최저는 양쪽 모두 728쪽 97.07%. 근거는 pdf/docs1094/34105.md 참조.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn text_runs(node: &RenderNode, runs: &mut Vec<(String, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        runs.push((run.text.clone(), node.bbox.x));
    }
    for child in &node.children {
        text_runs(child, runs);
    }
}

#[test]
fn hangul_number_and_english_gaps_follow_independent_paragraph_flags() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/docs1094/34105.hwp");
    let mut doc = rhwp::parser::parse_hwp(&std::fs::read(path).unwrap()).unwrap();
    // 918쪽을 매번 배치하지 않고 제목, 품목 번호, 영문 기호를 가진 행만 원래 열 너비로 배치한다.
    let table = doc.sections[0].paragraphs[0]
        .controls
        .iter_mut()
        .find_map(|control| {
            if let Control::Table(t) = control {
                Some(t)
            } else {
                None
            }
        })
        .unwrap();
    let rows = [2024, 2028, 3804];
    table.row_sizes = rows.iter().map(|&r| table.row_sizes[r as usize]).collect();
    table.cells.retain_mut(|cell| {
        let Some(row) = rows.iter().position(|&r| r == cell.row) else {
            return false;
        };
        cell.row = row as u16;
        true
    });
    table.row_count = rows.len() as u16;
    table.rebuild_grid();

    const ENGLISH: u32 = 1 << 4;
    const NUMBER: u32 = 1 << 5;
    let render = |disable: u32| {
        let mut input = doc.clone();
        for shape in &mut input.doc_info.para_shapes {
            shape.attr2 &= !disable;
        }
        let mut core = DocumentCore::new_empty();
        core.set_document(input);
        let tree = core.build_page_render_tree(0).unwrap();
        let mut runs = Vec::new();
        text_runs(&tree.root, &mut runs);
        runs
    };
    let source = render(0);
    let no_number = render(NUMBER);
    let no_english = render(ENGLISH);
    let off = render(NUMBER | ENGLISH);
    let texts = |runs: &[(String, f64)]| {
        runs.iter()
            .map(|(text, _)| text.as_str())
            .collect::<String>()
    };
    let original = texts(&source);
    for phrase in ["제21류", "제0712호", "비타민 A와"] {
        assert_eq!(original.matches(phrase).count(), 1, "{phrase}");
    }
    for other in [&no_number, &no_english, &off] {
        assert_eq!(texts(other), original);
    }
    let positions = |runs: &[(String, f64)]| {
        let x = |prefix: &str| runs.iter().find(|(t, _)| t.starts_with(prefix)).unwrap().1;
        (
            x("제"),
            x("류"),
            x("0712"),
            x("호의"),
            x("A"),
            x("와 이들의"),
        )
    };
    let (title, end, number, suffix, latin, particle) = positions(&source);
    let (t, e, n, s, a, p) = positions(&off);
    // 가운데 정렬은 양끝이 함께 벌어진다. 왼쪽 정렬의 번호는 앞뒤 두 간격을 소유한다.
    assert!(title < t && end > e);
    assert!(number > n && suffix - s > number - n);
    // A 앞에는 실제 공백이 있으므로 뒤의 조사만 이동한다.
    assert_eq!(latin, a);
    assert!(particle > p);
    assert_eq!(positions(&no_number), (t, e, n, s, latin, particle));
    assert_eq!(positions(&no_english), (title, end, number, suffix, a, p));
}
