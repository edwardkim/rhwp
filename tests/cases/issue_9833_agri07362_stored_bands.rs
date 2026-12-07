//! 관계형·고정형: 표 원점·행 조각 끝은 원본 저장값과의 관계, 전체 쪽수는 독립 Print 고정값이다.
//! 주석 갱신: 2026-12-07T18:50:00+09:00 (직전 파일 변경 커밋 53103538eb, 2026-12-07T17:10:08+09:00).
//! 측정 2026-12-07, 후보 = devel `19e2784cb0` + #9833 변경(조판 head `ff2ef7f88f`), 한/글 2020
//! Print(`pdf/issue9833/agri_vocational_07362-2020.pdf`, 609쪽)와 compat 2022·96 DPI 2px raw
//! 실루엣으로 비교했다.
//! 3쪽 Native/WASM 99.98%/99.97%, 5쪽 100.00%/99.99%, 486쪽 100.00%/100.00%,
//! 487쪽 100.00%/100.00%. 전 609쪽 최저 Native 97.28%, fresh WASM 97.32%(둘 다 538쪽).
//! 수정 전: 3·5쪽은 리베이스 직후 Native 84.78%/76.61%, 486·487쪽은 Native 99.49%/98.57%,
//! fresh WASM 99.44%/96.00%.
//! 근거는 `mydocs/pr/assets/issue_9833/candidate/agri_vocational_07362_{native,wasm}_silhouette.tsv`
//! 와 `mydocs/pr/assets/issue_9833/images/agri07362_*` 의 3·5·486·487쪽 review·overlay PNG다.
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::table::Table;
use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/issue9833/agri_vocational_07362.hwp";
/// 독립 한/글 2020 Print `pdf/issue9833/agri_vocational_07362-2020.pdf` 의 전체 쪽수.
const PRINT_PAGES: u32 = 609;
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

fn page_paths(root: &RenderNode) -> Vec<Vec<&RenderNode>> {
    let mut all = Vec::new();
    paths(root, &mut Vec::new(), &mut all);
    all
}

fn sole_table(para: &Paragraph) -> &Table {
    match para.controls.as_slice() {
        [Control::Table(table)] => table,
        _ => panic!("표 하나만 가진 문단이어야 한다"),
    }
}

/// 문단의 마지막 저장 줄이 끝나는 곳(HU): vpos + 줄 높이 + 줄간격.
fn stored_end_hu(para: &Paragraph) -> i32 {
    let line = para.line_segs.last().expect("저장 줄");
    line.vertical_pos + line.line_height + line.line_spacing
}

/// 표 바깥 상자(HU): 바깥 위 + 선언 높이 + 바깥 아래.
fn outer_box_hu(table: &Table) -> i32 {
    i32::from(table.outer_margin_top)
        + table.common.height as i32
        + i32::from(table.outer_margin_bottom)
}

fn is_table_cell(node: &RenderNode) -> bool {
    matches!(node.node_type, RenderNodeType::TableCell(_))
}

#[test]
fn page_count_matches_the_independent_print() {
    assert_eq!(load().page_count(), PRINT_PAGES);
}

#[test]
fn pushed_host_table_starts_one_outer_top_margin_below_the_previous_stored_end() {
    // 구역 0 문단 16(3쪽)·24(5쪽)는 빈 host 의 문단 기준 자리차지 표다. host 의 저장 줄은 표
    // 바깥 상자 아래로 밀려 있어(앞 문단 끝 + 바깥 상자 = host vpos) 표는 앞 문단 끝 + 바깥 위
    // 여백에서 시작한다. 같은 사다리로 바깥 위 여백을 두 번 그리면 표가 283HU 내려간다.
    let core = load();
    let section = &core.document().sections[0];
    for (page, para_index) in [(2u32, 16usize), (4, 24)] {
        let para = &section.paragraphs[para_index];
        let previous = &section.paragraphs[para_index - 1];
        let table = sole_table(para);
        assert!(!table.common.treat_as_char && para.text.trim().is_empty());
        assert_eq!(
            stored_end_hu(previous) + outer_box_hu(table),
            para.line_segs[0].vertical_pos,
            "문단 {para_index}: 앞 문단 끝 + 표 바깥 상자가 host 저장 줄을 닫는다"
        );

        let root = core
            .build_page_render_tree(page)
            .expect("쪽 렌더 트리")
            .root;
        let all = page_paths(&root);
        let previous_line = all
            .iter()
            .filter(|path| !path.iter().any(|node| is_table_cell(node)))
            .filter_map(|path| path.last())
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::TextLine(line)
                    if line.section_index == Some(0) && line.para_index == Some(para_index - 1))
            })
            .expect("표 앞 문단의 글줄");
        let table_node = all
            .iter()
            .filter_map(|path| path.last())
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::Table(t)
                    if t.section_index == Some(0) && t.para_index == Some(para_index))
            })
            .expect("밀린 host 의 표");
        let previous_line_seg = previous.line_segs.last().unwrap();
        let expected = previous_line.bbox.y
            + hwpunit_to_px(
                previous_line_seg.line_height + previous_line_seg.line_spacing,
                DPI,
            )
            + hwpunit_to_px(i32::from(table.outer_margin_top), DPI);
        assert!(
            (table_node.bbox.y - expected).abs() <= 0.5,
            "{}쪽 표 위끝 {:.2} 은 앞 문단 끝 + 바깥 위 여백 {expected:.2} 이어야 한다",
            page + 1,
            table_node.bbox.y
        );
    }
}

