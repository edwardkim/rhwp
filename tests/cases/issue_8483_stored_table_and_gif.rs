//! 관계형·고정형. 표와 주석의 순서, 제목 앞의 저장 빈 줄, 쪽 소속과 인쇄 JPEG의 크기.
//! 주석 갱신 2026-12-31 05:26:17 KST (Asia/Seoul). 직전 수정 f9c2c8fb07 (2026-12-17 18:35:00 KST).
//! 613의 표지 검사는 아래 독립 인쇄본 1쪽의 표 앞줄 전진을 저장 글자 높이와 줄 간격의 합으로 대조한다.
//! 2026-12-17 7a9063c020, 한컴 2024 Print, visual_sweep.py --silhouette-only --compat 2024
//! --dpi 96 --print-bmp-full-color --print-png-full-color, 보정 전 2px 실루엣 Native / fresh WASM.
//! research-536.hwp 173쪽 최저 98.45/98.47%, 3·4쪽 100.00/100.00%, 136쪽 99.97/99.97%.
//! research-613.hwp 69쪽 최저 98.21/98.24%, 1쪽 100.00/100.00%, 31쪽 99.33/99.78%.
//! pdf/issue8483/research-{536,613}-2024.pdf, mydocs/pr/assets/issue_8483/remaining/{536,613}/
//! {native,browser}/silhouette.tsv 및 rhwp_NNN.png. 536/fonts.json은 원본 -윤명조120의 대체 공급.
//! 613의 31쪽 PDF XObject 238은 638×208이다. 원본 GIF는 677×236이다.
//! 2026-12-30~31 코드 792070911e에서 613 을 다시 쟀다(글꼴 설정 mydocs/pr/assets/docs1251/research613-font-environment.json).
//! 1쪽 100.00% / 100.00%, 전체 69쪽 최저 98.21%(55쪽) / 98.24%(55쪽), 53쪽 100.00% / 100.00%.
//! 증거 mydocs/pr/assets/docs1251/{native,wasm}/research-613_*.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile, ResolvedImageKind};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn open(id: usize) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("samples/issue8483/research-{id}.hwp"));
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    core
}

fn collect(node: &RenderNode, owner: usize, boxes: &mut Vec<BoundingBox>) {
    match &node.node_type {
        RenderNodeType::Table(t) if t.para_index == Some(owner) => boxes.push(node.bbox),
        RenderNodeType::TextLine(l) if l.para_index == Some(owner) => boxes.push(node.bbox),
        _ => {}
    }
    for child in &node.children {
        collect(child, owner, boxes);
    }
}

fn bounds(core: &DocumentCore, page: u32, owner: usize) -> Vec<BoundingBox> {
    let mut found = Vec::new();
    let tree = core.build_page_render_tree(page - 1).unwrap();
    collect(&tree.root, owner, &mut found);
    found
}

#[test]
fn tab_before_inline_table_preserves_next_page_blank() {
    let core = open(536);
    let title = bounds(&core, 4, 69);
    assert_eq!(title.len(), 1);
    assert!(bounds(&core, 3, 69).is_empty());
    // 독립 PDF의 본문 시작 132.3px 아래에 1800 + 720 HWPUNIT의 빈 줄이 있다.
    assert!((title[0].y - 165.9).abs() <= 2.0, "{title:?}");
}

#[test]
fn signed_table_margins_keep_annotation_below_rule() {
    let core = open(536);
    let table = bounds(&core, 136, 529);
    let note = bounds(&core, 136, 530);
    assert_eq!(table.len(), 1);
    assert_eq!(note.len(), 1);
    assert!(
        table[0].y + table[0].height < note[0].y,
        "{table:?} {note:?}"
    );
    assert!((note[0].y - 287.4).abs() <= 2.0, "{note:?}");
}

fn gif_windows(node: &LayerNode) -> usize {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => children.iter().map(gif_windows).sum(),
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            gif_windows(child)
        }
        LayerNodeKind::Leaf { ops } => ops
            .iter()
            .filter(|op| {
                let PaintOp::Image {
                    resolved: Some(payload),
                    ..
                } = op
                else {
                    return false;
                };
                payload.kind == ResolvedImageKind::OutputDeviceWindow
                    && payload.mime == "image/jpeg"
                    && image::ImageReader::new(std::io::Cursor::new(&payload.data))
                        .with_guessed_format()
                        .unwrap()
                        .into_dimensions()
                        .unwrap()
                        == (638, 208)
            })
            .count(),
    }
}

#[test]
fn cropped_gif_is_one_print_window() {
    let core = open(613);
    let page = core
        .build_page_layer_tree_with_profile(30, RenderProfile::Print)
        .unwrap();
    assert_eq!(gif_windows(&page.root), 1);
}

#[test]
fn independently_formatted_prefix_advances_the_cover_table_once() {
    let core = open(613);
    assert_eq!(core.page_count(), 69);
    let host = &core.document().sections[0].paragraphs[0];
    let [prefix, object] = host.line_segs.as_slice() else {
        panic!("expected the control line and the inline table");
    };
    assert_eq!(prefix.line_height, object.line_height);
    assert_ne!(prefix.line_spacing, object.line_spacing);
    let advance = prefix.text_height + prefix.line_spacing;
    assert_eq!(object.vertical_pos - prefix.vertical_pos, advance);

    let tree = core.build_page_render_tree(0).unwrap();
    let column = tree
        .root
        .children
        .iter()
        .flat_map(|n| &n.children)
        .find(|n| matches!(n.node_type, RenderNodeType::Column(0)))
        .unwrap();
    let mut covers = column
        .children
        .iter()
        .filter(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.para_index == Some(0)));
    let cover = covers.next().expect("cover table in the first column");
    assert!(covers.next().is_none());
    // 표 높이를 한 번 더 더하거나, 글자 높이와 줄 간격을 함께 회수해선 안 된다.
    let expected = f64::from(advance) * 96.0 / 7200.0;
    let offset = cover.bbox.y - column.bbox.y;
    assert!((offset - expected).abs() <= 0.1, "{offset} vs {expected}");
}

#[test]
fn scaled_box_keeps_rows_stored_at_its_current_width() {
    fn rows(node: &RenderNode, found: &mut Vec<String>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            let mut text = String::new();
            let mut stack = vec![node];
            while let Some(child) = stack.pop() {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    text.push_str(&run.text);
                }
                stack.extend(child.children.iter().rev());
            }
            found.push(text.trim().to_owned());
        }
        for child in &node.children {
            rows(child, found);
        }
    }
    // 묶음 글상자의 저장 줄 폭 12460 HU 는 확대된 틀 12742 HU 에서 좌우 여백 141 HU 씩을 뺀 값이다.
    let tree = open(613).build_page_render_tree(52).unwrap();
    let mut found = Vec::new();
    rows(&tree.root, &mut found);
    let first = found
        .iter()
        .position(|row| row == "• 교육위원회 사무국: PT매니저")
        .unwrap_or_else(|| panic!("{found:?}"));
    assert_eq!(found[first + 1], "고용");
}
