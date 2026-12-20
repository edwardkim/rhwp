//! 관계형·고정형 — [#10404] 쪽 머리 이월 그림 아래 문단의 쪽 영역 제한 그림 이월 판정.
//! 주석 갱신 2026-12-17 09:30 KST(새 파일). 측정 2026-12-16, source 04783a8096.
//! 측정: `scripts/visual_sweep.py --silhouette-only` 96 DPI, `silhouette_raw_match_percent`,
//! 기준 `pdf/issue10404/donghae-report-p17-22-hancom2020.pdf`(한컴 2020 Print 11.0.0.9172, 7쪽).
//! 발췌본 7쪽 — Native: 1 99.99 · 2 99.99 · 3 100.00 · 4 100.00 · 5 99.30 · 6 100.00 · 7 100.00
//! (최저 99.30), fresh WASM: 1 99.98 · 2 99.99 · 3 100.00 · 4 100.00 · 5 99.27 · 6 100.00 ·
//! 7 100.00(최저 99.27). 수정 전 Native 6쪽 87.21 · 7쪽 1.45.
//! 증거: `mydocs/pr/assets/issue_10404/{native,wasm}/donghae-report-p17-22_silhouette.tsv`.
//!
//! 근거: 2006 동해 명칭 보고서(HWP 5.0.0.6) 17~22쪽 발췌본(rhwp `extract-pages`). 6쪽 첫머리는
//! 앞 쪽에서 넘어온 자리차지 그림(원본 `pi=262`, 793.2px)이 차지하고, 그 아래 빈 문단들의 저장
//! 첫 줄 vpos 59491 이 이 단의 저장 원점이다. 다음 그림(쪽 영역 안으로 제한, 문단 기준)의 기준
//! 문단 위 끝은 저장 원점이 놓인 단 기준점(793.2px)에서 잰 859.9px 이고, 그림 아래 끝이 본문을
//! 넘는다. 한컴 2020 Print(11.0.0.9172)는 이 그림만 7쪽 본문 맨 위에 그린다(#8660 규칙).
//! 수정 전 rhwp 는 기준점을 빼고 66.7px 로 읽어 그림을 6쪽에 겹쳐 그렸고 쪽 수가 6쪽이었다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::{
    renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType},
    DocumentCore,
};

const SAMPLE: &str = "samples/issue10404/donghae-report-p17-22.hwp";

/// 한컴 2020 Print 전체 쪽 수(`pdf/issue10404/donghae-report-p17-22-hancom2020.pdf`).
const HANCOM_PAGE_COUNT: usize = 7;

fn load() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).expect("#10404 재현물");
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
    boxes(core, page, &|node| {
        matches!(node.node_type, RenderNodeType::Image(_))
    })
}

#[test]
fn restricted_picture_below_carried_picture_moves_to_next_page_top() {
    let core = load();
    assert_eq!(
        core.page_count() as usize,
        HANCOM_PAGE_COUNT,
        "한컴 2020 Print 는 7쪽"
    );

    // 6쪽: 앞 쪽에서 넘어온 그림 하나만 있다. 다음 그림이 겹쳐 그려지면 안 된다.
    let page6 = images(&core, 5);
    assert_eq!(page6.len(), 1, "6쪽 그림은 이월 그림 하나: {page6:?}");
    let body6 = body(&core, 5);
    assert!(
        page6[0].y + page6[0].height <= body6.y + body6.height + 0.5,
        "6쪽 이월 그림은 본문 안에 든다: {:?} / {body6:?}",
        page6[0]
    );

    // 7쪽: 제한 그림만 본문 맨 위에서 시작해 본문 안에 든다.
    let page7 = images(&core, 6);
    assert_eq!(
        page7.len(),
        1,
        "7쪽 그림은 이월된 제한 그림 하나: {page7:?}"
    );
    let body7 = body(&core, 6);
    assert!(
        (page7[0].y - body7.y).abs() < 1.0,
        "제한 그림은 7쪽 본문 위 끝({:.2}px)에서 시작한다: {:.2}px",
        body7.y,
        page7[0].y
    );
    assert!(
        page7[0].y + page7[0].height <= body7.y + body7.height + 0.5,
        "7쪽 그림은 본문 안에 든다: {:?} / {body7:?}",
        page7[0]
    );
}
