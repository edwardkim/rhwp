//! 관계형·고정형. 문서 #529: 단 구역이 잇따르는 보고서에서 닫힌 구역의 높이, 단마다 고르게 나눈 줄, 줄 간격 0인 빈 문단, 구역 파일 안에서 다시 시작하는 구역을 검사한다. 줄의 순서와 단 소속, 구역 사이 간격은 관계형, 전체 쪽수는 고정형이다.
//! 주석 갱신 2027-01-02 15:34 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! river-load-monitoring-report.hwpx: 전체 116쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 5쪽 100.00% / 100.00%, 8쪽 100.00% / 99.09%, 10쪽 100.00% / 100.00%
//!   전쪽 최저: Native 98.91% (66쪽) / fresh WASM 98.26% (36쪽)
//! zero-line-zone-ends.hwpx 26쪽, column-zone-openers.hwpx 14쪽, column-zone-balance.hwpx 6쪽(모두 인쇄본과 같음).
//!   모든 쪽 Native / fresh WASM: 100.00% / 100.00%
//! 증거: mydocs/pr/assets/issue_529_column_zone_report/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs529/river-load-monitoring-report.hwpx";
const ZERO_LINES: &str = "samples/docs529/zero-line-zone-ends.hwpx";
const OPENERS: &str = "samples/docs529/column-zone-openers.hwpx";
const BALANCE: &str = "samples/docs529/column-zone-balance.hwpx";

/// `printed`는 한글 2020 인쇄본의 쪽수.
fn open(sample: &str, printed: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), printed, "{sample}");
    core
}

/// 1부터 세는 쪽의 글줄을 위에서부터 모은다. 글 사이 공백은 지운다.
fn lines(core: &DocumentCore, page: u32) -> Vec<(String, BoundingBox)> {
    fn text(node: &RenderNode, out: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            out.extend(run.text.chars().filter(|ch| !ch.is_whitespace()));
        }
        node.children.iter().for_each(|child| text(child, out));
    }
    fn walk(node: &RenderNode, out: &mut Vec<(String, BoundingBox)>) {
        if let RenderNodeType::TextLine(_) = &node.node_type {
            let mut line = String::new();
            text(node, &mut line);
            if !line.is_empty() {
                out.push((line, node.bbox));
            }
        } else {
            node.children.iter().for_each(|child| walk(child, out));
        }
    }
    let tree = core.build_page_render_tree(page - 1).expect("page");
    let mut found = Vec::new();
    walk(&tree.root, &mut found);
    found.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    found
}

fn find<'a>(lines: &'a [(String, BoundingBox)], start: &str) -> &'a BoundingBox {
    let mut found = lines.iter().filter(|(text, _)| text.starts_with(start));
    let line = found.next().unwrap_or_else(|| panic!("{start}: {lines:?}"));
    assert!(found.next().is_none(), "{start} 이 두 번 나온다");
    &line.1
}

#[test]
fn docs_529_zero_lines_give_a_zone_only_the_height_of_its_last_line() {
    let core = open(ZERO_LINES, 26);
    // 쪽마다 글 앞에 놓은 줄 간격 0 문단이 단 구역을 몇 번 닫는가(한글 2020 인쇄본에서 글이 내려간
    // 줄 수). 개체 문단이 몇 개든 한 구역에 한 줄이고, 글이 바로 뒤따르면 내려가지 않는다.
    let closed = "11111111000111121020000011";
    let line_height = 240.0 / 75.0;
    // T~Z 쪽은 줄 간격 0 문단이 첫 글줄과 둘째 글줄 사이에 있다.
    let first = |page: u32| {
        let name = char::from(b'A' + (page - 1) as u8);
        let found = lines(&core, page);
        let line = find(&found, &format!("{name}0abcdef")).y;
        if (20..=26).contains(&page) && name != 'W' {
            line - find(&found, &format!("{name}xabcdef")).y
        } else {
            line
        }
    };
    let (page_top, after_text) = (first(18), first(24));
    for (page, count) in (1u32..).zip(closed.bytes()) {
        let origin = if page >= 20 && page != 23 {
            after_text
        } else {
            page_top
        };
        let moved = first(page) - origin;
        let expected = f64::from(count - b'0') * line_height;
        assert!(
            (moved - expected).abs() < 0.3,
            "{page}쪽: {moved} / {expected}"
        );
    }
}

