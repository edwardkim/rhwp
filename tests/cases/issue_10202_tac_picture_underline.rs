//! 관계형 — 글자처럼 취급 그림과 그 그림을 소유한 글자 모양의 아래 밑줄 관계(그림 폭·그림 아래 끝).
//! 주석 갱신: 2026-12-12 18:40 KST (신규 파일, rebase 후 최종 head 재측정 반영).
//! 측정: 2026-12-12 KST(upstream/devel affde1d04f 위 최종 head 722df20dbb), scripts/visual_sweep.py --silhouette-only(색상 경계 보정 전 2px 내용 실루엣
//!   raw, silhouette_raw_match_percent), 96 DPI, 기준 pdf/issue10202/gne_bid_notice_qr_underline-2024.pdf
//!   (Hancom PDF 1.3.0.404, Hwp 2024 13.0.0.564, 전체 7쪽 = rhwp 7쪽).
//!   대상 1쪽(QR 그림 밑줄): Native 98.06%, fresh WASM 98.05%.
//!   전쪽 최저: Native 98.06%(1쪽), fresh WASM 98.05%(1쪽).
//!   증거: mydocs/pr/assets/issue_10202/native/gne_silhouette.tsv,
//!   mydocs/pr/assets/issue_10202/wasm/gne_silhouette.tsv, 대표 PNG 같은 폴더.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::style::UnderlineType;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10202/gne_bid_notice_qr_underline.hwp";

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

/// 원본 저장값: 첫 표 (2,1) 셀 마지막 문단의 글자처럼 취급 그림과, 그 문단 글자 모양의 밑줄.
fn stored_picture_underline(core: &DocumentCore) -> (u16, UnderlineType, u32) {
    let doc = core.document();
    let table = doc.sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| para.controls.iter())
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("첫 표");
    let cell = table
        .cells
        .iter()
        .find(|cell| cell.row == 2 && cell.col == 1)
        .expect("(2,1) 셀");
    let para = cell.paragraphs.last().expect("셀 마지막 문단");
    let picture = para
        .controls
        .iter()
        .find_map(|control| match control {
            Control::Picture(picture) if picture.common.treat_as_char => Some(picture),
            _ => None,
        })
        .expect("글자처럼 취급 그림");
    let char_shape_id = para.char_shapes.first().expect("글자 모양").char_shape_id;
    let shape = &doc.doc_info.char_shapes[char_shape_id as usize];
    (
        picture.image_attr.bin_data_id,
        shape.underline_type,
        shape.underline_color,
    )
}

/// 한컴 2024 Print는 그림만 있는 줄에서도 그림을 소유한 글자 모양의 밑줄을 그림 폭에
/// 긋고, 그 선의 윗변을 그림 아래 끝에 둔다(1쪽 그림 y 750.86~826.30px, 밑줄 826.62px·
/// 굵기 0.64px, x 167.91~621.43px — 그림과 같은 폭).
#[test]
fn tac_picture_line_underlines_the_picture_at_its_bottom() {
    let core = core();
    let (bin_data_id, underline, color) = stored_picture_underline(&core);
    assert_eq!(
        underline,
        UnderlineType::Bottom,
        "원본 글자 모양에 아래 밑줄이 있다"
    );

    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let image = nodes
        .iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Image(image)
                if image.bin_data_id == bin_data_id)
        })
        .expect("1쪽의 그림");
    let (left, right, bottom) = (
        image.bbox.x,
        image.bbox.x + image.bbox.width,
        image.bbox.y + image.bbox.height,
    );
    let underlines: Vec<_> = nodes
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::Line(line)
                if line.style.color == color && (line.y1 - line.y2).abs() < 0.01 =>
            {
                Some(line)
            }
            _ => None,
        })
        .filter(|line| line.x1 < right && line.x2 > left)
        .collect();
    assert_eq!(
        underlines.len(),
        1,
        "그림 아래 밑줄은 하나다: {underlines:?}"
    );
    let line = underlines[0];
    assert!(
        (line.x1 - left).abs() < 0.5 && (line.x2 - right).abs() < 0.5,
        "밑줄은 그림 폭과 같다: 그림 {left:.2}~{right:.2}, 밑줄 {:.2}~{:.2}",
        line.x1,
        line.x2
    );
    let top_edge = line.y1 - line.style.width / 2.0;
    assert!(
        top_edge >= bottom - 0.5 && top_edge <= bottom + 0.5,
        "밑줄 윗변은 그림 아래 끝에 닿는다: 그림 아래 {bottom:.2}, 윗변 {top_edge:.2}"
    );
}

/// 반례: 글자처럼 취급 그림과 세로로 겹치지 않는 줄의 글자 밑줄은 글자 하강 위치를 그대로 쓴다.
#[test]
fn text_lines_without_picture_keep_the_text_descent() {
    let core = core();
    let (bin_data_id, _, _) = stored_picture_underline(&core);
    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let pictures: Vec<(f64, f64)> = nodes
        .iter()
        .filter(|node| {
            matches!(&node.node_type, RenderNodeType::Image(image) if image.bin_data_id == bin_data_id)
        })
        .map(|node| (node.bbox.y, node.bbox.y + node.bbox.height))
        .collect();
    assert!(!pictures.is_empty(), "1쪽에 글자처럼 취급 그림이 있다");
    let mut checked = 0;
    for line in nodes
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
    {
        let (top, bottom) = (line.bbox.y, line.bbox.y + line.bbox.height);
        if pictures.iter().any(|(y0, y1)| top < *y1 && bottom > *y0) {
            continue;
        }
        for child in &line.children {
            if let RenderNodeType::TextRun(run) = &child.node_type {
                if !run.text.trim().is_empty() {
                    assert_eq!(
                        run.style.underline_line_descent, None,
                        "그림 없는 줄 '{}' 은 글자 하강을 쓴다",
                        run.text
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0, "검사한 글자 조각이 있다");
}
