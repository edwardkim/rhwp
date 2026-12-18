//! 검사 유형: 관계형·고정형.
//! 주석 갱신: 2026-12-19 KST(직전 파일 변경 커밋 4379a116c9, 2026-10-28 23:10:04 +0900).
//! 2026-10-28 측정 raw(96dpi, PDFium):
//! trim_n0_F02.hwpx: 1쪽 Native 100.00000% / fresh WASM 100.00000%; 2쪽 Native 100.00000% / fresh WASM 100.00000%; 전2쪽 최저 100.00000% / 100.00000%.
//! trim_n0_h6630_F02.hwpx: 1쪽 Native 100.00000% / fresh WASM 100.00000%; 2쪽 Native 100.00000% / fresh WASM 100.00000%; 전2쪽 최저 100.00000% / 100.00000%.
//! trim_n0_h6660_F02.hwpx: 1쪽 Native 100.00000% / fresh WASM 100.00000%; 2쪽 Native 100.00000% / fresh WASM 100.00000%; 전2쪽 최저 100.00000% / 100.00000%.
//! trim_n0_l1_big_h6500_F01.hwpx: 1쪽 Native 100.00000% / fresh WASM 100.00000%; 2쪽 Native 100.00000% / fresh WASM 100.00000%; 전2쪽 최저 100.00000% / 100.00000%.
//! trim_n1_F01.hwpx: 1쪽 Native 99.24286% / fresh WASM 99.22884%; 2쪽 Native 100.00000% / fresh WASM 100.00000%; 전2쪽 최저 99.24286% / 99.22884%.
//! trim_n1_F04.hwpx: 1쪽 Native 99.21161% / fresh WASM 99.19721%; 2쪽 Native 100.00000% / fresh WASM 100.00000%; 전2쪽 최저 99.21161% / 99.19721%.
//! issue1937_rowbreak_footnote_overpagination.hwp: 32쪽 Native 99.99238% / fresh WASM 99.99242%; 33쪽 Native 99.95598% / fresh WASM 99.94937%; 44쪽 Native 99.86042% / fresh WASM 99.85697%; 45쪽 Native 99.99757% / fresh WASM 99.98557%; 전50쪽 최저 97.93136% / 97.80027%.
//! 근거: mydocs/working/assets/review_integration_20261026/validation/post-rebase-8328/original-floatfix-native-comparison.json,
//! mydocs/working/assets/review_integration_20261026/validation/post-rebase-8328/original-floatfix-wasm-comparison.json.
//! 2쪽 이어지는 표 경계의 독립 Print 좌표: mydocs/working/assets/review_integration_20261026/validation/post-rebase-8328/trim-continuation-pdf-boundaries.json.
//! 실물 32·33쪽 표 경계: mydocs/working/assets/review_integration_20261026/validation/post-rebase-8328/issue1937-table-pdf-coordinates.json.
//! 2026-12-19 #10520 재측정 raw(96dpi, silhouette, source d9c11f1032(base devel 11078aa600) + 이 검사 변경): issue1937 32쪽 Native 100.00% /
//! fresh WASM 99.97%; 33쪽 99.98% / 99.99%; 전50쪽 최저 99.19% / 99.39%.
//! 32쪽 표 아래 괘선 956.39px 는 같은 PDF 의 pdfium 벡터 경로 좌표다. 근거: mydocs/pr/assets/issue_10520/.
//!
//! [#7732] 쪽 나눔(RowBreak) 표의 쪽 끝 행 — 각주 경계와 빈 잔여.
//!
//! 한/글 2020·2024 Print(합성 `samples/issue1937/gen_row_trim.py`, 한 줄 내용에 선언 높이만 큰
//! 행)에서 확인한 두 규칙을 잠근다.
//!
//! 1. 표에 자기 각주가 없고 이 쪽의 각주가 이미 정해졌으면 행을 각주 구분선 바로 위까지
//!    놓는다(40px 여유 없음). `trim_n1_*`: 표 하단 993.3px · 구분선 1005.9px.
//! 2. 쪽 끝 행의 내용이 이 쪽에서 끝나면, 남는 선언 높이가 1282HU(17.1px, 10pt + 위아래
//!    기본 안 여백) 이하일 때 다음 쪽에 이어받지 않고 버린다. 그보다 크면 빈 띠로 이어받는다.
//!    경계는 글자 크기·칸 안 여백·내용 줄 수와 무관하다(20pt 에서도 19.9px 는 이어받는다).
//!
//! ```text
//!   입력                          정본(2020)                  1쪽 끝 행 · 2쪽 시작
//!   trim_n0_F02                   잔여 11.9px 버림            R10 · R11
//!   trim_n0_h6630_F02             잔여 16.0px 버림            R09 · R10
//!   trim_n0_h6660_F02             잔여 19.9px 이어받음        R09 · R09(이어받기)
//!   trim_n0_l1_big_h6500_F01      20pt, 잔여 19.9px 이어받음  R09 · R09(이어받기)
//!   trim_n1_F01                   쪽 각주, R10 을 나눠 놓음    R10 · R10(이어받기)
//!   trim_n1_F04                   쪽 각주, 잔여 6.7px 버림    R09 · R10
//! ```
//!
//! 실물: `samples/issue1937_rowbreak_footnote_overpagination.hwp` 32쪽 표(pi=300)는 정본처럼
//! 행 0–4 를 싣고(행 4 는 선언 131.6px 중 125.3px 만) 33쪽은 행 5 부터 시작한다. #10520 부터
//! 행 4 는 내용 컷이 아니라 저장 첫 조각 상자(표 개체 높이)로 잘린다. 수정 전에는
//! 첫 조각이 행 0–3 이라 33–43쪽이 한 행씩 밀렸다.
//!
//! 문단 흐름도 같은 각주 경계를 쓴다(40px 여유 없음). 그러면 문단 자기 각주의 앵커 줄이
//! 저장 쪽 경계 바로 앞에 있을 때 그 각주를 줄 단위로 이어 놓는 한/글 규칙이 드러난다
//! (44쪽 pi=340·44), 아래 마지막 검사).

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use serde_json::Value;

