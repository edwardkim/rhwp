//! 관계형. 문서 #360·#346·#279의 두 칸이 함께 되감긴 행, 표 뒤 빈 문단, 넘치는 오른쪽 탭, 그림만 있는 칸의 높이와 그림 캡션, 머리 도형이 있는 문단의 줄 경계를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T15:09:21+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #360 health-insurance-decree-briefing.hwp: 전체 25쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 9쪽 99.89 / 99.88, 10쪽 99.83 / 99.83.
//!   전쪽 최저: Native 99.63(5쪽), fresh WASM 99.64(5쪽).
//! #346 weather-act-amendment-briefing.hwp: 전체 43쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 4쪽 99.90 / 99.90, 5쪽 99.74 / 99.74, 8쪽 99.82 / 99.82, 24쪽 99.64 / 99.64.
//!   전쪽 최저: Native 98.66(11쪽), fresh WASM 98.66(11쪽).
//! #279 dietary-education-basic-plan.hwp: 전체 26쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 7쪽 99.79 / 99.77, 9쪽 99.90 / 99.90, 16쪽 99.89 / 99.90, 17쪽 99.89 / 99.88, 23쪽 100.00 / 100.00, 25쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.27(1쪽), fresh WASM 99.26(1쪽).
//! 증거: mydocs/pr/assets/issue_360_paired_rewind/{insurance,weather,dietary}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const INSURANCE: &str = "samples/docs360/health-insurance-decree-briefing.hwp";
const WEATHER: &str = "samples/docs360/weather-act-amendment-briefing.hwp";

const DIETARY: &str = "samples/docs360/dietary-education-basic-plan.hwp";

/// 96 DPI 에서 HWPUNIT 을 px 로 바꾼다.
fn px(hu: i32) -> f64 {
    f64::from(hu) / 75.0
}

fn open(sample: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages, "{sample}");
    core
}

fn page(core: &DocumentCore, number: u32) -> PageRenderTree {
    core.build_page_render_tree(number - 1)
        .expect("render tree")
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
        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
        _ => None,
    })
    .concat()
}

fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, shown(node)))
    })
}

fn body(root: &RenderNode) -> &RenderNode {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node)
    })[0]
}

fn tables(root: &RenderNode) -> Vec<&RenderNode> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node)
    })
}

fn images(root: &RenderNode) -> Vec<BoundingBox> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    })
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn line(rows: &[(BoundingBox, String)], start: &str) -> BoundingBox {
    let found: Vec<_> = rows
        .iter()
        .filter(|(_, text)| text.trim_start().starts_with(start))
        .collect();
    assert_eq!(found.len(), 1, "{start}: {found:?}");
    found[0].0
}

/// 나란한 두 칸이 모두 첫 조각의 선언 높이에서 되감기면 빈 문단의 되감김도 쪽 경계다.
#[test]
fn docs_360_both_cells_restart_at_the_declared_first_frame() {
    let core = open(INSURANCE, 25);
    let (before, after) = (page(&core, 9), page(&core, 10));
    assert!(shown(&before.root).contains("치는 행위"));
    let table = tables(&after.root)[0];
    let rows = lines(table);
    let left = line(&rows, "명하거나, 소속");
    let right: Vec<_> = rows
        .iter()
        .filter(|(bbox, _)| bbox.x > left.x + left.width)
        .collect();
    // 오른쪽 칸의 빈 문단 다섯 줄이 모두 이 쪽으로 넘어온 뒤 ③ 이 온다.
    assert!((right[0].0.y - left.y).abs() < 0.5, "{:?}", right[0]);
    let blank = right
        .iter()
        .take_while(|(_, text)| text.trim().is_empty())
        .count();
    assert_eq!(blank, 5, "{right:?}");
    assert!(right[5].1.contains("③ 공단은"), "{:?}", right[5]);
}

