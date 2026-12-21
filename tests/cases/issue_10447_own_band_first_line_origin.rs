//! 관계형·고정형 — [#10447] 그림이 자기 첫 줄을 민 저장 사다리의 문단 원점.
//! 주석 갱신 2026-12-17 13:40 KST(새 파일). 측정 2026-12-17, source 52e9e136d7(#10404 head f8abb69172 위).
//! 측정: `scripts/visual_sweep.py --silhouette-only` 96 DPI, `silhouette_raw_match_percent`,
//! 기준 `pdf/issue10447/donghae-2006-report-hancom2020.pdf`(한컴 2020 Print 11.0.0.9172, 131쪽).
//! 대상 쪽 — Native 47쪽 99.73 · 48쪽 99.93 · 56쪽 100.00 · 57쪽 100.00 · 73쪽 99.97 · 74쪽 99.99,
//! fresh WASM 47쪽 99.72 · 48쪽 99.93 · 56쪽 100.00 · 57쪽 100.00 · 73쪽 99.97 · 74쪽 99.99. 전체 131쪽(한컴과 같음).
//! 전쪽 최저 — Native 93.75(100쪽), fresh WASM 96.38(6쪽). 남은 98% 미만 쪽은 글꼴 차이.
//! 수정 전(#10404 head) Native 48쪽 45.82 · 56쪽 77.06 · 57쪽 35.13 · 73쪽 85.38 · 74쪽 0.08.
//! 증거: `mydocs/pr/assets/issue_10447/{native,wasm}/donghae-2006-report_silhouette.tsv`.
//!
//! 근거: 2006 동해 명칭 연구용역 종합보고서(HWP 5.0.0.6). 문단 기준·위 정렬·자리차지 그림이
//! 자기 첫 줄에 앵커되면 한/글은 첫 줄을 그림 상자 아래로 보내고 저장 첫 줄 vpos 를
//! `문단 원점 + 세로 오프셋 + 그림 높이` 로 남긴다.
//! - 문단 561: 22110 = 0 + 4 + 22106, 문단 722: 60765 = 0 + 1226 + 59539. 원점 0 은 저장 쪽
//!   되감김이며 한/글은 그림을 57쪽·74쪽 맨 위에 그린다. 수정 전 rhwp 는 첫 줄 vpos 가 0 이
//!   아니라서 되감김을 놓치고 그림을 56쪽·73쪽에 겹쳐 그렸다.
//! - 문단 474: 65896 = 앞 문단(글자처럼 취급한 그림 한 줄) 끝 33097 + 603 + 32196. 한/글은 그림을
//!   앞 그림 아래에 그린다. 수정 전 rhwp 는 첫 줄을 앞 문단 끝에 두고 그림 바닥을 그 줄에 맞춰
//!   48쪽 맨 위 그림과 겹쳐 그렸다.
//!
//! 이 원본은 `extract-pages` 발췌가 문단 474 의 저장 vpos 를 다시 써 결함이 사라지므로 원본
//! 전체를 쓴다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

const SAMPLE: &str = "samples/issue10447/donghae-2006-report.hwp";

/// 한컴 2020 Print 전체 쪽 수(`pdf/issue10447/donghae-2006-report-hancom2020.pdf`).
const HANCOM_PAGE_COUNT: usize = 131;

/// 96 DPI 에서 1 HWPUNIT 의 px.
const PX_PER_HU: f64 = 96.0 / 7200.0;

fn load() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).expect("#10447 재현물");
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

fn boxes(core: &DocumentCore, page: u32, pick: &dyn Fn(&RenderNode) -> bool) -> Vec<BoundingBox> {
    let tree = core.build_page_render_tree(page).unwrap();
    let mut out = Vec::new();
    collect(&tree.root, pick, &mut out);
    out.into_iter().map(|node| node.bbox.clone()).collect()
}

