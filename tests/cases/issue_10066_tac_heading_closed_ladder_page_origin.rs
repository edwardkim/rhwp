//! 관계형·고정형(쪽수): 구역 첫 문단 TAC 제목 묶음의 닫힌 저장 사다리 쪽 원점과 굴림 ▪ 원 전진폭.
//! 주석 갱신: 2026-12-09 01:08 +0900 (KST).
//! 측정일 2026-12-08, raw 실루엣(색상 경계 보정 전 2px 이웃) 96 DPI, `--compat 2022`,
//! `RHWP_FONT_PATH=C:\Windows\Fonts`. 기준 PDF 는 한/글 2020 Print
//! (`pdf/issue10066/issue10066_employment_trend_2021_12-2020.pdf`, 49쪽, 저장본 `lastSavedWith`
//! hancom-office-2020 → 엔진 2020).
//! 원본 `samples/issue10066_employment_trend_2021_12.hwp` (통계청 2021년 12월 고용동향, 49쪽).
//! 수정 전 Native(devel `65f4039b15`): 6쪽 60.56, 44쪽 86.59, 45쪽 79.51, 나머지 98 이상.
//! - 6쪽(쪽 원점): 수정 후 Native 99.65 / fresh WASM 99.73.
//! - 44·45쪽(굴림 ▪): 수정 후 Native 99.97·99.63 / fresh WASM 99.98·99.64.
//! - 전쪽: 49쪽 = 한컴 PDF 49쪽. Native 최저 98.94, fresh WASM 최저 98.94.
//! - 증거: `mydocs/pr/assets/issue_10066/` 의 Native·WASM TSV 와 6·44·45쪽 Native·WASM review·overlay PNG.
//!
//! 구역 2(0부터) 0번 문단은 텍스트 없이 글자처럼 취급한 제목 묶음 하나만 가진다. 문단 위 간격 1000HU,
//! 줄 0 vpos 500·lh 3403(묶음 바깥 상자와 같음), 줄 1 vpos 3903·lh 1000 으로 저장 사다리가
//! 앞 줄 끝(vpos+lh+ls)에서 정확히 이어진다. 한컴 2020 Print 는 6쪽 제목 위끝 82.2px, 첫 요약 표
//! 위끝 151.0px 로 저장 vpos 를 쪽 원점 0 기준으로 둔다(차이 68.8px = (5535+141−500)HU).
//! 수정 전 rhwp 는 쪽 원점을 500 으로 잡아 표를 144.6px 에 그렸다.
use std::fs;
use std::path::PathBuf;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::Value;

const SAMPLE: &str = "issue10066_employment_trend_2021_12.hwp";
/// 한컴 2020 Print PDF 쪽수.
const PDF_PAGES: u32 = 49;
/// 1 HWPUNIT = 1/7200 inch, 렌더 트리는 96 DPI px.
const PX_PER_HU: f64 = 96.0 / 7200.0;

fn core() -> DocumentCore {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(SAMPLE);
    DocumentCore::from_bytes(&fs::read(path).unwrap()).unwrap()
}

fn page_tree(core: &DocumentCore, page: u32) -> Value {
    serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json()).unwrap()
}

fn collect<'a>(node: &'a Value, kind: &str, out: &mut Vec<&'a Value>) {
    if node["type"] == kind {
        out.push(node);
    }
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        collect(child, kind, out);
    }
}

fn top(node: &Value) -> f64 {
    node["bbox"]["y"].as_f64().unwrap()
}

