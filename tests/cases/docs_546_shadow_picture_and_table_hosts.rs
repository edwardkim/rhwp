//! 관계형·고정형. 문서 #546: 그림자 그림의 줄 상자, 적은 색 그림의 인쇄 압축, 나뉜 표 뒤 빈 문단, 쪽을 여는 표의 문단 줄, 어울림 표 오프셋을 검사한다. 순서·포함·개수는 관계형, 전체 쪽수와 인쇄본에서 잰 ±2px 좌표는 고정형이다.
//! 주석 갱신 2027-01-02T18:04:28+09:00 (191쪽의 빈 문단 줄 검사를 다음 글의 자리 검사로 바꿈). 직전 변경 ee009877b4 2027-01-01T07:06:26+09:00.
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! digital-evidence-report.hwp: 전체 231쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 91쪽 98.02 / 98.08, 137쪽 100.00 / 100.00, 178쪽 100.00 / 100.00, 191쪽 100.00 / 100.00, 219쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.02(91쪽), fresh WASM 98.08(91쪽).
//! 증거: mydocs/pr/assets/issue_632_cell_pictures_and_table_hosts/digital/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs632/digital-evidence-report.hwp";

fn open(pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), pages, "{SAMPLE}");
    core
}

/// `keep` 이 고른 노드를 그리는 순서로 모은다.
fn pick<'a, T>(root: &'a RenderNode, keep: impl Fn(&'a RenderNode) -> Option<T>) -> Vec<T> {
    let (mut found, mut stack) = (Vec::new(), vec![root]);
    while let Some(node) = stack.pop() {
        found.extend(keep(node));
        stack.extend(node.children.iter().rev());
    }
    found
}

fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

/// 글줄의 기준선과 글자.
fn baselines(root: &RenderNode) -> Vec<(f64, String)> {
    pick(root, |node| match &node.node_type {
        RenderNodeType::TextLine(line) => Some((node.bbox.y + line.baseline, shown(node))),
        _ => None,
    })
}

/// `printed` 의 각 글줄이 쪽에 한 번만, 적힌 순서대로, 인쇄본 기준선 ±2px 안에 있다.
fn assert_printed_baselines(root: &RenderNode, printed: &[(&str, f64)]) {
    let lines = baselines(root);
    let mut last = 0.0;
    for (start, expected) in printed {
        let found: Vec<_> = lines
            .iter()
            .filter(|(_, text)| text.trim_start().starts_with(start))
            .collect();
        assert_eq!(found.len(), 1, "{start}: {found:?}");
        let y = found[0].0;
        assert!((y - expected).abs() <= 2.0, "{start}: {y} / {expected}");
        assert!(y > last, "{start}: {y} <= {last}");
        last = y;
    }
}

fn pictures(root: &RenderNode, para: usize) -> Vec<BoundingBox> {
    pick(root, |node| match &node.node_type {
        RenderNodeType::Image(image) if image.para_index == Some(para) => Some(node.bbox),
        _ => None,
    })
}

/// 인쇄 경로가 그리는 그림.
fn printed_images(core: &DocumentCore, number: u32) -> Vec<PaintOp> {
    fn collect(node: &LayerNode, out: &mut Vec<PaintOp>) {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => children.iter().for_each(|c| collect(c, out)),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                collect(child, out)
            }
            LayerNodeKind::Leaf { ops } => out.extend(
                ops.iter()
                    .filter(|op| matches!(op, PaintOp::Image { .. }))
                    .cloned(),
            ),
        }
    }
    let tree = core
        .build_page_layer_tree_with_profile(number - 1, RenderProfile::Print)
        .expect("layer tree");
    let mut out = Vec::new();
    collect(&tree.root, &mut out);
    out
}

fn table_box(root: &RenderNode, para: usize) -> BoundingBox {
    let found = pick(root, |node| match &node.node_type {
        RenderNodeType::Table(table) if table.para_index == Some(para) => Some(node.bbox),
        _ => None,
    });
    assert_eq!(found.len(), 1, "{para}: {found:?}");
    found[0]
}