fn core(sample: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    DocumentCore::from_bytes(&std::fs::read(path).expect("read")).expect("parse")
}

/// 문서의 첫 쪽 나눔 표 조각들: (쪽, 시작 행, 끝 행, 시작 컷 있음, 끝 컷 있음).
fn fragments(sample: &str, para: Option<u64>) -> Vec<(usize, u64, u64, bool, bool)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let core = DocumentCore::from_bytes(&std::fs::read(&path).expect("read")).expect("parse");
    let pages = core.dump_page_items_json(None);
    let mut out = Vec::new();
    for (page, value) in pages.as_array().unwrap().iter().enumerate() {
        for column in value["columns"].as_array().unwrap() {
            for item in column["items"].as_array().unwrap() {
                if item["kind"] != "partialTable" {
                    continue;
                }
                if para.is_some_and(|p| item["paraIndex"].as_u64() != Some(p)) {
                    continue;
                }
                let has = |key: &str| {
                    item[key]
                        .as_array()
                        .is_some_and(|cut: &Vec<Value>| !cut.is_empty())
                };
                out.push((
                    page,
                    item["startRow"].as_u64().unwrap(),
                    item["endRow"].as_u64().unwrap(),
                    has("startCut"),
                    has("endCut"),
                ));
            }
        }
    }
    out
}

/// 1쪽 끝 행과 2쪽 시작이 정본과 같은지. `continued` 면 같은 행을 2쪽에서 이어받는다.
fn check(sample: &str, last_row: u64, continued: bool) {
    let frags = fragments(sample, None);
    assert!(
        frags.len() >= 2,
        "{sample}: 표가 두 쪽에 나뉘어야 한다 — {frags:?}"
    );
    let (p1, _, end1, _, cut1) = frags[0];
    let (p2, start2, _, start_cut2, _) = frags[1];
    assert_eq!((p1, p2), (0, 1), "{sample}: 조각은 1·2쪽 — {frags:?}");
    assert_eq!(end1 - 1, last_row, "{sample}: 1쪽 끝 행 — {frags:?}");
    assert!(cut1, "{sample}: 1쪽 끝 행은 쪽 끝에서 잘린다 — {frags:?}");
    if continued {
        assert_eq!(
            (start2, start_cut2),
            (last_row, true),
            "{sample}: 남는 선언 높이를 2쪽에서 이어받는다 — {frags:?}"
        );
    } else {
        assert_eq!(
            (start2, start_cut2),
            (last_row + 1, false),
            "{sample}: 남는 빈 선언 높이는 버리고 2쪽은 다음 행부터 — {frags:?}"
        );
    }
}

