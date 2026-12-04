//! [#8481] 관계형 회귀 — 자리차지 표의 빈 host 줄·뒤 문단·이어받는 행이 저장 사다리가 증언하는
//! 상자 그대로 놓인다(용지 기준 표 띠 아래 host 줄, 표 뒤 문단의 앞 간격, 쪽을 닫는 host 의 바깥
//! 위 여백, 문단 경계에서 갈린 행의 선언 잔여).
//!
//! 주석 갱신: 2026-12-04 15:15 KST, 새 파일.
//!
//! 입력: `samples/issue8481/1613000-202500122_urban_mixed_use_report.hwp` — 공개 정책연구 보고서
//! 「도심 내 공공 및 민간 복합사업의 개발 특성에 따른 제도개선 방안 연구」(HWP 5.x 저장, 원본 그대로).
//! - 11쪽(구역 0 문단 131): 글자 없는 host, 용지 기준 자리차지 표(높이 12974HU). 표 띠 아래끝은
//!   본문 위에서 2486HU 이고 host 저장 줄 vpos 2486(lh 1000, ls 600), 뒤 문단 132 줄 vpos 4086.
//! - 81쪽(구역 1 문단 647): 글자 없는 host, 문단 기준 자리차지 표(바깥 위·아래 141HU). host 저장 줄
//!   34897(lh 1100, ls 1100), 뒤 문단 648(앞 간격 1250HU) 줄 38347 = 34897 + 2200 + 1250.
//! - 79쪽(구역 1 문단 635): 캡션 문단 634 줄 0(lh 1100, ls 1100) 뒤 문단 기준 자리차지 표(높이 41652,
//!   바깥 위·아래 141). host 저장 줄 44134 = 2200 + 141 + 41652 + 141, 뒤 문단 636 은 쪽 나눔(줄 1450).
//! - 137·138쪽(구역 4 문단 237): 3×1 RowBreak 표, Common 높이 17593HU(첫 쪽 조각), 행 0 칸 선언
//!   29138HU. 칸 저장 줄은 문단 4 뒤(9줄, 전진 17010 + 안여백 282)에서 vpos 0 으로 되감긴다.
//!
//! 독립 기준: `pdf/issue8481/1613000-202500122_urban_mixed_use_report-2024.pdf` — 원격 한/글 2024
//! 13.0.0.4225 Print → Hancom PDF, 145쪽. 96dpi 괘선·기준선 판독:
//! - 79쪽 표 위 괘선 170.9px = 캡션 줄 끝 169.1 + 바깥 위 1.88.
//! - 138쪽 행 0 괘선 143.5 → 297.3(153.8px = (29138 − 17593)HU), 137쪽 조각 696.7 → 931.0(234.3px).
//! - 81쪽 소제목 줄 위끝 651.1px, 11쪽 본문 첫 줄은 표 띠 아래끝 + 1600HU.
//!
//! 측정: 2026-12-04, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), 전체 145쪽 = PDF 145쪽.
//! - 대상 쪽 Native: 11쪽 100.00, 79쪽 99.99, 81쪽 99.99, 137쪽 99.89, 138쪽 100.00.
//! - 대상 쪽 fresh WASM: 11쪽 99.95, 79쪽 99.95, 81쪽 99.98, 137쪽 99.87, 138쪽 99.35.
//! - 수정 전(devel a4837e45c2) Native: 11쪽 15.30, 79쪽 97.96, 81쪽 95.80, 138쪽 35.74.
//! - 전쪽 최저: Native 97.77(1쪽), fresh WASM 97.27(122쪽). 98% 미만은 Native 1·3쪽, fresh WASM
//!   1·122쪽뿐이며 배치는 같고 공급하지 못한 글꼴(휴먼명조·Times New Roman·HY견고딕)의 대체
//!   차이만 남는다. 이 쪽들은 검사 대상이 아니다.
//! - 증거: `mydocs/pr/assets/issue_8481/{native,native_base,wasm}/1613000-202500122_urban_mixed_use_report_silhouette.tsv`,
//!   대표 PNG `mydocs/pr/assets/issue_8481/review/1613000-202500122_urban_mixed_use_report_*`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue8481/1613000-202500122_urban_mixed_use_report.hwp";
const HANCOM_PAGES: u32 = 145;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

fn nodes(core: &DocumentCore, page: u32) -> Vec<RenderNode> {
    fn walk(node: &RenderNode, out: &mut Vec<RenderNode>) {
        out.push(node.clone());
        for child in &node.children {
            walk(child, out);
        }
    }
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut out = Vec::new();
    walk(&tree.root, &mut out);
    out
}

