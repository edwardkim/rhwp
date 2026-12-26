//! 관계형·고정형 — TAC 위아래 개체 제목 줄은 다음 쪽 첫 줄 저장 증거를 따른다(#10874). 쪽 소속은 관계형, 전체 쪽수는 고정형.
//! 주석 갱신: 2026-12-26 15:06 KST
//!
//! 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본
//! `samples/issue10874/cultural_heritage_recommendation.hwp`(국민권익위원회 권고문 「문화재
//! 보존관리 업무의 주요 문제점 개선방안」, 공개 행정 문서, HWP 5.0.2.4 저장 제품 미기록, 24쪽),
//! 기준 `pdf/issue10874/cultural_heritage_recommendation-2020.pdf`(한컴 2020 Print, 24쪽),
//! 보조 `pdf/issue10874/cultural_heritage_recommendation-2024.pdf`(한컴 2024 Print, 24쪽).
//!
//! - 수정 전 Native(stream/devel 23039c5b26, 한컴 2020): 23쪽 77.21, 24쪽 14.35, 24/24쪽.
//! - 수정 후 Native(한컴 2020): 23쪽 98.16, 24쪽 99.92, 24/24쪽(전쪽 최저 29.83, 4쪽).
//! - 수정 후 fresh WASM(한컴 2020): 23쪽 98.19, 24쪽 99.94, 24/24쪽(전쪽 최저 29.69, 4쪽).
//! - 13쪽(97.85)·19쪽(96.46) 은 수정 전후 같은 기존 차이다.
//! - 4쪽은 한컴 2020 이 목차 줄을 다시 나눠 쪽 번호를 다음 줄로 넘긴 차이로 수정 전후 같다.
//!   같은 원본의 한컴 2024 Print 와 저장 LineSeg 는 한 줄이며 rhwp 와 일치한다(2024 기준 4쪽 99.99).
//! - 증거: `mydocs/pr/assets/issue_10874/` 의 Native·fresh WASM TSV 와 PNG.
//!
//! 문단 238 은 TAC 위아래 개체 둘만 가진 한 줄 제목(lh 3370, ls 900)이다. 다음 문단 239 의
//! 저장 vpos 5270 = 3370 + 900 + 239 앞 간격 1000 이고, 한/글은 쪽 첫 줄을 vpos 0 으로 저장하므로
//! 저장본은 238 을 다음 쪽 맨 위에 두었다. 기대값은 이 저장 흐름과 한컴 Print 에서 정했다.
#![cfg(not(target_arch = "wasm32"))]

use std::process::Command;

use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

const SAMPLE: &str = "samples/issue10874/cultural_heritage_recommendation.hwp";

fn rhwp_bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// dump-pages 출력에서 쪽별 FullParagraph 문단 번호 목록을 얻는다.
fn pages() -> Vec<Vec<usize>> {
    let out = Command::new(rhwp_bin())
        .current_dir(repo_root())
        .args(["dump-pages", SAMPLE])
        .output()
        .expect("rhwp 실행");
    assert!(out.status.success(), "dump-pages 실패");
    let text = String::from_utf8_lossy(&out.stdout);
    let mut pages: Vec<Vec<usize>> = Vec::new();
    for line in text.lines() {
        if line.starts_with("=== 페이지 ") {
            pages.push(Vec::new());
        } else if let Some(rest) = line.trim_start().strip_prefix("FullParagraph  pi=") {
            let pi: usize = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .expect("문단 번호");
            pages.last_mut().expect("쪽 머리 뒤 문단").push(pi);
        }
    }
    pages
}

#[test]
fn tac_title_line_moves_to_the_page_its_successor_encodes() {
    let pages = pages();
    assert_eq!(pages.len(), 24, "한컴 2020·2024 Print 는 24쪽이다");
    let p23 = &pages[22];
    let p24 = &pages[23];
    assert_eq!(p23.last(), Some(&237), "23쪽은 문단 237 로 끝난다: {p23:?}");
    assert!(
        !p23.contains(&238),
        "제목 문단 238 은 23쪽에 남지 않는다: {p23:?}"
    );
    assert_eq!(
        p24.first(),
        Some(&238),
        "24쪽은 제목 문단 238 로 시작한다: {p24:?}"
    );
    assert_eq!(
        p24.get(1),
        Some(&239),
        "문단 239 는 제목 바로 뒤에 온다: {p24:?}"
    );
    let all: Vec<usize> = pages.iter().flatten().copied().collect();
    assert_eq!(
        all.iter().filter(|&&pi| pi == 238).count(),
        1,
        "제목 문단은 한 번만 놓인다"
    );
}

fn find_node(
    node: &RenderNode,
    matches: impl Fn(&RenderNode) -> bool + Copy,
) -> Option<&RenderNode> {
    if matches(node) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_node(child, matches))
}

