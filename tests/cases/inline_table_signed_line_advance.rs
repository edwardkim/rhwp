//! 관계형·고정형 검사. 저장 줄의 음수 간격과 연속 표의 상대 위치 및 전체 1쪽.
//! 재검증 2026-12-28T12:22:41+09:00. 직전 파일 커밋 c1383155f1 (2026-12-22T16:41:03+00:00).
//! 통합본 b8507951a5f에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! institution-082 1쪽 · Native 99.96673%, fresh WASM 99.96682%.
//! 입력 HWPX 원본의 결과다. 파생 입력의 검사는 아래의 관계 검사를 참조한다.
//! 원문 TSV와 비교 이미지는 다음 링크에 있다.
//! https://github.com/seo-rii/rhwp/tree/1461869c508dfffafddd7ef65df3a2b2205454df/mydocs/pr/assets/issue_536/review-20261228/layout
//!
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T08:39:34+09:00 (70330784e177b5dbdbfdbf8647633544c71c3b06).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `apec-title.hwpx` (`moe-asia-pacific-2026` 원본 1쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.96673% / fresh WASM 99.96658%.
//! 전 1쪽 최저 Native 99.96673% / fresh WASM 99.96658%.
//! 당시 근거 `70330784e17:mydocs/pr/assets/institution-082/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/apec-title/`.
//! 연속된 표의 소유 문단과 원본에 저장된 마지막 줄에서 다음 줄까지의 거리.
//! 독립 한컴 2020 Print에서 APEC 제목 표는 직전 표 바로 아래에 놓인다.
//! 문단 간격 검사 추가 2026-12-23T01:45:00+09:00. 직전 파일 변경 2026-12-23T00:35:00+09:00 (2154000f90eceec6a40688c23d21ddec0f3732f2).
//! 위 인쇄 점수는 원본에 해당한다. 추가 검사는 문단 앞뒤 간격과 저장 원점을 함께 바꾼 파생 입력에서
//! 그린 거리와 저장 거리를 대조하는 관계형이며, 그 입력의 한컴 출력과 일치한다는 증거가 아니다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::RenderNodeType;
use rhwp::renderer::{px_to_hwpunit, DEFAULT_DPI};
use rhwp::DocumentCore;

/// 연속된 두 문단의 표 세 개를 첫 쪽 본문 순서대로 윗변과 함께 돌려준다.
fn table_tops(core: &DocumentCore) -> [f64; 3] {
    let tree = core.build_page_render_tree(0).unwrap();
    let tables: Vec<_> = tree
        .root
        .children
        .iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .flat_map(|body| &body.children)
        .flat_map(|column| &column.children)
        .filter_map(|n| match &n.node_type {
            RenderNodeType::Table(t) => Some((t.para_index, t.control_index, n.bbox.y)),
            _ => None,
        })
        .collect();
    let [(Some(2), Some(0), first), (Some(2), Some(1), previous), (Some(3), Some(0), title)] =
        tables.as_slice()
    else {
        panic!("연속된 표 두 개와 다음 문단의 제목 표가 필요하다")
    };
    [*first, *previous, *title]
}

fn load_fixture() -> DocumentCore {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/institution-rendering/apec-title.hwpx"
    ))
    .unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(false);
    core
}

#[test]
fn next_title_table_preserves_signed_advance_of_previous_table_line() {
    let core = load_fixture();
    assert_eq!(core.page_count(), 1);
    let [first, previous, title] = table_tops(&core);
    assert!(first < previous && previous < title);

    let paragraphs = &core.document().sections[0].paragraphs;
    let last = paragraphs[2].line_segs.last().unwrap();
    let next = paragraphs[3].line_segs.first().unwrap();
    let advance = last.line_height + last.line_spacing;
    assert!(last.line_spacing < 0);
    assert_eq!(next.vertical_pos - last.vertical_pos, advance);
    // 두 표의 위 바깥 여백이 같아 윗변 사이 거리는 원본 줄 전진과 같다.
    assert!(
        (px_to_hwpunit(title - previous, DEFAULT_DPI) - advance).abs() <= 1,
        "직전 표의 바닥까지 전진하면 음수 줄 간격이 사라진다"
    );
}

