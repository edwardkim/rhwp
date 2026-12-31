//! 관계형. 문서 #635·#679·#798·#791·#639의 ⦁ 전진 폭, 되감긴 표 줄 앞의 글줄, 캡션 표 뒤 흐름, 쪽 끝 빈 문단, 칸 안 그림 자리와 자동 번호를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2026-12-31T15:09:36+09:00 (새 파일).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #635 military-design-research-proposal.hwp: 전체 4쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 3쪽 99.98 / 99.98.
//!   전쪽 최저: Native 99.54(2쪽), fresh WASM 99.53(2쪽).
//! #679 wastewater-toxicity-summary.hwp: 전체 68쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 65쪽 100.00 / 100.00, 66쪽 99.92 / 99.92.
//!   전쪽 최저: Native 98.27(49쪽), fresh WASM 98.27(49쪽).
//! #798 personnel-research-task-order.hwp: 전체 10쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 3쪽 99.94 / 99.96, 4쪽 99.52 / 99.39, 10쪽 100.00 / 99.99.
//!   전쪽 최저: Native 99.36(5쪽), fresh WASM 99.34(5쪽).
//! #791 functional-ingredient-policy-plan.hwp: 전체 22쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 4쪽 99.81 / 99.81.
//!   전쪽 최저: Native 98.44(15쪽), fresh WASM 98.43(15쪽).
//! #639 railway-police-fitness-standard-study.hwp: 전체 80쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 39쪽 99.87 / 99.87, 40쪽 100.00 / 99.98, 57쪽 100.00 / 100.00, 64쪽 98.89 / 98.82.
//!   전쪽 최저: Native 98.89(64쪽), fresh WASM 98.82(64쪽).
//! 증거: mydocs/pr/assets/issue_635_page_ends/{military,wastewater,personnel,ingredient,railway}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const MILITARY: &str = "samples/docs635/military-design-research-proposal.hwp";
const WASTEWATER: &str = "samples/docs635/wastewater-toxicity-summary.hwp";
const PERSONNEL: &str = "samples/docs635/personnel-research-task-order.hwp";
const INGREDIENT: &str = "samples/docs635/functional-ingredient-policy-plan.hwp";
const RAILWAY: &str = "samples/docs635/railway-police-fitness-standard-study.hwp";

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
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, shown(node)))
    })
}

fn line_at(lines: &[(BoundingBox, String)], start: &str) -> BoundingBox {
    let found: Vec<_> = lines
        .iter()
        .filter(|(_, text)| text.trim_start().starts_with(start))
        .collect();
    assert_eq!(found.len(), 1, "{start}: {found:?}");
    found[0].0
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

fn images(root: &RenderNode) -> Vec<BoundingBox> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    })
}

/// 바탕에 없는 ⦁ 는 한컴바탕이 대신 그리므로 글자 크기만큼 전진한다.
#[test]
fn docs_635_small_bullet_advances_a_full_em() {
    let core = open(MILITARY, 4);
    let tree = page(&core, 3);
    let bullets = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.text.trim() == "⦁" => {
            let spaces = run.text.chars().filter(|ch| *ch == ' ').count() as f64;
            Some((run.style.font_size, spaces, node.bbox.width))
        }
        _ => None,
    });
    assert!(bullets.len() >= 3, "{bullets:?}");
    for (size, spaces, width) in bullets {
        // 앞뒤 공백은 반각 이하다. 종전에는 기호가 0.5em 이라 이 하한에 못 미친다.
        assert!(
            width >= size && width <= size * (1.0 + 0.5 * spaces) + 0.5,
            "{size} {spaces} {width}"
        );
    }
}

/// 마지막 표 줄만 다음 쪽 처음으로 되감기면 앞의 글 두 줄은 이 쪽에 남는다.
#[test]
fn docs_679_text_lines_stay_before_the_rewound_table_line() {
    let core = open(WASTEWATER, 68);
    let (before, after) = (page(&core, 65), page(&core, 66));
    let text = lines(&before.root);
    let first = line_at(&text, "즉, 시험 종을 다양화");
    let area = body(&before.root);
    assert!((first.y - area.y - px(51_480)).abs() < 1.0, "{first:?}");
    let last = text
        .iter()
        .map(|(line, _)| *line)
        .filter(|line| line.y < bottom(&area))
        .last()
        .expect("line");
    assert!((last.y - first.y - px(1_980)).abs() < 0.5, "{last:?}");
    assert!(bottom(&last) <= bottom(&area), "{last:?}");
    assert!(!shown(&after.root).contains("시험 종을 다양화"));
    let table = pick(&after.root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node.bbox)
    })[0];
    let area = body(&after.root);
    assert!((table.y - area.y - px(141)).abs() < 0.5, "{table:?}");
}

/// 양수 오프셋 캡션 표의 오프셋은 뒤 흐름에서 한 번만 센다.
#[test]
fn docs_639_captioned_float_counts_its_offset_once() {
    let core = open(RAILWAY, 80);
    let tree = page(&core, 38);
    let area = body(&tree.root);
    let text = lines(&tree.root);
    let last = text
        .iter()
        .find(|(_, line)| line.replace(' ', "").contains("<표7>은철도공안직"))
        .expect("표 7 앞 글줄")
        .0;
    assert!((last.y - area.y - px(59_189)).abs() < 1.0, "{last:?}");
}

