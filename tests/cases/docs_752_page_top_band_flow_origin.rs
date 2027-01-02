//! 고정형. 문서 #752에서 쪽 맨 위 자리차지 그림에 밀린 첫 줄 뒤의 본문이 한글 인쇄본과 같은 자리에서 쪽을 넘기는지 검사한다. 전체 쪽수와 글줄의 기준선은 인쇄본 PDF에서 읽은 고정형(±2px)이다.
//! 주석 갱신 2027-01-02 09:19 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #752 `social-policy-survey-2024-report.hwp` 218쪽: 전쪽 최저 Native 99.44%(47쪽)·fresh WASM 99.44%(47쪽); 5쪽 100.00·99.98, 6쪽 100.00·100.00, 69쪽 100.00·100.00, 70쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_685_group_line_spacing/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const SURVEY: &str = "samples/docs752/social-policy-survey-2024-report.hwp";

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn runs(core: &DocumentCore, number: u32) -> Vec<(TextRunNode, BoundingBox)> {
    fn collect(node: &RenderNode, found: &mut Vec<(TextRunNode, BoundingBox)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            found.push((run.clone(), node.bbox));
        }
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

/// 쪽에서 `needle`(빈칸 없는 글)이 시작하는 줄들의 기준선.
fn baselines(core: &DocumentCore, number: u32, needle: &str) -> Vec<f64> {
    let mut text = String::new();
    let mut owners = Vec::new();
    for (run, bbox) in runs(core, number) {
        for ch in run.text.chars().filter(|ch| !ch.is_whitespace()) {
            text.push(ch);
            owners.extend(std::iter::repeat_n(bbox.y + run.baseline, ch.len_utf8()));
        }
    }
    text.match_indices(needle)
        .map(|(at, _)| owners[at])
        .collect()
}

/// 인쇄본의 (쪽, 글, 기준선 px)과 견준다.
fn assert_printed(core: &DocumentCore, printed: &[(u32, &str, f64)]) {
    let mut wrong = Vec::new();
    for &(page, needle, expected) in printed {
        let found = baselines(core, page, needle);
        if !found.iter().any(|y| (y - expected).abs() <= 2.0) {
            wrong.push(format!("{page}쪽 {needle}: {found:?} ≠ {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 쪽의 첫 줄을 민 그림 띠는 저장 좌표에도 들어 있다. 제목 위 간격이 띠 높이만큼 되감기지 않아
/// 목차는 제5장부터, 표는 인쇄본과 같은 행부터 다음 쪽으로 넘어간다.
#[test]
fn docs_752_band_above_the_first_line_stays_in_the_page_flow() {
    let core = open(SURVEY, 218);
    assert_printed(
        &core,
        &[
            (5, "제5절사회통합에대한인식과태도", 853.3),
            (6, "제5장결론및제언", 190.2),
            (6, "결론및제언", 217.6),
            (6, "참고문헌", 266.2),
            (69, "5.사회서비스제공주체", 855.2),
            (69, "6.정책별정부지출증감기대", 875.4),
            (70, "6-1.대상별복지정책정부지출증감기대", 184.2),
            (70, "47.기본인적사항(혼인)", 880.3),
        ],
    );
    assert!(baselines(&core, 5, "제5장결론및제언").is_empty());
    assert!(baselines(&core, 69, "6-1.대상별").is_empty());
}
