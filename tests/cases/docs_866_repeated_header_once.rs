//! 고정형·관계형. 문서 #866의 이어진 칸 안 중첩 표가 제목 행을 되풀이한 뒤 이어지는 글의 자리를 검사한다.
//! 주석 갱신 2026-12-28T22:31:13+09:00 (새 파일).
//! 표 아래 첫 글줄은 표 끝에서 한 줄 안에 시작하고, 칸 안 중첩 표는 칸 상자 안에서 끝난다. 고정형은 전체 쪽수와 인쇄본에서 잰 글자 간격(±2px)이다.
//! 측정 2026-12-28, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! ordinance-review-report.hwp: 전체 128쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 45쪽 99.98 / 99.99, 107쪽 100.00 / 100.00, 108쪽 100.00 / 100.00, 113쪽 99.96 / 99.95.
//!   전쪽 최저: Native 98.59(59쪽), fresh WASM 98.57(59쪽).
//! 증거: mydocs/pr/assets/issue_866_repeated_header/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs866/ordinance-review-report.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn tables<'a>(root: &'a RenderNode) -> Vec<&'a RenderNode> {
    let (mut found, mut stack) = (Vec::new(), vec![root]);
    while let Some(node) = stack.pop() {
        if matches!(node.node_type, RenderNodeType::Table(_)) {
            found.push(node);
        }
        stack.extend(node.children.iter().rev());
    }
    found
}

/// `start` 로 시작하는 글 조각의 상자.
fn run(root: &RenderNode, start: &str) -> BoundingBox {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.trim_start().starts_with(start))
        {
            return node.bbox;
        }
        stack.extend(node.children.iter().rev());
    }
    panic!("{start} 없음")
}

/// 되풀이한 제목 행은 중첩 표의 높이에 한 번만 들어간다.
#[test]
fn docs_866_text_after_a_resumed_nested_table_follows_its_bottom_edge() {
    let core = open();
    assert_eq!(core.page_count(), 128);
    for (page, after) in [(107, "목적조항에서"), (110, "사용 용어를")] {
        let tree = core.build_page_render_tree(page - 1).expect("render tree");
        let all = tables(&tree.root);
        let host = all[0].bbox;
        let resumed = all[1].bbox;
        let line = run(&tree.root, after);
        let gap = line.y - (resumed.y + resumed.height);
        assert!(
            (-1.0..line.height).contains(&gap),
            "{page}쪽 표 아래 글이 표 끝에서 {gap:.1}px"
        );
        for nested in &all[1..] {
            assert!(
                nested.bbox.y + nested.bbox.height <= host.y + host.height + 0.5,
                "{page}쪽 중첩 표 끝이 칸 상자를 넘는다"
            );
        }
    }
}