/// 캡션이 있는 표 줄이 되감겨도 앞의 글줄은 이 쪽에 남고 표만 다음 쪽에서 시작한다.
#[test]
fn docs_639_text_stays_before_the_rewound_captioned_table() {
    let core = open(RAILWAY, 80);
    for (number, words, first) in [
        (38, "<표7>은철도공안직", "표7."),
        (56, "지적하고있다.", "<표27>은철도공안직"),
    ] {
        let (before, after) = (page(&core, number), page(&core, number + 1));
        let squeeze = |text: &str| text.split_whitespace().collect::<String>();
        assert!(squeeze(&shown(&before.root)).contains(words), "{number}");
        assert!(!squeeze(&shown(&after.root)).contains(words), "{number}");
        let area = body(&after.root);
        let top = lines(&after.root)
            .into_iter()
            .filter(|(line, _)| line.y >= area.y - 0.5)
            .min_by(|a, b| a.0.y.total_cmp(&b.0.y))
            .expect("첫 줄");
        assert!(squeeze(&top.1).starts_with(first), "{number} {top:?}");
        assert!(top.0.y - area.y < top.0.height, "{number} {top:?}");
    }
}

/// 되감긴 캡션 표의 줄 뒤 간격은 한 번만 센다. 한글 2020 인쇄본에서 두 캡션 앞 글줄은
/// 477.3px 떨어져 있다(숫자 상자 위끝 100.58pt 와 458.54pt).
#[test]
fn docs_639_rewound_captioned_table_spends_its_line_spacing_once() {
    let core = open(RAILWAY, 80);
    let tree = page(&core, 57);
    let text = lines(&tree.root);
    let caption = |start: &str| {
        text.iter()
            .find(|(_, line)| {
                line.split_whitespace()
                    .collect::<String>()
                    .starts_with(start)
            })
            .unwrap_or_else(|| panic!("{start}: {text:?}"))
            .0
    };
    let (first, second) = (caption("<표27>은"), caption("<표28>은"));
    assert!(
        (second.y - first.y - px(35_798)).abs() < 1.0,
        "{first:?} {second:?}"
    );
}

/// 기준선을 저장하지 않은 옛 수식은 글줄 기준선 아래에 걸리고, 글은 글자 어센트에 놓인다.
#[test]
fn docs_639_equations_without_a_baseline_hang_from_the_text_baseline() {
    let core = open(RAILWAY, 80);
    let tree = page(&core, 64);
    let rows = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::TextLine(_)) && shown(node).contains("SD"))
            .then_some(node)
    });
    assert_eq!(rows.len(), 10);
    for row in rows {
        let equations = pick(row, |node| {
            matches!(node.node_type, RenderNodeType::Equation(_)).then_some(node.bbox)
        });
        assert!(!equations.is_empty(), "{:?}", row.bbox);
        let (size, baseline) = pick(row, |node| match &node.node_type {
            RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
                Some((run.style.font_size, node.bbox.y + run.baseline))
            }
            _ => None,
        })[0];
        assert!(
            (baseline - row.bbox.y - size * 0.85).abs() < 0.5,
            "{baseline}"
        );
        for equation in equations {
            assert!(
                (equation.y - baseline).abs() < 0.5,
                "{equation:?} {baseline}"
            );
        }
    }
}

/// 쪽 나누기 앞 빈 문단이 본문 끝에 걸쳐도 빈 쪽을 따로 만들지 않는다.
#[test]
fn docs_798_empty_paragraph_before_a_page_break_adds_no_page() {
    let core = open(PERSONNEL, 10);
    let (second, third) = (page(&core, 2), page(&core, 3));
    assert!(shown(&second.root).contains("용역기간"));
    assert!(shown(&third.root).contains("정책 수립의 준거틀로"));
}

/// 음수 세로 오프셋 그림이 자기 줄을 밀어 둔 칸은 그림과 줄 묶음을 가운데에 둔다.
#[test]
fn docs_791_centered_cell_holds_the_picture_and_its_pushed_line() {
    let core = open(INGREDIENT, 22);
    let tree = page(&core, 12);
    let cells = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::TableCell(_))
            && images(node)
                .iter()
                .any(|picture| (picture.height - px(23_857)).abs() < 0.5))
        .then_some(node)
    });
    let cell = cells.last().expect("그림 칸");
    let picture = images(cell)[0];
    let above = picture.y - cell.bbox.y;
    let below = bottom(&cell.bbox) - bottom(&picture);
    // 밀린 줄 1000HU 는 그림 아래에 있다.
    assert!((below - above - px(1_000)).abs() < 0.5, "{above} {below}");
}

/// 칸 안 문단의 각주 종류 자동 번호도 본문처럼 할당된 번호와 장식을 그린다.
#[test]
fn docs_791_cell_paragraphs_show_their_auto_numbers() {
    let core = open(INGREDIENT, 22);
    let tree = page(&core, 4);
    let text = lines(&tree.root);
    let mut last = 0.0;
    for (number, start) in [
        ("1)", "섭취경험이"),
        ("2)", "데이터베이스에서"),
        ("3)", "국민영양조사결과"),
        ("4)", "원료의 섭취로"),
        ("5)", "독성시험자료는"),
    ] {
        let line = text
            .iter()
            .find(|(_, line)| line.contains(start))
            .unwrap_or_else(|| panic!("{start}"));
        let label = line.1.split(start).next().unwrap_or_default().trim();
        assert_eq!(label, number, "{line:?}");
        assert!(line.0.y > last, "{line:?}");
        last = line.0.y;
    }
}
