//! 관계형·고정형. 문서 #636: 저장 줄이 없는 보고서의 줄 나눔(오른쪽 맞춤 탭, 줄 끝 공백 뒤 줄 바꿈, 긴 낱말, 각주 번호), 글머리표를 단 표, 표의 각주 이월, 안쪽 그림자를 검사한다. 줄·문단·각주의 소속과 포함은 관계형, 전체 쪽수는 고정형이다.
//! 주석 갱신 2027-01-02 06:28 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! datacenter-training-report.hwp: 전체 233쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 5쪽 100.00% / 100.00%, 6쪽 100.00% / 100.00%, 26쪽 100.00% / 100.00%, 72쪽 100.00% / 100.00%, 73쪽 100.00% / 100.00%, 74쪽 100.00% / 100.00%, 132쪽 99.73% / 99.72%, 150쪽 100.00% / 100.00%, 187쪽 100.00% / 100.00%
//!   전쪽 최저: Native 98.56% (131쪽) / fresh WASM 98.56% (131쪽)
//! 증거: mydocs/pr/assets/issue_765_636_page_opening_and_unlined_body/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerBuilder, LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs636/datacenter-training-report.hwp";
/// 한글 2020 인쇄본의 쪽수.
const PRINTED_PAGES: u32 = 233;

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), PRINTED_PAGES, "{SAMPLE}");
    core
}

/// 1부터 세는 쪽 번호의 렌더 트리.
fn page(core: &DocumentCore, number: u32) -> PageRenderTree {
    core.build_page_render_tree(number - 1).expect("page")
}

fn collect<'a>(node: &'a RenderNode, pick: &dyn Fn(&RenderNode) -> bool) -> Vec<&'a RenderNode> {
    let mut stack = vec![node];
    let mut found = Vec::new();
    while let Some(node) = stack.pop() {
        if pick(node) {
            found.push(node);
        }
        stack.extend(node.children.iter().rev());
    }
    found
}

