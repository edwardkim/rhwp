//! 관계형 — HWPX 단 위끝의 글자처럼 표 문단은 저장 첫 줄이 증명한 앞 간격 아래에 놓인다. 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-12-02T04:22:32+09:00 (처음 작성)
//!
//! 입력: `samples/hwpx/footnote-01.hwpx` (기존 fixture, 6쪽). 문단 11 은 쪽 나눔으로 2쪽을 여는 1×3 글자처럼
//! 제목 표의 host 다 — 저장 첫 줄 vpos 1500 = 문단 앞 간격(3000 의 절반 1500HU = 20px), 다음 문단
//! vpos 8429 = 1500 + lh 3829 + ls 600 + 뒤 간격 1000 + 앞 간격 1500.
//! 기준: `pdf/footnote-01-2022.pdf` — 한/글 Print, 6쪽. 2쪽 제목 표가 본문 위끝에서 20px 아래에 있다.
//! 수정 전: HWP 에만 걸려 있던 「단 위끝 글자처럼 표는 저장 첫 줄 vpos 만큼 아래」 규칙이 HWPX 에는
//! 빠져 표와 그 뒤 한 문단이 20px 위에 놓였다(2쪽 Native 86.80).
//!
//! 측정: 2026-12-02, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent, 96 DPI,
//! compat 2022. 측정 소스는 `9b9b0d8254` 위의 이 변경(커밋 전 작업 트리).
//! - Native: 2쪽 100.00 (전 6쪽 최저 100.00). 수정 전 2쪽 86.80.
//! - fresh WASM: 2쪽 99.99 (전 6쪽 최저 99.98).
//! - 2쪽 제목 표·「사회적 변화 예상」·첫 본문 줄의 위치를 한/글 Print 와 같은 배율로 확대 판독했다.
//! - 정식 증거: `mydocs/pr/assets/issue_9479/followup/hwpx_column_top/{native,wasm}/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/hwpx/footnote-01.hwpx";
const HANCOM_PAGES: u32 = 6;
/// 2쪽을 여는 1×3 글자처럼 제목 표의 host 문단(쪽 나눔).
const TITLE_PARA: usize = 11;
/// 제목 표 뒤 둘째 문단. 저장 사다리가 쪽 위끝부터 이어진다.
const BODY_PARA: usize = 13;
const PAGE: u32 = 1;

fn px(hu: i64) -> f64 {
    hu as f64 * 96.0 / 7200.0
}

fn open() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).expect("fixture");
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    core
}

fn para(core: &DocumentCore, index: usize) -> &Paragraph {
    &core.document().sections[0].paragraphs[index]
}

fn first<'a>(node: &'a RenderNode, pred: &dyn Fn(&RenderNode) -> bool) -> Option<&'a RenderNode> {
    if pred(node) {
        return Some(node);
    }
    node.children.iter().find_map(|child| first(child, pred))
}

#[test]
fn hwpx_column_top_tac_table_sits_below_its_stored_spacing_before() {
    let core = open();
    let title = para(&core, TITLE_PARA);
    let table = match title.controls.as_slice() {
        [Control::Table(table)] => table,
        _ => panic!("제목 문단은 표 하나"),
    };
    assert!(table.common.treat_as_char, "글자처럼 표");
    let title_seg = &title.line_segs[0];
    let body_seg = &para(&core, BODY_PARA).line_segs[0];
    // 저장 첫 줄 vpos 1500 = 자기 앞 간격(쪽 원점 0 + 앞 간격). 0 이 아니어야 이 계약의 입력이다.
    assert!(
        title_seg.vertical_pos > 0,
        "단 위끝 줄이 앞 간격만큼 내려와 저장됐다"
    );
    // 표 윗변(줄 윗변 + 바깥 위 여백)에서 뒤 문단 줄 윗변까지의 저장 거리.
    let expected = px(i64::from(body_seg.vertical_pos)
        - i64::from(title_seg.vertical_pos)
        - i64::from(table.outer_margin_top));

    let tree = core.build_page_render_tree(PAGE).expect("2쪽 render tree");
    let table_node = first(&tree.root, &|node| {
        matches!(&node.node_type, RenderNodeType::Table(t)
            if t.para_index == Some(TITLE_PARA) && t.cell_context.is_none())
    })
    .expect("제목 표");
    let line = first(&tree.root, &|node| {
        matches!(&node.node_type, RenderNodeType::TextLine(line)
            if line.para_index == Some(BODY_PARA) && line.line_index == Some(0))
    })
    .expect("뒤 문단 첫 줄");
    let actual = line.bbox.y - table_node.bbox.y;
    assert!(
        (actual - expected).abs() <= 1.0,
        "제목 표 윗변 → 뒤 문단 줄 {actual:.2}px 는 저장 사다리 {expected:.2}px (±1)"
    );
    // 표는 쪽 본문 위끝보다 앞 간격만큼 아래에서 시작한다(순서·포함).
    let column = first(&tree.root, &|node| {
        matches!(node.node_type, RenderNodeType::Column(_))
    })
    .expect("단");
    assert!(table_node.bbox.y - column.bbox.y >= px(i64::from(title_seg.vertical_pos)) - 1.0);
}
