//! 관계형·고정형 렌더링 회귀. 저장 줄이 없는 문서에서 표만 가진 문단의 줄·앞 간격·바깥 여백이 인쇄본과 같은 자리를 차지하는지 검사한다.
//! 주석 갱신 2026-12-30 16:08 KST. 글줄 기준선과 글자 원점은 한글 2020 인쇄본에서 읽었고, 속성을 바꾼 대조는 관계 검사다.
//! 측정 2026-12-30, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020 Print PDF와
//! 전쪽 대조(Native / fresh WASM):
//! - `pdf/docs354/theater_safety_rule_analysis-2020.pdf`: 4쪽 100.00% / 100.00%, 7쪽 100.00% / 100.00%, 12쪽 99.74% / 99.74%, 13쪽 100.00% / 100.00%, 14쪽 100.00% / 100.00%, 15쪽 100.00% / 100.00%,
//!   전체 19쪽(PDF 19쪽), 전쪽 최저 99.74% / 99.74%
//!
//! 증거는 `mydocs/pr/assets/docs354/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const ANALYSIS: &str = "samples/docs354/theater_safety_rule_analysis.hwp";

fn open() -> DocumentCore {
    let core = DocumentCore::from_bytes(&std::fs::read(ANALYSIS).unwrap()).unwrap();
    assert_eq!(core.page_count(), 19);
    core
}

/// 원본의 속성 하나를 바꾼 문서.
fn edited(edit: impl FnOnce(&mut Document)) -> DocumentCore {
    let mut core = open();
    let mut document = core.document().clone();
    edit(&mut document);
    core.set_document(document);
    core
}

fn table(para: &mut Paragraph) -> &mut Table {
    para.controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_mut()),
            _ => None,
        })
        .unwrap()
}

