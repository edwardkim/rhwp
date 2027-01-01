//! 관계형 및 고정형 회귀(#9431): 단 구분선의 반복 구간과 HWPX 이름.
//! 주석 갱신: 2026-12-24 21:34 KST (+0900). 새 파일이라 직전 커밋이 없다.
//! 측정일 2026-12-24. Native/fresh WASM Visual Sweep은 실행하지 않아 raw 일치율이 없다. 쪽의 절대
//! 좌표나 쪽수는 고정하지 않고, 아래 인쇄본의 벡터 연산에서 읽은 반복 구간만 기대값으로 둔다.
//!
//! 한컴 Print의 단 구분선 실측(1/600 inch, 벡터 연산에서 읽은 값):
//! - `pdf/issue9431/head-table-negative-offset-2020.pdf` 1쪽: 점선(3)·0.12mm, 4 잉크·6 공백.
//! - `pdf/SO-SUEOP-hwp-2020.pdf`·`pdf/SO-SUEOP-hwpx-2024.pdf` 43쪽: 점선(3)·0.2mm, 7 잉크·11
//!   공백. 구현이 쓰는 공통 테두리 표의 0.2mm 구간은 7·10이라 공백이 한 칸 짧다. 이 차이는 남은
//!   점이며 7·10을 인쇄 기대값으로 고정하지 않는다. 잉크 길이만 검사한다.
//! - `pdf/basic/shortcut-2022.pdf` 1쪽: 원형 점선(7)·0.5mm, 지름 18·간격 43.
//!
//! HWPX `colLine`의 이름은 각주 구분선(`note_separator_line_types`)과 같다. 한/글은 긴 파선(2)을
//! `DOT`, 점선(3)을 `DASH`로 쓴다. 단 구분선에서 인쇄로 확인한 이름은 `DASH`다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::page::ColumnDef;
use rhwp::renderer::render_tree::{LineNode, PathNode, RenderNode, RenderNodeType};
use rhwp::renderer::{PathCommand, StrokeDash};

/// 한컴 Print 격자 한 칸(1/600 inch)의 px 길이.
const UNIT: f64 = 96.0 / 600.0;

fn load(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 두 단 이상이고 구분선이 있는 첫 단 정의.
fn separated_definition(core: &mut DocumentCore) -> &mut ColumnDef {
    core.document_mut()
        .sections
        .iter_mut()
        .flat_map(|section| &mut section.paragraphs)
        .flat_map(|paragraph| &mut paragraph.controls)
        .find_map(|control| match control {
            Control::ColumnDef(definition)
                if definition.column_count > 1 && definition.separator_type != 0 =>
            {
                Some(definition)
            }
            _ => None,
        })
        .expect("구분선이 있는 다단 정의")
}

fn separator_code(core: &mut DocumentCore) -> (u8, u8) {
    let definition = separated_definition(core);
    (definition.separator_type, definition.separator_width)
}

fn body(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node);
    }
    node.children.iter().find_map(body)
}

/// 쪽 본문이 직접 소유한 단 구분선. 원형 점선은 경로이고 나머지는 선이다.
fn separators(core: &DocumentCore, page: u32) -> (Vec<LineNode>, Vec<PathNode>) {
    let tree = core.build_page_render_tree(page).unwrap();
    let (mut lines, mut paths) = (Vec::new(), Vec::new());
    for child in &body(&tree.root).expect("본문").children {
        match &child.node_type {
            RenderNodeType::Line(line) if (line.x1 - line.x2).abs() < 1e-9 => {
                lines.push(line.clone())
            }
            RenderNodeType::Path(path) => paths.push(path.clone()),
            _ => {}
        }
    }
    (lines, paths)
}

