//! Issue #6181: 글자처럼 취급되는 표를 **줄 안에** 품은 문단의 둘째 줄이 저장
//! `vertpos` 대신 **표 하단**에 붙어, 앞 줄의 `vertsize` 초과분과 `spacing` 을 함께
//! 버린다.
//!
//! `layout_inline_table_paragraph` 의 첫 줄바꿈은 `current_y = max_table_bottom` 으로
//! 갔다. 표 폭 때문에 글이 표 아래로 밀리는 형상에는 맞지만, `신규` 배지처럼 표가 줄
//! **안**에 들어가는 문단에서는 줄이 바짝 붙는다.
//!
//! 실측(156562368 인쇄 4쪽 para#114, `paraPr 39` = `lineSpacing PERCENT 120`):
//!
//! ```text
//! ls[0] vertpos=24112 vertsize=1778 baseline=1511 spacing=976
//! ls[1] vertpos=26866 vertsize=1500 baseline=1275 spacing=976
//!
//! 저장 줄 간격  2754 HU = 36.72px  ( = 앞 줄 vertsize 1778 + spacing 976 )
//! rhwp 종전     20.00px            ( = 표 하단 = 뒤 줄 vertsize 1500 만 )
//! ```
//!
//! 13.6px(40%)이 사라져 인쇄 4~9쪽에서 압축 줄이 25개 나왔다 — 한/글은 같은 여섯 쪽에서
//! 0개다. 줄 수가 양쪽 같으므로 되감김 차이가 아니라 순수한 줄 간격 결함이다.
//!
//! 쪽수는 12/12 로 한/글과 같고 넘침·겹침 지표도 전후가 같아 게이트가 전부 침묵한다.
//! 그래서 좌표를 직접 고정한다.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wasm_api::HwpDocument;
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/issue6181/156562368_inline_tac_table_line_advance.hwpx";
const PAGE_INDEX: u32 = 4; // 0-based — 인쇄 4쪽(물리 5쪽)

/// 저장 `vertpos` 델타 2754 HU = 36.72px @96dpi. 회귀 시에는 20.00px 였다.
const STORED_ADVANCE_PX: f64 = 36.72;
const TOLERANCE_PX: f64 = 1.5;

/// `ㅇ 신규(기록강화) …` 와 `ㅇ 신규(기재 일원화) …` — 둘 다 첫 줄에 1×1 TAC 표(`신규`
/// 배지)를 품고 둘째 줄로 넘어간다.
const PARAS: [usize; 2] = [64, 67];

/// 한컴 2024 인쇄 6쪽에서 배지를 품은 줄은 '기재 회'까지,
/// 이튿줄은 '피를'부터다. 세대 전환은 세로 점유를 바꾸지 않는다.
#[test]
fn issue_6181_inline_table_uses_the_selected_generation_after_opening() {
    let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let rows = |core: &DocumentCore| {
        let para = &core.document().sections[0].paragraphs[68];
        let starts = para
            .line_segs
            .iter()
            .map(|s| s.text_start)
            .collect::<Vec<_>>();
        let vertical = para
            .line_segs
            .iter()
            .map(|s| (s.vertical_pos, s.line_height, s.line_spacing))
            .collect::<Vec<_>>();
        (starts, vertical)
    };
    let old = rows(&core);
    core.set_hangul2024_compat(true);
    let new = rows(&core);
    assert_eq!(new.1, old.1);
    assert_eq!(new.0[1], old.0[1] + 1);
    let tree = core.build_page_render_tree(5).unwrap();
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let text = nodes
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) if run.para_index == Some(68) => Some(run.text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(text.iter().any(|t| t.ends_with("기재 회")), "{text:?}");
    assert!(text.iter().any(|t| *t == "피"), "{text:?}");
    core.set_hangul2024_compat(false);
    assert_eq!(rows(&core), old);
}