#[test]
fn docs_529_the_next_zone_starts_right_below_the_last_line_of_a_closed_zone() {
    let core = open(OPENERS, 14);
    // 11·12쪽은 단 구역이 없고 13쪽은 구역의 둘째 문단이라 단이 나뉘는 쪽만 본다.
    for page in (1..=10).chain([14]) {
        let found = lines(&core, page);
        let (left, right) = (find(&found, "-목"), find(&found, "차-"));
        assert!(
            (left.y - right.y).abs() < 0.1,
            "{page}쪽: 두 단의 첫 줄 높이가 다르다"
        );
        assert!(
            left.x + 1.0 < right.x,
            "{page}쪽: 두 제목이 다른 단에 있어야 한다"
        );
        let end = find(&found, "END");
        let gap = end.y - (left.y + left.height);
        // 줄 간격이 160% 여도, 고정 30pt 여도 마지막 줄의 뒤 간격은 다음 구역을 밀지 않는다.
        assert!(gap.abs() < 0.5, "{page}쪽: 다음 구역이 {gap}px 떨어졌다");
    }
}

#[test]
fn docs_529_a_zone_closed_on_the_same_page_shares_its_lines_between_columns() {
    let core = open(BALANCE, 6);
    for page in 2..=4 {
        let found = lines(&core, page);
        let at = |n: u32| find(&found, &format!("P{n}-"));
        for (left, right) in [(1, 4), (2, 5)] {
            assert!(
                (at(left).y - at(right).y).abs() < 0.1,
                "{page}쪽 P{left}·P{right}"
            );
            assert!(at(left).x + 1.0 < at(right).x, "{page}쪽 P{left}·P{right}");
        }
        assert!(at(1).y < at(2).y && at(2).y < at(3).y && (at(1).x - at(3).x).abs() < 0.1);
        assert!(
            find(&found, "END").y >= at(3).y + at(3).height - 0.5,
            "{page}쪽"
        );
    }
}

#[test]
fn docs_529_the_report_keeps_its_two_column_titles_and_running_headers_in_place() {
    let core = open(REPORT, 116);
    // 차례 제목은 단 구역 하나에서 왼쪽 단과 오른쪽 단의 첫 줄에 나뉘어 놓인다.
    let contents = lines(&core, 5);
    let (left, right) = (find(&contents, "-목"), find(&contents, "차-"));
    assert!((left.y - right.y).abs() < 0.1 && left.x + 1.0 < right.x);
    assert!(find(&contents, "제1장").y > left.y + left.height);

    // 머리글은 안쪽 구역 정의가 나뉜 쪽들에서도 같은 높이에 놓인다.
    let (survey, results) = (lines(&core, 8), lines(&core, 10));
    let header = "오염총량관리배출및삭감시설수질모니터링용역";
    assert!((find(&survey, header).y - find(&results, header).y).abs() < 0.1);

    // 저장된 줄 나눔대로 `완료(2022.1.24.)` 뒤에서 줄이 바뀐다.
    let (note, rest) = (
        find(&survey, "※남서울파크힐의"),
        find(&survey, "하여2022년"),
    );
    assert!(rest.y > note.y + note.height - 0.5 && rest.x > note.x);

    // 결과 쪽은 시설 네 곳의 제목이 두 단에 둘씩 같은 높이로 놓인다.
    for (left, right) in [
        ("성남수질복원센터", "판교수질복원센터"),
        ("한국남동발전(주)분당복합", "한국수자원공사성남정수장"),
    ] {
        let (left, right) = (find(&results, left), find(&results, right));
        assert!((left.y - right.y).abs() < 0.1 && left.x + 1.0 < right.x);
    }
}