fn intervals(line: &LineNode) -> Vec<f64> {
    let StrokeDash::Explicit(values) = line.style.dash else {
        panic!("확정한 Print 구간이 아니라 {:?}로 그린다", line.style.dash);
    };
    values
        .iter()
        .take_while(|value| **value > 0.0)
        .map(|value| (value / UNIT * 1000.0).round() / 1000.0)
        .collect()
}

#[test]
fn dotted_separators_repeat_the_hancom_print_intervals() {
    // 두 번째 값은 인쇄와 같은 문서에서만 검사한다.
    for (name, page, width, ink, gap) in [
        (
            "issue9431/head-table-negative-offset.hwp",
            0,
            1,
            4.0,
            Some(6.0),
        ),
        ("SO-SUEOP.hwp", 42, 3, 7.0, None),
        ("SO-SUEOP.hwpx", 42, 3, 7.0, None),
    ] {
        let mut core = load(name);
        assert_eq!(separator_code(&mut core), (3, width), "{name}");
        let (lines, paths) = separators(&core, page);
        assert!(paths.is_empty(), "{name}");
        assert!(!lines.is_empty(), "{name} 단 구분선");
        for line in &lines {
            let drawn = intervals(line);
            assert_eq!(drawn.len(), 2, "{name}");
            assert_eq!(drawn[0], ink, "{name} 잉크");
            if let Some(gap) = gap {
                assert_eq!(drawn[1], gap, "{name} 공백");
            }
            assert!(line.y2 - line.y1 > 500.0, "{name} 단 전체 높이");
        }
    }
}

#[test]
fn long_dash_separator_uses_the_long_interval_of_its_width() {
    let mut core = load("issue9431/head-table-negative-offset.hwp");
    core.refresh_section_native(0).unwrap();
    let dotted = separators(&core, 0).0;
    separated_definition(&mut core).separator_type = 2;
    core.refresh_section_native(0).unwrap();
    let dashed = separators(&core, 0).0;
    assert_eq!(dashed.len(), dotted.len());
    for (dash, dot) in dashed.iter().zip(&dotted) {
        assert_eq!(intervals(dash), [20.0, 12.0]);
        // 선 종류는 구분선의 자리를 바꾸지 않는다.
        assert_eq!(
            (dash.x1, dash.y1, dash.x2, dash.y2),
            (dot.x1, dot.y1, dot.x2, dot.y2)
        );
    }
}

#[test]
fn circle_separator_draws_round_dots_at_the_hancom_pitch() {
    let mut core = load("basic/shortcut.hwp");
    assert_eq!(separator_code(&mut core), (7, 7));
    let (lines, paths) = separators(&core, 0);
    assert!(lines.is_empty(), "원형 점선은 사각 점선으로 그리지 않는다");
    assert!(!paths.is_empty());
    for path in &paths {
        // 원마다 이동 하나와 곡선 네 개다. 이동점은 원의 오른쪽 끝이다.
        let starts: Vec<(f64, f64)> = path
            .commands
            .iter()
            .filter_map(|command| match command {
                PathCommand::MoveTo(x, y) => Some((*x, *y)),
                _ => None,
            })
            .collect();
        assert!(starts.len() > 1);
        for pair in starts.windows(2) {
            assert!((pair[1].1 - pair[0].1 - 43.0 * UNIT).abs() < 1e-6);
            assert!((pair[1].0 - pair[0].0).abs() < 1e-6);
        }
        let left = path
            .commands
            .iter()
            .filter_map(|command| match command {
                PathCommand::CurveTo(.., x, _) => Some(*x),
                _ => None,
            })
            .fold(f64::INFINITY, f64::min);
        assert!((starts[0].0 - left - 18.0 * UNIT).abs() < 1e-6);
        assert!(path.style.fill_color.is_some());
    }
}

fn master_page_paths(node: &RenderNode, inside: bool, out: &mut Vec<PathNode>) {
    let inside = inside || matches!(node.node_type, RenderNodeType::MasterPage);
    if let (true, RenderNodeType::Path(path)) = (inside, &node.node_type) {
        out.push(path.clone());
    }
    for child in &node.children {
        master_page_paths(child, inside, out);
    }
}

