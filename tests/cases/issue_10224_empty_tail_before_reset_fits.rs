//! 관계형·고정형 회귀. 쪽 끝 빈 줄의 문단 간격과 후속 표의 행·셀 이월 (#10224).
//! 주석 갱신 일시 2026-12-12T23:24:25+09:00
//! 직전 파일 변경 커밋 2026-12-12T19:26:32+09:00 (bedce3c1591c6e2cef4115fcd0acc8f9ed8efda8)
//! 측정일: 2026-12-12 (KST, 쪽별 TSV 생성일). 측정 소스: `58bc193ce9d776950e8f5b64164ac78b3ea78b7a`.
//! 독립 한컴오피스 2020 Print PDF와 `scripts/visual_sweep.py --silhouette-only`로 비교했다.
//! 인쇄 프로필, `--compat 2022`, PDFium 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`).
//! 각 수치는 Native Skia / fresh WASM 순서이며 두 출력과 기준 PDF의 전체 쪽수가 일치한다.
//! - 산업안전보건교육 요령 HWP `safety` 총 14쪽, 전쪽 최저 98.92%/98.91%.
//!   8쪽 99.96%/99.94%, 9쪽 99.86%/99.86%, 10쪽 99.45%/99.45%,
//!   11쪽 99.91%/99.84%, 12쪽 98.92%/98.91%.
//! - 빈 문단 서식 변경 HWP `tail_spacing` 총 15쪽, 전쪽 최저 98.79%/98.82%.
//!   8쪽 99.96%/99.94%, 9쪽 99.26%/99.21%, 10쪽 100.00%/100.00%,
//!   11쪽 99.47%/99.47%, 12쪽 99.94%/99.86%.
//! - 한컴 재저장 HWPX `normalized-tail_spacing` 총 15쪽, 전쪽 최저 98.79%/98.82%.
//!   8쪽 99.96%/99.94%, 9쪽 100.00%/100.00%, 10쪽 100.00%/100.00%,
//!   11쪽 99.98%/99.98%, 12쪽 99.94%/99.86%.
//!
//! 근거: [쪽별 수치와 PNG 해시](../../mydocs/pr/assets/planet6897-20261212/maintainer/pages.tsv),
//! [입력·독립 인쇄와 비교 조건](../../mydocs/pr/assets/planet6897-20261212/maintainer/README.md).
//!
//! 원본 `samples/issue10224/industrial_safety_education_guide.hwp`(HWP 5.0, 한/글 2010 저장, 14쪽)와
//! 같은 원본의 한/글 2020 Print `pdf/issue10224/industrial_safety_education_guide-hancom2020.pdf`.
//! 기대값은 저장 사다리(HWPUNIT)와 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   인쇄 8쪽 (본문 높이 914.7px = 68602 HU)
//!   pi 91 「※ 교육방법 …」 vpos 52943
//!   pi 92~94 빈 문단 vpos 55523 · 58103 · 60683 (간격 2580 HU = 34.4px, 검사 대상)
//!   pi 95 빈 문단 vpos 62763, 끝 65163 HU = 868.8px  → 빈 줄 네 개 모두 본문 안
//!   pi 96 「참고2」 TAC 표 vpos 0 (선 높이 3580 HU = 47.7px, 868.8 + 47.7 > 914.7)
//!         → 한/글은 표와 뒤 제목 pi 98 을 다음 쪽 맨 위에 둔다
//! ```
//! 수정 전에는 빈 줄 네 개가 0 높이로 숨겨져 같은 y 에 겹치고, 「참고2」 표·제목이 8쪽에 남았다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10224/industrial_safety_education_guide.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 14;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(34px)보다 작다.
const TOLERANCE_PX: f64 = 0.5;
/// 「※ 교육방법」 줄과 빈 줄이 있는 인쇄 8쪽.
const TAIL_PAGE: u32 = 7;

fn document() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("원문 읽기")).expect("원문 열기");
    assert_eq!(
        core.page_count(),
        PRINT_PAGE_COUNT,
        "독립 Print 의 전체 쪽수"
    );
    core
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn body_line(root: &RenderNode, para: usize) -> Option<BoundingBox> {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.caption_owner.is_none()
                    && line.para_index == Some(para)
                    && line.line_index == Some(0))
        })
        .map(|node| node.bbox.clone())
}

fn table(root: &RenderNode, para: usize) -> Option<BoundingBox> {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.para_index == Some(para))
        })
        .map(|node| node.bbox.clone())
}

