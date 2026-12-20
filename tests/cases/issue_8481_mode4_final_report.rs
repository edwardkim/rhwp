//! 관계형: 쪽 소속, 저장 줄 위치·순서, 겹침, 칸 높이와 마지막 저장 줄·실효 안 여백의 관계(320쪽).
//! 고정형: 한컴 2024 Print의 431쪽 쪽수 및 394·404·405쪽 좌표(±2px).
//! 주석 갱신: 2026-12-08T19:02:26+09:00 (직전 파일 변경 2026-12-08T18:01:56+09:00 0abebdb47d).
//! 2026-12-08 최종 측정(소스 0abebdb47d, 96 DPI, compat 2024)의 Native / fresh WASM raw(%):
//! 72쪽 99.96/99.96, 73쪽 99.91/99.93, 112쪽 99.96/99.97, 165쪽 98.53/98.57, 219쪽 99.85/99.86.
//! 258쪽 99.84/99.85, 311쪽 99.93/99.93, 312쪽 99.83/99.85, 313쪽 99.74/99.74, 314쪽 99.91/99.92.
//! 315쪽 99.95/99.96, 319쪽 99.87/99.86, 320쪽 99.91/99.93, 333쪽 99.91/99.94, 347쪽 99.63/99.72.
//! 356쪽 99.97/99.96, 362쪽 99.99/99.99, 364쪽 99.99/99.99, 394쪽 100.00/99.98, 404쪽 99.99/99.99.
//! 405쪽 99.97/99.97, 424쪽 99.96/99.96, 425쪽 99.88/99.88.
//! 전 431쪽 최저는 Native 166쪽 98.47%, fresh WASM 54쪽 98.42%이며 양쪽 98% 미달은 0쪽.
//! 근거: mydocs/pr/archives/pr_10046_review.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use serde_json::Value;

const SAMPLE: &str = "samples/issue8481/1051000-201000050_mode4_final_report.hwp";
const HANCOM_PAGES: u32 = 431;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut core =
        DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"));
    // 기준 PDF는 한/글 2024 Print 다.
    core.set_hangul2024_compat(true);
    core
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

/// 1-기준 쪽 번호의 render tree 노드를 깊이 우선으로 펼친다.
fn nodes(core: &DocumentCore, page: u32) -> Vec<RenderNode> {
    fn walk(node: &RenderNode, out: &mut Vec<RenderNode>) {
        out.push(node.clone());
        for child in &node.children {
            walk(child, out);
        }
    }
    let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
    let mut out = Vec::new();
    walk(&tree.root, &mut out);
    out
}

/// 본문 흐름의 노드만(각주 영역·표 안 제외) 펼친다.
fn body_flow(nodes: &[RenderNode]) -> Vec<RenderNode> {
    fn walk(node: &RenderNode, out: &mut Vec<RenderNode>) {
        if matches!(
            node.node_type,
            RenderNodeType::FootnoteArea | RenderNodeType::Table(_)
        ) {
            return;
        }
        out.push(node.clone());
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(body(nodes), &mut out);
    out
}

fn body(nodes: &[RenderNode]) -> &RenderNode {
    nodes
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("본문 영역")
}

fn paragraph(core: &DocumentCore, section: usize, para: usize) -> &Paragraph {
    &core.document().sections[section].paragraphs[para]
}

fn source_table(core: &DocumentCore, section: usize, para: usize) -> &Table {
    paragraph(core, section, para)
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("원본 표 {section}.{para}"))
}

/// 본문(바깥) 표 `(section, para)` 노드.
fn table<'a>(nodes: &'a [RenderNode], section: usize, para: usize) -> &'a RenderNode {
    nodes
        .iter()
        .find(|node| match &node.node_type {
            RenderNodeType::Table(table) => {
                table.section_index == Some(section)
                    && table.para_index == Some(para)
                    && table.cell_context.is_none()
            }
            _ => false,
        })
        .unwrap_or_else(|| panic!("표 {section}.{para}"))
}