#[test]
fn page_top_footnote_keeps_the_stored_before_space() {
    let mut core =
        DocumentCore::from_bytes(&std::fs::read(repo_root().join(SAMPLE)).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    let tree = core.build_page_render_tree(16).unwrap();
    let body = find_node(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .unwrap();
    let first = find_node(body, |node| {
        matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(189))
    }).unwrap();
    // 한컴 2024 Print 17쪽, 본문 시작 132.3px + 앞 간격 1000 HU.
    let offset = first.bbox.y - body.bbox.y;
    assert!(
        (offset - 1000.0 / 75.0).abs() < 0.1,
        "각주 참조 문단의 앞 간격: {offset}"
    );
}

#[test]
fn junggothic_square_and_space_keep_the_printed_title_origin() {
    let mut core =
        DocumentCore::from_bytes(&std::fs::read(repo_root().join(SAMPLE)).unwrap()).unwrap();
    for compat in [false, true] {
        core.set_hangul2024_compat(compat);
        for (page, title, expected) in
            [(12, "문화재 지정신청", 24.6), (22, "매장문화재 보호", 23.2)]
        {
            let tree = core.build_page_render_tree(page).unwrap();
            let square = find_node(&tree.root, |node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.starts_with('￭'))
            }).unwrap();
            let text = find_node(&tree.root, |node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.starts_with(title))
            }).unwrap();
            let advance = text.bbox.x - square.bbox.x;
            assert!(
                (advance - expected).abs() < 0.5,
                "{}쪽 기호와 공백의 폭: {advance}",
                page + 1
            );
        }
    }
}

#[test]
fn mixed_weight_footnote_paragraph_keeps_the_stored_line_break() {
    let mut core =
        DocumentCore::from_bytes(&std::fs::read(repo_root().join(SAMPLE)).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    let tree = core.build_page_render_tree(18).unwrap();
    let body = find_node(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .unwrap();
    let second = find_node(body, |node| {
        matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(213) && line.line_index == Some(1))
    }).unwrap();
    // 2024 Print 19쪽에서 각주 11을 담은 첫 줄의 다음 줄은 '산출하기'로 시작한다.
    let text = find_node(second, |node| {
        matches!(&node.node_type, RenderNodeType::TextRun(run) if !run.text.trim().is_empty())
    }).unwrap();
    let RenderNodeType::TextRun(run) = &text.node_type else {
        unreachable!()
    };
    assert!(
        run.text.starts_with("산출하기"),
        "둘째 줄 첫 글자: {:?}",
        run.text
    );
}

#[test]
fn toc_leaders_wrap_only_with_the_wider_print_period() {
    let bytes = std::fs::read(repo_root().join(SAMPLE)).unwrap();
    for compat in [false, true] {
        let mut core = DocumentCore::from_bytes(&bytes).unwrap();
        core.set_hangul2024_compat(compat);
        let tree = core.build_page_render_tree(3).unwrap();
        let run = |text: &str| {
            find_node(&tree.root, |node| {
                matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.trim() == text)
            }).unwrap().bbox
        };
        let title = run("추진배경 및 경과");
        let number = run("1");
        if compat {
            assert!(number.x > title.x + title.width);
            assert!((number.y - title.y).abs() < title.height);
        } else {
            assert!(number.x < title.x);
            assert!(number.y > title.y + title.height);
            let next = run("제도운영 현황");
            // 재조판한 두 줄의 높이와 문단 사이의 저장 간격을 모두 보존한다.
            let stored_distance = 5100.0 / 75.0;
            let extra_line = 2.0 * number.height;
            assert!((next.y - title.y - stored_distance - extra_line).abs() < 0.5);
        }
    }
}

#[test]
fn page_controls_do_not_lower_the_last_inline_rule_in_2024_print() {
    let bytes = std::fs::read(repo_root().join(SAMPLE)).unwrap();
    for compat in [false, true] {
        let mut core = DocumentCore::from_bytes(&bytes).unwrap();
        core.set_hangul2024_compat(compat);
        let tree = core.build_page_render_tree(1).unwrap();
        let y = |para| {
            find_node(&tree.root, |node| {
                matches!(&node.node_type, RenderNodeType::Line(line) if line.para_index == Some(para))
            }).unwrap().bbox.y
        };
        // 두 선은 같은 15pt 글자 모양이다. 마지막 줄에만 쪽 번호 제어 문자가 있다.
        let extra_height = (2000.0 - 1500.0) / 75.0;
        let stored_distance = (63380.0 - 59632.0) / 75.0;
        let ascent = if compat { 0.5 } else { 0.85 };
        assert!((y(58) - y(56) - stored_distance - extra_height * ascent).abs() < 0.02);
    }
}

#[test]
fn repeated_periods_do_not_change_numbered_headings() {
    let bytes = std::fs::read(repo_root().join("samples/docs1264/weekly_work_plan.hwpx")).unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let tree = core.build_page_render_tree(18).unwrap();
    let title = find_node(
        &tree.root,
        |node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "1. "),
    )
    .unwrap();
    let year = find_node(
        &tree.root,
        |node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text == "2024"),
    )
    .unwrap();
    assert!((year.bbox.x - title.bbox.x - 25.8).abs() < 0.3);
}