/// 한 쪽의 글줄: 글자와 기준선.
fn lines(core: &DocumentCore, index: u32) -> Vec<(String, f64)> {
    fn walk(node: &RenderNode, out: &mut Vec<(String, f64)>) {
        if let RenderNodeType::TextLine(line) = &node.node_type {
            let text: String = node
                .children
                .iter()
                .filter_map(|child| match &child.node_type {
                    RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                    _ => None,
                })
                .collect();
            if !text.trim().is_empty() {
                out.push((text.trim().to_owned(), node.bbox.y + line.baseline));
            }
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(&core.build_page_render_tree(index).unwrap().root, &mut out);
    out
}

fn baseline(lines: &[(String, f64)], text: &str) -> f64 {
    let found: Vec<_> = lines
        .iter()
        .filter(|(line, _)| line.starts_with(text))
        .collect();
    assert_eq!(found.len(), 1, "{text}: {lines:?}");
    found[0].1
}

fn assert_baselines(lines: &[(String, f64)], expected: &[(&str, f64)]) {
    for (text, at) in expected {
        let actual = baseline(lines, text);
        assert!((actual - at).abs() <= 2.0, "{text}: {actual} {at}");
    }
}

/// 4쪽: 칸 속 표는 문단 앞 간격을 지나지 않은 문단 위끝에서 시작한다. 앞 글 문단의 앞 간격은
/// 그대로 한 번씩 쓴다.
#[test]
fn docs354_nested_table_starts_at_the_paragraph_top() {
    let core = open();
    let at = lines(&core, 3);
    assert_baselines(
        &at,
        &[
            ("[별표 2]", 171.8),
            ("1. 일반기준", 212.7),
            ("2. 개별기준", 294.9),
            ("행정처분 기준", 327.0),
            ("차. 법", 396.0),
        ],
    );
    // 표 문단의 앞 간격은 표를 내리지 않고, 글 문단의 앞 간격은 뒤 내용을 내린다.
    let moved = |paragraph: usize| {
        let core = edited(|document| {
            let cell = &mut table(&mut document.sections[0].paragraphs[15]).cells[3];
            let mut shape = document.doc_info.para_shapes
                [cell.paragraphs[paragraph].para_shape_id as usize]
                .clone();
            assert!(shape.spacing_before > 0);
            shape.spacing_before = 0;
            shape.raw_data = None;
            document.doc_info.para_shapes.push(shape);
            cell.paragraphs[paragraph].para_shape_id =
                (document.doc_info.para_shapes.len() - 1) as u16;
        });
        baseline(&at, "행정처분 기준") - baseline(&lines(&core, 3), "행정처분 기준")
    };
    assert!(moved(4).abs() < 0.1, "{}", moved(4));
    assert!((moved(3) - 1000.0 / 75.0).abs() < 0.1, "{}", moved(3));
}

/// 7쪽: 앞 문단에서 연 누름틀의 끝이 표 문단에 있으면 표 아래에 글줄 하나가 남는다.
#[test]
fn docs354_field_end_keeps_a_line_below_the_table() {
    let core = open();
    let at = lines(&core, 6);
    assert_baselines(
        &at,
        &[
            ("② 이해관계자 의견수렴", 283.5),
            ("3. 규제목표", 461.7),
            ("피규제자의 예측가능성", 563.5),
        ],
    );
    // 반례: 누름틀 끝이 없으면 표만 가진 문단은 줄을 따로 두지 않는다.
    let plain = edited(|document| {
        let para = &mut document.sections[0].paragraphs[38];
        assert!(!para.orphan_field_ends.is_empty());
        para.orphan_field_ends.clear();
    });
    let moved = baseline(&at, "② 이해관계자") - baseline(&lines(&plain, 6), "② 이해관계자");
    assert!((moved - 30.0).abs() < 0.1, "{moved}");
}

/// 13쪽: 강제 줄바꿈 앞 줄도 마지막 음절의 실제 폭으로 나눈다. 칸 속 표 문단의 양수 들여쓰기
/// 줄은 표 아래에 남아 뒤 글을 내린다.
#[test]
fn docs354_cell_lines_before_and_below_tables_match_the_print() {
    let core = open();
    let at = lines(&core, 12);
    // 「법」·「제28조」·「제n호」가 세 줄로 나뉜 칸이 인쇄본처럼 세 곳이다.
    let split: Vec<_> = at.iter().filter(|(text, _)| text == "법").collect();
    assert_eq!(split.len(), 3, "{at:?}");
    for ((_, actual), printed) in split.iter().zip([631.9, 707.7, 851.9]) {
        assert!((actual - printed).abs() <= 2.0, "{actual} {printed}");
    }
    assert!(at.iter().all(|(text, _)| !text.starts_with("법 제28조")));
    let follower = "- 시설관리 책임자의";
    assert_baselines(&at, &[("6) 법 제25조제9항을", 851.9), (follower, 970.8)]);
}

/// 14쪽: 앞 표의 끝 조각 뒤에는 바깥 아래 여백과 다음 표 문단의 줄이 놓이고, 표 위 틈에 들어가는
/// 뒤 글 문단이 그다음에 온다.
#[test]
fn docs354_text_fills_the_gap_above_the_offset_table() {
    let core = open();
    let at = lines(&core, 13);
    let text = "- 안전 및 보건관리";
    assert_baselines(&at, &[(text, 705.0), ("안전보건법 시행규칙", 737.0)]);
    assert!(baseline(&at, text) < baseline(&at, "산업안전보건법 시행규칙 별표"));
    // 표가 한 쪽 더 이어진 뒤의 글은 다시 나오지 않는다.
    let next = lines(&core, 14);
    assert!(next.iter().all(|(line, _)| !line.starts_with(text)));
    assert_baselines(
        &next,
        &[("- 타법 사례를", 256.4), ("처분이 필요하다고", 422.9)],
    );
}

/// 14쪽: 글이 있는 문단 아래에서 시작한 칸 속 표가 끝 행 안에서 쪽을 넘으면, 그 행은 빈 띠까지
/// 쪽 끝을 채우고 바깥 표는 그 상자를 감싼다.
#[test]
fn docs354_cut_nested_row_fills_the_page_end() {
    fn tables(node: &RenderNode, out: &mut Vec<f64>) {
        if matches!(node.node_type, RenderNodeType::Table(_)) {
            out.push(node.bbox.y + node.bbox.height);
        }
        for child in &node.children {
            tables(child, out);
        }
    }
    let core = open();
    let mut bottoms = Vec::new();
    tables(&core.build_page_render_tree(13).unwrap().root, &mut bottoms);
    let [.., outer, nested] = bottoms.as_slice() else {
        panic!("{bottoms:?}");
    };
    // 인쇄본 괘선 1041.3·1035.7px 에서 용지 척도 0.99895 를 걷은 값.
    assert!((outer - 1042.35).abs() <= 1.0, "{outer}");
    assert!((nested - 1036.76).abs() <= 1.0, "{nested}");
    // 칸 안 여백 283HU 와 안쪽 표 바깥 여백 141HU 만 남는다.
    assert!((outer - nested - 424.0 / 75.0).abs() <= 0.1);
}