/// 표 노드의 행 `row`(그 행에서 시작하는 칸) (위, 아래).
fn row_box(table: &RenderNode, row: u16) -> (f64, f64) {
    table
        .children
        .iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TableCell(cell) if cell.row == row => {
                Some((node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("행 {row} 칸"))
}

/// 본문 문단 `(section, para)` 의 줄 `line` (위, 아래). 표 안 칸 문단은 같은 번호를 써도 제외한다.
fn line(nodes: &[RenderNode], section: usize, para: usize, line: u32) -> (f64, f64) {
    fn find(node: &RenderNode, section: usize, para: usize, line: u32) -> Option<(f64, f64)> {
        match &node.node_type {
            RenderNodeType::Table(_) => return None,
            RenderNodeType::TextLine(text)
                if text.section_index == Some(section)
                    && text.para_index == Some(para)
                    && text.line_index == Some(line) =>
            {
                return Some((node.bbox.y, node.bbox.y + node.bbox.height));
            }
            _ => {}
        }
        node.children
            .iter()
            .find_map(|child| find(child, section, para, line))
    }
    find(&nodes[0], section, para, line)
        .unwrap_or_else(|| panic!("문단 {section}.{para} 줄 {line}"))
}

/// 제어 `control` 의 원시(UTF-16) 위치. 확장 제어는 8 단위를 차지한다.
fn control_raw_position(para: &Paragraph, control: usize) -> u32 {
    let positions = para.control_text_positions();
    let index = positions[control];
    let at_index = positions.iter().filter(|&&p| p == index).count() as u32;
    let before = positions
        .iter()
        .take(control)
        .filter(|&&p| p == index)
        .count() as u32;
    let base = match para.char_offsets.get(index) {
        Some(&offset) => offset - 8 * at_index,
        None => para.char_offsets.last().map_or(0, |&last| last + 1),
    };
    base + 8 * before
}

fn assert_close(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: 실제 {actual:.3}, 기대 {expected:.3} (허용 {tolerance})"
    );
}

fn font_trace(core: &DocumentCore, page: u32) -> Vec<Value> {
    let trace: Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(page - 1, r#"{"maxCharacters":4096}"#)
            .expect("글꼴 결정 기록"),
    )
    .expect("JSON");
    trace["records"].as_array().expect("records").clone()
}

#[test]
fn page_count_matches_hancom_print() {
    assert_eq!(core().page_count(), HANCOM_PAGES, "한/글 2024 Print 쪽수");
}

/// 320쪽 자리차지 표의 마지막 저장 줄과 칸 안 여백이 개체 높이를 닫는다.
#[test]
fn centered_text_cell_keeps_the_closed_stored_object_frame() {
    let core = core();
    let source = source_table(&core, 1, 2987);
    let cell = &source.cells[0];
    let line = cell.paragraphs.last().unwrap().line_segs.last().unwrap();
    let content_end = line.vertical_pos + line.line_height;
    assert!(i64::from(content_end) > i64::from(cell.height));
    let frame = content_end + cell.effective_vertical_padding_hu(&source.padding);
    assert_eq!(i64::from(frame), i64::from(source.common.height));

    let page = nodes(&core, 320);
    let painted_table = table(&page, 1, 2987);
    let (top, bottom) = row_box(painted_table, 0);
    assert_close(bottom - top, hu(f64::from(frame)), 0.02, "저장 표 높이");
}

/// 165쪽 구역 1 문단 1350: 앞 문단 끝 + 문단 기준 오프셋(2660HU)이 앞 쪽 본문 밖이라 표는
/// 앞 쪽에서 시작하지 못했다. 새 쪽에서 오프셋을 그대로 쓴다: 표 위 괘선 = 본문 위 +
/// 오프셋 + 바깥 위 여백(283HU). 한/글 2024 Print 171.4px.
#[test]
fn table_pushed_off_its_page_keeps_its_paragraph_offset_on_the_new_page() {
    let core = core();
    let nodes = nodes(&core, 165);
    let source = source_table(&core, 1, 1350);
    let offset = source.common.vertical_offset as i32;
    assert!(offset > 0, "양수 문단 기준 오프셋");
    let expected = body(&nodes).bbox.y + hu(f64::from(offset) + f64::from(source.outer_margin_top));
    assert_close(
        table(&nodes, 1, 1350).bbox.y,
        expected,
        0.05,
        "165쪽 표 위끝",
    );
}

/// 258쪽 구역 1 문단 2250 표: 한/글이 여러 줄 문단의 마지막이 아닌 줄을 글자 크기 × 0.6
/// 짧은 줄 상자로 저장했다. 칸 안의 연속한 줄은 저장 vpos 차이만큼 전진한다
/// (10pt 글자 600/480HU 줄, vpos 0 → 1080, 한/글 2024 Print 줄 전진 14.4px).
#[test]
fn short_stored_cell_line_boxes_advance_by_their_stored_ladder() {
    let core = core();
    let nodes = nodes(&core, 258);
    let table = table(&nodes, 1, 2250);
    let mut checked = 0;
    for cell in table
        .children
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TableCell(_)))
    {
        let mut lines = Vec::new();
        fn collect(node: &RenderNode, out: &mut Vec<(usize, u32, i32, f64)>) {
            if let RenderNodeType::TextLine(line) = &node.node_type {
                if let (Some(para), Some(index), Some(vpos)) =
                    (line.para_index, line.line_index, line.vpos)
                {
                    out.push((para, index, vpos, node.bbox.y));
                }
            }
            for child in &node.children {
                collect(child, out);
            }
        }
        collect(cell, &mut lines);
        for pair in lines.windows(2) {
            let ((para, index, vpos, y), (next_para, next_index, next_vpos, next_y)) =
                (pair[0], pair[1]);
            if para != next_para || next_index != index + 1 {
                continue;
            }
            assert_close(
                next_y - y,
                hu(f64::from(next_vpos - vpos)),
                0.05,
                &format!("칸 문단 {para} 줄 {index}→{next_index} 전진"),
            );
            checked += 1;
        }
    }
    assert!(checked >= 10, "짧은 줄 상자 쌍 {checked}개");
}

