//! 주석 갱신: 2026-12-18T12:52:00+09:00.
//! 관계형: Square 그림과 글줄의 교집합, BehindText 대조 및 원본 LineSeg 보존.
//! 고정형: 독립 Print 2쪽의 제목 원점과 전진 폭 ±1px, 결측 한글·영문 전진 HU.
//! Native/fresh WASM 전 3쪽씩 raw 100.00% (한컴 2020 Hancom PDF, 96dpi).
//! 증적: mydocs/pr/assets/issue6970-declared-hangul/.
//! #7104 메인터너 보정: 앞 단에 연결되어 다음 단에 놓이는 Square 그림.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::{control::Control, shape::TextWrap};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

fn source() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/issue_6970/synth_no_ls_square_wrap.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn collect(node: &RenderNode, pictures: &mut Vec<BoundingBox>, lines: &mut Vec<BoundingBox>) {
    match &node.node_type {
        RenderNodeType::Image(image) if matches!(image.para_index, Some(6 | 12 | 19)) =>
            pictures.push(node.bbox),
        RenderNodeType::TextLine(_) if node.children.iter().any(|child|
            matches!(&child.node_type, RenderNodeType::TextRun(run) if !run.text.trim().is_empty())) =>
            lines.push(node.bbox),
        _ => {}
    }
    for child in &node.children {
        collect(child, pictures, lines);
    }
}

fn intersections(core: &DocumentCore) -> Vec<(BoundingBox, BoundingBox)> {
    let tree = core.build_page_render_tree(0).unwrap();
    let (mut pictures, mut lines) = (Vec::new(), Vec::new());
    collect(&tree.root, &mut pictures, &mut lines);
    assert_eq!(pictures.len(), 3, "그림을 누락시켜 겹침을 없애면 안 된다");
    assert!(lines.len() > 30, "본문을 누락시켜 통과하면 안 된다");
    let mut overlaps = Vec::new();
    for image in pictures {
        for line in &lines {
            let x = (image.x + image.width).min(line.x + line.width) - image.x.max(line.x);
            let y = (image.y + image.height).min(line.y + line.height) - image.y.max(line.y);
            if x > 0.5 && y > 0.5 {
                overlaps.push((image, *line));
            }
        }
    }
    overlaps
}

#[test]
fn issue_6970_no_ls_text_avoids_previous_column_pictures_on_same_page() {
    let core = source();
    assert_eq!(core.page_count(), 3);
    assert!(core.document().sections[0].paragraphs[39]
        .line_segs
        .is_empty());
    assert!(
        intersections(&core).is_empty(),
        "실제 그림과 본문이 교차함: {:?}",
        intersections(&core)
    );
    assert!(
        core.document().sections[0].paragraphs[39]
            .line_segs
            .is_empty(),
        "렌더 전용 행을 원본 저장 LineSeg로 바꾸지 않는다"
    );
}

#[test]
fn issue_6970_behind_text_pictures_do_not_reserve_a_side_lane() {
    let mut core = source();
    let mut document = core.document().clone();
    for index in [6, 12, 19] {
        for control in &mut document.sections[0].paragraphs[index].controls {
            if let Control::Picture(picture) = control {
                picture.common.text_wrap = TextWrap::BehindText;
            }
        }
    }
    core.set_document(document);
    assert!(
        !intersections(&core).is_empty(),
        "BehindText는 본문 뒤에 겹칠 수 있다"
    );
}

/// 같은 행의 빈 우측 lane을 다음 글줄로 세어 마지막 제목을 벌리면 안 된다.
#[test]
fn issue_6970_empty_wrap_lane_does_not_justify_final_heading() {
    let core = source();
    let tree = core.build_page_render_tree(1).unwrap();
    fn collect(node: &RenderNode, found: &mut Vec<(usize, BoundingBox)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if let Some(index @ (88 | 93 | 99)) = run.para_index {
                if !run.text.is_empty() {
                    found.push((index, node.bbox));
                }
            }
        }
        for child in &node.children {
            collect(child, found);
        }
    }
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    // 한컴 2020 PDF는 Arial에 없는 한글을 HCRDotum-Bold(0.97em)로 인쇄한다.
    for (index, x, y, width) in [
        (88, 276.48, 264.48, 62.08),
        (93, 279.52, 370.08, 31.04),
        (99, 276.64, 469.28, 46.56),
    ] {
        let bbox = found.iter().find(|(i, _)| *i == index).unwrap().1;
        assert!((bbox.x - x).abs() <= 1.0, "제목 {index} x={bbox:?}");
        assert!((bbox.y - y).abs() <= 1.0, "제목 {index} y={bbox:?}");
        assert!(
            (bbox.width - width).abs() <= 1.0,
            "제목 {index} 폭={bbox:?}"
        );
    }
}

#[test]
fn issue_6970_declared_hangul_fallback_keeps_latin_advance() {
    let core = source();
    let trace: serde_json::Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(1, r#"{"maxCharacters":4096}"#)
            .unwrap(),
    )
    .unwrap();
    let records = trace["records"].as_array().unwrap();
    let heading: Vec<_> = records
        .iter()
        .filter(|r| {
            r["source"]["paragraphIndex"] == 81
                && matches!(r["source"]["character"].as_str(), Some("쵩" | "췲" | "칻"))
        })
        .collect();
    assert_eq!(heading.len(), 3);
    for record in heading {
        assert_eq!(record["document"]["face"], "ARIAL");
        assert_eq!(record["document"]["substFont"], "함초롬돋움");
        assert_eq!(record["layoutMetric"]["aliasResolvedFace"], "HCR Dotum");
        assert_eq!(record["layoutMetric"]["finalAdvanceHwpunit"], 1164);
    }
    let digits: Vec<_> = records
        .iter()
        .filter(|r| r["source"]["paragraphIndex"] == 82 && r["source"]["character"] == "8")
        .collect();
    assert_eq!(digits.len(), 2);
    for record in digits {
        assert_eq!(record["layoutMetric"]["aliasResolvedFace"], "Arial");
        assert_eq!(record["layoutMetric"]["finalAdvanceHwpunit"], 556);
    }
}