/// 공백을 저장한 표 문단 뒤의 빈 문단은 그 줄 끝에서 시작한다.
#[test]
fn docs_360_blank_paragraph_follows_the_table_host_line() {
    let core = open(INSURANCE, 25);
    let tree = page(&core, 10);
    let table = tables(&tree.root)[0].bbox;
    let next = lines(body(&tree.root))
        .into_iter()
        .map(|(bbox, _)| bbox)
        .find(|bbox| bbox.y >= bottom(&table))
        .expect("표 뒤 문단");
    // 저장 줄 1500HU 에서 문단 간격 436HU 를 뺀 자리가 표 아래에 남는다.
    assert!(next.y - bottom(&table) > px(1500 - 436), "{next:?}");
}

/// 오른쪽 탭 뒤의 글이 정지점까지의 폭보다 길면 탭은 나아가지 않고 글이 바로 이어진다.
#[test]
fn docs_346_text_wider_than_a_right_tab_starts_after_the_tab() {
    let core = open(WEATHER, 43);
    let tree = page(&core, 4);
    let found = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::TextLine(_))
            && shown(node).contains("「기상법」은 국가기상업무의"))
        .then_some(node)
    });
    assert_eq!(found.len(), 1);
    let host = found[0].bbox;
    let runs = pick(found[0], |node| {
        matches!(node.node_type, RenderNodeType::TextRun(_)).then_some(node.bbox)
    });
    for pair in runs.windows(2) {
        assert!(pair[1].x + 0.5 >= pair[0].x + pair[0].width, "{pair:?}");
    }
    let last = runs.last().expect("글자");
    assert!(
        last.x + last.width <= host.x + host.width + 1.0,
        "{last:?} {host:?}"
    );
    let name = pick(found[0], |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.text.contains("기상법") => Some(node.bbox),
        _ => None,
    });
    assert!(name[0].x - runs[0].x < 4.0 * runs[0].height, "{name:?}");
}

/// 탭 뒤의 글이 다음 글자 모양에서 시작해도 탭 앞 글(`○`) 위로 물러나지 않는다.
#[test]
fn docs_346_next_run_after_a_right_tab_does_not_cover_the_bullet() {
    let core = open(WEATHER, 43);
    let tree = page(&core, 5);
    let found = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::TextLine(_))
            && shown(node).contains("(유사사례) 일본레이더"))
        .then_some(node)
    });
    assert_eq!(found.len(), 1);
    let runs = pick(found[0], |node| {
        matches!(node.node_type, RenderNodeType::TextRun(_)).then_some(node.bbox)
    });
    assert!(runs.len() > 3, "{runs:?}");
    for pair in runs.windows(2) {
        assert!(pair[1].x + 0.5 >= pair[0].x + pair[0].width, "{pair:?}");
    }
}

/// 안 여백만 선언한 칸도 표 높이가 증명하면 저장 줄 자리까지 늘어나 그림을 모두 담는다.
#[test]
fn docs_346_collapsed_picture_row_keeps_its_stored_height() {
    let core = open(WEATHER, 43);
    let tree = page(&core, 24);
    let table = tables(&tree.root)
        .into_iter()
        .find(|node| shown(node).contains("수신시스템"))
        .expect("수신 시스템 표");
    let pictures = images(table);
    assert_eq!(pictures.len(), 7);
    let (upper, lower) = pictures.split_at(3);
    let next = lower.iter().map(|bbox| bbox.y).fold(f64::MAX, f64::min);
    for bbox in upper {
        assert!(bbox.y >= table.bbox.y, "{bbox:?}");
        assert!(bottom(bbox) <= next, "{bbox:?} {next}");
    }
    // 첫 행 = 저장 줄 10,529HU + 빈 줄 900HU + 안 여백 282HU.
    let label = line(&lines(table), "핸드폰");
    assert!(label.y > table.bbox.y + px(10_529 + 900 + 282));
    // 표 높이는 선언 26,004HU 와 같다.
    assert!((table.bbox.height - px(26_004)).abs() < 0.5);
}

