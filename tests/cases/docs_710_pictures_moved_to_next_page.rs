//! 관계형·고정형. 문서 #710·#608에서 쪽 아래를 넘는 문단 기준 그림의 쪽 소속과 그 뒤 본문의 시작 쪽, 문서 #564에서 그림 띠 아래로 밀린 글자처럼 취급 그림을 검사한다. 전체 쪽수는 한글 인쇄본의 고정형이고, 나머지는 원본 저장 줄·개체 크기에서 계산한 관계다.
//! 주석 갱신 2027-01-01 18:23 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #710 `burial-clothing-survey.hwp` 135쪽: 전쪽 최저 Native 98.31%(78쪽)·fresh WASM 99.51%(103쪽); 111쪽 99.85·100.00, 112쪽 99.56·99.68, 113쪽 99.91·100.00, 116쪽 99.91·99.99, 117쪽 99.89·100.00, 122쪽 99.97·100.00, 123쪽 99.91·100.00.
//! 문서 #608 `study-in-korea-system-report.hwp` 91쪽: 전쪽 최저 Native 98.35%(73쪽)·fresh WASM 98.31%(73쪽); 9쪽 100.00·100.00, 10쪽 100.00·100.00, 15쪽 100.00·100.00, 24쪽 100.00·100.00, 45쪽 99.69·99.76, 46쪽 99.89·99.91, 73쪽 98.35·98.31.
//! 문서 #564 `oecd-older-worker-employment.hwp` 346쪽: 전쪽 최저 Native 98.09%(218쪽)·fresh WASM 98.13%(218쪽); 74쪽 100.00·100.00, 110쪽 100.00·100.00, 118쪽 99.84·99.87, 122쪽 100.00·100.00, 178쪽 98.46·98.50.
//! 증거: mydocs/pr/assets/issue_710_moved_pictures/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const CLOTHING: &str = "samples/docs710/burial-clothing-survey.hwp";
const STUDY: &str = "samples/docs608/study-in-korea-system-report.hwp";
const EMPLOYMENT: &str = "samples/docs564/oecd-older-worker-employment.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn collect(node: &RenderNode, found: &mut Vec<(RenderNodeType, BoundingBox)>) {
    found.push((node.node_type.clone(), node.bbox));
    for child in &node.children {
        collect(child, found);
    }
}

