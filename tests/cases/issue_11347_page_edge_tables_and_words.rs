//! 관계형(저장 줄·선언 크기와 표·그림·글자의 자리, 글자 폭의 비율)과
//! 고정형(전체 쪽수, 98% 이상인 쪽의 인쇄본 좌표 ±2px).
//! 주석 갱신: 2027-01-02 17:50 KST
//!
//! 측정일 2027-01-02, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 Print 다.
//! 수정 전은 49c9c5a5f3 Native 다. 값은 수정 전 / Native / fresh WASM.
//! 수정 전 출력은 241쪽이라 앞 240쪽을 인쇄본의 같은 번호 쪽과 쟀다.
//!
//! - `samples/issue11347/mena_economic_cooperation.hwp`
//!   ↔ `pdf/issue11347/mena_economic_cooperation-2020.pdf`(240쪽):
//!   23쪽 29.32/100.00/100.00, 26쪽 31.41/99.99/99.99, 32쪽 17.43/99.97/99.97, 40쪽 32.00/99.37/99.37,
//!   53쪽 23.81/98.07/98.06, 56쪽 24.29/100.00/100.00, 154쪽 41.99/100.00/100.00, 181쪽 42.15/100.00/99.93,
//!   183쪽 30.77/100.00/100.00, 218쪽 38.78/100.00/100.00, 219쪽 35.85/100.00/100.00.
//!   전쪽 최저 7.24/98.07/98.06.
//!
//! 증거: `mydocs/pr/assets/issue_11347/{base,native,wasm}/mena_economic_cooperation_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::paint::RenderProfile;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use serde_json::Value;

const REPORT: &str = "samples/issue11347/mena_economic_cooperation.hwp";
const NOTICE: &str = "samples/hwpx_sample2.hwpx";
/// 완료한 쪽의 독립 좌표 허용 오차(px, 96 DPI).
const TOLERANCE: f64 = 2.0;

fn read(sample: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn open() -> DocumentCore {
    let core = read(REPORT);
    assert_eq!(core.page_count(), 240, "한컴 2020 Print 240쪽");
    core
}

fn page(core: &DocumentCore, number: u32) -> RenderNode {
    core.build_page_render_tree(number - 1)
        .unwrap_or_else(|e| panic!("{number}쪽: {e}"))
        .root
}

fn collect<'a>(
    node: &'a RenderNode,
    matches: &dyn Fn(&RenderNode) -> bool,
    found: &mut Vec<&'a RenderNode>,
) {
    if matches(node) {
        found.push(node);
    }
    for child in &node.children {
        collect(child, matches, found);
    }
}

fn boxes(root: &RenderNode, matches: &dyn Fn(&RenderNode) -> bool) -> Vec<BoundingBox> {
    let mut found = Vec::new();
    collect(root, matches, &mut found);
    found.iter().map(|node| node.bbox).collect()
}

/// 한컴 2020 Print에 그려진 표 가로선마다 rhwp의 칸 경계가 같은 높이에 있는지 본다.
fn assert_table_lines(core: &DocumentCore, number: u32, printed: &[f64]) {
    let root = page(core, number);
    let cells = boxes(&root, &|node| {
        matches!(node.node_type, RenderNodeType::TableCell(_))
    });
    for &line in printed {
        let nearest = cells
            .iter()
            .flat_map(|cell| [cell.y, cell.y + cell.height])
            .min_by(|a, b| (a - line).abs().total_cmp(&(b - line).abs()))
            .unwrap_or_else(|| panic!("{number}쪽에 표가 없다"));
        assert!(
            (nearest - line).abs() <= TOLERANCE,
            "{number}쪽: 인쇄본 괘선 {line}, 가장 가까운 칸 경계 {nearest}"
        );
    }
}

fn assert_image_tops(core: &DocumentCore, number: u32, printed: &[f64]) {
    let images = boxes(&page(core, number), &|node| {
        matches!(node.node_type, RenderNodeType::Image(_))
    });
    for &top in printed {
        assert!(
            images
                .iter()
                .any(|image| (image.y - top).abs() <= TOLERANCE),
            "{number}쪽: 인쇄본 그림 위끝 {top}, 그린 그림 {images:?}"
        );
    }
}

/// 마지막 행이 그림뿐인 표가 쪽에서 나뉘면, 앵커 줄 상자가 다음 쪽에 이어진다.
#[test]
fn picture_row_leaves_its_anchor_line_on_the_next_page() {
    let core = open();
    assert_table_lines(&core, 23, &[136.0, 154.4, 381.2, 604.5, 888.8, 907.3]);
}

/// 그림 칸의 저장 모양은 같아도 다음 문단이 새 쪽 위끝에서 시작하면 표는 나뉘지 않은 것이다.
/// 밀린 줄 아래에서 시작하는 저장본만 두 쪽에 놓인다.
#[test]
fn picture_row_splits_only_when_the_next_paragraph_says_so() {
    let source = open().document().clone();
    for (next_start, pages) in [(1948, 2), (0, 1)] {
        let mut document = source.clone();
        let next = &mut document.sections[3].paragraphs[103];
        assert_eq!(next.line_segs[0].vertical_pos, 1948);
        next.line_segs[0].vertical_pos = next_start;
        let mut core = read(REPORT);
        core.set_document(document);
        let holding = (22..=23)
            .filter(|&number| {
                !boxes(&page(&core, number), &|node| {
                    matches!(&node.node_type, RenderNodeType::Table(table)
                        if table.section_index == Some(3) && table.para_index == Some(102))
                })
                .is_empty()
            })
            .count();
        assert_eq!(holding, pages, "다음 문단의 저장 위치 {next_start}");
    }
}

