//! 관계형·고정형 회귀. 칸의 줄바꿈 뒤에 놓인 자리차지 표가 앞줄과 뒤 문단을 침범하지 않는다.
//! 주석 갱신 2026-12-30 03:51 KST.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! 21397473 1~2쪽 100.00, 99.44 / 100.00, 99.44 (최저 99.44 / 99.44).
//! 근거 mydocs/pr/assets/oldest_20261230/11066/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/11066.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

#[test]
fn issue_11066_line_break_reserves_nested_table_once() {
    #[derive(Default, Debug)]
    struct Bands {
        label_end: Option<f64>,
        note_top: Option<f64>,
        tables: Vec<(f64, f64)>,
    }
    fn collect(node: &RenderNode, bands: &mut Bands) {
        let top = node.bbox.y;
        let bottom = top + node.bbox.height;
        match &node.node_type {
            RenderNodeType::Table(_) => bands.tables.push((top, bottom)),
            // 아래아(ㆍ)는 별도 글꼴로 분리될 수 있어 제목 고유의 한글 구간을 찾는다.
            RenderNodeType::TextRun(run) if run.text.contains("이용목적 및 보유") => {
                assert!(bands.label_end.replace(bottom).is_none());
            }
            RenderNodeType::TextRun(run) if run.text.contains("정보주체는 개인정보 수집") =>
            {
                assert!(bands.note_top.replace(top).is_none());
            }
            _ => {}
        }
        for child in &node.children {
            collect(child, bands);
        }
    }
    let bytes = std::fs::read("samples/issue11066/21397473.hwp").unwrap();
    let doc = DocumentCore::from_bytes(&bytes).unwrap();
    assert_eq!(doc.page_count(), 2);
    let mut bands = Bands::default();
    collect(&doc.build_page_render_tree(1).unwrap().root, &mut bands);
    let [_, host, inner, after] = bands.tables.as_slice() else {
        panic!("{bands:?}")
    };
    assert!(
        host.0 < inner.0 && inner.1 < host.1 && host.1 < after.0,
        "{bands:?}"
    );
    let label_end = bands.label_end.expect("개인정보 수집·이용목적 제목 누락");
    let note_top = bands.note_top.expect("정보주체 안내문 누락");
    assert!(label_end <= inner.0 && inner.1 <= note_top, "{bands:?}");
    // 원본의 표 높이 20563 HU, 위 안 여백 567 HU, 앞줄 끝 10192 HU.
    let px = 96.0 / 7200.0;
    assert!((host.1 - host.0 - 20563.0 * px).abs() < 1.0, "{bands:?}");
    assert!(
        (inner.0 - host.0 - (567.0 + 10192.0) * px).abs() < 1.0,
        "{bands:?}"
    );
}