fn nodes(core: &DocumentCore, number: u32) -> Vec<(RenderNodeType, BoundingBox)> {
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

fn body(found: &[(RenderNodeType, BoundingBox)]) -> BoundingBox {
    found
        .iter()
        .find(|(kind, _)| matches!(kind, RenderNodeType::Body { .. }))
        .expect("본문")
        .1
}

/// 쪽에 그린 그림의 (문단, 컨트롤, 상자).
fn pictures(found: &[(RenderNodeType, BoundingBox)]) -> Vec<(usize, usize, BoundingBox)> {
    found
        .iter()
        .filter_map(|(kind, bbox)| match kind {
            RenderNodeType::Image(image) => Some((image.para_index?, image.control_index?, *bbox)),
            _ => None,
        })
        .collect()
}

fn picture_of(found: &[(RenderNodeType, BoundingBox)], para: usize) -> Option<BoundingBox> {
    pictures(found)
        .into_iter()
        .find(|(owner, _, _)| *owner == para)
        .map(|(_, _, bbox)| bbox)
}

fn text_top(found: &[(RenderNodeType, BoundingBox)], text: &str) -> Option<f64> {
    found.iter().find_map(|(kind, bbox)| match kind {
        RenderNodeType::TextRun(run) if run.text.contains(text) => Some(bbox.y),
        _ => None,
    })
}

/// 아래 캡션·여백까지 더한 그림 상자가 본문 아래를 넘으면 그림만 다음 쪽 맨 위로 간다.
#[test]
fn docs_710_overflowing_side_picture_opens_the_next_page() {
    let core = open(CLOTHING, 135);
    for (page, para) in [(112, 2879), (113, 2897)] {
        let before = nodes(&core, page - 1);
        assert!(
            picture_of(&before, para).is_none(),
            "{} 쪽에 문단 {para} 그림이 남음",
            page - 1
        );
        let found = nodes(&core, page);
        let picture = picture_of(&found, para).unwrap_or_else(|| panic!("{page} 쪽 {para}"));
        let top = body(&found).y;
        assert!(
            (picture.y - top).abs() < 1.0,
            "{page} 쪽: {} ≠ {top}",
            picture.y
        );
    }
    for (page, para) in [(117, 3022), (123, 3182)] {
        assert!(picture_of(&nodes(&core, page - 1), para).is_none());
        let found = nodes(&core, page);
        let picture = picture_of(&found, para).unwrap_or_else(|| panic!("{page} 쪽 {para}"));
        let area = body(&found);
        assert!(picture.y >= area.y && picture.y + picture.height <= area.y + area.height);
    }
}

/// 오른쪽 어울림 그림: 기준 쪽 줄은 모두 전폭이고 다음 쪽 첫 줄이 그림 왼쪽에서 끝난다.
#[test]
fn docs_608_right_picture_sits_beside_the_next_page_opening_lines() {
    let core = open(STUDY, 91);
    assert!(picture_of(&nodes(&core, 7), 94).is_none());
    let found = nodes(&core, 8);
    let picture = picture_of(&found, 94).expect("문단 94 그림");
    let line = text_top(&found, "이루어지고 있지 않은 것이다.").expect("이어진 줄");
    let top = body(&found).y;
    assert!((picture.y - top).abs() < 1.0 && (line - top).abs() < 1.0);
    // 이 쪽 첫 줄의 글은 그림 왼쪽에서 끝난다.
    for (kind, bbox) in &found {
        if let RenderNodeType::TextRun(run) = kind {
            if bbox.y < picture.y + picture.height && run.text.contains("이루어지고") {
                assert!(bbox.x + bbox.width <= picture.x);
            }
        }
    }
}

/// 다음 쪽으로 넘긴 그림 뒤 문단이 쪽 나누기면 그림이 한 쪽을 혼자 쓴다.
#[test]
fn docs_608_moved_picture_keeps_a_page_before_the_forced_break() {
    let core = open(STUDY, 91);
    let alone = nodes(&core, 11);
    let owners: Vec<_> = pictures(&alone).iter().map(|(para, _, _)| *para).collect();
    assert_eq!(owners, [131]);
    assert!(text_top(&alone, "장 목표 서비스 모델").is_none());
    let next = nodes(&core, 12);
    let heading = text_top(&next, "장 목표 서비스 모델").expect("2장 제목");
    assert!((heading - body(&next).y).abs() < 1.0);
    let next = nodes(&core, 20);
    let heading = text_top(&next, "장 시스템 구비 요건").expect("3장 제목");
    assert!((heading - body(&next).y).abs() < 1.0);
}

/// 저장 되감김으로 나뉜 문단은 되감긴 줄에서 다음 쪽을 열고, 줄 폭을 다 채운 그림은 그 줄 아래에 놓인다.
#[test]
fn docs_608_reset_lines_open_the_next_page_above_the_picture() {
    let core = open(STUDY, 91);
    let found = nodes(&core, 24);
    let top = body(&found).y;
    let line = text_top(&found, "이를 적정한 하부 시스템으로").expect("이어진 줄");
    assert!((line - top).abs() < 1.0);
    let picture = picture_of(&found, 254).expect("문단 254 그림");
    // 이 쪽을 연 두 줄(0..1600HU)의 줄 상자 끝 3200HU 아래에 그림이 있다.
    assert!(
        (picture.y - (top + 3200.0 * HU)).abs() < 1.0,
        "{}",
        picture.y
    );

    // 문단 111 그림은 이어진 줄에 앵커되고 줄 폭(47056HU)을 다 채운다.
    let found = nodes(&core, 9);
    let picture = picture_of(&found, 111).expect("문단 111 그림");
    let last_line_above = found
        .iter()
        .filter(|(kind, bbox)| {
            matches!(kind, RenderNodeType::TextLine(_)) && bbox.y < picture.y && bbox.y > 100.0
        })
        .map(|(_, bbox)| bbox.y + bbox.height)
        .fold(0.0, f64::max);
    assert!(last_line_above > body(&found).y && last_line_above <= picture.y + 1.0);
}

/// 저장 줄이 vpos 0 으로 시작한 표 뒤 문단이 이 쪽에 들어가지 않으면 다음 쪽 맨 위에서 시작한다.
#[test]
fn docs_608_paragraph_after_page_filling_line_opens_the_next_page() {
    let core = open(STUDY, 91);
    assert!(text_top(&nodes(&core, 45), "기타 장비").is_none());
    let found = nodes(&core, 46);
    let top = text_top(&found, "기타 장비").expect("기타 장비");
    assert!((top - body(&found).y).abs() < 1.0);
}

/// 칸 첫 문단의 자리차지 그림(높이 45070HU)이 첫 줄을 밀면 그 줄의 글자처럼 취급 그림은 띠 아래에 놓이고,
/// 칸 높이는 띠 + 줄 높이 1767HU + 안 여백 141HU × 2 다.
#[test]
fn docs_564_inline_picture_sits_below_the_block_picture_of_its_cell() {
    let core = open(EMPLOYMENT, 346);
    let found = nodes(&core, 118);
    let owned = pictures(&found);
    let chart = owned.iter().find(|item| item.1 == 0).expect("차트").2;
    let legend = owned.iter().find(|item| item.1 == 1).expect("범례").2;
    let cell = found
        .iter()
        .find(|(kind, bbox)| {
            matches!(kind, RenderNodeType::TableCell(_)) && bbox.y <= chart.y && bbox.height > 400.0
        })
        .expect("칸")
        .1;
    assert!((cell.height - (45070 + 1767 + 282) as f64 * HU).abs() < 0.5);
    assert!((legend.y - (chart.y + 45070.0 * HU)).abs() < 0.5);
    assert!(legend.y + legend.height <= cell.y + cell.height);
}

/// 높이가 음수로 저장된 안쪽 표의 셋째 행은 줄 높이 1070HU + 안 여백 141HU × 2 로 잡힌다.
#[test]
fn docs_564_negative_stored_cell_height_uses_its_line_and_margins() {
    let core = open(EMPLOYMENT, 346);
    let found = nodes(&core, 178);
    let row: Vec<_> = found
        .iter()
        .filter_map(|(kind, bbox)| match kind {
            RenderNodeType::TableCell(cell) if cell.row == 2 => Some(*bbox),
            _ => None,
        })
        .collect();
    assert_eq!(row.len(), 6);
    for cell in &row {
        assert!(
            (cell.height - (1070 + 282) as f64 * HU).abs() < 0.1,
            "{}",
            cell.height
        );
    }
}