/// 한컴 2020에서 휴먼명조 TrueType으로 인쇄한 경우에도 배지의 폭을
/// 포함해 줄을 다시 채운다. 글꼴을 해제하면 저장한 줄이 다시 보인다.
#[test]
fn supplied_truetype_rewraps_only_the_rendered_inline_table_paragraph() {
    use rhwp::renderer::font_environment::FontEnvironment;
    let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(false);
    let stored = |core: &DocumentCore| {
        core.document().sections[0].paragraphs[68]
            .line_segs
            .iter()
            .map(|s| (s.text_start, s.vertical_pos, s.line_height, s.line_spacing))
            .collect::<Vec<_>>()
    };
    let rendered = |core: &mut DocumentCore| {
        let tree = core.build_page_render_tree(5).unwrap();
        let mut nodes = Vec::new();
        walk(&tree.root, &mut nodes);
        let mut lines: Vec<(f64, String)> = Vec::new();
        for node in nodes {
            let RenderNodeType::TextRun(run) = &node.node_type else {
                continue;
            };
            if run.para_index != Some(68) {
                continue;
            }
            if let Some((_, text)) = lines
                .last_mut()
                .filter(|(y, _)| (node.bbox.y - *y).abs() < 6.0)
            {
                text.push_str(&run.text);
            } else {
                lines.push((node.bbox.y, run.text.clone()));
            }
        }
        lines
    };
    let source = stored(&core);
    let before = rendered(&mut core);
    assert!(before[1].1.trim_start().starts_with("회피"), "{before:?}");
    let environment = FontEnvironment::from_json(
        r#"{"id":"inline-human-ttf","substitutions":{},"trueTypeFaces":["휴먼명조"]}"#,
    )
    .unwrap();
    core.set_font_environment(Some(environment)).unwrap();
    let after = rendered(&mut core);
    assert_eq!(stored(&core), source);
    assert_eq!(after.len(), before.len());
    assert!(after[0].1.trim_end().ends_with("기재 회"), "{after:?}");
    assert!(after[1].1.trim_start().starts_with("피"), "{after:?}");
    assert_eq!(after[1].0 - after[0].0, before[1].0 - before[0].0);
    core.set_font_environment(None).unwrap();
    assert_eq!(rendered(&mut core), before);
    assert_eq!(stored(&core), source);
}

/// 한컴 2024 인쇄에서 같은 글꼴의 굵기만 바뀐 본문과 새 쪽 번호가 붙은
/// 본문은 저장된 줄 경계를 유지한다. 표가 있는 문단은 별도로 재조판한다.
#[test]
fn mixed_emphasis_keeps_stored_body_breaks_in_hangul_2024() {
    let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(true);
    for (page, index, end, start) in [
        (1, 29, "치밀", "하고"),
        (2, 41, "행정", "소송"),
        (8, 112, "사안의", "가해학생"),
    ] {
        let tree = core.build_page_render_tree(page).unwrap();
        let mut nodes = Vec::new();
        walk(&tree.root, &mut nodes);
        let runs: Vec<_> = nodes
            .iter()
            .filter_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) if run.para_index == Some(index) => {
                    Some((node.bbox.y, run.text.as_str()))
                }
                _ => None,
            })
            .collect();
        let first_y = runs.first().unwrap().0;
        let (first, second): (Vec<_>, Vec<_>) = runs
            .into_iter()
            .partition(|(y, _)| (*y - first_y).abs() < 6.0);
        let text =
            |line: Vec<(f64, &str)>| line.into_iter().map(|(_, text)| text).collect::<String>();
        let (first, second) = (text(first), text(second));
        assert!(first.trim_end().ends_with(end), "{first:?}");
        assert!(second.trim_start().starts_with(start), "{second:?}");
    }
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

/// 이 문단이 만든 글줄들의 상단 y — 6px 안쪽은 같은 줄로 묶는다.
fn line_tops(nodes: &[&RenderNode], para_index: usize) -> Vec<f64> {
    let mut ys: Vec<f64> = nodes
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run.para_index == Some(para_index) && !run.text.trim().is_empty() =>
            {
                Some(node.bbox.y)
            }
            _ => None,
        })
        .collect();
    ys.sort_by(f64::total_cmp);
    let mut grouped: Vec<f64> = Vec::new();
    for y in ys {
        if grouped.last().map(|&last| y - last > 6.0).unwrap_or(true) {
            grouped.push(y);
        }
    }
    grouped
}

#[test]
fn issue_6181_inline_tac_table_line_uses_stored_advance() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let document = HwpDocument::from_bytes(&bytes).expect("parse issue6181 sample");
    let tree = document
        .build_page_render_tree(PAGE_INDEX)
        .expect("render p5");

    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);

    for para_index in PARAS {
        let tops = line_tops(&nodes, para_index);
        assert!(
            tops.len() >= 2,
            "pi={para_index} 은 두 줄이어야 한다 — 실측 {}줄 {tops:?}",
            tops.len()
        );
        let advance = tops[1] - tops[0];
        assert!(
            (advance - STORED_ADVANCE_PX).abs() <= TOLERANCE_PX,
            "pi={para_index} 둘째 줄이 저장 vertpos 가 아니라 표 하단에 붙었다 — \
             실측 {advance:.2}px, 저장 {STORED_ADVANCE_PX:.2}px (회귀 시 20.00px)"
        );
    }
}
