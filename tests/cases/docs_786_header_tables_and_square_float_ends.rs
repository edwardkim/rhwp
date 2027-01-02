//! 관계형·고정형. 문서 #786의 머리말 표, 쪽을 넘는 어울림 표와 그 뒤 문단, 세로축 이름이 도는 WMF 차트를 검사한다.
//! 주석 갱신 2027-01-02T12:31:55+09:00
//! 관계형은 표와 캡션·뒤 문단의 쪽 소속과 순서, 차트 글자가 도는 방향이고, 고정형은 한글 2020 인쇄본의
//! 글줄·괘선 자리(±2px)와 쪽수다.
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 기준 pdf/docs786/fire-truck-service-life-float-tables-2020.pdf(한글 2020 11.0.0.9172 Print), 전체 14쪽.
//!   Native / fresh WASM: 1쪽 99.97 / 99.90, 2쪽 99.97 / 99.89, 3쪽 98.91 / 98.92, 4쪽 100.00 / 100.00, 5쪽 99.98 / 99.12, 6쪽 99.99 / 99.95, 7쪽 100.00 / 100.00,
//!   8쪽 100.00 / 100.00, 9쪽 100.00 / 99.95, 10쪽 100.00 / 100.00, 11쪽 99.99 / 100.00, 12쪽 99.99 / 100.00, 13쪽 100.00 / 99.99, 14쪽 100.00 / 100.00.
//!   전쪽 최저 Native 98.91, fresh WASM 98.92.
//! 입력은 301쪽 소방자동차·공기호흡기 내용연수 보고서에서 결함이 있던 쪽과 그 앞뒤를 잘라 한글 2020으로
//! 저장한 HWP다.
//! 증거: mydocs/pr/assets/issue_786_header_tables_and_square_float_ends/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine as _;
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

/// 글줄 하나. `baseline`은 첫 글자 조각의 기준선, `cell`은 그 글줄을 담은 가장 안쪽 칸이다.
struct Line {
    text: String,
    x: f64,
    baseline: f64,
    last_run_x: f64,
    cell: Option<BoundingBox>,
}

fn collect(node: &RenderNode, cell: Option<BoundingBox>, out: &mut Vec<Line>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let runs: Vec<_> = node
            .children
            .iter()
            .filter_map(|child| match &child.node_type {
                RenderNodeType::TextRun(run) => Some((child.bbox, run)),
                _ => None,
            })
            .collect();
        if let (Some((first, run)), Some((last, _))) = (runs.first(), runs.last()) {
            out.push(Line {
                text: runs.iter().map(|(_, run)| run.text.as_str()).collect(),
                x: first.x,
                baseline: first.y + run.baseline,
                last_run_x: last.x,
                cell,
            });
        }
    }
    let cell = match node.node_type {
        RenderNodeType::TableCell(_) => Some(node.bbox),
        _ => cell,
    };
    node.children
        .iter()
        .for_each(|child| collect(child, cell, out));
}

fn near(name: &str, actual: f64, print: f64) {
    assert!(
        (actual - print).abs() <= 2.0,
        "{name} {actual:.2}, 한글 {print:.2}"
    );
}

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/docs786/fire-truck-service-life-float-tables.hwp");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

/// `page`쪽(1부터)의 글줄.
fn lines(core: &DocumentCore, page: u32) -> Vec<Line> {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let mut out = Vec::new();
    collect(&tree.root, None, &mut out);
    out
}

fn find<'a>(lines: &'a [Line], page: u32, text: &str) -> &'a Line {
    lines
        .iter()
        .find(|line| line.text.contains(text))
        .unwrap_or_else(|| panic!("{page}쪽에 {text:?} 줄이 없다"))
}

/// 종이 기준으로 놓은 머리말 표는 짝수 쪽에서도 종이 왼쪽 끝에서 잰다.
#[test]
fn docs_786_a_paper_anchored_header_table_is_measured_from_the_paper() {
    let core = open();
    for page in [2, 4, 6, 8, 10, 12, 14] {
        let found = lines(&core, page);
        let title = find(&found, page, "내용연수 재설정을 위한 실증적 연구용역");
        near(&format!("{page}쪽 머리말 제목 왼쪽"), title.x, 214.0);
    }
}

/// 작은 오른쪽 삼각 머리표(U+F02FA)는 글자 크기만큼 자리를 차지한다.
#[test]
fn docs_786_the_triangle_bullet_advances_one_em() {
    let found = lines(&open(), 1);
    let line = find(&found, 1, "외관위주 포괄적");
    near("1쪽 머리표 뒤 본문의 왼쪽", line.last_run_x, 252.2);
}

/// 쪽 맨 위 본문과 글자처럼 취급한 표·그림 뒤의 글줄이 인쇄본의 기준선에 놓인다.
#[test]
fn docs_786_body_lines_keep_the_printed_baselines() {
    let core = open();
    for (page, text, print) in [
        (3, "고압가스안전관리법 중 공기호흡기 용기", 159.8),
        (7, "기 충전 시 오일이 유입되어", 1022.2),
        (11, "화이어텍", 1023.5),
    ] {
        let found = lines(&core, page);
        let line = find(&found, page, text);
        near(&format!("{page}쪽 {text:?} 기준선"), line.baseline, print);
    }
}

