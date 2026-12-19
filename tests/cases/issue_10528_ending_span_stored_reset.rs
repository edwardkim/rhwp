//! 관계형: RowBreak 표에서 쪽 끝 행으로 끝나는 병합 칸의 저장 글줄이 칸 안에서 쪽 프레임을 다시 시작하면, 되감김 앞 줄은 앞 쪽 표 안에 두고 되감긴 줄은 다음 쪽 첫머리 이어진 조각에 두는지를 칸 내용의 쪽 소속·순서·보존과 표 상자 안 포함으로 검사한다.
//! 주석 갱신: 2026-12-19 17:52 KST. 새 파일이며 직전 파일 커밋은 없다.
//! 실제 측정: 2026-12-19, `scripts/visual_sweep.py --silhouette-only --dpi 96` silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣), Native(release-test, native-skia)·fresh WASM 각 전쪽. 수정 전 = devel `c502cd8ed5`, 수정 후 = `4e5e59904f`(리베이스 전 `11078aa600` 대 `276bfc4025` 측정과 TSV 가 바이트 단위로 같다). 글꼴: KoPub·사용자 글꼴 폴더 공급.
//! 원본 `samples/issue10528/self_employed_ecosystem_report.hwp`, 전체 130쪽 = 한/글 2020 Print 130쪽. 113쪽: Native 99.99 / fresh WASM 99.99(수정 전 Native 99.90). 114쪽: Native 99.96 / fresh WASM 99.96(수정 전 Native 58.02). 전쪽 최저: Native 97.99 / fresh WASM 97.66 — 둘 다 69쪽이며 수정 전과 같은 값이다. 69쪽은 배치가 같고 `U+30FB`(・)가 맑은 고딕에 없어 한/글은 함초롬돋움으로, rhwp 는 다른 대체 글꼴로 그리는 글꼴 차이다. 113·114쪽 밖 쪽 점수 변화 없음.
//! 정식 TSV·review·overlay·확대: `mydocs/pr/assets/issue_10528/{native,wasm,base-native}/*_silhouette.tsv`, `*_p113_*.png`·`*_p114_*.png`.
//! 확대 판독: 113쪽 바닥 병합 칸 「지원 대상: / 소상공인, / 자영업자」가 표 아래 테두리 안에 있고, 114쪽 첫 행이 「명시」만 담은 행 85 이어진 조각이며 그 아래 「국토부 | 친환경물류지원 | 20.3억원 | 인프라」가 PDF 와 겹친다.
//! 두 검사 모두 수정 전 FAIL(113쪽 병합 칸에 「명시」까지 들어감 / 114쪽에 행 84 병합 칸 없음) / 수정 후 PASS.
//! 독립 기대값: 한/글 2020(11.0.0.9172) Print `pdf/issue10528/self_employed_ecosystem_report-2020.pdf`(130쪽) — 113쪽 부록 1 표 맨 아래 병합 칸(행 84~85, 열 5)은 「지원 대상: / 소상공인, / 자영업자」 세 줄을 표 아래 테두리 안에 두고, 114쪽 맨 위 행 85 이어진 조각에 「명시」 한 줄을 둔 뒤 행 86 「국토부」로 잇는다.
//! 저장 근거: `samples/issue10528/self_employed_ecosystem_report.hwp`(HWP 5.0.3.4) 구역 1 문단 1321 114×6 표(쪽나눔 RowBreak), 셀 329(r=84, c=5, rs=2, 선언 2354HU) 문단의 `ls[3]` 이 vpos 2344 → 0 으로 되감긴다. 표의 유일한 되감김이다.
//! 독립 절대 px 좌표 대신 칸 내용의 쪽 소속·순서·보존과 표 상자 안 포함을 검사한다. 설치 글꼴을 가정하지 않는다.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/issue10528/self_employed_ecosystem_report.hwp";
const SECTION: usize = 1;
const TABLE_PARA: usize = 1321;
/// 0 기준 쪽 번호(113쪽·114쪽).
const PAGE_113: u32 = 112;
const PAGE_114: u32 = 113;

struct Fragment {
    table: BoundingBox,
    /// (행, 병합 수, 칸 위 y, 칸 글자, 칸 글자 바닥 y 최댓값)
    cells: Vec<(u16, u16, f64, String, f64)>,
}

fn fragment(core: &DocumentCore, page: u32) -> Fragment {
    fn text(node: &RenderNode, out: &mut String, bottom: &mut f64) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            let visible: String = run.text.chars().filter(|c| !c.is_whitespace()).collect();
            if !visible.is_empty() {
                out.push_str(&visible);
                *bottom = bottom.max(node.bbox.y + node.bbox.height);
            }
        }
        for child in &node.children {
            text(child, out, bottom);
        }
    }
    fn walk(node: &RenderNode, found: &mut Option<Fragment>) {
        if let RenderNodeType::Table(table) = &node.node_type {
            if table.section_index == Some(SECTION)
                && table.para_index == Some(TABLE_PARA)
                && table.cell_context.is_none()
            {
                let mut cells = Vec::new();
                for child in &node.children {
                    if let RenderNodeType::TableCell(cell) = &child.node_type {
                        let mut s = String::new();
                        let mut bottom = f64::MIN;
                        text(child, &mut s, &mut bottom);
                        cells.push((cell.row, cell.row_span, child.bbox.y, s, bottom));
                    }
                }
                *found = Some(Fragment {
                    table: node.bbox,
                    cells,
                });
                return;
            }
        }
        for child in &node.children {
            walk(child, found);
        }
    }
    let tree = core.build_page_render_tree(page).expect("쪽 배치");
    let mut found = None;
    walk(&tree.root, &mut found);
    found.unwrap_or_else(|| panic!("{}쪽에 부록 1 표 조각이 있어야 한다", page + 1))
}

