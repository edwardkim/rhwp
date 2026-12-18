//! 관계형. 표 칸 안 쪽 번호 위치(#10455), 인쇄에서 빠지는 EPS(#10456), 글자처럼 취급 그림의
//! 칸 기준 상대 크기(#10460)를 한컴 2020 Print 출력의 쪽 번호 문자열·그림 유무·가운데 정렬 관계로 검사한다.
//! 주석 갱신: 2026-12-17 21:30 KST(Asia/Seoul). 측정: 2026-12-17, `scripts/visual_sweep.py --silhouette-only --dpi 96`
//! 의 `silhouette_raw_match_percent`, 기준은 한컴 2020 Print PDF(`pdf/issue10455/`), 글꼴은 KoPub·한/글 글꼴 공급.
//! - `cheonan-waste-plan-p1-22.hwp`(24쪽, 시험은 전 쪽): Native 최저 94.28(9쪽)·WASM 최저 94.20(9쪽).
//!   98 미만은 목차 6~18쪽(한컴 PDF 의 겹쳐 찍힌 쪽 숫자)과 24쪽(발췌 잔여 쪽, 꼬리말 표 첫 행 높이)으로
//!   수정 전 devel 에도 있던 차이다. 로마 숫자가 빠진 19~24쪽은 Native 100.00·100.00·100.00·99.86·99.75·96.36,
//!   WASM 100.00·100.00·100.00·99.87·99.75·96.65. 24쪽은 수정 전 Native 97.73 에서 내렸는데, 지운 로마 숫자가
//!   한컴의 아라비아 쪽 번호 자리와 겹쳐 우연히 맞던 픽셀이 빠진 몫이고 남은 차이는 꼬리말 표 첫 행 높이(약 2.9px)다.
//! - `cheonan-waste-plan-p110.hwp`(3쪽, 시험은 1쪽 EPS): 1쪽 Native 100.00·WASM 100.00, 두 경로 최저 99.82.
//! - `cheonan-waste-plan-p177.hwp`(3쪽, 시험은 1쪽 칸 안 그림): 1쪽 Native 100.00·WASM 100.00, 두 경로 최저 99.82.
//!
//! 증거: `mydocs/pr/assets/issue_10455/`(문서별 native·wasm `*_silhouette.tsv`, 대표 PNG).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::{
    paint::RenderProfile,
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn load(name: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10455")
        .join(name);
    let bytes = std::fs::read(&path).expect("#10455 재현물");
    DocumentCore::from_bytes(&bytes).unwrap()
}

fn collect<'a>(
    node: &'a RenderNode,
    pick: &dyn Fn(&RenderNode) -> bool,
    out: &mut Vec<&'a RenderNode>,
) {
    if pick(node) {
        out.push(node);
    }
    for child in &node.children {
        collect(child, pick, out);
    }
}

/// 본문·머리말 밖에 그린 글자(꼬리말·쪽 번호)를 왼쪽부터 이은 문자열.
fn outside_body_text(core: &DocumentCore, page: u32) -> String {
    fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
        match node.node_type {
            RenderNodeType::Body { .. } | RenderNodeType::Header => return,
            RenderNodeType::TextRun(_) => out.push(node),
            _ => {}
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let tree = core.build_page_render_tree(page).unwrap();
    let mut runs = Vec::new();
    walk(&tree.root, &mut runs);
    runs.sort_by(|a, b| a.bbox.x.total_cmp(&b.bbox.x));
    runs.iter()
        .map(|node| match &node.node_type {
            RenderNodeType::TextRun(run) => run.display_or_text(),
            _ => "",
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn cell_page_number_position_none_stops_roman_numbers() {
    // pdf/issue10455/cheonan-waste-plan-p1-22-hancom2020.pdf 쪽마다 본문 밖 글자.
    // 20쪽 장 표지 표 칸 안의 `쪽 번호 위치: 없음`부터 로마 숫자가 사라진다.
    let hancom = [
        "", "", "", "", "- I -", "- II -", "- III -", "- IV -", "- V -", "- VI -", "- VII -",
        "- VIII -", "- IX -", "- X -", "- XI -", "- XII -", "- XIII -", "- XIV -", "", "", "", "3",
        "4", "5",
    ];
    let core = load("cheonan-waste-plan-p1-22.hwp");
    assert_eq!(core.page_count() as usize, hancom.len());
    for (page, expected) in hancom.iter().enumerate() {
        let actual = outside_body_text(&core, page as u32);
        assert_eq!(&actual, expected, "{}쪽 본문 밖 글자", page + 1);
    }
}

fn image_ops(core: &DocumentCore, page: u32, profile: RenderProfile) -> usize {
    let json = core
        .get_page_layer_tree_with_profile_native(page, profile)
        .unwrap();
    json.matches("\"type\":\"image\"").count()
}

#[test]
fn print_omits_dos_eps_but_screen_keeps_it() {
    // 한컴 2020 Print 는 110쪽 <그림 4-5> DOS EPS(CorelDRAW 9, TIFF 프리뷰) 자리를 비운다.
    // 편집 화면은 #4062 의 프리뷰 변환을 그대로 쓴다.
    let core = load("cheonan-waste-plan-p110.hwp");
    let screen = image_ops(&core, 0, RenderProfile::Screen);
    let print = image_ops(&core, 0, RenderProfile::Print);
    assert!(screen >= 1, "화면은 EPS 프리뷰를 그린다");
    assert_eq!(print + 1, screen, "인쇄는 EPS 한 개만 뺀다");
}

#[test]
fn paper_relative_tac_picture_in_cell_is_sized_by_the_cell() {
    // 177쪽 1×1 표 칸 안 가운데 정렬 문단의 글자처럼 취급 그림. 폭 기준은 종이(76.85%)다.
    // 한/글은 칸 안에서 종이를 칸의 선언 폭(44501HU)으로 잰다: 76.85% = 34199HU(455.8px).
    // 종이 폭(59528HU)으로 재면 609.9px 로 칸보다 넓어져 그림이 칸 왼쪽에 붙는다.
    let core = load("cheonan-waste-plan-p177.hwp");
    let tree = core.build_page_render_tree(0).unwrap();
    let mut images = Vec::new();
    collect(
        &tree.root,
        &|node| matches!(node.node_type, RenderNodeType::Image(_)),
        &mut images,
    );
    let mut cells = Vec::new();
    collect(
        &tree.root,
        &|node| matches!(node.node_type, RenderNodeType::TableCell(_)),
        &mut cells,
    );
    let image = images
        .iter()
        .max_by(|a, b| a.bbox.width.total_cmp(&b.bbox.width))
        .expect("그림")
        .bbox
        .clone();
    let cell = cells
        .iter()
        .find(|cell| {
            cell.bbox.x <= image.x
                && image.x + image.width <= cell.bbox.x + cell.bbox.width
                && cell.bbox.y <= image.y
                && image.y + image.height <= cell.bbox.y + cell.bbox.height
        })
        .expect("그림을 담은 칸")
        .bbox
        .clone();
    let cell_relative_width = 44501.0 * 0.7685 * 96.0 / 7200.0;
    assert!(
        (image.width - cell_relative_width).abs() < 1.0,
        "그림 폭은 칸 선언 폭의 76.85%: {image:?}"
    );
    let left = image.x - cell.x;
    let right = cell.x + cell.width - (image.x + image.width);
    assert!(
        (left - right).abs() < 2.0,
        "그림은 칸 안 가운데: 왼쪽 {left:.1}, 오른쪽 {right:.1}"
    );
}