/// 바깥 그림자가 있는 굵은 테두리 그림은 테두리와 그림자까지 한 줄로 차지한다.
#[test]
fn docs_546_shadowed_picture_line_holds_its_border_and_shadow() {
    let core = open(231);
    let tree = core.build_page_render_tree(90).expect("91");
    for para in [592, 595] {
        let [picture] = pictures(&tree.root, para)[..] else {
            panic!("{para}");
        };
        // 저장 줄 왼쪽 위에서 그림까지는 그림자 범위와 바깥으로 자란 테두리의 몫이다.
        let line = pick(&tree.root, |node| match &node.node_type {
            RenderNodeType::TextLine(line) if line.para_index == Some(para) => Some(node.bbox),
            _ => None,
        })[0];
        // 가로는 문단 정렬이 남은 폭을 나누므로 그림자 몫이 양쪽에 남는지만 본다.
        for side in [
            picture.x - line.x,
            line.x + line.width - picture.x - picture.width,
        ] {
            assert!(
                (1978.5 / 75.0 - 0.5..=1978.5 / 75.0 + 2.0).contains(&side),
                "{picture:?} {line:?}"
            );
        }
        assert!(
            (picture.y - line.y - 1378.5 / 75.0).abs() <= 0.5,
            "{picture:?} {line:?}"
        );
    }
    assert_printed_baselines(
        &tree.root,
        &[
            ("[그림 2-3]", 252.8),
            ("라) Jumplist", 306.7),
            ("[그림 2-4]", 550.9),
            ("AutomaticDestinations", 596.5),
            ("마) Windows10", 785.3),
        ],
    );
}

/// 색이 32개보다 적은 그림도 인쇄가 모서리를 다듬은 뒤 32색에 이르면 JPEG 로 전달한다.
#[test]
fn docs_546_low_colour_picture_is_smoothed_into_a_jpeg() {
    let core = open(231);
    let images = printed_images(&core, 137);
    let [PaintOp::Image {
        resolved: Some(payload),
        ..
    }] = &images[..]
    else {
        panic!("{}", images.len());
    };
    assert_eq!(payload.mime, "image/jpeg");
    let pixels = image::load_from_memory(&payload.data).unwrap().to_rgb8();
    assert_eq!(pixels.dimensions(), (742, 583));
}

/// 모서리를 다듬어도 32색에 이르지 않는 그림은 무손실로 남는다.
#[test]
fn docs_546_picture_that_stays_below_32_colours_is_not_a_jpeg() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue5714/1490000-200800034_vietnam_labor_report.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    // 인쇄본 83쪽의 그래프 셋은 484×292 이고 차례로 DCT, Flate, DCT 로 전달됐다. 가운데
    // 그래프는 24색이고 다듬은 뒤에도 26색이다.
    let jpeg: Vec<_> = printed_images(&core, 83)
        .iter()
        .map(|op| matches!(op, PaintOp::Image { resolved: Some(p), .. } if p.mime == "image/jpeg"))
        .collect();
    assert_eq!(jpeg, [true, false, true]);
}

/// 앞 쪽 표가 끝난 자리의 빈 문단은 저장된 줄에서 한 번만 자리를 차지한다.
#[test]
fn docs_546_empty_host_after_a_split_table_is_not_counted_twice() {
    let core = open(231);
    let tree = core.build_page_render_tree(177).expect("178");
    assert_printed_baselines(
        &tree.root,
        &[
            ("10) 오류2 섹션", 416.0),
            ("오류2 섹션은", 442.4),
            ("구성된다.", 548.0),
            ("<표 3-23>", 601.6),
            ("<표 3-24>", 846.9),
        ],
    );
    let (first, second) = (table_box(&tree.root, 1390), table_box(&tree.root, 1391));
    assert!((first.y - 614.2).abs() <= 2.0, "{first:?}");
    assert!((second.y - 859.2).abs() <= 2.0, "{second:?}");
}

/// 새 쪽을 여는 표의 빈 문단은 표 아래에 한 줄을 남기고, 다음 글이 그 줄 뒤를 잇는다.
#[test]
fn docs_546_empty_host_line_follows_the_table_that_opens_the_page() {
    let core = open(231);
    let tree = core.build_page_render_tree(190).expect("191");
    let table = table_box(&tree.root, 1482);
    let next = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextLine(line) if line.para_index == Some(1483) => Some(node.bbox),
        _ => None,
    })[0];
    // 빈 문단의 저장 줄 높이는 1100HU 이고, 그 줄은 보이는 글자가 없어 따로 그려지지 않을 수 있다.
    assert!(
        next.y >= table.y + table.height + 1100.0 / 75.0,
        "{next:?} {table:?}"
    );
    assert_printed_baselines(
        &tree.root,
        &[
            ("<표 4-8>", 145.6),
            ("3. 증거팩", 360.0),
            ("가. 증거파일", 522.4),
            ("[그림 4-2]", 796.6),
            ("조하여 구성한다.", 901.9),
        ],
    );
}

/// 쪽 끝 표의 문단 기준 세로 오프셋은 어울림 표에서도 저장된 만큼 남는다.
#[test]
fn docs_546_square_table_keeps_its_stored_offset() {
    let core = open(231);
    let tree = core.build_page_render_tree(218).expect("219");
    let table = table_box(&tree.root, 2085);
    assert!((table.y - 308.6).abs() <= 2.0, "{table:?}");
    assert_printed_baselines(
        &tree.root,
        &[
            ("다. 증거파일", 148.8),
            ("파일 구조를", 254.4),
            ("<표 4-17>", 295.7),
        ],
    );
}