fn body(core: &DocumentCore, page: u32) -> BoundingBox {
    boxes(core, page, &|node| {
        matches!(node.node_type, RenderNodeType::Body { .. })
    })
    .into_iter()
    .next()
    .expect("본문 영역")
}

fn images(core: &DocumentCore, page: u32) -> Vec<BoundingBox> {
    let mut found = boxes(core, page, &|node| {
        matches!(node.node_type, RenderNodeType::Image(_))
    });
    found.sort_by(|a, b| a.y.total_cmp(&b.y));
    found
}

fn inside(image: &BoundingBox, body: &BoundingBox) -> bool {
    image.y + 0.5 >= body.y && image.y + image.height <= body.y + body.height + 0.5
}

fn assert_no_overlap(page: u32, found: &[BoundingBox]) {
    for pair in found.windows(2) {
        assert!(
            pair[0].y + pair[0].height <= pair[1].y + 0.5,
            "{}쪽 그림이 겹친다: {:?} / {:?}",
            page + 1,
            pair[0],
            pair[1]
        );
    }
}

#[test]
fn page_count_matches_hancom_print() {
    let core = load();
    assert_eq!(core.page_count() as usize, HANCOM_PAGE_COUNT);
}

/// 문단 561·722: 첫 줄 vpos 가 그림 상자와 같아 문단 원점이 0 이면 그림은 새 쪽 맨 위에 간다.
#[test]
fn own_band_page_restart_moves_picture_to_next_page_top() {
    let core = load();
    // (앞 쪽 0 기준, 앞 쪽 그림 수, 세로 오프셋 HU)
    for (leaving, leaving_images, v_off_hu) in [(55u32, 2usize, 4.0), (72, 1, 1226.0)] {
        let before = images(&core, leaving);
        assert_eq!(
            before.len(),
            leaving_images,
            "{}쪽에 다음 쪽 그림이 남으면 안 된다: {before:?}",
            leaving + 1
        );
        assert_no_overlap(leaving, &before);
        let leaving_body = body(&core, leaving);
        assert!(before.iter().all(|image| inside(image, &leaving_body)));

        let next = leaving + 1;
        let after = images(&core, next);
        assert_eq!(after.len(), 1, "{}쪽 그림 하나: {after:?}", next + 1);
        let next_body = body(&core, next);
        let expected_top = next_body.y + v_off_hu * PX_PER_HU;
        assert!(
            (after[0].y - expected_top).abs() < 2.0,
            "{}쪽 그림은 본문 위 끝 + 세로 오프셋({expected_top:.2}px)에서 시작한다: {:.2}px",
            next + 1,
            after[0].y
        );
        assert!(
            inside(&after[0], &next_body),
            "{:?} / {next_body:?}",
            after[0]
        );
    }
}

/// 문단 474: 문단 원점은 앞 TAC 그림 줄의 끝이고, 그림은 그 아래에서 시작한다.
#[test]
fn own_band_picture_starts_below_previous_inline_picture() {
    let core = load();
    let page = 47;
    let found = images(&core, page);
    assert_eq!(found.len(), 2, "48쪽 그림 둘: {found:?}");
    assert_no_overlap(page, &found);
    let page_body = body(&core, page);
    assert!(found.iter().all(|image| inside(image, &page_body)));
    // 앞 TAC 그림 줄은 본문 맨 위에서 시작하고 줄 높이 32317 + 줄간격 780 을 차지한다.
    // 그림은 그 끝(문단 원점)에서 세로 오프셋 603 + 바깥 위 여백만큼 아래에 놓인다.
    let origin = page_body.y + (32317.0 + 780.0) * PX_PER_HU;
    assert!(
        found[1].y + 0.5 >= origin && found[1].y <= origin + 603.0 * PX_PER_HU + 2.0,
        "48쪽 둘째 그림은 문단 원점({origin:.2}px) + 오프셋 안에서 시작한다: {:.2}px",
        found[1].y
    );
}