/// 364쪽 구역 4 문단 36: 글자 없는 host 의 저장 줄 상자(1300 + 780HU)가 표 바깥 상자
/// (1582 + 2 × 141HU)보다 크다. 뒤 표(문단 37)는 host 줄 상자 끝, 곧 저장 vpos 23904 에서
/// 시작한다. 두 표의 바깥 위 여백·오프셋이 같으므로 위끝 차이 = 두 host 저장 vpos 차이.
#[test]
fn empty_host_line_box_taller_than_its_table_places_the_next_table() {
    let core = core();
    let nodes = nodes(&core, 364);
    let host = &paragraph(&core, 4, 36).line_segs[0];
    let next = &paragraph(&core, 4, 37).line_segs[0];
    let source = source_table(&core, 4, 36);
    let table_box = i32::try_from(source.common.height).unwrap()
        + i32::from(source.outer_margin_top)
        + i32::from(source.outer_margin_bottom);
    assert!(
        host.line_height + host.line_spacing > table_box,
        "host 줄 상자가 표 상자보다 크다"
    );
    assert_eq!(
        next.vertical_pos,
        host.vertical_pos + host.line_height + host.line_spacing
    );
    assert_close(
        table(&nodes, 4, 37).bbox.y - table(&nodes, 4, 36).bbox.y,
        hu(f64::from(next.vertical_pos - host.vertical_pos)),
        0.05,
        "364쪽 두 표 위끝 차이",
    );
}

/// 72·73쪽 구역 1 문단 228 행 5: 한 번만 나뉜 행이다. 둘째 조각은 칸 선언(83864HU)에서 앞
/// 조각이 받은 높이를 뺀 물리 잔여다. 한/글 2024 Print 72쪽 687.75–1002.88px, 73쪽
/// 136.0–937.75px(합 1116.88px ≈ 선언 1118.19px).
#[test]
fn second_fragment_of_a_once_split_row_takes_the_declared_remainder() {
    let core = core();
    let declared = source_table(&core, 1, 228)
        .cells
        .iter()
        .filter(|cell| cell.row == 5)
        .map(|cell| cell.height)
        .max()
        .expect("행 5 칸");
    let first = row_box(table(&nodes(&core, 72), 1, 228), 5);
    let second = row_box(table(&nodes(&core, 73), 1, 228), 5);
    assert_close(
        (first.1 - first.0) + (second.1 - second.0),
        hu(f64::from(declared)),
        0.05,
        "두 조각 합",
    );
}

