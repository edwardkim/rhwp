//! 관계형·고정형. 문서 #268·#714에 저장된 인쇄 배율(97%)이 인쇄 출력에만 쪽 원점 기준으로 걸리는지, HWPX로 저장해도 남는지, 배율이 100%인 문서는 그대로인지, 쪽 첫 문단과 그림 띠·표 아래 글줄이 저장된 자리에 놓이는지 검사한다. 고정형은 한글 2020 인쇄본의 전체 쪽수와 쪽마다 놓인 문단이다.
//! 주석 갱신 2027-01-01T04:06:31+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #268 monthly-disaster-outlook.hwp: 전체 54쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 7쪽 99.97 / 99.99, 20쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.25(13쪽), fresh WASM 98.05(13쪽).
//! #714 performing-arts-promotion-plan.hwp: 전체 107쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 16쪽 99.93 / 99.93, 29쪽 96.97 / 96.97, 52쪽 99.99 / 99.98.
//!   전쪽 최저: Native 96.97(29쪽), fresh WASM 96.97(29쪽).
//! 증거: mydocs/pr/assets/issue_268_print_zoom/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{GroupKind, LayerNodeKind, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const DISASTER: &str = "samples/docs268/monthly-disaster-outlook.hwp";
const ARTS: &str = "samples/docs714/performing-arts-promotion-plan.hwp";
/// 저장된 인쇄 배율이 100%인 문서.
const FULL_SIZE: &str = "samples/docs562/graduate-employment-press-release.hwp";

