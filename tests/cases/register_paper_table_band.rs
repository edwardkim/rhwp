//! 관계형·고정형 회귀. 한컴 2022 Print 기준 2쪽, 용지 기준 자리차지 표 아래 주석과 마지막 빈 줄의 쪽 배치.
//! 주석 갱신 2026-12-19 19:53 +09:00 (새 파일).
//! 측정 2026-12-19, scripts/visual_sweep.py --silhouette-only, silhouette_raw_match_percent, 96 DPI,
//! --compat 2022, ttfs/opensource. 전체 2쪽: Native 1쪽 100.00%·2쪽 100.00%, fresh WASM 1쪽 100.00%·
//! 2쪽 100.00%. 두 경로 전쪽 최저 100.00%. 쪽수 핀은 한컴 인쇄본 2쪽의 독립 기대값이다.
//! 원본 samples/register-paper-table/register.hwp(HWP 3.0, SHA-256 505EC2E5…FEFF),
//! 기준 pdf/register-paper-table/register.pdf(Creator Hwp 2022 12.0.0.4547, Hancom PDF 1.3.0.547,
//! SHA-256 AFA84927…482E). 한컴 2024 MCP 재인쇄는 HWP 3.0 원본을 열지 못했고 2020 엔진은 자동화 객체를 띄우지 못했다.
//! 증거 mydocs/pr/assets/register-paper-table/{native,wasm}.tsv, {native,wasm}-{review,overlay}-p{1,2}.png.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 표 밖 본문 글줄(문단, 위끝)과 최상위 표(문단, 위끝, 아래끝).
fn collect(
    node: &RenderNode,
    in_table: bool,
    lines: &mut Vec<(usize, f64)>,
    tables: &mut Vec<(usize, f64, f64)>,
) {
    let mut inside = in_table;
    match &node.node_type {
        RenderNodeType::Table(table) => {
            if let Some(para) = table.para_index.filter(|_| !in_table) {
                tables.push((para, node.bbox.y, node.bbox.y + node.bbox.height));
            }
            inside = true;
        }
        RenderNodeType::TextLine(line) if !in_table => {
            if let Some(para) = line.para_index {
                lines.push((para, node.bbox.y));
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, inside, lines, tables);
    }
}

fn page(core: &DocumentCore, index: u32) -> (Vec<(usize, f64)>, Vec<(usize, f64, f64)>) {
    let tree = core.build_page_render_tree(index).unwrap();
    let (mut lines, mut tables) = (Vec::new(), Vec::new());
    collect(&tree.root, false, &mut lines, &mut tables);
    (lines, tables)
}

#[test]
fn register_note_stays_below_paper_table_and_last_empty_line_moves_to_page_two() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/register-paper-table/register.hwp"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 2, "한컴 인쇄본과 같은 두 쪽");

    let (lines, tables) = page(&core, 0);
    assert_eq!(
        tables.iter().map(|t| t.0).collect::<Vec<_>>(),
        [4],
        "1쪽에는 대장 표 하나만 있다"
    );
    let (_, table_top, table_bottom) = tables[0];
    let paras: Vec<usize> = lines.iter().map(|l| l.0).collect();
    assert_eq!(
        paras,
        [0, 1, 2, 3, 5, 6],
        "1쪽 글줄의 문단 순서와 누락·중복"
    );
    for &(para, top) in &lines {
        if para <= 3 {
            assert!(top < table_top, "문단 {para}은 표 위에 있다");
        } else {
            assert!(
                top + 0.5 >= table_bottom,
                "문단 {para}은 표와 겹치지 않고 아래에 있다"
            );
        }
    }
    assert!(lines[4].1 < lines[5].1, "빈 줄 뒤에 공무원 수 주석이 온다");
    let text = core.page_text(0).unwrap();
    assert!(text.contains("공무원수"), "주석은 1쪽에 남는다");

    let (lines, tables) = page(&core, 1);
    assert!(tables.is_empty());
    assert_eq!(
        lines.iter().map(|l| l.0).collect::<Vec<_>>(),
        [7],
        "마지막 빈 줄만 2쪽으로 넘어간다"
    );
}
