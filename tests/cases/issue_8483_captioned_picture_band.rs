//! 관계형·고정형(그림·캡션·본문 순서와 소속, 개요의 쪽 경계, 그림 윗변과 기호 뒤 본문 원점 ±2px).
//! 주석 갱신 2026-12-17 12:24:48 KST (Asia/Seoul). 직전 변경 067bbe568c, 2026-12-17 10:17:48 KST.
//! 2026-12-17, 1b42e81d17, 한컴 2024 Print, visual_sweep.py --silhouette-only
//! --compat 2024 --dpi 96 --print-bmp-full-color, 보정 전 2px 실루엣 일치율(Native Skia / fresh WASM).
//! 081226 최종보고서 116쪽, 전쪽 최저 34쪽 98.18/98.18%, 66·67쪽 각 99.90/99.90%, 68쪽 99.40/99.41%.
//! 92쪽 99.76/99.76%, 93쪽 99.72/99.73%, 95쪽 99.57/99.57%, 100·105쪽 각 99.63/99.45%.
//! 기준 pdf/issue8483/report-2024.pdf, mydocs/pr/assets/issue_8483/{native,wasm}/silhouette.tsv
//! 및 같은 폴더의 rhwp_NNN.png, report-2024-fonts.json. PDF의 96 DPI 그림 윗변은 556.7, 487.6px.
//! 67·68쪽 제목 번호는 ②·③. 95쪽과 100·105쪽의 본문 원점은 PDF Tm의 929와 822에 0.16을 곱한다.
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

fn report_2024() -> DocumentCore {
    use rhwp::renderer::font_environment::FontEnvironment;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut core = DocumentCore::from_bytes(
        &std::fs::read(root.join("samples/issue8483/report.hwp")).unwrap(),
    )
    .unwrap();
    core.set_hangul2024_compat(true);
    let supply =
        std::fs::read_to_string(root.join("mydocs/pr/assets/issue_8483/report-2024-fonts.json"))
            .unwrap();
    core.set_font_environment(Some(FontEnvironment::from_json(&supply).unwrap()))
        .unwrap();
    core
}

fn owner_runs(node: &RenderNode, owner: usize, out: &mut Vec<(String, BoundingBox)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        if run.para_index == Some(owner) {
            out.push((run.text.clone(), node.bbox));
        }
    }
    for child in &node.children {
        owner_runs(child, owner, out);
    }
}

#[test]
fn resupplied_outline_preserves_text_across_printed_pages() {
    let core = report_2024();
    let mut parts = Vec::new();
    for page in [92, 93] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let mut runs = Vec::new();
        owner_runs(&tree.root, 1179, &mut runs);
        parts.push(runs.into_iter().map(|(text, _)| text).collect::<String>());
    }
    assert!(parts[0].ends_with("행정정보화의 관"));
    assert!(parts[1].starts_with("점 및 연계효과"));
    let paragraph = &core.document().sections[2].paragraphs[1179];
    assert_eq!(parts.concat(), format!("•{}", paragraph.text));
    // 재공급 후 92쪽에 '관'이 더 들어가도 원본의 세 번째 줄은 '관'에서 시작한다.
    let stored: Vec<_> = paragraph
        .line_segs
        .iter()
        .map(|line| (line.text_start, line.vertical_pos))
        .collect();
    assert_eq!(
        stored,
        [(0, 61466), (42, 63338), (85, 0), (129, 1872), (177, 3744)]
    );
}

#[test]
fn print_symbol_supplier_positions_outline_and_literal_dots() {
    let core = report_2024();
    for (page, owner, marker, body, x) in [
        (95, 1213, "•", "체계적 과학적인", 148.64),
        (100, 53, "∙", "면적", 131.52),
        (105, 133, "∙", "면적", 131.52),
    ] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let mut runs = Vec::new();
        owner_runs(&tree.root, owner, &mut runs);
        assert_eq!(runs[0].0.trim(), marker);
        assert!(runs[1].0.starts_with(body));
        assert!(runs[0].1.x + runs[0].1.width <= runs[1].1.x + 0.01);
        assert!(
            (runs[1].1.x - x).abs() <= 2.0,
            "{page}쪽 본문 원점 {}",
            runs[1].1.x
        );
    }
}
