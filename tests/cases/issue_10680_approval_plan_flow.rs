//! 관계형·고정형. 결재문서의 나란한 자리차지 표, 낮은 글자처럼 취급 표의 줄, 표 뒤 저장 좌표와
//! HY신명조 글머리 ⦁의 전진 (#10680).
//! 주석 갱신: 2026-12-23 17:09 KST (새 파일)
//! 측정: 2026-12-23, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. WASM에는 Native와 같은 함초롬 글꼴 프로그램을 공급했다.
//! 전체 6쪽 일치. Native 쪽별 100.00·98.04·99.75·99.70·99.68·99.95(최저 98.04), fresh WASM
//! 100.00·98.09·99.95·99.75·99.89·99.98(최저 98.09). 수정 전 Native 최저는 25.29다.
//! 증거: `mydocs/pr/assets/issue_10680/{native,wasm}/approval-plan-flow_silhouette.tsv`.
//!
//! 입력 `samples/issue10680/approval-plan-flow.hwpx`는 10k 오라클 36300012 결재문서(한컴오피스 2020
//! 저장, 6쪽)의 글을 중립 문자로, 그림을 단색으로 바꾼 파생본이다. 문단·표·글자모양 속성과 저장
//! 줄은 원본 그대로다. 기준 `pdf/issue10680/approval-plan-flow-2020.pdf`는 이 파생본을 한/글
//! 2020(11.0.0.9172)으로 Print한 것이다(6쪽).
//!
//! 기대값은 원본 속성과 저장 줄에서 정한다.
//! - 문단 0: 가로로 떨어진 자리차지 표 둘의 세로 오프셋은 3843·3772 HU다. 둘째 표가 조금 위에
//!   있어도 나란히 놓인다. 다음 문단 저장 vpos 17312 = 3772 + 138 + 13264 + 138.
//! - 문단 4의 둘째 줄은 글자 크기보다 낮은 표가 차지한다. 뒤 문단은 저장 줄 높이만큼만 내려가고
//!   문단 16은 1쪽에 남는다.
//! - 3쪽의 글자처럼 취급 표 셋과 뒤 문단은 저장 vpos 차이를 그대로 따른다.
//! - 4쪽 글머리 `⦁`(U+2981)은 HY신명조 14pt다. H2MJSM.TTF에 없는 글자라 한/글은 한컴바탕으로
//!   찍고 1em 뒤(18.56px 관측, 1em 18.67px)에서 다음 글자를 시작한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10680/approval-plan-flow.hwpx";
const HU: f64 = 96.0 / 7200.0;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

#[derive(Default)]
struct Page {
    /// 표 밖 글줄 (문단, 위끝).
    lines: Vec<(usize, f64)>,
    /// 본문 표 (문단, 컨트롤, 상자).
    tables: Vec<(usize, usize, BoundingBox)>,
}

impl Page {
    fn line(&self, para: usize) -> f64 {
        self.lines
            .iter()
            .find(|line| line.0 == para)
            .unwrap_or_else(|| panic!("문단 {para} 글줄 없음: {:?}", self.lines))
            .1
    }
    fn table(&self, para: usize, control: usize) -> BoundingBox {
        self.tables
            .iter()
            .find(|table| (table.0, table.1) == (para, control))
            .unwrap_or_else(|| panic!("문단 {para} 표 {control} 없음"))
            .2
    }
}

