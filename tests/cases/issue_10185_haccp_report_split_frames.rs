//! 관계형 — 쪽을 넘는 그림 표는 저장된 첫 조각 높이에서 나뉘고 닫는 조각 뒤 문단은 저장 사다리를 따른다. 병합 칸은 줄 경계에서 닫힌다.
//! 주석 갱신: 2026-12-14 09:27 KST(+09:00). 직전 변경: 2026-12-13 17:35 KST, 재작업 커밋(rebase 전 `b8d971e19a`).
//!
//! 원본: 공공 연구보고서 「HACCP 시설 컨설팅 사업 결과 보고서」(HWP, 한컴 2018 저장, 72쪽),
//! `samples/issue10185/haccp_facility_consulting_report.hwp`. 편집·재저장하지 않은 원본이다.
//! 문단 기준 자리차지 RowBreak 표가 쪽을 넘을 때 한컴은 저장된 표 높이(`common.height`)를 첫
//! 조각으로 쓰고, 다음 문단의 저장 첫 줄 vpos(되감긴 값)가 닫는 조각 높이 + 바깥 위·아래
//! 여백과 같다. 검사한 표: 문단 534(4×1), 550(2×1), 633(2×1 범례), 653(2×1), 663·684(1×1),
//! 1246(193×4, 행 174~180 병합 칸의 줄 경계 컷), 문단 18(다음 쪽으로 넘어간 표의 호스트 줄과
//! 꼬리말 로고: 저장 줄이 그림 높이만큼 밀린 문단의 그림은 문단 원점에 놓인다).
//!
//! 측정: 2026-12-14(코드 `9d32627ecd`), `scripts/visual_sweep.py --silhouette-only --dpi 96`, 한컴 2020(11.0.0.9172)
//! Print PDF `pdf/issue10185/haccp_facility_consulting_report-hancom2020.pdf`(72쪽) 대비
//! `silhouette_raw_match_percent`.
//! - 1·2쪽(문단 18): Native 96.01 · 99.88 / fresh WASM 96.47 · 99.81
//! - 13·14쪽(바탕 글머리 기호): Native 99.96 · 99.79 / fresh WASM 99.94 · 99.51
//! - 32·33쪽(문단 534): Native 99.16 · 99.17 / fresh WASM 99.16 · 99.17
//! - 35·36쪽(문단 550): Native 99.34 · 99.83 / fresh WASM 99.34 · 99.87
//! - 39·40쪽(문단 633 범례): Native 99.99 · 98.43 / fresh WASM 99.99 · 98.19
//! - 41·42쪽(문단 653): Native 99.53 · 99.88 / fresh WASM 99.59 · 99.89
//! - 43·44·45쪽(문단 663·684): Native 99.95 · 99.78 · 99.99 / fresh WASM 99.95 · 99.77 · 100.00
//! - 70·71쪽(문단 1246): Native 99.97 · 99.93 / fresh WASM 99.99 · 99.99
//! - 전체 72쪽 = 한컴 72쪽, 전쪽 최저 Native 96.01 · fresh WASM 96.47(둘 다 1쪽: 선언 글꼴
//!   HY견고딕·HY헤드라인M 이 검증 환경에 없어 제목·용역명 줄의 획 굵기가 다르다. 줄 위치와
//!   낱말 시작·끝은 한컴과 같다)
//! - 증거: `mydocs/pr/assets/issue_10185/{native,wasm}/haccp_report_silhouette.tsv`
//!
//! 반례 원본: 「새마을운동 ODA 시범사업」 연구보고서(HWP, 209쪽),
//! `samples/issue8685/1311000-201100125_saemaul_oda_pilot_report.hwp`, 한컴 2020 Print PDF
//! `pdf/issue8685/1311000-201100125_saemaul_oda_pilot_report-2020.pdf`(209쪽), 같은 날·같은 방법.
//! - 95쪽(문단 939 앞 쪽 꼬리말): Native 99.66 / fresh WASM 99.74
//! - 전체 209쪽 = 한컴 209쪽, 전쪽 최저 Native 93.95 · fresh WASM 94.02(둘 다 163쪽, 이 검사와
//!   무관한 쪽이며 재작업 전과 같은 출력)
//! - 증거: `mydocs/pr/assets/issue_10185/{native,wasm}/saemaul_oda_report_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10185/haccp_facility_consulting_report.hwp";
/// 꼬리말 시작 쪽 규칙의 반례(다음 쪽 표 아래에 놓인 host 줄).
const COUNTER_SAMPLE: &str = "samples/issue8685/1311000-201100125_saemaul_oda_pilot_report.hwp";

