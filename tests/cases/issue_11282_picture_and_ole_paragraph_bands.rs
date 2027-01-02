//! 관계형(그림·OLE 띠와 뒤 문단의 저장 자리).
//! 주석 갱신: 2027-01-01 10:16 KST
//!
//! 측정일 2027-01-01, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 한컴 2020 Print 다.
//! 수정 전은 devel edf99d4958 Native 다. 값은 수정 전 / Native / fresh WASM.
//!
//! - `samples/issue11282/city_gas_supply_cost_study.hwp`
//!   ↔ `pdf/issue11282/city_gas_supply_cost_study-2020.pdf`(131쪽):
//!   29쪽 59.29/98.25/98.25, 98쪽 89.17/99.98/100.00,
//!   전쪽 최저 59.29/98.13/98.13.
//!
//! 증거: `mydocs/pr/assets/issue_11282/{base,native,wasm}/<문서>_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const STUDY: &str = "samples/issue11282/city_gas_supply_cost_study.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(STUDY);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), 131, "한컴 2020 Print 131쪽");
    core
}

/// 본문 문단의 첫 줄 상자. 칸과 글상자 안의 줄은 따로 센 문단 번호를 쓰므로 뺀다.
fn body_line(node: &RenderNode, para: usize) -> Option<BoundingBox> {
    match &node.node_type {
        RenderNodeType::Table(_) | RenderNodeType::TextBox => return None,
        RenderNodeType::TextLine(line) if line.para_index == Some(para) => {
            return Some(node.bbox);
        }
        _ => {}
    }
    node.children
        .iter()
        .find_map(|child| body_line(child, para))
}

fn picture(node: &RenderNode, para: usize) -> Option<BoundingBox> {
    match &node.node_type {
        RenderNodeType::Image(image) if image.para_index == Some(para) => Some(node.bbox),
        _ => node.children.iter().find_map(|child| picture(child, para)),
    }
}

/// 29쪽: 문단 641의 저장 줄은 앞 문단 640의 끝 줄에 줄 뒤 간격과 그림 높이를 더한 자리다.
/// 그림은 앞 줄의 줄 뒤 간격 바로 아래에서 시작하고 자기 줄 위에서 끝난다.
#[test]
fn picture_band_starts_after_the_previous_line_spacing() {
    let core = open();
    let paragraphs = &core.document().sections[0].paragraphs;
    let (previous, host) = (&paragraphs[640].line_segs[0], &paragraphs[641].line_segs[0]);
    let start = previous.vertical_pos + previous.line_height + previous.line_spacing;
    assert!(previous.line_spacing > 0);
    let height = host.vertical_pos - start;

    let tree = core.build_page_render_tree(28).unwrap();
    let above = body_line(&tree.root, 640).expect("문단 640 줄");
    let caption = body_line(&tree.root, 641).expect("문단 641 줄");
    let picture = picture(&tree.root, 641).expect("문단 641 그림");
    let px = |hwpunit: i32| f64::from(hwpunit) / 75.0;
    assert!(
        (picture.y - above.y - px(start - previous.vertical_pos)).abs() < 0.5,
        "{picture:?} {above:?}"
    );
    assert!((picture.height - px(height)).abs() < 0.5, "{picture:?}");
    assert!(
        picture.y + picture.height <= caption.y + 0.5,
        "{picture:?} {caption:?}"
    );
}

/// 98쪽: 가로·세로 기준이 모두 문단인 자리차지 OLE(문단 191)는 세로 오프셋과 높이를 함께
/// 차지한다. 뒤 문단은 앞 문단에서 저장 줄 차이만큼 떨어진다.
#[test]
fn paragraph_relative_ole_occupies_its_vertical_offset() {
    let core = open();
    let paragraphs = &core.document().sections[1].paragraphs;
    let stored = |para: usize| paragraphs[para].line_segs[0].vertical_pos;
    let tree = core.build_page_render_tree(97).unwrap();
    let top = |para| {
        body_line(&tree.root, para)
            .unwrap_or_else(|| panic!("문단 {para}"))
            .y
    };
    for para in [194, 196] {
        let expected = f64::from(stored(para) - stored(190)) / 75.0;
        assert!(
            (top(para) - top(190) - expected).abs() < 0.5,
            "문단 {para}: {} != {expected}",
            top(para) - top(190)
        );
    }
}