#[test]
fn fitting_empty_tail_lines_keep_their_stored_advance() {
    let root = document()
        .build_page_render_tree(TAIL_PAGE)
        .expect("8쪽")
        .root;
    // 빈 줄도 저장 줄 상자를 갖는다. 줄 사이 간격은 저장 vpos 차이와 같다.
    // reset 바로 앞 pi 95 는 잉크 없는 마지막 꼬리 줄이라 기존 경로가 줄 상자를 그리지 않는다.
    for (para, vpos, next_vpos) in [
        (91_usize, 52943_i32, 55523_i32),
        (92, 55523, 58103),
        (93, 58103, 60683),
    ] {
        let line = body_line(&root, para)
            .unwrap_or_else(|| panic!("8쪽 문단 {para} 줄 상자 없음(0 높이로 숨겨짐)"));
        let next = body_line(&root, para + 1)
            .unwrap_or_else(|| panic!("8쪽 문단 {} 줄 상자 없음(0 높이로 숨겨짐)", para + 1));
        let expected = f64::from(next_vpos - vpos) * PX_PER_HU;
        let actual = next.y - line.y;
        assert!(
            (actual - expected).abs() <= TOLERANCE_PX,
            "8쪽 문단 {} 줄이 문단 {para} 줄에서 {actual:.2}px 아래 (저장 간격 {expected:.2}px)",
            para + 1
        );
    }
    // reset 뒤 「참고2」 표와 제목은 이 쪽에 남지 않는다.
    assert!(table(&root, 96).is_none(), "「참고2」 표가 8쪽에 남음");
    assert!(
        body_line(&root, 98).is_none(),
        "「□「산업안전보건법…」 제목이 8쪽에 남음"
    );
}

#[test]
fn table_after_reset_opens_the_next_page() {
    let root = document()
        .build_page_render_tree(TAIL_PAGE + 1)
        .expect("9쪽")
        .root;
    let title_table = table(&root, 96).expect("9쪽에 「참고2」 표 없음(앞 쪽에 남음)");
    let heading = body_line(&root, 98).expect("9쪽 제목 줄");
    // 앞 쪽 꼬리의 줄은 이 쪽에 없고, 표가 제목보다 먼저 온다.
    for para in 88..=95 {
        assert!(
            body_line(&root, para).is_none(),
            "9쪽에 앞 쪽 문단 {para} 줄"
        );
    }
    assert!(
        title_table.y + title_table.height <= heading.y,
        "「참고2」 표 바닥 {:.2} 이 제목 줄 {:.2} 아래",
        title_table.y + title_table.height,
        heading.y
    );
    // 「참고2」 표가 이 쪽의 첫 본문이다(뒤 문단의 줄은 모두 표 위끝 아래).
    let first_body = nodes(&root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line)
                if line.caption_owner.is_none()
                    && line.para_index.is_some_and(|p| (96..200).contains(&p)) =>
            {
                Some(node.bbox.y)
            }
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    assert!(
        title_table.y <= first_body,
        "「참고2」 표 위 {:.2} 가 이 쪽 첫 본문 줄 {:.2} 보다 아래",
        title_table.y,
        first_body
    );
}

fn continuation_cell_lines(cell: &RenderNode) -> Vec<(Option<usize>, String)> {
    nodes(cell)
        .into_iter()
        .filter_map(|node| {
            let RenderNodeType::TextLine(line) = &node.node_type else {
                return None;
            };
            let text = nodes(node)
                .into_iter()
                .filter_map(|part| match &part.node_type {
                    RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                    _ => None,
                })
                .collect();
            Some((line.para_index, text))
        })
        .collect()
}