thread_local! {
    // DocumentCore 는 스레드 사이에 공유하지 않는다. 검사마다 한 번만 읽는다.
    static CORE: &'static DocumentCore = {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
        let bytes =
            std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        Box::leak(Box::new(
            DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}")),
        ))
    };
}

fn core() -> &'static DocumentCore {
    CORE.with(|core| *core)
}

fn px(hu: i64) -> f64 {
    hu as f64 * 96.0 / 7200.0
}

fn table_of(para: usize) -> &'static Table {
    core().document().sections[0].paragraphs[para]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("문단 {para} 표"))
}

fn stored_vpos(para: usize) -> f64 {
    px(i64::from(
        core().document().sections[0].paragraphs[para].line_segs[0].vertical_pos,
    ))
}

struct Page {
    nodes: Vec<RenderNode>,
}

fn flatten(node: &RenderNode, out: &mut Vec<RenderNode>) {
    out.push(node.clone());
    for child in &node.children {
        flatten(child, out);
    }
}

fn page(index: u32) -> Page {
    let tree = core()
        .build_page_render_tree(index)
        .unwrap_or_else(|e| panic!("{}쪽 렌더 트리: {e:?}", index + 1));
    let mut nodes = Vec::new();
    flatten(&tree.root, &mut nodes);
    Page { nodes }
}

fn images_in(node: &RenderNode) -> usize {
    usize::from(matches!(node.node_type, RenderNodeType::Image(_)))
        + node.children.iter().map(images_in).sum::<usize>()
}

fn lines_in(node: &RenderNode) -> usize {
    usize::from(matches!(node.node_type, RenderNodeType::TextLine(_)))
        + node.children.iter().map(lines_in).sum::<usize>()
}

impl Page {
    fn body_top(&self) -> f64 {
        self.nodes
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
            .map(|node| node.bbox.y)
            .expect("본문 영역")
    }

    fn body_bottom(&self) -> f64 {
        self.nodes
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
            .map(|node| node.bbox.y + node.bbox.height)
            .expect("본문 영역")
    }

    /// 본문 문단 `para` 가 소유한 최외곽 표 조각.
    fn table(&self, para: usize) -> Option<&RenderNode> {
        self.nodes.iter().find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.para_index == Some(para) && table.cell_context.is_none())
        })
    }

    fn cell<'a>(&self, table: &'a RenderNode, row: u16, col: u16) -> Option<&'a RenderNode> {
        table.children.iter().find(|node| {
            matches!(&node.node_type, RenderNodeType::TableCell(cell)
                if cell.row == row && cell.col == col)
        })
    }

    /// 표 조각 밖에 있는 본문 문단 `para` 의 첫 줄 위쪽.
    fn body_line_top(&self, para: usize) -> Option<f64> {
        let body = self
            .nodes
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))?;
        fn find(node: &RenderNode, para: usize) -> Option<f64> {
            match &node.node_type {
                RenderNodeType::Table(_) => None,
                RenderNodeType::TextLine(line)
                    if line.para_index == Some(para) && line.line_index.unwrap_or(0) == 0 =>
                {
                    Some(node.bbox.y)
                }
                _ => node.children.iter().find_map(|child| find(child, para)),
            }
        }
        find(body, para)
    }
}

/// 닫는 조각 뒤 문단의 첫 줄은 그 쪽의 저장 vpos 에 놓이고 조각과 겹치지 않는다.
fn assert_successor_on_stored_ladder(page: &Page, table_para: usize, successor: usize) {
    let fragment = page
        .table(table_para)
        .unwrap_or_else(|| panic!("문단 {table_para} 닫는 조각"));
    let bottom = fragment.bbox.y + fragment.bbox.height;
    let top = page
        .body_line_top(successor)
        .unwrap_or_else(|| panic!("문단 {successor} 첫 줄이 닫는 조각과 같은 쪽에 있어야 한다"));
    let expected = page.body_top() + stored_vpos(successor);
    assert!(
        (top - expected).abs() <= 0.5,
        "문단 {successor} 첫 줄: 실제 {top:.2}px, 저장 vpos 기준 {expected:.2}px"
    );
    assert!(
        top + 0.5 >= bottom,
        "문단 {successor} 첫 줄 {top:.2}px 이 조각 아래 {bottom:.2}px 와 겹친다"
    );
}