/// 394쪽 구역 5 문단 163 행 20: 예산 컷으로 나뉜 끝 행은 조판이 수용한 상자를 그대로 그린다.
/// 마지막 행 괘선이 표 상자 끝과 같고, 첫 조각 높이는 한/글 2024 Print 의 55.0px
/// (968.62–1023.62px, 384dpi 판독)이다.
#[test]
fn budget_cut_end_row_paints_the_box_pagination_accepted() {
    let core = core();
    let nodes = nodes(&core, 394);
    let table = table(&nodes, 5, 163);
    let row = row_box(table, 20);
    assert_close(
        row.1,
        table.bbox.y + table.bbox.height,
        0.3,
        "행 20 아래 = 표 아래",
    );
    assert_close(
        row.1 - row.0,
        55.0,
        2.0,
        "394쪽 행 20 첫 조각(한/글 55.0px)",
    );
}

/// 219쪽 구역 1 문단 1791 행 14: 행을 덮는 걸침 칸이 없으므로 쪽 끝에서 나뉜 행의 첫
/// 조각은 그 행 칸의 선언 높이(1650HU = 22.0px)로 닫힌다.
#[test]
fn split_row_without_a_spanning_cell_closes_at_its_declared_height() {
    let core = core();
    let source = source_table(&core, 1, 1791);
    assert!(
        !source
            .cells
            .iter()
            .any(|cell| cell.row_span > 1 && cell.row <= 14 && 14 < cell.row + cell.row_span),
        "행 14 를 덮는 걸침 칸 없음"
    );
    let declared = source
        .cells
        .iter()
        .filter(|cell| cell.row == 14 && cell.row_span == 1)
        .map(|cell| cell.height)
        .max()
        .expect("행 14 칸");
    let row = row_box(table(&nodes(&core, 219), 1, 1791), 14);
    assert_close(
        row.1 - row.0,
        hu(f64::from(declared)),
        0.05,
        "219쪽 행 14 첫 조각",
    );
}

/// 404·405쪽 구역 5 문단 309 행 2–3 블록: 내용이 선언 합을 넘어 두 조각 합을 선언으로
/// 지킬 수 없다. 첫 조각은 쪽 끝까지 받고 다음 조각은 남은 내용만 담는다.
/// 한/글 2024 Print(384dpi 판독): 404쪽 951.38–1023.62px(72.24px), 405쪽 115.25–166.88px.
#[test]
fn overflowing_stored_block_head_fragment_reaches_the_page_end() {
    let core = core();
    let first_table = table(&nodes(&core, 404), 5, 309).clone();
    let first = row_box(&first_table, 2);
    assert_close(
        first.1,
        first_table.bbox.y + first_table.bbox.height,
        0.3,
        "404쪽 블록 아래 = 표 아래",
    );
    assert_close(first.1 - first.0, 72.24, 2.0, "404쪽 블록 첫 조각");
    let second = row_box(table(&nodes(&core, 405), 5, 309), 2);
    assert_close(second.1 - second.0, 51.63, 2.0, "405쪽 블록 둘째 조각");
}

/// 112·425쪽: 문단 기준 음수 세로 오프셋은 문단 윗변에서 멈춘다. 그 자리는 바깥 여백
/// 상자의 윗변이라 테두리는 바깥 위 여백(141HU) 아래에 서고, 뒤 문단은 바깥 아래 여백 뒤에
/// 온다. 한/글 2024 Print 425쪽 괘선 220px, 112쪽 640px.
#[test]
fn negative_offset_table_stopped_at_its_paragraph_keeps_its_outer_margins() {
    let core = core();
    for (page, section, previous, host, next) in [(425, 5, 586, 588, 589), (112, 1, 704, 705, 706)]
    {
        let nodes = nodes(&core, page);
        let source = source_table(&core, section, host);
        assert!(
            (source.common.vertical_offset as i32) < 0,
            "{page}쪽 음수 오프셋"
        );
        let previous_seg = &paragraph(&core, section, previous).line_segs[0];
        let host_seg = &paragraph(&core, section, host).line_segs[0];
        let table = table(&nodes, section, host);
        let expected_top = line(&nodes, section, previous, 0).0
            + hu(f64::from(host_seg.vertical_pos - previous_seg.vertical_pos)
                + f64::from(source.outer_margin_top));
        assert_close(
            table.bbox.y,
            expected_top,
            0.05,
            &format!("{page}쪽 표 위끝"),
        );
        if page == 425 {
            assert_close(
                line(&nodes, section, next, 0).0,
                table.bbox.y + table.bbox.height + hu(f64::from(source.outer_margin_bottom)),
                0.05,
                "425쪽 표 뒤 문단",
            );
        }
    }
}

