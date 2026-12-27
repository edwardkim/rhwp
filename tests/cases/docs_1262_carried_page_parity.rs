//! 관계형·고정형. 문서 #1262의 홀수 쪽 시작 번호·머리말과 각주 줄 넘김을 검사한다.
//! 주석 갱신 2026-12-26T15:58:04+09:00.
//! 고정형은 한글 2020 인쇄본에 찍힌 쪽 번호 8개이고, 머리말의 홀짝과 각주의 쪽 소속·순서·중복은 관계형이다. 화면의 절대 좌표는 고정하지 않는다.
//! 측정 2026-12-26, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! police_gender_equality_plan.hwp: 전체 264쪽(한글 2020·2024 인쇄본과 같음).
//!   107·108·243·244쪽 Native 100.00·100.00·100.00·100.00 / fresh WASM 100.00·100.00·100.00·100.00, 전쪽 최저 99.23 / 99.23(218쪽).
//! 증거: mydocs/pr/assets/issue_1262_carried_page_parity/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs1262/police_gender_equality_plan.hwp";

/// 한/글 2020 Print 에 찍힌 쪽 번호. (쪽 순번, 번호)
const HANCOM_NUMBERS: [(u32, u64); 8] = [
    (220, 200),
    (241, 221),
    (242, 222),
    // 홀수 쪽으로 시작하는 「참고문헌」. 앞 구역에서 이어 온 번호가 이미 홀수다.
    (243, 223),
    (244, 224),
    (246, 226),
    (247, 227),
    (262, 242),
];

fn core() -> &'static DocumentCore {
    // `DocumentCore` 는 스레드 사이에 공유할 수 없어 스레드마다 한 번만 연다.
    thread_local! {
        static CORE: &'static DocumentCore = {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
            let bytes = std::fs::read(path).expect(SAMPLE);
            Box::leak(Box::new(DocumentCore::from_bytes(&bytes).expect("문서 로드")))
        };
    }
    CORE.with(|core| *core)
}

fn page_number(page: u32) -> u64 {
    let info: serde_json::Value =
        serde_json::from_str(&core().get_page_info_native(page - 1).expect("쪽 정보")).unwrap();
    info["pageNumber"].as_u64().expect("쪽 번호")
}

/// `area` 안에 그린 글을 공백 없이 모은다.
fn painted(page: u32, area: fn(&RenderNodeType) -> bool) -> String {
    fn walk(node: &RenderNode, area: fn(&RenderNodeType) -> bool, inside: bool, out: &mut String) {
        let inside = inside || area(&node.node_type);
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if inside {
                out.push_str(run.display_or_text());
            }
        }
        for child in &node.children {
            walk(child, area, inside, out);
        }
    }
    let tree = core().build_page_render_tree(page - 1).expect("쪽");
    let mut out = String::new();
    walk(&tree.root, area, false, &mut out);
    out.retain(|c| !c.is_whitespace());
    out
}

fn header(page: u32) -> String {
    painted(page, |node| matches!(node, RenderNodeType::Header))
}

fn footnotes(page: u32) -> String {
    painted(page, |node| matches!(node, RenderNodeType::FootnoteArea))
}

/// 홀수 쪽 시작은 구역 안 번호가 아니라 앞 구역에서 이어 온 번호로 판정한다.
#[test]
fn an_odd_start_uses_the_number_carried_from_the_previous_section() {
    for (page, expected) in HANCOM_NUMBERS {
        assert_eq!(page_number(page), expected, "{page}쪽의 번호");
    }
}

/// 번호의 홀짝이 맞아야 홀수 쪽과 짝수 쪽 머리말도 인쇄본과 같은 쪽에 놓인다.
#[test]
fn odd_and_even_headers_follow_the_carried_number() {
    let even = "경찰청성평등정책기본계획(2025~2029)연구";
    for page in [244, 246, 262] {
        assert!(
            header(page).contains(even),
            "{page}쪽(짝수) 머리말: {}",
            header(page)
        );
    }
    for page in [243, 245, 247] {
        assert!(
            header(page).contains("참고문헌") && !header(page).contains(even),
            "{page}쪽(홀수) 머리말: {}",
            header(page)
        );
    }
}

/// 각주 44의 첫 줄은 107쪽에 들지 않는다. 모자란 높이가 0.5px 보다 작아도 다음 쪽으로 넘어간다.
///
/// 관계: 각주 43은 107쪽에 온전히 남고, 각주 44는 처음부터 끝까지 108쪽에 한 번만 나온다.
#[test]
fn a_note_line_that_barely_overflows_moves_to_the_next_page() {
    let (before, after) = (footnotes(107), footnotes(108));
    assert!(before.contains("실례로경찰서(3급지)의경우"), "{before}");
    assert!(before.contains("‘심층조사분석’을참조)"), "{before}");
    assert!(!before.contains("유의동"), "107쪽에 남은 각주 44: {before}");
    assert!(after.starts_with("44)"), "{after}");
    for part in ["유의동“일선파출소노후화심각", "경찰혼성기동대첫발"] {
        assert_eq!(after.matches(part).count(), 1, "{part}: {after}");
    }
}
