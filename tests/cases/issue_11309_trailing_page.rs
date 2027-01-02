//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). 한/글이 만드는 마지막 쪽의 유무와 그 쪽의 내용을 검사한다 (#11309).
//! 주석 갱신: 2027-01-01 19:16 KST (새 파일)
//! 측정: 2027-01-01, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - research-application: 전체 3쪽. 1쪽 99.85/99.69, 2쪽 99.96/99.94, 3쪽 100.00/100.00. 최저 99.85/99.69.
//! - research-application-row-200: 전체 3쪽. 1쪽 99.85/99.69, 2쪽 99.88/99.76, 3쪽 100.00/100.00. 최저 99.85/99.69.
//! - research-application-row-300: 전체 2쪽. 1쪽 99.85/99.69, 2쪽 99.88/99.76. 최저 99.85/99.69.
//! - inspection-approval: 전체 3쪽. 1쪽 100.00/99.06, 2쪽 100.00/99.88, 3쪽 100.00/100.00. 최저 100.00/99.06.
//! - inspection-picture-44070: 전체 2쪽. 1쪽 100.00/99.06, 2쪽 100.00/99.88. 최저 100.00/99.06.
//! - inspection-picture-44090: 전체 3쪽. 1쪽 100.00/99.06, 2쪽 100.00/99.88, 3쪽 100.00/100.00. 최저 100.00/99.06.
//! - inspection-line-3000-picture-42200: 전체 2쪽. 1쪽 100.00/99.06, 2쪽 100.00/99.88. 최저 100.00/99.06.
//! - inspection-line-3000-picture-42400: 전체 3쪽. 1쪽 100.00/99.06, 2쪽 100.00/99.88, 3쪽 100.00/100.00. 최저 100.00/99.06.
//! - inspection-table-offset-2000: 전체 2쪽. 1쪽 100.00/99.06, 2쪽 100.00/99.89. 최저 100.00/99.06.
//!
//! 증거: `mydocs/pr/assets/issue_11309/`
//! 원본은 `research-application.hwp`와 `inspection-approval.hwpx`이고, 나머지는 경계를 재려고
//! 한 값만 바꾼 견본이다. 기준 PDF는 모두 `pdf/issue11309/`의 한/글 2020 Print다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11309")
        .join(name);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), pages, "{name}: 한/글 2020 Print 쪽수");
    core
}

fn walk<'a>(node: &'a RenderNode, visit: &mut impl FnMut(&'a RenderNode)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// 쪽의 표 상자와, 빈칸을 뺀 글.
fn page(core: &DocumentCore, number: u32) -> (Vec<BoundingBox>, String) {
    let root = core.build_page_render_tree(number - 1).expect("조판").root;
    let (mut tables, mut text) = (Vec::new(), String::new());
    walk(&root, &mut |node| match &node.node_type {
        RenderNodeType::Table(_) => tables.push(node.bbox),
        RenderNodeType::TextRun(run) => {
            text.extend(run.text.chars().filter(|c| !c.is_whitespace()))
        }
        _ => {}
    });
    (tables, text)
}

fn near(actual: f64, printed: f64, what: &str) {
    assert!(
        (actual - printed).abs() <= 2.0,
        "{what}: {actual:.1} (인쇄본 {printed:.1})"
    );
}

/// 쪽 바닥에서 잘린 끝 행의 남은 빈 띠는 다음 쪽 맨 위에 이어 그린다.
#[test]
fn issue_11309_last_row_blank_band_opens_the_next_page() {
    let core = open("research-application.hwp", 3);
    let (body, text) = page(&core, 2);
    near(body[0].y, 115.2, "2쪽 표 위끝");
    near(body[0].y + body[0].height, 1005.0, "2쪽 표 아래끝");
    assert_eq!(text.matches("선정심의결과").count(), 1);
    let (band, text) = page(&core, 3);
    assert_eq!(band.len(), 1, "3쪽에는 같은 표의 남은 띠만 있다");
    near(band[0].y, 115.2, "3쪽 띠 위끝");
    near(band[0].y + band[0].height, 135.4, "3쪽 띠 아래끝");
    assert_eq!(text, "", "앞 쪽의 글을 되풀이하지 않는다");
}

/// 남은 띠가 한 줄 크기(1282HU)를 넘을 때만 다음 쪽으로 이어진다.
#[test]
fn issue_11309_last_row_blank_band_boundary() {
    let core = open("research-application-row-200.hwp", 3);
    let (band, _) = page(&core, 3);
    near(band[0].height, 17.5, "1310HU 띠");
    let core = open("research-application-row-300.hwp", 2);
    assert_eq!(page(&core, 2).1.matches("선정심의결과").count(), 1);
}

/// 넘친 그림이 쪽 아래 고정 표 위에 들지 않으면 그림만 한 쪽 더 넘어간다.
#[test]
fn issue_11309_picture_yields_to_the_bottom_fixed_table() {
    let core = open("inspection-approval.hwpx", 3);
    let (tables, text) = page(&core, 2);
    assert!(!tables.is_empty(), "쪽 아래 고정 표는 2쪽에 남는다");
    assert!(text.contains("협조자"));
    let (tables, text) = page(&core, 3);
    assert!(
        tables.is_empty() && text.is_empty(),
        "3쪽은 빈 그림만 갖는다"
    );
    assert!(
        page(&core, 1).1.contains("예산과목"),
        "그림의 문단은 1쪽에 남는다"
    );
}

/// 표 위 공간에서 표 앵커 줄의 높이를 뺀 값이 경계다. 세로 오프셋이 있는 표는 그림을 넘기지 않는다.
#[test]
fn issue_11309_room_above_the_bottom_fixed_table() {
    open("inspection-picture-44070.hwpx", 2);
    open("inspection-picture-44090.hwpx", 3);
    open("inspection-line-3000-picture-42200.hwpx", 2);
    open("inspection-line-3000-picture-42400.hwpx", 3);
    open("inspection-table-offset-2000.hwpx", 2);
}
