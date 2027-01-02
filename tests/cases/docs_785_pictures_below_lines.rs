//! 관계형과 고정형. 문서 #785에서 쪽 영역 제한을 끈 그림과 글줄 아래 그림이 저장된 쪽에 남고, 뒤 문단이 그림 띠 아래에서 이어지는지 검사한다. 전체 쪽수와 글줄의 기준선은 한글 2020 인쇄본 PDF에서 읽은 고정형(±2px)이다.
//! 주석 갱신 2027-01-02 18:50 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #785 `highrise-safety-standard-manual.hwp` 558쪽: 전쪽 최저 Native 98.04%(459쪽)·fresh WASM 98.12%(459쪽); 9쪽 100.00·100.00, 54쪽 99.96·99.96, 117쪽 99.97·99.97, 122쪽 100.00·100.00, 161쪽 99.34·99.34, 341쪽 99.98·99.98, 385쪽 99.55·99.60, 387쪽 99.77·99.80, 428쪽 100.00·99.99, 459쪽 98.04·98.12, 499쪽 99.83·99.91, 500쪽 100.00·100.00, 501쪽 100.00·100.00, 507쪽 99.26·99.29, 515쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_785_manual_picture_flow/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const MANUAL: &str = "samples/docs785/highrise-safety-standard-manual.hwp";

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn runs(core: &DocumentCore, number: u32) -> Vec<(TextRunNode, BoundingBox)> {
    fn collect(node: &RenderNode, found: &mut Vec<(TextRunNode, BoundingBox)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            found.push((run.clone(), node.bbox));
        }
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

fn nodes(core: &DocumentCore, number: u32) -> Vec<RenderNode> {
    fn collect(node: &RenderNode, found: &mut Vec<RenderNode>) {
        found.push(node.clone());
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

/// 쪽에서 `needle`(빈칸 없는 글)이 시작하는 줄들의 기준선.
fn baselines(core: &DocumentCore, number: u32, needle: &str) -> Vec<f64> {
    let mut text = String::new();
    let mut owners = Vec::new();
    for (run, bbox) in runs(core, number) {
        for ch in run.text.chars().filter(|ch| !ch.is_whitespace()) {
            text.push(ch);
            owners.extend(std::iter::repeat_n(bbox.y + run.baseline, ch.len_utf8()));
        }
    }
    text.match_indices(needle)
        .map(|(at, _)| owners[at])
        .collect()
}

/// 인쇄본의 (쪽, 글, 기준선 px)과 견준다.
fn assert_printed(core: &DocumentCore, printed: &[(u32, &str, f64)]) {
    let mut wrong = Vec::new();
    for &(page, needle, expected) in printed {
        let found = baselines(core, page, needle);
        if !found.iter().any(|y| (y - expected).abs() <= 2.0) {
            wrong.push(format!("{page}쪽 {needle}: {found:?} ≠ {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 쪽 영역 제한이 없는 자리차지 그림은 저장된 쪽에 남고, 글줄과 그림은 문단 원점에서 차례로 놓인다.
#[test]
fn docs_785_pictures_keep_their_stored_page_and_origin() {
    let core = open(MANUAL, 558);
    assert_printed(
        &core,
        &[
            // 음수 오프셋이 앞 쪽에서 소비된 그림은 쪽 맨 위에서 시작한다.
            (122, "수압개폐기는최고위의", 370.4),
            // 오프셋이 줄 높이와 같은 그림 아래의 문단은 그림 띠 끝에서 시작한다.
            (117, "습식폐쇄형과건식", 708.0),
            (117, "Pre-actionValve를중심으로", 844.0),
            // 빈 줄 아래의 묶음 도형도 오프셋만큼 내려간다.
            (507, "비상전원의설치장소는", 451.7),
            (507, "견딜수있는구조를말하며", 960.5),
            // 글줄만 다음 쪽으로 넘어간 문단의 그림도 앞 문단 아래 간격 뒤에서 시작한다.
            (9, "사례이다.", 476.6),
            (9, "(2)FIMS", 535.3),
            (341, "로점유해서사용할수도있다.", 807.5),
            // 줄이 그림 아래로 내려가 저장된 문단은 그림 높이를 한 번만 더한다.
            (385, "전선에전류가흐르면", 856.5),
            (385, "전이발생하면그림과", 1000.5),
        ],
    );
}

/// 칸 안 글줄 아래의 그림은 줄 전진과 겹쳐 세지 않고, 그림이 민 줄에서 그림 높이를 다시 더하지 않는다.
#[test]
fn docs_785_cell_pictures_do_not_grow_their_rows_twice() {
    let core = open(MANUAL, 558);
    assert_printed(
        &core,
        &[
            (499, "FireResistant의약어로", 601.1),
            (499, "아래그림에서", 639.8),
            (499, "절연체의외경이", 857.4),
            (499, "MHz라는것을", 950.1),
        ],
    );
}

/// 글꼴 이름이 없는 옛 여러 줄 수식은 선언 상자에 맞으면 그 높이를 쓰고 앞 빈칸과 한 줄에 놓인다.
#[test]
fn docs_785_old_multiline_equation_keeps_its_stored_box() {
    let core = open(MANUAL, 558);
    assert_printed(
        &core,
        &[
            (161, "1.비상전원으로절환한", 221.8),
            (161, "(3)방수량은,다음과같이산", 819.2),
        ],
    );
    // 다섯 행의 선언 높이는 5575HU 이고, 인쇄본의 행 간격은 14.9px 다.
    let heights: Vec<f64> = nodes(&core, 161)
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::Equation(_)))
        .map(|node| node.bbox.height)
        .collect();
    assert!(
        heights
            .iter()
            .any(|height| (height - 5575.0 / 75.0).abs() < 0.1),
        "{heights:?}"
    );
}

/// 강제 줄바꿈 뒤 빈 줄에 놓인 표의 오프셋은 그 빈 줄에서 잰다.
#[test]
fn docs_785_table_on_the_empty_last_line_hangs_from_that_line() {
    let core = open(MANUAL, 558);
    assert_printed(
        &core,
        &[
            (54, "가입식소화기", 264.3),
            (54, "소화기의내용년수", 418.6),
            (54, "구적으로사용가능", 995.8),
        ],
    );
}

/// 바탕 슬롯의 모서리 따옴표는 한글 글자와 같은 한 칸이다.
#[test]
fn docs_785_corner_quotes_fill_one_cell() {
    let core = open(MANUAL, 558);
    let widths: Vec<f64> = runs(&core, 515)
        .iter()
        .filter(|(run, _)| matches!(run.text.as_str(), "⌜" | "인정품"))
        .map(|(run, bbox)| bbox.width / run.text.chars().count() as f64)
        .collect();
    assert!(widths.len() >= 3, "{widths:?}");
    // 인쇄본의 `⌜인정품⌟` 은 글자마다 8.71pt 다.
    for width in widths {
        assert!((width * 0.75 - 8.71).abs() < 0.15, "{width}px");
    }
}

/// 인쇄로 옮긴 WMF 그림의 (상자, SVG).
fn print_images(core: &DocumentCore, number: u32) -> Vec<(BoundingBox, String)> {
    fn collect(node: &LayerNode, found: &mut Vec<(BoundingBox, String)>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                children.iter().for_each(|child| collect(child, found));
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, found)
            }
            LayerNodeKind::Leaf { ops } => found.extend(ops.iter().filter_map(|op| match op {
                PaintOp::Image {
                    bbox,
                    resolved: Some(payload),
                    ..
                } => Some((*bbox, std::str::from_utf8(&payload.data).ok()?.to_owned())),
                _ => None,
            })),
        }
    }
    let tree = core
        .build_page_layer_tree_with_profile(number - 1, RenderProfile::Print)
        .expect("인쇄 쪽");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

/// 인쇄 WMF 의 빗금은 그림 배율과 관계없이 종이에서 8pt 간격이다.
#[test]
fn docs_785_print_hatch_keeps_its_paper_size() {
    let core = open(MANUAL, 558);
    for page in [428, 459] {
        let mut tiles = 0;
        for (bbox, svg) in print_images(&core, page) {
            let xml = roxmltree::Document::parse(&svg).expect("SVG");
            let Some(view) = xml
                .root_element()
                .attribute("width")
                .and_then(|value| value.parse::<f64>().ok())
            else {
                continue;
            };
            for tile in xml
                .descendants()
                .filter(|node| node.has_attribute("data-rhwp-wmf-hatch"))
            {
                let number = |name: &str| tile.attribute(name).unwrap().parse::<f64>().unwrap();
                let scale: f64 = tile
                    .attribute("patternTransform")
                    .and_then(|value| value.split(['(', ' ', ')']).nth(1))
                    .expect("타일 배율")
                    .parse()
                    .unwrap();
                let points = number("width") * scale * bbox.width / view * 0.75;
                assert!((points - 8.0).abs() < 0.05, "{page}쪽 {points}pt");
                tiles += 1;
            }
        }
        assert!(tiles > 0, "{page}쪽에 빗금 그림이 없다");
    }
}

/// 글자 간격을 적지 않은 WMF 글은 기준 장치의 정수 픽셀만큼 전진한다.
#[test]
fn docs_785_print_text_without_spacing_advances_by_whole_pixels() {
    let mut core = open(MANUAL, 558);
    for name in ["바탕체", "Times New Roman"] {
        core.register_metafile_font_native(
            name,
            include_bytes!("../fixtures/fonts/last-resort/LastResort-Regular.ttf"),
            0,
        )
        .expect("글꼴 등록");
    }
    let mut gaps = 0;
    for (_, svg) in print_images(&core, 459) {
        // 인쇄본에서 읽은 그림 폭(장치 단위)과 기준 장치 픽셀 수.
        let Some((window, pixels)) = [(4864.0, 49.0), (4896.0, 49.0), (5664.0, 57.0)]
            .into_iter()
            .find(|(window, _)| svg.contains(&format!("data-rhwp-wmf-window=\"0 0 {window} ")))
        else {
            continue;
        };
        let xml = roxmltree::Document::parse(&svg).expect("SVG");
        for text in xml
            .descendants()
            .filter(|node| node.has_attribute("data-rhwp-print-wmf-text"))
        {
            // 마지막 수단 글꼴은 같은 문자 구획의 글자를 모두 같은 상자로 그린다.
            let glyphs: Vec<(f64, usize)> = text
                .descendants()
                .filter_map(|node| node.attribute("d"))
                .map(|d| {
                    let x = d.split(' ').nth(1).unwrap().parse().unwrap();
                    (x, d.split(' ').count())
                })
                .collect();
            for pair in glyphs.windows(2).filter(|pair| pair[0].1 == pair[1].1) {
                let steps = (pair[1].0 - pair[0].0) * pixels / window;
                assert!((steps - steps.round()).abs() < 0.02, "{steps}픽셀");
                assert!(steps >= 1.0, "{steps}픽셀");
                gaps += 1;
            }
        }
    }
    assert!(gaps > 0, "글자 간격 없는 글이 없다");
}
