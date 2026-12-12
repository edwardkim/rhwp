//! 관계형·고정형 회귀. 문단 번호가 같은 셀과 본문의 그림 기준 줄 구분 (#10217).
//! 주석 갱신 일시 2026-12-12T23:24:25+09:00
//! 직전 파일 변경 커밋 2026-12-12T19:26:32+09:00 (bedce3c1591c6e2cef4115fcd0acc8f9ed8efda8)
//! 측정일: 2026-12-12 (KST, 쪽별 TSV 생성일). 측정 소스: `58bc193ce9d776950e8f5b64164ac78b3ea78b7a`.
//! 독립 한컴오피스 2020 Print PDF와 `scripts/visual_sweep.py --silhouette-only`로 비교했다.
//! 인쇄 프로필, `--compat 2022`, PDFium 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`).
//! 각 수치는 Native Skia / fresh WASM 순서이며 두 출력과 기준 PDF의 전체 쪽수가 일치한다.
//! - 대부업 광고 안내서 HWP `money` 총 11쪽, 전쪽 최저 98.78%/98.78%.
//!   2쪽 100.00%/100.00%, 4쪽 99.76%/99.72%, 5쪽 99.98%/99.97%,
//!   6쪽 98.78%/98.78%, 7쪽 99.21%/99.21%.
//! - 표·그림 발췌 HWPX `natural-91` 총 1쪽, 전쪽 최저 98.59%/98.57%.
//!   1쪽 98.59%/98.57%.
//! - 한컴 재저장 HWP `normalized-natural-91` 총 1쪽, 전쪽 최저 99.01%/98.98%.
//!   1쪽 99.01%/98.98%.
//!
//! 근거: [쪽별 수치와 PNG 해시](../../mydocs/pr/assets/planet6897-20261212/maintainer/pages.tsv),
//! [입력·독립 인쇄와 비교 조건](../../mydocs/pr/assets/planet6897-20261212/maintainer/README.md).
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

#[test]
fn stored_picture_uses_body_line_even_when_an_earlier_cell_has_the_same_line_number() {
    // 원본 순서의 표, 띠 직전 도형과 그림을 한 단에 둔다. 한컴 2020에서 다시
    // 저장한 대조본에도 같은 본문/셀 문단 번호와 그림 아래의 첫 글줄이 있다.
    let mut core = document();
    let mut doc = core.document().clone();
    let section = &mut doc.sections[0];
    let mut paragraphs = [0, 44, 91, 92, 93, 94].map(|i| section.paragraphs[i].clone());
    let mut top = 0_i32;
    for (i, para) in paragraphs.iter_mut().enumerate() {
        if i == 3 {
            let rhwp::model::control::Control::Picture(pic) = &para.controls[0] else {
                panic!("광고 그림");
            };
            top += pic.common.vertical_offset as i32 + pic.common.height as i32;
        }
        for line in &mut para.line_segs {
            line.vertical_pos = top;
            top += line.line_height + line.line_spacing;
        }
    }
    section.paragraphs = Vec::from(paragraphs);
    core.set_document(doc);
    let root = core.build_page_render_tree(0).expect("대조본 첫 쪽").root;
    let body = root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .unwrap();
    let column = body
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Column(_)))
        .unwrap();
    let table = column
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Table(_)))
        .unwrap();
    let host_line = |n: &&RenderNode| {
        matches!(&n.node_type, RenderNodeType::TextLine(l)
        if l.para_index == Some(3) && l.line_index == Some(0))
    };
    assert!(
        nodes(table).iter().any(host_line),
        "앞 표 안에 같은 번호의 첫 줄이 있어야 한다"
    );
    let host = column
        .children
        .iter()
        .find(host_line)
        .expect("본문 그림 문단의 첫 줄");
    let picture = image(column, 3);
    assert!(
        picture.y >= table.bbox.y + table.bbox.height,
        "그림은 앞 표를 가리지 않는다"
    );
    assert!(
        (picture.y + picture.height - host.bbox.y).abs() <= TOLERANCE_PX,
        "그림 아래에 본문 줄이 이어진다"
    );
}
