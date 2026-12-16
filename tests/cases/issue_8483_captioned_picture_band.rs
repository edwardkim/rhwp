//! 관계형·고정형(그림과 뒤 문단의 소속 및 순서, 그림 윗변 ±2px).
//! 주석 갱신 2026-12-17 05:06:37 KST (Asia/Seoul). 직전 변경 a1bae235e9, 2026-12-16 21:43:09 KST.
//! 2026-12-16, 57b1596b02, 한컴 2022 Print, visual_sweep.py --silhouette-only
//! --compat 2022 --dpi 96 --print-bmp-full-color, 보정 전 2px 실루엣 일치율(Native Skia / fresh WASM).
//! 081226 최종보고서 116쪽, 전쪽 최저 98.73/98.75%, 66쪽 100.00/100.00%,
//! 67쪽 99.45/99.46%, 68쪽 99.98/99.98%. 한컴 2022·2024 Print의 67·68쪽 제목 번호는 ②·③.
//! 기준 pdf/issue8483/report-2022.pdf, mydocs/pr/assets/issue_8483/{native,wasm}/silhouette.tsv
//! 및 같은 폴더의 rhwp_066.png, rhwp_067.png, rhwp_068.png. PDF의 96 DPI 그림 윗변은 556.7, 487.6px.
//! 기준 11684e841d에서는 66쪽 뒤 문단이 20px 밀리고 67쪽 그림이 앞 줄을 가렸다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

#[derive(Default)]
struct Band {
    host: Vec<BoundingBox>,
    images: Vec<BoundingBox>,
    captions: Vec<BoundingBox>,
    next: Vec<BoundingBox>,
}

fn collect(node: &RenderNode, owner: usize, band: &mut Band) {
    match &node.node_type {
        RenderNodeType::Header
        | RenderNodeType::Footer
        | RenderNodeType::MasterPage
        | RenderNodeType::FootnoteArea => return,
        RenderNodeType::TextLine(line) => match line.para_index {
            Some(i) if i == owner => band.host.push(node.bbox),
            Some(i) if i == owner + 1 => band.next.push(node.bbox),
            Some(0) if !band.images.is_empty() && band.next.is_empty() => {
                band.captions.push(node.bbox)
            }
            _ => {}
        },
        RenderNodeType::Image(image) if image.para_index == Some(owner) => {
            band.images.push(node.bbox)
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, owner, band);
    }
}

fn check(page: u32, owner: usize, print_top: f64) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue8483/report.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let paragraphs = &core.document().sections[2].paragraphs;
    let stored = &paragraphs[owner].line_segs;
    let next = &paragraphs[owner + 1].line_segs;
    let tree = core.build_page_render_tree(page - 1).unwrap();
    let mut band = Band::default();
    collect(&tree.root, owner, &mut band);
    assert_eq!(band.host.len(), 2);
    assert_eq!(band.images.len(), 1);
    assert_eq!(band.captions.len(), 1);
    assert_eq!(band.next.len(), next.len());
    let image = band.images[0];
    let caption = band.captions[0];
    assert!(
        band.host[1].y + band.host[1].height <= image.y,
        "그림이 본문을 가림"
    );
    assert!((image.y - print_top).abs() <= 2.0, "그림 윗변 {}", image.y);
    assert!(image.y + image.height <= caption.y);
    assert!(caption.y + caption.height <= band.next[0].y);
    // 다음 문단의 저장 첫 줄에는 이미 그림, 캡션과 여백이 반영돼 있다.
    let expected = f64::from(next[0].vertical_pos - stored[0].vertical_pos) / 75.0;
    let actual = band.next[0].y - band.host[0].y;
    assert!(
        (actual - expected).abs() < 0.1,
        "문단 간격 {actual}, 저장 간격 {expected}"
    );
}

#[test]
fn first_line_picture_does_not_repeat_successor_spacing() {
    check(66, 885, 556.7);
}

#[test]
fn last_line_picture_clears_text_and_preserves_caption() {
    check(67, 894, 487.6);
}

#[test]
fn skipped_outline_level_keeps_numbering_across_pages() {
    fn heading(node: &RenderNode, owner: usize, text: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.para_index == Some(owner) {
                text.push_str(&run.text);
            }
        }
        for child in &node.children {
            heading(child, owner, text);
        }
    }

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue8483/report.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    // (3) 시스템 유지보수 다음의 본문은 개요 수준 2에서 4로 내려간다.
    // 그 뒤 실제로 등장하는 수준 3의 첫 제목은 두 번째 항목이다.
    for (page, owner, expected) in [
        (67, 895, "②시스템 이력 관리"),
        (68, 899, "③시스템 변경 관리"),
    ] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let mut text = String::new();
        heading(&tree.root, owner, &mut text);
        assert_eq!(text, expected, "{page}쪽 개요 번호와 제목");
    }
}
