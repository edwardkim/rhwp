//! 관계형: 쪽을 넘어가는 표의 칸에서 문단 기준 자리차지 그림(쪽 영역 안으로 제한)의 음수
//! 세로 오프셋은 오프셋 0 과 같다. 그림 아래 글의 간격과 칸 안 그림 자리가 같은 쪽의 오프셋
//! 0 행과 같아야 한다(#10466).
//! 주석 갱신: 2026-12-17 (Asia/Seoul). 새 파일이며 직전 파일 커밋은 없다.
//! 입력: `samples/issue10466/` 의 합성 HWPX 둘(생성기 `mydocs/pr/assets/issue_10466/make_cell_picture_negative_offset.py`).
//! 행 경계 견본은 1쪽 1~4행 · 2쪽 5~6행으로 행 사이에서 나뉘고, 대조군은 같은 표가 1쪽에 다 들어간다.
//! 독립 기대값: 한/글 2022 Print(`pdf/issue10466/`) — 0 · −1 · −285 · −600 행 모두 그림 아래 글 간격이 같고(8.5pt),
//! 음수 행의 그림 위끝도 0 행과 같은 칸 안 자리다(1쪽 425.1 · 509.7 · 594.3 · 678.8pt, 2쪽 121.4 · 206.1pt).
//! 같은 assertion 이 수정 전 FAIL(1행 그림 아래 글 간격 21.33px, 0 행 0.00px) / 수정 후 PASS.
//! 두 수정 중 하나만 넣어도 FAIL: 앞 문단 전진만(1행 칸 위에서 그림까지 29.74px, 0 행 23.07px) ·
//! 띠 닫음 표시만(1행 그림 아래 글 간격 21.33px). 대조군 검사는 모든 변형에서 PASS 다.
//! 독립 절대 px 좌표 대신 같은 쪽 0 행과의 관계를 검사한다. 설치 글꼴을 가정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

const ROW_BOUNDARY: &str = "samples/issue10466/cell-picture-negative-offset-row-boundary.hwpx";
const ONE_PAGE: &str = "samples/issue10466/cell-picture-negative-offset-one-page-table.hwpx";
/// 행별 그림 세로 오프셋(HU). 견본 생성기 `make_cell_picture_negative_offset.py` 와 같다.
const OFFSETS: [i32; 6] = [0, -1, -285, -600, 0, -285];
/// 같은 계산의 반올림 차이만 허용한다(px).
const SAME: f64 = 0.5;

#[derive(Clone, Copy, Debug)]
struct Row {
    page: u32,
    cell: BoundingBox,
    picture: BoundingBox,
    text_top: f64,
    text_bottom: f64,
}

#[derive(Default)]
struct Page {
    /// 오른쪽 칸(그림 칸): (행, 상자)
    cells: Vec<(u16, BoundingBox)>,
    images: Vec<BoundingBox>,
    /// `TEXT BELOW PICTURE n` 의 (행, 상자)
    texts: Vec<(usize, BoundingBox)>,
}