/// 311~315쪽 문단 수식: HYhwpEQ 확장 괄호 슬롯과 대체 face 기호의 논리 전진이 저장 폭과
/// 같아 수식 상자가 저장 폭 그대로이고, 수식이 든 문단의 줄은 저장 줄 경계에서 시작한다.
#[test]
fn paragraph_equations_keep_their_stored_width_and_line_boundaries() {
    let core = core();
    let mut equations = 0;
    let mut lines = 0;
    for page in 311..=315 {
        let nodes = body_flow(&nodes(&core, page));
        for node in &nodes {
            let RenderNodeType::Equation(equation) = &node.node_type else {
                continue;
            };
            let (Some(section), Some(para), Some(control)) = (
                equation.section_index,
                equation.para_index,
                equation.control_index,
            ) else {
                continue;
            };
            if equation.cell_index.is_some() {
                continue;
            }
            let Some(Control::Equation(source)) =
                paragraph(&core, section, para).controls.get(control)
            else {
                panic!("{page}쪽 수식 {section}.{para}.{control} 원본");
            };
            assert_close(
                node.bbox.width,
                hu(f64::from(source.common.width)),
                0.05,
                &format!("{page}쪽 수식 {para}.{control} 폭"),
            );
            equations += 1;
        }
        for node in &nodes {
            let RenderNodeType::TextLine(text) = &node.node_type else {
                continue;
            };
            let (Some(section), Some(para), Some(index)) =
                (text.section_index, text.para_index, text.line_index)
            else {
                continue;
            };
            let source = paragraph(&core, section, para);
            if !source
                .controls
                .iter()
                .any(|c| matches!(c, Control::Equation(_)))
            {
                continue;
            }
            let start = node
                .children
                .iter()
                .find_map(|child| match &child.node_type {
                    RenderNodeType::TextRun(run) if run.cell_context.is_none() => run.char_start,
                    _ => None,
                });
            let Some(start) = start else { continue };
            let stored = source.line_segs[index as usize].text_start;
            let stored_char = source
                .char_offsets
                .iter()
                .position(|&offset| offset >= stored)
                .unwrap_or(source.text.chars().count());
            // 줄이 제어로 시작하면 첫 run 은 그 제어 뒤에 있다. 경계가 모호하므로 건너뛴다.
            let controls_before = source
                .controls
                .iter()
                .enumerate()
                .filter(|(i, control)| {
                    matches!(
                        control,
                        Control::Table(_)
                            | Control::Shape(_)
                            | Control::Picture(_)
                            | Control::Equation(_)
                            | Control::Footnote(_)
                            | Control::Endnote(_)
                    ) && control_raw_position(source, *i) < stored
                })
                .count();
            if (0..source.controls.len()).any(|i| control_raw_position(source, i) == stored) {
                continue;
            }
            // run 의 문자 위치는 인라인 제어를 한 자리씩 센다.
            let stored_char = stored_char + controls_before;
            assert_eq!(start, stored_char, "{page}쪽 문단 {para} 줄 {index} 시작");
            lines += 1;
        }
    }
    assert!(equations >= 15, "수식 {equations}개");
    assert!(lines >= 10, "수식 문단 줄 {lines}개");
}

/// 319쪽: 굵은 한양신명조(HFT) U+2219 도 일반체의 원본 1em 슬롯을 쓴다. 한/글 2024 Print
/// 굵은 `∙` 원점 → 뒤 글자 원점 23.3px = 1em(16px) + 공백.
/// 표시 글꼴을 대체 공급하면서 원본 메트릭을 보존하는 환경(Visual Sweep 과 같은 선언)에서
/// 굵은 표에 항목이 없던 원형 기호가 반각 추정(0.5em)으로 내려가지 않아야 한다.
/// 공급 프로그램 자체는 필요하지 않다: 선언만으로 조판 폭이 정해진다.
#[test]
fn bold_hanyang_sinmyeongjo_bullet_keeps_the_regular_one_em_slot() {
    let mut core = core();
    core.set_font_environment(Some(
        FontEnvironment::from_json(
            r#"{"id":"issue8481-sinmyeongjo-display-substitute","substitutions":{"한양신명조":"NotoSansKR-Regular"},"preserveSourceMetrics":true}"#,
        )
        .expect("글꼴 환경"),
    ))
    .expect("글꼴 환경 적용");
    let shapes = &core.document().doc_info.char_shapes;
    let bullets: Vec<_> = font_trace(&core, 319)
        .into_iter()
        .filter(|record| record["source"]["character"] == "∙")
        .collect();
    assert!(bullets.len() >= 5, "굵은 ∙ {}개", bullets.len());
    for record in bullets {
        let shape = &shapes[record["source"]["charShapeId"].as_u64().unwrap() as usize];
        assert!(shape.bold, "굵은 모양");
        assert_eq!(record["document"]["face"], "한양신명조");
        assert_eq!(
            record["layoutMetric"]["baseAdvanceHwpunit"].as_f64(),
            Some(f64::from(shape.base_size)),
            "∙ 전진 = 1em"
        );
    }
}

