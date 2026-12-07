//! 관계형·고정형 — [#9698] 저장 사다리가 증명한 개체 원점: 넘긴 표·그림의 다음 쪽 원점과 표가 민 글줄.
//! 표·그림·글줄의 위아래 관계와 쪽 소속은 관계형, 발췌 표본의 전체 쪽수(6쪽) 검사는 고정형이다.
//! 주석 갱신: 2026-12-03 05:30 KST (새 파일)
//!
//! 입력과 기준(모두 한/글 2020 11.0.0.9172 Hancom PDF Print, MCP `engine 2020`, 한 쪽씩):
//! - `samples/issue9698/moved_table_tail_line.hwp` — 공개 문서 「항공영어구술능력증명시험 5등급이하 채점
//!   기준」 원본(한/글 2020 저장). 기준 `pdf/issue9698/moved_table_tail_line-2020.pdf` 4쪽.
//! - `samples/issue9698/tac_table_after_decoration.hwp` — 공개 문서 「산청군의회 응시원서 서식」 원본
//!   (한/글 2018 저장). 기준 `pdf/issue9698/tac_table_after_decoration-2020.pdf` 4쪽.
//! - 공개 문서 「상가임대차 분쟁 연구용역보고서」(한/글 2018 저장, 206쪽)를 `rhwp extract-pages` 로 발췌한
//!   네 표본: `top_caption_picture_next_page.hwp`(원본 33~36쪽), `page_opening_host_below_table.hwp`
//!   (58~59쪽), `own_table_pushes_line.hwp`(160~161쪽), `paragraph_top_offset_origin.hwp`(65~66쪽).
//!   각 발췌본을 같은 방법으로 인쇄한 `pdf/issue9698/<이름>-2020.pdf`(6·3·3·3쪽)가 기준이다.
//!
//! 측정: 2026-12-03, `scripts/visual_sweep.py --silhouette-only`(색상 경계 보정 전 2px 이웃 raw 실루엣,
//! 96 DPI), Windows 11 설치 글꼴. 쪽수는 모두 기준 PDF 와 같다. 대상 쪽(Native / fresh WASM, 수정 전 Native):
//! - moved_table_tail_line 4쪽: 99.83 / 99.76 (21.60). 전쪽 최저 90.57 / 91.68 — 1쪽 제목은 한/글이 HFT
//!   한양 글꼴로 인쇄해 글자 모양만 다르다(배치 일치).
//! - tac_table_after_decoration 1쪽: 98.42 / 98.36 (83.87). 전쪽 최저 98.42 / 98.36.
//! - top_caption_picture_next_page 3~5쪽: 100.00·99.64·99.89 / 99.93·99.65·99.88 (51.31·24.04·20.76).
//!   전쪽 최저 99.64 / 99.65.
//! - page_opening_host_below_table 3쪽: 99.55 / 99.52 (30.83). 전쪽 최저 97.80 / 97.69 — 2쪽 표 글자의
//!   HFT 「#신명조」 글꼴 차이(배치 일치).
//! - own_table_pushes_line 3쪽: 98.76 / 98.83 (65.50). 전쪽 최저 98.76 / 98.83.
//! - paragraph_top_offset_origin 3쪽: 97.82 / 97.71 (72.37). 전쪽 최저 97.82 / 97.71 — 표 글자의 HFT
//!   「#신명조」 글꼴 차이만 남는다(표·뒤 문단 위치 일치).
//!
//! 증거: `mydocs/pr/assets/issue_9698/fixtures/{native,wasm,base-native}/<이름>_silhouette.tsv`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

fn open(path: &str) -> DocumentCore {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|error| panic!("{path}: {error:?}"))
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(root: &RenderNode) -> Vec<&RenderNode> {
    let mut out = Vec::new();
    walk(root, &mut out);
    out
}

fn body_top(root: &RenderNode) -> f64 {
    nodes(root)
        .into_iter()
        .find_map(|node| match node.node_type {
            RenderNodeType::Body { .. } => Some(node.bbox.y),
            _ => None,
        })
        .expect("본문 영역")
}

fn table_box(root: &RenderNode, para: usize) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::Table(table) if table.para_index == Some(para) => Some(node.bbox),
            _ => None,
        })
        .unwrap_or_else(|| panic!("문단 {para} 의 표"))
}

fn image_box(root: &RenderNode, para: usize) -> Option<BoundingBox> {
    nodes(root)
        .into_iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::Image(image) if image.para_index == Some(para) => Some(node.bbox),
            _ => None,
        })
}

