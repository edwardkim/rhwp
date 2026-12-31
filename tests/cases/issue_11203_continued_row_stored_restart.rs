//! 관계형(글의 쪽 소속, 본문 상자 안 포함) — 이어받은 표 조각의 저장 되감김(#11203).
//! 주석 갱신: 2026-12-31 14:41 KST. 105HU 변형의 문단과 표 경계 검사 추가.
//!
//! 측정일 2026-12-31, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 32f5576018 의 Native 다. 전체 27쪽으로 한컴과 같다.
//!
//! - `samples/issue11203/joint_research_guideline.hwp`
//!   ↔ `pdf/issue11203/joint_research_guideline-2020.pdf`:
//!   수정 전 / Native / fresh WASM
//!   10쪽 97.10/99.53/99.45, 11쪽 44.10/99.71/99.67, 12쪽 36.24/99.42/99.39,
//!   13쪽 60.41/99.53/99.47, 14쪽 38.48/99.42/99.45, 15쪽 47.54/99.29/99.23,
//!   16쪽 49.92/99.33/99.32, 17쪽 51.87/99.62/99.63, 18쪽 45.25/99.83/99.79,
//!   19쪽 49.49/99.48/99.47, 20쪽 53.24/99.73/99.72, 21쪽 52.99/99.73/99.75,
//!   22쪽 45.23/99.58/99.55, 23쪽 55.68/99.86/99.82, 24쪽 43.26/99.18/99.19,
//!   25쪽 39.88/100.00/100.00, 26쪽 49.07/100.00/100.00, 27쪽 28.11/100.00/100.00.
//!   전쪽 최저 28.11/98.07/98.08. 1~9쪽은 수정 전과 Native 가 같다.
//!   글꼴은 설치 글꼴과 저장소 `assets/fonts` 의 나눔고딕·나눔명조를 세 경로에 똑같이 공급했다.
//!
//! `-rest-95`·`-rest-105` 는 14쪽에서 시작하는 24×2 표의 세로 오프셋만 줄여, 첫 조각의 넷째
//! 행 아래에 남는 높이를 95HU·105HU 로 바꾼 합성 변형이다(원본 85HU). 각각 한컴 2020 으로
//! 인쇄해 행이 나뉘는 쪽을 확인했다. 원 PR은 변형의 전쪽 점수를 재지 않았다.
//! 105HU 전쪽 추가 대조는 mydocs/tech/investigations/integration_11194_11220_20261231/README.md 참조.
//!
//! 증거: `mydocs/pr/assets/issue_11203/{devel,native,wasm}/joint_research_guideline_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn load(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11203")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn collect(node: &RenderNode, text: &mut String, lines: &mut Vec<(f64, f64)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        text.extend(run.text.chars().filter(|c| !c.is_whitespace()));
    }
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        lines.push((node.bbox.y, node.bbox.y + node.bbox.height));
    }
    for child in &node.children {
        collect(child, text, lines);
    }
}

/// 쪽마다 공백을 뺀 글.
fn page_texts(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("렌더 트리");
            let mut text = String::new();
            collect(&tree.root, &mut text, &mut Vec::new());
            text
        })
        .collect()
}

fn pages_with(texts: &[String], needle: &str) -> Vec<usize> {
    (1..=texts.len())
        .filter(|page| texts[page - 1].contains(needle))
        .collect()
}

/// 쪽 끝과 다음 쪽 처음의 글은 한컴 인쇄본과 같은 쪽에 한 번씩 놓인다.
#[test]
fn rows_around_page_ends_stay_on_the_hancom_page() {
    let texts = page_texts(&load("joint_research_guideline.hwp"));
    assert_eq!(texts.len(), 27);
    for (page, needle) in [
        (14, "한다.단,법률과행정법규상별도의"),
        (15, "정이있을경우에는예외로한다."),
        (15, "수입자유기술을수입할경우계약은"),
        (17, "무역경영권을일시정지및취소할수"),
        (18, "허가는일반실시허가로인정된다(위"),
        (19, "기술개발계약당사자한쪽은자금,설"),
        (20, "술이전계약에따라처리한다."),
        (22, "허실시를허가할경우,인민법원은양"),
        (23, "제1심기술계약분쟁사건을관할할수"),
        (25, "보존및대외공시를하기위한일종의등"),
        (26, "제12조는타인의전리를실시할때는"),
        (27, "나.전리법실시세칙상직무발명다.직무발명조례(안)(추후"),
    ] {
        assert_eq!(pages_with(&texts, needle), [page], "{needle}");
    }
}

/// 첫 조각의 마지막 행은 아래 선까지 들어갈 때만 온전히 남고, 모자라면 끝 줄만 다음 쪽으로
/// 넘긴다. 모자란 높이가 1px 보다 작아도 같다.
#[test]
fn the_opening_fragment_reserves_its_closing_line() {
    for (name, tail_page) in [
        ("joint_research_guideline.hwp", 15),
        ("joint_research_guideline-rest-95.hwp", 15),
        ("joint_research_guideline-rest-105.hwp", 14),
    ] {
        let texts = page_texts(&load(name));
        assert_eq!(
            pages_with(&texts, "한다.단,법률과행정법규상별도의"),
            [14],
            "{name}: 행의 앞줄"
        );
        assert_eq!(
            pages_with(&texts, "정이있을경우에는예외로한다."),
            [tail_page],
            "{name}: 행의 끝 줄"
        );
    }
}

/// 한컴 2020 Print에서 표 뒤에 두 줄을 더 담고 다음 쪽의 표가 한 행을 온전히 담는다.
#[test]
fn shifted_table_keeps_the_last_fitting_line_and_releases_the_next_stored_cut() {
    let texts = page_texts(&load("joint_research_guideline-rest-105.hwp"));
    assert_eq!(texts.len(), 27);
    for (page, needle) in [
        (18, "체결한전리실시허가계약임을이유로"),
        (19, "해설제29조)."),
        (19, "서연구개발업무를담당할경우,위탁개발계약에속한다."),
        (20, "당사자한쪽은기술비밀성과의양도"),
    ] {
        assert_eq!(pages_with(&texts, needle), [page], "{needle}");
    }
}

/// 행을 앞쪽에 남겨도 글줄이 종이의 본문 아래로 넘치지 않는다.
#[test]
fn kept_rows_do_not_overflow_the_body() {
    let core = load("joint_research_guideline.hwp");
    for page in 9..27 {
        let tree = core.build_page_render_tree(page).expect("렌더 트리");
        let body = tree
            .root
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
            .expect("본문");
        let mut lines = Vec::new();
        collect(body, &mut String::new(), &mut lines);
        let limit = body.bbox.y + body.bbox.height;
        let last = lines.iter().map(|line| line.1).fold(f64::MIN, f64::max);
        assert!(
            last <= limit + 0.5,
            "{}쪽: 글줄 끝 {last:.2}, 본문 끝 {limit:.2}",
            page + 1
        );
    }
}
