//! 관계형·고정형 검사. 포스터와 제목의 순서·포함 및 그림의 가운데 정렬 및 전체 1쪽.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T08:20:27+09:00 (2ef99bbff0bda4b90d5faa6c248b0a891adaec7b).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `apec-poster.hwpx` (`moe-asia-pacific-2026` 원본 3쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.86098% / fresh WASM 99.84531%.
//! 전 1쪽 최저 Native 99.86098% / fresh WASM 99.84531%.
//! 당시 근거 `2ef99bbff0b:mydocs/pr/assets/institution-083/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/apec-poster/`.
//! 독립 한컴 2020 Print에서 APEC 포스터와 제목이 한 쪽에 들어간다.
//! 그림을 자르지 않고 원본의 표 높이 안에서 가운데 정렬해야 한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::RenderNodeType;
use rhwp::renderer::{px_to_hwpunit, DEFAULT_DPI};
use rhwp::DocumentCore;

#[test]
fn single_picture_poster_keeps_its_frame_inside_the_column() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/institution-rendering/apec-poster.hwpx"
    ))
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), 1);
    let tree = core.build_page_render_tree(0).unwrap();
    let column = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .unwrap()
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Column(_)))
        .unwrap();
    let tables: Vec<_> = column
        .children
        .iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::Table(_)))
        .collect();
    let [title, poster] = tables.as_slice() else {
        panic!("제목과 포스터 표")
    };
    let Control::Table(source) = &core.document().sections[0].paragraphs[1].controls[0] else {
        panic!("포스터 표 원본")
    };
    assert!(title.bbox.y + title.bbox.height <= poster.bbox.y);
    assert!(poster.bbox.y + poster.bbox.height <= column.bbox.y + column.bbox.height);
    assert!(
        (px_to_hwpunit(poster.bbox.height, DEFAULT_DPI) - source.common.height as i32).abs() <= 1
    );

    let images: Vec<_> = poster
        .children
        .iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::TableCell(_)))
        .flat_map(|cell| &cell.children)
        .filter(|n| matches!(n.node_type, RenderNodeType::Image(_)))
        .collect();
    let [picture] = images.as_slice() else {
        panic!("포스터 그림 한 개")
    };
    assert!(poster.bbox.contains(&picture.bbox));
    let top = picture.bbox.y - poster.bbox.y;
    let bottom = poster.bbox.y + poster.bbox.height - picture.bbox.y - picture.bbox.height;
    assert!(
        px_to_hwpunit(top - bottom, DEFAULT_DPI).abs() <= 1,
        "그림 위아래의 여유가 다르다"
    );
}
