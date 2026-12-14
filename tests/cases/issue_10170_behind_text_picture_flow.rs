//! 관계형 — 글 뒤로 그림을 가진 host 문단 뒤의 본문 줄이 host 줄과 겹치지 않고 저장 사다리 간격을 지킨다.
//! 주석 갱신: 2026-12-11 10:45 KST
//!
//! 원본: 공공 입찰 공고문(HWP, 한컴 2018 저장, 7쪽) 1쪽을 `rhwp extract-pages` 로 발췌하고
//! 한컴 2020(11.0.0.9172)으로 다시 저장한 입력. 표 안 QR 그림 문단의 글자 모양 밑줄(파랑, 아래)은
//! 한컴 2020 HWPX 저장본에서 그 글자 모양(그림 run 하나만 사용)의 밑줄 종류만 NONE 으로 바꾼 뒤
//! 다시 HWP 로 저장해 지웠다 — 글자처럼 취급한 그림 아래 밑줄은 이번 범위 밖의 별도 결함이다.
//! 첫 문단은 글자가 있는 한 줄(vpos 0, lh 1200, ls 360)이고 문단 기준 글 뒤로(BehindText) 로고 그림을 가진다. 다음 문단의 저장 vpos 는 1560,
//! 제목 문단은 4360 이다. 수정 전 rhwp 는 글 뒤 그림 항목이 이미 전진한 흐름 커서를 host 시작
//! y 로 되감아 다음 빈 문단이 host 줄 위에 겹치고, 제목·본문·목록(문단 1~11)이 저장 위치보다
//! 약 10px 위에 그려졌다.
//!
//! 측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only --dpi 96`, 엔진 2020 Print PDF
//! `pdf/issue10170/behind_text_logo_host-hancom2020.pdf`(1쪽) 대비 `silhouette_raw_match_percent`.
//! - 1쪽: Native 97.80 / fresh WASM 97.85 (수정 전 devel `a2b3f55d36` Native 80.95)
//! - 전체 1쪽 = 한컴 1쪽, 전쪽 최저 Native 97.80 · fresh WASM 97.85
//! - 남은 차이는 연락처 상자 글머리 '•'(한양신명조, 미공급) 폭뿐 — 글꼴 예외
//!   `mydocs/pr/assets/issue_10185/logo_font_exception.json` 로 일반 PNG gate 통과
//! - 증거: `mydocs/pr/assets/issue_10185/{native,wasm}/behind_text_logo_host_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10170/behind_text_logo_host.hwp";
/// 표가 시작하는 문단. 그 앞 문단 0~11 이 이 회귀의 범위다.
const FIRST_TABLE_PARA: usize = 12;

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn find<'a>(node: &'a RenderNode, pred: &dyn Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pred(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, pred))
}

fn contains_image_of(node: &RenderNode, para: usize) -> bool {
    matches!(&node.node_type, RenderNodeType::Image(image) if image.para_index == Some(para))
        || node
            .children
            .iter()
            .any(|child| contains_image_of(child, para))
}

/// 본문 단의 직계 글줄: (문단, 줄, 위끝, 아래끝).
fn body_lines(core: &DocumentCore) -> Vec<(usize, usize, f64, f64)> {
    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let column = find(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Column(_))
    })
    .expect("본문 단");
    column
        .children
        .iter()
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextLine(line) => line.para_index.map(|para| {
                (
                    para,
                    line.line_index.unwrap_or(0) as usize,
                    node.bbox.y,
                    node.bbox.y + node.bbox.height,
                )
            }),
            _ => None,
        })
        .filter(|(para, ..)| *para < FIRST_TABLE_PARA)
        .collect()
}

#[test]
fn behind_text_logo_host_lines_do_not_overlap_successors() {
    let core = load();
    assert_eq!(core.page_count(), 1, "한컴 2020 Print 쪽수");
    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    assert!(
        contains_image_of(&tree.root, 0),
        "host 문단의 글 뒤 로고 그림을 그린다"
    );

    let lines = body_lines(&core);
    let paras: Vec<usize> = lines.iter().map(|(para, ..)| *para).collect();
    let mut expected: Vec<usize> = paras.clone();
    expected.dedup();
    assert_eq!(
        expected,
        (0..FIRST_TABLE_PARA).collect::<Vec<_>>(),
        "문단 0~11 이 순서대로 한 번씩 그려진다"
    );
    // 저장 줄간격이 음수인 줄(문단 10·11: ls -84HU)은 그만큼만 다음 줄과 겹칠 수 있다.
    let paragraphs = &core.document().sections[0].paragraphs;
    for pair in lines.windows(2) {
        let (prev, next) = (pair[0], pair[1]);
        let stored_spacing = paragraphs[prev.0].line_segs[prev.1].line_spacing.min(0);
        let allowed_overlap_px = -(stored_spacing as f64) * 96.0 / 7200.0;
        assert!(
            next.2 + allowed_overlap_px + 0.5 >= prev.3,
            "뒤 줄이 앞 줄과 저장 줄간격 이상 겹치지 않는다: {prev:?} → {next:?}"
        );
    }
}

#[test]
fn behind_text_logo_host_successors_follow_stored_ladder() {
    let core = load();
    let doc = core.document();
    let paragraphs = &doc.sections[0].paragraphs;
    let lines = body_lines(&core);
    let top_of = |para: usize| {
        lines
            .iter()
            .find(|(p, line, ..)| *p == para && *line == 0)
            .map(|(.., top, _)| *top)
            .unwrap_or_else(|| panic!("문단 {para} 첫 줄"))
    };
    let host_top = top_of(0);
    let host_vpos = paragraphs[0].line_segs[0].vertical_pos;
    for para in [1usize, 2, 4, 11] {
        let stored = paragraphs[para].line_segs[0].vertical_pos - host_vpos;
        let stored_px = stored as f64 * 96.0 / 7200.0;
        let actual = top_of(para) - host_top;
        assert!(
            (actual - stored_px).abs() <= 0.5,
            "문단 {para} 첫 줄은 host 줄에서 저장 간격만큼 아래: 실제 {actual:.2}px, 저장 {stored_px:.2}px"
        );
    }
}