#[test]
fn page_count_matches_hancom_print() {
    assert_eq!(core().page_count(), 72, "한컴 2020 Print 쪽수");
}

/// 문단 633(2×1 범례 표): 39쪽 조각의 둘째 칸은 비어 있고 범례 그림은 40쪽 조각에 그린다.
#[test]
fn legend_row_leaves_an_empty_cell_and_draws_the_picture_on_the_next_page() {
    let first = page(38);
    let opening = first.table(633).expect("39쪽 범례 표 첫 조각");
    let empty = first.cell(opening, 1, 0).expect("39쪽 조각의 둘째 칸");
    assert_eq!(images_in(empty), 0, "39쪽 둘째 칸은 빈 칸이다");
    assert!(
        images_in(first.cell(opening, 0, 0).expect("첫째 칸")) >= 1,
        "도면은 39쪽 첫째 칸에 남는다"
    );
    assert!(
        opening.bbox.y + opening.bbox.height <= first.body_bottom() + 0.5,
        "첫 조각은 본문 안에서 닫힌다"
    );

    let second = page(39);
    let closing = second.table(633).expect("40쪽 범례 표 닫는 조각");
    let cell = second.cell(closing, 1, 0).expect("40쪽 조각의 범례 칸");
    assert_eq!(images_in(cell), 1, "범례 그림은 40쪽 조각에 한 번 그린다");
    let image = cell
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Image(_)))
        .expect("범례 그림");
    let top_gap = image.bbox.y - cell.bbox.y;
    let bottom_gap = cell.bbox.y + cell.bbox.height - (image.bbox.y + image.bbox.height);
    assert!(
        top_gap >= -0.5 && bottom_gap >= -0.5,
        "그림은 조각 칸 안에 있다: 위 {top_gap:.2}px, 아래 {bottom_gap:.2}px"
    );
    // 칸은 세로 가운데 정렬이다. 조각이 그림보다 크면 남는 공간을 위아래로 나눈다.
    let source_cell = table_of(633)
        .cells
        .iter()
        .find(|cell| cell.row == 1)
        .expect("범례 칸");
    let Some(Control::Picture(picture)) = source_cell.paragraphs[0].controls.first() else {
        panic!("범례 그림 컨트롤");
    };
    let margin_bottom = px(i64::from(picture.common.margin.bottom));
    assert!(
        (top_gap - bottom_gap).abs() <= margin_bottom + 2.5,
        "범례 그림은 조각 안 가운데에 놓인다: 위 {top_gap:.2}px, 아래 {bottom_gap:.2}px"
    );
    assert_successor_on_stored_ladder(&second, 633, 634);
}

/// 문단 653(2×1): 머리 행 그림이 첫 조각 프레임보다 커서 41쪽에는 빈 조각만 남고
/// 두 행의 그림은 42쪽에 그린다. 뒤 빈 문단(654~659)은 42쪽의 저장 사다리를 따른다.
#[test]
fn oversized_head_row_picture_defers_to_the_closing_fragment() {
    let first = page(40);
    let opening = first.table(653).expect("41쪽 첫 조각");
    assert_eq!(images_in(opening), 0, "41쪽 조각에는 그림이 없다");
    assert!(
        opening.bbox.y + opening.bbox.height <= first.body_bottom() + 0.5,
        "빈 조각은 본문 안에서 닫힌다"
    );

    let second = page(41);
    let closing = second.table(653).expect("42쪽 닫는 조각");
    assert_eq!(
        images_in(closing),
        2,
        "두 행의 그림은 42쪽에 한 번씩 그린다"
    );
    let head = second.cell(closing, 0, 0).expect("머리 행 칸");
    let tail = second.cell(closing, 1, 0).expect("둘째 행 칸");
    assert!(
        head.bbox.y + head.bbox.height <= tail.bbox.y + 0.5,
        "머리 행 뒤에 둘째 행이 온다"
    );
    for successor in 654..=659 {
        let top = second
            .body_line_top(successor)
            .unwrap_or_else(|| panic!("문단 {successor} 은 42쪽에 있다"));
        let expected = second.body_top() + stored_vpos(successor);
        assert!(
            (top - expected).abs() <= 0.5,
            "문단 {successor}: 실제 {top:.2}px, 저장 vpos 기준 {expected:.2}px"
        );
    }
    assert_successor_on_stored_ladder(&second, 653, 654);
}