/// 앞 표 문단의 뒤 간격과 제목 표 문단의 앞 간격을 바꾸고, 제목 줄의 저장 원점을
/// `stored_shift` 만큼 옮긴다. 간격과 이동량의 단위는 모두 HWPUNIT 이다.
fn title_gap_with_paragraph_spacing(after: i32, before: i32, stored_shift: i32) -> (i32, i32) {
    let mut core = load_fixture();
    let mut doc = core.document().clone();
    let shapes = &mut doc.doc_info.para_shapes;
    let paragraphs = &mut doc.sections[0].paragraphs;
    for (index, after, before) in [(2, after, 0), (3, 0, before)] {
        // 문단 모양의 간격 필드는 조판 HWPUNIT 의 두 배를 보관한다.
        let mut shape = shapes[paragraphs[index].para_shape_id as usize].clone();
        shape.spacing_after = after * 2;
        shape.spacing_before = before * 2;
        paragraphs[index].para_shape_id = u16::try_from(shapes.len()).unwrap();
        shapes.push(shape);
    }
    let title = &mut paragraphs[3];
    for line in &mut title.line_segs {
        line.vertical_pos += stored_shift;
    }
    if let Some(source) = title.source_line_seg_vertical_pos.as_mut() {
        for position in source {
            *position += stored_shift;
        }
    }
    core.set_document(doc);
    assert_eq!(core.page_count(), 1);

    let paragraphs = &core.document().sections[0].paragraphs;
    let last = paragraphs[2].line_segs.last().unwrap();
    let next = paragraphs[3].line_segs.first().unwrap();
    let [_, previous, title] = table_tops(&core);
    (
        px_to_hwpunit(title - previous, DEFAULT_DPI),
        next.vertical_pos - last.vertical_pos,
    )
}

/// 저장 원점에는 앞 문단의 뒤 간격과 뒤 문단의 앞 간격이 함께 들어 있다. 간격이 있다는
/// 이유로 음수 전진을 버리면 제목 표가 직전 표의 바닥까지 밀린다.
#[test]
fn next_title_table_preserves_signed_advance_with_paragraph_spacing() {
    let core = load_fixture();
    let paragraphs = &core.document().sections[0].paragraphs;
    let last = paragraphs[2].line_segs.last().unwrap();
    let Some(Control::Table(table)) = paragraphs[2].controls.last() else {
        panic!("앞 문단의 마지막 컨트롤은 표여야 한다")
    };
    // 줄 상자는 표 아래로 바깥 여백까지 차지한다. 남는 음수 전진이 표를 겹치게 하는 양이다.
    let overlap = -last.line_spacing - i32::from(table.outer_margin_bottom);
    assert!(overlap > 0);
    // 뒤 간격이 겹침보다 크면 바닥 하한이 걸리지 않으므로 그보다 작은 값으로 확인한다.
    let after = overlap / 2;
    let before = overlap * 2;
    for (after, before) in [(0, before), (after, 0), (after, before)] {
        let (drawn, stored) = title_gap_with_paragraph_spacing(after, before, after + before);
        assert_eq!(
            stored,
            last.line_height + last.line_spacing + after + before
        );
        assert!(
            (drawn - stored).abs() <= 1,
            "뒤 간격 {after}, 앞 간격 {before}: 그린 거리 {drawn}, 저장 거리 {stored}"
        );
    }
}

/// 저장 거리가 두 문단의 간격으로 설명되지 않으면 음수 전진의 증거가 아니다.
/// 이때 제목 표는 직전 표의 바닥 아래에서 시작한다.
#[test]
fn unexplained_stored_gap_keeps_title_table_below_previous_table() {
    let core = load_fixture();
    let paragraphs = &core.document().sections[0].paragraphs;
    let line = paragraphs[2].line_segs.last().unwrap();
    let Some(Control::Table(table)) = paragraphs[2].controls.last() else {
        panic!("앞 문단의 마지막 컨트롤은 표여야 한다")
    };
    let overlap = -line.line_spacing - i32::from(table.outer_margin_bottom);
    let (after, before) = (overlap / 2, overlap * 2);
    // 앞 간격만 저장 원점에 들어 있고 뒤 간격은 빠진 사다리.
    let (drawn, stored) = title_gap_with_paragraph_spacing(after, before, before);
    let table_height = i32::try_from(table.common.height).unwrap();
    assert!(drawn > stored);
    assert!(
        drawn + 1 >= table_height + before,
        "설명되지 않는 저장 거리로 앞 표 위에 겹치면 안 된다: {drawn}"
    );
}