#[test]
fn page_end_blank_remainder_up_to_default_empty_cell_is_dropped() {
    check("samples/issue1937/trim_n0_F02.hwpx", 10, false);
    check("samples/issue1937/trim_n0_h6630_F02.hwpx", 9, false);
    check("samples/issue1937/trim_n1_F04.hwpx", 9, false);
}

#[test]
fn page_end_blank_remainder_above_default_empty_cell_is_continued() {
    check("samples/issue1937/trim_n0_h6660_F02.hwpx", 9, true);
    // 20pt 내용: 줄 높이(26.7px) 기준이었다면 19.9px 잔여를 버렸다.
    check("samples/issue1937/trim_n0_l1_big_h6500_F01.hwpx", 9, true);
}

#[test]
fn rowbreak_table_without_own_notes_fills_to_known_footnote_boundary() {
    // 40px 여유를 두면 R10 이 통째로 2쪽으로 가고 1쪽 끝은 R09 가 된다.
    check("samples/issue1937/trim_n1_F01.hwpx", 10, true);
}

#[test]
fn continuation_frames_keep_independent_print_boundaries() {
    fn table(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::Table(_)) {
            return Some(node);
        }
        node.children.iter().find_map(table)
    }
    for (sample, print_bottom) in [
        ("samples/issue1937/trim_n0_F02.hwpx", 334.03),
        ("samples/issue1937/trim_n0_h6630_F02.hwpx", 447.51),
        ("samples/issue1937/trim_n0_h6660_F02.hwpx", 468.93),
        ("samples/issue1937/trim_n0_l1_big_h6500_F01.hwpx", 460.30),
        ("samples/issue1937/trim_n1_F01.hwpx", 356.73),
        ("samples/issue1937/trim_n1_F04.hwpx", 413.95),
    ] {
        let tree = core(sample)
            .build_page_render_tree(1)
            .expect("독립 Print 2쪽");
        let frame = table(&tree.root).expect("이어지는 표 조각");
        let top = frame.bbox.y;
        let bottom = top + frame.bbox.height;
        assert!(
            (top - 94.30).abs() <= 2.0,
            "{sample}: 독립 Print 표 윗변 {top:.2}px"
        );
        assert!(
            (bottom - print_bottom).abs() <= 2.0,
            "{sample}: 독립 Print 표 아랫변 {bottom:.2}px, 기준 {print_bottom:.2}px"
        );
    }
}

#[test]
fn issue1937_page32_table_keeps_trimmed_row_four_and_page33_starts_at_row_five() {
    fn table(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(300)) {
            return Some(node);
        }
        node.children.iter().find_map(table)
    }
    let frags = fragments(
        "samples/issue1937_rowbreak_footnote_overpagination.hwp",
        Some(300),
    );
    assert!(frags.len() >= 2, "표 pi=300 조각 — {frags:?}");
    let (page1, start1, end1, _, _) = frags[0];
    let (_, start2, _, start_cut2, _) = frags[1];
    assert_eq!(
        (page1, start1, end1),
        (31, 0, 5),
        "32쪽 조각은 행 0–4 — {frags:?}"
    );
    assert_eq!(
        (start2, start_cut2),
        (5, false),
        "33쪽은 행 5 부터(행 4 의 빈 잔여 9.1px 는 이어받지 않음) — {frags:?}"
    );
    // 행 4 는 선언 높이 전부가 아니라 저장 첫 조각 상자(표 개체 높이)까지만 놓인다.
    // 독립 Print 32쪽 표 아래 괘선 중심 956.39px(pdfium 벡터 경로, 96dpi), 각주 영역은 그 아래.
    let core = core("samples/issue1937_rowbreak_footnote_overpagination.hwp");
    let tree = core.build_page_render_tree(31).expect("32쪽");
    let frame = table(&tree.root).expect("32쪽 표 조각");
    let bottom = frame.bbox.y + frame.bbox.height;
    assert!(
        (bottom - 956.39).abs() <= 2.0,
        "32쪽 표 아랫변 {bottom:.2}px, 독립 Print 956.39px"
    );
    let notes = footnote_area(&tree.root).expect("32쪽 각주 영역");
    assert!(
        bottom <= notes.bbox.y,
        "행 4 는 각주 영역 위에서 잘린다: 표 아랫변 {bottom:.2}px, 각주 영역 {:.2}px",
        notes.bbox.y
    );
}