/// 쪽 `page`(0-기준)의 본문 문단 `(section, para)` 첫 줄 (위, 아래).
fn first_line(nodes: &[RenderNode], section: usize, para: usize) -> (f64, f64) {
    nodes
        .iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line)
                if line.section_index == Some(section)
                    && line.para_index == Some(para)
                    && line.line_index.unwrap_or(0) == 0 =>
            {
                Some((node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("문단 {section}.{para} 첫 줄"))
}

/// 본문 표 `(section, para)` 의 노드.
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

/// 표 노드에서 행 `row` 칸의 (위, 아래).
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

#[test]
fn page_count_matches_hancom_print() {
    assert_eq!(core().page_count(), HANCOM_PAGES, "한/글 2024 Print 쪽수");
}

/// 11쪽: 용지 기준 자리차지 표 띠 아래로 밀린 빈 host 줄은 자기 줄(lh 1000 + ls 600)만큼 전진한다.
/// 뒤 문단 첫 줄 = 표 아래 괘선 + 바깥 아래 여백 + host 줄 전진.
#[test]
fn paper_band_pushed_empty_host_advances_its_own_line() {
    let core = core();
    let nodes = nodes(&core, 10);
    let band = table(&nodes, 0, 131);
    let band_bottom = band.bbox.y + band.bbox.height;
    let (next_top, _) = first_line(&nodes, 0, 132);
    let (after_top, _) = first_line(&nodes, 0, 133);
    assert!(
        next_top + 0.5 >= band_bottom + hu(1600.0),
        "뒤 문단 줄 {next_top:.2} 은 표 아래끝 {band_bottom:.2} 에서 host 줄 1600HU 뒤다"
    );
    assert!(
        next_top <= band_bottom + hu(1600.0) + hu(600.0),
        "뒤 문단 줄 {next_top:.2} 이 표 띠 {band_bottom:.2} 에서 host 줄보다 멀리 가지 않는다"
    );
    assert!(
        (after_top - next_top - hu(6386.0 - 4086.0)).abs() <= 1.0,
        "뒤 줄 간격 {:.2} = 저장 사다리 2300HU",
        after_top - next_top
    );
}

/// 81쪽: 표 뒤 소제목은 host 줄(2200HU)과 자기 앞 간격(1250HU)을 모두 지난 자리에서 시작한다.
#[test]
fn successor_after_host_line_keeps_its_spacing_before() {
    let core = core();
    let nodes = nodes(&core, 80);
    let host_table = table(&nodes, 1, 647);
    let table_bottom = host_table.bbox.y + host_table.bbox.height;
    let (heading_top, _) = first_line(&nodes, 1, 648);
    let expected = table_bottom + hu(141.0) + hu(2200.0) + hu(1250.0);
    assert!(
        (heading_top - expected).abs() <= 1.0,
        "소제목 줄 {heading_top:.2} = 표 아래끝 + 바깥 아래 + host 줄 + 앞 간격 {expected:.2}"
    );
    let (body_top, _) = first_line(&nodes, 1, 649);
    assert!(
        (body_top - heading_top - hu(42619.0 - 38347.0)).abs() <= 1.0,
        "소제목 뒤 본문 간격 {:.2} = 저장 사다리 4272HU",
        body_top - heading_top
    );
}

/// 79쪽: 쪽을 닫는 host 의 표는 캡션 줄 끝(줄 전진 2200HU) 아래 바깥 위 여백 141HU 에서 시작한다.
#[test]
fn page_closing_host_table_keeps_outer_top_margin() {
    let core = core();
    let nodes = nodes(&core, 78);
    let (caption_top, _) = first_line(&nodes, 1, 634);
    let host_table = table(&nodes, 1, 635);
    let expected = caption_top + hu(2200.0) + hu(141.0);
    assert!(
        (host_table.bbox.y - expected).abs() <= 0.75,
        "표 위 괘선 {:.2} = 캡션 줄 끝 + 바깥 위 여백 {expected:.2}",
        host_table.bbox.y
    );
    assert!(
        core.extract_page_text_native(78)
            .expect("쪽 글")
            .contains("그러하지 아니하다"),
        "표 끝 문장이 79쪽에 남는다"
    );
}

/// 137·138쪽: 문단 경계에서 갈린 행 0 의 이어받는 조각은 칸 선언(29138HU)에서 첫 쪽 Common 상자
/// (17593HU)를 뺀 높이다. 남은 내용 높이(10782HU)로 줄지 않는다.
#[test]
fn row_split_at_paragraph_boundary_carries_declared_remainder() {
    let core = core();
    let first = nodes(&core, 136);
    let second = nodes(&core, 137);
    let (first_top, first_bottom) = row_box(table(&first, 4, 237), 0);
    let (second_top, second_bottom) = row_box(table(&second, 4, 237), 0);
    let carried = second_bottom - second_top;
    assert!(
        (carried - hu(29138.0 - 17593.0)).abs() <= 1.0,
        "이어받은 행 0 높이 {carried:.2} = (칸 선언 − 첫 조각 Common) {:.2}",
        hu(29138.0 - 17593.0)
    );
    assert!(
        ((first_bottom - first_top) + carried - hu(29138.0)).abs() <= 1.0,
        "두 조각 합 {:.2} = 칸 선언 {:.2}",
        (first_bottom - first_top) + carried,
        hu(29138.0)
    );
    let (_, row1_bottom) = row_box(table(&second, 4, 237), 1);
    let (_, row2_bottom) = row_box(table(&second, 4, 237), 2);
    assert!(
        second_bottom < row1_bottom && row1_bottom < row2_bottom,
        "행 1·2 가 이어받은 행 0 아래에 순서대로 놓인다"
    );
    assert!(
        core.extract_page_text_native(137)
            .expect("쪽 글")
            .contains("제7조(과세자료의 제출방법 등)"),
        "행 2 가 138쪽에 남는다"
    );
}