/// 칸 안 글줄이 놓은 그림도 저장된 아래 캡션을 그린다.
#[test]
fn docs_346_inline_pictures_in_a_cell_show_their_captions() {
    let core = open(WEATHER, 43);
    let tree = page(&core, 24);
    let table = tables(&tree.root)
        .into_iter()
        .find(|node| shown(node).contains("수신시스템"))
        .expect("수신 시스템 표");
    let (rows, pictures) = (lines(table), images(table));
    for name in ["초기화면", "파랑예상도", "지상일기도", "기상특보"] {
        let caption = line(&rows, name);
        assert!(bottom(&caption) <= bottom(&table.bbox), "{name}");
        assert!(
            pictures.iter().any(|picture| {
                (picture.x - caption.x).abs() < 0.5 && bottom(picture) <= caption.y
            }),
            "{name}: {caption:?}"
        );
    }
}

/// 머리에 글자처럼 놓인 도형이 있는 문단도 좁아진 굵은 휴먼명조로 줄을 다시 채운다.
#[test]
fn docs_279_shape_led_bold_paragraph_refills_its_rows() {
    let mut core = open(DIETARY, 26);
    // 설치된 글꼴에 기대지 않도록 인쇄본이 쓴 원본 휴먼명조를 선언으로 공급한다.
    let environment = FontEnvironment::from_json(
        r#"{"id":"docs279-human-ttf","substitutions":{},"trueTypeFaces":["휴먼명조"]}"#,
    )
    .unwrap();
    core.set_font_environment(Some(environment)).unwrap();
    let tree = page(&core, 9);
    let rows = lines(body(&tree.root));
    let row = |text: &str| {
        rows.iter()
            .position(|(_, line)| line.trim_end().ends_with(text))
            .unwrap_or_else(|| panic!("{text}: {rows:?}"))
    };
    for (end, next) in [
        ("추진하기 위한 예산은 절", "대적으로 부족"),
        ("체계적이고 표준화된 식", "생활교육 콘텐츠"),
    ] {
        let first = row(end);
        assert!(
            rows[first + 1].1.trim_start().starts_with(next),
            "{:?}",
            rows[first + 1]
        );
    }
}

/// 저장한 줄 끝에 빈칸이 겹쳐 있으면 줄 경계를 다시 구해도 빈칸을 다음 줄 머리로 옮기지 않는다.
#[test]
fn docs_279_refilled_rows_keep_their_trailing_blanks() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/korean-public-institutions/gumi-public-work-notice-2026.hwpx");
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let tree = page(&core, 5);
    let rows = lines(&tree.root);
    let first = rows
        .iter()
        .position(|(_, line)| line.trim_end().ends_with("공공근로사업 및 지역공동체"))
        .unwrap_or_else(|| panic!("{rows:?}"));
    assert!(
        rows[first + 1].1.starts_with("일자리사업 종합지침"),
        "{:?}",
        rows[first + 1]
    );
}

/// 문장 사이에 수식 개체가 놓인 문단은 머리 도형 문단이 아니므로 저장한 줄 경계를 그대로 쓴다.
#[test]
fn docs_279_formula_objects_between_words_keep_the_stored_rows() {
    let core = open("samples/docs875/leave-substitute-staffing.hwp", 208);
    let tree = page(&core, 73);
    let rows = lines(body(&tree.root));
    let first = rows
        .iter()
        .position(|(_, line)| line.contains("여성공무원 수에 영향을 주"))
        .unwrap_or_else(|| panic!("{rows:?}"));
    assert!(
        rows[first].1.trim_end().ends_with("영향을 주"),
        "{:?}",
        rows[first]
    );
    assert!(
        rows[first + 1].1.starts_with("는 기타 변수들"),
        "{:?}",
        rows[first + 1]
    );
}
