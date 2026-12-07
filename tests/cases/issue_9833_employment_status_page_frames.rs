//! 관계형·고정형: 표 원점·칸 그림·조각 끝은 원본 저장값과의 관계, 전체 쪽수는 독립 Print 고정값이다.
//! 주석 갱신: 2026-12-05T19:41:10+09:00 (새 파일).
//! 측정 2026-12-05, 후보 = devel `b120fedb4f` + #9833 변경, 한/글 2020 Print(`pdf/issue9833/
//! employment_status_0254-2020.pdf`, 32쪽)와 compat 2022·96 DPI 2px raw 실루엣으로 비교했다.
//! 5쪽 Native/WASM 99.68%/99.62%, 12쪽 99.91%/99.86%, 13쪽 99.95%/99.89%(수정 전 39.58/39.16,
//! 65.42/64.28, 97.19/97.10). 전 32쪽 최저 Native 98.84%, fresh WASM 98.92%, 다른 쪽은 변화 없음.
//! 근거는 `mydocs/pr/assets/issue_9833/`의 base·후보 전쪽 TSV와 5·12·13쪽 review·overlay PNG다.
use rhwp::model::control::Control;
use rhwp::model::shape::VertRelTo;
use rhwp::model::table::Table;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;
use std::collections::HashMap;

const SAMPLE: &str = "samples/issue9833/employment_status_0254.hwp";
/// 독립 한/글 2020 Print `pdf/issue9833/employment_status_0254-2020.pdf` 의 전체 쪽수.
const PRINT_PAGES: u32 = 32;
const DPI: f64 = 96.0;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    DocumentCore::from_bytes(&std::fs::read(path).expect("표본 입력")).expect("표본 파싱")
}

fn paths<'a>(
    node: &'a RenderNode,
    path: &mut Vec<&'a RenderNode>,
    out: &mut Vec<Vec<&'a RenderNode>>,
) {
    path.push(node);
    out.push(path.clone());
    for child in &node.children {
        paths(child, path, out);
    }
    path.pop();
}

fn page_root(core: &DocumentCore, page: u32) -> RenderNode {
    core.build_page_render_tree(page)
        .expect("쪽 렌더 트리")
        .root
}

fn body_top(all: &[Vec<&RenderNode>]) -> f64 {
    all.iter()
        .find_map(|path| match path.last()?.node_type {
            RenderNodeType::Body { .. } => Some(path.last()?.bbox.y),
            _ => None,
        })
        .expect("본문 영역")
}

