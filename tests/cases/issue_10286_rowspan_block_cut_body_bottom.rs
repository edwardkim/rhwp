//! 관계형: #10286 행 묶음(rowspan) 컷의 쪽 예산·끝 행 잔여·쪽 끝 닫기를 표 조각과 본문 영역, 쪽 사이 내용 소유 관계로,
//! 글머리표 U+2023 은 뒤 글자까지의 전진으로 검사한다.
//! 주석 갱신: 2026-12-15 04:40 KST (새 파일, 측정 2026-12-15).
//! 고정형: 전체 쪽수 24(한컴 2020 Print 24쪽)와 1쪽 글머리표 전진 6.24px(±0.30px, 독립 Print 4.68pt).
//! 1쪽은 Native 99.88%, fresh WASM 99.92% 이고 독립 PDF 글자 원점을 직접 읽었다.
//! 측정: scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96, 색상 경계 보정 전 2px raw.
//! 원본 samples/issue10286/civil_petition_standard_table.hwp (HWP 5.1.0.1, 한컴오피스 2018 저장),
//! 독립 기준 pdf/issue10286/civil_petition_standard_table-2020.pdf (Hwp 2020 11.0.0.9172, Hancom PDF 한 쪽씩).
//! Native: 1쪽 99.88, 8쪽 99.79, 9쪽 99.60, 19쪽 99.50, 20쪽 99.56, 22쪽 99.54, 23쪽 99.81, 전 24쪽 최저 99.33(15쪽).
//! fresh WASM: 1쪽 99.92, 8쪽 99.89, 9쪽 99.79, 19쪽 99.67, 20쪽 99.68, 22쪽 99.52, 23쪽 99.86, 전 24쪽 최저 99.52(22쪽).
//! 수정 전(devel fb0b80dd14) Native: 1쪽 95.22, 8쪽 96.22, 9쪽 61.10, 19쪽 97.07, 23쪽 62.34.
//! 증적: mydocs/pr/assets/issue_10286/.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10286/civil_petition_standard_table.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("민원처리기준표 원본"))
        .expect("원본 HWP 읽기");
    assert_eq!(core.page_count(), 24, "독립 Print 전체 쪽수");
    core
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    if node.visible && !node.editor_only {
        out.push(node);
        for child in &node.children {
            walk(child, out);
        }
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn table(root: &RenderNode, para: usize) -> &RenderNode {
    let selected: Vec<_> = nodes(root)
        .into_iter()
        .filter(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.section_index == Some(0)
                    && table.para_index == Some(para) && table.control_index == Some(0))
        })
        .collect();
    assert_eq!(selected.len(), 1, "문단 {para} 표 조각의 단일 소유");
    selected[0]
}

fn body(root: &RenderNode) -> &RenderNode {
    nodes(root)
        .into_iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .expect("본문 영역")
}

fn text(root: &RenderNode) -> String {
    nodes(root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) => Some(run.text.as_str()),
            _ => None,
        })
        .filter(|value| !value.chars().all(|c| c.is_whitespace() || c.is_control()))
        .collect::<Vec<_>>()
        .join("")
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect()
}

fn cells(table: &RenderNode, row: u16, col: u16) -> Vec<&RenderNode> {
    table
        .children
        .iter()
        .filter(|node| {
            matches!(&node.node_type, RenderNodeType::TableCell(cell)
                if cell.row == row && cell.col == col)
        })
        .collect()
}

fn bottom(node: &RenderNode) -> f64 {
    node.bbox.y + node.bbox.height
}

/// 18×5 표(문단 41) 행 묶음 14..16 을 자른 8쪽 조각은 본문 아래끝을 넘지 않는다.
/// 수정 전에는 셋째 행 칸의 컷이 행 시작 위치를 무시해 조각이 약 200px 넘었다.
#[test]
fn block_cut_fragment_stays_inside_the_body() {
    let core = load();
    let tree = core.build_page_render_tree(7).unwrap();
    let fragment = table(&tree.root, 41);
    let body = body(&tree.root);
    assert!(
        bottom(fragment) <= bottom(body) + 1.0,
        "8쪽 표 조각 아래끝={}, 본문 아래끝={}",
        bottom(fragment),
        bottom(body)
    );
    for node in nodes(fragment) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            assert!(
                bottom(node) <= bottom(body) + 1.0,
                "8쪽 표 안 줄이 본문 밖: {} > {}",
                bottom(node),
                bottom(body)
            );
        }
    }
}

