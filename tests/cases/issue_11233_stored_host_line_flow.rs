//! 관계형(글의 쪽 소속과 순서, 줄·행 높이, 상자 안 포함)과 고정형(98% 이상인 쪽의 표 위·아래 ±2px).
//! 주석 갱신: 2026-12-31 19:29 KST
//!
//! 측정일 2026-12-31, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 85d19f9d92 위의 #11239(f087862b92) Native 다.
//! 전체 427쪽으로 한컴과 같다.
//!
//! - `samples/issue11233/employment_leap_package_report.hwp`
//!   ↔ `pdf/issue11233/employment_leap_package_report-2020.pdf`:
//!   수정 전 / Native / fresh WASM
//!   4쪽 97.44/100.00/100.00, 6쪽 97.44/100.00/100.00, 8쪽 97.30/100.00/100.00,
//!   97쪽 76.63/100.00/99.99, 100쪽 96.30/100.00/100.00, 101쪽 100.00/100.00/100.00,
//!   102쪽 100.00/100.00/100.00, 247쪽 90.16/100.00/100.00, 248쪽 70.57/100.00/100.00,
//!   249쪽 70.24/100.00/100.00, 250쪽 71.41/100.00/100.00, 251쪽 69.16/100.00/100.00,
//!   252쪽 64.86/100.00/100.00, 266쪽 73.81/99.99/99.96, 267쪽 71.34/100.00/99.97,
//!   277쪽 79.66/79.67/79.57.
//!   전쪽 최저는 277쪽이고, 이 쪽은 문서 글꼴 「-윤고딕140」이 없어 생긴 글꼴 차이다.
//!   277쪽을 뺀 전쪽 최저 64.86/99.16/99.18. 아래 검사는 277쪽을 쓰지 않는다.
//!
//! 증거: `mydocs/pr/assets/issue_11233/{devel,native,wasm}/employment_leap_package_report_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use std::sync::OnceLock;

fn report() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    BYTES.get_or_init(|| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue11233/employment_leap_package_report.hwp");
        std::fs::read(path).expect("원본 읽기")
    })
}

fn load() -> DocumentCore {
    DocumentCore::from_bytes(report()).expect("문서 열기")
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

fn page_root(core: &DocumentCore, page: u32) -> RenderNode {
    core.build_page_render_tree(page - 1)
        .expect("렌더 트리")
        .root
}

/// 본문의 글을 그린 순서대로 이은 것. 공백은 뺀다.
fn body_text(root: &RenderNode) -> String {
    let mut text = String::new();
    let body = root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("본문");
    walk(body, &mut |node| {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            text.extend(run.text.chars().filter(|c| !c.is_whitespace()));
        }
    });
    text
}

/// 쪽에 놓인 바깥 표의 (위, 아래). 표 안의 표는 뺀다.
fn outer_tables(node: &RenderNode, out: &mut Vec<(f64, f64)>) {
    if matches!(node.node_type, RenderNodeType::Table(_)) {
        out.push((node.bbox.y, node.bbox.y + node.bbox.height));
        return;
    }
    for child in &node.children {
        outer_tables(child, out);
    }
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 2.0,
        "{what}: {actual:.2}, 한컴 {expected:.2}"
    );
}

/// 쪽마다 마지막 글은 한컴 인쇄본의 그 쪽 마지막 글과 같다. 나뉜 표 뒤의 줄 하나를 빼면
/// 247쪽 표 조각이 두 행 더 담아 251쪽까지 밀리고, 이어받은 행의 안 여백을 빼면 101쪽이
/// 다음 쪽의 줄을 먼저 담는다.
#[test]
fn table_fragments_end_on_the_hancom_line() {
    let core = load();
    for (page, tail) in [
        (101, "(자체평가및모니터링시스●●●"),
        (247, "-시범운영담당자의시범운영목적,내용,방법인지여부●"),
        (248, "기업진단,요구파악,적절서비스대응등)●"),
        (249, "성과-사업운영의성과"),
        (250, "-기업참여자요구충족(문제개선도)"),
        (251, "인력구성의적정성(시설및예산사용포함)●"),
    ] {
        let text = body_text(&page_root(&core, page));
        assert!(
            text.ends_with(tail),
            "{page}쪽 끝: {}",
            text.chars()
                .rev()
                .take(40)
                .collect::<Vec<_>>()
                .iter()
                .rev()
                .collect::<String>()
        );
    }
    let next = body_text(&page_root(&core, 102));
    assert!(
        next.contains("템구축)"),
        "101쪽 행의 끝 줄은 102쪽에 놓인다"
    );
}