/// 문단의 글줄 상자(위끝 순).
fn text_lines(root: &RenderNode, para: usize) -> Vec<BoundingBox> {
    let mut lines: Vec<BoundingBox> = nodes(root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line) if line.para_index == Some(para) => Some(node.bbox),
            _ => None,
        })
        .collect();
    lines.sort_by(|a, b| a.y.total_cmp(&b.y));
    lines
}

/// 넘긴 표는 다음 쪽에서 세로 오프셋(4210HU = 56px)을 다시 쓰지 않고 본문 위 + 바깥 위 여백에서
/// 열린다. 앞 쪽에 남긴 호스트 줄 뒤의 꼬리 줄은 표 바깥 상자 아래에서 시작한다.
#[test]
fn moved_table_opens_next_page_without_offset_and_tail_line_follows() {
    let core = open("samples/issue9698/moved_table_tail_line.hwp");
    let tree = core.build_page_render_tree(3).expect("4쪽");
    let top = body_top(&tree.root);
    let table = table_box(&tree.root, 10);
    assert!(
        table.y - top < 8.0,
        "표는 본문 위에서 연다(오프셋 56px 를 다시 더하지 않음): 본문 위 {top:.2}, 표 {:.2}",
        table.y
    );
    let tail = text_lines(&tree.root, 10);
    let tail = tail.first().expect("4쪽의 문단 10 꼬리 줄");
    assert!(
        tail.y + 0.5 >= table.y + table.height,
        "꼬리 줄은 표 아래에서 시작한다: 표 아래끝 {:.2}, 줄 {:.2}",
        table.y + table.height,
        tail.y
    );
}

/// 글앞 장식 도형 뒤 TAC 표는 같은 문단의 앞 글줄(「…귀하」)을 이미 그렸으면 그 줄 바로 다음
/// 저장 줄에 놓인다. 앞 줄 높이를 한 번 더 더해 18px 아래로 내려가지 않는다.
#[test]
fn tac_table_after_drawn_line_does_not_repeat_line_advance() {
    let core = open("samples/issue9698/tac_table_after_decoration.hwp");
    let tree = core.build_page_render_tree(0).expect("1쪽");
    let lines = text_lines(&tree.root, 7);
    let host = lines.first().expect("문단 7 의 「…귀하」 줄");
    let table = table_box(&tree.root, 7);
    let gap = table.y - (host.y + host.height);
    assert!(
        (0.0..10.0).contains(&gap),
        "표는 「…귀하」 줄 바로 아래에서 시작한다: 줄 아래끝 {:.2}, 표 {:.2}",
        host.y + host.height,
        table.y
    );
}

/// 표가 다음 저장 줄을 전부 차지하면 앞 글줄의 원문 선두 공백에도 정렬 여분이 배분된다.
#[test]
fn saved_heading_before_inline_table_distributes_prefix_spaces() {
    let core = open("samples/issue9698/tac_table_after_decoration.hwp");
    let tree = core.build_page_render_tree(0).expect("1쪽");
    let (x, run) = nodes(&tree.root)
        .into_iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run.para_index == Some(7)
                    && run.cell_context.is_none()
                    && run.text.starts_with("경상남도 산청군의회") =>
            {
                Some((node.bbox.x, run))
            }
            _ => None,
        })
        .expect("표 위의 응시원서 수신처 제목");
    let second_word_offset = run.layout_positions.as_ref().map_or_else(
        || EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style)[5],
        |positions| positions[5],
    );
    // 한컴 2020 Print에서 읽은 96 DPI의 두 단어 첫 글자 원점이다.
    assert!((x - 315.029).abs() <= 1.0, "첫 단어 원점: {x:.3}px");
    let second_word_x = x + second_word_offset;
    assert!(
        (second_word_x - 406.180).abs() <= 1.0,
        "둘째 단어 원점: {second_word_x:.3}px"
    );
}

