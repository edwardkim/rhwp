//! 고정형·관계형. 문서 #867의 문단 기준 바탕쪽 표와 쪽을 여는 캡션 표 아래 글줄의 원점을 검사한다.
//! 주석 갱신 2026-12-28T14:52:50+09:00 (새 파일).
//! 고정형은 전체 쪽수와 머리글·캡션·글줄의 한글 2020 인쇄본 원점(±2px)이고, 캡션·표·글줄의 순서는 관계형이다.
//! 측정 2026-12-28, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! coastal-rescue-boat-report.hwp: 전체 154쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 76쪽 99.28 / 99.32, 77쪽 99.98 / 99.99, 134쪽 99.34 / 99.30.
//!   전쪽 최저: Native 98.86(124쪽), fresh WASM 98.82(124쪽).
//! 증거: mydocs/pr/assets/issue_867_master_page_table/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs867/coastal-rescue-boat-report.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn find<'a>(root: &'a RenderNode, hit: impl Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if hit(node) {
            return Some(node);
        }
        stack.extend(node.children.iter().rev());
    }
    None
}

/// `start` 로 시작하는 글 조각의 상자.
fn run(root: &RenderNode, start: &str) -> BoundingBox {
    find(root, |node| {
        matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.starts_with(start))
    })
    .unwrap_or_else(|| panic!("{start} 없음"))
    .bbox
}

/// 바탕쪽 표의 문단 기준 가로 위치는 용지가 아니라 본문 왼쪽 끝에서 잰다.
#[test]
fn docs_867_paragraph_relative_master_table_opens_at_the_body_edge() {
    let core = open();
    assert_eq!(core.page_count(), 154);
    // 짝수 쪽과 홀수 쪽의 머리글은 서로 다른 바탕쪽 표다. 홀수 쪽 표의 글은 오른쪽 정렬이다.
    for (page, text, left) in [(76, "연안(해", 89.9), (77, "제 ", 432.7)] {
        let tree = core.build_page_render_tree(page - 1).expect("render tree");
        let master = find(&tree.root, |node| {
            matches!(node.node_type, RenderNodeType::MasterPage)
        })
        .expect("바탕쪽");
        let body = find(&tree.root, |node| {
            matches!(node.node_type, RenderNodeType::Body { .. })
        })
        .expect("본문");
        let table = find(master, |node| {
            matches!(node.node_type, RenderNodeType::Table(_))
        })
        .expect("바탕쪽 표");
        assert!((table.bbox.x - body.bbox.x).abs() <= 2.0, "{page}쪽 표");
        let x = run(master, text).x;
        assert!(
            (x - left).abs() <= 2.0,
            "{page}쪽 {text} {x:.1}, 한글 {left}"
        );
    }
}

/// 쪽을 여는 자리차지 표에 위쪽 캡션이 있어도 같은 문단의 글줄은 표 아래에 놓인다.
#[test]
fn docs_867_host_line_follows_its_captioned_page_top_table() {
    let tree = open().build_page_render_tree(75).expect("render tree");
    let body = find(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .expect("본문");
    let table = find(body, |node| {
        matches!(node.node_type, RenderNodeType::Table(_))
    })
    .expect("표")
    .bbox;
    let caption = run(body, "연안구조정 도입을");
    let host = run(body, "조달청 물품구매 적격심사 세부기준");
    assert!(caption.y + caption.height <= table.y);
    assert!(host.y >= table.y + table.height);
    // 저장 글줄 54810HU 는 본문 위끝에서 730.8px 아래다.
    let line = host.y - body.bbox.y;
    assert!((line - 730.8).abs() <= 2.0, "글줄 {line:.1}, 한글 730.8");
}

// 화면 경로 회귀. 24쪽의 WMF 두 개와 115쪽의 EMF 하나는 각 단일 PNG를 감싼다.
// 2026-12-28. 기존 154쪽 PDF의 출력 위치는 그대로 두고 실제 화면 자원의 형식과 crop을 검사한다.
#[test]
fn docs_867_screen_replays_cropped_metafile_bitmaps() {
    use rhwp::paint::RenderProfile;
    use serde_json::Value;

    fn cropped_images(node: &Value, out: &mut Vec<(Value, Value, String)>) {
        match node {
            Value::Object(obj) => {
                if node["type"] == "image" && node["crop"].is_object() {
                    out.push((
                        node["bbox"].clone(),
                        node["crop"].clone(),
                        node["mime"].as_str().unwrap().to_owned(),
                    ));
                }
                for child in obj.values() {
                    cropped_images(child, out);
                }
            }
            Value::Array(items) => {
                for item in items {
                    cropped_images(item, out);
                }
            }
            _ => {}
        }
    }
    let core = open();
    let pre: Value = serde_json::from_str(
        &core
            .get_canvaskit_document_preflight_native("default", RenderProfile::Screen)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(pre["scannedPages"], 154);
    assert_eq!(pre["complete"], true);
    assert_eq!(pre["eligible"], true, "{}", pre["blockers"]);
    for (page, count) in [(24, 2), (115, 1)] {
        let pictures = |profile| {
            let json = core
                .get_page_layer_tree_with_profile_native(page - 1, profile)
                .unwrap();
            let mut images = Vec::new();
            cropped_images(&serde_json::from_str(&json).unwrap(), &mut images);
            images
        };
        let screen = pictures(RenderProfile::Screen);
        let original = pictures(RenderProfile::HighQuality);
        assert_eq!(screen.len(), original.len());
        let mut converted = 0;
        for ((bbox, crop, mime), (expected_box, expected_crop, source)) in
            screen.iter().zip(&original)
        {
            assert_eq!((bbox, crop), (expected_box, expected_crop));
            if source == "image/svg+xml" {
                assert_eq!(mime, "image/png");
                converted += 1;
            } else {
                assert_eq!(mime, source);
            }
        }
        assert_eq!(converted, count, "page {page}");
        // 사전 검사와 화면 재생 후에도 같은 캐시로 SVG를 내보낼 수 있어야 한다.
        let svg = core.render_page_svg_native(page - 1).unwrap();
        assert!(
            svg.matches("data:image/svg+xml;base64,").count() >= count,
            "missing embedded metafile SVG on page {page}"
        );
    }
}
