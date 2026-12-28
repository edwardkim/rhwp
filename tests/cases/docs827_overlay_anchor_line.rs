//! 관계형·고정형 렌더링 회귀. 문단 기준 글 앞·뒤 개체의 세로 오프셋을 개체가 달린 줄에서 재는지 검사한다.
//! 주석 갱신 2026-12-28 10:47 KST. 그림 위끝은 한글 2020 인쇄본에서 읽었고, 나머지는 원본 저장 줄과의 관계다.
//! 측정 2026-12-28, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020 Print PDF와
//! 전쪽 대조(Native / fresh WASM):
//! - `pdf/docs827/offshore_service_plan-2020.pdf`: 7쪽 100.00% / 100.00%, 전체 32쪽(PDF 32쪽), 전쪽 최저 99.86% / 99.88%
//! - `pdf/docs827/customs_press_note-2020.pdf`: 1쪽 100.00% / 99.99%, 전체 1쪽(PDF 1쪽)
//! - `pdf/docs827/split_paragraph_picture-2020.pdf`: 2쪽 100.00% / 100.00%, 전체 2쪽(PDF 2쪽), 전쪽 최저 100.00% / 100.00%
//!
//! 마지막 입력은 한글 2020에서 새로 만들어 저장한 문서다.
//! 증거는 `mydocs/pr/assets/docs827/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const PLAN: &str = "samples/docs827/offshore_service_plan.hwp";
const NOTE: &str = "samples/docs827/customs_press_note.hwpx";
const SPLIT: &str = "samples/docs827/split_paragraph_picture.hwp";

fn open(path: &str) -> DocumentCore {
    DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 쪽의 노드 가운데 `pick`이 고른 상자.
fn boxes(
    core: &DocumentCore,
    page: u32,
    pick: impl Fn(&RenderNodeType) -> bool,
) -> Vec<BoundingBox> {
    fn walk(node: &RenderNode, pick: &dyn Fn(&RenderNodeType) -> bool, out: &mut Vec<BoundingBox>) {
        if pick(&node.node_type) {
            out.push(node.bbox.clone());
        }
        node.children
            .iter()
            .for_each(|child| walk(child, pick, out));
    }
    let mut out = Vec::new();
    walk(
        &core.build_page_render_tree(page).unwrap().root,
        &pick,
        &mut out,
    );
    out
}

/// 본문 문단의 글줄 상자(위에서 아래로).
fn lines(core: &DocumentCore, page: u32, para: usize) -> Vec<BoundingBox> {
    boxes(
        core,
        page,
        |node| matches!(node, RenderNodeType::TextLine(line) if line.para_index == Some(para)),
    )
}

fn picture(core: &DocumentCore, page: u32, para: usize) -> Vec<BoundingBox> {
    boxes(
        core,
        page,
        |node| matches!(node, RenderNodeType::Image(image) if image.para_index == Some(para)),
    )
}

const HU: f64 = 75.0;

/// 글 앞 그림이 두 줄 문단의 끝에 달렸다. 오프셋 1784는 둘째 줄에서 잰다.
#[test]
fn docs827_front_picture_starts_from_the_line_that_holds_it() {
    let core = open(PLAN);
    assert_eq!(core.page_count(), 32);
    let rows = lines(&core, 6, 97);
    assert_eq!(rows.len(), 2);
    let found = picture(&core, 6, 97);
    assert_eq!(found.len(), 1, "해체 단계 그림은 한 번 그린다");
    let top = found[0].y;
    assert!(
        (top - rows[1].y - 1784.0 / HU).abs() < 0.1,
        "{top} {rows:?}"
    );
    assert!(
        rows[1].y + rows[1].height <= top,
        "그림이 둘째 줄을 가리지 않는다"
    );
    // 한글 2020 인쇄본 7쪽에서 그림 위끝(96 DPI px).
    assert!((top - 288.0).abs() <= 2.0, "{top}");
}

/// 쪽을 넘은 문단의 뒤 조각에 달린 그림은 그 조각의 첫 줄이 아니라 달린 줄에서 잰다.
#[test]
fn docs827_picture_on_a_continued_fragment_starts_from_its_own_line() {
    let core = open(SPLIT);
    assert_eq!(core.page_count(), 2);
    assert!(picture(&core, 0, 38).is_empty(), "앞 쪽에는 그림이 없다");
    let rows = lines(&core, 1, 38);
    assert_eq!(rows.len(), 8, "문단의 뒤 여덟 줄이 2쪽에 있다");
    let found = picture(&core, 1, 38);
    assert_eq!(found.len(), 1);
    let top = found[0].y;
    // 그림은 이 조각의 일곱째 줄에 달렸다.
    assert!(
        (top - rows[6].y - 1500.0 / HU).abs() < 0.1,
        "{top} {rows:?}"
    );
    // 한글 2020 인쇄본 2쪽에서 그림 위끝(96 DPI px).
    assert!((top - 280.0).abs() <= 2.0, "{top}");
}

/// 글자처럼 취급한 담당자 표 다음 줄에 달린 글 앞 글상자는 표를 덮지 않고 그 아래에서 시작한다.
#[test]
fn docs827_front_text_box_starts_below_the_inline_table() {
    let core = open(NOTE);
    assert_eq!(core.page_count(), 1);
    let logo = note_box(&core);
    let table = boxes(
        &core,
        0,
        |node| matches!(node, RenderNodeType::Table(table) if table.para_index == Some(17)),
    );
    assert_eq!(table.len(), 1);
    assert!(table[0].y + table[0].height <= logo.y, "{table:?} {logo:?}");
}

/// 담당자 표 문단에 두 번째로 달린 글 앞 글상자.
fn note_box(core: &DocumentCore) -> BoundingBox {
    let found = boxes(core, 0, |node| {
        matches!(node, RenderNodeType::Rectangle(shape)
            if shape.para_index == Some(17) && shape.control_index == Some(1))
    });
    assert_eq!(found.len(), 1);
    found[0].clone()
}

/// 반례: 같은 글상자가 첫 줄에 달리면 첫 줄에서 잰다.
#[test]
fn docs827_object_on_the_first_line_keeps_the_paragraph_origin() {
    let second = note_box(&open(NOTE)).y;
    let mut core = open(NOTE);
    let mut document = core.document().clone();
    let rows = &mut document.sections[0].paragraphs[17].line_segs;
    let step = f64::from(rows[1].vertical_pos - rows[0].vertical_pos) / HU;
    rows[1].text_start = 16;
    core.set_document(document);
    let first = note_box(&core).y;
    assert!(
        (second - first - step).abs() < 0.1,
        "{first} {second} {step}"
    );
}