/// 문단 663·684(1×1): 저장 표 높이가 칸 높이보다 작은 첫 조각은 빈 상자로 닫히고
/// 그림은 다음 쪽 조각에 그린다.
#[test]
fn single_row_table_splits_at_the_stored_first_frame() {
    for (table_para, first_page) in [(663usize, 41u32), (684, 43)] {
        let first = page(first_page);
        let opening = first
            .table(table_para)
            .unwrap_or_else(|| panic!("문단 {table_para} 첫 조각"));
        assert_eq!(
            images_in(opening),
            0,
            "문단 {table_para} 첫 조각에는 그림이 없다"
        );
        assert!(
            opening.bbox.y + opening.bbox.height <= first.body_bottom() + 0.5,
            "문단 {table_para} 첫 조각은 본문 안에서 닫힌다"
        );
        let second = page(first_page + 1);
        let closing = second
            .table(table_para)
            .unwrap_or_else(|| panic!("문단 {table_para} 닫는 조각"));
        assert_eq!(
            images_in(closing),
            1,
            "문단 {table_para} 그림은 닫는 조각에 한 번 그린다"
        );
        assert_successor_on_stored_ladder(&second, table_para, table_para + 1);
    }
}

/// 문단 550(2×1): 끝 행 그림은 첫 조각에 남고 36쪽에는 선언 높이의 남은 빈 상자만 온다.
#[test]
fn picture_row_keeps_the_picture_and_carries_the_declared_remainder() {
    let first = page(34);
    let opening = first.table(550).expect("35쪽 첫 조각");
    assert_eq!(images_in(opening), 2, "두 행의 그림은 35쪽에 그린다");

    let second = page(35);
    let closing = second.table(550).expect("36쪽 닫는 조각");
    assert_eq!(images_in(closing), 0, "36쪽 조각은 빈 상자다");
    let table = table_of(550);
    let declared: i64 = table.cells.iter().map(|cell| i64::from(cell.height)).sum();
    let remainder = px(declared - i64::from(table.common.height));
    assert!(
        (closing.bbox.height - remainder).abs() <= 1.0,
        "36쪽 조각 높이 {:.2}px = 선언 행 합 − 저장 표 높이 {remainder:.2}px",
        closing.bbox.height
    );
    assert_successor_on_stored_ladder(&second, 550, 551);
}

/// 문단 534(4×1): 저장 표 높이는 앞 세 행이고 끝 행은 33쪽 첫머리에 온다. 표를 가진
/// 다음 문단(535)도 같은 쪽의 저장 vpos 에서 시작한다.
#[test]
fn last_row_moves_to_the_next_page_before_a_table_successor() {
    let first = page(31);
    let opening = first.table(534).expect("32쪽 첫 조각");
    for row in 0..3 {
        assert!(
            first.cell(opening, row, 0).is_some(),
            "32쪽 조각에 행 {row} 가 있다"
        );
    }
    assert!(first.cell(opening, 3, 0).is_none(), "끝 행은 32쪽에 없다");

    let second = page(32);
    let closing = second.table(534).expect("33쪽 닫는 조각");
    assert!(second.cell(closing, 3, 0).is_some(), "끝 행은 33쪽에 있다");
    assert_eq!(lines_in(closing), 1, "끝 행 글은 한 번만 그린다");
    let next = second.table(535).expect("문단 535 표는 33쪽에 있다");
    let next_table = table_of(535);
    let expected = second.body_top()
        + stored_vpos(535)
        + px(i64::from(next_table.common.vertical_offset as i32))
        + px(i64::from(next_table.outer_margin_top));
    assert!(
        (next.bbox.y - expected).abs() <= 0.5,
        "문단 535 표 위: 실제 {:.2}px, 저장 vpos 기준 {expected:.2}px",
        next.bbox.y
    );
    assert!(
        next.bbox.y + 0.5 >= closing.bbox.y + closing.bbox.height,
        "문단 535 표는 닫는 조각 아래에 있다"
    );
}

/// 문단 18: 빈 호스트 줄은 1쪽에 있고 표만 2쪽으로 넘어간다. 그 문단에서 시작하는
/// 꼬리말 로고는 호스트 줄이 있는 1쪽부터 그린다.
#[test]
fn footer_starts_on_the_page_of_the_deferred_table_host_line() {
    let first = page(0);
    assert!(first.table(18).is_none(), "문단 18 표는 1쪽에 없다");
    let footer_images = |page: &Page| {
        page.nodes
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::Footer))
            .map(images_in)
            .sum::<usize>()
    };
    assert_eq!(footer_images(&first), 1, "1쪽 꼬리말에 로고가 있다");
    let second = page(1);
    assert!(second.table(18).is_some(), "문단 18 표는 2쪽에 있다");
    assert_eq!(footer_images(&second), 1, "2쪽 꼬리말에 로고가 있다");
}

