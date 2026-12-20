//! 관계형 — [#10204] TAC 형제 뒤 자리차지 표·저장 줄 공유 TAC 표·가운데 정렬 그림 줄 네 경로.
//! 주석 갱신: 2026-12-11 18:23 KST (새 파일, 직전 파일 변경 커밋 없음)
//! 측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only` raw 실루엣(`silhouette_raw_match_percent`), 96 DPI.
//! 대상 쪽 Native / fresh WASM: 41쪽 100.00 / 99.98, 54쪽 100.00 / 99.98, 72쪽 100.00 / 99.98,
//! 86쪽 99.10 / 99.08, 90쪽 99.99 / 99.97 (수정 전 Native 92.08·90.79·78.15·95.67·79.79).
//! 전체 91쪽(독립 Print 91쪽과 같음), 전쪽 최저 Native 99.10 · fresh WASM 99.08 (모두 86쪽).
//! 증거: `mydocs/pr/assets/issue_10204/` 의 Native·fresh WASM TSV 와 대표 review·overlay PNG.
//!
//! 원본 `samples/issue10204/special_education_statistics_guide_2026.hwpx`(한/글 2022 저장, 91쪽)와
//! 같은 원본의 한/글 2020 Print `pdf/issue10204/special_education_statistics_guide_2026-hancom2020.pdf`.
//! 기대값은 저장값(HWPUNIT)과 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   72쪽  문단 1022  TAC 제목 표(바깥 위 여백 141) + 문단 기준 자리차지 표(세로 오프셋 2286)
//!         저장 사다리: host vpos 2400 + 2286 + 표 36102 = 다음 문단 vpos 40788
//!         → 자리차지 표 위 = 문단 위 + 2286HU. TAC 줄 끝으로 밀지 않는다.
//!   41·54쪽  TAC 표(47007+여백 282) 와 `.....` 를 한/글 저장 줄(bit 31 없음) 하나가 함께 담음
//!         → 점은 표와 같은 줄, 표 오른쪽에 놓이고 오른쪽 정렬 줄 끝을 넘지 않는다.
//!   86쪽  문단 세로 정렬 가운데(표 44), 저장 줄 bl = th/2 인 그림 줄
//!         → 글자 상자(기준선 − 0.35em 가 중심)가 그림 상자 중심에 놓인다.
//!   90쪽  가운데 정렬 TAC 그림 + 말미 공백 6칸(저장 줄의 중간 줄)
//!         → 그림 뒤 공백을 빼고 가운데 정렬: 그림 중심 = 본문 중심.
//! ```
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10204/special_education_statistics_guide_2026.hwpx";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 91;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(5px 이상)보다 훨씬 작다.
const TOLERANCE_PX: f64 = 0.5;

fn document() -> DocumentCore {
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
        .expect("본문 영역")
        .bbox
        .clone()
}

fn table(root: &RenderNode, para: usize, control: usize) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(table)
                if table.para_index == Some(para) && table.control_index == Some(control))
        })
        .unwrap_or_else(|| panic!("문단 {para} 개체 {control} 표"))
        .bbox
        .clone()
}

fn image(root: &RenderNode, para: usize) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::Image(image)
                if image.para_index == Some(para))
        })
        .unwrap_or_else(|| panic!("문단 {para} 그림"))
        .bbox
        .clone()
}

#[test]
fn para_float_table_after_tac_sibling_keeps_its_paragraph_offset() {
    let root = document().build_page_render_tree(71).expect("72쪽").root;
    let title = table(&root, 1022, 1);
    let float = table(&root, 1022, 0);
    // TAC 제목 표 위 = 문단 위 + 바깥 위 여백 141HU. 자리차지 표 위 = 문단 위 + 세로 오프셋 2286HU.
    let expected = title.y + f64::from(2286 - 141) * PX_PER_HU;
    assert!(
        (float.y - expected).abs() <= TOLERANCE_PX,
        "자리차지 표 위 {:.2} ≠ 문단 위+오프셋 {:.2} (TAC 줄 끝으로 밀림)",
        float.y,
        expected
    );
    // 표는 TAC 제목 표 아래에 놓이고 둘은 겹치지 않는다.
    assert!(
        float.y >= title.y + title.height,
        "자리차지 표가 제목 표와 겹침"
    );
}

#[test]
fn stored_line_shared_by_tac_table_and_text_stays_one_line() {
    let core = document();
    for page in [40_u32, 53] {
        let root = core.build_page_render_tree(page).expect("쪽").root;
        let area = body(&root);
        let all = nodes(&root);
        let (para, dots) = all
            .iter()
            .find_map(|node| match &node.node_type {
                RenderNodeType::TextRun(run) if run.text == "....." => {
                    Some((run.para_index.expect("문단"), node.bbox.clone()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{}쪽 점 글자", page + 1));
        let host = table(&root, para, 0);
        assert!(
            dots.y + dots.height <= host.y + host.height + TOLERANCE_PX
                && dots.y >= host.y - 2.0 - dots.height,
            "{}쪽 점이 표 줄이 아니라 아래 줄에 놓임: 점 {:.1}..{:.1}, 표 {:.1}..{:.1}",
            page + 1,
            dots.y,
            dots.y + dots.height,
            host.y,
            host.y + host.height
        );
        assert!(
            dots.x >= host.x + host.width - TOLERANCE_PX,
            "{}쪽 점이 표 오른쪽이 아님",
            page + 1
        );
        assert!(
            dots.x + dots.width <= area.x + area.width + TOLERANCE_PX,
            "{}쪽 점이 오른쪽 정렬 줄 끝을 넘음",
            page + 1
        );
    }
}

#[test]
fn centered_picture_line_text_box_sits_on_picture_center() {
    let root = document().build_page_render_tree(85).expect("86쪽").root;
    let picture = image(&root, 1216);
    let run = nodes(&root)
        .into_iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run.para_index == Some(1216) && run.text.contains("버튼을") =>
            {
                Some((node.bbox.y + run.baseline, run.style.font_size))
            }
            _ => None,
        })
        .expect("그림 뒤 글자");
    let (baseline, font_size) = run;
    let text_center = baseline - font_size * 0.35;
    let picture_center = picture.y + picture.height / 2.0;
    assert!(
        (text_center - picture_center).abs() <= TOLERANCE_PX,
        "글자 상자 중심 {text_center:.2} ≠ 그림 중심 {picture_center:.2}"
    );
}

#[test]
fn centered_picture_line_excludes_spaces_after_the_picture() {
    let root = document().build_page_render_tree(89).expect("90쪽").root;
    let area = body(&root);
    let picture = image(&root, 1271);
    let picture_center = picture.x + picture.width / 2.0;
    let body_center = area.x + area.width / 2.0;
    assert!(
        (picture_center - body_center).abs() <= TOLERANCE_PX,
        "그림 중심 {picture_center:.2} ≠ 본문 중심 {body_center:.2} (말미 공백을 폭에 넣음)"
    );
}
