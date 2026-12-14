//! 관계형 — [#10292] 칸 첫 빈 문단의 저장 앞 띠와 쪽을 채운 표 다음 쪽 첫 표의 앞 간격. 쪽수는 고정형.
//! 주석 갱신: 2026-12-14 10:06 KST. 측정: 2026-12-14 08:43 KST, 코드 head 9a271be12e(devel d7767f6940 위, 이 주석 갱신 커밋은 주석·증적만 바뀜), `scripts/visual_sweep.py`
//! `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣) 96 DPI, Native(release-test·native-skia)와 fresh WASM.
//!   용역설계서 18쪽(Print 18쪽, 엔진 2020): 1쪽 Native 100.00 / WASM 100.00(수정 전 Native 79.04),
//!   14쪽 99.16 / 99.25(수정 전 39.10), 전쪽 최저 Native 94.37 / WASM 94.24(2쪽, 기준 환경 글꼴 공급 차이:
//!   이 환경만 한양신명조 굵은 ASCII 를 TrueType 으로 그림. 엔진 2024 Print 대조 Native 전쪽 최저 99.90),
//!   2쪽 외 전쪽 최저 Native 98.00 / WASM 98.19. 편람 HWPX 383쪽 gate(Native) 최저 99.97, rc 0.
//!   증거: `mydocs/pr/assets/issue_10292/{native,wasm}/*_silhouette.tsv` 와 같은 폴더의 review·overlay PNG.
//! 주석 갱신: 2026-12-14 19:38 KST. 메인터너 보정 `0919eea10a`의 같은 18쪽 Print 전쪽 최저
//!   Native 99.87% · fresh WASM 99.77%. 10쪽 기호 슬롯의 한컴바탕 공급과 17쪽
//!   곱셈 기호의 원본 전진을 관계형으로 검사한다.
//!
//! 원본 `samples/issue10292/service_design_ukraine.hwp`(HWP 5.0, 18쪽, 공공 용역설계서)와 같은 원본의
//! 한/글 2020 Print `pdf/issue10292/service_design_ukraine-hancom2020.pdf`.
//! 기대값은 저장값(HWPUNIT)과 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   1쪽 표 3행 칸(세로 가운데, 높이 55168, 안 여백 141): 문단 17개
//!     문단 0 빈 줄 vpos 568(= 문단 앞 간격), 문단 1 vpos 4016, 문단 3 vpos 10912,
//!     마지막 문단 16 vpos 50288 · lh 1500
//!   → 한/글 2020 Print: 줄 간격이 저장 vpos 차이 그대로이고, 저장 내용 상자 [0, 50288+1500]
//!     가 안쪽 높이의 가운데에 놓인다(제목 줄이 수정 전 rhwp 보다 568HU 아래).
//!   14쪽: 앞 쪽을 채운 표 문단 198 다음, 표 문단 199(vpos 568 = 앞 간격 1136 중 저장분,
//!     표 바깥 위 여백 140) → 한/글 표 위 괘선 = 본문 위 + 568 + 140 HU.
//! ```
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10292/service_design_ukraine.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 18;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(7px 이상)보다 작다.
const TOLERANCE_PX: f64 = 0.5;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let core =
        DocumentCore::from_bytes(&std::fs::read(path).expect("원문 읽기")).expect("원문 열기");
    assert_eq!(
        core.page_count(),
        PRINT_PAGE_COUNT,
        "독립 Print 의 전체 쪽수"
    );
    core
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

fn body(root: &RenderNode) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
        .map(|node| node.bbox.clone())
        .expect("본문 영역")
}

#[test]
fn centered_cell_keeps_stored_steps_after_empty_first_paragraph() {
    let root = core().build_page_render_tree(0).expect("1쪽").root;
    let cell = nodes(&root)
        .into_iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::TableCell(cell) if cell.row == 2 && cell.col == 0))
        .expect("표 3행 칸");
    let lines: Vec<BoundingBox> = nodes(cell)
        .into_iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
        .map(|node| node.bbox.clone())
        .collect();
    assert_eq!(lines.len(), 17, "칸 문단 17개의 줄");
    // 저장 vpos 차이가 곧 줄 위끝 차이다.
    for (index, vpos) in [(1, 4016.0), (3, 10912.0), (16, 50288.0)] {
        let step = lines[index].y - lines[0].y;
        let expected = (vpos - 568.0) * PX_PER_HU;
        assert!(
            (step - expected).abs() <= TOLERANCE_PX,
            "문단 0→{index} 간격 {step:.2}px, 저장 vpos 차이 {expected:.2}px"
        );
    }
    // 저장 내용 상자 [0, 50288 + 1500] 가 안 여백 안쪽의 가운데에 놓인다.
    let pad = 141.0 * PX_PER_HU;
    let origin = lines[0].y - 568.0 * PX_PER_HU;
    let top_slack = origin - (cell.bbox.y + pad);
    let bottom_slack = cell.bbox.y + cell.bbox.height - pad - (origin + 51788.0 * PX_PER_HU);
    assert!(
        (top_slack - bottom_slack).abs() <= 2.0 * TOLERANCE_PX,
        "가운데 정렬 위 여유 {top_slack:.2}px, 아래 여유 {bottom_slack:.2}px"
    );
}