/// 바탕쪽 단 정의의 구분선도 같은 구간을 쓰고 자기 컨트롤을 계속 가리킨다.
/// 저장된 프레임이 용지보다 아무리 길어도 점은 용지 안에만 만든다.
#[test]
fn master_page_circle_separator_keeps_its_owner_and_stays_on_the_paper() {
    let mut core = load("issue7593/repro-equation-issue7593.hwpx");
    let owner = core.document_mut().sections[0].section_def.master_pages[0]
        .paragraphs
        .iter_mut()
        .enumerate()
        .find_map(|(paragraph, item)| {
            item.controls
                .iter_mut()
                .enumerate()
                .find_map(|(control, item)| match item {
                    Control::ColumnDef(definition) if definition.separator_type != 0 => {
                        definition.separator_type = 7;
                        Some((paragraph, control))
                    }
                    _ => None,
                })
        })
        .expect("바탕쪽 단 구분선");
    let height = core.document().sections[0].section_def.master_pages[0].text_height;
    for stored in [height, height * 100] {
        core.document_mut().sections[0].section_def.master_pages[0].text_height = stored;
        core.refresh_section_native(0).unwrap();
        let tree = core.build_page_render_tree(0).unwrap();
        let RenderNodeType::Page(page) = &tree.root.node_type else {
            panic!("쪽");
        };
        let mut found = Vec::new();
        master_page_paths(&tree.root, false, &mut found);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].section_index, Some(0));
        assert_eq!(
            (found[0].para_index, found[0].control_index),
            (Some(owner.0), Some(owner.1))
        );
        let last = found[0]
            .commands
            .iter()
            .filter_map(|command| match command {
                PathCommand::MoveTo(_, y) => Some(*y),
                _ => None,
            })
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            last <= page.height,
            "마지막 점 {last}, 용지 {}",
            page.height
        );
    }
}

/// 저장본의 `colLine` 종류.
fn col_line_types(hwpx: &[u8]) -> Vec<String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(hwpx)).unwrap();
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml.split("<hp:colLine ")
        .skip(1)
        .map(|rest| {
            let start = rest.find(r#"type=""#).unwrap() + 6;
            rest[start..start + rest[start..].find('"').unwrap()].to_string()
        })
        .collect()
}

#[test]
fn column_line_names_match_hancom_codes_both_ways() {
    // 한/글이 저장한 원본의 이름과 그 HWP3 원본의 기본 구분선은 같은 점선이다.
    let mut hwp3 = load("SO-SUEOP.hwp");
    let mut hancom = load("SO-SUEOP.hwpx");
    assert_eq!(separator_code(&mut hancom), (3, 3));
    assert_eq!(separator_code(&mut hwp3), (3, 3));
    assert_eq!(
        col_line_types(&hwp3.export_hwpx_native().unwrap()),
        ["DASH"]
    );

    for (code, name) in [
        (1, "SOLID"),
        (2, "DOT"),
        (3, "DASH"),
        (4, "DASH_DOT"),
        (5, "DASH_DOT_DOT"),
        (6, "LONG_DASH"),
        (7, "CIRCLE"),
    ] {
        let mut core = load("issue9431/head-table-negative-offset.hwp");
        separated_definition(&mut core).separator_type = code;
        let saved = core.export_hwpx_native().unwrap();
        assert_eq!(col_line_types(&saved), [name], "HWP 코드 {code}");
        let mut reopened = DocumentCore::from_bytes(&saved).unwrap();
        assert_eq!(separator_code(&mut reopened), (code, 1), "{name}");
        let mut binary = DocumentCore::from_bytes(&reopened.export_hwp_native().unwrap()).unwrap();
        assert_eq!(separator_code(&mut binary), (code, 1), "{name}");
    }
}
