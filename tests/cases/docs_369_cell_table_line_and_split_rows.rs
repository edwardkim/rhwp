//! 관계형. 문서 #369의 칸 안 표 줄, 나뉜 한 칸 표, 병합 칸 조각의 닫힘, 줄어든 표 줄 뒤의 쪽 소속을 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T04:20:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #369 cosmetics-safety-regulation-impact.hwpx: 전체 32쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 3쪽 100.00 / 99.99, 11쪽 100.00 / 100.00, 16쪽 100.00 / 100.00, 19쪽 100.00 / 100.00, 32쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.95(13쪽), fresh WASM 99.95(13쪽).
//! 증거: mydocs/pr/assets/issue_727_page_number/cosmetics/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const COSMETICS: &str = "samples/docs369/cosmetics-safety-regulation-impact.hwpx";
const PRINT_FONTS: &str = "pdf/docs369/cosmetics-safety-print-fonts.json";

fn read(path: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn open() -> DocumentCore {
    let core = DocumentCore::from_bytes(&read(COSMETICS)).expect("open");
    assert_eq!(core.page_count(), 32);
    core
}

struct Slot {
    row: u16,
    col: u16,
    depth: usize,
    bbox: BoundingBox,
    lines: Vec<(f64, String)>,
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn text_of(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(run.display_text.as_deref().unwrap_or(run.text.as_str()));
    }
    for child in &node.children {
        text_of(child, out);
    }
}

fn lines_of(node: &RenderNode, out: &mut Vec<(f64, String)>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let mut text = String::new();
        text_of(node, &mut text);
        out.push((bottom(&node.bbox), text));
    }
    for child in &node.children {
        lines_of(child, out);
    }
}

/// 그 쪽의 칸을 그리는 순서로 모은다. `depth` 는 칸을 둘러싼 표의 수다.
fn slots(core: &DocumentCore, number: u32) -> Vec<Slot> {
    fn walk(node: &RenderNode, depth: usize, out: &mut Vec<Slot>) {
        if let RenderNodeType::TableCell(cell) = &node.node_type {
            let mut lines = Vec::new();
            lines_of(node, &mut lines);
            out.push(Slot {
                row: cell.row,
                col: cell.col,
                depth,
                bbox: node.bbox,
                lines,
            });
        }
        let depth = depth + usize::from(matches!(node.node_type, RenderNodeType::Table(_)));
        for child in &node.children {
            walk(child, depth, out);
        }
    }
    let tree = core
        .build_page_render_tree(number - 1)
        .expect("render tree");
    let mut found = Vec::new();
    walk(&tree.root, 0, &mut found);
    found
}

fn page_text(core: &DocumentCore, number: u32) -> String {
    let tree = core
        .build_page_render_tree(number - 1)
        .expect("render tree");
    let mut text = String::new();
    text_of(&tree.root, &mut text);
    text
}

/// 저장 줄이 글자처럼 취급한 표를 담으면 그 줄이 곧 표의 자리다. 표 높이를 줄 뒤에 한 번 더 세지 않는다.
#[test]
fn docs_369_a_cell_line_that_holds_a_table_is_counted_once() {
    let page = slots(&open(), 3);
    let host = page
        .iter()
        .find(|slot| (slot.depth, slot.row, slot.col) == (1, 6, 2))
        .expect("8. 피규제집단 칸");
    let inner: Vec<_> = page.iter().filter(|slot| slot.depth == 2).collect();
    assert_eq!(inner.len(), 8);
    let table_top = inner
        .iter()
        .map(|slot| slot.bbox.y)
        .fold(f64::MAX, f64::min);
    let table_height = inner.iter().map(|s| bottom(&s.bbox)).fold(0.0, f64::max) - table_top;
    let above = host
        .lines
        .iter()
        .filter(|(end, text)| *end <= table_top + 1.0 && !text.trim().is_empty())
        .map(|(end, _)| *end)
        .fold(host.bbox.y, f64::max);
    assert!(
        table_top - above < table_height * 0.5,
        "표 위에 표 높이만큼의 빈 띠가 없다: {above} {table_top} {table_height}"
    );
    let last = page.iter().map(|s| bottom(&s.bbox)).fold(0.0, f64::max);
    assert!(last < 1047.0 + 1.0, "표가 본문 안에서 끝난다: {last}");
}

/// 저장 줄이 없는 한 칸 표도 줄 경계에서 나뉘고, 넘어간 줄은 다음 쪽에 한 번만 나온다.
#[test]
fn docs_369_an_unstored_box_splits_between_its_lines() {
    let core = open();
    let (before, after) = (slots(&core, 15), slots(&core, 16));
    let first = before
        .iter()
        .rev()
        .find(|slot| slot.depth == 2)
        .expect("앞 조각");
    let rest = after.iter().find(|slot| slot.depth == 2).expect("뒤 조각");
    assert!(first.lines[0].1.starts_with("화장품의 안전을 확보하고"));
    assert!(first.lines.len() > 3 && !rest.lines.is_empty());
    for (_, text) in &rest.lines {
        assert!(first.lines.iter().all(|(_, earlier)| earlier != text));
    }
    assert!(bottom(&first.bbox) <= 1048.0, "{:?}", first.bbox);
    assert!(rest.bbox.height < first.bbox.height);
}

/// 이 조각의 글이 병합 칸의 선언 높이를 이미 넘으면 조각은 마지막 글줄과 안 여백에서 닫힌다.
#[test]
fn docs_369_a_split_row_closes_at_its_last_line() {
    let page = slots(&open(), 17);
    let body = page
        .iter()
        .find(|slot| (slot.row, slot.col) == (4, 2))
        .expect("추진 배경 칸");
    let last = body.lines.last().expect("글줄").0;
    let gap = bottom(&body.bbox) - last;
    // 표의 아래 안 여백 141HU 와 표 테두리·반올림 몫.
    assert!((0.0..=141.0 / 75.0 + 1.5).contains(&gap), "{gap}");
    for slot in page.iter().filter(|slot| slot.row == 4) {
        assert!((bottom(&slot.bbox) - bottom(&body.bbox)).abs() < 0.1);
    }
}

/// 지정한 글꼴에서 칸 글이 한 줄 줄면 표 줄도 함께 줄어, 표 뒤 빈 문단이 새 쪽을 만들지 않는다.
#[test]
fn docs_369_a_shrunken_table_line_keeps_the_next_blank_on_its_page() {
    let mut core = open();
    let wide = slots(&core, 11);
    let fonts: FontEnvironment =
        FontEnvironment::from_json(&String::from_utf8(read(PRINT_FONTS)).expect("utf-8"))
            .expect("fonts");
    core.set_font_environment(Some(fonts)).expect("environment");
    assert_eq!(core.page_count(), 32);
    let narrow = slots(&core, 11);
    let cell = |page: &[Slot]| {
        let found = page
            .iter()
            .filter(|slot| slot.depth == 2 && slot.col == 5)
            .map(|slot| (slot.bbox.height, slot.lines.len()))
            .collect::<Vec<_>>();
        assert_eq!(found.len(), 1);
        found[0]
    };
    let (wide, narrow) = (cell(&wide), cell(&narrow));
    assert!(
        narrow.1 < wide.1 && narrow.0 < wide.0,
        "{wide:?} {narrow:?}"
    );
    assert!(page_text(&core, 12).starts_with("Ⅲ. 규제의 실효성"));
}
