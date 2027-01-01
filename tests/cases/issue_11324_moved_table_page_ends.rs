//! HDR
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const HPV: &str = "samples/issue8842/1351000-201800239_hpv_cohort_final_report.hwp";
/// 본문 아래끝(용지 위에서 113.3px + 본문 895.8px)과 바깥 선의 절반.
const BODY_BOTTOM: f64 = 1009.1 + 0.5;

struct Page {
    text: String,
    /// 구역 2 최상위 표 조각의 (문단, 일반 칸 행, 아래끝).
    tables: Vec<(usize, Vec<u16>, f64)>,
    /// 구역 2 그림의 (문단, 개체 순서).
    pictures: Vec<(usize, usize)>,
}

fn walk(node: &RenderNode, page: &mut Page) {
    match &node.node_type {
        RenderNodeType::TextRun(run) => page
            .text
            .extend(run.text.chars().filter(|c| !c.is_whitespace())),
        RenderNodeType::Table(table)
            if table.section_index == Some(2) && table.cell_context.is_none() =>
        {
            let mut rows: Vec<u16> = node
                .children
                .iter()
                .filter_map(|child| match &child.node_type {
                    RenderNodeType::TableCell(cell) if cell.row_span == 1 => Some(cell.row),
                    _ => None,
                })
                .collect();
            rows.sort_unstable();
            rows.dedup();
            page.tables.push((
                table.para_index.expect("표의 문단"),
                rows,
                node.bbox.y + node.bbox.height,
            ));
        }
        RenderNodeType::Image(image) if image.section_index == Some(2) => page.pictures.push((
            image.para_index.expect("그림의 문단"),
            image.control_index.expect("그림의 순서"),
        )),
        _ => {}
    }
    for child in &node.children {
        walk(child, page);
    }
}

fn open() -> DocumentCore {
    let core = DocumentCore::from_bytes(&std::fs::read(HPV).expect("원본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), 235, "한/글 2020 Print 쪽수");
    core
}

fn page(core: &DocumentCore, number: u32) -> Page {
    let mut page = Page {
        text: String::new(),
        tables: Vec::new(),
        pictures: Vec::new(),
    };
    walk(
        &core.build_page_render_tree(number - 1).expect("조판").root,
        &mut page,
    );
    page
}

impl Page {
    fn rows(&self, para: usize) -> &[u16] {
        let (_, rows, bottom) = self
            .tables
            .iter()
            .find(|(owner, _, _)| *owner == para)
            .expect("표 조각");
        assert!(
            *bottom <= BODY_BOTTOM,
            "문단 {para} 표 조각은 본문 안에서 끝난다: {bottom:.1}"
        );
        rows
    }
}

/// `first` 쪽 조각은 `last_row`까지, 다음 쪽 조각은 그다음 행부터 갖는다. 제목 행(0·1)은 되풀이될 수 있다.
fn splits_after(core: &DocumentCore, first: u32, para: usize, last_row: u16) {
    let head = page(core, first);
    assert_eq!(head.rows(para).last(), Some(&last_row), "{first}쪽 끝 행");
    let tail = page(core, first + 1);
    let opening = tail.rows(para).iter().find(|row| **row > 1);
    assert_eq!(opening, Some(&(last_row + 1)), "{}쪽 첫 행", first + 1);
}

/// 저장 때보다 위로 올라온 표는 지금 들어가는 행을 더 담는다.
#[test]
fn issue_11324_raised_table_takes_the_rows_that_now_fit() {
    let core = open();
    splits_after(&core, 87, 101, 31);
    splits_after(&core, 89, 120, 32);
    assert!(
        page(&core, 83).rows(78).contains(&1),
        "83쪽은 표 17의 둘째 행 첫 줄까지 담는다"
    );
}

/// 표가 올라와 생긴 자리에는 다음 쪽에서 시작하도록 저장된 문단의 첫 줄을 둔다.
#[test]
fn issue_11324_paragraph_after_raised_table_starts_on_the_same_page() {
    let core = open();
    let (before, after) = (page(&core, 88), page(&core, 89));
    assert!(before.text.contains("환자중,632명(59.7%)이마지막"));
    assert!(!before.text.contains("방문시에도여전히HPV양성을"));
    assert!(after.text.contains("방문시에도여전히HPV양성을"));
    assert!(!after.text.contains("632명(59.7%)이마지막"));
}

/// 첫 줄이 들지 않거나 행 수용 한계에 못 미치는 행은 눌러 담지 않고 다음 쪽에서 연다.
#[test]
fn issue_11324_row_without_room_opens_the_next_page() {
    let core = open();
    splits_after(&core, 102, 235, 27);
    splits_after(&core, 107, 269, 19);
}

/// 밀려 내려온 표는 저장된 자리로 되돌리지 않고, 첫 줄이 드는 마지막 행을 본문 끝에서 닫는다.
#[test]
fn issue_11324_pushed_table_closes_its_last_row_at_the_page_end() {
    let core = open();
    let pushed = page(&core, 108);
    assert_eq!(pushed.rows(286), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert!(
        page(&core, 109)
            .tables
            .iter()
            .all(|(para, _, _)| *para != 286),
        "109쪽에는 이 표의 조각이 없다"
    );
}

/// 저장 자리에 그대로 선 표는 지금 쪽에 행이 다 들어가도 저장 상자에서 잘리고, 남은 띠가 다음 쪽을 연다.
#[test]
fn issue_11324_unmoved_table_keeps_the_stored_box() {
    let core = open();
    let table = match &core.document().sections[2].paragraphs[23].controls[0] {
        rhwp::model::control::Control::Table(table) => table,
        _ => panic!("표 9"),
    };
    let first = page(&core, 77);
    let (_, rows, bottom) = first
        .tables
        .iter()
        .find(|(para, _, _)| *para == 23)
        .expect("표 9의 첫 조각");
    assert_eq!(rows.last(), Some(&20));
    // 본문 위끝 113.3px + 저장 문단 30600HU + 표의 저장 상자.
    let stored_end = 113.3
        + f64::from(30600 + table.common.vertical_offset as i32 + table.common.height as i32)
            / 75.0;
    assert!(
        (bottom - stored_end).abs() <= 1.0,
        "저장 상자 끝 {stored_end:.1}, 조각 끝 {bottom:.1}"
    );
}

/// 겹침을 허용한 종이 기준 그림 두 장은 앵커 쪽에 겹치고, 쪽을 덮은 그림은 쪽마다 하나씩 놓인다.
/// 741번 문단은 줄이 그림에 밀려 173쪽으로 가도 그림은 172쪽에 남는다.
#[test]
fn issue_11324_page_covering_pictures_keep_their_pages() {
    let core = open();
    let expected: [(u32, &[(usize, usize)]); 6] = [
        (169, &[(730, 0), (730, 1)]),
        (170, &[(734, 0)]),
        (171, &[(736, 0)]),
        (172, &[(741, 0)]),
        (173, &[(742, 0)]),
        (174, &[]),
    ];
    for (number, pictures) in expected {
        assert_eq!(page(&core, number).pictures, pictures, "{number}쪽 그림");
    }
    assert!(page(&core, 169).text.contains("[첨부2IRB승인서]"));
}