/// 저장 줄이 표 아래에 있는 앵커 문단은 다음 표와의 사이에 줄 하나(1100+880HU)를 남긴다.
#[test]
fn a_stored_anchor_line_below_its_table_separates_the_next_table() {
    let root = page_root(&load(), 97);
    let mut tables = Vec::new();
    outer_tables(&root, &mut tables);
    let [first, second] = tables[..] else {
        panic!("97쪽 표 {tables:?}");
    };
    let line = 1980.0 * 96.0 / 7200.0;
    assert!(
        second.0 - first.1 >= line,
        "표 사이 {:.2} < 줄 {line:.2}",
        second.0 - first.1
    );
    assert_near(second.0, 291.62, "97쪽 둘째 표 위");
}

/// 앞 쪽 끝 행은 글줄이 선언 높이를 넘긴 자리에서 닫히고, 이어받은 행은 빈 줄 하나에
/// 위아래 안 여백을 둔 높이다.
#[test]
fn a_split_row_closes_at_its_lines_and_resumes_with_padding() {
    let core = load();
    let mut tables = Vec::new();
    outer_tables(&page_root(&core, 100), &mut tables);
    assert_near(tables[0].1, 652.38, "100쪽 표 아래");

    let mut rows = Vec::new();
    walk(&page_root(&core, 101), &mut |node| {
        if let RenderNodeType::TableCell(cell) = &node.node_type {
            if cell.row == 9 && cell.row_span == 1 {
                rows.push(node.bbox.height);
            }
        }
    });
    assert!(!rows.is_empty(), "101쪽 9행");
    let resumed = 1282.0 * 96.0 / 7200.0;
    for height in rows {
        assert!(
            (height - resumed).abs() <= 0.5,
            "이어받은 행 높이 {height:.2}, 줄 1000HU + 안 여백 282HU = {resumed:.2}"
        );
    }
}

/// 표에 맞춰 늘어난 글상자는 저장된 늘어난 높이로 그리고, 표는 상자 안에 놓인다.
#[test]
fn a_grown_text_box_keeps_its_stored_height_around_the_table() {
    let core = load();
    for (page, box_bottom, table_top) in [(266, 955.0, 567.0), (267, 885.0, 591.12)] {
        let root = page_root(&core, page);
        let shape = root
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Rectangle(_)))
            .expect("글상자");
        let bottom = shape.bbox.y + shape.bbox.height;
        let mut tables = Vec::new();
        outer_tables(shape, &mut tables);
        let [table] = tables[..] else {
            panic!("{page}쪽 표 {tables:?}");
        };
        assert!(
            table.0 > shape.bbox.y && table.1 < bottom,
            "{page}쪽 표가 상자 안"
        );
        assert_near(bottom, box_bottom, "글상자 아래");
        assert_near(table.0, table_top, "글상자 안 표 위");
    }
}

/// 글자모양을 지정하지 않은 쪽 번호는 한컴 기본 글꼴인 한컴 바탕으로 그린다.
#[test]
fn an_unstyled_page_number_uses_the_hancom_default_face() {
    let root = page_root(&load(), 101);
    let mut faces = Vec::new();
    walk(&root, &mut |node| {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text.contains("91") {
                faces.push(run.style.font_family.clone());
            }
        }
    });
    assert_eq!(faces, ["Haansoft Batang"], "쪽 번호 글꼴");
}