/// 362쪽: HFT 로 선언한 휴먼명조 굵은 한글은 한/글이 설치 TrueType 으로 인쇄해 1em
/// 전진한다(14pt 굵은 한글 18.67px). 굵기 5% 추적을 더하지 않는다.
#[test]
fn bold_human_myeongjo_hangul_advances_one_em() {
    let core = core();
    let shapes = &core.document().doc_info.char_shapes;
    let mut checked = 0;
    for record in font_trace(&core, 362) {
        let character = record["source"]["character"].as_str().unwrap_or("");
        if !character.chars().all(|c| ('가'..='힣').contains(&c)) || character.is_empty() {
            continue;
        }
        if record["document"]["face"] != "휴먼명조" {
            continue;
        }
        let shape = &shapes[record["source"]["charShapeId"].as_u64().unwrap() as usize];
        if !shape.bold || shape.ratios[0] != 100 || shape.spacings[0] != 0 {
            continue;
        }
        assert_eq!(
            record["layoutMetric"]["finalAdvanceHwpunit"].as_f64(),
            Some(f64::from(shape.base_size) * f64::from(shape.relative_sizes[0]) / 100.0),
            "굵은 휴먼명조 {character} 전진 = 1em"
        );
        checked += 1;
    }
    assert!(checked >= 20, "굵은 휴먼명조 한글 {checked}자");
}

/// 311쪽 각주 참조 번호:
/// - 가운데 정렬 제목 `<부록 1> 도급계약과 고용계약69)` 은 번호 슬롯까지 포함한 줄 폭으로
///   정렬해 단 가운데에 놓인다.
/// - 번호의 글자 모양은 주석 제어의 원시 위치에 걸린 모양(위 첨자)이다.
#[test]
fn footnote_reference_numbers_use_the_control_position_shape_and_slot_width() {
    let core = core();
    let nodes = nodes(&core, 311);
    let markers: Vec<&RenderNode> = nodes
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::FootnoteMarker(_)))
        .collect();
    let heading = markers
        .iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::FootnoteMarker(m) if m.number == 69))
        .expect("69)");
    let heading_left = nodes
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run.para_index == Some(2892)
                    && run.cell_context.is_none()
                    && !run.text.is_empty() =>
            {
                Some(node.bbox.x)
            }
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    let column = body(&nodes);
    assert_close(
        (heading_left + heading.bbox.x + heading.bbox.width) / 2.0,
        column.bbox.x + column.bbox.width / 2.0,
        0.5,
        "제목 가운데",
    );
    let shapes = &core.document().doc_info.char_shapes;
    let mut superscripts = 0;
    for node in &markers {
        let RenderNodeType::FootnoteMarker(marker) = &node.node_type else {
            unreachable!()
        };
        let para = paragraph(&core, marker.section_index, marker.para_index);
        let raw = control_raw_position(para, marker.control_index);
        let expected = para
            .char_shapes
            .iter()
            .rfind(|shape| shape.start_pos <= raw)
            .expect("제어 위치 모양")
            .char_shape_id;
        let actual = marker
            .source_run
            .as_ref()
            .and_then(|run| run.char_shape_id)
            .expect("번호 모양");
        assert_eq!(actual, expected, "{}) 번호 모양", marker.number);
        superscripts += usize::from(shapes[actual as usize].superscript);
    }
    assert!(superscripts >= 4, "위 첨자 모양 번호 {superscripts}개");
}