#[test]
fn continued_row_closes_at_its_last_line_when_a_nested_table_band_is_stored() {
    // 구역 7 문단 3774 표의 행 1 내용 칸은 486쪽으로 이어진다. 칸 문단 26 은 문단 기준 자리차지
    // 1×1 표와 두 줄 본문을 가지며, 앞 줄 끝 + 표 바깥 상자 = 문단 26 첫 줄 vpos 로 닫혀 있다.
    // 배치는 그 저장 줄에 글줄을 놓으므로 이어받은 행 조각은 마지막 글줄 끝 + 아래 안여백에서
    // 닫힌다. 표 띠를 추정값으로 더 크게 예약하면 조각이 그만큼 길어져 뒤 행과 다음 쪽이 밀린다.
    let core = load();
    let table = sole_table(&core.document().sections[7].paragraphs[3774]);
    let cell = table
        .cells
        .iter()
        .find(|cell| cell.row == 1 && cell.col == 1)
        .expect("행 1 내용 칸");
    let host = &cell.paragraphs[26];
    let nested = sole_table(host);
    assert!(!nested.common.treat_as_char && !host.text.trim().is_empty());
    assert_eq!(
        stored_end_hu(&cell.paragraphs[25]) + outer_box_hu(nested),
        host.line_segs[0].vertical_pos,
        "칸 문단 26: 앞 줄 끝 + 중첩 표 바깥 상자가 host 첫 저장 줄을 닫는다"
    );
    let last_para = cell.paragraphs.len() - 1;

    let root = core
        .build_page_render_tree(485)
        .expect("486쪽 렌더 트리")
        .root;
    let all = page_paths(&root);
    // 가장 가까운 칸이 행 1·열 1 이고 그 칸의 표가 문단 3774 인 경로만 고른다(중첩 표 제외).
    let owning_cell = |path: &Vec<&RenderNode>| -> Option<f64> {
        let cell_at = path.iter().rposition(|node| is_table_cell(node))?;
        let RenderNodeType::TableCell(cell) = &path[cell_at].node_type else {
            return None;
        };
        let owner = path[..cell_at]
            .iter()
            .rev()
            .find_map(|node| match &node.node_type {
                RenderNodeType::Table(t) => Some((t.section_index, t.para_index)),
                _ => None,
            })?;
        (cell.row == 1 && cell.col == 1 && owner == (Some(7), Some(3774)))
            .then(|| path[cell_at].bbox.y + path[cell_at].bbox.height)
    };
    let (cell_bottom, last_line_bottom) = all
        .iter()
        .find_map(|path| {
            let node = path.last()?;
            let RenderNodeType::TextLine(line) = &node.node_type else {
                return None;
            };
            (line.para_index == Some(last_para))
                .then(|| owning_cell(path))
                .flatten()
                .map(|bottom| (bottom, node.bbox.y + node.bbox.height))
        })
        .expect("이어받은 행 1 조각의 마지막 칸 문단 글줄");
    let expected = last_line_bottom + hwpunit_to_px(i32::from(table.padding.bottom), DPI);
    assert!(
        (cell_bottom - expected).abs() <= 0.5,
        "486쪽 행 1 조각 아래끝 {cell_bottom:.2} 은 마지막 글줄 끝 + 아래 안여백 {expected:.2} 이어야 한다"
    );
}