#[test]
fn table_after_filled_page_keeps_stored_lead() {
    let root = core().build_page_render_tree(13).expect("14쪽").root;
    let body = body(&root);
    let table = nodes(&root)
        .into_iter()
        .find(|node| matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(199)))
        .map(|node| node.bbox.clone())
        .expect("문단 199 표");
    let expected = body.y + (568.0 + 140.0) * PX_PER_HU;
    assert!(
        (table.y - expected).abs() <= TOLERANCE_PX,
        "표 위끝 {:.2}px, 본문 위 + 저장 앞 띠 + 바깥 위 여백 {expected:.2}px",
        table.y
    );
}

// 원본 17쪽의 한컴 2020 Print에서 장평을 제거하면 ×의 다음 원점까지
// 약 0.618em이다. 글꼴 선택만 바꾸어 굴림의 0.833em으로 밀리는지 검사한다.
#[test]
fn gulim_paint_keeps_the_source_multiplication_advance() {
    let mut doc = core();
    let environment = FontEnvironment::from_json(
        r#"{
            "id":"ukraine-latin-gulim-test",
            "preserveSourceMetrics":true,
            "substitutions":{},
            "trueTypeFaces":["Gulim"],
            "documentSubstitutions":[{
                "source":"한양신명조",
                "languageSlot":1,
                "fontId":1,
                "target":"Gulim",
                "query":"Gulim",
                "programId":"4b9ac63e8920ed1bae29c068025ed30493464c18ee18617887daa18e59189226"
            }],
            "documentGlyphFallbacks":[{
                "source":"한양신명조",
                "languageSlot":5,
                "fontId":0,
                "faces":["Haansoft Batang"]
            }]
        }"#,
    )
    .expect("영문 슬롯의 인쇄 글꼴 지정");
    doc.set_font_environment(Some(environment))
        .expect("영문 슬롯 환경 적용");
    // 10쪽은 같은 영문 글꼴을 써도 일곱 개의 작은 빈 원을 한컴바탕으로 인쇄한다.
    let tree = doc.build_page_render_tree(9).expect("10쪽 기호 슬롯");
    let circles: Vec<_> = nodes(&tree.root)
        .into_iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) if run.text.contains('◦') => Some(run),
            _ => None,
        })
        .collect();
    assert_eq!(circles.len(), 7);
    assert!(circles.iter().all(|run| {
        let mut families = run.style.font_family.split(',').map(str::trim);
        families.next() == Some("한양신명조") && families.any(|face| face == "Haansoft Batang")
    }));
    let trace: serde_json::Value = serde_json::from_str(
        &doc.get_font_decision_trace_native(16, r#"{"maxCharacters":2500}"#)
            .expect("17쪽 글꼴 선택과 전진"),
    )
    .expect("글꼴 판정 JSON");
    let metrics = trace["records"].as_array().expect("글자별 판정");
    let multiplication = metrics
        .iter()
        .find(|record| {
            record["source"]["paragraphIndex"] == 232 && record["source"]["character"] == "×"
        })
        .expect("17쪽 첫 계산식의 곱셈 기호");
    assert_eq!(multiplication["document"]["languageSlot"], 1);
    assert_eq!(multiplication["layoutName"]["normalizedFace"], "Gulim");
    let advance = multiplication["layoutMetric"]["finalAdvanceHwpunit"]
        .as_f64()
        .expect("곱셈 기호의 최종 전진");
    let print_advance_em = (303.515 - 293.122) / (13.0 * 96.0 / 72.0 * 0.97);
    let advance_em = advance / (1300.0 * 0.97);
    assert!(
        (advance_em - print_advance_em).abs() < 0.005,
        "굴림 공급 전진 {advance_em:.3}em, 독립 Print {print_advance_em:.3}em"
    );
}