/// 424쪽 구역 5 문단 582 행 4: 한 행 칸(칸 44)의 말미 빈 문단 11개도 저장 줄을 가진다.
/// 한/글은 행을 그 마지막 저장 줄 끝 + 위·아래 안 여백까지 키운다(선언 13562HU 보다 크다).
/// 한/글 2024 Print 행 4: 421.62–699.25px(277.63px).
#[test]
fn trailing_empty_paragraphs_of_a_single_row_cell_grow_the_row() {
    let core = core();
    let source = source_table(&core, 5, 582);
    let (declared, needed) = source
        .cells
        .iter()
        .filter(|cell| cell.row == 4 && cell.row_span == 1)
        .map(|cell| {
            let last = cell
                .paragraphs
                .iter()
                .filter_map(|para| para.line_segs.last())
                .map(|seg| seg.vertical_pos + seg.line_height)
                .max()
                .unwrap_or(0);
            (
                cell.height,
                last + i32::from(cell.padding.top) + i32::from(cell.padding.bottom),
            )
        })
        .max_by_key(|&(_, needed)| needed)
        .expect("행 4 칸");
    assert!(
        needed > i32::try_from(declared).unwrap(),
        "말미 빈 문단이 선언을 넘는다"
    );
    let row = row_box(table(&nodes(&core, 424), 5, 582), 4);
    assert_close(row.1 - row.0, hu(f64::from(needed)), 0.05, "424쪽 행 4");
}

/// 333쪽 구역 1 문단 3174: 쪽 아래에서 나뉘는 표의 첫 조각도 예산이 예약한 바깥 위 여백
/// 아래에 테두리를 둔다. 앞 문단 3173 줄 상자 끝(줄 높이 + 줄간격) + 바깥 위 283HU.
/// 한/글 2024 Print 표 위 괘선 708.25px(rhwp 708.84px, 여백을 빼면 705.07px).
#[test]
fn first_fragment_of_a_split_table_keeps_its_outer_top_margin() {
    let core = core();
    let page = nodes(&core, 333);
    let source = source_table(&core, 1, 3174);
    let previous = paragraph(&core, 1, 3173);
    let seg = previous.line_segs.last().expect("앞 문단 줄");
    let table_box = table(&page, 1, 3174);
    let previous_line = line(&page, 1, 3173, (previous.line_segs.len() - 1) as u32);
    let last_row_here = table_box
        .children
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TableCell(cell) => Some(cell.row + cell.row_span),
            _ => None,
        })
        .max()
        .expect("333쪽 표 칸");
    assert!(last_row_here < source.row_count, "표가 333쪽에서 나뉜다");
    assert_close(
        table_box.bbox.y - previous_line.0,
        hu(f64::from(seg.line_height + seg.line_spacing) + f64::from(source.outer_margin_top)),
        0.05,
        "333쪽 첫 조각 위끝",
    );
}

/// 356쪽 구역 3 문단 2("※ 본 조사와 관련하여 문의사항이 …")는 보이는 글 한 줄이고, 다음 문단 3 은
/// 글자처럼 취급한 1×1 연락처 표다. 표 문단의 원점은 저장 줄 위치를 따르므로 표는 안내 줄과
/// 겹치지 않고 그 아래에 놓인다. 한/글 2024 Print 356쪽에서도 안내 줄 아래에 표 상자가 있다.
#[test]
fn table_paragraph_after_a_visible_text_line_does_not_overlap_it() {
    let core = core();
    let notice = paragraph(&core, 3, 2);
    assert!(notice.text.contains("문의사항"), "문단 2 는 문의 안내");
    let host = paragraph(&core, 3, 3);
    assert!(
        source_table(&core, 3, 3).common.treat_as_char,
        "문단 3 의 표는 글자처럼 취급한다"
    );
    let nodes = nodes(&core, 356);
    let (notice_top, notice_bottom) = line(&nodes, 3, 2, 0);
    let table_top = table(&nodes, 3, 3).bbox.y;
    assert!(
        table_top >= notice_bottom,
        "표 위끝 {table_top:.2} 이 안내 줄 아래끝 {notice_bottom:.2} 아래"
    );
    assert!(
        table_top - notice_top
            >= hu(f64::from(
                host.line_segs[0].vertical_pos - notice.line_segs[0].vertical_pos
            )) - 0.5,
        "표 문단은 저장 줄 위치 차이만큼 내려간다"
    );
}