fn collect(node: &RenderNode, page: &mut Page) {
    match &node.node_type {
        RenderNodeType::TableCell(cell) if cell.col == 1 => page.cells.push((cell.row, node.bbox)),
        RenderNodeType::Image(_) => page.images.push(node.bbox),
        RenderNodeType::TextRun(run) => {
            if let Some(number) = run
                .text
                .trim()
                .strip_prefix("TEXT BELOW PICTURE ")
                .and_then(|n| n.trim().parse::<usize>().ok())
            {
                page.texts.push((number - 1, node.bbox));
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, page);
    }
}

fn rows(path: &str) -> (u32, Vec<Row>) {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path} 를 읽을 수 없다: {error}"));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let mut found: Vec<Option<Row>> = vec![None; OFFSETS.len()];
    for page_index in 0..core.page_count() {
        let tree = core.build_page_render_tree(page_index).expect("렌더 트리");
        let mut page = Page::default();
        collect(&tree.root, &mut page);
        for &(row, cell) in &page.cells {
            let row = row as usize;
            assert!(
                found[row].is_none(),
                "{path}: {row}행 그림 칸이 두 번 나온다(행이 쪽에서 나뉨)"
            );
            let inside = |b: &BoundingBox| b.y + SAME >= cell.y && b.y < cell.y + cell.height;
            let pictures: Vec<_> = page.images.iter().filter(|b| inside(b)).collect();
            assert_eq!(
                pictures.len(),
                1,
                "{path}: {row}행 칸 안에서 시작하는 그림 하나"
            );
            let texts: Vec<_> = page.texts.iter().filter(|(r, _)| *r == row).collect();
            assert!(
                !texts.is_empty(),
                "{path}: {row}행 그림 아래 글이 그 칸과 같은 쪽에 있다"
            );
            found[row] = Some(Row {
                page: page_index,
                cell,
                picture: *pictures[0],
                text_top: texts.iter().map(|(_, b)| b.y).fold(f64::INFINITY, f64::min),
                text_bottom: texts
                    .iter()
                    .map(|(_, b)| b.y + b.height)
                    .fold(f64::NEG_INFINITY, f64::max),
            });
        }
    }
    let rows = found
        .into_iter()
        .enumerate()
        .map(|(row, found)| found.unwrap_or_else(|| panic!("{path}: {row}행 그림 칸이 없다")))
        .collect();
    (core.page_count(), rows)
}

/// 각 행은 같은 쪽 오프셋 0 행과 그림 아래 글 간격·칸 안 그림 자리가 같고, 글은 그림 아래·칸 안에 있다.
fn assert_rows_match_zero_offset(path: &str, rows: &[Row]) {
    for (row, data) in rows.iter().enumerate() {
        let reference = rows
            .iter()
            .enumerate()
            .find(|(r, other)| OFFSETS[*r] == 0 && other.page == data.page)
            .map(|(_, other)| *other)
            .unwrap_or_else(|| panic!("{path}: {}쪽에 오프셋 0 행이 있어야 한다", data.page + 1));
        let gap = |r: &Row| r.text_top - (r.picture.y + r.picture.height);
        let inset = |r: &Row| r.picture.y - r.cell.y;
        let offset = OFFSETS[row];
        assert!(
            gap(data) >= -SAME,
            "{path}: {row}행(오프셋 {offset}) 글({:.2})은 그림 아래({:.2})에 있다",
            data.text_top,
            data.picture.y + data.picture.height
        );
        assert!(
            (gap(data) - gap(&reference)).abs() <= SAME,
            "{path}: {row}행(오프셋 {offset}) 그림 아래 글 간격 {:.2}px 는 오프셋 0 행 {:.2}px 와 같다",
            gap(data),
            gap(&reference)
        );
        assert!(
            (inset(data) - inset(&reference)).abs() <= SAME,
            "{path}: {row}행(오프셋 {offset}) 칸 위에서 그림까지 {:.2}px 는 오프셋 0 행 {:.2}px 와 같다",
            inset(data),
            inset(&reference)
        );
        assert!(
            data.text_bottom <= data.cell.y + data.cell.height + SAME,
            "{path}: {row}행(오프셋 {offset}) 글 아래({:.2})는 칸 아래({:.2}) 안이다",
            data.text_bottom,
            data.cell.y + data.cell.height
        );
    }
}

#[test]
fn negative_offset_rows_of_a_table_across_pages_match_zero_offset_rows() {
    let (pages, rows) = rows(ROW_BOUNDARY);
    assert_eq!(pages, 2, "한/글 2022 Print 와 같은 쪽수");
    let pages_of: Vec<u32> = rows.iter().map(|row| row.page).collect();
    assert_eq!(
        pages_of,
        [0, 0, 0, 0, 1, 1],
        "1쪽 1~4행 · 2쪽 5~6행(행 사이에서 나뉨)"
    );
    assert_rows_match_zero_offset(ROW_BOUNDARY, &rows);
}

#[test]
fn negative_offset_rows_of_a_one_page_table_match_zero_offset_rows() {
    let (pages, rows) = rows(ONE_PAGE);
    assert_eq!(pages, 1, "한/글 2022 Print 와 같은 쪽수");
    assert_rows_match_zero_offset(ONE_PAGE, &rows);
}