fn page(core: &DocumentCore, index: u32) -> Page {
    fn walk(node: &RenderNode, out: &mut Page) {
        match &node.node_type {
            RenderNodeType::Table(table) => {
                if let (Some(para), Some(control)) = (table.para_index, table.control_index) {
                    out.tables.push((para, control, node.bbox));
                }
                return;
            }
            RenderNodeType::TextLine(line) => {
                if let Some(para) = line.para_index {
                    out.lines.push((para, node.bbox.y));
                }
            }
            _ => {}
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let tree = core.build_page_render_tree(index).expect("render tree");
    let mut out = Page::default();
    walk(&tree.root, &mut out);
    out
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "{what}: {actual:.2}, 기대 {expected:.2}"
    );
}

#[test]
fn separated_floats_stay_side_by_side_in_either_vertical_order() {
    let core = load();
    assert_eq!(core.page_count(), 6, "한/글 2020 Print 전체 쪽수");
    let first = page(&core, 0);
    let (left, right) = (first.table(0, 2), first.table(0, 3));
    assert!(left.x + left.width <= right.x, "두 표는 가로로 떨어져 있다");
    close(left.y - right.y, (3843.0 - 3772.0) * HU, "두 표 오프셋 차");
    // 저장 좌표에서 문단 2(19232)는 오른쪽 표의 바깥 아래끝(17312) 뒤에 있다.
    close(
        first.line(2) - right.y,
        f64::from(19232 - 3772 - 138) * HU,
        "표 뒤 문단",
    );
    // 쪽 나눔도 두 표를 한 띠로 센다. 쌓은 높이로 세면 문단 16이 2쪽으로 넘어간다.
    let second = page(&core, 1);
    assert_eq!(first.lines.last().map(|l| l.0), Some(16), "1쪽 마지막 문단");
    assert_eq!(second.lines.first().map(|l| l.0), Some(17), "2쪽 첫 문단");
}

#[test]
fn low_inline_table_keeps_its_stored_line_and_the_page_tail() {
    let core = load();
    let (first, second) = (page(&core, 0), page(&core, 1));
    // 문단 4 둘째 줄(vpos 35517)을 지나 문단 5(37597)부터 문단 14(57357)까지 저장 간격을 지킨다.
    for (para, vpos) in [(5, 37597), (6, 39677), (12, 52157), (14, 57357)] {
        close(
            first.line(para) - first.line(2),
            f64::from(vpos - 19232) * HU,
            &format!("문단 {para}"),
        );
    }
    let band = first.table(4, 1);
    assert!(band.y >= first.table(4, 0).y + first.table(4, 0).height);
    assert!(
        band.y + band.height <= first.line(5),
        "낮은 표는 자기 줄 안에 있다"
    );
    assert_eq!(first.lines.last().map(|l| l.0), Some(16), "1쪽 마지막 문단");
    assert_eq!(second.lines.first().map(|l| l.0), Some(17), "2쪽 첫 문단");
}

#[test]
fn stored_axis_survives_inline_tables() {
    let third = page(&load(), 2);
    let origin = third.line(20);
    for (para, vpos) in [
        (22, 25017),
        (23, 27717),
        (25, 34850),
        (26, 37730),
        (27, 40610),
        (30, 48603),
        (36, 65523),
        (37, 68403),
    ] {
        close(
            third.line(para) - origin,
            f64::from(vpos - 17684) * HU,
            &format!("문단 {para}"),
        );
    }
    // 같은 속성의 표 셋도 자기 줄과 같은 간격으로 놓인다.
    let base = third.table(21, 0).y;
    for (para, vpos) in [(24, 30237), (28, 43310)] {
        close(
            third.table(para, 0).y - base,
            f64::from(vpos - 20204) * HU,
            &format!("표 {para}"),
        );
    }
}

#[test]
fn missing_bullet_glyph_advances_by_the_supplier_width() {
    fn walk(node: &RenderNode, gaps: &mut Vec<f64>) {
        for pair in node.children.windows(2) {
            if let RenderNodeType::TextRun(run) = &pair[0].node_type {
                if run.text == "\u{2981}" {
                    gaps.push(pair[1].bbox.x - pair[0].bbox.x);
                }
            }
        }
        for child in &node.children {
            walk(child, gaps);
        }
    }
    let tree = load().build_page_render_tree(3).expect("render tree");
    let mut gaps = Vec::new();
    walk(&tree.root, &mut gaps);
    assert_eq!(gaps.len(), 3, "표의 글머리 세 줄");
    for gap in gaps {
        close(gap, 1400.0 * HU, "14pt 글머리 전진");
    }
}

#[test]
fn merged_row_double_border_remains_continuous_across_the_table() {
    fn find_table(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::Table(t) if t.row_count == 5 && t.col_count == 4)
        {
            return Some(node);
        }
        node.children.iter().find_map(find_table)
    }

    let tree = load().build_page_render_tree(3).expect("4쪽 렌더 트리");
    let table = find_table(&tree.root).expect("5행 4열 표");
    let merged = table.children.iter().find(|child| {
        matches!(&child.node_type, RenderNodeType::TableCell(c) if c.row == 1 && c.col == 0 && c.col_span == 3)
    }).expect("둘째 행의 가로 병합 셀");
    let boundary = merged.bbox.y + merged.bbox.height;
    let mut above = Vec::new();
    let mut below = Vec::new();
    for child in &table.children {
        if let RenderNodeType::Line(line) = &child.node_type {
            if (line.y1 - line.y2).abs() <= 0.01 && (line.y1 - boundary).abs() < 1.0 {
                let segments = if line.y1 < boundary {
                    &mut above
                } else {
                    &mut below
                };
                segments.push((line.x1.min(line.x2), line.x1.max(line.x2)));
            }
        }
    }
    for (name, mut segments) in [("위 이중선", above), ("아래 이중선", below)] {
        segments.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut covered = table.bbox.x;
        for (start, end) in segments {
            assert!(
                start <= covered + 0.5,
                "{name}의 단절: {covered:.2}~{start:.2}"
            );
            covered = covered.max(end);
        }
        assert!(
            covered >= table.bbox.x + table.bbox.width - 0.5,
            "{name}이 표 끝까지 이어져야 한다"
        );
    }
}