#[test]
fn issue1937_table_fragment_origins_match_independent_print() {
    fn table(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::Table(t) if t.para_index == Some(300)) {
            return Some(node);
        }
        node.children.iter().find_map(table)
    }
    let core = core("samples/issue1937_rowbreak_footnote_overpagination.hwp");
    for (page, print_top) in [(31, 463.65), (32, 117.15)] {
        let tree = core
            .build_page_render_tree(page)
            .expect("독립 Print 대응 쪽");
        let top = table(&tree.root).expect("원본 표 조각").bbox.y;
        assert!(
            (top - print_top).abs() <= 2.0,
            "{}쪽 표 윗변 {top:.2}px, 독립 Print {print_top:.2}px",
            page + 1
        );
    }
}

fn text(node: &RenderNode) -> String {
    let mut out = match &node.node_type {
        RenderNodeType::TextRun(run) => run.display_or_text().to_string(),
        _ => String::new(),
    };
    for child in &node.children {
        out.push_str(&text(child));
    }
    out
}

fn footnote_area(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::FootnoteArea) {
        return Some(node);
    }
    node.children.iter().find_map(footnote_area)
}

/// 각주 영역 밖 본문 글줄의 (위, 아래, 글).
fn body_lines(node: &RenderNode, out: &mut Vec<(f64, f64, String)>) {
    if matches!(node.node_type, RenderNodeType::FootnoteArea) {
        return;
    }
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        out.push((node.bbox.y, node.bbox.y + node.bbox.height, text(node)));
        return;
    }
    for child in &node.children {
        body_lines(child, out);
    }
}

/// 44쪽: 기존 각주 41)–43) 위에 문단 pi=340 의 둘째 줄이 자기 각주 44) 의 앵커다. 저장 줄은
/// 셋째 줄에서 vpos=0 으로 새 쪽을 연다. 한/글 Print 는 두 줄과 44) 의 앞 줄들을 44쪽에,
/// 나머지 넉 줄과 44) 의 마지막 줄을 45쪽에 둔다. 문단 흐름의 40px 여유를 없앤 뒤 통째 수용
/// 판정이 44) 를 빼고 셈해 여섯 줄이 모두 44쪽 각주 위로 겹쳤다.
#[test]
fn issue1937_page44_anchor_line_keeps_stored_reset_with_its_own_footnote() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue1937_rowbreak_footnote_overpagination.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(&path).expect("read")).expect("parse");
    let pages = core.dump_page_items_json(None);
    let pieces: Vec<(usize, u64, u64)> = pages
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .flat_map(|(page, value)| {
            value["columns"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|column| column["items"].as_array().unwrap().iter())
                .filter(|item| item["paraIndex"].as_u64() == Some(340))
                .map(move |item| {
                    (
                        page,
                        item["startLine"].as_u64().unwrap_or(0),
                        item["endLine"].as_u64().unwrap_or(6),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(
        pieces,
        vec![(43, 0, 2), (44, 2, 6)],
        "pi=340 은 44쪽 두 줄 · 45쪽 넉 줄"
    );

    for (page, note_text) in [(43, "BVerfGE 57"), (44, "Steuerrecht 21")] {
        let tree = core.build_page_render_tree(page).expect("page");
        let notes = footnote_area(&tree.root).expect("각주 영역");
        assert!(
            text(notes).contains(note_text),
            "{}쪽 각주 영역에 {note_text:?}",
            page + 1
        );
        let mut lines = Vec::new();
        body_lines(&tree.root, &mut lines);
        let overlapping: Vec<_> = lines
            .iter()
            .filter(|(top, bottom, line)| {
                !line.trim().is_empty()
                    && *top < notes.bbox.y + notes.bbox.height
                    && *bottom > notes.bbox.y + 0.5
            })
            .collect();
        assert!(
            overlapping.is_empty(),
            "{}쪽 본문 글줄이 각주 영역(위 {:.1})과 겹친다 — {overlapping:?}",
            page + 1,
            notes.bbox.y
        );
    }
    let tree = core.build_page_render_tree(44).expect("page 45");
    let mut lines = Vec::new();
    body_lines(&tree.root, &mut lines);
    let first = lines
        .iter()
        .filter(|(_, _, line)| !line.trim().is_empty())
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("45쪽 본문");
    assert!(
        first.2.contains("가지로 재정목적"),
        "45쪽은 pi=340 셋째 줄부터 — {first:?}"
    );
}