fn open(name: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn layer(core: &DocumentCore, profile: RenderProfile) -> PageLayerTree {
    core.build_page_layer_tree_with_profile(0, profile)
        .expect("layer tree")
}

/// 쪽 내용 전체를 담은 변환 묶음의 행렬. 변환 묶음 앞에는 종이 전체의 흰 바탕만 있다.
fn page_transform(tree: &PageLayerTree) -> Option<[f64; 6]> {
    let LayerNodeKind::Group { children, .. } = &tree.root.kind else {
        panic!("root group");
    };
    let [paper, content] = children.as_slice() else {
        return None;
    };
    let (
        LayerNodeKind::Leaf { ops },
        LayerNodeKind::Group {
            group_kind: GroupKind::Group(group),
            ..
        },
    ) = (&paper.kind, &content.kind)
    else {
        return None;
    };
    let [PaintOp::PageBackground { bbox, background }] = ops.as_slice() else {
        return None;
    };
    assert_eq!(
        (bbox.width, bbox.height),
        (tree.page_width, tree.page_height)
    );
    assert_eq!(background.background_color, Some(0x00FF_FFFF));
    group.paint_transform
}

const ZOOM_97: [f64; 6] = [0.97, 0.0, 0.0, 0.97, 0.0, 0.0];

/// 인쇄 출력은 쪽 원점에서 97%로 줄고 종이 크기는 그대로다. 화면 출력에는 배율이 없다.
#[test]
fn docs_268_print_scales_the_page_from_its_origin() {
    for (name, pages) in [(DISASTER, 54), (ARTS, 107)] {
        let core = open(name);
        assert_eq!(core.page_count(), pages, "{name}");
        let print = layer(&core, RenderProfile::Print);
        assert_eq!(page_transform(&print), Some(ZOOM_97), "{name}");
        let screen = layer(&core, RenderProfile::Screen);
        assert_eq!(page_transform(&screen), None, "{name}: 화면");
        // 인쇄 출력의 종이는 장치 픽셀로 내림하므로 화면 종이와 1.5px 안에서 다르다.
        assert!(
            (print.page_width - screen.page_width).abs() < 1.5
                && (print.page_height - screen.page_height).abs() < 1.5,
            "{name}: 종이 크기"
        );
    }
}

/// HWPX로 저장하고 다시 열어도 `settings.xml`의 배율로 같은 인쇄 출력을 낸다.
#[test]
fn docs_268_saved_hwpx_keeps_the_print_zoom() {
    let saved = open(DISASTER).export_hwpx_native().expect("export hwpx");
    let core = DocumentCore::from_bytes(&saved).expect("reopen");
    assert_eq!(
        page_transform(&layer(&core, RenderProfile::Print)),
        Some(ZOOM_97)
    );
}

/// 배율이 100%로 저장된 문서의 인쇄 출력에는 변환 묶음을 두지 않는다.
#[test]
fn docs_268_full_size_print_has_no_transform() {
    let core = open(FULL_SIZE);
    assert_eq!(page_transform(&layer(&core, RenderProfile::Print)), None);
}

/// 표 밖 본문 문단의 글줄 `(문단, 위끝, 아래끝)` 을 놓인 순서로 모은다.
fn lines(core: &DocumentCore, number: u32) -> Vec<(usize, f64, f64)> {
    fn walk(node: &RenderNode, out: &mut Vec<(usize, f64, f64)>) {
        match &node.node_type {
            RenderNodeType::Table(_) => return,
            RenderNodeType::TextLine(line) => out.extend(
                line.para_index
                    .map(|para| (para, node.bbox.y, node.bbox.y + node.bbox.height)),
            ),
            _ => {}
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(
        &core
            .build_page_render_tree(number - 1)
            .expect("render tree")
            .root,
        &mut out,
    );
    out
}

/// 글줄 아래 자리차지 그림 띠가 다음 문단의 앞 간격을 삼킨다. 앞 간격을 다시 더하면 52쪽
/// 끝 문단이 넘쳐 53·54쪽의 문단이 한 쪽씩 밀린다.
#[test]
fn docs_714_picture_band_absorbs_the_next_leading_space() {
    let core = open(ARTS);
    assert!(lines(&core, 52).iter().any(|line| line.0 == 1021));
    assert!(lines(&core, 53).iter().all(|line| line.0 > 1021));
    assert_eq!(lines(&core, 54).first().map(|line| line.0), Some(1065));
}

/// 문단 242 의 둘째 글줄은 표 띠 아래끝(39516HU)에 저장됐다. 첫 글줄은 표 위에, 둘째 글줄은
/// 표 아래에 놓이고 다음 문단은 저장 간격 2100HU 만큼 더 아래에서 시작한다.
#[test]
fn docs_714_second_host_line_sits_below_its_table() {
    let core = open(ARTS);
    let found = lines(&core, 16);
    let host: Vec<_> = found.iter().filter(|line| line.0 == 242).collect();
    assert_eq!(host.len(), 2, "{found:?}");
    assert!(host[1].1 - host[0].2 > 400.0);
    let next = found.iter().find(|line| line.0 == 243).expect("paragraph");
    let gap = next.1 - host[1].1;
    assert!((gap - 2100.0 / 75.0).abs() < 1.0, "{gap}");
}

/// 머리 도형 뒤의 굵은 휴먼명조를 트루타입으로 공급해도 저장한 줄이 넘친다고 보고 줄 경계를 앞당기지 않는다.
#[test]
fn docs_268_supplied_bold_face_keeps_stored_rows() {
    let mut core = open(DISASTER);
    let environment = FontEnvironment::from_json(
        r#"{"id":"docs-268-human","preserveSourceMetrics":true,"substitutions":{"휴먼명조":"휴먼명조"},"trueTypeFaces":["휴먼명조"]}"#,
    )
    .expect("environment");
    core.set_font_environment(Some(environment))
        .expect("set environment");
    let tree = core.build_page_render_tree(19).expect("page 20");
    let mut rows = Vec::new();
    collect_rows(&tree.root, &mut rows);
    let first = rows
        .iter()
        .position(|row| row.contains("발화열원별 화재발생현황은"))
        .expect("첫 줄");
    let ends = [
        "35.8%(1,171건)로",
        "불꽃․불티",
        "8.6%(280건)",
        "순으로 발생함.",
    ];
    for (row, end) in rows[first..].iter().zip(ends) {
        assert!(row.trim_end().ends_with(end), "{end}: {row}");
    }
}

/// 휴먼모음T의 줄임표는 글꼴 폭 그대로 1em 을 전진한다. 38쪽 `…』`는 두 글자가 모두 온 폭이다.
#[test]
fn docs_268_moeum_ellipsis_keeps_its_full_advance() {
    fn find(node: &RenderNode, out: &mut Vec<(f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text.trim_end() == "…』" {
                out.push((node.bbox.width, run.style.font_size));
            }
        }
        for child in &node.children {
            find(child, out);
        }
    }
    let tree = open(DISASTER).build_page_render_tree(37).expect("page 38");
    let mut found = Vec::new();
    find(&tree.root, &mut found);
    let [(width, size)] = found[..] else {
        panic!("{found:?}");
    };
    // 온 폭 두 글자와 이 글꼴의 빈칸(0.3em)이다.
    assert!((width - size * 2.3).abs() < 1.0, "{width} {size}");
}

/// 글줄을 그려지는 순서대로 모은다.
fn collect_rows(node: &RenderNode, rows: &mut Vec<String>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let mut text = String::new();
        collect_text(node, &mut text);
        rows.push(text);
        return;
    }
    for child in &node.children {
        collect_rows(child, rows);
    }
}

fn collect_text(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(&run.text);
    }
    for child in &node.children {
        collect_text(child, out);
    }
}
