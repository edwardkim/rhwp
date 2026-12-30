//! [#10904] 고정형·관계형 회귀. 병합 칸을 이어받은 마지막 행의 줄 순서와 본문 경계.
//! 주석 갱신 2026-12-30T12:14:59+09:00. 직전 파일 변경 2026-12-30T03:51:25+09:00 946b2ab425285b00881eda299cedc68eb49997ac.
//! 입력은 `samples/issue10904/*.hwpx`, 독립 기준은 `pdf/issue10904/*-2020.pdf`이다.
//! 빈 문서에 29문단과 3×2 표를 넣은 뒤 오른쪽 아래 2칸을 병합했다. 일반 칸과
//! 셀 단위 나눔도 대조한다. 한글 2020에서 12줄은 11+1, 70줄은 11+40+19줄이다.
//! 수정 전 `95ea033f49`의 병합 칸은 12번째 줄을 버리거나 둘째 쪽에 59줄을 밀어 넣었다.
//! 쪽 수, 왼쪽 칸의 행 번호와 오른쪽 칸의 각 줄 번호, 본문 및 칸 안에 있는지 검사한다.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! merged-split-12 1~2쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! merged-split-70 1~3쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! merged-unit-12 1~2쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! single-split-12 1~2쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! single-split-70 1~3쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/10904/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/10904.md.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

/// 표의 왼쪽 열은 행 번호, 오른쪽 열은 연속된 줄 번호다.
fn collect(
    node: &RenderNode,
    owner: Option<(usize, BoundingBox)>,
    text: &mut [String; 2],
    bottom: f64,
) {
    if !node.visible || node.editor_only {
        return;
    }
    let mut owner = owner;
    match &node.node_type {
        RenderNodeType::TableCell(cell) => {
            assert!(
                node.bbox.y + node.bbox.height <= bottom + 0.1,
                "본문 밖 칸 {:?}",
                node.bbox
            );
            owner = Some((usize::from(cell.col), node.bbox));
        }
        RenderNodeType::TextRun(run) => {
            if let Some((col, bbox)) = owner {
                let visible = run.display_or_text().trim();
                if !visible.is_empty() {
                    assert!(
                        node.bbox.y >= bbox.y - 0.1
                            && node.bbox.y + node.bbox.height <= bbox.y + bbox.height + 0.1,
                        "{visible} 글줄이 칸을 벗어남"
                    );
                    text[col].extend(visible.chars().filter(|ch| !ch.is_whitespace()));
                }
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, owner, text, bottom);
    }
}

fn check(name: &str, expected: &[(usize, &str)]) {
    let bytes = std::fs::read(format!("samples/issue10904/{name}.hwpx")).unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    check_pages(&doc, name, expected);
}

fn check_pages(doc: &DocumentCore, name: &str, expected: &[(usize, &str)]) {
    assert_eq!(doc.page_count() as usize, expected.len(), "{name}");
    let mut next = 1;
    for (index, &(count, rows)) in expected.iter().enumerate() {
        let page = index as u32;
        let info: serde_json::Value =
            serde_json::from_str(&doc.get_page_info_native(page).unwrap()).unwrap();
        let tree = doc.build_page_render_tree(page).unwrap();
        let mut columns = [String::new(), String::new()];
        collect(
            &tree.root,
            None,
            &mut columns,
            info["footerArea"]["y"].as_f64().unwrap(),
        );
        let lines = (next..next + count)
            .map(|n| format!("줄{n:02}"))
            .collect::<String>();
        assert_eq!(columns[0], rows, "{name} p{} 일반 칸", index + 1);
        assert_eq!(columns[1], lines, "{name} p{} 줄의 순서와 소속", index + 1);
        next += count;
    }
}

#[test]
fn short_visible_tail_survives() {
    check("merged-split-12", &[(11, "행1행2행3"), (1, "")]);
}

#[test]
fn carried_text_splits_again_at_body_limit() {
    check("merged-split-70", &[(11, "행1행2행3"), (40, ""), (19, "")]);
}

#[test]
fn ordinary_cells_and_cell_unit_mode_keep_their_page_owners() {
    check("single-split-12", &[(11, "행1행2"), (1, "행3")]);
    check("single-split-70", &[(11, "행1행2"), (40, ""), (19, "행3")]);
    check("merged-unit-12", &[(0, "행1"), (12, "행2행3")]);
}

// 제보의 생성 스크립트에서 병합 칸의 문단 수만 바꾼 한글 2020 인쇄본을 대조했다.
// 51·91줄은 마지막 쪽을 채우고, 한 줄만 더 쓰면 그 줄 하나가 새 쪽에 남는다.
#[test]
fn carried_cell_breaks_only_when_the_next_line_needs_a_page() {
    let bytes = std::fs::read("samples/issue10904/merged-split-12.hwpx").unwrap();
    let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
    // 앞 문단 29개 뒤 표의 두 번째 행 오른쪽 칸에는 이미 '줄 01'~'줄 12'가 있다.
    let mut added = 12;
    for (lines, expected) in [
        (51, &[(11, "행1행2행3"), (40, "")][..]),
        (52, &[(11, "행1행2행3"), (40, ""), (1, "")][..]),
        (91, &[(11, "행1행2행3"), (40, ""), (40, "")][..]),
        (92, &[(11, "행1행2행3"), (40, ""), (40, ""), (1, "")][..]),
    ] {
        doc.begin_batch_native().unwrap();
        while added < lines {
            doc.split_paragraph_in_cell_native(0, 29, 0, 3, added - 1, 4, None)
                .unwrap();
            let text = format!("줄 {:02}", added + 1);
            doc.insert_text_in_cell_native(0, 29, 0, 3, added, 0, &text)
                .unwrap();
            added += 1;
        }
        doc.end_batch_native().unwrap();
        let reopened = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
        check_pages(&reopened, &format!("병합 칸 {lines}줄"), expected);
    }
}
