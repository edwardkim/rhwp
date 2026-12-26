//! 관계형·고정형 회귀. 구역 마지막 문단이 쪽 크기 Square 그림의 호스트 줄이면 그 줄도 흐름을 점유해 새 쪽으로 넘어간다.
//! 주석 갱신: 2026-12-26 13:07 KST (새 파일)
//!
//! 입력: `samples/fullpage-square-picture-host/final-host-line.hwp` (SHA-256
//! `5ebd02f1cc177a4df09f345b2559b206aa6993771ff2964f5733395b91cca2a3`, 10k 코퍼스 `01112_156572859.hwp` 와 같은 바이트).
//! 기준: 한컴 2024 Print `pdf/fullpage-square-picture-host/final-host-line.pdf` (`Hwp 2024 13.0.0.564`,
//! Hancom PDF 1.3.0.404, SHA-256 `45f59d1d610c684b9551d57f77f9fa53106b11c2b40f985832de5c27368e2cb2`, 4쪽).
//! 문단 30 과 34 는 글자 없는 호스트 문단으로 각각 169.8×208.2mm·168.5×219.4mm Square 그림을 단다.
//! 문단 30 은 뒤 문단(31)의 저장 원점이 줄 상자(줄 높이 1400 + 줄간격 840)를 닫아 29.9px 를 점유한다.
//! 구역 마지막 문단 34 는 뒤따르는 저장 원점이 없어 수정 전(devel `15a3eb77d2`) rhwp 가 줄 높이를 0 으로
//! 재어 3쪽 끝(970.3/971px)에 그대로 담았다(3쪽). 한컴 2024 는 문단 34 의 줄을 새 쪽(4쪽)에 둔다.
//! - 관계형: 3쪽에는 문단 30 의 그림이 있고 문단 34 의 그림은 없다. 4쪽에는 문단 34 의 그림 하나만 있다.
//! - 고정형: 전체 쪽수 4(독립 한컴 Print PDF).
//!
//! 측정: 2026-12-26, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96 --font-path ttfs/opensource`
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 수정 source(`15a3eb77d2` + 이 변경).
//! - 1쪽: Native 99.99, fresh WASM 99.91. 2쪽: Native 100.00, fresh WASM 99.66.
//!   3쪽: Native 100.00, fresh WASM 100.00. 4쪽: Native 99.99, fresh WASM 99.99.
//! - 전체 4쪽(한컴 Print 와 같음). 전쪽 최저 Native 99.99·WASM 99.66.
//! - 수정 전(devel `15a3eb77d2` 빌드) Native 는 3쪽, 3쪽 19.68%, 쪽수 불일치로 `re_review_required`.
//! - 증거: `mydocs/pr/assets/fullpage-square-picture-host/{native,wasm}.tsv`, 3·4쪽 review·overlay PNG.
//! - 이 검사는 쪽 소속·그림 소속과 쪽수만 고정하고 px 좌표는 고정하지 않는다.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn images(node: &RenderNode, out: &mut Vec<usize>) {
    if let RenderNodeType::Image(image) = &node.node_type {
        if let Some(para) = image.para_index {
            out.push(para);
        }
    }
    for child in &node.children {
        images(child, out);
    }
}

fn page_images(core: &DocumentCore, index: u32) -> Vec<usize> {
    let tree = core.build_page_render_tree(index).unwrap();
    let mut out = Vec::new();
    images(&tree.root, &mut out);
    out
}

#[test]
fn final_square_picture_host_line_moves_to_new_page() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/fullpage-square-picture-host/final-host-line.hwp"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 4, "한컴 인쇄본과 같은 네 쪽");

    let third = page_images(&core, 2);
    assert!(
        third.contains(&30),
        "3쪽은 문단 30 의 그림을 담는다: {third:?}"
    );
    assert!(
        !third.contains(&34),
        "구역 마지막 호스트 문단 34 의 그림은 3쪽에 없다: {third:?}"
    );

    let fourth = page_images(&core, 3);
    assert_eq!(
        fourth,
        vec![34],
        "4쪽은 문단 34 의 그림 하나만 담는다: {fourth:?}"
    );
}
