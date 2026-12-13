//! 관계형·고정형(쪽수) 검사로 저장 위치가 되감긴 제목 표의 문단 위 간격과 쪽 소유를 확인한다.
//! 주석 갱신 2026-12-13 17:14:28 KST (직전 변경 bb98b5fd57c 2026-12-13 15:20:22 +0900)
//! 한컴 2020 독립 Print와 96 DPI로 렌더링한 2px 실루엣 원값을 비교했다.
//! - 156793348 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 16:51 KST Native Skia 2쪽 100.00%, 3쪽 99.86%, 전체 3쪽 최저 99.86%.
//!   `mydocs/pr/assets/rda-stored-tac-rewind/head/native/348_silhouette.tsv`
//!   2026-12-13 17:04 KST fresh WASM Canvas2D 2쪽 100.00%, 3쪽 99.86%, 전체 3쪽 최저 99.86%.
//!   `mydocs/pr/assets/rda-stored-tac-rewind/head/wasm/348_silhouette.tsv`
//!
//! 농촌진흥청 국립원예특작과학원 보도자료(korea.kr 2026-12-11 게시)는 2쪽 끝 담당 부서 표 다음에
//! 「붙임 | 현장 방문 계획」 제목 표(s0:pi=49, 1×3, 글자처럼 취급)를 둔다. 문단 위 간격 2000 HU,
//! 저장 줄 vpos 는 앞 문단 65482 에서 1000 으로 되감긴다. 흐름 67722 + 2000 + 표 2282 =
//! 72004 HU 가 본문 70866 HU 를 넘으므로 한/글은 이 표를 3쪽 맨 위(본문 위끝 + 1000 HU)에 둔다.
//! 수정 전 rhwp 는 stored-TAC 경로의 영점 인증(#7642)이 되감긴 원점을 같은 단 축으로 받아
//! 문단 위 간격을 버린 채 2쪽 바닥에 얹었다.
//!
//! 독립 인쇄본과 배포처 한컴 2024 PDF 모두 제목 표는 3쪽에서 시작한다.
//!
//! - `samples/rda-stored-tac-rewind/156793348-attachment-title-rewind.hwpx`
//!   (SHA-256 `9463008c272bef935d1e3cfde60799e4fb32fd4df7ea583319830db013799bfe`) ↔
//!   `pdf/rda-stored-tac-rewind/156793348-attachment-title-rewind-2020.pdf` (3쪽).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SAMPLE: &str = "samples/rda-stored-tac-rewind/156793348-attachment-title-rewind.hwpx";
const TITLE_PARA: usize = 49;

fn hu(value: i32) -> f64 {
    f64::from(value) * 96.0 / 7200.0
}

/// (본문 위끝, 문단 49 표 위끝)
fn scan(node: &RenderNode, body_top: &mut Option<f64>, title_top: &mut Option<f64>) {
    match &node.node_type {
        RenderNodeType::Body { .. } if body_top.is_none() => *body_top = Some(node.bbox.y),
        RenderNodeType::Table(table) if table.para_index == Some(TITLE_PARA) => {
            *title_top = Some(title_top.map_or(node.bbox.y, |t: f64| t.min(node.bbox.y)));
        }
        _ => {}
    }
    for child in &node.children {
        scan(child, body_top, title_top);
    }
}

fn page(core: &DocumentCore, index: u32) -> (Option<f64>, Option<f64>) {
    let tree = core.build_page_render_tree(index).expect("쪽 렌더 트리");
    let (mut body, mut title) = (None, None);
    scan(&tree.root, &mut body, &mut title);
    (body, title)
}

#[test]
fn rewound_tac_title_table_moves_to_next_page_top() {
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("korea.kr 보도자료 원본");
    let core = DocumentCore::from_bytes(&bytes).expect("원본 배치");
    assert_eq!(core.page_count(), 3, "배포처 한컴 PDF 전체 쪽수");

    let (_, on_second) = page(&core, 1);
    assert!(
        on_second.is_none(),
        "제목 표가 2쪽 바닥에 남았다: y={on_second:?}"
    );

    let (body_top, on_third) = page(&core, 2);
    let body_top = body_top.expect("3쪽 본문");
    let title_top = on_third.expect("제목 표는 3쪽에 있어야 한다");
    let expected = body_top + hu(1000);
    assert!(
        (title_top - expected).abs() <= 1.0,
        "3쪽 제목 표 위끝 {title_top:.2}px, 저장 vpos 1000 기준 {expected:.2}px"
    );
}
