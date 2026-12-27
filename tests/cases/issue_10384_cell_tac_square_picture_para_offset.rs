//! 관계형·고정형 회귀. 어울림 속성이 남은 글자처럼 취급 그림도 문단 기준 `horzOffset` 을 받지 않는다(#10384).
//! 주석 갱신: 2026-12-26 05:53 KST(+09:00), 새 파일.
//!
//! 입력 `samples/issue10384/cell_tac_square_pictures_para_offset.hwpx` 는
//! `samples/issue10114/cell_tac_pictures_bottom_one.hwpx`(공개 조례 서식, 저장 줄 없음)의
//! `Contents/section0.xml` 에서 글자처럼 취급한 그림 6장의 `<hp:pic … textWrap>` 을 `SQUARE` 로,
//! `<hp:pos … horzOffset>` 을 첫 그림 18969HU(이슈의 값)·나머지 5000HU 로만 바꾼 합성 입력이다
//! (`treatAsChar=1`, `horzRelTo=PARA`). 한/글은 글자처럼 취급한 그림의 배치 방식·위치값을 쓰지 않는다.
//! 같은 이슈의 `issue_10384_inline_picture_offset`(자리차지 그림)이 지키지 않는 어울림 쪽을 맡는다.
//!
//! 독립 기준: `pdf/issue10384/cell_tac_square_pictures_para_offset-2020.pdf`(한/글 2020 11.0.0.9172
//! Print → Hancom PDF, 1쪽)와 `…-2024.pdf`(한/글 2024 13.0.0.4225, 1쪽). 두 인쇄본의 그림 6장
//! 자리는 `horzOffset=0`·자리차지 원본의 인쇄본 `pdf/issue10114/cell_tac_pictures_bottom_one-hwpx-2020.pdf`
//! 와 같다(그림 배치 행렬 동일).
//!
//! 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only --dpi 96` raw
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 전체 1쪽 = 대상 쪽.
//! - 한/글 2020 기준(`--compat 2022`): Native 99.95% / fresh WASM 99.90%.
//! - 한/글 2024 기준(`--compat 2024`): Native 99.95% / fresh WASM 99.90%.
//! - 수정 전 devel Native: 63.13%(2020) / 63.23%(2024).
//! - 정식 증거: `mydocs/pr/assets/issue_10384/`.
//!
//! 검사: 쪽수 = 한/글 Print 쪽수 1(고정형). 그림마다 자리가 `horzOffset=0` 원본의 같은 그림과
//! 같고 자기 칸 안에 있다(관계형). 수정 전에는 그림이 저마다 `horzOffset` 만큼 오른쪽으로 밀려
//! 첫 그림이 칸 밖으로 나간다. 쪼갠 부동 그림 더미가 문단 기준 오프셋을 유지하는 반대쪽 계약은
//! `issue_6655_inline_stack_horz_offset`·`issue_4068_reclassified_float_offset` 이 지킨다.
//!
//! 편집 대조(관계형): 복원 근거인 `Paragraph::layout_object_projection` 은 줄을 바꾸면 내려가는
//! 표시라, 본문 문단에 글자를 넣어 다시 조판한 뒤에도 두 계약이 그대로인지 본다. 이 입력의 그림은
//! 편집 뒤에도 `horzOffset=0` 원본의 가로 자리에 있고, `samples/issue2004_cell_image_stack.hwpx`
//! (한/글 2022 PDF 실측 x 는 `issue_6655_inline_stack_horz_offset` 이 고정)의 쪼갠 그림 더미는
//! 편집 전과 같은 가로 자리를 유지한다. 앞쪽은 수정 전에 실패하고, 뒤쪽은 수정이 반대쪽 계약을
//! 깨지 않는지 보는 대조군이다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::LineSeg;
use rhwp::model::shape::{HorzRelTo, TextWrap};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const OFFSET: &str = "samples/issue10384/cell_tac_square_pictures_para_offset.hwpx";
const ZERO: &str = "samples/issue10114/cell_tac_pictures_bottom_one.hwpx";
/// `[#2004]` 정규화가 쪼개는 부동 그림 더미(문단 기준 오프셋 0·1580·2092·1550·1432HU).
const STACK: &str = "samples/issue2004_cell_image_stack.hwpx";
/// 그림 순서(문서 순)대로 넣은 `horzOffset`.
const OFFSETS_HU: [u32; 6] = [18969, 5000, 5000, 5000, 5000, 5000];

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

fn open(sample: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {sample}: {e:?}"))
}

fn load(sample: &str) -> DocumentCore {
    let core = open(sample);
    assert_eq!(core.page_count(), 1, "{sample}: 한/글 Print 와 같은 1쪽");
    core
}

/// 개체 없는 첫 본문 문단에 글자 하나를 넣어 구역을 다시 조판하게 한다.
fn type_into_first_plain_paragraph(core: &mut DocumentCore) {
    let index = core.document().sections[0]
        .paragraphs
        .iter()
        .position(|paragraph| paragraph.controls.is_empty())
        .expect("개체 없는 본문 문단");
    core.insert_text_native(0, index, 0, "가")
        .unwrap_or_else(|e| panic!("문단 {index} 에 글자 넣기: {e:?}"));
    assert_eq!(
        core.document().sections[0].paragraphs[index].text,
        "가",
        "넣은 글자가 문단 {index} 에 있다"
    );
}