/// 앵커 쪽에 들어가지 않는 위 캡션 그림은 다음 쪽 본문 맨 위로 가고, 앵커 뒤 빈 줄은 앞 쪽에 남는다.
#[test]
fn top_caption_picture_moves_to_next_page_top() {
    let core = open("samples/issue9698/top_caption_picture_next_page.hwp");
    assert_eq!(core.page_count(), 6, "한/글 2020 Print 6쪽");
    let previous = core.build_page_render_tree(2).expect("3쪽");
    let next = core.build_page_render_tree(3).expect("4쪽");
    assert!(
        image_box(&previous.root, 16).is_none(),
        "그림은 앵커 쪽에 남지 않는다"
    );
    let picture = image_box(&next.root, 16).expect("다음 쪽의 그림");
    let top = body_top(&next.root);
    assert!(picture.y >= top - 0.5, "그림은 본문 안에서 시작한다");
    assert!(
        picture.y - top < 40.0,
        "그림은 다음 쪽 본문 맨 위(위 캡션 아래)에 놓인다: 본문 위 {top:.2}, 그림 {:.2}",
        picture.y
    );
    for para in 17..=19 {
        assert!(
            !text_lines(&previous.root, para).is_empty(),
            "앵커 뒤 문단 {para} 은 앞 쪽에 남는다"
        );
    }
}

/// 새 쪽을 여는 표 호스트 문단: 표는 오프셋 없이 쪽 위에, 글줄은 표 바깥 상자 아래에 놓인다.
#[test]
fn page_opening_host_line_sits_below_its_table() {
    let core = open("samples/issue9698/page_opening_host_below_table.hwp");
    let tree = core.build_page_render_tree(2).expect("3쪽");
    let top = body_top(&tree.root);
    let table = table_box(&tree.root, 11);
    assert!(table.y - top < 8.0, "표는 본문 위에서 연다");
    let line = text_lines(&tree.root, 11);
    let line = line.first().expect("문단 11 의 글줄");
    assert!(
        line.y + 0.5 >= table.y + table.height,
        "글줄은 표 아래에서 시작한다: 표 아래끝 {:.2}, 줄 {:.2}",
        table.y + table.height,
        line.y
    );
}

/// 자기 표가 민 문단 안 둘째 줄은 표 아래에 놓인다.
#[test]
fn own_table_pushes_following_line_of_same_paragraph() {
    let core = open("samples/issue9698/own_table_pushes_line.hwp");
    let tree = core.build_page_render_tree(2).expect("3쪽");
    let table = table_box(&tree.root, 11);
    let lines = text_lines(&tree.root, 11);
    assert!(lines.len() >= 2, "문단 11 의 두 글줄");
    assert!(
        lines[0].y < table.y,
        "첫 줄은 표 위에 있다: 줄 {:.2}, 표 {:.2}",
        lines[0].y,
        table.y
    );
    assert!(
        lines[1].y + 0.5 >= table.y + table.height,
        "둘째 줄은 표 아래에서 시작한다: 표 아래끝 {:.2}, 줄 {:.2}",
        table.y + table.height,
        lines[1].y
    );
}

/// 저장 사다리가 문단 앞 간격 앞의 문단 위끝을 오프셋 원점으로 증명하면 표와 뒤 문단이 그 원점을
/// 따른다. 앞 간격(16px)만큼 아래로 밀리지 않는다.
#[test]
fn paragraph_top_offset_origin_keeps_successor_on_table_bottom() {
    let core = open("samples/issue9698/paragraph_top_offset_origin.hwp");
    let tree = core.build_page_render_tree(2).expect("3쪽");
    let table = table_box(&tree.root, 23);
    let host = text_lines(&tree.root, 23);
    let host = host.first().expect("문단 23 의 글줄");
    let next = text_lines(&tree.root, 24);
    let next = next.first().expect("문단 24 의 글줄");
    assert!(host.y < table.y, "호스트 글줄은 표 위에 있다");
    // 저장 세로 오프셋 4076HU. 문단 위끝(글줄 위끝 − 앞 간격 1200HU)에서 재면 표 위끝은 글줄
    // 위끝 + 오프셋보다 위다. 글줄 위끝에서 재면 그 아래(+ 바깥 위 여백)로 내려간다.
    let offset = 4076.0 * 96.0 / 7200.0;
    assert!(
        table.y - host.y < offset,
        "표 위끝은 문단 위끝 기준 오프셋 자리다: 글줄 {:.2}, 표 {:.2}, 오프셋 {offset:.2}",
        host.y,
        table.y
    );
    let gap = next.y - (table.y + table.height);
    assert!(
        (0.0..8.0).contains(&gap),
        "뒤 문단은 표 바깥 상자 바로 아래에서 시작한다: 표 아래끝 {:.2}, 줄 {:.2}",
        table.y + table.height,
        next.y
    );
}
