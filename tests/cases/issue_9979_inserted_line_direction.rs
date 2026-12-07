//! [관계형 회귀] 오른쪽이나 아래에서 시작하도록 넣은 선은 드래그 방향대로 그려진다.
//! 주석 갱신 2026-12-07 11:36:30 KST. 직전 파일 변경 2026-12-07T10:03:32+09:00 `9746ca6782`.
//! 2026-12-07 한컴 2024 Print와 96 DPI·2px raw 실루엣을 대조했다.
//! 오른쪽 아래에서 넣은 화살표 1쪽은 Native와 fresh WASM 모두 100.00%였다.
//! 전쪽 TSV, 비교 PNG 및 기준 인쇄는 mydocs/pr/assets/arcsolver-20261207/README.md에 있다.
//!
//! 선 넣기는 끌기 방향을 끝점 좌표로 담으면서 방향 반전 플래그(`started_right_or_bottom`)도
//! 켰다. 렌더러는 이 플래그가 켜진 선의 시작과 끝을 바꿔 그리므로(#8153), 방향이 두 번
//! 뒤집혀 화살표가 반대 끝에 붙었다. 왼쪽 위에서 시작하는 선만 맞았다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// (`line_flip_x`, `line_flip_y`, 이름). 이름은 끌기를 시작한 모서리다.
const DRAGS: [(bool, bool, &str); 4] = [
    (false, false, "왼쪽 위"),
    (false, true, "왼쪽 아래"),
    (true, false, "오른쪽 위"),
    (true, true, "오른쪽 아래"),
];

fn line(flip_x: bool, flip_y: bool) -> (DocumentCore, usize, usize) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let result = core
        .create_shape_control_native(
            0,
            0,
            0,
            8000,
            4000,
            2000,
            2000,
            false,
            "InFrontOfText",
            "line",
            flip_x,
            flip_y,
            &[],
        )
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&result).unwrap();
    let para = v["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = v["controlIdx"].as_u64().unwrap() as usize;
    (core, para, ctrl)
}

/// 그려진 선의 (시작 x < 끝 x, 시작 y < 끝 y). 렌더 노드의 x1·y1이 논리 시작점이다.
fn drawn_direction(core: &DocumentCore, para: usize, ctrl: usize) -> (bool, bool) {
    fn find(node: &RenderNode, para: usize, ctrl: usize) -> Option<(bool, bool)> {
        if let RenderNodeType::Line(l) = &node.node_type {
            if l.para_index == Some(para) && l.control_index == Some(ctrl) {
                return Some((l.x1 < l.x2, l.y1 < l.y2));
            }
        }
        node.children
            .iter()
            .find_map(|child| find(child, para, ctrl))
    }
    find(&core.build_page_render_tree(0).unwrap().root, para, ctrl).expect("그린 선")
}

#[test]
fn an_inserted_line_is_drawn_from_the_corner_it_starts_at() {
    let mut broken = Vec::new();
    for (flip_x, flip_y, corner) in DRAGS {
        let (core, para, ctrl) = line(flip_x, flip_y);
        // 왼쪽에서 시작하면 오른쪽으로, 위에서 시작하면 아래로 간다.
        let want = (!flip_x, !flip_y);
        let mut drawn = vec![("편집 중", drawn_direction(&core, para, ctrl))];
        for (state, bytes) in [
            ("export_hwp_native", core.export_hwp_native().unwrap()),
            ("export_hwpx_native", core.export_hwpx_native().unwrap()),
        ] {
            let doc = DocumentCore::from_bytes(&bytes).unwrap();
            drawn.push((state, drawn_direction(&doc, para, ctrl)));
        }
        for (state, got) in drawn {
            if got != want {
                broken.push(format!(
                    "{corner} → {state}: 그린 방향 {got:?}, 기대 {want:?}"
                ));
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
