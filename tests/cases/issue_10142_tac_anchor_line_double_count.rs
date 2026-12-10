//! [#10142] 관계형·고정형 회귀 — 저장 줄이 없는 칸 문단이 TAC 표 하나만 가진 앵커이면, 그 문단의
//! 글자 줄을 표 높이와 따로 더하지 않는다. TAC 표 host 줄 뒤 줄간격은 줄의 최대 글자 크기로 잰다.
//!
//! 주석 갱신: 2026-12-10 09:40 KST, 새 파일.
//!
//! 입력 1: `samples/issue10142/donghae_collection_deferral_notice.hwp` — 공개 조례 서식
//! 「동해시 납세자보호에 관한 사무처리 조례 시행규칙」 별지 제41호서식(원본 그대로).
//! - 바깥 28행 TAC 표 셀 67(20행, 선언 높이 8148HU, 가운데 정렬): 빈 문단, 「붙임 신청서 사본
//!   1부.  끝.」, 저장 줄 없는 셋째 문단 — 글자 없이 1×1 TAC 표(「발 신 명 의」)만 가진 앵커.
//! - 수정 전에는 셋째 문단의 글꼴 줄 높이와 표 높이를 함께 더해 20행이 16px 커지고 그 아래
//!   행이 모두 밀렸다(1쪽 Native raw 67.82%).
//! - 한컴도 20행을 선언 높이(108.64px)보다 키운다. 선언 높이 유지는 기대값이 아니다.
//!
//! 입력 2: `samples/issue10142/anyang_consent.hwp` — 공개 조례 서식 「안양시 마을세무사 운영
//! 조례」 별지 제3호서식 개인정보 수집·이용 및 제공 동의서(원본 그대로). 수정 전 2쪽, 한컴 1쪽.
//!
//! 독립 기준: MCP engine 2020(Hwp 2020 11.0.0.9172) Hancom PDF Print —
//! `pdf/issue10142/donghae_collection_deferral_notice-hancom2020.pdf`(1쪽),
//! `pdf/issue10142/anyang_consent-hancom2020.pdf`(1쪽).
//!
//! 측정: 2026-12-10, `scripts/visual_sweep.py --silhouette-only --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source = 이 파일을 추가한 커밋
//! (#10151 `‧` 전진 수정 위 적층).
//! - 동해시 1쪽(전 1쪽 = PDF 1쪽): Native 99.65, fresh WASM 99.66 (양쪽 전쪽 최저 동일). 수정 전 devel 1bba20e990
//!   Native 67.82 — 20행 이하 전부 약 16px 아래.
//! - 안양 1쪽(전 1쪽 = PDF 1쪽): Native 93.86, fresh WASM 94.19 (양쪽 전쪽 최저 동일). 줄바꿈·칸 구성은 PDF와 같고
//!   차이는 한컴 HFT(신명 중고딕·한양중고딕·신명 태고딕, PDF Type3) 글자 모양 — 글꼴 예외 증거로 제출.
//!   수정 전 devel 은 2쪽.
//! - 증거: `mydocs/pr/assets/issue_10142/` (Native·fresh WASM TSV, review·overlay PNG).
//! - 동해시 1쪽은 Native·fresh WASM raw 98% 이상·직접 판독 완료라 「붙임」·「발」·「기안자」 기준선을
//!   독립 PDF 글자 원점(96dpi 821.66·871.05·936.26px) ±2px 로 고정한다. 안양 동의서는 쪽수·내용 순서만 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const DONGHAE: &str = "samples/issue10142/donghae_collection_deferral_notice.hwp";
const ANYANG: &str = "samples/issue10142/anyang_consent.hwp";

fn core(sample: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {sample}: {e:?}"))
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

fn nodes(node: &RenderNode) -> Vec<&RenderNode> {
    fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
        out.push(node);
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

fn assert_in_order(text: &str, order: &[&str], page: u32) {
    let mut at = 0;
    for needle in order {
        let found = text[at..]
            .find(needle)
            .unwrap_or_else(|| panic!("{}쪽에 「{needle}」가 순서대로 있어야 한다", page + 1));
        at += found + needle.len();
    }
}

/// 바깥 표의 셀(행 `row`, 열 0) 상자 (위, 아래).
fn outer_row_box(all: &[&RenderNode], row: u16) -> (f64, f64) {
    all.iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TableCell(cell) if cell.row == row && cell.col == 0 => {
                Some((node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{row}행 셀"))
}

/// 쪽수와 내용 보존: 서식 머리부터 마지막 행 용지 표기까지 한 쪽에 순서대로 남는다.
#[test]
fn donghae_notice_keeps_one_page_and_content_order() {
    let core = core(DONGHAE);
    assert_eq!(core.page_count(), 1, "한컴 2020 Print 쪽수");
    let text = core.extract_page_text_native(0).expect("쪽 글");
    assert_in_order(
        &text,
        &[
            "별지 제41호서식",
            "붙임",
            "발 신 명 의",
            "공개 구분",
            "210mm",
        ],
        0,
    );
}

/// 글자 `prefix` 로 시작하는 첫 글 조각의 기준선 y.
fn baseline_of(all: &[&RenderNode], prefix: &str) -> f64 {
    all.iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) if run.text.starts_with(prefix) => {
                Some(node.bbox.y + run.baseline)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("「{prefix}」 글 조각"))
}

/// 20행 셀 안의 발신 명의 표는 그 셀에 포함되고 21행은 20행 바로 아래에서 시작한다.
/// 20행 가운데 정렬 내용(「붙임」·「발 신 명 의」)과 그 아래 22행 「기안자」의 기준선은 독립 한컴
/// 2020 Print 의 글자 원점(96dpi 821.66·871.05·936.26px)에 놓인다(±2px). 수정 전에는 앵커 줄을
/// 표와 이중 계상해 20행이 16px 커지고 앞 둘은 8px, 「기안자」는 16px 내려갔다.
#[test]
fn donghae_anchor_table_row_matches_hancom_print() {
    let core = core(DONGHAE);
    let tree = core.build_page_render_tree(0).expect("렌더 트리");
    let all = nodes(&tree.root);
    let (top, bottom) = outer_row_box(&all, 20);
    let (next_top, _) = outer_row_box(&all, 21);
    assert!(
        (next_top - bottom).abs() <= 1.0,
        "21행 위끝 {next_top:.2} = 20행 아래끝 {bottom:.2}"
    );
    let nested = all
        .iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::Table(table) if table.cell_context.is_some() => Some(node.bbox),
            _ => None,
        })
        .expect("발신 명의 표");
    assert!(
        nested.y >= top - 0.5 && nested.y + nested.height <= bottom + 0.5,
        "발신 명의 표 {:.2}..{:.2} 는 20행 {top:.2}..{bottom:.2} 안",
        nested.y,
        nested.y + nested.height
    );
    for (prefix, pdf) in [("붙임", 821.66), ("발", 871.05), ("기안자", 936.26)] {
        let y = baseline_of(&all, prefix);
        assert!(
            (y - pdf).abs() <= 2.0,
            "「{prefix}」 기준선 {y:.2}, 한컴 Print {pdf}px"
        );
    }
}

/// 안양 동의서는 한컴과 같이 한 쪽이며 마지막 서명란까지 그 쪽에 남는다.
#[test]
fn anyang_consent_keeps_one_page() {
    let core = core(ANYANG);
    assert_eq!(core.page_count(), 1, "한컴 2020 Print 쪽수");
    let text = core.extract_page_text_native(0).expect("쪽 글");
    assert_in_order(&text, &["개인정보", "동의", "안양시장"], 0);
}
