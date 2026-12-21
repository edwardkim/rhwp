//! 관계형: 저장 줄이 있는 문단의 글자처럼 취급 표는 양수 세로 오프셋으로 자리를 옮기지 않는다.
//! 같은 문단의 표 앞 글 줄 바로 아래, 오프셋 0 과 같은 자리에 놓인다(#10465).
//! 주석 갱신: 2026-12-17 (Asia/Seoul). 새 파일이며 직전 파일 커밋은 없다.
//! 입력: `samples/issue10465/` 의 합성 HWPX 둘(생성기 `mydocs/pr/assets/issue_10465/make_tac_table_offset.py`).
//! 문단 20 = 제목 글 · 줄 나눔 · 글자처럼 취급 5×5 표, 저장 줄 둘. 두 파일은 표의 `vertOffset`(206 · 0)만 다르다.
//! 독립 기대값: 한/글 2022 Print(`pdf/issue10465/`) — 206 과 0 이 같은 자리, 표가 제목 줄 바로 아래에서 시작하고
//! 표 뒤 문단까지 1쪽 본문 안에 있다.
//! 같은 assertion 이 수정 전 FAIL(206 견본의 표 910.0..1226.2px 가 본문 132.3..1009.1px 밖) / 수정 후 PASS.
//! 독립 절대 px 좌표 대신 본문 · 표 앞 글 · 표 뒤 문단과의 관계와 오프셋 0 견본과의 같음을 검사한다.
//! 설치 글꼴을 가정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

const OFFSET_206: &str = "samples/issue10465/tac-table-text-host-offset-206.hwpx";
const OFFSET_0: &str = "samples/issue10465/tac-table-text-host-offset-0.hwpx";
/// 제목 글 · 줄 나눔 · 글자처럼 취급 표가 든 문단과 그 뒤 문단.
const HOST: usize = 20;
const AFTER: usize = 21;
/// 같은 계산의 반올림 차이만 허용한다(px).
const SAME: f64 = 0.5;

#[derive(Default)]
struct Found {
    body: Option<BoundingBox>,
    table: Option<BoundingBox>,
    title_bottom: Option<f64>,
    after: Option<BoundingBox>,
}

fn collect(node: &RenderNode, found: &mut Found) {
    match &node.node_type {
        RenderNodeType::Body { .. } => found.body = Some(node.bbox),
        RenderNodeType::Table(table)
            if table.para_index == Some(HOST) && table.control_index == Some(0) =>
        {
            found.table = Some(node.bbox);
        }
        RenderNodeType::TextRun(run)
            if run.cell_context.is_none() && !run.text.trim().is_empty() =>
        {
            let bottom = node.bbox.y + node.bbox.height;
            if run.para_index == Some(HOST) {
                let value = found.title_bottom.get_or_insert(bottom);
                *value = value.max(bottom);
            } else if run.para_index == Some(AFTER) {
                found.after = Some(found.after.map_or(node.bbox, |b| BoundingBox {
                    y: b.y.min(node.bbox.y),
                    height: (b.y + b.height).max(bottom) - b.y.min(node.bbox.y),
                    ..b
                }));
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, found);
    }
}

struct Layout {
    table: BoundingBox,
    after: BoundingBox,
}

fn first_page(path: &str) -> Layout {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path} 를 읽을 수 없다: {error}"));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let host = &core.document().sections[0].paragraphs[HOST];
    assert!(
        !host.line_segs.is_empty(),
        "{path}: 문단 {HOST} 는 저장 줄이 있다"
    );
    let Some(Control::Table(table)) = host.controls.first() else {
        panic!("{path}: 문단 {HOST} 의 첫 컨트롤은 표");
    };
    assert!(table.common.treat_as_char, "{path}: 글자처럼 취급 표");
    assert_eq!(
        core.page_count(),
        1,
        "{path}: 한/글 2022 Print 와 같은 쪽수"
    );

    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let mut found = Found::default();
    collect(&tree.root, &mut found);
    let body = found.body.expect("본문 영역");
    let table = found
        .table
        .unwrap_or_else(|| panic!("{path}: 1쪽에 문단 {HOST} 의 표"));
    let title_bottom = found
        .title_bottom
        .unwrap_or_else(|| panic!("{path}: 표 앞 글"));
    let after = found
        .after
        .unwrap_or_else(|| panic!("{path}: 1쪽에 표 뒤 문단"));
    let body_bottom = body.y + body.height;
    assert!(
        table.y + SAME >= body.y && table.y + table.height <= body_bottom + SAME,
        "{path}: 표({:.1}..{:.1})는 본문({:.1}..{body_bottom:.1}) 안에 있다",
        table.y,
        table.y + table.height,
        body.y
    );
    assert!(
        title_bottom <= table.y + SAME,
        "{path}: 표 앞 글({title_bottom:.1})은 표({:.1}) 위에 있다",
        table.y
    );
    assert!(
        after.y + SAME >= table.y + table.height && after.y + after.height <= body_bottom + SAME,
        "{path}: 표 뒤 문단({:.1}..{:.1})은 표 아래({:.1})·본문 안에 있다",
        after.y,
        after.y + after.height,
        table.y + table.height
    );
    Layout { table, after }
}

#[test]
fn stored_line_tac_table_ignores_positive_vertical_offset() {
    let shifted = first_page(OFFSET_206);
    let zero = first_page(OFFSET_0);
    assert!(
        (shifted.table.y - zero.table.y).abs() <= SAME,
        "오프셋 206 표 위끝 {:.1} 은 오프셋 0 표 위끝 {:.1} 과 같다",
        shifted.table.y,
        zero.table.y
    );
    assert!(
        (shifted.after.y - zero.after.y).abs() <= SAME,
        "오프셋 206 표 뒤 문단 {:.1} 은 오프셋 0 의 {:.1} 과 같다",
        shifted.after.y,
        zero.after.y
    );
}