/// 한 쪽에 들어가는 어울림 표는 캡션과 함께 다음 쪽으로 옮기고 나누지 않는다.
#[test]
fn docs_786_a_square_table_that_fits_the_next_page_is_not_split() {
    let core = open();
    assert_eq!(core.page_count(), 14, "한글 2020 인쇄본의 쪽수");
    let before = lines(&core, 8);
    near(
        "8쪽 마지막 본문 기준선",
        find(&before, 8, "계약제도들의 장․단점을 정리한 것임").baseline,
        816.8,
    );
    assert!(!before.iter().any(|line| line.text.contains("단점 비교")));
    let table = lines(&core, 9);
    let caption = find(&table, 9, "구매 계약제도들의 장․단점 비교");
    near("9쪽 캡션 기준선", caption.baseline, 146.7);
    let last = table
        .iter()
        .filter(|line| line.cell.is_some())
        .max_by(|a, b| a.baseline.total_cmp(&b.baseline))
        .expect("9쪽 표의 글줄");
    assert_eq!(last.text.trim(), "가 가능함.");
    near("9쪽 표의 마지막 줄 기준선", last.baseline, 1014.6);
    let cell = last.cell.expect("표 안의 줄");
    near("9쪽 표의 아래끝", cell.y + cell.height, 1024.6);
    let after = lines(&core, 10);
    near(
        "10쪽 첫 본문 기준선",
        find(&after, 10, "중소기업간 경쟁제품은").baseline,
        199.2,
    );
    assert!(
        after
            .iter()
            .all(|line| line.cell.is_none() || line.baseline < 140.0),
        "표는 10쪽으로 이어지지 않는다"
    );
}

/// 쪽을 넘는 어울림 표는 앞 조각이 본문 아래끝에서 닫히고, 뒤 문단은 끝 조각 아래의 저장 자리에서 시작한다.
#[test]
fn docs_786_a_split_square_table_closes_both_fragments_where_printed() {
    let core = open();
    let first = lines(&core, 13);
    let closing = find(&first, 13, "정도 해소할 수 있음.")
        .cell
        .expect("표 안의 줄");
    near("13쪽 마지막 행 위끝", closing.y, 879.2);
    near("13쪽 마지막 행 아래끝", closing.y + closing.height, 1024.6);

    let second = lines(&core, 14);
    let row = find(&second, 14, "일반경쟁계약에 비하여 행정소요시간이")
        .cell
        .expect("표 안의 줄");
    near("14쪽 첫 내용 행 위끝", row.y, 158.7);
    near("14쪽 첫 내용 행 아래끝", row.y + row.height, 241.0);
    let table_end = second
        .iter()
        .filter_map(|line| line.cell)
        .map(|cell| cell.y + cell.height)
        .fold(0.0, f64::max);
    near("14쪽 표의 아래끝", table_end, 608.5);
    for (text, print) in [
        ("결과 발생할 수 있음.", 873.8),
        ("대기업의 침입으로 인한", 912.6),
        ("수요기관의 지나친 옵션이나", 990.6),
    ] {
        let line = find(&second, 14, text);
        assert!(line.cell.is_none() && line.baseline > table_end);
        near(&format!("14쪽 {text:?} 기준선"), line.baseline, print);
    }
}

/// 세로축이 위로 가는 창의 `CLIP_LH_ANGLES` 글꼴은 화면에서 반대로 돈다. 인쇄본의 세로축 이름은
/// 아래에서 위로 읽힌다.
#[test]
fn docs_786_the_chart_axis_title_reads_upward() {
    fn charts(node: &RenderNode, out: &mut Vec<String>) {
        if let RenderNodeType::RawSvg(raw) = &node.node_type {
            for part in raw.svg.split("data:image/svg+xml;base64,").skip(1) {
                let data = part.split('"').next().unwrap();
                let data = base64::engine::general_purpose::STANDARD.decode(data);
                out.push(String::from_utf8(data.expect("base64 그림")).expect("UTF-8 그림"));
            }
        }
        node.children.iter().for_each(|child| charts(child, out));
    }
    let core = open();
    let tree = core.build_page_render_tree(5).expect("render tree");
    let mut found = Vec::new();
    charts(&tree.root, &mut found);
    assert!(!found.is_empty(), "6쪽에 차트가 없다");
    let mut titles = 0;
    for svg in &found {
        let document = roxmltree::Document::parse(svg).expect("차트 SVG");
        for node in document.descendants().filter(|n| n.has_tag_name("text")) {
            let Some(turn) = node
                .attribute("transform")
                .and_then(|value| value.strip_prefix("rotate("))
            else {
                continue;
            };
            let angle: f64 = turn.split(',').next().unwrap().trim().parse().unwrap();
            if angle != 0.0 {
                titles += 1;
                assert_eq!(angle.rem_euclid(360.0), 270.0, "세로축 이름이 도는 방향");
            }
        }
    }
    assert!(titles > 0, "도는 글자가 없다");
}