fn text(line: &RenderNode) -> String {
    collect(line, &|n| matches!(n.node_type, RenderNodeType::TextRun(_)))
        .iter()
        .filter_map(|n| match &n.node_type {
            RenderNodeType::TextRun(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect()
}

/// 본문 문단 `para` 의 줄들. 표 안은 들어가지 않는다.
fn body_lines(tree: &PageRenderTree, para: usize) -> Vec<&RenderNode> {
    fn walk<'a>(node: &'a RenderNode, para: usize, out: &mut Vec<&'a RenderNode>) {
        match &node.node_type {
            RenderNodeType::Table(_) | RenderNodeType::FootnoteArea => {}
            RenderNodeType::TextLine(line) if line.para_index == Some(para) => out.push(node),
            _ => node.children.iter().for_each(|c| walk(c, para, out)),
        }
    }
    let mut out = Vec::new();
    walk(&tree.root, para, &mut out);
    out
}

fn lines_in(node: &RenderNode) -> Vec<String> {
    collect(node, &|n| {
        matches!(n.node_type, RenderNodeType::TextLine(_))
    })
    .into_iter()
    .map(text)
    .collect()
}

fn notes(tree: &PageRenderTree) -> Vec<String> {
    collect(&tree.root, &|n| {
        matches!(n.node_type, RenderNodeType::FootnoteArea)
    })
    .into_iter()
    .flat_map(lines_in)
    .collect()
}

fn table(tree: &PageRenderTree, para: usize) -> &RenderNode {
    collect(
        &tree.root,
        &|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.para_index == Some(para)),
    )
    .first()
    .copied()
    .unwrap_or_else(|| panic!("표 {para}"))
}

/// 오른쪽 맞춤 탭 뒤의 쪽 번호는 정지에서 끝나므로 긴 제목과 한 줄에 놓인다.
#[test]
fn docs_636_right_tab_keeps_the_page_number_on_the_title_line() {
    let core = open();
    let contents = page(&core, 5);
    let title = body_lines(&contents, 91);
    assert_eq!(title.len(), 1);
    assert!(text(title[0]).ends_with("\t119"), "{:?}", text(title[0]));
    // 차례의 마지막 줄까지 이 쪽에 들고 본문은 다음 쪽에서 시작한다.
    assert_eq!(body_lines(&contents, 103).len(), 1);
    assert_eq!(body_lines(&page(&core, 6), 104).len(), 1);
}

/// 줄 끝에 건 공백 바로 뒤의 강제 줄 바꿈은 글자 없는 줄을 더 만들지 않는다.
#[test]
fn docs_636_a_line_break_after_hanging_spaces_closes_the_same_line() {
    let core = open();
    let tree = page(&core, 26);
    let lines = body_lines(&tree, 492);
    assert_eq!(lines.len(), 3);
    assert!(lines.iter().all(|line| !text(line).trim().is_empty()));
}

/// 각주 첫 줄은 번호 자리의 공백이 아니라 그려지는 번호의 폭만큼 좁다.
#[test]
fn docs_636_note_lines_make_room_for_the_printed_number() {
    let core = open();
    for (number, second_line) in [(17, "다. 과거에"), (51, "에 대한 성과지표")] {
        let lines = notes(&page(&core, number));
        assert!(
            lines.iter().any(|line| line.starts_with(second_line)),
            "{number}쪽: {lines:?}"
        );
    }
}

/// 좁은 칸에서 낱말 안을 끊을 때 줄 끝 글자의 뒤 자간은 세지 않는다.
#[test]
fn docs_636_a_long_word_fills_the_cell_up_to_its_last_glyph() {
    let core = open();
    let tree = page(&core, 187);
    let lines = lines_in(&tree.root);
    assert!(
        lines
            .windows(2)
            .any(|pair| pair[0] == "분석모" && pair[1] == "델 검증"),
        "{lines:?}"
    );
}

/// 줄을 나눈 높이가 행 높이와 꼭 같은 칸은 넘치지 않으므로 안 여백을 깎지 않는다.
#[test]
fn docs_636_a_cell_wrapped_to_its_exact_row_height_keeps_its_padding() {
    let core = open();
    let tree = page(&core, 72);
    let lines = lines_in(&tree.root);
    assert!(
        lines
            .windows(2)
            .any(|pair| pair[0] == "보안위협 관리통" && pair[1] == "제"),
        "{lines:?}"
    );
}

/// 표를 거의 채운 쪽의 각주는 표를 덮지 않고 다음 쪽으로 넘어간다.
#[test]
fn docs_636_the_note_of_a_page_filling_table_moves_to_the_next_page() {
    let core = open();
    let owner = page(&core, 72);
    let body = collect(&owner.root, &|n| {
        matches!(n.node_type, RenderNodeType::Body { .. })
    })[0];
    let host = table(&owner, 1042);
    assert!(host.bbox.y + host.bbox.height <= body.bbox.y + body.bbox.height);
    assert!(notes(&owner).is_empty());
    let next = page(&core, 73);
    let moved = notes(&next);
    assert!(
        moved.len() == 1 && moved[0].contains("훈련이수체계"),
        "{moved:?}"
    );
    table(&next, 1044);
    // 다음 표의 빈 호스트 앞줄까지 그 다음 쪽에 놓인다.
    assert_eq!(body_lines(&page(&core, 74), 1045).len(), 1);
}

/// 글 뒤에 표가 놓이는 목록 문단도 글머리표를 그리고 표를 그 칸만큼 들인다.
#[test]
fn docs_636_a_list_paragraph_with_an_inline_table_keeps_its_marker() {
    let core = open();
    let tree = page(&core, 150);
    let lines = body_lines(&tree, 1717);
    let marker = collect(
        lines[0],
        &|n| matches!(&n.node_type, RenderNodeType::TextRun(run) if !run.text.contains("빅데이터")),
    );
    let words = collect(
        lines[0],
        &|n| matches!(&n.node_type, RenderNodeType::TextRun(run) if run.text.contains("빅데이터")),
    );
    assert_eq!((marker.len(), words.len()), (1, 1), "{:?}", text(lines[0]));
    assert!(marker[0].bbox.x + marker[0].bbox.width <= words[0].bbox.x + 0.5);
    assert!(table(&tree, 1717).bbox.x >= words[0].bbox.x);
}

/// 안쪽 그림자는 그림보다 나중에, 그림 틀 안에만 그린다.
#[test]
fn docs_636_an_inner_picture_shadow_is_painted_over_its_own_frame() {
    fn pairs(node: &LayerNode, out: &mut Vec<[BoundingBox; 2]>) {
        let image = |node: &LayerNode| match &node.kind {
            LayerNodeKind::Leaf { ops } => match ops.as_slice() {
                [PaintOp::Image { bbox, .. }] => Some(*bbox),
                _ => None,
            },
            _ => None,
        };
        match &node.kind {
            LayerNodeKind::Group { children, .. } => {
                if let [first, second] = children.as_slice() {
                    out.extend(image(first).zip(image(second)).map(|(a, b)| [a, b]));
                }
                children.iter().for_each(|c| pairs(c, out));
            }
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                pairs(child, out)
            }
            LayerNodeKind::Leaf { .. } => {}
        }
    }
    let core = open();
    let layers = LayerBuilder::new(RenderProfile::Print).build(&page(&core, 132));
    let mut found = Vec::new();
    pairs(&layers.root, &mut found);
    assert!(!found.is_empty());
    for [picture, shadow] in found {
        assert!(
            shadow.x >= picture.x - 0.5
                && shadow.y >= picture.y - 0.5
                && shadow.x + shadow.width <= picture.x + picture.width + 0.5
                && shadow.y + shadow.height <= picture.y + picture.height + 0.5,
            "{picture:?} {shadow:?}"
        );
    }
}
