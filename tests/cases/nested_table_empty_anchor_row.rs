//! 관계형·고정형 검사. 앵커와 중첩 표의 점유·포함 관계 및 전체 1쪽.
//! 재검증 2026-12-28T12:22:41+09:00. 직전 파일 커밋 a2ef2b77fe (2026-12-19T22:21:48+09:00).
//! 통합본 b8507951a5f에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! institution-080 1쪽 · Native 99.50904%, fresh WASM 99.51578%.
//! 입력 HWPX 원본의 결과다. 파생 입력의 검사는 아래의 관계 검사를 참조한다.
//! 원문 TSV와 비교 이미지는 다음 링크에 있다.
//! https://github.com/seo-rii/rhwp/tree/1461869c508dfffafddd7ef65df3a2b2205454df/mydocs/pr/assets/issue_536/review-20261228/layout
//!
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T07:51:22+09:00 (77a82bf2a5e7186fc1372d48b1aeb09f1d31ff03).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-13, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `regional-geometry-source-host.hwpx` (`moe-regional-education-brief-2026` 원본 9쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.50957% / fresh WASM 99.28853%.
//! 전 1쪽 최저 Native 99.50957% / fresh WASM 99.28853%.
//! 당시 근거 `77a82bf2a5e:mydocs/pr/assets/institution-080/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/regional-geometry-source-host/`.
//! 표 배치만 비교하기 위해 원문의 그림문자 15개를 같은 UTF-16 길이의 공백으로 바꾼 발췌본이다.
//! 중첩 표를 담은 빈 앵커의 점유와 마지막 행의 본문 포함 관계.
//! 독립 한컴 2020 Print는 regional-geometry-source-host의 마지막 두 표까지 한 쪽에 둔다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::renderer::{px_to_hwpunit, DEFAULT_DPI};
use rhwp::DocumentCore;

#[test]
fn nested_table_and_empty_anchor_share_the_stored_row() {
    let bytes =
        include_bytes!("../fixtures/institution-rendering/regional-geometry-source-host.hwpx");
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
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
    let outer = column
        .children
        .iter()
        .find(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.para_index == Some(1)))
        .expect("거점학교 운영 예시 표");

    let host = &core.document().sections[0].paragraphs[1];
    let [line] = host.line_segs.as_slice() else {
        panic!("표 전용 저장 줄")
    };
    assert!(
        (px_to_hwpunit(outer.bbox.height, DEFAULT_DPI) - line.line_height).abs() <= 1,
        "중첩 표와 빈 앵커가 같은 줄에 있어야 한다"
    );
    let bottom = |n: &RenderNode| n.bbox.y + n.bbox.height;
    assert!(
        bottom(outer) <= bottom(column),
        "마지막 행이 본문 밖으로 밀렸다"
    );

    for (row, expected) in [(5, 1), (6, 2)] {
        let cell = outer
            .children
            .iter()
            .find(|n| matches!(&n.node_type, RenderNodeType::TableCell(c) if c.row == row))
            .unwrap();
        let children: Vec<_> = cell
            .children
            .iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::Table(_)))
            .collect();
        assert_eq!(
            children.len(),
            expected,
            "행 {row}의 중첩 표가 유실되거나 중복됐다"
        );
        for table in children {
            assert!(
                table.bbox.y >= cell.bbox.y && bottom(table) <= bottom(cell),
                "행 {row}의 중첩 표가 부모 셀을 벗어났다"
            );
        }
    }
}
