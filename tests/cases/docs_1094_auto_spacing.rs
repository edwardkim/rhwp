//! 관계형 검사. 관세율표의 공유 가로선, 자동 간격, 가운데 정렬과 줄 경계를 확인한다.
//! 주석 갱신 2026-12-20 14:00 KST. 직전 파일 변경은 2026-12-20 12:44:01 KST, 6e32e46bbc5fa1743a0d091e802b43b6dc8da3c0.
//! 2026-12-20, 34105.hwp와 한컴 2020 Print PDF, 96 DPI, 색상 경계 보정 전 2px 실루엣.
//! 4·155·280·529·665·728쪽은 Native와 fresh WASM 모두 100.00%.
//! 918쪽 최저는 357쪽 Native 99.10%, fresh WASM 99.11%. 근거는 pdf/docs1094/34105-wrap.md 참조.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

struct Run {
    text: String,
    left: f64,
    right: f64,
}

const ENGLISH: u32 = 1 << 4;
const NUMBER: u32 = 1 << 5;

fn render(doc: &rhwp::model::document::Document, disable: u32) -> Vec<Run> {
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
}

fn texts(runs: &[Run]) -> String {
    runs.iter().map(|r| r.text.as_str()).collect()
}

fn at<'a>(runs: &'a [Run], prefix: &str) -> &'a Run {
    runs.iter().find(|r| r.text.starts_with(prefix)).unwrap()
}

fn text_runs(node: &RenderNode, runs: &mut Vec<Run>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        runs.push(Run {
            text: run.text.clone(),
            left: node.bbox.x,
            right: node.bbox.x + node.bbox.width,
        });
    }
    for child in &node.children {
        text_runs(child, runs);
    }
}

fn tariff_rows(rows: &[u16]) -> rhwp::model::document::Document {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/docs1094/34105.hwp");
    let mut doc = rhwp::parser::parse_hwp(&std::fs::read(path).unwrap()).unwrap();
    // 918쪽을 매번 배치하지 않고 검사할 행만 원래 열 너비로 배치한다.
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

    doc
}

#[test]
fn hangul_number_and_english_gaps_follow_independent_paragraph_flags() {
    let doc = tariff_rows(&[2024, 2028, 3804]);
    let source = render(&doc, 0);
    let no_number = render(&doc, NUMBER);
    let no_english = render(&doc, ENGLISH);
    let off = render(&doc, NUMBER | ENGLISH);
    let original = texts(&source);
    for phrase in ["제21류", "제0712호", "비타민 A와"] {
        assert_eq!(original.matches(phrase).count(), 1, "{phrase}");
    }
    for other in [&no_number, &no_english, &off] {
        assert_eq!(texts(other), original);
    }
    let positions = |runs: &[Run]| {
        let x = |prefix: &str| at(runs, prefix).left;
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

#[test]
fn stronger_bottom_border_covers_the_entire_heading_despite_different_column_edges() {
    // 4쪽의 빈 네 칸 병합 셀 아래에 번호(두 칸), 품명, 세율이 이어진다.
    // 번호의 얇은 위선은 위 행의 굵은 아래선이 차지한 구간을 바꾸지 않는다.
    let doc = tariff_rows(&[34, 35, 36, 37]);
    let mut core = DocumentCore::new_empty();
    core.set_document(doc);
    let tree = core.build_page_render_tree(0).unwrap();
    let mut stack = vec![&tree.root];
    let mut heading = None;
    let mut lines = Vec::new();
    while let Some(node) = stack.pop() {
        match &node.node_type {
            RenderNodeType::TableCell(cell) if cell.row == 1 && cell.col == 2 => {
                assert!(heading.replace(node).is_none());
            }
            RenderNodeType::Line(line) if (line.y1 - line.y2).abs() < 1e-6 => lines.push(line),
            _ => {}
        }
        stack.extend(&node.children);
    }
    let heading = heading.unwrap();
    let mut runs = Vec::new();
    text_runs(heading, &mut runs);
    assert_eq!(texts(&runs), "품 명");
    let bounds = &heading.bbox;
    lines.retain(|line| (line.y1 - bounds.y).abs() < line.style.width);
    lines.sort_by(|a, b| a.x1.min(a.x2).total_cmp(&b.x1.min(b.x2)));
    let mut end = bounds.x;
    for line in lines {
        let left = line.x1.min(line.x2);
        let right = line.x1.max(line.x2);
        if left <= end + line.style.width {
            end = end.max(right);
        }
    }
    assert!(
        end >= bounds.x + bounds.width - 1e-6,
        "품명 셀 상단 획이 {end}에서 끊겼다"
    );
}

#[test]
fn justified_soft_wrap_leaves_the_automatic_gap_on_the_previous_line() {
    let doc = tariff_rows(&[7095, 8909, 9690]);
    let source = render(&doc, 0);
    let off = render(&doc, ENGLISH | NUMBER);
    let original = texts(&source);
    assert_eq!(texts(&off), original);
    for phrase in ["aubusson", "100제곱센티미터", "제9620호"] {
        assert_eq!(original.matches(phrase).count(), 1, "{phrase}");
    }
    let x = |runs: &[Run], prefix: &str| at(runs, prefix).left;
    // 665쪽의 ‘100’과 728쪽의 ‘제’가 끝나는 줄은 자동 간격만큼 먼저 끝난다.
    for prefix in ["100", "호로 분류한다"] {
        let gap = at(&off, prefix).right - at(&source, prefix).right;
        assert!(gap > 1e-6, "{prefix} {gap}");
    }
    // 다음 줄 첫 글자와 529쪽의 영문 단어 내부 경계에는 간격을 더하지 않는다.
    for prefix in ["제곱센티미터", "9620", "aubuss", "on)"] {
        assert_eq!(x(&source, prefix), x(&off, prefix), "{prefix}");
    }
}