/// 꼬리말 로고는 문단 기준 자리차지 그림이고 세로 오프셋이 음수(-1146HU)다. 꼬리말 첫 줄의
/// 저장 vpos(1410)가 그림 높이(1410)와 같으므로 한/글은 그림을 문단 원점에 두고 빈 줄을 그
/// 아래에 놓았다. 쪽 번호 줄(저장 vpos 2762)은 로고 위끝에서 그만큼 아래에 있다.
#[test]
fn footer_logo_sits_at_the_paragraph_origin_above_its_stored_lines() {
    let footer = core().document().sections[0].paragraphs[18]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Footer(footer) => Some(footer),
            _ => None,
        })
        .expect("문단 18 꼬리말");
    let picture_height = footer.paragraphs[0]
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Picture(picture) => Some(i64::from(picture.common.height)),
            _ => None,
        })
        .expect("꼬리말 로고");
    let first_line = i64::from(footer.paragraphs[0].line_segs[0].vertical_pos);
    let number_line = i64::from(footer.paragraphs[1].line_segs[0].vertical_pos);
    assert_eq!(
        first_line, picture_height,
        "저장 첫 줄은 그림 높이만큼 밀려 있다"
    );

    for index in [0, 1, 39] {
        let page = page(index);
        let mut inside = Vec::new();
        for node in page
            .nodes
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::Footer))
        {
            flatten(node, &mut inside);
        }
        let logo_top = inside
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Image(_)))
            .map(|node| node.bbox.y)
            .unwrap_or_else(|| panic!("{}쪽 꼬리말 로고", index + 1));
        let number_top = inside
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
            .map(|node| node.bbox.y)
            .fold(f64::MIN, f64::max);
        let gap = number_top - logo_top;
        assert!(
            (gap - px(number_line)).abs() <= 1.0,
            "{}쪽: 쪽 번호 줄은 로고 위끝에서 저장 vpos {}HU({:.2}px) 아래다 (실제 {gap:.2}px)",
            index + 1,
            number_line,
            px(number_line),
        );
    }
}

/// 반례: 새마을 ODA 보고서 95~96쪽 문단 939 의 표도 다음 쪽 첫 항목이고 host 저장 줄이 앞
/// 문단보다 크지만(62357 > 24000), 앞 줄을 잇지 않고(24000 + 1100 + 900 ≠ 62357) 다음 쪽
/// 표 아래에 놓인 줄이다. 한/글 2020 Print 의 95쪽 꼬리말은 앞 장(제3장) 것이다.
#[test]
fn footer_stays_with_the_previous_chapter_when_the_host_line_follows_the_table() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(COUNTER_SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes)
        .unwrap_or_else(|e| panic!("parse {COUNTER_SAMPLE}: {e:?}"));
    let footer_text = |index: u32| -> String {
        let tree = core
            .build_page_render_tree(index)
            .unwrap_or_else(|e| panic!("{}쪽 렌더 트리: {e:?}", index + 1));
        let mut nodes = Vec::new();
        flatten(&tree.root, &mut nodes);
        let mut inside = Vec::new();
        for node in nodes
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::Footer))
        {
            flatten(node, &mut inside);
        }
        inside
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                _ => None,
            })
            .collect::<String>()
            .replace(' ', "")
    };
    let before = footer_text(94);
    assert!(
        before.contains("제3장") && !before.contains("제4장"),
        "95쪽 꼬리말은 제3장이다: {before:?}"
    );
    let after = footer_text(96);
    assert!(
        after.contains("제4장"),
        "97쪽 꼬리말은 제4장이다: {after:?}"
    );
}

