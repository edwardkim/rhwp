//! 관계형·고정형 회귀. 한컴 2024 Print 기준 2쪽, 글자처럼 취급한 표 줄과 문단 기준 자리차지 표가 함께 있는 빈 문단의 점유와 칸 폭 모순 표의 열 경계.
//! 주석 갱신 2026-12-20T09:06:11+09:00 (새 파일).
//! 측정 2026-12-20, scripts/visual_sweep.py --silhouette-only, silhouette_raw_match_percent, 96 DPI,
//! --compat 2024, ttfs/opensource, base 25f767ea95 + 이 변경. 전체 2쪽: Native 1쪽 99.87%·2쪽 100.00%,
//! fresh WASM 1쪽 99.90%·2쪽 99.99%. 전쪽 최저 Native 99.87%, fresh WASM 99.90%.
//! 수정 전 같은 조건 Native 3쪽(한컴 2쪽), 1쪽 94.75%. 쪽수 핀은 한컴 인쇄본 2쪽의 독립 기대값이다.
//! 원본 samples/manager-relocation-form/form.hwp(HWP 5.0.5.0, SHA-256 77ACC17F…E208),
//! 기준 pdf/manager-relocation-form/form.pdf(Hwp 2024 13.0.0.564, Hancom PDF 1.3.0.404, SHA-256 8F5C87F4…7621).
//! 열 경계 기대값은 기준 PDF 괘선 벡터 좌표(1pt=100HU)에서 독립으로 읽었다: 경계 6·7 과 1·2 가 같은 x.
//! 증거 mydocs/pr/assets/manager-relocation-form/{native,wasm}.tsv, {native,wasm}-{review,overlay}-p{1,2}.png.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 표 밖 본문 글줄(문단, 위끝)과 최상위 표(문단, 컨트롤, 위끝, 아래끝).
type Tables = Vec<(usize, usize, f64, f64)>;

fn collect(node: &RenderNode, in_table: bool, lines: &mut Vec<(usize, f64)>, tables: &mut Tables) {
    let mut inside = in_table;
    match &node.node_type {
        RenderNodeType::Table(table) => {
            if !in_table {
                if let (Some(para), Some(control)) = (table.para_index, table.control_index) {
                    tables.push((para, control, node.bbox.y, node.bbox.y + node.bbox.height));
                }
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

fn page(core: &DocumentCore, index: u32) -> (Vec<(usize, f64)>, Tables) {
    let tree = core.build_page_render_tree(index).unwrap();
    let (mut lines, mut tables) = (Vec::new(), Vec::new());
    collect(&tree.root, false, &mut lines, &mut tables);
    tables.sort_by(|a, b| a.2.total_cmp(&b.2));
    (lines, tables)
}

/// 최상위 표 칸의 (행, 열, 열 병합, 왼쪽, 오른쪽).
fn cells(node: &RenderNode, depth: usize, out: &mut Vec<(u16, u16, u16, f64, f64)>) {
    let mut depth = depth;
    match &node.node_type {
        RenderNodeType::Table(_) => depth += 1,
        RenderNodeType::TableCell(cell) if depth == 1 => out.push((
            cell.row,
            cell.col,
            cell.col_span,
            node.bbox.x,
            node.bbox.x + node.bbox.width,
        )),
        _ => {}
    }
    for child in &node.children {
        cells(child, depth, out);
    }
}

/// 행마다 칸 폭 합이 다른 신청서 표: 짧은 행의 칸 경계는 다른 행이 고정한 열 경계와
/// 같은 x 에 놓인다. 칸이 끝나는 열 번호가 달라도 같은 x 를 공유한다.
#[test]
fn short_row_cells_share_column_boundaries_fixed_by_full_row() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/manager-relocation-form/form.hwp"
    ))
    .unwrap();
    let tree = core.build_page_render_tree(0).unwrap();
    let mut all = Vec::new();
    cells(&tree.root, 0, &mut all);
    let find = |row: u16, col: u16| {
        *all.iter()
            .find(|c| c.0 == row && c.1 == col)
            .unwrap_or_else(|| panic!("r{row}c{col} 칸"))
    };
    let receipt = find(1, 0);
    let handler = find(1, 6);
    let confirm = find(1, 8);
    let number = find(4, 7);
    let place = find(9, 0);
    assert!(
        (number.3 - handler.3).abs() < 0.5,
        "등기번호 칸 왼쪽({:.2})은 처리인 칸 왼쪽({:.2})과 같은 경계다",
        number.3,
        handler.3
    );
    assert!(
        (number.4 - confirm.3).abs() < 0.5,
        "등기번호 칸 오른쪽은 등기관 확인 칸 왼쪽과 같은 경계다"
    );
    assert!(
        (place.4 - receipt.4).abs() < 0.5,
        "이전할 장소 칸 오른쪽({:.2})은 접수 칸 오른쪽({:.2})과 같은 경계다",
        place.4,
        receipt.4
    );
    let right = all.iter().map(|c| c.4).fold(f64::MIN, f64::max);
    for (row, col, span, _, end) in &all {
        if usize::from(col + span) == 11 {
            assert!(
                (end - right).abs() < 0.5,
                "r{row}c{col} 마지막 칸은 표 오른쪽에서 닫힌다"
            );
        }
    }
}

#[test]
fn inline_table_line_and_para_float_share_host_top_and_keep_last_line_on_page_two() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/manager-relocation-form/form.hwp"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 2, "한컴 인쇄본과 같은 두 쪽");

    let (_, first) = page(&core, 0);
    assert_eq!(
        first.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>(),
        [(1, 0)],
        "1쪽에는 신청서 표 하나만 있다"
    );

    let (lines, tables) = page(&core, 1);
    assert_eq!(
        tables.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>(),
        [(2, 0), (3, 1), (3, 0)],
        "2쪽 표의 위에서 아래 순서: 첨부 표, 글자처럼 취급한 알림 표, 자리차지 안내 표"
    );
    let (attachment, inline, float) = (tables[0], tables[1], tables[2]);
    assert!(
        attachment.3 <= inline.2,
        "알림 표 줄은 첨부 표 아래에서 시작한다"
    );
    assert!(
        inline.3 < float.2,
        "자리차지 안내 표는 알림 표 줄과 겹치지 않는다"
    );
    let last: Vec<_> = lines.iter().filter(|l| l.0 == 4).collect();
    assert_eq!(last.len(), 1, "마지막 문단은 2쪽에 한 줄로 남는다");
    assert!(
        last[0].1 + 0.5 >= float.3,
        "마지막 문단은 자리차지 안내 표 아래에서 시작한다"
    );
}
