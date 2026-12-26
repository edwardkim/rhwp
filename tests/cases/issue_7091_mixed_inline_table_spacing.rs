//! 검사 유형 관계형·고정형. 저장 줄과 출력 간격·쪽 전환·괘선 뒤의 정렬 및 26쪽 두 탭 뒤의 시작 좌표를 대조한다.
//! 주석 갱신 2026-12-26T23:28:34+09:00.
//! 직전 파일 변경 2026-12-26T19:20:32+09:00 (`525025bf70e11dea8e56ce5425d04d2297a2d745`).
//! 2026-12-26 측정. 96 DPI, PDFium, 색상 경계 보정 전 2px 이웃 raw 실루엣 일치율.
//! 원본 `tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx`.
//! 독립 인쇄본 `pdf/integration_10838_10875_20261226/pr7091-sample11-candidate-hancom-2020.pdf`.
//! 26쪽 Native 100.00% / fresh WASM 100.00%.
//! 50쪽 Native 100.00% / fresh WASM 100.00%.
//! 62쪽 Native 100.00% / fresh WASM 100.00%.
//! 63쪽 Native 100.00% / fresh WASM 100.00%.
//! 101쪽 Native 100.00% / fresh WASM 100.00%.
//! 102쪽 Native 100.00% / fresh WASM 100.00%.
//! 117쪽 Native 99.85% / fresh WASM 99.84%.
//! 전체 151쪽 최저 Native 98.33%(116쪽) / fresh WASM 98.31%(116쪽).
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/pr7091/native/silhouette.tsv`.
//! 근거 `mydocs/pr/assets/integration_10838_10875_20261226/claims/pr7091/wasm/silhouette.tsv`.
//!
//! #10870 / PR #7091 변환본의 같은 줄에 놓인 표와 본문, 다음 쪽 시작 위치를 대조한다.
//! 한컴 2020 Print의 101쪽 네 줄은 96 DPI 기준 28.8px씩 내려간다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::hwpunit_to_px;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn find_y(node: &RenderNode, pi: usize, want_table: bool) -> Option<f64> {
    match &node.node_type {
        RenderNodeType::Table(t) => {
            return (want_table && t.para_index == Some(pi)).then_some(node.bbox.y)
        }
        RenderNodeType::TextRun(t)
            if !want_table
                && t.para_index == Some(pi)
                && !t.text.trim().is_empty()
                && t.cell_context.is_none() =>
        {
            return Some(node.bbox.y)
        }
        _ => {}
    }
    node.children
        .iter()
        .find_map(|child| find_y(child, pi, want_table))
}

#[test]
fn mixed_inline_table_leading_moves_following_lines_only_until_page_reset() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let page = core.build_page_render_tree(100).unwrap();
    let next = core.build_page_render_tree(101).unwrap();
    let paragraphs = &core.document().sections[0].paragraphs;
    let first = paragraphs
        .iter()
        .position(|p| p.text.contains("Redirect Input to Come from Keyboard"))
        .unwrap();
    let origin = &paragraphs[first].line_segs[0];
    let text_y = |i| find_y(&page.root, i, false).expect("본문 글줄");
    let table_y = |i| find_y(&page.root, i, true).expect("글자처럼 놓인 표");
    // 글자 크기 10pt × (160% - 100%) = 600 HU. 저장된 표 높이와 별도로 한 번씩 더한다.
    let leading = 1000 * (160 - 100) / 100;
    for offset in 0..=4 {
        let pi = first + offset;
        let line = &paragraphs[pi].line_segs[0];
        let dy = hwpunit_to_px(
            (line.vertical_pos - origin.vertical_pos) + offset as i32 * leading,
            96.0,
        );
        assert!(
            (text_y(pi) - text_y(first) - dy).abs() < 0.25,
            "문단 {pi}의 본문 간격"
        );
        if offset < 4 {
            assert_eq!(line.line_spacing, 0, "조판 과정에서 원본 줄 간격이 바뀜");
            assert!(
                (table_y(pi) - table_y(first) - dy).abs() < 0.25,
                "문단 {pi}의 표 간격"
            );
        }
    }
    // 다음 쪽이 시작하면 앞쪽의 누적 보정을 버린다.
    let resets = |pi: &usize| {
        paragraphs[*pi]
            .line_segs
            .first()
            .is_some_and(|line| line.vertical_pos == 0)
    };
    let start = (0..first).rev().find(resets).unwrap();
    let restart = (first + 5..paragraphs.len()).find(resets).unwrap();
    let next_y = find_y(&next.root, restart, false).expect("다음 쪽 첫 본문");
    assert!((next_y - text_y(start)).abs() < 0.25);
}

#[test]
fn zero_width_hwpx_tabs_stay_on_the_same_x_after_roundtrip() {
    use rhwp::model::paragraph::tab_ext_is_placeholder;
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let saved = core.export_hwpx_native().unwrap();
    let reopened = DocumentCore::from_bytes(&saved).unwrap();

    for doc in [&core, &reopened] {
        let paras = &doc.document().sections[0].paragraphs;
        let pi = paras
            .iter()
            .position(|p| p.text.ends_with("example% mail dove"))
            .unwrap();
        let p = &paras[pi];
        assert!(p.text.starts_with("\t\t"));
        assert_eq!(p.tab_extended.len(), 2);
        for tab in &p.tab_extended {
            assert_eq!(tab[0], 0);
            assert!(!tab_ext_is_placeholder(tab));
        }
        let root = doc.build_page_render_tree(25).unwrap();
        fn first_x(node: &RenderNode, pi: usize) -> Option<f64> {
            if let RenderNodeType::TextRun(t) = &node.node_type {
                if t.para_index == Some(pi)
                    && t.cell_context.is_none()
                    && t.text.contains("example")
                {
                    return Some(node.bbox.x);
                }
            }
            node.children.iter().find_map(|n| first_x(n, pi))
        }
        // 한컴 2020 인쇄 26쪽. 두 탭 뒤의 본문 시작점은 바로 위 본문과 같다.
        let x = first_x(&root.root, pi).unwrap();
        assert!((x - 75.6).abs() < 1.0, "0폭 두 탭 뒤의 본문 x={x}");
    }
}

#[test]
fn inline_table_spacing_stops_inside_split_paragraph() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let paragraphs = &core.document().sections[0].paragraphs;
    let host = paragraphs.iter().position(|p| p.controls.iter().any(|c| {
        matches!(c, rhwp::model::control::Control::Table(t) if t.cells.iter().any(|cell|cell.paragraphs.iter().any(|p|p.text.contains("tty") && p.text.len()<=5)))
    })).unwrap();
    let split = (host + 1..paragraphs.len())
        .find(|&pi| {
            paragraphs[pi]
                .line_segs
                .windows(2)
                .any(|w| w[0].vertical_pos > w[1].vertical_pos)
        })
        .unwrap();
    let page = core.build_page_render_tree(61).unwrap();
    let next = core.build_page_render_tree(62).unwrap();
    // 10pt, 150%인 빈 호스트. 표 다음 문단 뒤로 더한 간격이 쪽을 넘지 않아야 한다.
    let before = find_y(&page.root, split, false).unwrap();
    let after = find_y(&next.root, split, false).unwrap();
    let page_top = find_y(
        &page.root,
        (0..host)
            .rev()
            .find(|&i| {
                paragraphs[i]
                    .line_segs
                    .first()
                    .is_some_and(|line| line.vertical_pos == 0)
            })
            .unwrap(),
        false,
    )
    .unwrap();
    let delta = hwpunit_to_px(paragraphs[split].line_segs[0].vertical_pos + 500, 96.0);
    assert!((before - page_top - delta).abs() < 0.3);
    assert!((after - page_top).abs() < 0.3);
}

#[test]
fn regular_hft_myeongjo_box_junctions_align_with_straight_lines() {
    fn route_x(node: &RenderNode, pi: usize) -> Option<f64> {
        if let RenderNodeType::TextRun(t) = &node.node_type {
            if t.para_index == Some(pi)
                && t.cell_context.is_none()
                && t.text.starts_with("route add ")
            {
                return Some(node.bbox.x);
            }
        }
        node.children.iter().find_map(|child| route_x(child, pi))
    }

    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let page = core.build_page_render_tree(116).unwrap();
    let mut straight = Vec::new();
    let mut junctions = Vec::new();
    // 한컴 2020 인쇄 117쪽의 명조 HFT ┬·┴·│는 모두 전각이다.
    // 접합선 개수에 관계없이 여덟 줄의 명령어가 같은 열에서 시작한다.
    for (pi, p) in core.document().sections[0].paragraphs.iter().enumerate() {
        let Some((prefix, _)) = p.text.split_once("route add ") else {
            continue;
        };
        if prefix.contains(['┬', '┴']) {
            junctions.push(route_x(&page.root, pi).expect("접합선 다음 명령어"));
        } else if prefix.contains('│') {
            straight.push(route_x(&page.root, pi).expect("세로선 다음 명령어"));
        }
    }
    assert_eq!(straight.len(), 4);
    assert_eq!(junctions.len(), 4);
    for &x in straight.iter().chain(&junctions) {
        assert!(
            (x - straight[0]).abs() < 0.1,
            "명령어의 열 {x} 대 {}",
            straight[0]
        );
    }
}

#[test]
fn inline_vector_spacing_uses_adjacent_text_lines_and_preserves_saved_geometry() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/issue_7091/pr7091-sample11-candidate-hancom.hwpx"
    ))
    .unwrap();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let paragraphs = &core.document().sections[0].paragraphs;
    let label = paragraphs
        .iter()
        .position(|p| p.text.trim() == "전화망")
        .unwrap();
    let start = label - 4;
    let row = |index: usize| &paragraphs[index].line_segs[0];
    let original: Vec<_> = (start..=label)
        .map(|i| (row(i).vertical_pos, row(i).line_spacing))
        .collect();
    let page = core.build_page_render_tree(49).unwrap();
    let y = |i| find_y(&page.root, i, false).expect("연결도 본문");
    let gap = row(start).line_spacing;
    // 글자처럼 놓인 연결 장치와 다각형 양쪽은 같은 150% 본문이다.
    // 두 도형의 높이는 유지하되 문단 간격에는 본문 글자 크기만 사용한다.
    let mut offset = 0;
    for index in start..label {
        offset += row(index).line_height + gap;
        if index + 1 >= start + 2 {
            let actual = y(index + 1) - y(start);
            let expected = hwpunit_to_px(offset, 96.0);
            assert!(
                (actual - expected).abs() < 0.25,
                "문단 {}의 상대 위치 {actual} / {expected}",
                index + 1
            );
        }
    }
    assert_eq!(
        original,
        (start..=label)
            .map(|i| (row(i).vertical_pos, row(i).line_spacing))
            .collect::<Vec<_>>()
    );
}
