//! 관계형·고정형. 문서 #890: 위 캡션 표 뒤의 공백 문단, 새 쪽에 쌓이는 표 묶음, 쪽을 여는 표의 문단 줄, 결측 글자 공급 선언을 검사한다. 순서·포함·개수는 관계형, 전체 쪽수와 인쇄본에서 잰 ±2px 좌표는 고정형이다.
//! 주석 갱신 2027-01-01T02:40:53+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! regional-account-report.hwp: 전체 176쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 106쪽 100.00 / 100.00, 111쪽 100.00 / 100.00, 114쪽 100.00 / 100.00, 116쪽 100.00 / 99.99, 118쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.70(63쪽), fresh WASM 99.71(63쪽).
//! 증거: mydocs/pr/assets/issue_632_cell_pictures_and_table_hosts/regional/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs632/regional-account-report.hwp";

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

/// 표들의 상자를 그리는 순서로 모은다.
fn tables(root: &RenderNode, paras: &[usize]) -> Vec<BoundingBox> {
    paras
        .iter()
        .map(|para| {
            let found = pick(root, |node| match &node.node_type {
                RenderNodeType::Table(table) if table.para_index == Some(*para) => Some(node.bbox),
                _ => None,
            });
            assert_eq!(found.len(), 1, "{para}: {found:?}");
            found[0]
        })
        .collect()
}

/// 위 캡션이 있는 표 뒤의 공백 문단은 캡션까지 지난 저장 줄에 놓인다.
#[test]
fn docs_890_blank_host_line_below_a_captioned_table_counts_the_caption_once() {
    let core = open(176);
    let tree = core.build_page_render_tree(105).expect("106");
    assert_printed_baselines(
        &tree.root,
        &[
            ("전년도 편성되었던", 604.3),
            ("수준이나 기초지자체", 748.3),
            ("<표 4-11> 산식", 842.1),
        ],
    );
    let tree = core.build_page_render_tree(113).expect("114");
    assert_printed_baselines(
        &tree.root,
        &[
            ("지자체의 사업선택", 413.6),
            ("한도액 결정시", 857.0),
            ("긍정적 응답이 높아", 972.2),
        ],
    );
}

/// 문단 줄만 앞 쪽에 남기고 넘어온 표 묶음은 새 쪽 위에서 바깥 상자끼리 쌓인다.
#[test]
fn docs_890_relocated_tables_stack_at_the_top_of_the_new_page() {
    let core = open(176);
    let before = core.build_page_render_tree(109).expect("110");
    for para in [662, 663] {
        assert!(
            pick(&before.root, |node| match &node.node_type {
                RenderNodeType::Table(table) if table.para_index == Some(para) => Some(()),
                _ => None,
            })
            .is_empty(),
            "{para}"
        );
    }
    let tree = core.build_page_render_tree(110).expect("111");
    let stack = tables(&tree.root, &[662, 663]);
    assert!((stack[0].y - 160.6).abs() <= 2.0, "{stack:?}");
    assert!((stack[1].y - 417.9).abs() <= 2.0, "{stack:?}");
    assert_printed_baselines(
        &tree.root,
        &[
            ("<표 4-17> 집행관리", 147.4),
            ("<표 4-18> 사후평가", 405.0),
            ("사후평가에 대해서는", 671.2),
            ("지역발전위원회 평가의", 960.0),
        ],
    );
}

/// 새 쪽을 연 표의 문단 줄은 쪽 위가 아니라 표 아래에서 한 번 자리를 차지한다.
#[test]
fn docs_890_host_line_follows_the_captioned_table_that_opens_the_page() {
    let core = open(176);
    for (number, para, printed) in [
        (
            116,
            700,
            [
                ("사업집행률이", 442.6),
                ("을 알 수 있다", 557.8),
                ("자금없는 이월", 880.5),
            ],
        ),
        (
            118,
            716,
            [
                ("지자체의 재정부담", 442.6),
                ("다.", 557.8),
                ("마지막으로", 920.2),
            ],
        ),
    ] {
        let tree = core.build_page_render_tree(number - 1).expect("page");
        let table = tables(&tree.root, &[para])[0];
        let host = pick(&tree.root, |node| match &node.node_type {
            RenderNodeType::TextLine(line) if line.para_index == Some(para) => Some(node.bbox),
            _ => None,
        });
        assert_eq!(host.len(), 1, "{host:?}");
        assert!(host[0].y >= table.y + table.height, "{host:?} {table:?}");
        assert_printed_baselines(&tree.root, &printed);
    }
}

/// 원 글꼴에 결측 글자 공급을 선언하면 호스트의 자동 치환이 그 글꼴을 통째로 바꾸지 않는다.
#[test]
fn docs_890_declared_glyph_supply_keeps_the_source_face() {
    let mut core = open(176);
    let families = |core: &DocumentCore| {
        core.declared_font_fallback_requests()
            .into_iter()
            .map(|request| request.family)
            .collect::<std::collections::BTreeSet<_>>()
    };
    let before = families(&core);
    assert!(before.contains("한양신명조"), "{before:?}");
    let environment: FontEnvironment = serde_json::from_str(
        r#"{"id":"glyph-supply","substitutions":{},"preserveSourceMetrics":true,
            "glyphFallbacks":{"한양신명조":["Haansoft Batang"]}}"#,
    )
    .expect("environment");
    core.set_font_environment(Some(environment)).expect("set");
    let mut after = families(&core);
    assert!(!after.contains("한양신명조"), "{after:?}");
    // 다른 글꼴의 요청은 그대로다.
    after.insert("한양신명조".into());
    assert_eq!(after, before);
}