/// 쪽의 줄마다 (글자, 원점 x) 를 왼쪽부터 늘어놓는다.
fn lines(core: &DocumentCore, page: u32) -> Vec<Vec<(char, f64)>> {
    let raw = core
        .get_page_text_layout_native(page - 1)
        .expect("text-layout JSON");
    let layout: serde_json::Value = serde_json::from_str(&raw).expect("text-layout JSON 해석");
    let mut rows = std::collections::BTreeMap::<i64, Vec<(char, f64)>>::new();
    for run in layout["runs"].as_array().into_iter().flatten() {
        let (x, y) = (
            run["x"].as_f64().unwrap_or_default(),
            run["y"].as_f64().unwrap_or_default(),
        );
        let offsets = run["charX"].as_array().cloned().unwrap_or_default();
        for (ch, dx) in run["text"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .zip(offsets)
        {
            rows.entry(y.round() as i64)
                .or_default()
                .push((ch, x + dx.as_f64().unwrap_or_default()));
        }
    }
    rows.into_values()
        .map(|mut row| {
            row.sort_by(|a, b| a.1.total_cmp(&b.1));
            row
        })
        .collect()
}

/// 줄에서 `text` 가 시작하는 글자 자리. 빈칸은 건너뛰고 찾는다.
fn at(row: &[(char, f64)], text: &str) -> Option<Vec<f64>> {
    let solid: Vec<_> = row.iter().filter(|(ch, _)| !ch.is_whitespace()).collect();
    let want: Vec<char> = text.chars().collect();
    solid
        .windows(want.len())
        .find(|window| window.iter().zip(&want).all(|(cell, ch)| cell.0 == *ch))
        .map(|window| window.iter().map(|cell| cell.1).collect())
}

/// 기호 슬롯 `#신명조`의 한점 리더(U+2024)는 1em을 전진한다. 기대 간격은 한글 2020 인쇄본의
/// `상`과 `분` 원점 차이다.
#[test]
fn docs_866_one_dot_leader_advances_one_em() {
    let core = open();
    let x = lines(&core, 45)
        .iter()
        .find_map(|row| at(row, "상임위원회별․분"))
        .expect("45쪽 상임위원회별․분");
    let (width, print) = (x[7] - x[0], 232.80 - 135.52);
    assert!(
        (width - print).abs() <= 2.0,
        "45쪽 간격 {width:.2}px, 한글 인쇄본 {print:.2}px"
    );
}

/// 휴먼모음T 제목은 글꼴의 420/512em 전진을 쓴다. 기대 간격은 한글 2020 인쇄본의 글자 원점 차이다.
#[test]
fn docs_866_moeum_heading_uses_the_source_font_advance() {
    let x = lines(&open(), 50)
        .iter()
        .find_map(|row| at(row, "연구결과에대한기대효과및활용방안"))
        .expect("50쪽 제목");
    let (width, print) = (x[12] - x[0], 427.20 - 150.40);
    assert!(
        (width - print).abs() <= 2.0,
        "50쪽 제목 간격 {width:.2}px, 한글 인쇄본 {print:.2}px"
    );
}

/// 공백을 줄이지 않아도 앞 줄에 들어가는 꼬리는 저장된 줄에 남는다(인쇄본 45쪽 `…문제점 분` / `석`).
#[test]
fn docs_866_stored_tail_that_fits_without_condensing_keeps_its_row() {
    let core = open();
    let rows = lines(&core, 45);
    let head = rows
        .iter()
        .position(|row| at(row, "현황분석에기반하여").is_some())
        .expect("45쪽 문단 첫 줄");
    assert!(
        at(&rows[head], "문제점분석").is_none(),
        "꼬리가 앞 줄에 붙었다"
    );
    let tail: String = rows[head + 1].iter().map(|cell| cell.0).collect();
    assert_eq!(tail.trim(), "석");
}

/// 앞뒤 경계가 모두 중첩 표를 나눈 조각에서 가운데 정렬 칸의 내용은 상자 안 가운데에 놓인다.
/// 상자는 쪽 끝까지 가되, 저장된 칸 높이(142460HU)에서 앞 상자들을 뺀 나머지보다 크지 않다.
#[test]
fn docs_866_middle_fragment_centers_its_visible_content() {
    let core = open();
    let mut boxes = Vec::new();
    for page in [106, 107, 108] {
        let tree = core.build_page_render_tree(page - 1).expect("render tree");
        let all = tables(&tree.root);
        // 106쪽에는 앞 표의 끝 조각이 함께 있어 마지막 바깥 표가 이 표의 첫 조각이다.
        let host = all
            .iter()
            .filter(|table| table.bbox.width > 560.0)
            .max_by(|a, b| a.bbox.y.total_cmp(&b.bbox.y))
            .expect("바깥 표")
            .bbox;
        boxes.push(host.height);
        if page == 106 {
            continue;
        }
        let nested = || all.iter().filter(|table| table.bbox.width < 560.0);
        let first = nested().map(|t| t.bbox.y).fold(f64::INFINITY, f64::min);
        let last = nested()
            .map(|t| t.bbox.y + t.bbox.height)
            .fold(f64::NEG_INFINITY, f64::max);
        let (top, bottom) = (first - host.y, host.y + host.height - last);
        assert!(
            (top - bottom).abs() < 0.5,
            "{page}쪽 칸 안 위 간격 {top:.2}px, 아래 간격 {bottom:.2}px"
        );
    }
    let (sum, stored) = (boxes.iter().sum::<f64>(), 142460.0 / 75.0);
    assert!(boxes[2] < boxes[1] - 2.0, "108쪽 상자 {boxes:?}");
    assert!(
        (sum - stored).abs() <= 2.0,
        "상자 합 {sum:.2}px, 저장 칸 높이 {stored:.2}px"
    );
}

/// 한글 2020 인쇄본 113쪽에서 `-` 와 다음 글자의 원점 차이(px).
const DASH_PRINT: f64 = 14.72;

/// 줄 머리 `-` 는 같은 줄 뒤쪽에 기호 글꼴 글자가 있어도 한글 글꼴로 놓인다.
#[test]
fn docs_866_leading_dash_keeps_the_hangul_font() {
    let core = open();
    for text in ["-이러한일련의", "-연간제․개정된"] {
        let x = lines(&core, 113)
            .iter()
            .find_map(|row| at(row, text))
            .unwrap_or_else(|| panic!("113쪽 {text}"));
        let gap = x[1] - x[0];
        assert!(
            (gap - DASH_PRINT).abs() <= 2.0,
            "113쪽 {text} 간격 {gap:.2}px, 한글 인쇄본 {DASH_PRINT:.2}px"
        );
    }
}