/// 한컴은 행 16 의 「변경」 칸을 8쪽에서 11줄만 싣고 나머지를 9쪽으로 넘긴다.
/// 수정 전에는 그 칸이 8쪽에서 전부 소비되어 9쪽 조각의 같은 칸이 비었다.
#[test]
fn cut_cell_content_continues_on_the_next_page() {
    let core = load();
    let page8 = core.build_page_render_tree(7).unwrap();
    let page9 = core.build_page_render_tree(8).unwrap();
    let before: String = cells(table(&page8.root, 41), 16, 4)
        .into_iter()
        .map(text)
        .collect();
    let after: String = cells(table(&page9.root, 41), 16, 4)
        .into_iter()
        .map(text)
        .collect();
    assert!(
        before.ends_with("서류(해당하는경우에만"),
        "8쪽 「변경」 칸의 끝: {before}"
    );
    assert!(
        after.starts_with("제출합니다)1부"),
        "9쪽 「변경」 칸의 시작: {after}"
    );
    assert!(
        after.ends_with("수급자격증1부"),
        "9쪽 「변경」 칸의 끝: {after}"
    );
    let Control::Table(source) = &core.document().sections[0].paragraphs[41].controls[0] else {
        panic!("원본 표");
    };
    let cell = source
        .cells
        .iter()
        .find(|cell| cell.row == 16 && cell.col == 4)
        .expect("원본 칸");
    let whole: String = cell
        .paragraphs
        .iter()
        .map(|para| para.text.as_str())
        .collect::<String>()
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect();
    // 그린 글에는 문단 번호 「1.」이 더해진다. 머리 줄 뒤의 원본 내용은 그대로 한 번 나온다.
    let painted = format!("{before}{after}");
    let heading = "<민원인제출서류>";
    let source_body = whole.strip_prefix(heading).expect("원본 칸의 머리 줄");
    assert_eq!(
        painted
            .strip_prefix(heading)
            .and_then(|rest| rest.strip_prefix("1.")),
        Some(source_body),
        "두 조각이 원본 칸 내용을 한 번씩 소유"
    );
}

/// 4×5 표(문단 66) 행 묶음 1..2 의 끝 행은 22쪽에서 잘린 뒤 23쪽에서 남은 선언 상자를 유지한다.
/// 병합 칸 선언(55875HU)에서 행 1 선언(23708HU)을 뺀 행 2 상자가 두 쪽 조각의 합이다.
/// 수정 전에는 23쪽 조각이 남은 내용 높이(약 113px)만 가져 뒤 행이 135px 위로 올라왔다.
#[test]
fn block_end_row_keeps_its_declared_remainder_on_the_next_page() {
    let core = load();
    let Control::Table(source) = &core.document().sections[0].paragraphs[66].controls[0] else {
        panic!("원본 표");
    };
    let span = source
        .cells
        .iter()
        .find(|cell| cell.row == 1 && cell.col == 0)
        .expect("병합 칸");
    let first = source
        .cells
        .iter()
        .find(|cell| cell.row == 1 && cell.col == 3)
        .expect("행 1 칸");
    assert_eq!(span.row_span, 2);
    let planned = f64::from(span.height - first.height) / 75.0;
    let page22 = core.build_page_render_tree(21).unwrap();
    let page23 = core.build_page_render_tree(22).unwrap();
    let opening = cells(table(&page22.root, 66), 2, 3);
    let closing = cells(table(&page23.root, 66), 2, 3);
    assert_eq!(
        (opening.len(), closing.len()),
        (1, 1),
        "행 2 칸의 쪽별 조각"
    );
    let total = opening[0].bbox.height + closing[0].bbox.height;
    assert!(
        (total - planned).abs() <= 1.0,
        "행 2 두 조각의 합={total}, 원본 선언 상자={planned}"
    );
    let next = cells(table(&page23.root, 66), 3, 3);
    assert_eq!(next.len(), 1, "23쪽 행 3 칸");
    assert!(
        (next[0].bbox.y - bottom(closing[0])).abs() <= 0.5,
        "행 3 은 행 2 상자 바로 아래에서 시작"
    );
    assert!(text(next[0]).starts_with("<민원인제출서류>"));
}

/// 잘려 넘어온 행 묶음으로 시작해 다른 묶음의 컷으로 끝나는 조각(23×5 표, 문단 63)은
/// 본문 아래끝 종료선에서 닫힌다. 수정 전에는 19·20쪽 조각이 내용 끝에서 닫혀 10~19px 짧았다.
/// 반례: 같은 표의 18쪽 조각은 일반 행으로 시작하며 수정 전에도 같은 종료선에서 닫혔다.
#[test]
fn block_started_fragment_closes_at_the_page_frame() {
    let core = load();
    let closing_line = |page: u32| {
        let tree = core.build_page_render_tree(page).unwrap();
        bottom(table(&tree.root, 63))
    };
    let control = closing_line(17);
    for page in [18, 19] {
        let actual = closing_line(page);
        assert!(
            (actual - control).abs() <= 0.5,
            "{}쪽 조각 아래끝={actual}, 18쪽 조각 아래끝={control}",
            page + 1
        );
    }
}

/// 한컴오피스 2018(10.x) 저장본의 기호 슬롯 한양신명조 U+2023 은 한컴 2020 Print 에서
/// 한컴바탕 프로그램 폭으로 전진한다. 1쪽 첫 글머리표(11pt, 장평 92%)에서 뒤 한글 원점까지
/// 독립 Print 는 4.68pt(6.24px)다. 수정 전에는 전각 13.49px 였다.
#[test]
fn office_2018_triangle_bullet_uses_the_batang_advance() {
    let core = load();
    let tree = core.build_page_render_tree(0).unwrap();
    let runs: Vec<_> = nodes(&tree.root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) => Some((run.text.as_str(), node.bbox.x, node.bbox.y)),
            _ => None,
        })
        .collect();
    let advance = runs
        .windows(2)
        .find_map(|pair| {
            let (bullet, x, y) = pair[0];
            let (following, following_x, following_y) = pair[1];
            (bullet == "‣" && following.starts_with("제대군인") && (following_y - y).abs() < 0.1)
                .then_some(following_x - x)
        })
        .expect("1쪽 첫 글머리표와 뒤 글자");
    assert!(
        (advance - 6.24).abs() <= 0.30,
        "글머리표 전진={advance:.2}px, 독립 Print=6.24px"
    );
}