/// 쪽 첫머리 표 아래의 문단과 표는 캡션을 포함한 표 상자 아래에서 이어진다.
#[test]
fn captioned_objects_open_the_page_with_their_whole_box() {
    let core = open();
    assert_table_lines(&core, 26, &[276.2, 497.7, 723.0, 945.5]);
    assert_table_lines(&core, 29, &[161.9, 383.4, 704.7, 927.1]);
    assert_table_lines(&core, 30, &[273.8, 496.3, 725.6, 947.1]);
    assert_table_lines(&core, 31, &[326.5, 548.0, 639.1, 860.5]);
    assert_table_lines(&core, 32, &[567.2, 624.9]);
    assert_table_lines(&core, 33, &[326.5, 399.9, 663.0]);
    assert_image_tops(&core, 183, &[489.2]);
}

/// 앞 쪽에서 끝난 기준 줄의 문단 뒤 간격은 다음 쪽으로 옮긴 표 아래에 다시 더하지 않는다.
#[test]
fn moved_table_does_not_repeat_its_host_spacing() {
    let core = open();
    assert_image_tops(&core, 53, &[160.0, 659.4]);
}

/// 나뉜 행의 상자를 줄 간격만큼 접으면 가운데 정렬한 글도 접은 상자의 가운데에 놓인다.
#[test]
fn centered_text_follows_the_folded_row_box() {
    let core = open();
    let root = page(&core, 56);
    // 인쇄본 글자 기준선에서 잰 첫 줄과 마지막 줄의 위끝.
    for (word, printed) in [("교육과", 587.2), ("중점", 640.0)] {
        let tops: Vec<f64> = boxes(&root, &|node| {
            matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(word))
        })
        .iter()
        .map(|text| text.y)
        .collect();
        assert!(
            matches!(tops[..], [top] if (top - printed).abs() <= TOLERANCE),
            "56쪽 {word}: 인쇄본 {printed}, 그린 글 {tops:?}"
        );
    }
}

/// 첫 조각의 내용 상자가 저장 개체 높이와 같으면 끝 줄간격만큼 다시 접지 않는다.
#[test]
fn first_fragment_closes_at_its_declared_box() {
    assert_table_lines(&read(NOTICE), 3, &[789.9, 879.8, 1080.3]);
}

/// 쪽 끝에서 나뉜 행의 첫 조각은 선언 높이의 남은 몫을 차지하고, 나머지만 다음 쪽에 남는다.
#[test]
fn split_row_keeps_its_declared_height_across_pages() {
    let core = open();
    assert_table_lines(
        &core,
        218,
        &[134.1, 156.1, 197.9, 418.7, 520.9, 911.5, 1004.8],
    );
    assert_table_lines(&core, 219, &[134.1, 153.0, 218.2, 316.1]);
}

fn line_texts(root: &RenderNode, para: usize) -> Vec<String> {
    let mut lines = Vec::new();
    collect(
        root,
        &|node| matches!(&node.node_type, RenderNodeType::TextLine(line) if line.para_index == Some(para)),
        &mut lines,
    );
    lines
        .iter()
        .map(|line| {
            let mut runs = Vec::new();
            collect(
                line,
                &|node| matches!(node.node_type, RenderNodeType::TextRun(_)),
                &mut runs,
            );
            runs.iter()
                .filter_map(|run| match &run.node_type {
                    RenderNodeType::TextRun(run) => Some(run.text.as_str()),
                    _ => None,
                })
                .collect::<String>()
                .trim()
                .to_string()
        })
        .collect()
}

/// 어절 단위 문단은 `㎞` 뒤에서 줄을 나누지 않는다.
#[test]
fn unit_sign_stays_in_its_word() {
    let core = open();
    let lines = line_texts(&page(&core, 154), 1031);
    assert_eq!(lines.len(), 7, "{lines:?}");
    assert!(lines[2].ends_with("거리는 1만"), "{lines:?}");
    assert!(lines[3].starts_with("1,600㎞이지만"), "{lines:?}");
    assert!(lines[4].ends_with("중 일부"), "{lines:?}");
    assert!(lines[5].starts_with("구간(72㎞)을"), "{lines:?}");
}

/// 함초롬바탕에 없는 글머리 기호 `𝍲`는 1em 나아간다.
#[test]
fn counting_rod_bullet_advances_one_em_in_hcr_batang() {
    let core = open();
    let layout: Value =
        serde_json::from_str(&core.get_page_text_layout_native(180).expect("글자 배치"))
            .expect("json");
    let mut checked = 0;
    for run in layout["runs"].as_array().expect("runs") {
        if !run["text"].as_str().expect("text").starts_with('𝍲') {
            continue;
        }
        let advance = run["charX"][1].as_f64().expect("charX");
        let size = run["fontSize"].as_f64().expect("fontSize");
        assert!(
            (advance - size).abs() <= 0.2,
            "{size}px `𝍲`의 전진폭 {advance}"
        );
        checked += 1;
    }
    assert_eq!(checked, 5, "181쪽의 𝍲");
}

/// 지금의 기본 차트 테마와 색이 다른 저장 비트맵은 인쇄에 쓰지 않고, 값축은 자기 글자 크기로 나눈다.
#[test]
fn chart_is_drawn_again_when_its_saved_bitmap_uses_an_old_theme() {
    let core = open();
    let print = core
        .render_page_svg_layer_with_profile_native(39, RenderProfile::Print)
        .expect("40쪽");
    let start = print
        .find("class=\"hwp-ooxml-chart\"")
        .expect("40쪽 차트를 원본 자료로 그린다");
    let chart = &print[start..];
    for label in [">140<", ">160<"] {
        assert!(chart.contains(label), "값축 눈금 {label}");
    }
    assert!(!chart.contains(">200<"), "값축은 160에서 끝난다");
}