/// 구역 2 첫 쪽: 제목 묶음(Group)과 2번 문단 표의 세로 간격이 저장 vpos 차이와 같다.
#[test]
fn closed_ladder_heading_keeps_stored_gap_to_next_table() {
    let core = core();
    let section = &core.document().sections[2];
    let heading = &section.paragraphs[0];
    assert!(
        heading.text.is_empty(),
        "제목 문단은 텍스트 없는 제어 전용 문단"
    );
    assert_eq!(heading.line_segs.len(), 2);
    let (l0, l1) = (&heading.line_segs[0], &heading.line_segs[1]);
    assert_eq!(
        l0.vertical_pos + l0.line_height + l0.line_spacing,
        l1.vertical_pos,
        "저장 사다리가 정확히 닫혀야 이 검사의 전제가 성립한다"
    );
    let table_para = &section.paragraphs[2];
    let Some(Control::Table(table)) = table_para
        .controls
        .iter()
        .find(|control| matches!(control, Control::Table(_)))
    else {
        panic!("구역 2의 2번 문단에 표가 있어야 한다");
    };
    let stored_gap_hu = i64::from(table_para.line_segs[0].vertical_pos)
        + i64::from(table.outer_margin_top)
        - i64::from(l0.vertical_pos);

    // 제목 묶음이 놓인 쪽을 찾는다(구역 첫 쪽).
    let page = (0..core.page_count())
        .find(|&page| {
            let tree = page_tree(&core, page);
            let mut tables = Vec::new();
            collect(&tree, "Table", &mut tables);
            let mut groups = Vec::new();
            collect(&tree, "Group", &mut groups);
            !groups.is_empty() && tables.iter().any(|t| t["pi"].as_u64() == Some(2))
        })
        .expect("제목 묶음과 2번 문단 표가 함께 있는 쪽");
    let tree = page_tree(&core, page);
    let mut groups = Vec::new();
    collect(&tree, "Group", &mut groups);
    let mut tables = Vec::new();
    collect(&tree, "Table", &mut tables);
    let group = groups.iter().map(|g| top(g)).fold(f64::INFINITY, f64::min);
    let first_table = tables
        .iter()
        .filter(|t| t["pi"].as_u64() == Some(2))
        .map(|t| top(t))
        .fold(f64::INFINITY, f64::min);
    let expected = stored_gap_hu as f64 * PX_PER_HU;
    assert!(
        group < first_table,
        "제목 묶음({group}) 이 첫 표({first_table}) 위에 있어야 한다"
    );
    assert!(
        (first_table - group - expected).abs() <= 0.5,
        "제목→첫 표 간격 {:.2}px 가 저장 간격 {expected:.2}px 와 달라짐(쪽 {page})",
        first_table - group
    );
}

/// 전체 쪽수는 한컴 2020 Print PDF 와 같다.
#[test]
fn page_count_matches_hancom_2020_print() {
    assert_eq!(core().page_count(), PDF_PAGES);
}

/// gulim.ttc 제0 face Gulim 의 U+25AA(H18543) hmtx 는 384/1024 다. 같은 TTC 의 Dotum(#7733)과 같다.
/// 한컴 2020 Print 44·45쪽은 "  ▪ " 묶음을 약 1.875em(공백 3개 × 0.5em + 0.375em) 전진시킨다.
#[test]
fn gulim_small_square_keeps_its_three_eighths_program_advance() {
    use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
    use rhwp::renderer::TextStyle;
    for family in ["굴림", "Gulim"] {
        for size in [16.0, 24.0] {
            let style = TextStyle {
                font_family: family.to_owned(),
                font_size: size,
                font_metric_trusted: true,
                source_font_is_ttf: true,
                ..Default::default()
            };
            let full = EmbeddedTextMeasurer.estimate_text_width("가", &style);
            let square = EmbeddedTextMeasurer.estimate_text_width("▪", &style);
            assert!(
                (square - full * 3.0 / 8.0).abs() < 1e-6,
                "{family} 작은 네모 원폭: 네모={square}, 전각={full}"
            );
        }
    }
}

/// 원본 44쪽의 실제 ▪ 글머리 run 도 같은 3/8em 원폭을 소비한다(구형 HFT 슬롯이 아님).
#[test]
fn source_bullet_run_on_page_44_uses_the_gulim_program_advance() {
    use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType, TextRunNode};
    fn find(node: &RenderNode) -> Option<&TextRunNode> {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text.trim_start().starts_with('▪') {
                return Some(run);
            }
        }
        node.children.iter().find_map(find)
    }
    let core = core();
    let tree = core.build_page_render_tree(43).unwrap();
    let run = find(&tree.root).expect("44쪽 ▪ 글머리");
    assert!(
        !run.style.source_font_is_hft,
        "유형 미상 슬롯을 구형 글꼴로 추정하지 않는다"
    );
    let mut style = run.style.clone();
    style.font_size = 32.0;
    style.ratio = 1.0;
    style.letter_spacing = 0.0;
    let square = EmbeddedTextMeasurer.estimate_text_width("▪", &style);
    let full = EmbeddedTextMeasurer.estimate_text_width("가", &style);
    assert!(
        (square - full * 3.0 / 8.0).abs() < 1e-6,
        "{} 의 ▪ 원폭: {square} vs 전각 {full}",
        run.style.font_family
    );
}