/// 표 안쪽까지 내려가며 쪽·종이 기준(글자처럼 취급 아님) 그림의 이미지 번호와 세로 오프셋을 모은다.
fn collect_paper_pictures(table: &Table, out: &mut HashMap<u16, i32>) {
    for cell in &table.cells {
        for para in &cell.paragraphs {
            for control in &para.controls {
                match control {
                    Control::Picture(pic)
                        if !pic.common.treat_as_char
                            && pic.common.vert_rel_to == VertRelTo::Paper =>
                    {
                        out.insert(
                            pic.image_attr.bin_data_id,
                            pic.common.vertical_offset as i32,
                        );
                    }
                    Control::Table(child) => collect_paper_pictures(child, out),
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn page_count_matches_the_independent_print() {
    assert_eq!(load().page_count(), PRINT_PAGES);
}

#[test]
fn section_last_tac_table_keeps_its_stored_spacing_at_the_page_top() {
    // 구역 0 의 마지막 문단(46)은 TAC 표 하나만 가진 새 쪽 첫 줄이다. 다음 문단이 없어도
    // 저장 vpos(= 앞 간격)가 쪽 원점 0 에서의 줄 위끝이므로 표는 본문 위끝에서 그만큼 내려간다.
    let core = load();
    let para = &core.document().sections[0].paragraphs[46];
    assert!(matches!(para.controls.as_slice(), [Control::Table(t)] if t.common.treat_as_char));
    assert!(core.document().sections[0].paragraphs.get(47).is_none());
    let stored_top = hwpunit_to_px(para.line_segs[0].vertical_pos, DPI);
    assert!(stored_top > 1.0, "저장 첫 줄 vpos 는 앞 간격을 품는다");

    let root = page_root(&core, 4);
    let mut all = Vec::new();
    paths(&root, &mut Vec::new(), &mut all);
    let top = body_top(&all);
    let table = all
        .iter()
        .filter_map(|path| path.last())
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(t)
                if t.section_index == Some(0) && t.para_index == Some(46))
        })
        .expect("5쪽 첫 표");
    assert!(
        (table.bbox.y - top - stored_top).abs() <= 0.5,
        "표 위끝 {:.2} 은 본문 위끝 {top:.2} + 저장 앞 간격 {stored_top:.2} 이어야 한다",
        table.bbox.y
    );
}

#[test]
fn paper_anchored_cell_pictures_leave_the_nested_title_cell() {
    // 중첩 표 제목 칸의 그림은 종이 기준 오프셋을 가진다. 칸은 소유 경로일 뿐 기준 영역이 아니므로
    // 그림은 종이 위끝 + 오프셋에 놓이고 중첩 표(제목 칸) 안에 갇혀 잘리지 않는다.
    let core = load();
    let mut pictures = HashMap::new();
    for para in &core.document().sections[6].paragraphs {
        for control in &para.controls {
            if let Control::Table(table) = control {
                collect_paper_pictures(table, &mut pictures);
            }
        }
    }
    assert!(
        pictures.len() >= 2,
        "종이 기준 칸 그림 {}개",
        pictures.len()
    );

    let mut checked = 0;
    for page in 0..core.page_count() {
        let root = page_root(&core, page);
        let mut all = Vec::new();
        paths(&root, &mut Vec::new(), &mut all);
        for path in &all {
            let node = path.last().unwrap();
            let RenderNodeType::Image(image) = &node.node_type else {
                continue;
            };
            let Some(&offset) = pictures.get(&image.bin_data_id) else {
                continue;
            };
            // 바깥 1×1 표 칸 하나만 거친다. 중첩 표 제목 칸(클립)에 매이면 칸이 둘이다.
            let cell_ancestors = path
                .iter()
                .filter(|ancestor| matches!(ancestor.node_type, RenderNodeType::TableCell(_)))
                .count();
            assert_eq!(
                cell_ancestors,
                1,
                "{}쪽 그림 {} 은 바깥 표 칸에만 속하고 중첩 표 칸에 갇히지 않는다",
                page + 1,
                image.bin_data_id
            );
            let expected = hwpunit_to_px(offset, DPI);
            assert!(
                (node.bbox.y - expected).abs() <= 0.5,
                "{}쪽 그림 {} 위끝 {:.2} = 종이 오프셋 {expected:.2}",
                page + 1,
                image.bin_data_id,
                node.bbox.y
            );
            checked += 1;
        }
    }
    assert!(checked >= 2, "검사한 그림 {checked}개");
}

#[test]
fn resumed_fragment_ends_at_its_last_owned_line() {
    // 13쪽은 저장 되감김으로 이어받은 1×1 표 조각이다. 중첩 표 호스트 문단은 배치처럼 측정도
    // 저장 vpos 에서 앞 간격을 한 번만 소비해야 하며, 조각 테두리 아래에 빈 띠가 남지 않는다.
    let core = load();
    let root = page_root(&core, 12);
    let mut all = Vec::new();
    paths(&root, &mut Vec::new(), &mut all);
    let (fragment_path, fragment) = all
        .iter()
        .find_map(|path| {
            let node = path.last()?;
            matches!(&node.node_type, RenderNodeType::Table(t)
                if t.section_index == Some(6) && t.para_index == Some(0))
            .then_some((path.len(), *node))
        })
        .expect("13쪽 표 조각");
    let fragment_bottom = fragment.bbox.y + fragment.bbox.height;
    let last_line = all
        .iter()
        .filter(|path| {
            path.len() > fragment_path && std::ptr::eq(path[fragment_path - 1], fragment)
        })
        .filter_map(|path| {
            let node = path.last()?;
            matches!(node.node_type, RenderNodeType::TextLine(_)).then_some(*node)
        })
        .max_by(|a, b| (a.bbox.y + a.bbox.height).total_cmp(&(b.bbox.y + b.bbox.height)))
        .expect("조각 안 마지막 글줄");
    let last_bottom = last_line.bbox.y + last_line.bbox.height;
    assert!(
        last_bottom <= fragment_bottom,
        "마지막 글줄은 조각 안에 있다"
    );
    assert!(
        fragment_bottom - last_bottom < last_line.bbox.height / 2.0,
        "조각 아래 빈 띠 {:.2}px 는 글줄 상자 {:.2}px 의 절반보다 작아야 한다",
        fragment_bottom - last_bottom,
        last_line.bbox.height
    );
}
