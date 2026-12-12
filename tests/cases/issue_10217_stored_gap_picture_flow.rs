//! 관계형 — [#10217] 저장 gap 안 문단 기준 자리차지 그림: 상자 바닥 = 배치된 host 줄, 흐름 끝 = 그 줄.
//! 주석 갱신: 2026-12-12 00:27 KST (새 파일, 직전 파일 변경 커밋 없음)
//! 측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only` raw 실루엣(`silhouette_raw_match_percent`), 96 DPI.
//! 대상 쪽 Native / fresh WASM: 5쪽 99.96 / 99.97, 6쪽 98.32 / 98.41, 7쪽 98.78 / 98.85
//! (수정 전 Native 87.92·76.90·83.10).
//! 전체 11쪽(독립 Print 11쪽과 같음), 전쪽 최저 Native 96.02 · fresh WASM 96.12 (2쪽).
//! 2·4쪽(Native 96.02·96.90, WASM 96.12·97.03)은 수정 전후 같은 값이며 한양신명조·휴먼고딕(HFT,
//! 한컴 Print 는 Type3) 미공급 글꼴 차이만 남아 글꼴 예외 증거로 제출한다(괘선·줄 시작 일치).
//! 증거: `mydocs/pr/assets/issue_10217/` 의 Native·fresh WASM TSV 와 대표 review·overlay PNG.
//!
//! 원본 `samples/issue10217/moneylending_ad_guide_2007.hwp`(HWP 5.0, 11쪽)와
//! 같은 원본의 한/글 2020 Print `pdf/issue10217/moneylending_ad_guide_2007-hancom2020.pdf`.
//! 기대값은 저장 사다리(HWPUNIT)와 한/글 출력의 관계에서 정하며 구현의 계산값을 빌리지 않는다.
//!
//! ```text
//!   세 그림 모두 TopAndBottom · 세로 기준 문단 · 오프셋 > 0, host 첫 줄은 그림 띠 아래(#1079 경로).
//!   7쪽 문단 92  앞 문단 끝 38956 + 오프셋 75 + 그림 9180 = 줄 vpos 48211
//!         → 그림 바닥 = host 줄 윗변, 그림은 앞 「<광고 例>」 줄 아래(수정 전 145px 위로 겹침)
//!   5쪽 문단 56→57  줄 42831 → 45083 (오프셋 375)   6쪽 문단 76→77  줄 51138 → 52638 (오프셋 1425)
//!         → 다음 문단 줄 − 그림 바닥(= host 줄 윗변) = 저장 줄 간격 (수정 전 오프셋만큼 더 큼)
//! ```
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10217/moneylending_ad_guide_2007.hwp";
/// 독립 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 11;
const PX_PER_HU: f64 = 96.0 / 7200.0;
/// 부동소수 오차보다 크고 결함 크기(5px 이상)보다 작다.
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

fn first_line(root: &RenderNode, para: usize) -> BoundingBox {
    nodes(root)
        .into_iter()
        .find(|node| {
            matches!(&node.node_type, RenderNodeType::TextLine(line)
                if line.para_index == Some(para) && line.line_index == Some(0))
        })
        .unwrap_or_else(|| panic!("문단 {para} 첫 줄"))
        .bbox
        .clone()
}

#[test]
fn picture_in_stored_gap_rests_on_its_host_line() {
    let root = document().build_page_render_tree(6).expect("7쪽").root;
    let picture = image(&root, 92);
    let host_line = first_line(&root, 92);
    let caption_line = first_line(&root, 90);
    // 저장 줄 48211 = 문단 원점 38956 + 오프셋 75 + 그림 9180: 그림 바닥이 host 줄 윗변에 닿는다.
    assert!(
        (picture.y + picture.height - host_line.y).abs() <= TOLERANCE_PX,
        "그림 바닥 {:.2} ≠ host 줄 윗변 {:.2}",
        picture.y + picture.height,
        host_line.y
    );
    // 그림은 앞 「<광고 例>」 줄 아래에 놓이고 그 줄을 덮지 않는다.
    assert!(
        picture.y >= caption_line.y + caption_line.height,
        "그림 위 {:.2} 가 앞 줄 끝 {:.2} 보다 위(본문을 덮음)",
        picture.y,
        caption_line.y + caption_line.height
    );
}

#[test]
fn paragraph_after_offset_picture_follows_stored_ladder() {
    let core = document();
    // (쪽 인덱스, host 문단, host 줄 vpos, 다음 문단, 다음 줄 vpos)
    for (page, host, host_vpos, next, next_vpos) in [
        (4_u32, 56_usize, 42831_i32, 57_usize, 45083_i32),
        (5, 76, 51138, 77, 52638),
    ] {
        let root = core.build_page_render_tree(page).expect("쪽").root;
        let picture = image(&root, host);
        let next_line = first_line(&root, next);
        let host_line_top = picture.y + picture.height;
        let expected = f64::from(next_vpos - host_vpos) * PX_PER_HU;
        let actual = next_line.y - host_line_top;
        assert!(
            (actual - expected).abs() <= TOLERANCE_PX,
            "{}쪽 문단 {next} 줄이 host 줄 윗변에서 {actual:.2}px (저장 간격 {expected:.2}px)",
            page + 1
        );
    }
}