fn span_cell(fragment: &Fragment) -> Option<&(u16, u16, f64, String, f64)> {
    fragment
        .cells
        .iter()
        .find(|(row, span, ..)| *row == 84 && *span == 2)
}

fn load() -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(REPORT).expect("보고서 입력")).expect("보고서 열기")
}

#[test]
fn ending_span_lines_before_stored_reset_stay_inside_the_page_fragment() {
    let core = load();
    let first = fragment(&core, PAGE_113);
    let (_, _, _, text, bottom) = span_cell(&first).expect("113쪽 조각에 행 84 병합 칸");
    assert_eq!(
        text, "지원대상:소상공인,자영업자",
        "113쪽 병합 칸은 되감김 앞 세 줄만 담는다"
    );
    let table_bottom = first.table.y + first.table.height;
    assert!(
        *bottom <= table_bottom + 0.5,
        "113쪽 병합 칸 글자 바닥 {bottom:.2} 은 표 아래 테두리 {table_bottom:.2} 안에 있다"
    );
    assert!(
        first
            .cells
            .iter()
            .any(|(row, span, _, text, _)| *row == 85 && *span == 1 && text == "자영업자고용보험"),
        "행 85 일반 칸 「자영업자 고용보험」은 113쪽에 있다"
    );
}

#[test]
fn ending_span_line_after_stored_reset_opens_the_next_page_fragment() {
    let core = load();
    let first = fragment(&core, PAGE_113);
    let next = fragment(&core, PAGE_114);
    let (_, _, span_top, text, _) = span_cell(&next).expect("114쪽 조각에 행 84 병합 칸 이어짐");
    assert_eq!(
        text, "명시",
        "114쪽 이어진 조각은 되감긴 줄 「명시」만 담는다"
    );

    // 행 85 일반 칸 내용은 114쪽에서 되풀이하지 않는다.
    assert!(
        !next
            .cells
            .iter()
            .any(|(row, span, _, text, _)| *row == 85 && *span == 1 && !text.is_empty()),
        "행 85 일반 칸 내용은 114쪽에 되풀이되지 않는다: {:?}",
        next.cells
            .iter()
            .filter(|(row, ..)| *row == 85)
            .collect::<Vec<_>>()
    );
    // 「명시」 다음에 행 86 「국토부」가 온다.
    let (_, _, ministry_top, ..) = next
        .cells
        .iter()
        .find(|(row, _, _, text, _)| *row == 86 && text == "국토부")
        .expect("114쪽 행 86 「국토부」");
    assert!(
        span_top < ministry_top,
        "이어진 병합 칸({span_top:.2})이 행 86({ministry_top:.2}) 위에 온다"
    );

    // 두 조각을 합치면 칸 내용이 빠짐·겹침 없이 원문과 같다.
    let (_, _, _, before, _) = span_cell(&first).expect("113쪽 병합 칸");
    assert_eq!(format!("{before}{text}"), "지원대상:소상공인,자영업자명시");
}

/// 69쪽은 앞쪽에서 시작한 병합 행 블록의 마지막 일반 칸을 이어받는다.
/// 한컴 2020 Print와 원본 Center 셀에서 확인한 여섯 줄의 위아래 여백 관계다.
#[test]
fn completed_ordinary_cell_in_continued_row_block_keeps_center_alignment() {
    let core = load();
    let tree = core.build_page_render_tree(68).expect("69쪽 배치");
    fn find_cell(node: &RenderNode) -> Option<&RenderNode> {
        if let RenderNodeType::Table(table) = &node.node_type {
            if table.section_index == Some(1)
                && table.para_index == Some(811)
                && table.cell_context.is_none()
            {
                return node.children.iter().find(|child| {
                    matches!(&child.node_type, RenderNodeType::TableCell(cell)
                        if cell.row == 3 && cell.col == 2 && cell.row_span == 1)
                });
            }
        }
        node.children.iter().find_map(find_cell)
    }
    let cell = find_cell(&tree.root).expect("행 3 열 2의 이어받기 칸");
    let lines: Vec<_> = cell
        .children
        .iter()
        .filter(|child| matches!(child.node_type, RenderNodeType::TextLine(_)))
        .collect();
    assert_eq!(lines.len(), 6);
    let top = lines[0].bbox.y - cell.bbox.y;
    let last = lines.last().expect("마지막 줄");
    let bottom = cell.bbox.y + cell.bbox.height - (last.bbox.y + last.bbox.height);
    assert!(top > 0.0 && bottom > 0.0);
    assert!(
        (top - bottom).abs() <= 1.0,
        "위 {top:.3}px, 아래 {bottom:.3}px"
    );
}