/// 문단 1246(193×4): 70쪽 끝 행 180 에서 닫히는 병합 칸(행 174~180, 한 줄 문단 14개)의
/// 14번째 줄이 쪽 끝에 들지 않는다. 끝 행은 13번째 줄 + 아래 안 여백에서 닫히고 남은
/// 한 줄은 71쪽 첫머리의 줄 높이 + 위아래 안 여백 띠로 이어진다.
#[test]
fn ending_span_cell_closes_at_the_last_fitting_line() {
    let table = table_of(1246);
    let source = table
        .cells
        .iter()
        .find(|cell| cell.row == 174 && cell.col == 0)
        .expect("행 174 병합 칸");
    assert_eq!((source.row_span, source.paragraphs.len()), (7, 14));
    let padding = source.effective_padding(&table.padding);
    let pads = px(i64::from(padding.top)) + px(i64::from(padding.bottom));
    let line = px(i64::from(source.paragraphs[13].line_segs[0].line_height));

    let first = page(69);
    let opening = first.table(1246).expect("70쪽 조각");
    let span = first.cell(opening, 174, 0).expect("70쪽 병합 칸");
    assert_eq!(lines_in(span), 13, "70쪽에는 13줄이 들어간다");
    let last_line_bottom = span
        .children
        .iter()
        .flat_map(|node| {
            let mut all = Vec::new();
            flatten(node, &mut all);
            all
        })
        .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
        .map(|node| node.bbox.y + node.bbox.height)
        .fold(f64::MIN, f64::max);
    let span_bottom = span.bbox.y + span.bbox.height;
    assert!(
        (span_bottom - last_line_bottom - px(i64::from(padding.bottom))).abs() <= 0.5,
        "병합 칸은 마지막 줄 {last_line_bottom:.2}px + 아래 안 여백에서 닫힌다: {span_bottom:.2}px"
    );
    let end_row = first.cell(opening, 180, 3).expect("70쪽 끝 행 칸");
    assert!(
        (end_row.bbox.y + end_row.bbox.height - span_bottom).abs() <= 0.5,
        "끝 행과 병합 칸은 같은 선에서 닫힌다"
    );
    assert!(
        (opening.bbox.y + opening.bbox.height - span_bottom).abs() <= 0.5
            && span_bottom < first.body_bottom() - 1.0,
        "조각은 쪽 끝이 아니라 줄 경계에서 닫힌다"
    );

    let second = page(70);
    let closing = second.table(1246).expect("71쪽 조각");
    let carried = second
        .cell(closing, 174, 0)
        .expect("71쪽 병합 칸의 남은 줄");
    assert_eq!(lines_in(carried), 1, "71쪽에는 남은 한 줄만 온다");
    assert!(
        (carried.bbox.height - (line + pads)).abs() <= 0.5,
        "남은 띠 {:.2}px = 줄 높이 + 위아래 안 여백 {:.2}px",
        carried.bbox.height,
        line + pads
    );
    assert!(
        (carried.bbox.y - closing.bbox.y).abs() <= 0.5,
        "남은 줄은 71쪽 조각 첫머리에 있다"
    );
    let next_row = second.cell(closing, 181, 3).expect("71쪽 행 181");
    assert!(
        (next_row.bbox.y - (carried.bbox.y + carried.bbox.height)).abs() <= 0.5,
        "행 181 은 남은 띠 바로 아래에서 시작한다"
    );
}

/// 바탕 글머리 기호의 전진폭. 한컴 2020 Print(Batang·Haansoft Batang 임베드, 11pt):
/// 13쪽 `▪`(U+25AA)는 0.375em, 14쪽 `∎`(U+220E)는 한컴바탕 공급 1em 이다.
#[test]
fn batang_bullet_symbols_use_the_printed_advance() {
    let run_width = |page_index: u32, symbol: char| -> (f64, f64) {
        let page = page(page_index);
        let run = page
            .nodes
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run)
                    if run.text.starts_with(symbol))
            })
            .unwrap_or_else(|| panic!("{}쪽 {symbol} 글줄", page_index + 1));
        let RenderNodeType::TextRun(text) = &run.node_type else {
            unreachable!()
        };
        // 기호 뒤에 공백이 붙은 런은 공백 0.5em 을 뺀다.
        let trailing_space = text.text.chars().skip(1).filter(|ch| *ch == ' ').count() as f64;
        assert!(
            text.text.chars().skip(1).all(|ch| ch == ' '),
            "기호 런은 기호와 공백만 가진다: {:?}",
            text.text
        );
        (
            run.bbox.width - trailing_space * text.style.font_size * 0.5,
            text.style.font_size,
        )
    };
    let (square, size) = run_width(12, '\u{25AA}');
    assert!(
        (square - size * 384.0 / 1024.0).abs() <= 0.1,
        "▪ 전진 {square:.2}px = 0.375em({:.2}px)",
        size * 0.375
    );
    let (tombstone, size) = run_width(13, '\u{220E}');
    assert!(
        (tombstone - size).abs() <= 0.1,
        "∎ 전진 {tombstone:.2}px = 1em({size:.2}px)"
    );
}