/// 칸 안 그림의 문단 기준 `horzOffset`, 문서 순. `square` 는 그림의 배치 방식이 어울림인지.
fn cell_picture_offsets(core: &DocumentCore, square: bool) -> Vec<u32> {
    let mut offsets = Vec::new();
    for paragraph in &core.document().sections[0].paragraphs {
        for control in &paragraph.controls {
            let Control::Table(table) = control else {
                continue;
            };
            for cell in &table.cells {
                for cell_paragraph in &cell.paragraphs {
                    for cell_control in &cell_paragraph.controls {
                        let Control::Picture(picture) = cell_control else {
                            continue;
                        };
                        assert!(
                            picture.common.treat_as_char
                                && matches!(picture.common.horz_rel_to, HorzRelTo::Para)
                                && cell_paragraph.line_segs.iter().all(|line| line.tag
                                    & LineSeg::TAG_IMPLEMENTATION_PROPERTY
                                    != 0),
                            "칸 그림은 글자처럼 취급·문단 기준이고 문단의 줄은 저장 줄이 아니다"
                        );
                        assert_eq!(
                            matches!(picture.common.text_wrap, TextWrap::Square),
                            square,
                            "그림의 배치 방식: {:?}",
                            picture.common.text_wrap
                        );
                        offsets.push(picture.common.horizontal_offset);
                    }
                }
            }
        }
    }
    offsets
}

/// (칸, 그 칸의 그림) 목록. 칸은 문서 순, 그림은 위에서 아래 순.
fn cell_pictures(core: &DocumentCore) -> Vec<(Rect, Rect)> {
    fn rect(node: &RenderNode) -> Rect {
        Rect {
            x: node.bbox.x,
            y: node.bbox.y,
            w: node.bbox.width,
            h: node.bbox.height,
        }
    }
    fn images(node: &RenderNode, out: &mut Vec<Rect>) {
        if matches!(node.node_type, RenderNodeType::Image(_)) {
            out.push(rect(node));
        }
        for child in &node.children {
            images(child, out);
        }
    }
    fn walk(node: &RenderNode, out: &mut Vec<(Rect, Rect)>) {
        if matches!(node.node_type, RenderNodeType::TableCell(_)) {
            let mut pictures = Vec::new();
            images(node, &mut pictures);
            pictures.sort_by(|a, b| a.y.total_cmp(&b.y));
            out.extend(pictures.into_iter().map(|picture| (rect(node), picture)));
            return;
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).expect("render tree");
        walk(&tree.root, &mut out);
    }
    out
}

/// 칸 안 그림의 (왼끝, 폭), 쪽·칸·세로 순.
fn cell_picture_spans(core: &DocumentCore) -> Vec<(f64, f64)> {
    cell_pictures(core)
        .into_iter()
        .map(|(_, picture)| (picture.x, picture.w))
        .collect()
}

fn same_spans(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| (a.0 - b.0).abs() <= 0.01 && (a.1 - b.1).abs() <= 0.01)
}

#[test]
fn issue_10384_unstored_cell_tac_square_picture_ignores_paragraph_relative_offset() {
    let offset = load(OFFSET);
    let zero = load(ZERO);
    assert_eq!(cell_picture_offsets(&offset, true), OFFSETS_HU);
    assert_eq!(cell_picture_offsets(&zero, false), [0; 6]);

    let moved = cell_pictures(&offset);
    let original = cell_pictures(&zero);
    assert_eq!(moved.len(), 6, "칸 안 그림 6장: {moved:?}");
    assert_eq!(original.len(), 6, "원본의 칸 안 그림 6장: {original:?}");
    for (index, ((cell, picture), (_, expected))) in moved.iter().zip(&original).enumerate() {
        assert!(
            (picture.x - expected.x).abs() <= 0.01
                && (picture.y - expected.y).abs() <= 0.01
                && (picture.w - expected.w).abs() <= 0.01
                && (picture.h - expected.h).abs() <= 0.01,
            "그림 {index}(어울림, horzOffset {}HU): {picture:?} 는 horzOffset=0 원본의 {expected:?} 와 같은 자리여야 한다",
            OFFSETS_HU[index]
        );
        assert!(
            picture.x >= cell.x - 0.01 && picture.x + picture.w <= cell.x + cell.w + 0.01,
            "그림 {index}: {picture:?} 가 칸 {cell:?} 의 가로 범위 안에 있어야 한다"
        );
    }
}

#[test]
fn issue_10384_reflow_after_an_edit_keeps_both_offset_contracts() {
    // 원래 글자처럼 취급한 그림: 편집 뒤에도 horzOffset=0 원본의 가로 자리.
    let expected = cell_picture_spans(&load(ZERO));
    let mut offset = load(OFFSET);
    type_into_first_plain_paragraph(&mut offset);
    let edited = cell_picture_spans(&offset);
    assert_eq!(edited.len(), 6, "편집 뒤 칸 안 그림 6장: {edited:?}");
    assert!(
        same_spans(&edited, &expected),
        "편집 뒤 그림의 가로 자리 {edited:?} 는 horzOffset=0 원본 {expected:?} 와 같아야 한다"
    );

    // 쪼갠 부동 그림 더미: 편집 뒤에도 문단 기준 오프셋을 준 가로 자리.
    let mut stack = open(STACK);
    let before = cell_picture_spans(&stack);
    let mut lefts: Vec<i64> = before
        .iter()
        .map(|(x, _)| (x * 100.0).round() as i64)
        .collect();
    lefts.sort_unstable();
    lefts.dedup();
    assert!(
        before.len() >= 5 && lefts.len() >= 4,
        "쪼갠 더미의 그림은 저마다 다른 문단 기준 오프셋을 받은 자리에 있다: {before:?}"
    );
    type_into_first_plain_paragraph(&mut stack);
    let after = cell_picture_spans(&stack);
    assert!(
        same_spans(&after, &before),
        "편집 뒤 쪼갠 더미의 가로 자리 {after:?} 는 편집 전 {before:?} 와 같아야 한다"
    );
}