// 산업안전보건교육 요령 원본에서 92~94번 빈 문단에 기존 문단 모양 54를
// 적용하고 저장 줄 사다리만 다시 쌓는다. 한컴 2020 인쇄와 재저장 HWPX는
// 모두 9쪽 참고2, 10쪽 본표·후속 첫 행, 11~12쪽 분할, 12쪽 참고3이다.
#[test]
fn paragraph_spacing_carries_the_empty_line_and_moves_the_following_table() {
    let mut core = document();
    // 원본의 11쪽에서는 같은 두 칸이 한 조각이다. 각 문단의 글줄을
    // 보존해 조각별로 비교한다. 분할 위치는 간격 변경본의 독립 Print로 확인했다.
    let original = core.build_page_render_tree(10).expect("원본 11쪽");
    let table_101 = nodes(&original.root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(t)
            if t.section_index == Some(0) && t.para_index == Some(101) && t.cell_context.is_none())
        })
        .expect("원본 후속 표");
    let original_lines = [0, 1].map(|col| {
        let cell = table_101
            .children
            .iter()
            .find(|node| {
                matches!(&node.node_type, RenderNodeType::TableCell(c)
                if c.row == 7 && c.col == col)
            })
            .expect("원본 분할 대상 칸");
        continuation_cell_lines(cell)
    });

    let mut source = core.document().clone();
    let spacing = &source.doc_info.para_shapes[54];
    assert_eq!((spacing.spacing_before, spacing.spacing_after), (0, 3968));
    let paras = &mut source.sections[0].paragraphs;
    let prev = &paras[91].line_segs[0];
    let mut top = prev.vertical_pos + prev.line_height + prev.line_spacing;
    for para in &mut paras[92..=94] {
        assert!(para.text.is_empty() && para.controls.is_empty());
        para.para_shape_id = 54;
        let line = &mut para.line_segs[0];
        line.vertical_pos = top;
        top += line.line_height + line.line_spacing + spacing.spacing_after / 2;
    }
    paras[95].line_segs[0].vertical_pos = top;
    core.set_document(source);

    let mut owners = Vec::new();
    let mut fragments = Vec::new();
    let mut split_cells = Vec::new();
    for page in 0..core.page_count() {
        let root = core.build_page_render_tree(page).unwrap().root;
        for node in nodes(&root) {
            let RenderNodeType::Table(t) = &node.node_type else {
                continue;
            };
            let Some(para @ (96 | 99 | 101 | 106)) = t.para_index else {
                continue;
            };
            if t.cell_context.is_some() || t.section_index != Some(0) {
                continue;
            }
            owners.push((page + 1, para));
            if para == 101 {
                let rows: Vec<u16> = node
                    .children
                    .iter()
                    .filter_map(|child| match &child.node_type {
                        RenderNodeType::TableCell(cell) if cell.col == 0 => Some(cell.row),
                        _ => None,
                    })
                    .collect();
                fragments.push(rows);
                for child in &node.children {
                    if let RenderNodeType::TableCell(cell) = &child.node_type {
                        if cell.row == 7 {
                            split_cells.push((page + 1, cell.col, continuation_cell_lines(child)));
                        }
                    }
                }
            }
        }
        if page == 8 {
            let blank = body_line(&root, 95).expect("이월한 빈 줄");
            let title = table(&root, 96).expect("참고2");
            let heading = body_line(&root, 98).expect("참고2 제목");
            assert!(blank.y + blank.height <= title.y && title.y + title.height <= heading.y);
        }
        if page == 9 {
            let main = table(&root, 99).expect("교육 대상 표");
            let lead = body_line(&root, 100).expect("표 뒤 설명");
            let first = table(&root, 101).expect("후속 첫 행");
            assert!(main.y + main.height <= lead.y && lead.y + lead.height <= first.y);
        }
        if page == 11 {
            let prev = body_line(&root, 105).expect("참고3 직전 문단");
            let title = table(&root, 106).expect("참고3");
            assert!(prev.y + prev.height <= title.y);
        }
    }
    assert_eq!(
        owners,
        [
            (9, 96),
            (10, 99),
            (10, 101),
            (11, 101),
            (12, 101),
            (12, 106)
        ]
    );
    // 7행이 두 쪽에 걸쳐 이어진다. 첫 행은 10쪽에서 이미 수용했다.
    assert_eq!(fragments, [vec![0], (1..=7).collect(), (7..12).collect()]);
    // 한컴 2020 Print의 11쪽에서는 각 칸 첫 줄 하나만 남고, 12쪽은
    // 왼쪽 칸의 같은 문단 다음 줄과 오른쪽 칸의 다음 문단에서 이어진다.
    let cells: Vec<_> = split_cells
        .iter()
        .map(|(page, col, lines)| (*page, *col, lines.as_slice()))
        .collect();
    let [left, right] = &original_lines;
    assert_eq!(
        cells,
        [
            (11, 0, &left[..1]),
            (11, 1, &right[..1]),
            (12, 0, &left[1..]),
            (12, 1, &right[1..]),
        ],
        "7행 양쪽 칸의 문단·글줄 소속과 전체 내용 보존"
    );
    assert_eq!(left[0].0, left[1].0, "왼쪽 칸의 문단은 두 쪽에 걸친다");
    assert_ne!(right[0].0, right[1].0, "오른쪽 칸은 새 문단부터 이어진다");
    assert_eq!(left[0].1.trim(), "나. 전열면적이 3제곱미터");
    assert_eq!(left[1].1.trim(), "이하인 증기보일러");
    assert_eq!(
        right[0].1.trim(),
        "○ 기계 및 기기 점화장치 계측기의 점검에 관한 사항"
    );
    assert_eq!(right[1].1.trim(), "○ 열관리 및 방호장치에 관한 사항");
}
